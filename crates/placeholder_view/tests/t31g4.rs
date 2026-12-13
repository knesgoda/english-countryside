//! Section 63: the collision scene as drawn (T-31 at G4).

use ec_placeholder_view::scene::{self, pose, Pose, Role};
use ec_placeholder_view::t31g4;
use ec_sim::emergency::{CasState, Hurt, Service, TREAT_SERIOUS};

#[test]
fn each_state_is_shown_without_injury() {
    use CasState::*;
    // Hit and hurt: a minor injury sits up; a serious one lies until the
    // crew have been at work half their time, then is on the stretcher.
    assert_eq!(
        pose(Hurt::Minor, Down, false, true, None, false),
        Some(Pose::Sitting)
    );
    assert_eq!(
        pose(Hurt::Serious, Down, false, true, None, false),
        Some(Pose::Lying)
    );
    assert_eq!(
        pose(
            Hurt::Serious,
            Down,
            false,
            true,
            Some(TREAT_SERIOUS / 2 - 1),
            false
        ),
        Some(Pose::Lying)
    );
    assert_eq!(
        pose(
            Hurt::Serious,
            Down,
            false,
            true,
            Some(TREAT_SERIOUS / 2),
            false
        ),
        Some(Pose::OnStretcher)
    );
    // A dog lies, hurt a little or badly; never on a stretcher.
    assert_eq!(
        pose(Hurt::Minor, Down, true, true, None, false),
        Some(Pose::Lying)
    );
    assert_eq!(
        pose(Hurt::Serious, Down, true, true, Some(TREAT_SERIOUS), false),
        Some(Pose::Lying)
    );
    // Not hit (staying with someone, or a dog left at the scene).
    assert_eq!(
        pose(Hurt::Unhurt, Down, false, false, None, false),
        Some(Pose::Kneeling)
    );
    assert_eq!(
        pose(Hurt::Unhurt, Down, true, false, None, false),
        Some(Pose::Kneeling)
    );
    // Died: lying still until a crew has seen them, then covered.
    assert_eq!(
        pose(Hurt::Fatal, Died, false, true, None, false),
        Some(Pose::Lying)
    );
    assert_eq!(
        pose(Hurt::Fatal, Died, false, true, None, true),
        Some(Pose::Covered)
    );
    // Anywhere else (aboard, in hospital, home, on their way): not at the
    // scene.
    for s in [OnTheirWay, Aboard, Away, Waiting, Home] {
        assert_eq!(
            pose(Hurt::Serious, s, false, true, None, true),
            None,
            "{s:?}"
        );
    }
}

#[test]
fn each_crew_gets_out_as_many_as_it_carries() {
    assert_eq!(scene::crew_of(Service::Ambulance), 2);
    assert_eq!(scene::crew_of(Service::Police), 2);
    assert_eq!(scene::crew_of(Service::AnimalRescue), 1);
    assert_eq!(scene::role_of(Service::Police), Some(Role::Officer));
    // Fire engines and medical-call ambulances are not at collision scenes.
    assert_eq!(scene::role_of(Service::Fire), None);
}

#[test]
fn the_scene_is_drawn_as_the_case_goes_at_every_second() {
    let rep = t31g4::report(t31g4::SEED);
    let bad: Vec<String> = rep
        .checks
        .iter()
        .filter(|c| !c.pass)
        .map(|c| format!("{}: {}", c.name, c.detail))
        .collect();
    assert!(bad.is_empty(), "{bad:#?}");
    assert_eq!(rep.checks.len(), 19);
    // A save for each look, for the pictures.
    assert!(rep.snaps.iter().any(|(n, _, _)| n == "killed_covered"));
    assert!(rep.snaps.iter().any(|(n, _, _)| n == "serious_stretcher"));
}

