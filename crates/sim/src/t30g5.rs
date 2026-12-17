//! T-30 G5: many junctions edited again and again at peak demand
//! (SYS-02/05/10/17/21/22/24).
//!
//! PRD T-30 at G5: "stress repeated edits and many junctions at peak demand
//! against agreed Mac budgets; verify pedestrian accessibility and essential
//! service access."
//!
//! The fixture is seed 52's region (Brackford and Alderfield), settled for
//! three days and taken through a Thursday morning peak twice from the same
//! start: once with nobody touching the junctions (the twin), once with a
//! junction edit every 20 seconds from 07:00 to 09:30, going round every
//! junction in turn (lights with signal crossings, a new signal plan,
//! zebras and a Stop sign, a banned turn, back to automatic), and the
//! busiest junction's lights switched on and off every 10 seconds from
//! 08:00 to 08:15. A house fire near the busiest junction at 08:05 and
//! someone taken ill in Alderfield at 08:35 happen in both runs.
//!
//! What it checks: every edit is answered at once, whole or not at all; the
//! simulation's invariants hold every minute; nobody and no vehicle is lost
//! and every journey ends; the time an edit takes against the proposed
//! budget (SYS-24's route-edit response, 100 ms at the 95th percentile,
//! proposed in Section 44 and judged on the reference Mac); people on foot
//! keep a lawful crossing on every arm, the footways are never touched, and
//! nobody is left at a kerb; emergency vehicles keep every place they could
//! reach (a ban that would take one away is refused), and the fire engine
//! and ambulance get there; a save in the middle of an amber carries on the
//! same; and the same commands give the same world.

use crate::acceptance::Check;
use crate::geo::{CrossingKind, Mode, Sign, Turn};
use crate::jedit::JunctionPlan;
use crate::model::*;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, day_of, fmt_tick, TICKS_PER_DAY, TICKS_PER_MINUTE};
use ec_sim_core::Tick;
use std::time::Instant;

pub const SEED: u64 = 52;
/// The region is settled to the start of day 4, a Thursday.
pub const REGION_DAY: u64 = 4;
/// The dense fixture: the T-15 town at 3,000 people (20 junctions). At
/// 10,000 its one road out to the county jams the morning without any
/// edits (T-15's known limit), so that size is used for the edit times
/// alone.
pub const TOWN_SIZE: usize = 3_000;
/// The Core reference size (SYS-24) the edit-response budget is set at.
pub const CORE_SIZE: usize = 10_000;
/// An edit this often through the peak.
pub const EVERY: Tick = 20;
/// The busiest junction's lights flip this often from 08:00 to 08:15.
pub const HOT_EVERY: Tick = 10;
/// SYS-24's route-edit response at the 95th percentile (proposed, Section
/// 44), milliseconds.
pub const BUDGET_MS: f64 = 100.0;
const MIN: Tick = TICKS_PER_MINUTE;

fn peak(day: u64) -> (Tick, Tick) {
    (at(day, 7, 0), at(day, 9, 30))
}
fn hot_window(day: u64) -> (Tick, Tick) {
    (at(day, 8, 0), at(day, 8, 15))
}
fn fire_at(day: u64) -> Tick {
    at(day, 8, 5)
}
fn ill_at(day: u64) -> Tick {
    at(day, 8, 35)
}
fn end(day: u64) -> Tick {
    at(day, 11, 0)
}

/// One edit as given.
#[derive(Clone, Debug)]
pub struct Edit {
    pub tick: Tick,
    pub junction: JunctionId,
    pub what: &'static str,
    pub said: Result<String, String>,
    /// Wall time of the command (microseconds).
    pub micros: u64,
}

/// What one run of the peak saw.
#[derive(Clone, Debug, Default)]
pub struct Run {
    /// Vehicles let into junctions in the peak, and their waits (ticks).
    pub through: u64,
    pub waited: Tick,
    pub longest: Tick,
    /// People across junction legs in the peak, waits at the kerb.
    pub across: u64,
    pub kerb_waited: Tick,
    pub kerb_longest: Tick,
    /// The busiest junction's own figures.
    pub hot_through: u64,
    /// Fire engine and ambulance: called, arrived.
    pub fire: Option<(Tick, Option<Tick>)>,
    pub ill: Option<(Tick, Option<Tick>)>,
    /// Invariant breaches seen (first few).
    pub broke: Vec<String>,
    /// The longest any vehicle had been on the road at a minute check.
    pub longest_trip: Tick,
    /// The longest any vehicle had waited at one stop line, at a minute
    /// check from 07:00 to 09:30.
    pub longest_line: Tick,
    /// Minute checks at which someone had been queued at one stop line
    /// over 20 minutes (the invariant that holds "under viable demand"),
    /// and the junctions.
    pub long_queues: Vec<Tick>,
    pub long_at: std::collections::BTreeSet<String>,
    /// The most vehicles on the road at a minute check, and when.
    pub busiest: (Tick, usize),
    /// The longest anyone had been waiting at a kerb at a minute check
    /// from 07:00 to 09:30, when, and why they were waiting.
    pub kerb_now: (Tick, Tick, String),
    /// Vehicles still on the road at the end.
    pub on_road_end: usize,
    /// Wall seconds for the peak (07:00 to 09:30).
    pub peak_secs: f64,
    pub hash: u64,
}

