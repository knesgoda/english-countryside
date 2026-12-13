//! The junction editor (Section 53, T-30 G3 with T-31 G3): every control at
//! a junction changes together or not at all, refused plans say why and
//! change nothing, undo puts back exactly what was there, road edits keep
//! what still applies and flag what needs a look, and the preview's
//! estimate is what then happens when nothing else changes.

use ec_sim::geo::{CrossingKind, EdgeKind, Sign};
use ec_sim::jedit::*;
use ec_sim::model::*;
use ec_sim::t30::{self, Fixture};
use ec_sim::*;
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};

const MIN: Tick = TICKS_PER_MINUTE;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn arm(w: &World, j: JunctionId, f: impl Fn((i64, i64)) -> bool) -> ApproachId {
    *w.junctions.junctions[j.index()]
        .approaches
        .iter()
        .find(|a| f(w.junctions.approach(**a).dir))
        .unwrap()
}

fn south(w: &World, j: JunctionId) -> ApproachId {
    arm(w, j, |d| d.1 < -900)
}
fn north(w: &World, j: JunctionId) -> ApproachId {
    arm(w, j, |d| d.1 > 900)
}
fn east(w: &World, j: JunctionId) -> ApproachId {
    arm(w, j, |d| d.0 > 900)
}
fn west(w: &World, j: JunctionId) -> ApproachId {
    arm(w, j, |d| d.0 < -900)
}

fn turn(w: &World, j: JunctionId, from: ApproachId, to: ApproachId) -> MovementId {
    w.junctions
        .live_movements(j)
        .find(|x| x.from == from && x.to == to)
        .unwrap()
        .id
}

fn crossing(w: &World, a: ApproachId) -> CrossingId {
    w.junctions.crossing_on(a).unwrap().id
}

/// The crossroads at 03:30 on day 1, before the peak.
fn crossroads() -> (Fixture, World) {
    let f = t30::crossroads(t30::T30_SEED);
    let mut w = f.w.clone();
    w.run_until(at(1, 3, 30));
    (f, w)
}

/// Everything about the controls at `j` and the roads.
fn controls(w: &World) -> String {
    format!(
        "{:?}|{:?}|{:?}|{:?}",
        w.junctions, w.traffic.lights, w.graph.turn_bans, w.jedits
    )
}

#[test]
fn a_fresh_junction_is_on_its_defaults_and_an_unchanged_plan_is_refused() {
    let (f, mut w) = crossroads();
    let p = w.junction_plan(f.j).unwrap();
    assert_eq!(Some(p.clone()), w.default_plan(f.j));
    assert_eq!(p.signs.len(), 4);
    assert_eq!(p.crossings.len(), 4);
    assert!(p.banned.is_empty() && !p.lights);
    let before = controls(&w);
    let r = w.submit(Command::EditJunction { plan: p });
    assert_eq!(
        r.unwrap_err(),
        "nothing to change: that is what the junction has now"
    );
    assert_eq!(controls(&w), before);
}

#[test]
fn every_control_changes_together_without_rebuilding_roads() {
    let (f, mut w) = crossroads();
    let j = f.j;
    let roads = w.graph.clone();
    let ids = (
        w.junctions.junctions.len(),
        w.junctions.approaches.len(),
        w.junctions.movements.len(),
        w.junctions.crossings.len(),
    );
    let (s, e, n) = (south(&w, j), east(&w, j), north(&w, j));
    let right = turn(&w, j, s, e);
    let mut p = w.junction_plan(j).unwrap();
    p.set_sign(s, Sign::Stop);
    p.set_crossing(crossing(&w, e), CrossingKind::Zebra);
    p.set_crossing(crossing(&w, n), CrossingKind::Signal);
    p.set_banned(right, true);
    let msg = w.submit(Command::EditJunction { plan: p.clone() }).unwrap();
    assert!(msg.contains("from Give Way to Stop"), "{msg}");
    assert!(
        msg.contains("from unmarked crossing to zebra crossing"),
        "{msg}"
    );
    assert!(msg.contains("right turn"), "{msg}");
    assert_eq!(w.junction_plan(j).unwrap(), p);
    assert!(w.junctions.junctions[j.index()].manual);
    // No road was rebuilt, no record renumbered.
    assert_eq!(w.graph.nodes, roads.nodes);
    assert_eq!(w.graph.edges, roads.edges);
    assert_eq!(
        ids,
        (
            w.junctions.junctions.len(),
            w.junctions.approaches.len(),
            w.junctions.movements.len(),
            w.junctions.crossings.len(),
        )
    );
    // The ban reached the graph.
    assert_eq!(w.graph.turn_bans.len(), 1);
    // The edit started a watch.
    let watch = w.watched(j).unwrap();
    assert_eq!((watch.edits, watch.now.from), (1, w.tick));
}

