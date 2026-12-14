//! Injuries and the emergency response (SYS-27 COL-02/03, T-31 G2 part 1).

use ec_sim::emergency::{risk, Hurt, Service};
use ec_sim::model::*;
use ec_sim::t31g2::{self, Act, Plan, Split};
use ec_sim::*;
use ec_sim_core::time::{TICKS_PER_DAY, TICKS_PER_MINUTE};

const MIN: u64 = TICKS_PER_MINUTE;

#[test]
fn t31_g2_every_check_passes() {
    let rep = t31g2::report(t31g2::SEED);
    let failed: Vec<String> = rep
        .checks
        .iter()
        .filter(|c| !c.pass)
        .map(|c| format!("{}: {}", c.name, c.detail))
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
    assert_eq!(rep.checks.len(), 23);
}

#[test]
fn harm_is_off_until_switched_on_and_is_journaled() {
    let mut w = World::blank(7);
    assert!(!w.emergency.harm);
    assert!(w.emergency.responders.is_empty());
    w.submit(Command::SetHarm { on: true }).unwrap();
    assert!(w.emergency.harm);
    assert_eq!(w.emergency.responders.len(), 4);
    // Saved and loaded: the same.
    let s = w.save_string();
    let back = World::load_string(&s).unwrap();
    assert_eq!(back.save_string(), s);
    assert!(back.emergency.harm);
    // Off again: the vehicles stay (cases already open carry on).
    w.submit(Command::SetHarm { on: false }).unwrap();
    assert!(!w.emergency.harm);
    assert_eq!(w.emergency.responders.len(), 4);
}

#[test]
fn the_odds_rise_with_speed_and_age() {
    let mut last = (0, 0);
    for mph in (5..=60).step_by(5) {
        let v = mph * 1_609_344 / 3600;
        let r = risk(v, Some(30));
        assert!(r.0 >= last.0 && r.1 >= last.1, "{mph} mph");
        assert!(r.1 <= r.0, "death no likelier than serious injury");
        let old = risk(v, Some(80));
        assert!(old.0 >= r.0 && old.1 >= r.1);
        last = r;
    }
    // Walking pace: almost never serious.
    assert!(risk(1_400, Some(30)).0 < 50);
}

/// A serious injury saved at every stage of the response and loaded again
/// gives the same world as running straight through.
#[test]
fn saves_at_every_stage_give_the_same_world() {
    let g = t31g2::build(t31g2::SEED);
    let (_, robin, tc) = g.hit;
    let t_hit = tc - 3;
    let plan = Plan {
        name: "serious",
        what: "",
        harm: true,
        scripted: vec![Hurt::Serious],
        acts: vec![(t_hit, Act::StepOut(vec![Actor::Resident(robin)]))],
        peek: None,
        end: t_hit + 11 * TICKS_PER_DAY,
    };
    let straight = t31g2::play(&g, &plan, &Split::Jump);
    // Just after the impact, the call, mobilising, on the county road, on
    // the village roads, at the scene, on the way to hospital, handing over,
    // in hospital.
    let at: Vec<u64> = [
        1,
        61,
        2 * MIN,
        8 * MIN,
        17 * MIN,
        30 * MIN,
        50 * MIN,
        62 * MIN,
        TICKS_PER_DAY,
    ]
    .iter()
    .map(|d| t_hit + d)
    .collect();
    let saved = t31g2::play(&g, &plan, &Split::Saves(at));
    assert_eq!(straight.hash, saved.hash);
    assert!(straight.violations.is_empty(), "{:?}", straight.violations);
    // The incident list says what the impact did.
    let lines = straight.w.incident_lines();
    assert!(
        lines.iter().any(|l| l.contains("impact: serious injury")),
        "{lines:?}"
    );
}

/// Older saves (before Section 14) load with harm off and nothing else.
#[test]
fn older_saves_load_with_harm_off() {
    let s = include_str!("fixtures/v2_s9_green_man_wait.ecsave");
    let w = World::load_string(s).unwrap();
    assert!(!w.emergency.harm);
    assert!(w.emergency.cases.is_empty());
    assert!(!w.save_string().lines().any(|l| l.starts_with("emergency ")));
}