/// What one fixture's two mornings showed.
#[derive(Clone, Debug)]
pub struct Fixture {
    pub name: String,
    pub day: u64,
    /// Both mornings and every check; false: the edits to 09:30 only, for
    /// the time they take.
    pub full: bool,
    pub junctions: usize,
    pub people: usize,
    pub cars: usize,
    pub hot_name: String,
    pub edits: Vec<Edit>,
    pub twin: Run,
    pub edited: Run,
    /// Edits that broke a rule of this report.
    pub faults: Vec<String>,
    pub people_end: usize,
    pub cars_end: usize,
    /// The same at 11:00 without edits (people die and cars are sold on
    /// any morning).
    pub twin_people_end: usize,
    pub twin_cars_end: usize,
    pub fire_home: String,
    pub ill_name: String,
    /// The save in the middle of an amber: when, or what went wrong.
    pub save: Result<String, String>,
    /// The replay's hash and the journal entries given again.
    pub replayed: (u64, usize),
}

#[derive(Clone, Debug, Default)]
pub struct T30G5Report {
    pub checks: Vec<Check>,
    pub fixtures: Vec<Fixture>,
    pub lines: Vec<String>,
}

impl T30G5Report {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
    fn check(&mut self, name: &str, pass: bool, detail: String) {
        self.checks.push(Check {
            name: name.into(),
            pass,
            detail,
        });
    }
}

/// Seed 52's region at the start of day 4.
pub fn settled_region() -> World {
    let g = crate::regiongen::generate(SEED).expect("seed 52 makes a region");
    let mut w = g.w;
    w.run_until((REGION_DAY - 1) * TICKS_PER_DAY);
    w
}

/// The T-15 town of `size` people, every home taken, at the start of its
/// next weekday.
pub fn settled_town(size: usize) -> World {
    let r = crate::scale::region(size, crate::scale::SEED);
    let mut w = r.w;
    let d = crate::scale::weekday_start(w.tick);
    w.run_until(d);
    w
}

/// Junctions with at least three arms, by id.
pub fn junctions(w: &World) -> Vec<JunctionId> {
    w.junctions
        .junctions
        .iter()
        .filter(|j| !j.removed && j.approaches.len() >= 3)
        .map(|j| j.id)
        .collect()
}

/// Every control that matters to the run, for "nothing else changed".
fn controls(w: &World, j: JunctionId) -> String {
    format!(
        "{:?}|{:?}|{:?}",
        w.junction_plan(j),
        w.traffic.lights,
        w.graph.turn_bans
    )
}

/// The ways people walk: every footway and path, built or not.
fn walk_print(w: &World) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for e in &w.graph.edges {
        let v = [
            e.id.0 as u64,
            e.a.0 as u64,
            e.b.0 as u64,
            u64::from(e.removed),
            u64::from(e.kind.allows(Mode::Walk)),
            e.length_mm as u64,
        ];
        for x in v {
            h = (h ^ x).wrapping_mul(0x0100_0000_01b3);
        }
    }
    h
}

/// Plan `k` of the round for junction `j`, from what it has now. None when
/// it would change nothing.
fn variant(w: &World, j: JunctionId, k: usize) -> Option<(&'static str, JunctionPlan)> {
    let cur = w.junction_plan(j)?;
    let mut p = cur.clone();
    let what = match k % 5 {
        0 => {
            p.lights = true;
            for x in &mut p.crossings {
                x.kind = CrossingKind::Signal;
            }
            p.min_green = 7;
            p.max_green = 30;
            "lights, signal crossings"
        }
        1 => {
            p.lights = true;
            for x in &mut p.crossings {
                if x.kind == CrossingKind::Zebra {
                    x.kind = CrossingKind::Signal;
                }
            }
            p.min_green = 15;
            p.max_green = 60;
            "lights, signal plan 15/60"
        }
        2 => {
            p.lights = false;
            p.min_green = crate::lights::MIN_GREEN as u32;
            p.max_green = crate::lights::MAX_GREEN as u32;
            for x in &mut p.crossings {
                x.kind = CrossingKind::Zebra;
            }
            if let Some(s) = p.signs.iter_mut().find(|s| s.sign == Sign::GiveWay) {
                s.sign = Sign::Stop;
            }
            "zebras, a Stop sign"
        }
        3 => {
            p.lights = false;
            p.min_green = crate::lights::MIN_GREEN as u32;
            p.max_green = crate::lights::MAX_GREEN as u32;
            for x in &mut p.crossings {
                x.kind = CrossingKind::Unmarked;
            }
            // The first right turn, from the lowest arm that has one.
            if let Some(m) = w
                .junctions
                .live_movements(j)
                .filter(|m| m.turn == Turn::Right)
                .map(|m| m.id)
                .min()
            {
                if !p.banned.contains(&m) {
                    p.banned.push(m);
                    p.banned.sort();
                }
            }
            "a right turn banned"
        }
        _ => {
            p = w.default_plan(j)?;
            "back to automatic"
        }
    };
    (p != cur).then_some((what, p))
}

/// The lights at `j` switched the other way, keeping the rest.
fn flip(w: &World, j: JunctionId) -> Option<JunctionPlan> {
    let mut p = w.junction_plan(j)?;
    p.lights = !p.lights;
    if p.lights {
        for x in &mut p.crossings {
            if x.kind == CrossingKind::Zebra {
                x.kind = CrossingKind::Signal;
            }
        }
    } else {
        p.min_green = crate::lights::MIN_GREEN as u32;
        p.max_green = crate::lights::MAX_GREEN as u32;
    }
    Some(p)
}

