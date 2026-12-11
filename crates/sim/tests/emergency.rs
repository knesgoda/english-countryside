//! Injuries and the emergency response (SYS-27 COL-02/03, T-31 G2 part 1).

use ec_sim::emergency::{risk, Hurt};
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
