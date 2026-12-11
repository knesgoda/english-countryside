//! Going round a collision and help from the next county (SYS-27 COL-03,
//! T-31 G2 part 3).

use ec_sim::emergency::Hurt;
use ec_sim::geo::EdgeKind;
use ec_sim::model::*;
use ec_sim::t31g2::{self, play, Act, Plan, Split};
use ec_sim::t31g2c;
use ec_sim::*;
use ec_sim_core::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};

#[test]
fn t31_g2c_every_check_passes() {
    let rep = t31g2c::report(t31g2::SEED);
    let failed: Vec<String> = rep
        .checks
        .iter()
        .filter(|c| !c.pass)
        .map(|c| format!("{}: {}", c.name, c.detail))
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
    assert_eq!(rep.checks.len(), 10);
}

/// Works start on a little street nowhere near while the ambulance and
/// police are at the scene. The crews still finish, and the scene clears
/// (before, the change of roads called off the crews' own timers and the
/// scene stayed open for good).
#[test]
fn a_road_change_while_the_crews_are_at_the_scene_does_not_stop_them_finishing() {
    let g = t31g2::build(t31g2::SEED);
    let little = {
        let gr = &g.f.w.graph;
        gr.edges
            .iter()
            .find(|e| {
                !e.removed
                    && e.kind == EdgeKind::Street
                    && gr.node(e.a).pos.y == -40_000
                    && gr.node(e.b).pos.y == -40_000
            })
            .map(|e| e.id)
            .expect("a little street")
    };
    let t_hit = g.hit.2 - 3;
    let plan = Plan {
        name: "works",
        what: "",
        harm: true,
        scripted: vec![Hurt::Serious],
        acts: vec![
            (t_hit, Act::StepOut(vec![Actor::Resident(g.hit.1)])),
            (t_hit + 25 * TICKS_PER_MINUTE, Act::Works(little, 10)),
        ],
        peek: None,
        end: t_hit + 3 * TICKS_PER_HOUR,
    };
    let run = play(&g, &plan, &Split::Jump);
    let c = &run.w.emergency.cases[0];
    assert!(c.needs.iter().all(|n| n.arrived.is_some()));
    assert!(c
        .needs
        .iter()
        .all(|n| n.arrived.unwrap() < t_hit + 25 * TICKS_PER_MINUTE));
    assert!(c.scene.cleared.is_some(), "{:#?}", c.notes);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
}

/// A save from Section 15 (Jo in custody) loads with no help from the next
/// county and nobody gone round, and runs on for days.
#[test]
fn a_save_from_section_15_runs_on() {
    let s = include_str!("fixtures/v4_s15_custody.ecsave");
    let mut w = World::load_string(s).unwrap();
    assert!(w.aid.units.is_empty());
    assert!(w.detours.went_round.is_empty());
    let t = w.tick + 2 * TICKS_PER_DAY;
    w.run_until(t);
    assert!(!w
        .save_string()
        .lines()
        .any(|l| l.starts_with("aid ") || l.starts_with("detours ")));
    let v = w.check_invariants();
    assert!(v.is_empty(), "{v:?}");
}