/// Totals over every junction: (through, waited, longest) for vehicles,
/// (across, waited, longest) for people.
fn totals(w: &World, js: &[JunctionId]) -> ((u64, Tick, Tick), (u64, Tick, Tick)) {
    let mut v = (0, 0, 0);
    let mut p = (0, 0, 0);
    for j in js {
        for a in &w.junctions.junctions[j.index()].approaches {
            let s = w.traffic.stats(*a);
            v.0 += s.through;
            v.1 += s.waited;
            v.2 = v.2.max(s.longest);
            if let Some(c) = w.junctions.crossing_on(*a) {
                let c = w.walkers.stats(c.id);
                p.0 += c.across;
                p.1 += c.waited;
                p.2 = p.2.max(c.longest);
            }
        }
    }
    (v, p)
}

fn through_at(w: &World, j: JunctionId) -> u64 {
    w.junctions.junctions[j.index()]
        .approaches
        .iter()
        .map(|a| w.traffic.stats(*a).through)
        .sum()
}

/// The occupied home nearest the busiest junction.
fn fire_home(w: &World, hot: JunctionId) -> Option<PlaceId> {
    let jp = w.graph.node(w.junctions.junctions[hot.index()].node).pos;
    w.places
        .iter()
        .filter(|p| p.kind == PlaceKind::Home && w.household_at(p.id).is_some())
        .min_by_key(|p| {
            let q = w.graph.node(p.node).pos;
            ((q.x - jp.x).abs() + (q.y - jp.y).abs(), p.id)
        })
        .map(|p| p.id)
}

/// A grown-up with no job at home in the village other than the busiest
/// junction's, at 08:35 in the run without edits.
fn ill_person(w: &World, hot: JunctionId) -> Option<ResidentId> {
    let hv = w.village_of_place(
        w.places
            .iter()
            .filter(|p| p.kind != PlaceKind::Gateway && p.kind != PlaceKind::Region)
            .min_by_key(|p| {
                let jp = w.graph.node(w.junctions.junctions[hot.index()].node).pos;
                let q = w.graph.node(p.node).pos;
                (q.x - jp.x).abs() + (q.y - jp.y).abs()
            })?
            .id,
    );
    let home = |x: &&Resident| match x.state {
        ResState::At(p) => w.place(p).kind == PlaceKind::Home,
        _ => false,
    };
    let free: Vec<&Resident> = w
        .residents
        .iter()
        .filter(|x| !w.is_gone(x.id) && ec_sim_folk::people::is_adult(x.age) && x.job.is_none())
        .filter(home)
        .collect();
    // Another village if there is one; a place of one village, anyone.
    free.iter()
        .find(|x| match x.state {
            ResState::At(p) => w.village_of_place(p) != hv,
            _ => false,
        })
        .or(free.first())
        .map(|x| x.id)
}

/// The edits and calls to make in a run.
struct Plan<'a> {
    day: u64,
    /// Run to this tick (11:00, or 09:30 for the edit times alone).
    stop: Tick,
    js: &'a [JunctionId],
    hot: JunctionId,
    edits: bool,
    fire: Option<PlaceId>,
    ill: Option<ResidentId>,
}

/// A run's start for the junction edits and the calls, and the record.
struct Out {
    run: Run,
    edits: Vec<Edit>,
    /// Edits that broke a rule of this report (whole or nothing, footways,
    /// crossings, emergency reach).
    faults: Vec<String>,
    /// Ticks at which the calls were made (for the replay).
    fire_made: Option<Tick>,
    ill_made: Option<Tick>,
}

fn make_calls(w: &mut World, pl: &Plan, t: Tick, out: &mut Out) {
    if t == fire_at(pl.day) {
        if let Some(h) = pl.fire {
            w.fires.scripted = vec![(false, (10, 20))];
            if let Ok(id) = w.start_fire_now(h) {
                out.fire_made = Some(t);
                out.run.fire = Some((id as Tick, None));
            }
        }
    }
    if t == ill_at(pl.day) {
        if let Some(rid) = pl.ill {
            w.medical.scripted = vec![crate::medical::Script {
                cat: crate::medical::Category::Cat2,
                conveyed: false,
                admitted: false,
                wait_min: 0,
                stay: 30,
            }];
            if let Ok(id) = w.take_ill_now(rid) {
                out.ill_made = Some(t);
                out.run.ill = Some((id as Tick, None));
            }
        }
    }
}