/// Works that close the scene's own section of road hold the services at
/// the edge of the village until it opens, like any other closure.
#[test]
fn a_closed_scene_section_holds_the_services_until_it_opens() {
    let g = t31g2::build(t31g2::SEED);
    let (_, robin, tc) = g.hit;
    let t_hit = tc - 3;
    let mut plan = Plan {
        name: "serious, scene closed",
        what: "",
        harm: true,
        scripted: vec![Hurt::Serious],
        acts: vec![(t_hit, Act::StepOut(vec![Actor::Resident(robin)]))],
        peek: None,
        end: t_hit + 2 * MIN,
    };
    let first = t31g2::play(&g, &plan, &Split::Jump);
    let edge = first.w.emergency.cases[0].scene.edge;
    plan.acts.push((t_hit + 30, Act::Works(edge, 120)));
    plan.end = t_hit + 5 * 60 * MIN;
    let run = t31g2::play(&g, &plan, &Split::Jump);
    let opened = t_hit + 30 + 120 * MIN;
    let c = &run.w.emergency.cases[0];
    assert!(
        c.notes
            .iter()
            .any(|n| n.text.contains("held at the boundary")),
        "{:?}",
        c.notes
    );
    for n in &c.needs {
        let at = n.arrived.expect("arrived");
        assert!(
            at >= opened,
            "{:?} arrived before the road opened",
            n.service
        );
    }
    assert!(c.scene.cleared.is_some());
    assert!(run.violations.is_empty(), "{:?}", run.violations);
}

/// Someone badly hurt with their dog on a lead: the animal rescue van, which
/// can finish before the ambulance takes them away, collects the dog, and
/// the scene clears.
#[test]
fn a_dog_with_someone_badly_hurt_is_collected_and_the_scene_clears() {
    let mut g = t31g2::build(t31g2::SEED);
    let (_, owner) = g.f.north[9];
    let dog = g.f.dog;
    g.f.w.dogs[dog.index()].with = Some(owner);
    let plan = Plan {
        name: "serious, with a dog",
        what: "",
        harm: true,
        scripted: vec![Hurt::Serious],
        acts: vec![(g.dog_t, Act::StepOut(vec![Actor::Resident(owner)]))],
        peek: None,
        end: g.dog_t + 3 * 60 * MIN,
    };
    let run = t31g2::play(&g, &plan, &Split::Jump);
    let w = &run.w;
    let c = &w.emergency.cases[0];
    assert!(
        c.needs.iter().any(|n| n.service == Service::AnimalRescue),
        "{:?}",
        c.needs
    );
    assert!(c.scene.cleared.is_some(), "{:?}", c.notes);
    assert!(!w.is_down(Actor::Dog(dog)));
    // Collected before the ambulance took their person, and taken home.
    assert!(c.notes.iter().any(|n| n.text.contains("collected")));
    assert!(!w.dog_away(dog));
    assert!(matches!(w.resident(owner).state, ResState::Care { .. }));
    assert!(run.violations.is_empty(), "{:?}", run.violations);
}

/// Section 65 (found by the G4 integrated run, day 15: Sidney Ellery and
/// Ivy, 8, hit on the way to the shop): a parent badly hurt and their
/// child slightly, with the other parent at home. The crew treat the child
/// at the scene, but do not let them walk on alone while their parent is
/// taken to hospital: they take the child to the family, and the child is
/// never without a grown-up.
#[test]
fn a_child_treated_at_the_scene_is_taken_to_their_family() {
    let g = t31g2::build(t31g2::SEED);
    let (parent, other, child) = (g.family[0], g.family[1], g.family[2]);
    let plan = Plan {
        name: "parent serious, child minor",
        what: "",
        harm: true,
        scripted: vec![Hurt::Serious, Hurt::Minor],
        acts: vec![(
            g.family_t,
            Act::StepOut(vec![Actor::Resident(parent), Actor::Resident(child)]),
        )],
        peek: None,
        end: g.family_t + 4 * 60 * MIN,
    };
    let run = t31g2::play(&g, &plan, &t31g2::Split::Seconds);
    let w = &run.w;
    let c = &w.emergency.cases[0];
    let hurt = |r| {
        c.casualties
            .iter()
            .find(|x| x.actor == Actor::Resident(r))
            .map(|x| x.hurt)
    };
    assert_eq!(hurt(parent), Some(Hurt::Serious), "{:?}", c.notes);
    assert_eq!(hurt(child), Some(Hurt::Minor), "{:?}", c.notes);
    assert!(matches!(w.resident(parent).state, ResState::Care { .. }));
    // Not sent on their way alone while their parent was still down: the
    // crew took them to the family.
    let name = &w.resident(child).name;
    assert!(
        !c.notes.iter().any(|n| n
            .text
            .contains(&format!("{name} at the scene; they went on their way"))),
        "{:?}",
        c.notes
    );
    assert!(
        c.notes
            .iter()
            .any(|n| n.text.contains(&format!("took {name} to their family"))),
        "{:?}",
        c.notes
    );
    assert!(
        c.notes
            .iter()
            .any(|n| n.text.contains(&format!("{name} handed to their family"))),
        "{:?}",
        c.notes
    );
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    // With the other parent, at home.
    let home = w.resident(child).home;
    assert_eq!(w.resident(child).state, ResState::At(home), "{:?}", c.notes);
    assert_eq!(w.resident(other).state, ResState::At(home));
}
