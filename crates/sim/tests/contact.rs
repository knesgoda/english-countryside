//! People, dogs and vehicles in the same space (SYS-27 COL-01, T-31 G1):
//! where bodies are on the ground, the swept contact check, drivers braking
//! and waiting, dogs going out with their people, and old saves.

use ec_sim::model::*;
use ec_sim::t31;
use ec_sim::*;
use ec_sim_core::time::TICKS_PER_MINUTE;
use ec_sim_core::Tick;

const MIN: Tick = TICKS_PER_MINUTE;
const S9_SAVE: &str = include_str!("fixtures/v2_s9_green_man_wait.ecsave");

fn fixture() -> t31::Fixture {
    t31::build(t31::T31_SEED)
}

#[test]
fn t31_every_check_passes() {
    let rep = t31::report(t31::T31_SEED);
    let failed: Vec<String> = rep
        .checks
        .iter()
        .filter(|c| !c.pass)
        .map(|c| format!("{}: {}", c.name, c.detail))
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
    assert_eq!(rep.checks.len(), 12);
}

#[test]
fn walkers_keep_to_the_side_of_their_door() {
    let f = fixture();
    let mut w = f.w.clone();
    // From the cottage under the bridge (south of its little street) to the
    // one north of the other: over each little street to the footpath and
    // off it, and under the bridge on the ground (no crossing of the road
    // above).
    w.walk_now(f.under.0, f.under.1, &[]).unwrap();
    let ResState::Walking(t) = &w.resident(f.under.0).state else {
        panic!("walking")
    };
    let plan = w.walk_plan(&t.route);
    assert_eq!(plan.kerbs.len(), 2, "{:?}", plan.kerbs);
    assert!(plan
        .kerbs
        .iter()
        .all(|k| k.path.iter().all(|p| p.y.abs() > 30_000)));
    assert!(
        plan.knots.iter().all(|k| k.1.z == 0),
        "under the bridge, on the ground"
    );
    // Over the footbridge: at the deck's height above the road.
    let mut w = f.w.clone();
    w.walk_now(f.over.0, f.over.1, &[]).unwrap();
    let ResState::Walking(t) = &w.resident(f.over.0).state else {
        panic!("walking")
    };
    let plan = w.walk_plan(&t.route);
    let top = plan.knots.iter().find(|k| k.1.y.abs() < 10_000).unwrap();
    assert!(top.1.z >= 4_500, "on the footbridge: {:?}", top.1);
    // A cottage on the north side of the street to one on the south side:
    // one crossing of the street, away from any junction.
    let (_, a) = f.north[3];
    let (_, b) = f.south[6];
    let home_b = w.resident(b).home;
    let mut w = f.w.clone();
    w.walk_now(a, home_b, &[]).unwrap();
    let ResState::Walking(t) = &w.resident(a).state else {
        panic!("walking")
    };
    let plan = w.walk_plan(&t.route);
    assert_eq!(plan.kerbs.len(), 1, "{:?}", plan.kerbs);
    let k = &plan.kerbs[0];
    assert!(k.junction.is_none() && k.street.is_some());
    // From the north pavement to the south one.
    assert!(k.path.first().unwrap().y > 0 && k.path.last().unwrap().y < 0);
}

#[test]
fn a_car_waiting_at_the_stop_line_stands_behind_it() {
    // The busy crossroads under traffic lights at its busiest: each car at
    // the head of a queue has its front 6 m back from the junction's
    // centre, in its lane 2 m left of the centre line.
    let f = ec_sim::t30::crossroads(ec_sim::t30::T30_SEED);
    let o = ec_sim::t30::run(&f, ec_sim::t30::Control::Lights, None);
    let (_, w) = ec_sim::t30::run_world(&f, ec_sim::t30::Control::Lights, None, Some(o.busiest.0));
    let node = w.junctions.junctions[f.j.index()].node;
    let c = w.graph.node(node).pos;
    let jt = w.traffic.at(f.j).unwrap();
    let mut heads = 0;
    for a in &w.junctions.junctions[f.j.index()].approaches {
        let Some(id) = jt.queue(*a).first() else {
            continue;
        };
        let (front, _, _) = w.vehicle_body_at(*id, w.tick).unwrap();
        let (dx, dy) = (front.x - c.x, front.y - c.y);
        let ap = w.junctions.approach(*a);
        // Along the approach (its direction points out of the junction).
        let along = (dx * ap.dir.0 + dy * ap.dir.1) / 1000;
        let side = (dx * ap.dir.1 - dy * ap.dir.0).abs() / 1000;
        assert_eq!(along, ec_sim::traffic::STOP_BACK_MM, "{id:?} at {front:?}");
        assert_eq!(side, ec_sim::bodies::LANE_MM, "{id:?} at {front:?}");
        heads += 1;
    }
    assert!(heads > 0);
}