#[test]
fn refused_plans_say_why_and_change_nothing() {
    let (f, mut w) = crossroads();
    let j = f.j;
    let (s, e, n, wst) = (south(&w, j), east(&w, j), north(&w, j), west(&w, j));
    let base = w.junction_plan(j).unwrap();
    let before = controls(&w);
    let try_plan = |w: &mut World, p: JunctionPlan, want: &str| {
        let r = w.submit(Command::EditJunction { plan: p });
        let e = r.unwrap_err();
        assert!(e.contains(want), "{e} (wanted {want})");
    };
    // Three arms with priority.
    let mut p = base.clone();
    p.set_sign(s, Sign::None);
    try_plan(&mut w, p, "3 arms would have priority");
    // A zebra at traffic lights.
    let mut p = base.clone();
    p.set_lights(true);
    p.set_crossing(crossing(&w, e), CrossingKind::Zebra);
    try_plan(&mut w, p, "a zebra cannot be part of traffic lights");
    // A plan without lights.
    let mut p = base.clone();
    p.min_green = 10;
    try_plan(&mut w, p, "a signal plan needs traffic lights");
    // Green times out of range, and the wrong way round.
    let mut p = base.clone();
    p.set_lights(true);
    p.max_green = 200;
    try_plan(&mut w, p, "green times must be 5 to 120 seconds");
    let mut p = base.clone();
    p.set_lights(true);
    p.min_green = 40;
    p.max_green = 20;
    try_plan(&mut w, p, "the longest green cannot be shorter");
    // No way out of an arm.
    let mut p = base.clone();
    for t in [e, n, wst] {
        p.set_banned(turn(&w, j, s, t), true);
    }
    try_plan(&mut w, p, "no way out of");
    // A plan for the junction as it was before a road changed it.
    let mut p = base.clone();
    p.signs.pop();
    try_plan(&mut w, p, "has changed since this plan was made");
    assert_eq!(controls(&w), before);
}

#[test]
fn a_ban_that_cuts_off_homes_refuses_the_whole_plan() {
    // The rural T: banning both turns into the main road from the lane
    // towards the towns leaves... the lane's homes with only the turn away
    // from the towns; ban that and the way back too.
    let f = t30::rural(t30::T30_SEED);
    let mut w = f.w.clone();
    w.run_until(at(1, 3, 30));
    let j = f.j;
    let (s, e, wst) = (south(&w, j), east(&w, j), west(&w, j));
    let mut p = w.junction_plan(j).unwrap();
    p.set_sign(s, Sign::Stop);
    p.set_crossing(crossing(&w, e), CrossingKind::Zebra);
    // Into the lane from the towns, and out of it towards them.
    p.set_banned(turn(&w, j, e, s), true);
    p.set_banned(turn(&w, j, s, e), true);
    let _ = wst;
    let before = controls(&w);
    let cash = w.finance.parish.cash_p;
    let r = w.submit(Command::EditJunction { plan: p });
    let err = r.unwrap_err();
    assert!(err.contains("cannot be banned"), "{err}");
    assert!(err.contains("no way"), "{err}");
    // Neither the Stop sign nor the zebra went in.
    assert_eq!(controls(&w), before);
    assert_eq!(w.finance.parish.cash_p, cash);
}

#[test]
fn undo_puts_back_exactly_what_was_there() {
    let (f, mut w) = crossroads();
    let j = f.j;
    let original = w.junction_plan(j).unwrap();
    let undo = w.junction_restore(j).unwrap();
    let mut p = original.clone();
    p.set_sign(south(&w, j), Sign::Stop);
    p.set_lights(true);
    p.min_green = 10;
    p.max_green = 45;
    w.submit(Command::EditJunction { plan: p.clone() }).unwrap();
    assert!(w.traffic.lights(j).is_some());
    w.run_until(w.tick + 5 * MIN);
    let redo = w.junction_restore(j).unwrap();
    let msg = w.submit(undo).unwrap();
    assert!(msg.contains("back on automatic controls"), "{msg}");
    assert_eq!(w.junction_plan(j).unwrap(), original);
    assert!(!w.junctions.junctions[j.index()].manual);
    assert!(w.traffic.lights(j).is_none());
    w.submit(redo).unwrap();
    assert_eq!(w.junction_plan(j).unwrap(), p);
    // The watch kept both windows.
    let watch = w.watched(j).unwrap();
    assert_eq!(watch.edits, 3);
    assert!(watch.before.is_some());
}

