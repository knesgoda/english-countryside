//! Section 53 evidence: the junction editor (T-30 G3, with T-31 G3). See
//! `jedit`.
//!
//! The T-30 rural T-junction and busy crossroads (with people on foot) are
//! edited only through whole plans: each arm on its own, crossings put in
//! and taken away, bans, lights and their plan, all in one change. Plans
//! that break a rule are refused with the reason and change nothing. A
//! preview changes nothing, and its estimate is what then happens. Undo and
//! reset put back exactly what was there; road edits keep what still
//! applies and flag what needs a look; a save in the middle of an amber
//! after an edit carries on identically. Under the same demand, set-ups are
//! compared for waits, queues and tight gaps (a surrogate for safety), a
//! driver going through a red light at the edited junction is inspected for
//! cause, and turning harm off keeps what has happened. Finally the
//! estimate is checked against a real village's own morning traffic (the
//! seed-52 region).

use crate::acceptance::Check;
use crate::emergency::Hurt;
use crate::geo::{CrossingKind, EdgeKind, Sign};
use crate::jedit::{JunctionPlan, Window, ESTIMATE_FOR};
use crate::model::*;
use crate::t30::{self, Fixture};
use crate::t31g2d::{self, Scn, Split};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_tick, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};

pub const SEED: u64 = t30::T30_SEED;
const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

fn arm(w: &World, j: JunctionId, f: impl Fn((i64, i64)) -> bool) -> ApproachId {
    *w.junctions.junctions[j.index()]
        .approaches
        .iter()
        .find(|a| f(w.junctions.approach(**a).dir))
        .expect("arm")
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
        .expect("turn")
        .id
}
fn crossing(w: &World, a: ApproachId) -> CrossingId {
    w.junctions.crossing_on(a).expect("crossing").id
}

/// The controls, the roads and the addresses: everything an edit may or
/// may not touch.
fn controls(w: &World) -> String {
    format!(
        "{:?}|{:?}|{:?}|{:?}|{:?}",
        w.junctions, w.traffic.lights, w.graph.turn_bans, w.jedits, w.works
    )
}
fn roads_and_addresses(w: &World) -> String {
    let places: Vec<&str> = w.places.iter().map(|p| p.name.as_str()).collect();
    format!("{:?}|{:?}|{places:?}", w.graph.nodes, w.graph.edges)
}

/// One set-up under the fixture's demand.
#[derive(Clone, Debug, Default)]
pub struct Row {
    pub name: String,
    pub seen: Window,
    pub drivers: usize,
    pub arrived: usize,
    pub walkers: usize,
    pub walked: usize,
    pub violations: Vec<String>,
    pub hash: u64,
}

#[derive(Clone, Debug, Default)]
pub struct JunctionsReport {
    pub checks: Vec<Check>,
    pub log: Vec<String>,
    /// The preview of the lights plan at the crossroads, line by line.
    pub preview: Vec<String>,
    pub rows: Vec<Row>,
    /// The junction panel's lines after the red-light collision.
    pub inspect: Vec<String>,
    /// The crossroads after the edits, for a screenshot.
    pub edited_save: String,
    /// The generated region at the start of its busiest junction's busiest
    /// half hour, before the lights go in (for a screenshot of the draft).
    pub region_save: String,
}

impl JunctionsReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