#[test]
fn a_driver_waits_for_someone_else_still_in_the_road() {
    // The car stops short of one person; while it stands someone walks out
    // from across the road into its side, and stays out a little longer
    // than the first. The car does not move off into them.
    let rep = t31::report(t31::T31_SEED);
    let harmless = rep.outcomes.iter().find(|o| o.name == "Harmless").unwrap();
    assert_eq!(harmless.incidents.len(), 1);
    assert!(harmless.incidents[0].harmless);
    // And the car got to the towns in the end.
    assert!(harmless.arrived.is_some());
    // Nothing else touched in any scenario but the ones meant to.
    let touched: Vec<&str> = rep
        .outcomes
        .iter()
        .filter(|o| !o.incidents.is_empty())
        .map(|o| o.name.as_str())
        .collect();
    assert_eq!(
        touched,
        vec![
            "No time to stop",
            "Braking hard",
            "Dog out of its garden",
            "Harmless"
        ]
    );
}

#[test]
fn a_dog_goes_out_with_its_person_and_stays_home_without_them() {
    let f = fixture();
    let mut w = f.w.clone();
    let (_, owner) = f.north[9];
    let h = w.resident(owner).household;
    assert_eq!(w.dog_at_home(h), Some(f.dog));
    // A visit along the street: the dog goes too, on its lead behind them.
    let (_, other) = f.north[2];
    let dest = w.resident(other).home;
    w.walk_now(owner, dest, &[]).unwrap();
    assert_eq!(w.dog_with(owner), Some(f.dog));
    let t = w.tick + 20;
    w.run_until(t);
    let me = w.walker_body_at(owner, w.tick).unwrap();
    let dog = w.dog_pos_at(f.dog, w.tick).unwrap();
    let gap = me.dist_mm(dog);
    assert!(gap <= 1_000, "the dog is {gap} mm from them");
    // There and back home: the dog is in again.
    let limit = w.tick + 30 * MIN;
    while !matches!(w.resident(owner).state, ResState::At(p) if p == dest) && w.tick < limit {
        let t = w.tick + 1;
        w.run_until(t);
    }
    w.walk_now(owner, w.resident(owner).home, &[]).unwrap();
    while !matches!(w.resident(owner).state, ResState::At(p) if p == w.resident(owner).home)
        && w.tick < limit
    {
        let t = w.tick + 1;
        w.run_until(t);
    }
    assert_eq!(w.dog_at_home(h), Some(f.dog));
    assert!(w.dogs[f.dog.index()].with.is_none());
    assert!(w.contact_violations().is_empty());
}

#[test]
fn a_contact_survives_a_save() {
    // Save just after the contact in "No time to stop": the incident and
    // everything else come back exactly.
    let f = fixture();
    let rep = t31::report(t31::T31_SEED);
    let first = rep.outcomes[0].incidents[0].clone();
    let mut w = f.w.clone();
    w.drive_now(f.driver, f.dest).unwrap();
    let t = first.at - 3;
    w.run_until(t);
    let Actor::Resident(who) = first.actor else {
        panic!("a person")
    };
    w.fault_into_road(
        Actor::Resident(who),
        ec_sim::bodies::LANE_MM,
        t31::STEP_SPEED,
        3,
    )
    .unwrap();
    w.run_until(first.at + 2);
    assert_eq!(w.contact.incidents.len(), 1);
    let saved = w.save_string();
    let back = World::load_string(&saved).unwrap();
    assert_eq!(back.contact, w.contact);
    assert_eq!(back.state_hash(), w.state_hash());
    assert_eq!(back.save_string(), saved);
}