/// People hit together stop at almost the same spot; each is drawn apart
/// from the others (near where they stopped) so all of them can be seen.
#[test]
fn people_hurt_together_are_drawn_apart() {
    use ec_sim::World;
    let rep = t31g4::report(t31g4::SEED);
    let (_, _, save) = rep
        .snaps
        .iter()
        .find(|(n, _, _)| n == "three_down")
        .expect("a save of the three down");
    let w = World::load_string(save).expect("load");
    let s = scene::scenes(&w);
    let c = &s[0].casualties;
    assert!(c.len() >= 3, "{} drawn", c.len());
    for (i, a) in c.iter().enumerate() {
        for b in &c[i + 1..] {
            let d = ((a.pos.x - b.pos.x).powi(2) + (a.pos.y - b.pos.y).powi(2)).sqrt();
            assert!(
                d >= scene::APART_M,
                "{:?} and {:?} {d:.2} m apart",
                a.actor,
                b.actor
            );
        }
    }
}

/// The picture of the crew is taken once a crew is beside the one hit, not
/// when the police first stop.
#[test]
fn the_crew_picture_has_a_crew_beside_the_one_hit() {
    use ec_sim::World;
    let rep = t31g4::report(t31g4::SEED);
    for (name, _, save) in rep.snaps.iter().filter(|(n, _, _)| n.ends_with("_crew")) {
        let w = World::load_string(save).expect("load");
        let s = scene::scenes(&w);
        assert!(
            s.iter()
                .flat_map(|s| s.crew.iter())
                .any(|c| c.kneeling && c.with.is_some()),
            "{name}: no crew beside anyone"
        );
    }
}

/// Nobody is drawn under the vehicle that hit them (it stops where it
/// stops; the one hit is drawn clear of it).
#[test]
fn nobody_is_drawn_under_the_vehicle() {
    use ec_placeholder_view::p3;
    use ec_sim::World;
    let rep = t31g4::report(t31g4::SEED);
    for (name, _, save) in &rep.snaps {
        let w = World::load_string(save).expect("load");
        for s in scene::scenes(&w) {
            let c = w.emergency.cases.iter().find(|c| c.id == s.case).unwrap();
            let Some((f, r, _)) = w.vehicle_body_at(c.vehicle, w.tick) else {
                continue;
            };
            for x in &s.casualties {
                let d = scene::from_segment(x.pos, p3(f), p3(r));
                assert!(
                    d >= scene::CLEAR_OF_VEHICLE_M,
                    "{name}: {:?} {d:.2} m from the vehicle",
                    x.actor
                );
            }
        }
    }
}

/// One animal rescue van sees to every dog of a case (the simulation sends
/// one per case); its driver kneels beside a dog that is hurt, before one
/// kept there unhurt.
#[test]
fn the_animal_rescue_driver_kneels_by_the_hurt_dog() {
    use ec_sim::emergency::Casualty;
    use ec_sim::model::Actor;
    use ec_sim::World;
    use ec_sim_core::ids::DogId;
    use ec_sim_core::PosMm;
    let rep = t31g4::report(t31g4::SEED);
    let (_, _, save) = rep
        .snaps
        .iter()
        .find(|(n, _, _)| n == "dog_hurt_crew")
        .expect("a save of the dog seen to");
    let mut w = World::load_string(save).expect("load");
    let hurt = scene::scenes(&w)[0]
        .casualties
        .iter()
        .find(|x| matches!(x.actor, Actor::Dog(_)))
        .map(|x| x.actor)
        .unwrap();
    // Another dog, unhurt, kept at the scene: listed first in the case.
    let other = (0..w.dogs.len() as u32)
        .map(DogId)
        .find(|d| Actor::Dog(*d) != hurt)
        .unwrap();
    let c = &mut w.emergency.cases[0];
    let at = c.casualties[0].pos;
    c.casualties.insert(
        0,
        Casualty {
            actor: Actor::Dog(other),
            incident: None,
            hurt: Hurt::Unhurt,
            state: CasState::Down,
            pos: PosMm::new(at.x + 6_000, at.y, at.z),
            unit: None,
            until: 0,
        },
    );
    let s = scene::scenes(&w);
    let driver = s[0]
        .crew
        .iter()
        .find(|c| c.role == Role::AnimalRescue)
        .expect("the driver out");
    assert_eq!(driver.with, Some(hurt));
}