/// Run the fixture's drivers and walkers from 03:30 with `set_up` done at
/// 03:30 (an edit, or nothing), the junction watched from then; saved and
/// loaded at `save_at` if given.
fn run_demand(
    f: &Fixture,
    name: &str,
    set_up: &dyn Fn(&mut World) -> Result<String, String>,
    save_at: Option<Tick>,
) -> (Row, World) {
    let mut w = f.w.clone();
    w.run_until(at(1, 3, 30));
    let mut row = Row {
        name: name.into(),
        drivers: f.timetable.len(),
        walkers: f.walks.len(),
        ..Default::default()
    };
    if let Err(e) = set_up(&mut w) {
        row.violations.push(format!("set-up refused: {e}"));
        return (row, w);
    }
    w.watch_junction(f.j);
    let mut drivers: Vec<(ResidentId, PlaceId, bool)> = Vec::new();
    let mut walkers: Vec<(ResidentId, PlaceId, bool)> = Vec::new();
    let (mut next, mut next_walk) = (0usize, 0usize);
    let end = at(1, 6, 0);
    let mut saved = false;
    loop {
        let now = w.tick;
        if save_at.is_some_and(|t| t <= now) && !saved {
            w = World::load_string(&w.save_string()).expect("reload");
            saved = true;
        }
        while next < f.timetable.len() && f.timetable[next].depart <= now {
            let t = &f.timetable[next];
            next += 1;
            let dest = if t.inbound {
                w.resident(t.rid).home
            } else {
                f.region
            };
            match w.drive_now(t.rid, dest) {
                Ok(()) => drivers.push((t.rid, dest, false)),
                Err(e) => row
                    .violations
                    .push(format!("{}: {e}", w.resident(t.rid).name)),
            }
        }
        while next_walk < f.walks.len() && f.walks[next_walk].depart <= now {
            let x = &f.walks[next_walk];
            next_walk += 1;
            match w.walk_now(x.rid, x.dest, &x.with) {
                Ok(()) => walkers.push((x.rid, x.dest, false)),
                Err(e) => row
                    .violations
                    .push(format!("{} (on foot): {e}", w.resident(x.rid).name)),
            }
        }
        if now >= end {
            break;
        }
        let mut to = (now + MIN - now % MIN).min(end);
        if let Some(t) = f.timetable.get(next) {
            to = to.min(t.depart);
        }
        if let Some(x) = f.walks.get(next_walk) {
            to = to.min(x.depart);
        }
        if let Some(t) = save_at.filter(|_| !saved) {
            to = to.min(t.max(now + 1));
        }
        w.run_until(to.max(now + 1));
        for list in [&mut drivers, &mut walkers] {
            for (rid, dest, there) in list.iter_mut() {
                *there |= matches!(w.resident(*rid).state, ResState::At(p) if p == *dest);
            }
        }
        if w.tick.is_multiple_of(MIN) && row.violations.is_empty() {
            row.violations = w
                .check_invariants()
                .into_iter()
                .map(|v| format!("{}: {v}", fmt_tick(w.tick)))
                .collect();
        }
    }
    row.arrived = drivers.iter().filter(|x| x.2).count();
    row.walked = walkers.iter().filter(|x| x.2).count();
    row.seen = w.watched(f.j).expect("watched").now.clone();
    row.hash = w.state_hash();
    (row, w)
}

fn tenths(t: u64) -> String {
    format!("{}.{}", t / 10, t % 10)
}