#[test]
fn a_save_from_before_bodies_loads_with_people_waiting_at_the_kerb() {
    // Written by Section 9 (people waiting for the green man at the
    // crossroads): their crossings are laid out on the ground on loading,
    // and they cross and arrive with nobody touched.
    let mut w = World::load_string(S9_SAVE).expect("an older save loads");
    assert!(w.walkers.tracking);
    let waiting = w.walkers.walkers.iter().filter(|x| x.held).count();
    assert!(waiting > 0, "people waiting at the kerb");
    for x in &w.walkers.walkers {
        for k in &x.kerbs {
            assert!(k.path.len() >= 2, "{:?}: a crossing on the ground", x.who);
        }
    }
    let end = w.tick + 20 * MIN;
    w.run_until(end);
    assert!(w.contact.incidents.is_empty(), "{:?}", w.incident_lines());
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
    // Saved again, it is a Section 10 save, the same on a second load.
    let s = w.save_string();
    assert_eq!(World::load_string(&s).unwrap().state_hash(), w.state_hash());
}

#[test]
fn nothing_is_kept_until_vehicles_matter() {
    // A village with no vehicles keeps no contact records at all.
    let (mut w, _) = ec_sim::t05::build(ec_sim::t05::T05_SEED);
    w.run_until(ec_sim_core::time::at(2, 0, 0));
    assert_eq!(w.contact, Contact::default());
    assert!(!w.save_string().contains("contact"));
}

/// The same world advanced `span` ticks in one jump and a tick at a time.
fn both_ways(w: &World, span: Tick) -> (World, World) {
    let end = w.tick + span;
    let mut jump = w.clone();
    jump.run_until(end);
    let mut ticks = w.clone();
    while ticks.tick < end {
        let t = ticks.tick + 1;
        ticks.run_until(t);
    }
    (jump, ticks)
}

#[test]
fn a_walk_over_the_footbridge_ends_the_same_however_the_run_is_split() {
    // Someone crossing over the road on the footbridge goes into and out of
    // the road's reach; once they are past it nothing of it is kept,
    // whether the run was one jump or a tick at a time.
    let f = fixture();
    let mut w = f.w.clone();
    w.drive_now(f.driver, f.dest).unwrap();
    w.walk_now(f.over.0, f.over.1, &[]).unwrap();
    let (jump, ticks) = both_ways(&w, 80);
    assert_eq!(jump.contact, ticks.contact);
    assert_eq!(jump.state_hash(), ticks.state_hash());
}

#[test]
fn a_step_checks_for_contact_as_far_as_running_to_the_next_tick() {
    // The game steps a tick at a time; the headless runs jump. Both end
    // with the same checks done and the same world.
    let f = fixture();
    let mut w = f.w.clone();
    w.drive_now(f.driver, f.dest).unwrap();
    let end = w.tick + 2;
    let mut stepped = w.clone();
    stepped.step();
    stepped.step();
    let mut ran = w.clone();
    ran.run_until(end);
    assert_eq!(stepped.tick, ran.tick);
    assert_eq!(stepped.contact, ran.contact);
    assert_eq!(stepped.state_hash(), ran.state_hash());
}

#[test]
fn a_watched_area_finds_a_vehicle_that_passes_through_between_events() {
    // Someone stands in the road in a watched area while the car comes
    // along the street: the contact is found whether the run jumps over
    // the quiet seconds or goes a tick at a time.
    let f = fixture();
    let mut w = f.w.clone();
    let (x, who) = f.north[6];
    w.watch_area(ec_sim_core::PosMm::new(x * 1000, 0, 0), 10_000);
    w.fault_into_road(
        Actor::Resident(who),
        ec_sim::bodies::LANE_MM,
        t31::STEP_SPEED,
        300,
    )
    .unwrap();
    w.drive_now(f.driver, f.dest).unwrap();
    let (jump, ticks) = both_ways(&w, 200);
    assert_eq!(
        jump.incident_lines(),
        ticks.incident_lines(),
        "one jump against a tick at a time"
    );
    assert_eq!(jump.state_hash(), ticks.state_hash());
}