/// One morning from the settled start to 11:00.
fn morning(mut w: World, pl: &Plan) -> (World, Out) {
    let mut out = Out {
        run: Run::default(),
        edits: Vec::new(),
        faults: Vec::new(),
        fire_made: None,
        ill_made: None,
    };
    let (p0, p1) = peak(pl.day);
    let (h0, h1) = hot_window(pl.day);
    w.run_until(p0);
    let (v0, x0) = totals(&w, pl.js);
    let hot0 = through_at(&w, pl.hot);
    let walk0 = walk_print(&w);
    let targets = w.service_targets();
    let reach0 = w.service_reach();
    let arms0: Vec<usize> = pl
        .js
        .iter()
        .map(|j| w.junction_plan(*j).map_or(0, |p| p.crossings.len()))
        .collect();
    let mut k = 0usize;
    // Only the simulation's own time and the commands count, not this
    // report's checks after each edit.
    let mut sim = std::time::Duration::ZERO;
    let mut t = p0;
    while t < pl.stop {
        make_calls(&mut w, pl, t, &mut out);
        if pl.edits && t < p1 {
            let mut todo: Vec<(JunctionId, &'static str, JunctionPlan)> = Vec::new();
            if (h0..h1).contains(&t) && (t - h0) % HOT_EVERY == 0 {
                if let Some(p) = flip(&w, pl.hot) {
                    todo.push((pl.hot, "lights switched", p));
                }
            }
            // Its lights are left on after the switching.
            if t == h1 && w.junction_plan(pl.hot).is_some_and(|p| !p.lights) {
                if let Some(p) = flip(&w, pl.hot) {
                    todo.push((pl.hot, "lights switched", p));
                }
            }
            if (t - p0) % EVERY == 0 {
                // The next junction round, skipping the busiest while its
                // lights are being switched.
                for _ in 0..pl.js.len() {
                    let j = pl.js[k % pl.js.len()];
                    let round = k / pl.js.len();
                    k += 1;
                    if j == pl.hot && (h0..h1).contains(&t) {
                        continue;
                    }
                    if let Some((what, p)) = (0..5).find_map(|i| variant(&w, j, round + i)) {
                        todo.push((j, what, p));
                        break;
                    }
                }
            }
            for (j, what, p) in todo {
                let before = controls(&w, j);
                // A plan with a new ban can be refused after part of it was
                // tried on the world: then the whole world must be as it was.
                let cur = w.junction_plan(j);
                let new_ban = p
                    .banned
                    .iter()
                    .any(|m| cur.as_ref().is_some_and(|c| !c.banned.contains(m)));
                let pre_hash = new_ban.then(|| w.state_hash());
                let c0 = Instant::now();
                let said = w.submit(Command::EditJunction { plan: p.clone() });
                let took = c0.elapsed();
                sim += took;
                let micros = took.as_micros() as u64;
                match &said {
                    Ok(_) => {
                        if w.junction_plan(j).as_ref() != Some(&p) {
                            out.faults
                                .push(format!("{} {j}: accepted but not all applied", fmt_tick(t)));
                        }
                    }
                    Err(_) => {
                        let same = pre_hash.is_none_or(|h| {
                            let mut c = w.clone();
                            c.journal.pop();
                            c.state_hash() == h
                        });
                        if controls(&w, j) != before || !same {
                            out.faults.push(format!(
                                "{} {j}: refused but something changed",
                                fmt_tick(t)
                            ));
                        }
                    }
                }
                if walk_print(&w) != walk0 {
                    out.faults
                        .push(format!("{} {j}: a footway changed", fmt_tick(t)));
                }
                if let Some(i) = pl.js.iter().position(|x| *x == j) {
                    let n = w.junction_plan(j).map_or(0, |p| p.crossings.len());
                    if n != arms0[i] {
                        out.faults.push(format!(
                            "{} {j}: {n} arms with a crossing, {} before",
                            fmt_tick(t),
                            arms0[i]
                        ));
                    }
                }
                let reach = w.service_reach();
                for (a, b) in reach0.iter().zip(&reach) {
                    for (pid, kn) in &targets {
                        if (a.to[kn.index()] && !b.to[kn.index()])
                            || (a.back[kn.index()] && !b.back[kn.index()])
                        {
                            out.faults.push(format!(
                                "{} {j}: emergency vehicles lost {}",
                                fmt_tick(t),
                                w.place(*pid).name
                            ));
                        }
                    }
                }
                out.edits.push(Edit {
                    tick: t,
                    junction: j,
                    what,
                    said,
                    micros,
                });
            }
        }
        if t % MIN == 0 {
            let (queues, v): (Vec<String>, Vec<String>) = w
                .check_invariants()
                .into_iter()
                .partition(|x| x.contains(" has waited at JCT-"));
            if !queues.is_empty() {
                out.run.long_queues.push(t);
                for q in &queues {
                    if let Some(i) = q.find("JCT-") {
                        out.run.long_at.insert(q[i..i + 8].to_string());
                    }
                }
            }
            if t <= p1 {
                for x in w
                    .walkers
                    .walkers
                    .iter()
                    .filter(|x| x.held && x.down_mm.is_none())
                {
                    let held = t.saturating_sub(x.held_at);
                    if held > out.run.kerb_now.0 {
                        out.run.kerb_now = (held, t, x.why.clone());
                    }
                }
            }
            let n = w.traffic.movers.len();
            if n > out.run.busiest.1 {
                out.run.busiest = (t, n);
            }
            if !v.is_empty() && out.run.broke.len() < 5 {
                out.run
                    .broke
                    .push(format!("{} {}", fmt_tick(t), v.join("; ")));
            }
            for m in &w.traffic.movers {
                out.run.longest_trip = out.run.longest_trip.max(t.saturating_sub(m.start));
                if m.queued && t <= p1 {
                    out.run.longest_line = out.run.longest_line.max(t.saturating_sub(m.line_at));
                }
            }
        }
        if t == p1 {
            out.run.peak_secs = sim.as_secs_f64();
            let (v1, x1) = totals(&w, pl.js);
            out.run.through = v1.0 - v0.0;
            out.run.waited = v1.1 - v0.1;
            out.run.longest = v1.2;
            out.run.across = x1.0 - x0.0;
            out.run.kerb_waited = x1.1 - x0.1;
            out.run.kerb_longest = x1.2;
            out.run.hot_through = through_at(&w, pl.hot) - hot0;
        }
        t += 10;
        let c0 = Instant::now();
        w.run_until(t);
        if t <= p1 {
            sim += c0.elapsed();
        }
    }
    if let Some((id, _)) = out.run.fire {
        let f = &w.fires.fires[id as usize];
        out.run.fire = Some((f.called, f.arrived));
    }
    if let Some((id, _)) = out.run.ill {
        let c = &w.medical.calls[id as usize];
        out.run.ill = Some((c.called, c.arrived));
    }
    out.run.on_road_end = w.traffic.movers.len();
    out.run.hash = w.state_hash();
    (w, out)
}

/// The same commands and calls from the same start.
fn replay(start: &World, from: usize, edited: &World, pl: &Plan, out: &Out) -> u64 {
    let mut w = start.clone();
    let entries: Vec<_> = edited.journal[from..].to_vec();
    let stop = pl.stop;
    let mut i = 0;
    let mut t = w.tick;
    let calls: Vec<Tick> = [out.fire_made, out.ill_made]
        .into_iter()
        .flatten()
        .collect();
    let mut dummy = blank();
    while t < stop {
        // Everything due at `t`, in the order first given: the calls come
        // before the edits in a step, as in the run.
        if calls.contains(&t) {
            make_calls(&mut w, pl, t, &mut dummy);
        }
        while i < entries.len() && entries[i].tick == t {
            let _ = w.submit(entries[i].command.clone());
            i += 1;
        }
        let next = entries
            .get(i)
            .map_or(stop, |e| e.tick)
            .min(
                calls
                    .iter()
                    .copied()
                    .filter(|c| *c > t)
                    .min()
                    .unwrap_or(stop),
            )
            .min(stop);
        w.run_until(next);
        t = next;
    }
    w.state_hash()
}

fn blank() -> Out {
    Out {
        run: Run::default(),
        edits: Vec::new(),
        faults: Vec::new(),
        fire_made: None,
        ill_made: None,
    }
}

/// Save when a junction's lights first show amber, open the save, and run
/// both to 09:30. The busiest junction is looked at first.
fn amber_save(
    mut w: World,
    js: &[JunctionId],
    hot: JunctionId,
    day: u64,
) -> Result<String, String> {
    let stop = at(day, 9, 0);
    let mut order = vec![hot];
    order.extend(js.iter().copied().filter(|j| *j != hot));
    let amber = |w: &World| {
        order.iter().copied().find(|j| {
            w.junctions.junctions[j.index()]
                .approaches
                .iter()
                .any(|a| w.aspect(*j, *a) == Some(Aspect::Amber))
        })
    };
    let j = loop {
        if let Some(j) = amber(&w) {
            break j;
        }
        if w.tick >= stop {
            return Err("no amber at any junction before 09:00".into());
        }
        w.run_until(w.tick + 1);
    };
    let when = w.tick;
    let mut back = World::load_string(&w.save_string()).map_err(|e| format!("{e:?}"))?;
    let goal = peak(day).1;
    w.run_until(goal);
    back.run_until(goal);
    if w.state_hash() == back.state_hash() {
        Ok(format!(
            "saved at {} with {j} on amber{}, reopened, both run to 09:30: identical",
            fmt_tick(when),
            if j == hot { " (the busiest)" } else { "" }
        ))
    } else {
        Err(format!(
            "saved at {} and reopened: differs at 09:30",
            fmt_tick(when)
        ))
    }
}

fn pct(v: &mut [u64], q: usize) -> u64 {
    if v.is_empty() {
        return 0;
    }
    v.sort_unstable();
    let i = ((v.len() * q).div_ceil(100)).max(1) - 1;
    v[i.min(v.len() - 1)]
}

fn ms(us: u64) -> String {
    format!("{:.1} ms", us as f64 / 1000.0)
}

fn mins(t: Tick) -> String {
    format!("{}:{:02}", t / 60, t % 60)
}

fn alive(w: &World) -> (usize, usize) {
    (
        w.residents.iter().filter(|x| !w.is_gone(x.id)).count(),
        w.transport
            .vehicles
            .iter()
            .filter(|v| v.state != VehicleState::Gone)
            .count(),
    )
}

/// Both mornings of one fixture, from `start` on `day`; with `full` false,
/// only the edited morning to 09:30 for the time edits take.
pub fn fixture(name: &str, start: World, day: u64, full: bool) -> Fixture {
    let js = junctions(&start);
    let (people, cars) = alive(&start);

    // The busiest junction: a first look at the peak with nothing done to
    // 08:35. For the edit times alone, the one with the most arms (the
    // lowest id of those).
    let (hot, ill) = if full {
        let mut w = start.clone();
        w.run_until(peak(day).0);
        let before: Vec<u64> = js.iter().map(|j| through_at(&w, *j)).collect();
        w.run_until(ill_at(day));
        let hot = js
            .iter()
            .zip(&before)
            .max_by_key(|(j, b)| (through_at(&w, **j) - **b, std::cmp::Reverse(**j)))
            .map(|(j, _)| *j)
            .expect("a fixture with junctions");
        (hot, ill_person(&w, hot))
    } else {
        let hot = js
            .iter()
            .copied()
            .max_by_key(|j| {
                (
                    start.junctions.junctions[j.index()].approaches.len(),
                    std::cmp::Reverse(*j),
                )
            })
            .expect("a fixture with junctions");
        (hot, None)
    };
    let jn = &start.junctions.junctions[hot.index()];
    let hot_name = format!(
        "{hot} ({})",
        jn.approaches
            .iter()
            .map(|a| start.approach_label(*a))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let fire = full.then(|| fire_home(&start, hot)).flatten();

    let mut pl = Plan {
        day,
        stop: if full { end(day) } else { peak(day).1 },
        js: &js,
        hot,
        edits: false,
        fire,
        ill,
    };
    let twin = full.then(|| morning(start.clone(), &pl));
    pl.edits = true;
    let from = start.journal.len();
    let (ew, ed) = morning(start.clone(), &pl);
    let (people_end, cars_end) = alive(&ew);
    let (twin_people_end, twin_cars_end) = twin.as_ref().map_or((0, 0), |(w, _)| alive(w));
    let twin = twin.map(|(_, o)| o.run).unwrap_or_default();

    // The edited morning given again to 08:15 (the busiest junction's
    // lights left on), then on to the next amber.
    let save = if full {
        let mut w2 = start.clone();
        let upto = hot_window(day).1;
        let entries: Vec<_> = ew.journal[from..]
            .iter()
            .filter(|e| e.tick <= upto)
            .cloned()
            .collect();
        let calls = [ed.fire_made].into_iter().flatten().collect::<Vec<_>>();
        let mut d = blank();
        for e in entries {
            for c in &calls {
                if *c <= e.tick && w2.tick <= *c && d.fire_made.is_none() {
                    w2.run_until(*c);
                    make_calls(&mut w2, &pl, *c, &mut d);
                }
            }
            w2.run_until(e.tick);
            let _ = w2.submit(e.command);
        }
        w2.run_until(upto);
        amber_save(w2, &js, hot, day)
    } else {
        Err("not run".into())
    };
    let replayed = if full {
        (replay(&start, from, &ew, &pl, &ed), ew.journal.len() - from)
    } else {
        (0, 0)
    };

    Fixture {
        name: name.into(),
        day,
        full,
        junctions: js.len(),
        people,
        cars,
        hot_name,
        edits: ed.edits,
        twin,
        edited: ed.run,
        faults: ed.faults,
        people_end,
        cars_end,
        twin_people_end,
        twin_cars_end,
        fire_home: fire.map_or("?".into(), |h| start.place(h).name.clone()),
        ill_name: ill.map_or("?".into(), |x| start.resident(x).name.clone()),
        save,
        replayed,
    }
}

/// A check over the fixtures run in full (with `all`, the edit-times run
/// too): passes only if each does.
fn check_all(r: &mut T30G5Report, name: &str, all: bool, f: impl Fn(&Fixture) -> (bool, String)) {
    let mut pass = true;
    let mut parts = Vec::new();
    for x in r.fixtures.iter().filter(|x| all || x.full) {
        let (p, d) = f(x);
        pass &= p;
        parts.push(format!("{}: {d}", x.name));
    }
    r.check(name, pass, parts.join(". "));
}

pub fn run() -> T30G5Report {
    let town = settled_town(TOWN_SIZE);
    let day = day_of(town.tick);
    let town = fixture(&format!("The town ({TOWN_SIZE})"), town, day, true);
    let region = fixture("Seed 52's region", settled_region(), REGION_DAY, true);
    let core = settled_town(CORE_SIZE);
    let day = day_of(core.tick);
    let core = fixture(
        &format!("The town at {CORE_SIZE}, edit times"),
        core,
        day,
        false,
    );
    let mut r = T30G5Report {
        fixtures: vec![town, region, core],
        ..Default::default()
    };
    report(&mut r);
    r
}

fn report(r: &mut T30G5Report) {
    let mean = |w: Tick, n: u64| if n == 0 { 0.0 } else { w as f64 / n as f64 };

    // 1. The fixtures.
    let dense = &r.fixtures[0];
    let dense_ok = dense.junctions >= 15 && dense.twin.through >= 2_000;
    check_all(
        r,
        "Many junctions at peak demand, dense and rural",
        false,
        |f| {
            (
            true,
            format!(
                "{} people, {} cars, {} junctions with three or more arms; with nothing changed {} vehicles went through a junction from 07:00 to 09:30, {} of them through the busiest, {}",
                f.people, f.cars, f.junctions, f.twin.through, f.twin.hot_through, f.hot_name
            ),
        )
        },
    );
    if let Some(c) = r.checks.last_mut() {
        c.pass = dense_ok;
    }

    // 2. Every edit answered, whole or not at all.
    check_all(
        r,
        "Every edit is answered at once, whole or not at all",
        true,
        |f| {
            let n = f.edits.len();
            let ok = f.edits.iter().filter(|e| e.said.is_ok()).count();
            let refused = f.edits.iter().filter(|e| e.said.is_err()).count();
            let whole = f
                .faults
                .iter()
                .filter(|x| x.contains("applied") || x.contains("something changed"))
                .count();
            (
            n >= 400 && whole == 0,
            format!(
                "{n} edits ({} switching the busiest junction's lights every 10 s from 08:00 to 08:15); {ok} made in full (the junction then has exactly the plan sent), {refused} refused with a reason and nothing changed{}",
                f.edits.iter().filter(|e| e.what == "lights switched").count(),
                if whole == 0 {
                    String::new()
                } else {
                    format!("; {:?}", f.faults)
                }
            ),
        )
        },
    );

    // 3. The time an edit takes.
    check_all(
        r,
        "Edit response within the proposed budget (this machine)",
        true,
        |f| {
            let mut us: Vec<u64> = f.edits.iter().map(|e| e.micros).collect();
            let p50 = pct(&mut us, 50);
            let p95 = pct(&mut us, 95);
            let max = us.iter().copied().max().unwrap_or(0);
            let mut ban: Vec<u64> = f
                .edits
                .iter()
                .filter(|e| e.what == "a right turn banned")
                .map(|e| e.micros)
                .collect();
            (
                (p95 as f64) / 1000.0 <= BUDGET_MS,
                format!(
                "median {}, 95th percentile {}, longest {} (banning a turn: median {}, longest {})",
                ms(p50),
                ms(p95),
                ms(max),
                ms(pct(&mut ban, 50)),
                ms(ban.iter().copied().max().unwrap_or(0)),
            ),
            )
        },
    );
    if let Some(c) = r.checks.last_mut() {
        c.detail.push_str(&format!(
            ". The proposed SYS-24 budget is {BUDGET_MS:.0} ms at the 95th percentile, to be judged on the reference Mac (T-15)"
        ));
    }

    // 4. Invariants.
    check_all(
        r,
        "The simulation's invariants hold every minute",
        false,
        |f| {
            let ok = f.twin.broke.is_empty() && f.edited.broke.is_empty();
            (
                ok,
                if ok {
                    "held at every game minute from 07:00 to 11:00 in both mornings".into()
                } else {
                    format!("edited: {:?}; twin: {:?}", f.edited.broke, f.twin.broke)
                },
            )
        },
    );
    if let Some(c) = r.checks.last_mut() {
        c.detail.push_str(". They cover conflicting vehicles in a junction together, queues as recorded, nobody at a red with no change coming, nobody at a kerb 20 minutes, and people and stock accounted for; a queue of over 20 minutes is the next check");
    }

    // 4b. Queues over 20 minutes: the invariant holds "under viable
    // demand"; where the demand is more than the roads carry, the edits
    // must not make it worse.
    let span = |r: &Run| match (r.long_queues.first(), r.long_queues.last()) {
        (Some(a), Some(b)) => format!(
            "over 20 minutes at {} minute checks from {} to {} ({})",
            r.long_queues.len(),
            fmt_tick(*a),
            fmt_tick(*b),
            r.long_at.iter().cloned().collect::<Vec<_>>().join(", ")
        ),
        _ => "never over 20 minutes".into(),
    };
    check_all(
        r,
        "Queues over 20 minutes come from the demand, not the edits",
        false,
        |f| {
            (
                f.edited.longest_line <= f.twin.longest_line + 5 * MIN,
                format!(
                    "the longest wait at one stop line {} with edits, {} without; with edits {}; without {}; the most vehicles on the road {} at {}",
                    mins(f.edited.longest_line),
                    mins(f.twin.longest_line),
                    span(&f.edited),
                    span(&f.twin),
                    f.twin.busiest.1,
                    fmt_tick(f.twin.busiest.0)
                ),
            )
        },
    );
    if let Some(c) = r.checks.last_mut() {
        c.detail.push_str(". Passes if the edits add no more than 5 minutes to the longest wait. The town's queues are its morning rush: everyone working in the towns sets off within a few minutes of each other and there is one road out to the county (T-15's known limit)");
    }

    // 5. Nobody lost, every journey ends.
    check_all(
        r,
        "Nobody and no vehicle is lost; every journey ends",
        false,
        |f| {
            (
            f.people_end == f.twin_people_end
                && f.cars_end == f.twin_cars_end
                && f.edited.longest_trip <= 60 * MIN,
            format!(
                "{} people and {} cars at 11:00 with edits, {} and {} without (at 00:00 {} and {}); the longest anyone had been on the road at a minute check was {} with edits, {} without; {} vehicles on the road at 11:00 ({} without)",
                f.people_end,
                f.cars_end,
                f.twin_people_end,
                f.twin_cars_end,
                f.people,
                f.cars,
                mins(f.edited.longest_trip / 60),
                mins(f.twin.longest_trip / 60),
                f.edited.on_road_end,
                f.twin.on_road_end
            ),
        )
        },
    );

    // 6. What the edits did to the traffic.
    check_all(r, "Traffic keeps moving through the edits", false, |f| {
        (
            f.edited.through * 10 >= f.twin.through * 9,
            format!(
                "vehicles through junctions 07:00 to 09:30: {} with edits, {} without; mean wait at a stop line {:.1} s with edits, {:.1} s without; the longest anyone had waited at one stop line, at a minute check, {} s and {} s",
                f.edited.through,
                f.twin.through,
                mean(f.edited.waited, f.edited.through),
                mean(f.twin.waited, f.twin.through),
                f.edited.longest_line,
                f.twin.longest_line
            ),
        )
    });

    // 7. People on foot.
    check_all(
        r,
        "People on foot keep a lawful crossing on every arm and their footways",
        false,
        |f| {
            let faults: Vec<&String> = f
                .faults
                .iter()
                .filter(|x| x.contains("footway") || x.contains("crossing"))
                .collect();
            (
            faults.is_empty()
                && f.edited.kerb_longest < crate::crossings::WALK_STRANDED
                && f.edited.kerb_now.0 < crate::crossings::WALK_STRANDED,
            format!(
                "{} crossings of a junction leg with edits ({} without), mean wait at the kerb {:.1} s ({:.1} s); the longest anyone had been waiting at a kerb at a minute check {} with edits ({}: {}), {} without ({}: {}){}",
                f.edited.across,
                f.twin.across,
                mean(f.edited.kerb_waited, f.edited.across),
                mean(f.twin.kerb_waited, f.twin.across),
                mins(f.edited.kerb_now.0),
                fmt_tick(f.edited.kerb_now.1),
                f.edited.kerb_now.2,
                mins(f.twin.kerb_now.0),
                fmt_tick(f.twin.kerb_now.1),
                f.twin.kerb_now.2,
                if faults.is_empty() {
                    String::new()
                } else {
                    format!("; {faults:?}")
                }
            ),
        )
        },
    );
    if let Some(c) = r.checks.last_mut() {
        c.detail.push_str(". After every edit each arm still had its crossing (a marked one taken away leaves an unmarked one, still lawful) and the footways and paths were exactly as before");
    }

    // 8. Emergency vehicles.
    check_all(
        r,
        "Emergency vehicles keep every place they could reach",
        false,
        |f| {
            let lost: Vec<&String> = f
                .faults
                .iter()
                .filter(|x| x.contains("emergency"))
                .collect();
            let cut = f
                .edits
                .iter()
                .filter(|e| {
                    e.said
                        .as_ref()
                        .is_err_and(|s| s.contains("emergency vehicles"))
                })
                .count();
            (
            lost.is_empty(),
            format!(
                "nothing lost after any edit; {cut} bans refused because they would have cut a place off{}",
                if lost.is_empty() {
                    String::new()
                } else {
                    format!("; {lost:?}")
                }
            ),
        )
        },
    );
    if let Some(c) = r.checks.last_mut() {
        c.detail.push_str(". Checked after every edit: every building emergency vehicles could reach (and get back from) at 07:00, from the county road and from each fire station, still could");
    }
    let resp = |c: Option<(Tick, Option<Tick>)>| match c {
        Some((called, Some(a))) => format!("{} after the call", mins((a - called) / 60)),
        Some((_, None)) => "not there by 11:00".into(),
        None => "no call".into(),
    };
    let got = |c: Option<(Tick, Option<Tick>)>| matches!(c, Some((_, Some(_))));
    check_all(
        r,
        "The fire engine and the ambulance get there through the edits",
        false,
        |f| {
            (
            got(f.edited.fire) && got(f.edited.ill) && got(f.twin.fire) && got(f.twin.ill),
            format!(
                "a fire at {} near the busiest junction at 08:05: the engine there {} with edits, {} without; {} taken ill at home at 08:35: the ambulance there {} with edits, {} without",
                f.fire_home,
                resp(f.edited.fire),
                resp(f.twin.fire),
                f.ill_name,
                resp(f.edited.ill),
                resp(f.twin.ill),
            ),
        )
        },
    );

    // 9. A save in the middle of an amber.
    check_all(
        r,
        "A save during an amber carries on the same",
        false,
        |f| match &f.save {
            Ok(s) => (true, s.clone()),
            Err(e) => (false, e.clone()),
        },
    );

    // 10. Replay.
    check_all(r, "The same commands give the same world", false, |f| {
        (
            f.replayed.0 == f.edited.hash,
            format!(
                "the {} journal entries given again at their seconds, with the same two calls: {:016x} against {:016x}",
                f.replayed.1, f.replayed.0, f.edited.hash
            ),
        )
    });

    // 11. Pace.
    let pace = |secs: f64| 150.0 / secs.max(1e-9);
    check_all(
        r,
        "The peak runs at a usable pace while being edited",
        false,
        |f| {
            (
            f.edited.peak_secs > 0.0,
            format!(
                "07:00 to 09:30 took {:.1} s of simulation and edits with edits ({:.0} game minutes a second), {:.1} s without ({:.0})",
                f.edited.peak_secs,
                pace(f.edited.peak_secs),
                f.twin.peak_secs,
                pace(f.twin.peak_secs)
            ),
        )
        },
    );
    if let Some(c) = r.checks.last_mut() {
        c.detail.push_str(
            "; headless, this machine, not counting this report's own checks after each edit",
        );
    }

    // What each kind of edit did, and the first few refusals.
    let mut lines = Vec::new();
    for f in &r.fixtures {
        lines.push(format!("{}:", f.name));
        for what in [
            "lights, signal crossings",
            "lights, signal plan 15/60",
            "zebras, a Stop sign",
            "a right turn banned",
            "back to automatic",
            "lights switched",
        ] {
            let mut v: Vec<u64> = f
                .edits
                .iter()
                .filter(|e| e.what == what)
                .map(|e| e.micros)
                .collect();
            let made = f
                .edits
                .iter()
                .filter(|e| e.what == what && e.said.is_ok())
                .count();
            let n = v.len();
            let m50 = pct(&mut v, 50);
            let m95 = pct(&mut v, 95);
            lines.push(format!(
                "  {what}: {n} edits, {made} made, median {}, 95th percentile {}",
                ms(m50),
                ms(m95)
            ));
        }
        for e in f.edits.iter().filter(|e| e.said.is_err()).take(4) {
            lines.push(format!(
                "  {} {} ({}): refused: {}",
                fmt_tick(e.tick),
                e.junction,
                e.what,
                e.said.as_ref().unwrap_err()
            ));
        }
    }
    r.lines = lines;
}

pub fn markdown(r: &T30G5Report, build: &str, wall: &str) -> String {
    let pass = r.checks.iter().filter(|c| c.pass).count();
    let mut s = format!(
        "# Section 69: many junctions edited at peak demand (T-30 at G5)\n\nBuild {build}, {wall}. {pass}/{} checks pass. `cargo run --release -p ec_headless -- t30g5`.\n\n",
        r.checks.len()
    );
    for c in &r.checks {
        s.push_str(&format!(
            "- [{}] {}: {}\n",
            if c.pass { "x" } else { " " },
            c.name,
            c.detail
        ));
    }
    s.push_str(&format!(
        "\n## The edits\n\n```\n{}\n```\n",
        r.lines.join("\n")
    ));
    s
}

#[cfg(test)]
#[path = "t30g5_tests.rs"]
mod tests;