pub fn run() -> JunctionsReport {
    let mut rep = JunctionsReport::default();
    let cx = t30::crossroads_on_foot(SEED);
    let rural = t30::rural(SEED);
    let j = cx.j;
    let mut w = cx.w.clone();
    w.run_until(at(1, 3, 30));
    let start = w.clone();
    let (s, e, n, wst) = (south(&w, j), east(&w, j), north(&w, j), west(&w, j));

    // 1. Each arm set on its own, in one change, at both fixtures.
    let roads0 = roads_and_addresses(&w);
    let ids0 = (
        w.junctions.approaches.len(),
        w.junctions.movements.len(),
        w.junctions.crossings.len(),
    );
    let mut p = w.junction_plan(j).unwrap();
    p.set_sign(s, Sign::Stop);
    p.set_sign(n, Sign::GiveWay);
    p.set_crossing(crossing(&w, s), CrossingKind::Zebra);
    p.set_crossing(crossing(&w, n), CrossingKind::Zebra);
    p.set_banned(turn(&w, j, s, e), true);
    let r1 = w.submit(Command::EditJunction { plan: p.clone() });
    let applied = w.junction_plan(j) == Some(p.clone());
    let mut wr = rural.w.clone();
    wr.run_until(at(1, 3, 30));
    let rj = rural.j;
    let mut pr = wr.junction_plan(rj).unwrap();
    pr.set_sign(south(&wr, rj), Sign::Stop);
    pr.set_crossing(crossing(&wr, east(&wr, rj)), CrossingKind::Zebra);
    let r1r = wr.submit(Command::EditJunction { plan: pr.clone() });
    let applied_r = wr.junction_plan(rj) == Some(pr);
    let same_ids = ids0
        == (
            w.junctions.approaches.len(),
            w.junctions.movements.len(),
            w.junctions.crossings.len(),
        );
    rep.log
        .push(format!("Crossroads: {}", r1.clone().unwrap_or_else(|e| e)));
    rep.log
        .push(format!("Rural T: {}", r1r.clone().unwrap_or_else(|e| e)));
    rep.checks.push(check(
        "Each arm set on its own in one change (rural T and crossroads)",
        r1.is_ok() && r1r.is_ok() && applied && applied_r && same_ids,
        format!(
            "crossroads: Stop on the south lane, Give Way on the north lane, zebras across both lanes and no right turn out of the south lane, all in one command ({}); rural T: Stop on the lane and a zebra across the main road to the towns ({}); every arm, turn and crossing kept its ID",
            if applied { "every control as planned" } else { "NOT as planned" },
            if applied_r { "as planned" } else { "NOT as planned" }
        ),
    ));

    // 2. Crossings in and out without rebuilding roads.
    let mut p2 = w.junction_plan(j).unwrap();
    p2.set_crossing(crossing(&w, s), CrossingKind::Unmarked);
    p2.set_crossing(crossing(&w, e), CrossingKind::Signal);
    let r2 = w.submit(Command::EditJunction { plan: p2.clone() });
    let roads_same = roads_and_addresses(&w) == roads0;
    rep.log
        .push(format!("Crossings: {}", r2.clone().unwrap_or_else(|e| e)));
    rep.checks.push(check(
        "Crossings put in and taken away without rebuilding roads",
        r2.is_ok() && roads_same && w.junction_plan(j) == Some(p2),
        format!(
            "the zebra across the south lane taken out (back to an unmarked crossing, still lawful) and a signal crossing put in across the main road east; every node, edge and address the same as before any edit: {roads_same}"
        ),
    ));
    rep.edited_save = w.save_string();

    // 3. Refused plans.
    let base = start.junction_plan(j).unwrap();
    let mut wf = start.clone();
    let before = controls(&wf);
    let mut refusals: Vec<(String, Result<String, String>)> = Vec::new();
    let mut add = |wf: &mut World, what: &str, p: JunctionPlan| {
        let r = wf.submit(Command::EditJunction { plan: p });
        refusals.push((what.into(), r));
    };
    let mut p = base.clone();
    p.set_sign(s, Sign::None);
    add(&mut wf, "three arms with priority", p);
    let mut p = base.clone();
    p.set_lights(true);
    p.set_crossing(crossing(&wf, e), CrossingKind::Zebra);
    add(&mut wf, "a zebra at traffic lights", p);
    let mut p = base.clone();
    p.min_green = 10;
    add(&mut wf, "a signal plan without lights", p);
    let mut p = base.clone();
    p.set_lights(true);
    p.max_green = 200;
    add(&mut wf, "a green of 200 s", p);
    let mut p = base.clone();
    p.set_lights(true);
    p.min_green = 40;
    p.max_green = 20;
    add(&mut wf, "a shortest green longer than the longest", p);
    let mut p = base.clone();
    for t in [e, n, wst] {
        p.set_banned(turn(&wf, j, s, t), true);
    }
    add(&mut wf, "every turn out of the south lane banned", p);
    let mut p = base.clone();
    p.signs.pop();
    add(&mut wf, "a plan from before a road change", p);
    // At the rural T (no back lane): the lane's homes cut off.
    let mut wr3 = rural.w.clone();
    wr3.run_until(at(1, 3, 30));
    let before_r = controls(&wr3);
    let mut p = wr3.junction_plan(rj).unwrap();
    let (rs, re, rw) = (south(&wr3, rj), east(&wr3, rj), west(&wr3, rj));
    p.set_sign(rs, Sign::Stop);
    p.set_crossing(crossing(&wr3, re), CrossingKind::Zebra);
    p.set_banned(turn(&wr3, rj, re, rs), true);
    p.set_banned(turn(&wr3, rj, rw, rs), true);
    add(
        &mut wr3,
        "a Stop sign and a zebra, with both turns into the rural T's lane banned",
        p,
    );
    let all_refused = refusals.iter().all(|(_, r)| r.is_err());
    let unchanged = controls(&wf) == before && controls(&wr3) == before_r;
    for (what, r) in &refusals {
        rep.log.push(format!(
            "Refused, {what}: {}",
            r.clone().err().unwrap_or_else(|| "ACCEPTED".into())
        ));
    }
    rep.checks.push(check(
        "Unsafe or contradictory plans refused with the reason, changing nothing",
        all_refused && unchanged,
        format!(
            "{} plans tried, {} refused, each with its reason (listed below); the junction, its lights, the bans and the books exactly as before: {unchanged}",
            refusals.len(),
            refusals.iter().filter(|(_, r)| r.is_err()).count()
        ),
    ));

    // 4 and 5. Preview, cancel, and the estimate against what happens.
    let mut wp = start.clone();
    for t in &cx.timetable {
        if t.depart > at(1, 4, 5) {
            break;
        }
        if t.depart > wp.tick {
            wp.run_until(t.depart);
        }
        let dest = if t.inbound {
            wp.resident(t.rid).home
        } else {
            cx.region
        };
        let _ = wp.drive_now(t.rid, dest);
    }
    let mut lp = wp.junction_plan(j).unwrap();
    lp.set_lights(true);
    for a in [s, n, e, wst] {
        lp.set_crossing(crossing(&wp, a), CrossingKind::Signal);
    }
    let h0 = wp.state_hash();
    let pv = wp.preview_junction(&lp, true);
    let h1 = wp.state_hash();
    for (head, lines) in [
        ("Changes", &pv.changes),
        ("Movements", &pv.movements),
        ("On foot", &pv.crossings),
        ("Drives", &pv.routes),
        ("Notes", &pv.warnings),
    ] {
        for l in lines {
            rep.preview.push(format!("{head}: {l}"));
        }
    }
    let est = pv.estimate.clone().unwrap_or_default();
    rep.preview.push(format!(
        "Estimate, the next {} minutes as it is: {}",
        est.minutes,
        est.as_is.line()
    ));
    rep.preview.push(format!(
        "Estimate, the next {} minutes with the change: {}",
        est.minutes,
        est.changed.line()
    ));
    rep.checks.push(check(
        "A preview changes nothing; cancelling is not applying",
        h0 == h1 && pv.refused.is_none() && !pv.changes.is_empty(),
        format!(
            "the lights with a green man on every arm previewed at {} with {} drivers on the road: {} changes, {} movement lines, {} crossing lines; the world's hash the same before and after ({h0:016x})",
            fmt_tick(wp.tick),
            wp.traffic.movers.len(),
            pv.changes.len(),
            pv.movements.len(),
            pv.crossings.len()
        ),
    ));
    let mut wa = wp.clone();
    let ra = wa.submit(Command::EditJunction { plan: lp.clone() });
    wa.run_until(wa.tick + ESTIMATE_FOR);
    let seen = wa.watched(j).map(|x| x.now.clone()).unwrap_or_default();
    rep.checks.push(check(
        "The estimate is what then happens when nothing else changes",
        ra.is_ok() && seen == est.changed && est.as_is.through > 0,
        format!(
            "estimated with the change: {}; seen after applying it: {}; as it was: {}",
            est.changed.line(),
            seen.line(),
            est.as_is.line()
        ),
    ));

    // 6. Undo, redo and costs.
    let mut wu = start.clone();
    wu.submit(Command::SetPublicWorks {
        mode: crate::works::WorksMode::Management,
        grant_p: 100_000_000,
    })
    .expect("works");
    let cash0 = wu.finance.parish.cash_p;
    let orig = wu.junction_plan(j).unwrap();
    let undo = wu.junction_restore(j).unwrap();
    let mut up = orig.clone();
    up.set_lights(true);
    up.min_green = 10;
    up.max_green = 45;
    up.set_crossing(crossing(&wu, s), CrossingKind::Signal);
    let cost = wu.preview_junction(&up, false).cost.unwrap_or_default();
    let ok1 = wu
        .submit(Command::EditJunction { plan: up.clone() })
        .is_ok();
    let spent = cash0 - wu.finance.parish.cash_p;
    wu.run_until(wu.tick + 10 * MIN);
    let redo = wu.junction_restore(j).unwrap();
    let ok2 = wu.submit(undo).is_ok();
    let back = wu.junction_plan(j) == Some(orig.clone())
        && !wu.junctions.junctions[j.index()].manual
        && wu.traffic.lights(j).is_none();
    let ok3 = wu.submit(redo).is_ok();
    let again = wu.junction_plan(j) == Some(up.clone());
    let spent_all = cash0 - wu.finance.parish.cash_p;
    rep.checks.push(check(
        "Undo and redo put back exactly what was there, paid for once",
        ok1 && ok2 && ok3 && back && again && spent == spent_all
            && spent == crate::works::JUNCTION_LIGHTS_P + crate::works::SIGNAL_CROSSING_P,
        format!(
            "lights (green 10 to 45 s) and a signal crossing: preview said \"{cost}\"; paid {} once; undone ten minutes later to the automatic defaults exactly (automatic again: {back}); redone to the same plan ({again}); the parish paid {} in all (fitted stays fitted)",
            wu.pounds_of_day(spent),
            wu.pounds_of_day(spent_all)
        ),
    ));

    // 7. Reset to the automatic defaults (as a plan).
    let mut wr2 = w.clone();
    let dp = wr2.default_plan(j).unwrap();
    let r7 = wr2.submit(Command::EditJunction { plan: dp.clone() });
    rep.checks.push(check(
        "Reset to the automatic defaults",
        r7.as_ref()
            .is_ok_and(|m| m.contains("back on automatic controls"))
            && wr2.junction_plan(j) == Some(dp)
            && !wr2.junctions.junctions[j.index()].manual,
        r7.unwrap_or_else(|e| e),
    ));

    // 8. Road edits.
    let mut wg = w.clone();
    let split = wg.submit(Command::BuildRoad {
        a: m(120, 0),
        b: m(120, 80),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    });
    let kept = east(&wg, j) == e
        && wg.junctions.crossing_on(e).map(|c| c.kind) == Some(CrossingKind::Signal)
        && wg.junctions.approach(s).sign == Sign::Stop
        && wg.junction_reviews(j).is_empty();
    let road_n = wg.junctions.approach(n).road.unwrap();
    let gone = wg.submit(Command::RemoveRoad { road: road_n });
    let r_gone: Vec<String> = wg
        .junction_reviews(j)
        .iter()
        .map(|r| r.what.clone())
        .collect();
    let new_arm = wg.submit(Command::BuildRoad {
        a: m(0, 0),
        b: m(-150, 150),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    });
    let reviews: Vec<String> = wg
        .junction_reviews(j)
        .iter()
        .map(|r| r.what.clone())
        .collect();
    let still = wg.junctions.approach(s).sign == Sign::Stop
        && wg.junctions.crossing_on(e).map(|c| c.kind) == Some(CrossingKind::Signal);
    let looked = wg
        .submit(Command::EditJunction {
            plan: wg.junction_plan(j).unwrap(),
        })
        .unwrap_or_else(|e| e);
    for r in &reviews {
        rep.log.push(format!("Needs a look: {r}"));
    }
    // A junction taken down to two arms and brought back.
    let mut wb = w.clone();
    for a in [north(&wb, j), south(&wb, j)] {
        let road = wb.junctions.approach(a).road.unwrap();
        let _ = wb.submit(Command::RemoveRoad { road });
    }
    let retired = wb.junctions.junctions[j.index()].removed;
    let _ = wb.submit(Command::BuildRoad {
        a: m(0, 0),
        b: m(0, -200),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    });
    let prio = wb.junction_plan(j).map_or(0, |p| {
        p.signs.iter().filter(|s| s.sign == Sign::None).count()
    });
    rep.checks.push(check(
        "Road edits keep what still applies and flag what needs a look",
        split.is_ok()
            && kept
            && gone.is_ok()
            && r_gone.len() == 1
            && r_gone[0].contains("has gone")
            && new_arm.is_ok()
            && reviews.len() == 2
            && reviews[1].contains("a new arm")
            && still
            && looked.contains("looked at")
            && wg.junction_reviews(j).is_empty()
            && retired
            && prio == 2,
        format!(
            "a side road splitting the east arm: same arm, same signal crossing, nothing flagged ({kept}); the north lane taken away: flagged \"{}\"; a new arm built: flagged \"{}\"; the Stop sign and the signal crossing kept throughout ({still}); applied unchanged: \"{looked}\". A junction taken down to two arms and brought back gets a main road again ({prio} arms with priority; it used to come back with none)",
            r_gone.first().cloned().unwrap_or_default(),
            reviews.get(1).cloned().unwrap_or_default()
        ),
    ));

    // 9. Saves: manual overrides and a save mid-amber after an edit.
    let lights_plan = move |w: &mut World| {
        let mut p = w.junction_plan(j).unwrap();
        p.set_lights(true);
        for a in [south(w, j), north(w, j), east(w, j), west(w, j)] {
            p.set_crossing(crossing(w, a), CrossingKind::Signal);
        }
        w.submit(Command::EditJunction { plan: p })
    };
    let (whole, _) = run_demand(&cx, "lights", &lights_plan, None);
    // Where is an amber with a green-man stage pending? Find one.
    let mut probe = start.clone();
    lights_plan(&mut probe).expect("lights");
    let mut amber_at = None;
    {
        let (mut next, mut nw) = (0usize, 0usize);
        while probe.tick < at(1, 4, 30) {
            let now = probe.tick;
            while next < cx.timetable.len() && cx.timetable[next].depart <= now {
                let t = &cx.timetable[next];
                next += 1;
                let dest = if t.inbound {
                    probe.resident(t.rid).home
                } else {
                    cx.region
                };
                let _ = probe.drive_now(t.rid, dest);
            }
            while nw < cx.walks.len() && cx.walks[nw].depart <= now {
                let x = &cx.walks[nw];
                nw += 1;
                let _ = probe.walk_now(x.rid, x.dest, &x.with);
            }
            probe.run_until(now + 1);
            let l = probe.traffic.lights(j).unwrap();
            if l.state == LightState::Amber
                && probe.walkers.walkers.iter().any(|x| x.held)
                && now >= at(1, 4, 5)
            {
                amber_at = Some(probe.tick);
                break;
            }
        }
    }
    let (split_run, wsplit) = match amber_at {
        Some(t) => run_demand(&cx, "lights, saved mid-amber", &lights_plan, Some(t)),
        None => (Row::default(), World::blank(0)),
    };
    let reloaded = World::load_string(&wsplit.save_string()).ok();
    let overrides_kept = reloaded.as_ref().is_some_and(|r| {
        r.junction_plan(j) == wsplit.junction_plan(j) && r.jedits == wsplit.jedits
    });
    rep.checks.push(check(
        "Saved manual overrides, and a save during an amber with people waiting for the green man",
        amber_at.is_some() && whole.hash == split_run.hash && overrides_kept,
        format!(
            "lights with a green man on every arm, applied as one plan at 03:30; saved and loaded at {} (amber, people at the kerb); the run to 06:00 ends with the same hash as the unbroken run ({:016x}); the plan and the watch the same after loading",
            amber_at.map_or("(no amber found)".into(), fmt_tick),
            whole.hash
        ),
    ));

    // 10 and 11. Fixed demand: waits, queues and tight gaps.
    type SetUp = Box<dyn Fn(&mut World) -> Result<String, String>>;
    let setups: Vec<(&str, SetUp)> = vec![
        (
            "Automatic defaults: Give Way on the lanes, unmarked crossings",
            Box::new(|_w: &mut World| Ok(String::new())),
        ),
        (
            "Stop on both lanes, zebras across both lanes",
            Box::new(move |w: &mut World| {
                let mut p = w.junction_plan(j).unwrap();
                for a in [south(w, j), north(w, j)] {
                    p.set_sign(a, Sign::Stop);
                    p.set_crossing(crossing(w, a), CrossingKind::Zebra);
                }
                w.submit(Command::EditJunction { plan: p })
            }),
        ),
        (
            "Pedestrian lights across the main road, Give Way on the lanes",
            Box::new(move |w: &mut World| {
                let mut p = w.junction_plan(j).unwrap();
                for a in [east(w, j), west(w, j)] {
                    p.set_crossing(crossing(w, a), CrossingKind::Signal);
                }
                w.submit(Command::EditJunction { plan: p })
            }),
        ),
        (
            "Traffic lights, unmarked crossings",
            Box::new(move |w: &mut World| {
                let mut p = w.junction_plan(j).unwrap();
                p.set_lights(true);
                w.submit(Command::EditJunction { plan: p })
            }),
        ),
        (
            "Traffic lights with a green man on every arm",
            Box::new(lights_plan),
        ),
    ];
    for (name, f) in &setups {
        let (row, _) = run_demand(&cx, name, f.as_ref(), None);
        rep.rows.push(row);
    }
    let all_ok = rep
        .rows
        .iter()
        .all(|r| r.violations.is_empty() && r.arrived == r.drivers && r.walked == r.walkers);
    let through: Vec<u64> = rep.rows.iter().map(|r| r.seen.through).collect();
    rep.checks.push(check(
        "Fixed demand under five set-ups: everyone arrives, every control obeyed (T-30 G3)",
        all_ok && through.iter().all(|t| *t == through[0]) && through[0] > 0,
        format!(
            "{} drivers and {} people on foot under each; vehicles through the junction {:?}; every check held every minute; table below",
            cx.timetable.len(),
            cx.walks.len(),
            through
        ),
    ));
    let d = &rep.rows[0].seen;
    let lit = &rep.rows[3].seen;
    let lit_walk = &rep.rows[4].seen;
    let zebra = &rep.rows[1].seen;
    rep.checks.push(check(
        "Junction safety compared after edits under the same demand (T-31 G3)",
        d.tight_vehicles > 0
            && lit.tight_vehicles * 10 <= d.tight_vehicles
            && lit_walk.tight_people <= d.tight_people,
        format!(
            "tight gaps between vehicles: defaults {}, Stop and zebras {}, lights {}, lights with green man {}; with people on foot: defaults {}, Stop and zebras {}, lights with green man {}. Lights separate conflicting movements by 5 s between greens; under signs a driver takes the box a second after a conflicting one has cleared it",
            d.tight_vehicles,
            zebra.tight_vehicles,
            lit.tight_vehicles,
            lit_walk.tight_vehicles,
            d.tight_people,
            zebra.tight_people,
            lit_walk.tight_people
        ),
    ));

    // 12. A driver through a red light at the edited junction: the cause.
    let mut base = start.clone();
    lights_plan(&mut base).expect("lights");
    base.submit(Command::SetHarm { on: true }).expect("harm");
    let first = cx
        .walks
        .first()
        .map_or(0, |x| x.depart.saturating_sub(2 * MIN));
    let last = cx.walks.last().map_or(0, |x| x.depart + 3 * MIN);
    let mut found = None;
    for t in cx
        .timetable
        .iter()
        .filter(|t| t.depart >= first && t.depart <= last)
        .take(120)
    {
        let scn = Scn {
            control: t30::Control::OnFootLights,
            driver: t.rid,
            delay: 0,
            ignore: true,
            scripted: vec![Hurt::Serious; 4],
            end: t.depart + 6 * MIN,
        };
        let r = t31g2d::play(&cx, &base, &scn, &Split::Jump);
        if !r.w.controls.linked.is_empty() {
            found = Some(scn);
            break;
        }
    }
    let mut inspect_ok = false;
    let mut harm_ok = false;
    let mut harm_detail = String::from("no red-light collision found");
    if let Some(mut scn) = found {
        let name = start.resident(scn.driver).name.clone();
        let collided_by = scn.end;
        scn.end = collided_by + 3 * HOUR;
        let r = t31g2d::play(&cx, &base, &scn, &Split::Jump);
        rep.inspect = r.w.junction_incident_lines(j);
        inspect_ok = rep
            .inspect
            .iter()
            .any(|l| l.contains("police: ") && l.contains("red light"));
        rep.log.push(format!(
            "Red light at the edited junction: {name} (fixture hook: ignores the controls)"
        ));
        // Harm off just after the collision, against harm left on.
        let mut mid_scn = scn.clone();
        mid_scn.end = collided_by;
        let mid = t31g2d::play(&cx, &base, &mid_scn, &Split::Jump).w;
        let mut on = mid.clone();
        let mut off = mid.clone();
        let off_msg = off.submit(Command::SetHarm { on: false });
        on.run_until(collided_by + 3 * HOUR);
        off.run_until(collided_by + 3 * HOUR);
        let outcome = |w: &World| {
            (
                w.contact.incidents.clone(),
                w.contact
                    .incidents
                    .iter()
                    .map(|i| w.hurt_in(i.id))
                    .collect::<Vec<_>>(),
                w.police
                    .investigations
                    .iter()
                    .map(|v| (v.outcome, v.offence.clone()))
                    .collect::<Vec<_>>(),
            )
        };
        let (a, b) = (outcome(&on), outcome(&off));
        let open_then = !mid.contact.incidents.is_empty();
        harm_ok = off_msg.is_ok() && open_then && a == b && !off.emergency.harm;
        harm_detail = format!(
            "harm turned off at {} with {} collision(s) on record and the case open ({}): three hours later the collisions, the injuries and the police outcome are the same as with harm left on ({})",
            fmt_tick(collided_by),
            mid.contact.incidents.len(),
            off_msg.unwrap_or_else(|e| e),
            if a == b { "identical" } else { "DIFFERENT" }
        );
    }
    rep.checks.push(check(
        "A collision at the edited junction can be inspected for its cause (T-31 G3)",
        inspect_ok,
        format!(
            "the junction panel's collision lines: {}",
            rep.inspect.join(" | ")
        ),
    ));
    rep.checks.push(check(
        "Turning harm off keeps what has happened (T-31 G3)",
        harm_ok,
        harm_detail,
    ));

    // 13. The estimate against a real village's own traffic.
    let (est_ok, est_detail, region_save) = region_estimate();
    rep.region_save = region_save;
    rep.checks.push(check(
        "In a real village, the estimate is what its own traffic then does",
        est_ok,
        est_detail,
    ));

    // 14. Replays: the edits and road changes since 03:30, from the
    // fixture as it was then.
    let mut replayed = start.clone();
    let from = start.journal.len();
    for x in &wg.journal[from..] {
        replayed.run_until(x.tick);
        let _ = replayed.submit(x.command.clone());
    }
    replayed.run_until(wg.tick);
    rep.checks.push(check(
        "The journal rebuilds the edits, the flags and the watch exactly",
        replayed.state_hash() == wg.state_hash() && replayed.jedits == wg.jedits,
        format!(
            "{} commands since 03:30 (edits, road changes, the plan applied unchanged) replayed on the fixture as it was then: {:016x} against {:016x}",
            wg.journal.len() - from,
            replayed.state_hash(),
            wg.state_hash()
        ),
    ));
    rep
}