#[test]
fn undo_after_a_road_change_is_refused_with_the_reason() {
    let (f, mut w) = crossroads();
    let j = f.j;
    let undo = w.junction_restore(j).unwrap();
    let mut p = w.junction_plan(j).unwrap();
    p.set_sign(south(&w, j), Sign::Stop);
    w.submit(Command::EditJunction { plan: p }).unwrap();
    // The north lane is taken away: the crossroads becomes a T.
    let road = w.junctions.approach(north(&w, j)).road.unwrap();
    w.submit(Command::RemoveRoad { road }).unwrap();
    let e = w.submit(undo).unwrap_err();
    assert!(e.contains("has changed since this plan was made"), "{e}");
}

#[test]
fn road_edits_keep_what_still_applies_and_flag_what_needs_a_look() {
    let (f, mut w) = crossroads();
    let j = f.j;
    let (s, e, n) = (south(&w, j), east(&w, j), north(&w, j));
    let mut p = w.junction_plan(j).unwrap();
    p.set_sign(s, Sign::Stop);
    p.set_crossing(crossing(&w, e), CrossingKind::Zebra);
    p.set_banned(turn(&w, j, n, e), true);
    w.submit(Command::EditJunction { plan: p }).unwrap();
    // A side road off the east arm, 120 m along: the arm is split but is
    // the same arm, with the same zebra; nothing needs a look.
    w.submit(Command::BuildRoad {
        a: m(120, 0),
        b: m(120, 80),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    assert_eq!(east(&w, j), e);
    assert_eq!(
        w.junctions.crossing_on(e).unwrap().kind,
        CrossingKind::Zebra
    );
    assert_eq!(w.junctions.approach(s).sign, Sign::Stop);
    assert!(w.junction_reviews(j).is_empty());
    // The north lane goes: its banned turn goes with it, and that is
    // flagged; the Stop sign and the zebra stay.
    let road = w.junctions.approach(n).road.unwrap();
    w.submit(Command::RemoveRoad { road }).unwrap();
    let r: Vec<String> = w
        .junction_reviews(j)
        .iter()
        .map(|r| r.what.clone())
        .collect();
    assert_eq!(r.len(), 1, "{r:?}");
    assert!(r[0].contains("has gone, with 1 banned turn"), "{r:?}");
    assert_eq!(w.junctions.approach(s).sign, Sign::Stop);
    assert_eq!(
        w.junctions.crossing_on(e).unwrap().kind,
        CrossingKind::Zebra
    );
    // A new arm to the north-east: Give Way, flagged.
    w.submit(Command::BuildRoad {
        a: m(0, 0),
        b: m(150, 150),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    let r: Vec<String> = w
        .junction_reviews(j)
        .iter()
        .map(|r| r.what.clone())
        .collect();
    assert_eq!(r.len(), 2, "{r:?}");
    assert!(
        r[1].contains("a new arm") && r[1].contains("has Give Way"),
        "{r:?}"
    );
    let ne = arm(&w, j, |d| d.0 > 500 && d.1 > 500);
    assert_eq!(w.junctions.approach(ne).sign, Sign::GiveWay);
    assert_eq!(w.junctions.approach(s).sign, Sign::Stop);
    // Looked at, unchanged: the flags clear.
    let now = w.junction_plan(j).unwrap();
    let msg = w.submit(Command::EditJunction { plan: now }).unwrap();
    assert!(msg.contains("looked at"), "{msg}");
    assert!(w.junction_reviews(j).is_empty());
    // And they survive a save while they are up.
    let road = w.junctions.approach(ne).road.unwrap();
    w.submit(Command::RemoveRoad { road }).unwrap();
    assert_eq!(w.junction_reviews(j).len(), 1);
    let back = World::load_string(&w.save_string()).unwrap();
    assert_eq!(back.jedits, w.jedits);
    assert_eq!(back.state_hash(), w.state_hash());
}

#[test]
fn a_junction_that_comes_back_gets_the_automatic_defaults() {
    let (f, mut w) = crossroads();
    let j = f.j;
    let mut p = w.junction_plan(j).unwrap();
    p.set_sign(south(&w, j), Sign::Stop);
    w.submit(Command::EditJunction { plan: p }).unwrap();
    // Take away the north and south lanes: two arms left, no junction.
    for a in [north(&w, j), south(&w, j)] {
        let road = w.junctions.approach(a).road.unwrap();
        w.submit(Command::RemoveRoad { road }).unwrap();
    }
    assert!(w.junctions.junctions[j.index()].removed);
    // Build a lane back: the junction returns with a main road and a lane
    // that gives way (it used to come back with every arm on Give Way).
    w.submit(Command::BuildRoad {
        a: m(0, 0),
        b: m(0, -200),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    assert!(!w.junctions.junctions[j.index()].removed);
    let p = w.junction_plan(j).unwrap();
    let priority = p.signs.iter().filter(|s| s.sign == Sign::None).count();
    assert_eq!(priority, 2, "{p:?}");
    assert_eq!(w.junctions.approach(south(&w, j)).sign, Sign::GiveWay);
}

#[test]
fn a_save_during_an_amber_after_an_edit_carries_on_identically() {
    let (f, mut w) = crossroads();
    let j = f.j;
    let mut p = w.junction_plan(j).unwrap();
    p.set_lights(true);
    for a in [south(&w, j), north(&w, j)] {
        p.set_crossing(crossing(&w, a), CrossingKind::Signal);
    }
    w.submit(Command::EditJunction { plan: p }).unwrap();
    // Drivers from the timetable through the peak.
    let peak = at(1, 4, 0);
    let drive = |w: &mut World, upto: Tick, next: &mut usize| {
        while *next < f.timetable.len() && f.timetable[*next].depart <= upto {
            let t = &f.timetable[*next];
            *next += 1;
            if t.depart > w.tick {
                w.run_until(t.depart);
            }
            let dest = if t.inbound {
                w.resident(t.rid).home
            } else {
                f.region
            };
            let _ = w.drive_now(t.rid, dest);
        }
    };
    let mut next = 0;
    drive(&mut w, peak + 5 * MIN, &mut next);
    // Run on to an amber with vehicles queued.
    let mut guard = 0;
    while !w
        .traffic
        .lights(j)
        .is_some_and(|l| l.state == LightState::Amber)
    {
        w.run_until(w.tick + 1);
        guard += 1;
        assert!(guard < 600, "no amber");
    }
    // Change the plan mid-amber, then save and load.
    let mut p = w.junction_plan(j).unwrap();
    p.min_green = 10;
    p.max_green = 45;
    w.submit(Command::EditJunction { plan: p }).unwrap();
    let mut a = w.clone();
    let mut b = World::load_string(&w.save_string()).unwrap();
    assert_eq!(a.state_hash(), b.state_hash());
    let end = w.tick + 30 * MIN;
    a.run_until(end);
    b.run_until(end);
    assert_eq!(a.state_hash(), b.state_hash());
    assert!(
        a.check_invariants().is_empty(),
        "{:?}",
        a.check_invariants()
    );
    assert!(a.watched(j).unwrap().now.through > 0);
}

#[test]
fn the_preview_changes_nothing_and_its_estimate_is_what_then_happens() {
    let (f, mut w) = crossroads();
    let j = f.j;
    // Everyone in the timetable up to 04:05 sets off.
    for t in &f.timetable {
        if t.depart > at(1, 4, 5) {
            break;
        }
        if t.depart > w.tick {
            w.run_until(t.depart);
        }
        let dest = if t.inbound {
            w.resident(t.rid).home
        } else {
            f.region
        };
        let _ = w.drive_now(t.rid, dest);
    }
    let mut p = w.junction_plan(j).unwrap();
    p.set_lights(true);
    let hash = w.state_hash();
    let pv = w.preview_junction(&p, true);
    assert_eq!(w.state_hash(), hash, "a preview changes nothing");
    assert_eq!(pv.refused, None);
    assert!(pv.changes.iter().any(|c| c.contains("traffic lights on")));
    assert!(pv.movements.iter().any(|c| c.contains("green in turn")));
    let est = pv.estimate.unwrap();
    assert_eq!(est.minutes, 30);
    assert!(est.as_is.through > 0, "{est:?}");
    assert_eq!(est.as_is.through, est.changed.through, "{est:?}");
    // Lights cost these drivers time, and leave no tight gaps.
    assert!(est.changed.waited > est.as_is.waited, "{est:?}");
    assert_eq!(est.changed.tight_vehicles, 0, "{est:?}");
    // Cancelled: nothing happened. Applied: what was estimated is what is
    // seen, as nothing else changes.
    w.submit(Command::EditJunction { plan: p }).unwrap();
    w.run_until(w.tick + ESTIMATE_FOR);
    let seen = w.watched(j).unwrap().now.clone();
    assert_eq!(seen, est.changed);
}

#[test]
fn give_way_leaves_tight_gaps_that_lights_take_away() {
    // The fixture's own timetable through the peak, watched under each.
    let (f, w0) = crossroads();
    let run = |lights: bool| {
        let mut w = w0.clone();
        let j = f.j;
        if lights {
            let mut p = w.junction_plan(j).unwrap();
            p.set_lights(true);
            w.submit(Command::EditJunction { plan: p }).unwrap();
        } else {
            w.watch_junction(j);
        }
        for t in &f.timetable {
            if t.depart > w.tick {
                w.run_until(t.depart);
            }
            let dest = if t.inbound {
                w.resident(t.rid).home
            } else {
                f.region
            };
            let _ = w.drive_now(t.rid, dest);
        }
        w.run_until(at(1, 5, 30));
        w.watched(j).unwrap().now.clone()
    };
    let signs = run(false);
    let lit = run(true);
    assert_eq!(signs.through, lit.through);
    // Give Way: a driver goes as soon as the priority traffic coming is
    // further off than the gap, so the box is often taken a second after
    // it is cleared. Lights: only a right turn begun on the last second of
    // green can still be clearing when the next arm goes (5 s between
    // greens, 4 s to turn right).
    assert!(signs.tight_vehicles >= 10, "{signs:?}");
    assert!(
        lit.tight_vehicles * 10 <= signs.tight_vehicles,
        "{lit:?} {signs:?}"
    );
}

#[test]
fn a_plan_is_paid_for_once_and_fitted_stays_fitted() {
    let (f, mut w) = crossroads();
    let j = f.j;
    w.submit(Command::SetPublicWorks {
        mode: ec_sim::works::WorksMode::Management,
        grant_p: 100_000_000,
    })
    .unwrap();
    let cash = w.finance.parish.cash_p;
    let undo = w.junction_restore(j).unwrap();
    let mut p = w.junction_plan(j).unwrap();
    p.set_lights(true);
    for a in [south(&w, j), north(&w, j)] {
        p.set_crossing(crossing(&w, a), CrossingKind::Signal);
    }
    let pv = w.preview_junction(&p, false);
    let cost = pv.cost.unwrap();
    assert!(
        cost.starts_with("traffic lights and 2 signal-controlled crossings at"),
        "{cost}"
    );
    w.submit(Command::EditJunction { plan: p }).unwrap();
    let spent = cash - w.finance.parish.cash_p;
    assert_eq!(
        spent,
        ec_sim::works::JUNCTION_LIGHTS_P + 2 * ec_sim::works::SIGNAL_CROSSING_P
    );
    // Undo and redo cost nothing more.
    let redo = w.junction_restore(j).unwrap();
    w.submit(undo).unwrap();
    w.submit(redo).unwrap();
    assert_eq!(cash - w.finance.parish.cash_p, spent);
}

/// A road from the crossroads to the north-east: a fifth arm.
fn north_east_arm(w: &mut World) {
    w.submit(Command::BuildRoad {
        a: m(0, 0),
        b: m(150, 150),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
}

// Review of PR 57, finding 1: the estimate of an unchanged plan at a
// flagged junction nobody watched panicked (the "looked at" path does not
// start a watch on the copy).
#[test]
fn estimating_an_unchanged_plan_at_a_flagged_unwatched_junction_works() {
    let (f, mut w) = crossroads();
    let j = f.j;
    // Set up by a single-control command (as the demo village is): manual,
    // not watched.
    w.submit(Command::SetApproachSign {
        approach: south(&w, j),
        sign: Sign::Stop,
    })
    .unwrap();
    assert!(w.watched(j).is_none());
    north_east_arm(&mut w);
    assert_eq!(w.junction_reviews(j).len(), 1);
    let p = w.junction_plan(j).unwrap();
    let pv = w.preview_junction(&p, true);
    assert_eq!(pv.refused, None);
    let e = pv.estimate.expect("an estimate");
    assert_eq!(e.as_is, e.changed, "nothing changes, so nor does traffic");
}

// Finding 5: looking at a flagged junction whose controls happen to be the
// defaults must not put it back on automatic controls.
#[test]
fn looking_at_a_flagged_junction_keeps_the_players_controls() {
    let (f, mut w) = crossroads();
    let j = f.j;
    let s = south(&w, j);
    for sign in [Sign::Stop, Sign::GiveWay] {
        w.submit(Command::SetApproachSign { approach: s, sign })
            .unwrap();
    }
    assert!(w.junctions.junctions[j.index()].manual);
    north_east_arm(&mut w);
    assert_eq!(w.junction_reviews(j).len(), 1);
    let p = w.junction_plan(j).unwrap();
    let r = w.submit(Command::EditJunction { plan: p }).unwrap();
    assert!(r.contains("looked at"), "{r}");
    assert!(w.junction_reviews(j).is_empty());
    assert!(
        w.junctions.junctions[j.index()].manual,
        "still the player's"
    );
}

// Finding 6: an arm that comes and goes again leaves no stale flag.
#[test]
fn an_arm_that_comes_and_goes_again_leaves_nothing_to_look_at() {
    let (f, mut w) = crossroads();
    let j = f.j;
    let mut p = w.junction_plan(j).unwrap();
    p.set_sign(south(&w, j), Sign::Stop);
    w.submit(Command::EditJunction { plan: p }).unwrap();
    north_east_arm(&mut w);
    let r: Vec<String> = w
        .junction_reviews(j)
        .iter()
        .map(|r| r.what.clone())
        .collect();
    assert_eq!(r.len(), 1, "{r:?}");
    let ne = *w.junctions.junctions[j.index()]
        .approaches
        .iter()
        .find(|a| {
            let d = w.junctions.approach(**a).dir;
            d.0 > 300 && d.1 > 300
        })
        .unwrap();
    let road = w.junctions.approach(ne).road.unwrap();
    w.submit(Command::RemoveRoad { road }).unwrap();
    let r: Vec<String> = w
        .junction_reviews(j)
        .iter()
        .map(|r| r.what.clone())
        .collect();
    assert!(r.is_empty(), "the junction is as the player left it: {r:?}");
}

// Finding 7: a single-control change is an edit too: it clears the flags
// and rolls the watch over.
#[test]
fn a_single_control_change_clears_the_flags_and_rolls_the_watch() {
    let (f, mut w) = crossroads();
    let j = f.j;
    let mut p = w.junction_plan(j).unwrap();
    p.set_sign(south(&w, j), Sign::Stop);
    w.submit(Command::EditJunction { plan: p }).unwrap();
    w.run_until(w.tick + 20 * MIN);
    north_east_arm(&mut w);
    assert_eq!(w.junction_reviews(j).len(), 1);
    let edits = w.watched(j).unwrap().edits;
    w.submit(Command::SetApproachSign {
        approach: north(&w, j),
        sign: Sign::Stop,
    })
    .unwrap();
    assert!(w.junction_reviews(j).is_empty());
    let wd = w.watched(j).unwrap();
    assert_eq!(wd.edits, edits + 1);
    assert_eq!(wd.now.from, w.tick, "a new window from this change");
    assert!(wd.before.is_some());
}

// Finding 8: the first edit at a junction already watched keeps what was
// seen before it.
#[test]
fn the_first_edit_at_a_watched_junction_keeps_the_window_before_it() {
    let (f, mut w) = crossroads();
    let j = f.j;
    w.watch_junction(j);
    // Everyone in the timetable up to 04:30 sets off.
    for t in &f.timetable {
        if t.depart > at(1, 4, 30) {
            break;
        }
        if t.depart > w.tick {
            w.run_until(t.depart);
        }
        let dest = if t.inbound {
            w.resident(t.rid).home
        } else {
            f.region
        };
        let _ = w.drive_now(t.rid, dest);
    }
    w.run_until(at(1, 4, 40));
    let seen = w.watched(j).unwrap().now.clone();
    assert!(seen.through > 0);
    let mut p = w.junction_plan(j).unwrap();
    p.set_lights(true);
    w.submit(Command::EditJunction { plan: p }).unwrap();
    let before = w.watched(j).unwrap().before.clone().expect("kept");
    assert_eq!(before.through, seen.through);
    assert_eq!(before.to, w.tick);
}
