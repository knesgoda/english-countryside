//! Section 63: the collision scene as drawn (T-31 at G4).

use ec_placeholder_view::scene::{self, pose, Pose, Role};
use ec_placeholder_view::t31g4;
use ec_sim::emergency::{CasState, Hurt, Service, TREAT_SERIOUS};

#[test]
fn each_state_is_shown_without_injury() {
    use CasState::*;
    // Hit and hurt: a minor injury sits up; a serious one lies until the
    // crew have been at work half their time, then is on the stretcher.
    assert_eq!(pose(Hurt::Minor, Down, false, true, None, false), Some(Pose::Sitting));
    assert_eq!(pose(Hurt::Serious, Down, false, true, None, false), Some(Pose::Lying));
    assert_eq!(
        pose(Hurt::Serious, Down, false, true, Some(TREAT_SERIOUS / 2 - 1), false),
        Some(Pose::Lying)
    );
    assert_eq!(
        pose(Hurt::Serious, Down, false, true, Some(TREAT_SERIOUS / 2), false),
        Some(Pose::OnStretcher)
    );
    // A dog lies, hurt a little or badly; never on a stretcher.
    assert_eq!(pose(Hurt::Minor, Down, true, true, None, false), Some(Pose::Lying));
    assert_eq!(
        pose(Hurt::Serious, Down, true, true, Some(TREAT_SERIOUS), false),
        Some(Pose::Lying)
    );
    // Not hit (staying with someone, or a dog left at the scene).
    assert_eq!(pose(Hurt::Unhurt, Down, false, false, None, false), Some(Pose::Kneeling));
    assert_eq!(pose(Hurt::Unhurt, Down, true, false, None, false), Some(Pose::Kneeling));
    // Died: lying still until a crew has seen them, then covered.
    assert_eq!(pose(Hurt::Fatal, Died, false, true, None, false), Some(Pose::Lying));
    assert_eq!(pose(Hurt::Fatal, Died, false, true, None, true), Some(Pose::Covered));
    // Anywhere else (aboard, in hospital, home, on their way): not at the
    // scene.
    for s in [OnTheirWay, Aboard, Away, Waiting, Home] {
        assert_eq!(pose(Hurt::Serious, s, false, true, None, true), None, "{s:?}");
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