/// The seed-52 region on its second morning: the junction with the most
/// traffic past it in the hour from 07:00 gets traffic lights; the
/// estimate is compared with what then happens.
fn region_estimate() -> (bool, String, String) {
    let Some(g) = crate::regiongen::generate(52) else {
        return (false, "no region".into(), String::new());
    };
    let mut w = g.w;
    w.run_until(at(2, 6, 0));
    let js: Vec<JunctionId> = w
        .junctions
        .junctions
        .iter()
        .filter(|x| !x.removed)
        .map(|x| x.id)
        .collect();
    // The busiest junction in the busiest half hour of the morning.
    let mut best: Option<(u64, Tick, JunctionId)> = None;
    let mut probe = w.clone();
    for j in &js {
        probe.watch_junction(*j);
    }
    for half in 0..8 {
        let t0 = at(2, 6, 0) + half * 30 * MIN;
        probe.run_until(t0);
        let mut p = probe.clone();
        for j in &js {
            if let Some(x) = p.jedits.watched.iter_mut().find(|x| x.junction == *j) {
                x.now = Window {
                    from: t0,
                    ..Default::default()
                };
            }
        }
        p.run_until(t0 + 30 * MIN);
        for j in &js {
            let n = p.watched(*j).map_or(0, |x| x.now.through);
            if best.is_none_or(|b| n > b.0) {
                best = Some((n, t0, *j));
            }
        }
    }
    let Some((n, t0, j)) = best else {
        return (false, "no junctions".into(), String::new());
    };
    w.run_until(t0);
    let save = w.save_string();
    let mut p = w.junction_plan(j).unwrap();
    p.set_lights(true);
    let pv = w.preview_junction(&p, true);
    let Some(est) = pv.estimate else {
        return (false, format!("no estimate: {:?}", pv.refused), save);
    };
    let r = w.submit(Command::EditJunction { plan: p });
    w.run_until(w.tick + ESTIMATE_FOR);
    let seen = w.watched(j).map(|x| x.now.clone()).unwrap_or_default();
    (
        r.is_ok() && seen == est.changed && est.as_is.through > 0,
        format!(
            "{} ({}), the busiest junction in the busiest half hour of day 2's morning ({n} vehicles from {}), given traffic lights then: estimated {}; seen {}; as it was {}. These are the villagers' own drives, planned inside the simulation",
            w.junction_name(j),
            j,
            fmt_tick(t0),
            est.changed.line(),
            seen.line(),
            est.as_is.line()
        ),
        save,
    )
}

pub fn markdown(rep: &JunctionsReport, build: &str, wall: &str) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "# Section 53: the junction editor\n\nBuild: {build}. Wall time: {wall}.\n\n"
    ));
    s.push_str("T-30 G3 (edit individual approaches and crossings without rebuilding roads; invalid combinations; preview, commit, cancel, reset and undo; road edits; saved overrides, including a save during a transition) and T-31 G3 (inspect the cause; compare junction safety under fixed demand after edits; harm off keeps outcomes). Run it: `cargo run --release -p ec_headless -- junctions`.\n\n");
    s.push_str(&format!(
        "## Checks: {} of {}\n\n",
        rep.checks.iter().filter(|c| c.pass).count(),
        rep.checks.len()
    ));
    for c in &rep.checks {
        s.push_str(&format!(
            "- **{}** {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    s.push_str("\n## The busy crossroads under the same demand\n\n");
    s.push_str("Drivers and people on foot from the T-30 timetable, 03:30 to 06:00, the set-up applied as one plan at 03:30. A tight gap is a vehicle entering the junction a second or less after a vehicle on a conflicting movement left it, or a vehicle and a person on foot on the same crossing within a second of each other (post-encroachment time over the whole junction box: for comparing set-ups, not a crash rate).\n\n");
    s.push_str("| Set-up | Through | Mean wait (s) | Longest (s) | Longest queue | Crossed on foot | Mean kerb wait (s) | Tight gaps, vehicles | Tight gaps, on foot |\n|---|---|---|---|---|---|---|---|---|\n");
    for r in &rep.rows {
        let w = &r.seen;
        s.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            r.name,
            w.through,
            tenths(w.mean_wait_tenths()),
            w.longest,
            w.most_queued,
            w.across,
            tenths(w.mean_walk_tenths()),
            w.tight_vehicles,
            w.tight_people
        ));
    }
    s.push_str("\n## The preview of traffic lights with a green man, at 04:05\n\n");
    for l in &rep.preview {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str("\n## What was done and refused\n\n");
    for l in &rep.log {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str("\n## The junction panel after the red-light collision\n\n");
    for l in &rep.inspect {
        s.push_str(&format!("- {l}\n"));
    }
    s
}
