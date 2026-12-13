//! T-22 G2 part 2: metro and tram lines in the dense district, with
//! changes between them (Section 46; SYS-02, 04, 10, 21).
//!
//! The fixture is the G1 dense district (`paired::dense`, about 3,200
//! people in 1,500 homes) with, built through ordinary commands once it
//! has filled:
//!
//! - **Westworks**, a works quarter of joiners' workshops, a carrier's
//!   yard and a pub, 1.7 km west along a new road (the West Road), whose
//!   jobs the district's job seekers take;
//! - **Northfield**, an estate of blocks of flats 1.3 km north up a new
//!   road (the North Road) from the district's spine street, filled by
//!   newcomers;
//! - the **Westworks line** (metro), underground from Westworks to Market
//!   at the district's west end and on, under the district's streets and
//!   homes, to Spine North at the top of its spine street;
//! - the **Northfield line** (tram), along the North Road and the spine
//!   street from Northfield to Spine North (beside the metro station) and
//!   Market Cross (beside the bus stop).
//!
//! A household is invited to Northfield before the newcomers come, with a
//! joiner who works at Westworks: their way to work is the tram to Spine
//! North, a walk to the metro and the metro to Westworks.

use crate::acceptance::Check;
use crate::geo::{EdgeKind, Mode};
use crate::lines::{
    access_walk_mm, walk_ticks, LineMode, LineRun, LAYOVER, LINE_MARGIN, METRO_DEPTH_MM,
};
use crate::model::*;
use crate::paired::{self, Paired};
use crate::settlement::MemberSpec;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_clock, fmt_tick, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};
use ec_sim_economy::ledger::{Account, Ledger};
use std::collections::{BTreeMap, BTreeSet};

pub const TRANSIT_NAME: &str = "t22-transit";
pub const TRANSIT_VERSION: u32 = 1;

/// The West Road leaves the district's middle street here and runs west.
const WEST_FROM: i64 = -320;
const WORKS_FROM: i64 = -2_000;
const WORKS_TO: i64 = -2_400;
/// The North Road leaves the spine's north end and runs north.
const SPINE_X: i64 = 280;
const NORTH_FROM: i64 = 160;
const NORTH_TO: i64 = 1_560;
/// Northfield's streets, branching west off the North Road.
const ESTATE_STREETS: [i64; 2] = [1_400, 1_460];
const ESTATE_LEN: i64 = 240;

/// Westworks' metro station, between the workshops on the north side.
const WORKS_STATION_X: i64 = -2_200;

#[derive(Clone)]
pub struct Transit {
    pub p: Paired,
    pub rejected: Vec<String>,
    pub metro: u32,
    pub tram: u32,
    /// Stations and stops by name.
    pub westworks: PlaceId,
    pub market: PlaceId,
    pub spine_north: PlaceId,
    pub northfield_stop: PlaceId,
    pub spine_north_stop: PlaceId,
    pub market_cross: PlaceId,
    /// The invited Northfield household: (home, people); the first works
    /// at Westworks.
    pub invited: (PlaceId, Vec<ResidentId>),
    pub fill_days: u64,
    /// The first weekday after Northfield filled.
    pub day: u64,
}

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn road(out: &mut Vec<Command>, a: (i64, i64), b: (i64, i64), kind: EdgeKind) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx.abs().max(dy.abs());
    let n = (len + 199) / 200;
    for i in 0..n {
        let p = (a.0 + dx * i / n, a.1 + dy * i / n);
        let q = (a.0 + dx * (i + 1) / n, a.1 + dy * (i + 1) / n);
        out.push(Command::BuildRoad {
            a: m(p.0, p.1),
            b: m(q.0, q.1),
            kind,
            bend: None,
            raised: false,
        });
    }
}

fn place(out: &mut Vec<Command>, def: &str, x: i64, y: i64, rot: u32) {
    out.push(Command::PlaceBuilding {
        def: def.into(),
        front: m(x, y),
        rot,
    });
}

/// Plots along a street at `y` from `x0` going west to `x1`, both sides,
/// skipping `gap` (x from, x to) on the north side.
fn plots(
    out: &mut Vec<Command>,
    y: i64,
    x0: i64,
    x1: i64,
    pick: impl Fn(usize) -> (&'static str, i64),
    gap: Option<(i64, i64)>,
) {
    let mut k = 0;
    for (side_y, rot) in [(y + 6, 0u32), (y - 6, 2u32)] {
        let mut x = x0;
        loop {
            let (def, w) = pick(k);
            if x - w < x1 {
                break;
            }
            let (lo, hi) = (x - w, x);
            if rot == 0 {
                if let Some((g0, g1)) = gap {
                    if hi > g0 && lo < g1 {
                        x = g0 - 3;
                        continue;
                    }
                }
            }
            place(out, def, x - w / 2, side_y, rot);
            k += 1;
            x -= w + 3;
        }
    }
}

fn member(given: &str, age: u32, job: Option<&str>) -> MemberSpec {
    MemberSpec {
        given: given.into(),
        age,
        job: job.map(str::to_string),
        sociable: None,
    }
}

/// Name a station or stop (and its building): the fixture's own names.
fn name_stop(w: &mut World, p: PlaceId, name: &str) {
    let b = w.place(p).building;
    w.buildings[b.index()].name = name.into();
    w.places[p.index()].name = name.into();
}

fn find(w: &World, def: &str, n: usize) -> PlaceId {
    let b = w
        .building_defs
        .iter()
        .enumerate()
        .filter(|(_, d)| *d == def)
        .nth(n)
        .map(|(i, _)| BuildingId(i as u32))
        .unwrap_or_else(|| panic!("transit city: {def} {n}"));
    w.places
        .iter()
        .find(|p| p.building == b)
        .map(|p| p.id)
        .unwrap()
}

/// The transit city: the dense district, Westworks, Northfield and the
/// two lines, filled, at the start of a weekday.
pub fn transit_city() -> Transit {
    let mut p = paired::dense();
    let mut out = Vec::new();
    // The West Road and Westworks.
    road(&mut out, (WEST_FROM, 0), (WORKS_FROM, 0), EdgeKind::Street);
    road(&mut out, (WORKS_FROM, 0), (WORKS_TO, 0), EdgeKind::Street);
    place(&mut out, crate::lines::METRO_DEF, WORKS_STATION_X, 6, 0);
    plots(
        &mut out,
        0,
        WORKS_FROM - 10,
        WORKS_TO + 5,
        |k| match k {
            7 => ("ec.pub", 16),
            20 => ("ec.yard", 12),
            _ => ("ec.workshop", 14),
        },
        Some((WORKS_STATION_X - 8, WORKS_STATION_X + 8)),
    );
    // Market station at the district's west end.
    place(&mut out, crate::lines::METRO_DEF, -345, 6, 0);
    // The North Road and Northfield.
    road(
        &mut out,
        (SPINE_X, NORTH_FROM),
        (SPINE_X, NORTH_TO),
        EdgeKind::Street,
    );
    for y in ESTATE_STREETS {
        road(
            &mut out,
            (SPINE_X, y),
            (SPINE_X - ESTATE_LEN, y),
            EdgeKind::Street,
        );
    }
    for ly in [1_370, 1_430, 1_490] {
        road(
            &mut out,
            (SPINE_X, ly),
            (SPINE_X - ESTATE_LEN, ly),
            EdgeKind::ServiceLane,
        );
    }
    for y in ESTATE_STREETS {
        plots(
            &mut out,
            y,
            SPINE_X - 12,
            SPINE_X - ESTATE_LEN + 5,
            |_| ("ec.flats_block", 14),
            None,
        );
    }
    // Spine North (metro) and the tram stops, east of the spine and the
    // North Road.
    place(&mut out, crate::lines::METRO_DEF, 288, 210, 3);
    place(&mut out, crate::lines::TRAM_DEF, 285, 1_430, 3);
    place(&mut out, crate::lines::TRAM_DEF, 285, 185, 3);
    place(&mut out, crate::lines::TRAM_DEF, 285, -20, 3);
    let mut rejected = Vec::new();
    for c in out {
        if let Err(e) = p.w.submit(c.clone()) {
            rejected.push(format!("{}: {e}", crate::world::command_label(&c)));
        }
    }
    let w = &mut p.w;
    let westworks = find(w, crate::lines::METRO_DEF, 0);
    let market = find(w, crate::lines::METRO_DEF, 1);
    let spine_north = find(w, crate::lines::METRO_DEF, 2);
    let northfield_stop = find(w, crate::lines::TRAM_DEF, 0);
    let spine_north_stop = find(w, crate::lines::TRAM_DEF, 1);
    let market_cross = find(w, crate::lines::TRAM_DEF, 2);
    for (p, n) in [
        (westworks, "Westworks station"),
        (market, "Market station"),
        (spine_north, "Spine North station"),
        (northfield_stop, "Northfield stop"),
        (spine_north_stop, "Spine North stop"),
        (market_cross, "Market Cross stop"),
    ] {
        name_stop(w, p, n);
    }
    for (mode, name, stops) in [
        (
            LineMode::Metro,
            "Westworks",
            vec![westworks, market, spine_north],
        ),
        (
            LineMode::Tram,
            "Northfield",
            vec![northfield_stop, spine_north_stop, market_cross],
        ),
    ] {
        if let Err(e) = w.submit(Command::BuildLine {
            mode,
            name: name.into(),
            stops,
        }) {
            rejected.push(format!("line {name}: {e}"));
        }
    }
    // The Okafors, Northfield: Chidi works at Westworks.
    let home = w
        .places
        .iter()
        .filter(|pl| pl.kind == PlaceKind::Home)
        .filter(|pl| w.graph.node(pl.node).pos.y > 1_000_000)
        .map(|pl| pl.id)
        .next()
        .expect("a Northfield flat");
    let first = w.residents.len() as u32;
    w.submit(Command::InviteHousehold {
        home,
        surname: "Okafor".into(),
        members: vec![
            member("Chidi", 38, Some("Joiner")),
            member("Ngozi", 36, None),
        ],
        kin: None,
    })
    .expect("transit city: invite the Okafors");
    let invited = (home, vec![ResidentId(first), ResidentId(first + 1)]);
    // Newcomers fill Northfield.
    let start = ec_sim_core::time::day_of(w.tick);
    let mut days = 0;
    while !w.vacant_homes().is_empty() && days < 10 {
        days += 1;
        w.run_until(at(start + days, 0, 0));
    }
    let mut day = start + days + 1;
    while (day - 1) % 7 >= 5 {
        day += 1;
    }
    w.run_until(at(day, 0, 0) - TICKS_PER_DAY / 2);
    Transit {
        p,
        rejected,
        metro: 0,
        tram: 1,
        westworks,
        market,
        spine_north,
        northfield_stop,
        spine_north_stop,
        market_cross,
        invited,
        fill_days: days,
        day,
    }
}

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;

/// The metro is stopped on the disrupted twin at this time, for this long:
/// the 08:10 from Spine North, with people going to work at Westworks, is
/// between Spine North and Market.
pub const SUSPEND_AT: (u64, u64, u64) = (8, 10, 20);
pub const SUSPEND_MIN: u32 = 40;
/// Places in a tram on the crowded twin.
pub const CROWDED_PLACES: u32 = 6;

// ------------------------------------------------------------ watching

/// How often riders aboard and platforms are looked at.
const SIGHT: Tick = 70;

/// A walk seen starting: (who, from, to, set off, due).
type Walk = (ResidentId, PlaceId, PlaceId, Tick, Tick);

/// What a watched day showed.
#[derive(Clone, Debug, Default)]
pub struct Day {
    pub walks: Vec<Walk>,
    /// Walks that used escalators, and height checks made on them.
    pub escalator_walks: u64,
    pub escalator_checks: u64,
    pub escalator_misses: Vec<String>,
    /// Runs that finished (or were cancelled) in the day.
    pub runs: Vec<LineRun>,
    /// Deliveries to shops: (shop, tick, units, at the goods door).
    pub deliveries: Vec<(ShopId, Tick, i64, bool)>,
    /// Fares in the books: (metro p, tram p, entries).
    pub fares: (i64, i64, u64),
    pub hourly: u64,
    pub violations: Vec<String>,
    /// Metro riders' heights sampled while aboard: (samples, not at depth).
    pub depth_samples: u64,
    pub depth_misses: Vec<String>,
    pub stats_before: crate::lines::LineStats,
    pub stats_after: crate::lines::LineStats,
    /// The most on a platform at once, and when.
    pub most_waiting: (usize, Tick),
    /// A command given part way through, and its answer.
    pub acted: Option<Result<String, String>>,
    pub wall_s: f64,
}

/// Watch `w` through `[start, end)`: walks, escalators, runs, books;
/// `act` is a command to give at a time on the way.
fn watch(w: &mut World, start: Tick, end: Tick, mut act: Option<(Tick, Command)>) -> Day {
    let t0 = std::time::Instant::now();
    let mut day = Day::default();
    w.run_until(start);
    day.stats_before = w.lines.stats.clone();
    let mut seen: Vec<u64> = w.residents.iter().map(|r| r.trip_seq).collect();
    let mut ledger_seen = w.ledger.len();
    let mut runs_seen: BTreeSet<u32> = w.lines.past.iter().map(|r| r.id).collect();
    // Height checks due: (resident, trip, height wanted, what).
    let mut due: BTreeMap<Tick, Vec<(ResidentId, u64, i64, String)>> = BTreeMap::new();
    let mut next_hour = start + HOUR;
    // Sightings every 70 s, out of step with the 10 minute timetable.
    let mut next_sample = start + SIGHT;
    while w.tick < end {
        let next_ev = w.events.keys().next().map(|k| k.0).unwrap_or(end);
        let next_ck = due.keys().next().copied().unwrap_or(end);
        let next_act = act.as_ref().map(|a| a.0).unwrap_or(end);
        let t = next_ev
            .min(next_ck)
            .min(end)
            .min(next_hour)
            .min(next_sample)
            .min(next_act);
        if t > w.tick {
            w.run_until(t);
            continue;
        }
        let now = w.tick;
        if act.as_ref().is_some_and(|a| a.0 <= now) {
            let (_, c) = act.take().unwrap();
            day.acted = Some(w.submit(c));
        }
        if let Some(list) = due.remove(&now) {
            for (r, seq, want, what) in list {
                let res = w.resident(r);
                if res.trip_seq != seq || !matches!(res.state, ResState::Walking(_)) {
                    day.escalator_misses.push(format!(
                        "{} {}: no longer on that walk at {}",
                        res.name,
                        what,
                        fmt_tick(now)
                    ));
                    continue;
                }
                let z = w.resident_pos(r).z;
                day.escalator_checks += 1;
                if (z - want).abs() > 500 {
                    day.escalator_misses.push(format!(
                        "{} {}: {} m at {}, not {} m",
                        res.name,
                        what,
                        z as f64 / 1000.0,
                        fmt_tick(now),
                        want as f64 / 1000.0
                    ));
                }
            }
        }
        if now >= next_hour {
            next_hour += HOUR;
            day.hourly += 1;
            for v in w.check_invariants() {
                if day.violations.len() < 20 {
                    day.violations.push(format!("{}: {v}", fmt_tick(now)));
                }
            }
        }
        if now >= next_sample {
            next_sample += SIGHT;
            let n = w.lines.waiting.len();
            if n > day.most_waiting.0 {
                day.most_waiting = (n, now);
            }
            for r in &w.residents {
                if let ResState::Line { run, .. } = r.state {
                    let Some(x) = w.lines.runs.iter().find(|x| x.id == run) else {
                        continue;
                    };
                    if w.line(x.line).mode != LineMode::Metro {
                        continue;
                    }
                    day.depth_samples += 1;
                    let z = w.resident_pos(r.id).z;
                    // Platforms and tunnels lie at the depth below street
                    // level (the streets here are level, at 0).
                    if z != -METRO_DEPTH_MM && day.depth_misses.len() < 10 {
                        day.depth_misses.push(format!(
                            "{} aboard at {} m, {}",
                            r.name,
                            z / 1000,
                            fmt_tick(now)
                        ));
                    }
                }
            }
        }
        if w.events.keys().next().map(|k| k.0).unwrap_or(end) > now {
            continue;
        }
        w.step();
        let now = w.tick - 1;
        // New walks.
        seen.resize(w.residents.len(), 0);
        for r in &w.residents {
            if r.trip_seq == seen[r.id.index()] {
                continue;
            }
            seen[r.id.index()] = r.trip_seq;
            let ResState::Walking(t) = &r.state else {
                continue;
            };
            if t.depart != now {
                continue;
            }
            day.walks.push((r.id, t.from, t.to, t.depart, t.arrive));
            // Down or up an escalator: half way, half the depth.
            let mut cum = 0i64;
            for e in &t.route.edges {
                let ed = w.graph.edge(*e);
                let (za, zb) = (w.graph.node(ed.a).pos.z, w.graph.node(ed.b).pos.z);
                if ed.kind == EdgeKind::Stair && za.min(zb) < 0 {
                    day.escalator_walks += 1;
                    let at_mid = now + walk_ticks(cum + ed.length_mm / 2);
                    // How far down the escalators the walk has them then.
                    let d = (at_mid - now) as i64 * crate::folk::WALK_MM_PER_TICK - cum;
                    let depth = METRO_DEPTH_MM * d / ed.length_mm;
                    // The route crosses the edge from whichever end is
                    // nearer its start.
                    let first = t.route.nodes[t.route.edges.iter().position(|x| x == e).unwrap()];
                    let down = w.graph.node(first).pos.z == za.max(zb);
                    let want = if down {
                        -depth
                    } else {
                        -METRO_DEPTH_MM + depth
                    };
                    let what = if down {
                        "half way down the escalators"
                    } else {
                        "half way up the escalators"
                    };
                    due.entry(at_mid)
                        .or_default()
                        .push((r.id, r.trip_seq, want, what.into()));
                }
                cum += ed.length_mm;
            }
        }
        // Runs that finished.
        for r in &w.lines.past {
            if runs_seen.insert(r.id) {
                day.runs.push(r.clone());
            }
        }
        // New entries in the books.
        for e in &w.ledger[ledger_seen..] {
            match (&e.ledger, &e.from, &e.to, e.reason.as_str()) {
                (Ledger::Stock, Account::Payload(_), Account::Shelf(s), "delivery") => {
                    let at_goods = e.reference.is_some_and(|sid| {
                        let sh = w.shipment(sid);
                        let goods_node = w.access(w.shops[sh.shop.index()].service_access).node;
                        w.carts[sh.cart.index()].node == goods_node
                    });
                    day.deliveries.push((*s, e.tick, e.amount, at_goods));
                }
                (Ledger::Money, Account::Household(_), Account::External, "metro fare") => {
                    day.fares.0 += e.amount;
                    day.fares.2 += 1;
                }
                (Ledger::Money, Account::Household(_), Account::External, "tram fare") => {
                    day.fares.1 += e.amount;
                    day.fares.2 += 1;
                }
                _ => {}
            }
        }
        ledger_seen = w.ledger.len();
    }
    // The last hourly check, at the end.
    day.hourly += 1;
    for v in w.check_invariants() {
        if day.violations.len() < 20 {
            day.violations.push(format!("{}: {v}", fmt_tick(w.tick)));
        }
    }
    day.stats_after = w.lines.stats.clone();
    day.wall_s = t0.elapsed().as_secs_f64();
    day
}

// ------------------------------------------------------------ as built

/// A line as built: (name, mode, stops, length m, end to end s, sections
/// s, trains or trams).
pub type LineRow = (String, String, Vec<String>, i64, Tick, Vec<Tick>, usize);

/// The transit city as built: what the lines are and how they lie.
#[derive(Clone, Debug, Default)]
pub struct Built {
    pub build_s: f64,
    pub rejected: Vec<String>,
    pub fill_days: u64,
    pub residents: usize,
    pub northfield_homes: usize,
    pub northfield_people: usize,
    pub westworks_jobs: usize,
    pub westworks_held: usize,
    /// (name, mode, stops, length m, end to end s, sections s, fleet).
    pub lines: Vec<LineRow>,
    /// "Spine North station to Spine North stop, 122 s".
    pub interchanges: Vec<String>,
    /// Each stop's panel.
    pub panels: Vec<(String, Vec<String>)>,
    /// Platforms: (station, depth below the entrance mm, joined only by one
    /// timed escalator way).
    pub platforms: Vec<(String, i64, bool)>,
    /// Ways passed under by the metro's tunnels, the least clearance (mm),
    /// buildings passed under, and problems.
    pub tunnel_ways: usize,
    pub tunnel_clear_mm: i64,
    pub tunnel_buildings: usize,
    pub tunnel_problems: Vec<String>,
    /// The trams' way: graph edges followed, junctions passed (three or
    /// more ways meet), and pieces not on a road.
    pub tram_edges: usize,
    pub tram_junctions: usize,
    pub tram_kinds: Vec<String>,
    pub tram_off_road: Vec<String>,
    pub crossing: crate::audit::CrossingAudit,
    pub vertical: crate::audit::VerticalAudit,
}

fn built(t: &Transit, build_s: f64) -> Built {
    let w = &t.p.w;
    let mut b = Built {
        build_s,
        rejected: t.rejected.clone(),
        fill_days: t.fill_days,
        residents: w.residents.len(),
        ..Default::default()
    };
    let north = |p: PlaceId| w.graph.node(w.place(p).node).pos.y > 1_000_000;
    let homes: Vec<PlaceId> = w
        .places
        .iter()
        .filter(|p| p.kind == PlaceKind::Home && north(p.id))
        .map(|p| p.id)
        .collect();
    b.northfield_homes = homes.len();
    b.northfield_people = w
        .residents
        .iter()
        .filter(|r| r.state != ResState::Gone && homes.contains(&r.home))
        .count();
    let works: Vec<_> = w
        .jobs
        .iter()
        .filter(|j| w.graph.node(w.place(j.place).node).pos.x < WORKS_FROM * 1000 + 100_000)
        .collect();
    b.westworks_jobs = works.len();
    b.westworks_held = works.iter().filter(|j| j.holder.is_some()).count();
    let cache = w.lines_cache();
    for (l, g) in w.lines.lines.iter().zip(&cache.geoms) {
        let fleet = w.lines.vehicles.iter().filter(|v| v.line == l.id).count();
        b.lines.push((
            l.name.clone(),
            l.mode.word().to_string(),
            l.stops.iter().map(|s| w.place(*s).name.clone()).collect(),
            g.length_mm / 1000,
            g.run_ticks,
            g.sec_ticks.clone(),
            fleet,
        ));
        for s in &l.stops {
            b.panels
                .push((w.place(*s).name.clone(), w.line_stop_lines(*s)));
        }
    }
    for ic in &cache.interchanges {
        if ic.0 < ic.2 {
            b.interchanges.push(format!(
                "{} and {}: {} s on foot",
                w.place(ic.1).name,
                w.place(ic.3).name,
                ic.4
            ));
        }
    }
    let g = &w.graph;
    // Platforms: straight below the entrance, joined to it by one timed
    // way of escalators and passages, and by nothing else.
    for l in w.lines.lines.iter().filter(|l| l.mode == LineMode::Metro) {
        for s in &l.stops {
            let n = w.place(*s).node;
            let ways: Vec<_> = g.adjacency[n.index()]
                .iter()
                .map(|e| g.edge(*e))
                .filter(|e| !e.removed)
                .collect();
            let only = ways.len() == 1
                && ways[0].kind == EdgeKind::Stair
                && ways[0].length_mm == access_walk_mm();
            let top = ways.first().map(|e| g.node(e.other(n)).pos.z).unwrap_or(0);
            b.platforms
                .push((w.place(*s).name.clone(), top - g.node(n).pos.z, only));
        }
    }
    // The metro's tunnels: every way above them in plan, and how far above.
    b.tunnel_clear_mm = i64::MAX;
    for (l, lg) in w.lines.lines.iter().zip(&cache.geoms) {
        if l.mode != LineMode::Metro {
            continue;
        }
        let own: BTreeSet<BuildingId> = l.stops.iter().map(|s| w.place(*s).building).collect();
        for sec in &lg.secs {
            let (p, q) = (sec[0], sec[1]);
            for e in g
                .edges
                .iter()
                .filter(|e| !e.removed && e.kind != EdgeKind::Stair)
            {
                let (a, c) = (g.node(e.a).pos, g.node(e.b).pos);
                if !crate::lines::plan_cross(p, q, a, c) {
                    continue;
                }
                b.tunnel_ways += 1;
                let clear = a.z.min(c.z) - p.z.max(q.z);
                b.tunnel_clear_mm = b.tunnel_clear_mm.min(clear);
                if clear < crate::construction::CLEARANCE_MM {
                    b.tunnel_problems
                        .push(format!("{} passes {} mm under {}", l.name, clear, e.label));
                }
            }
            let (lo_x, hi_x) = (p.x.min(q.x), p.x.max(q.x));
            let (lo_y, hi_y) = (p.y.min(q.y), p.y.max(q.y));
            for f in &g.footprints {
                if own.contains(&f.building)
                    || f.max.x < lo_x
                    || f.min.x > hi_x
                    || f.max.y < lo_y
                    || f.min.y > hi_y
                {
                    continue;
                }
                if f.blocks_segment(p, q) {
                    b.tunnel_buildings += 1;
                }
            }
        }
    }
    if b.tunnel_clear_mm == i64::MAX {
        b.tunnel_clear_mm = 0;
    }
    // The trams' way: street by street through the graph.
    let mut kinds = BTreeSet::new();
    for l in w.lines.lines.iter().filter(|l| l.mode == LineMode::Tram) {
        let pts: Vec<NodeId> = l
            .stops
            .iter()
            .filter_map(|s| crate::lines::tram_point(g, w.place(*s).node))
            .collect();
        for k in 0..pts.len().saturating_sub(1) {
            let Some(way) = crate::lines::tram_way(g, pts[k], pts[k + 1]) else {
                b.tram_off_road
                    .push(format!("{}: section {} has no way", l.name, k + 1));
                continue;
            };
            for (i, pair) in way.windows(2).enumerate() {
                let e = g.adjacency[pair[0].index()]
                    .iter()
                    .map(|e| g.edge(*e))
                    .find(|e| !e.removed && e.other(pair[0]) == pair[1]);
                match e {
                    Some(e) if e.kind.allows(Mode::Car) && e.kind != EdgeKind::Stair => {
                        b.tram_edges += 1;
                        kinds.insert(format!("{:?}", e.kind));
                    }
                    _ => b.tram_off_road.push(format!(
                        "{}: no road between nodes {} and {}",
                        l.name, pair[0].0, pair[1].0
                    )),
                }
                if i > 0 {
                    let meet = g.adjacency[pair[0].index()]
                        .iter()
                        .filter(|e| !g.edge(**e).removed)
                        .count();
                    if meet >= 3 {
                        b.tram_junctions += 1;
                    }
                }
            }
        }
    }
    b.tram_kinds = kinds.into_iter().collect();
    b.crossing = w.crossing_audit();
    b.vertical = w.vertical_audit();
    b
}

// ------------------------------------------------------------ refusals

/// Lines that cannot be built, and stoppages that cannot be ordered, on a
/// copy of the transit city: (what, refused, the answer).
fn refusals(t: &Transit) -> Vec<(String, bool, String)> {
    let mut w = t.p.w.clone();
    let mut v = Vec::new();
    /// Refused, for the reason expected?
    fn tryit(
        v: &mut Vec<(String, bool, String)>,
        w: &mut World,
        what: &str,
        why: &str,
        c: Command,
    ) {
        let r = w.submit(c);
        let refused = r.as_ref().is_err_and(|e| e.contains(why));
        v.push((what.to_string(), refused, r.unwrap_or_else(|e| e)));
    }
    tryit(
        &mut v,
        &mut w,
        "a metro line calling at a tram stop",
        "is not a metro station",
        Command::BuildLine {
            mode: LineMode::Metro,
            name: "Wrong".into(),
            stops: vec![t.northfield_stop, t.westworks],
        },
    );
    tryit(
        &mut v,
        &mut w,
        "a second line through stations already served",
        "already serves the Westworks line",
        Command::BuildLine {
            mode: LineMode::Metro,
            name: "Again".into(),
            stops: vec![t.market, t.spine_north],
        },
    );
    tryit(
        &mut v,
        &mut w,
        "a line of one stop",
        "2 to 12 stops",
        Command::BuildLine {
            mode: LineMode::Metro,
            name: "Short".into(),
            stops: vec![t.westworks],
        },
    );
    tryit(
        &mut v,
        &mut w,
        "a second line called Westworks",
        "already a line called Westworks",
        Command::BuildLine {
            mode: LineMode::Metro,
            name: "Westworks".into(),
            stops: vec![t.westworks, t.market],
        },
    );
    // Two tram stops 100 m apart on the West Road.
    let mut out = Vec::new();
    place(&mut out, crate::lines::TRAM_DEF, -1_200, -5, 2);
    place(&mut out, crate::lines::TRAM_DEF, -1_300, -5, 2);
    // A street north to south across the West Road, with a metro station
    // at each end: their tunnel would cross the Westworks line's.
    road(&mut out, (-1_000, 300), (-1_000, -300), EdgeKind::Street);
    place(&mut out, crate::lines::METRO_DEF, -994, 250, 3);
    place(&mut out, crate::lines::METRO_DEF, -994, -250, 3);
    for c in out {
        if let Err(e) = w.submit(c.clone()) {
            v.push((
                format!("setting up: {}", crate::world::command_label(&c)),
                false,
                e,
            ));
        }
    }
    let close = (
        find(&w, crate::lines::TRAM_DEF, 3),
        find(&w, crate::lines::TRAM_DEF, 4),
    );
    tryit(
        &mut v,
        &mut w,
        "tram stops 100 m apart",
        "closer than 200 m",
        Command::BuildLine {
            mode: LineMode::Tram,
            name: "Close".into(),
            stops: vec![close.0, close.1],
        },
    );
    let across = (
        find(&w, crate::lines::METRO_DEF, 3),
        find(&w, crate::lines::METRO_DEF, 4),
    );
    tryit(
        &mut v,
        &mut w,
        "a metro line whose tunnel crosses the Westworks line's",
        "tunnels would cross",
        Command::BuildLine {
            mode: LineMode::Metro,
            name: "Across".into(),
            stops: vec![across.0, across.1],
        },
    );
    tryit(
        &mut v,
        &mut w,
        "stopping a line that does not exist",
        "no such line",
        Command::SuspendLine {
            line: 9,
            minutes: 30,
        },
    );
    tryit(
        &mut v,
        &mut w,
        "stopping a line for more than a day",
        "at most 24 hours",
        Command::SuspendLine {
            line: t.metro,
            minutes: 24 * 60 + 1,
        },
    );
    tryit(
        &mut v,
        &mut w,
        "restarting a line that is running",
        "is running",
        Command::SuspendLine {
            line: t.tram,
            minutes: 0,
        },
    );
    v
}

// ------------------------------------------------------------ the days

/// A clean weekday, looked at.
#[derive(Clone, Debug, Default)]
pub struct Clean {
    pub day: Day,
    pub done: Vec<crate::lines::JourneyDone>,
    pub started: u64,
    pub by_metro: usize,
    pub by_tram: usize,
    pub changes: usize,
    pub exact: usize,
    pub early: usize,
    pub late: usize,
    /// Minutes saved on walking (estimated), mean and most.
    pub saved_mean_min: f64,
    pub saved_most_min: u64,
    pub margin_bad: Vec<String>,
    pub not_adult: Vec<String>,
    pub change_bad: Vec<String>,
    pub ran: usize,
    pub not_run: Vec<String>,
    pub off_time: Vec<String>,
    pub too_fast: Vec<String>,
    pub vehicle_bad: Vec<String>,
    pub boardings: (u64, u64),
    pub story: Vec<String>,
    pub story_ok: bool,
}

fn rides_text(w: &World, d: &crate::lines::JourneyDone) -> String {
    d.rides
        .iter()
        .map(|r| {
            format!(
                "{} {} {} to {} {}",
                w.line(r.line).mode.word(),
                fmt_clock(r.on),
                w.place(r.from).name,
                w.place(r.to).name,
                fmt_clock(r.off)
            )
        })
        .collect::<Vec<_>>()
        .join(", then ")
}

/// Runs keep their timetable, never beat the top speed, and each train or
/// tram does one run at a time, laying over at the end it reached.
fn runs_checked(w: &World, runs: &[LineRun], c: &mut Clean, from_on: Tick) {
    let cache = w.lines_cache();
    let mut by_vehicle: BTreeMap<u32, Vec<&LineRun>> = BTreeMap::new();
    for r in runs {
        if !r.ran() {
            if c.not_run.len() < 10 {
                c.not_run.push(format!(
                    "{} {} not run: {}",
                    w.line(r.line).name,
                    fmt_tick(r.leaves),
                    r.cancelled
                ));
            }
            continue;
        }
        c.ran += 1;
        let l = w.line(r.line);
        let g = &cache.geoms[r.line as usize];
        let Some(v) = r.vehicle else {
            c.vehicle_bad.push(format!(
                "{} {} ran with no {}",
                l.name,
                fmt_tick(r.leaves),
                l.mode.vehicle()
            ));
            continue;
        };
        by_vehicle.entry(v).or_default().push(r);
        if r.leaves >= from_on {
            for (i, call) in r.calls.iter().enumerate() {
                let ok = if i == 0 {
                    call.departed == Some(r.leaves)
                } else {
                    call.arrived == Some(call.due)
                };
                if !ok && c.off_time.len() < 10 {
                    c.off_time.push(format!(
                        "{} {}: at {} due {}, came {:?} left {:?}",
                        l.name,
                        fmt_clock(r.leaves),
                        w.place(call.stop).name,
                        fmt_clock(call.due),
                        call.arrived.map(fmt_clock),
                        call.departed.map(fmt_clock)
                    ));
                }
            }
        }
        // Never quicker than the top speed between stops.
        let order = g.order(r.dir);
        for (i, pair) in r.calls.windows(2).enumerate() {
            let (Some(out), Some(inn)) = (pair[0].departed, pair[1].arrived) else {
                continue;
            };
            let (a, b) = (order[i].0, order[i + 1].0);
            let sec = a.min(b);
            let fastest = g.sec_mm[sec] / l.mode.mm_per_tick();
            if inn.saturating_sub(out) < fastest as Tick && c.too_fast.len() < 10 {
                c.too_fast.push(format!(
                    "{} {}: {} to {} in {} s, {} m",
                    l.name,
                    fmt_clock(r.leaves),
                    w.place(pair[0].stop).name,
                    w.place(pair[1].stop).name,
                    inn - out,
                    g.sec_mm[sec] / 1000
                ));
            }
        }
    }
    for (v, mut rs) in by_vehicle {
        rs.sort_by_key(|r| r.leaves);
        for pair in rs.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let (Some(end), Some(go)) = (
                a.calls.last().and_then(|x| x.arrived),
                b.calls.first().and_then(|x| x.departed),
            ) else {
                continue;
            };
            let same_end = a.calls.last().map(|x| x.stop) == b.calls.first().map(|x| x.stop);
            if (go < end + LAYOVER || !same_end) && c.vehicle_bad.len() < 10 {
                c.vehicle_bad.push(format!(
                    "{} {} {}: in at {} {}, out at {} from {}",
                    w.line(a.line).name,
                    w.line(a.line).mode.vehicle(),
                    v,
                    fmt_clock(end),
                    w.place(a.calls.last().unwrap().stop).name,
                    fmt_clock(go),
                    w.place(b.calls[0].stop).name
                ));
            }
        }
    }
}

fn today(w: &World, start: Tick, end: Tick) -> Vec<crate::lines::JourneyDone> {
    w.lines
        .done
        .iter()
        .filter(|d| d.set_off >= start && d.set_off < end)
        .cloned()
        .collect()
}

fn clean_day(t: &Transit) -> (Clean, World) {
    let mut w = t.p.w.clone();
    let (start, end) = (at(t.day, 0, 0), at(t.day + 1, 0, 0));
    let day = watch(&mut w, start, end, None);
    let mut c = Clean {
        done: today(&w, start, end),
        started: day.stats_after.journeys - day.stats_before.journeys,
        ..Default::default()
    };
    let cache = w.lines_cache();
    let mut saved = Vec::new();
    for d in &c.done {
        let who = w.resident(d.who);
        if !ec_sim_folk::people::is_adult(who.age) && c.not_adult.len() < 10 {
            c.not_adult.push(format!("{} ({})", who.name, who.age));
        }
        let walk = w.walk_est(d.from, d.dest);
        if d.planned + LINE_MARGIN > d.set_off + walk && c.margin_bad.len() < 10 {
            c.margin_bad.push(format!(
                "{} {} to {}: set off {}, due {}, walking {} min",
                who.name,
                w.place(d.from).name,
                w.place(d.dest).name,
                fmt_clock(d.set_off),
                fmt_clock(d.planned),
                walk / MIN
            ));
        }
        saved.push((d.set_off + walk).saturating_sub(d.arrived));
        if d.rides
            .iter()
            .any(|r| w.line(r.line).mode == LineMode::Metro)
        {
            c.by_metro += 1;
        }
        if d.rides
            .iter()
            .any(|r| w.line(r.line).mode == LineMode::Tram)
        {
            c.by_tram += 1;
        }
        if d.rides.len() == 2 {
            c.changes += 1;
            let (a, b) = (&d.rides[0], &d.rides[1]);
            let ic = cache
                .interchanges
                .iter()
                .find(|i| i.0 == a.line && i.1 == a.to && i.2 == b.line && i.3 == b.from);
            let ok = ic.is_some_and(|i| b.on >= a.off + i.4);
            if !ok && c.change_bad.len() < 10 {
                c.change_bad
                    .push(format!("{}: {}", who.name, rides_text(&w, d)));
            }
        }
        if !d.disrupted && d.left_behind == 0 && !d.walked {
            match d.arrived.cmp(&d.planned) {
                std::cmp::Ordering::Equal => c.exact += 1,
                std::cmp::Ordering::Less => c.early += 1,
                std::cmp::Ordering::Greater => c.late += 1,
            }
        }
    }
    if !saved.is_empty() {
        c.saved_mean_min = saved.iter().sum::<Tick>() as f64 / saved.len() as f64 / 60.0;
        c.saved_most_min = saved.iter().max().copied().unwrap_or(0) / MIN;
    }
    runs_checked(&w, &day.runs, &mut c, 0);
    for r in day.runs.iter().filter(|r| r.ran()) {
        match w.line(r.line).mode {
            LineMode::Metro => c.boardings.0 += r.boarded as u64,
            LineMode::Tram => c.boardings.1 += r.boarded as u64,
        }
    }
    // The Okafors' joiner: to work and home again.
    let chidi = t.invited.1[0];
    let work = w
        .jobs
        .iter()
        .find(|j| j.holder == Some(chidi))
        .map(|j| j.place);
    let home = t.invited.0;
    let mut to_work = false;
    let mut back = false;
    for d in c.done.iter().filter(|d| d.who == chidi) {
        let modes: Vec<LineMode> = d.rides.iter().map(|r| w.line(r.line).mode).collect();
        c.story.push(format!(
            "{} set off from {} at {} for {}: {}; there at {} (planned {}).",
            w.resident(chidi).name,
            w.place(d.from).name,
            fmt_clock(d.set_off),
            w.place(d.dest).name,
            rides_text(&w, d),
            fmt_clock(d.arrived),
            fmt_clock(d.planned)
        ));
        if Some(d.dest) == work
            && d.from == home
            && modes == [LineMode::Tram, LineMode::Metro]
            && d.arrived == d.planned
        {
            to_work = true;
        }
        if d.dest == home && !modes.is_empty() && d.arrived == d.planned {
            back = true;
        }
    }
    let far =
        work.is_some_and(|p| w.graph.node(w.place(p).node).pos.x < WORKS_FROM * 1000 + 100_000);
    c.story_ok = to_work && back && far;
    if !far {
        c.story.push(format!(
            "{} works at {}.",
            w.resident(chidi).name,
            work.map(|p| w.place(p).name.clone())
                .unwrap_or("no job".into())
        ));
    }
    c.day = day;
    (c, w)
}

/// After the day: is anyone left on a platform, aboard, or mid-journey?
fn stranded(w: &World) -> (usize, usize, usize) {
    let aboard = w
        .residents
        .iter()
        .filter(|r| matches!(r.state, ResState::Line { .. }))
        .count();
    (w.lines.waiting.len(), aboard, w.lines.journeys.len())
}

/// The metro stopped for 40 minutes in the morning rush.
#[derive(Clone, Debug, Default)]
pub struct Disrupted {
    pub day: Day,
    pub from: Tick,
    pub until: Tick,
    pub held: u64,
    pub cancelled: u64,
    pub recovered: u64,
    pub late: u64,
    pub waited_on: u64,
    pub rerouted: u64,
    pub walked: u64,
    pub got_off: u64,
    pub stayed_on: u64,
    pub disrupted_journeys: usize,
    /// Minutes later than planned, of the disrupted journeys: mean, most.
    pub later_mean_min: f64,
    pub later_most_min: u64,
    pub started: u64,
    pub finished: u64,
    pub moved_in_window: Vec<String>,
    pub boarded_in_window: Vec<String>,
    /// Metro runs leaving 30 minutes or more after the restart, and those
    /// off time.
    pub after: usize,
    pub after_off: Vec<String>,
    pub held_runs: Vec<String>,
    pub stranded: (usize, usize, usize),
}

fn disrupted_day(t: &Transit) -> Disrupted {
    let mut w = t.p.w.clone();
    let (start, end) = (at(t.day, 0, 0), at(t.day + 1, 0, 0));
    let (h, mi, s) = SUSPEND_AT;
    let from = at(t.day, h, mi) + s;
    let until = from + SUSPEND_MIN as Tick * MIN;
    let day = watch(
        &mut w,
        start,
        end,
        Some((
            from,
            Command::SuspendLine {
                line: t.metro,
                minutes: SUSPEND_MIN,
            },
        )),
    );
    let (a, b) = (&day.stats_before, &day.stats_after);
    let mut d = Disrupted {
        from,
        until,
        held: b.held - a.held,
        cancelled: b.cancelled - a.cancelled,
        recovered: b.recovered - a.recovered,
        late: b.late - a.late,
        waited_on: b.waited_on - a.waited_on,
        rerouted: b.rerouted - a.rerouted,
        walked: b.walked - a.walked,
        got_off: b.got_off - a.got_off,
        stayed_on: b.stayed_on - a.stayed_on,
        started: b.journeys - a.journeys,
        finished: b.journeys_done - a.journeys_done,
        ..Default::default()
    };
    let done = today(&w, start, end);
    let later: Vec<Tick> = done
        .iter()
        .filter(|j| j.disrupted)
        .map(|j| j.arrived.saturating_sub(j.planned))
        .collect();
    d.disrupted_journeys = later.len();
    if !later.is_empty() {
        d.later_mean_min = later.iter().sum::<Tick>() as f64 / later.len() as f64 / 60.0;
        d.later_most_min = later.iter().max().copied().unwrap_or(0) / MIN;
    }
    for j in &done {
        for r in &j.rides {
            if r.line == t.metro && r.on >= from && r.on < until && d.boarded_in_window.len() < 10 {
                d.boarded_in_window.push(format!(
                    "{} at {}",
                    w.resident(j.who).name,
                    fmt_clock(r.on)
                ));
            }
        }
    }
    let mut c = Clean::default();
    let metro_runs: Vec<LineRun> = day
        .runs
        .iter()
        .filter(|r| r.line == t.metro)
        .cloned()
        .collect();
    for r in metro_runs.iter().filter(|r| r.ran()) {
        for call in &r.calls {
            if let Some(x) = call.departed {
                if x >= from && x < until && d.moved_in_window.len() < 10 {
                    d.moved_in_window.push(format!(
                        "the {} left {} at {}",
                        fmt_clock(r.leaves),
                        w.place(call.stop).name,
                        fmt_clock(x)
                    ));
                }
            }
        }
        let waited = r
            .calls
            .iter()
            .filter_map(|x| Some(x.departed? - x.arrived?))
            .max()
            .unwrap_or(0);
        if waited > 5 * MIN {
            d.held_runs.push(format!(
                "the {} from {}: held {} min at {}",
                fmt_clock(r.leaves),
                w.place(r.calls[0].stop).name,
                waited / MIN,
                r.calls
                    .iter()
                    .find(|x| x
                        .departed
                        .zip(x.arrived)
                        .is_some_and(|(o, i)| o - i == waited))
                    .map(|x| w.place(x.stop).name.clone())
                    .unwrap_or_default()
            ));
        }
    }
    let after: Vec<LineRun> = metro_runs
        .iter()
        .filter(|r| r.leaves >= until + 30 * MIN)
        .cloned()
        .collect();
    d.after = after.iter().filter(|r| r.ran()).count();
    runs_checked(&w, &after, &mut c, until + 30 * MIN);
    d.after_off = c.off_time;
    d.after_off.extend(c.not_run);
    w.run_until(end + 2 * HOUR);
    d.stranded = stranded(&w);
    d.day = day;
    d
}

/// Trams of six places: some are left behind.
#[derive(Clone, Debug, Default)]
pub struct Crowded {
    pub day: Day,
    pub left_behind: u64,
    pub peak: u32,
    pub over: Vec<String>,
    pub started: u64,
    pub finished: u64,
    pub rethinks: u64,
    pub waited_on: u64,
    pub rerouted: u64,
    pub walked: u64,
    /// Journeys on which someone was left behind, and how much later than
    /// planned they arrived (mean minutes).
    pub journeys_left: usize,
    pub later_mean_min: f64,
    pub stranded: (usize, usize, usize),
}

fn crowded_day(t: &Transit) -> Crowded {
    let mut w = t.p.w.clone();
    let (start, end) = (at(t.day, 0, 0), at(t.day + 1, 0, 0));
    w.set_line_places(t.tram, CROWDED_PLACES);
    let day = watch(&mut w, start, end, None);
    let (a, b) = (&day.stats_before, &day.stats_after);
    let mut c = Crowded {
        left_behind: b.left_behind - a.left_behind,
        started: b.journeys - a.journeys,
        finished: b.journeys_done - a.journeys_done,
        rethinks: (b.waited_on + b.rerouted + b.walked + b.got_off + b.stayed_on)
            - (a.waited_on + a.rerouted + a.walked + a.got_off + a.stayed_on),
        waited_on: b.waited_on - a.waited_on,
        rerouted: b.rerouted - a.rerouted,
        walked: b.walked - a.walked,
        ..Default::default()
    };
    let later: Vec<Tick> = today(&w, start, end)
        .iter()
        .filter(|j| j.left_behind > 0)
        .map(|j| j.arrived.saturating_sub(j.planned))
        .collect();
    c.journeys_left = later.len();
    if !later.is_empty() {
        c.later_mean_min = later.iter().sum::<Tick>() as f64 / later.len() as f64 / 60.0;
    }
    for r in day.runs.iter().filter(|r| r.line == t.tram && r.ran()) {
        c.peak = c.peak.max(r.peak);
        if r.peak > CROWDED_PLACES && c.over.len() < 10 {
            c.over
                .push(format!("the {}: {} aboard", fmt_clock(r.leaves), r.peak));
        }
    }
    w.run_until(end + 2 * HOUR);
    c.stranded = stranded(&w);
    c.day = day;
    c
}

/// Saved at 08:10:30 with people on platforms and aboard, loaded, and both
/// run to the end of the day: (loaded, waiting, aboard, hash, hash).
fn reload(t: &Transit) -> (bool, usize, usize, u64, u64) {
    let mut w = t.p.w.clone();
    w.run_until(at(t.day, 8, 10) + 30);
    let (waiting, aboard, _) = stranded(&w);
    let text = w.save_string();
    let Ok(mut l) = World::load_string(&text) else {
        return (false, waiting, aboard, 0, 0);
    };
    let end = at(t.day + 1, 0, 0);
    w.run_until(end);
    l.run_until(end);
    (true, waiting, aboard, w.state_hash(), l.state_hash())
}

// ------------------------------------------------------------ the report

#[derive(Clone, Debug, Default)]
pub struct TransitReport {
    pub built: Built,
    pub refusals: Vec<(String, bool, String)>,
    pub clean: Clean,
    pub disrupted: Disrupted,
    pub crowded: Crowded,
    pub reload: (bool, usize, usize, u64, u64),
    pub plain_save: bool,
    pub end_hash: u64,
    pub checks: Vec<Check>,
}

impl TransitReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

fn list(v: &[String]) -> String {
    if v.is_empty() {
        "none".into()
    } else {
        v.join("; ")
    }
}

pub fn run() -> TransitReport {
    let t0 = std::time::Instant::now();
    let t = transit_city();
    let built = built(&t, t0.elapsed().as_secs_f64());
    let refusals = refusals(&t);
    let (clean, w) = clean_day(&t);
    let disrupted = disrupted_day(&t);
    let crowded = crowded_day(&t);
    let reload = reload(&t);
    let plain_save = !paired::dense().w.save_string().contains("\nlines ");
    let mut r = TransitReport {
        built,
        refusals,
        clean,
        disrupted,
        crowded,
        reload,
        plain_save,
        end_hash: w.state_hash(),
        checks: vec![],
    };
    r.checks = checks(&r, &t);
    r
}

fn checks(r: &TransitReport, t: &Transit) -> Vec<Check> {
    let mut v = Vec::new();
    let b = &r.built;
    let fleets: Vec<String> = b
        .lines
        .iter()
        .map(|l| {
            format!(
                "{} line ({}): {}, {} m, {} s end to end, {} in service",
                l.0,
                l.1,
                l.2.join(", "),
                l.3,
                l.4,
                l.6
            )
        })
        .collect();
    v.push(check(
        "the transit city is built with ordinary commands",
        b.rejected.is_empty()
            && b.lines.len() == 2
            && b.lines.iter().all(|l| l.6 >= 2)
            && b.northfield_people > 0
            && b.westworks_held > 0,
        format!(
            "{} people; Northfield {} homes, {} people after {} day(s); Westworks {} jobs, {} taken; {}; refused: {}",
            b.residents,
            b.northfield_homes,
            b.northfield_people,
            b.fill_days,
            b.westworks_jobs,
            b.westworks_held,
            fleets.join("; "),
            list(&b.rejected)
        ),
    ));
    let plat_ok = b.platforms.len() == 3
        && b.platforms.iter().all(|p| p.1 == METRO_DEPTH_MM && p.2)
        && b.vertical.escalators == 3
        && b.vertical.problems.is_empty();
    v.push(check(
        "metro platforms lie 20 m down and are reached only by the escalators",
        plat_ok,
        format!(
            "{}; {} escalator way(s) of {} m ({} s on foot and escalator), {} stair(s); vertical audit problems: {}",
            b.platforms
                .iter()
                .map(|p| format!("{} {} m down{}", p.0, p.1 / 1000, if p.2 { "" } else { " (other ways too)" }))
                .collect::<Vec<_>>()
                .join(", "),
            b.vertical.escalators,
            access_walk_mm() / 1000,
            walk_ticks(access_walk_mm()),
            b.vertical.stairs,
            list(&b.vertical.problems)
        ),
    ));
    v.push(check(
        "metro tunnels pass under streets and buildings with room to spare",
        b.tunnel_ways > 0 && b.tunnel_problems.is_empty() && b.tunnel_clear_mm >= crate::construction::CLEARANCE_MM,
        format!(
            "under {} way(s) and {} building(s), at least {:.1} m below them (clearance {:.1} m); problems: {}",
            b.tunnel_ways,
            b.tunnel_buildings,
            b.tunnel_clear_mm as f64 / 1000.0,
            crate::construction::CLEARANCE_MM as f64 / 1000.0,
            list(&b.tunnel_problems)
        ),
    ));
    v.push(check(
        "trams run along the roads and meet other ways only at junctions",
        b.tram_edges > 0 && b.tram_off_road.is_empty() && b.crossing.problems.is_empty(),
        format!(
            "{} road piece(s) ({}), {} junction(s) passed; {} ways audited, {} cross in plan, all {} bridged; crossing problems: {}; off the road: {}",
            b.tram_edges,
            b.tram_kinds.join(", "),
            b.tram_junctions,
            b.crossing.ways,
            b.crossing.plan_crossings,
            b.crossing.grade_separated,
            list(&b.crossing.problems),
            list(&b.tram_off_road)
        ),
    ));
    v.push(check(
        "lines that cannot work are refused, with the reason",
        r.refusals.len() == 9 && r.refusals.iter().all(|x| x.1),
        r.refusals
            .iter()
            .map(|x| {
                format!(
                    "{}: {} ({})",
                    x.0,
                    if x.1 { "refused" } else { "ALLOWED" },
                    x.2
                )
            })
            .collect::<Vec<_>>()
            .join("; "),
    ));
    let c = &r.clean;
    v.push(check(
        "people take a line only when it gets them there 5 minutes sooner than walking",
        !c.done.is_empty() && c.margin_bad.is_empty() && c.not_adult.is_empty(),
        format!(
            "{} journeys by line ({} by metro, {} by tram), all adults; {:.1} min saved on average, {} at most; too little saved: {}; not adults: {}",
            c.done.len(),
            c.by_metro,
            c.by_tram,
            c.saved_mean_min,
            c.saved_most_min,
            list(&c.margin_bad),
            list(&c.not_adult)
        ),
    ));
    v.push(check(
        "changes are made on foot between stops in time for the next train or tram",
        c.changes > 0 && c.change_bad.is_empty(),
        format!(
            "{} journeys changed between the lines; bad changes: {}",
            c.changes,
            list(&c.change_bad)
        ),
    ));
    v.push(check(
        "on a clean day every journey by line arrives when it was planned",
        c.exact > 0 && c.early == 0 && c.late == 0 && c.started as usize == c.done.len(),
        format!(
            "{} set off, {} arrived, {} exactly when planned, {} early, {} late",
            c.started,
            c.done.len(),
            c.exact,
            c.early,
            c.late
        ),
    ));
    v.push(check(
        "trains and trams keep the timetable and never beat their top speed",
        c.ran > 0 && c.not_run.is_empty() && c.off_time.is_empty() && c.too_fast.is_empty(),
        format!(
            "{} runs, all on time; not run: {}; off time: {}; too fast: {}",
            c.ran,
            list(&c.not_run),
            list(&c.off_time),
            list(&c.too_fast)
        ),
    ));
    v.push(check(
        "each train or tram makes one run at a time and lays over at the end it reached",
        c.vehicle_bad.is_empty() && c.ran > 0,
        format!(
            "layover {} min; problems: {}",
            LAYOVER / MIN,
            list(&c.vehicle_bad)
        ),
    ));
    let d = &c.day;
    v.push(check(
        "people walk down and up the escalators at their pace",
        d.escalator_walks > 0 && d.escalator_checks > 0 && d.escalator_misses.is_empty(),
        format!(
            "{} walks used escalators; {} checked half way, at half the depth; misses: {}",
            d.escalator_walks,
            d.escalator_checks,
            list(&d.escalator_misses)
        ),
    ));
    v.push(check(
        "metro riders stay 20 m down the whole ride",
        d.depth_samples > 0 && d.depth_misses.is_empty(),
        format!(
            "{} sightings of riders aboard (every {} s); not at depth: {}",
            d.depth_samples,
            SIGHT,
            list(&d.depth_misses)
        ),
    ));
    v.push(check(
        "no one is lost or doubled: invariants hold every hour",
        d.hourly == 24 && d.violations.is_empty(),
        format!(
            "{} hourly checks (people, vehicles, stock and money replayed); most on platforms at once {} at {}; violations: {}",
            d.hourly,
            d.most_waiting.0,
            fmt_tick(d.most_waiting.1),
            list(&d.violations)
        ),
    ));
    let delta_fares = d.stats_after.fares_p - d.stats_before.fares_p;
    let delta_board = d.stats_after.boardings - d.stats_before.boardings;
    let want = c.boardings.0 as i64 * crate::lines::METRO_FARE_P
        + c.boardings.1 as i64 * crate::lines::TRAM_FARE_P;
    v.push(check(
        "fares in the books match the boardings",
        d.fares.0 + d.fares.1 == delta_fares
            && delta_fares == want
            && d.fares.2 == delta_board
            && delta_board == c.boardings.0 + c.boardings.1
            && delta_board > 0,
        format!(
            "{} metro boardings x {} + {} tram boardings x {} = {}; booked {} metro + {} tram in {} entries",
            c.boardings.0,
            crate::works::pounds(crate::lines::METRO_FARE_P),
            c.boardings.1,
            crate::works::pounds(crate::lines::TRAM_FARE_P),
            crate::works::pounds(want),
            crate::works::pounds(d.fares.0),
            crate::works::pounds(d.fares.1),
            d.fares.2
        ),
    ));
    let shops: BTreeSet<ShopId> = d.deliveries.iter().map(|x| x.0).collect();
    let units: i64 = d.deliveries.iter().map(|x| x.2).sum();
    let at_door = d.deliveries.iter().filter(|x| x.3).count();
    v.push(check(
        "stock is delivered to the shops' goods doors",
        !d.deliveries.is_empty() && at_door == d.deliveries.len() && d.violations.is_empty(),
        format!(
            "{} deliveries ({} units) to {} shops, {} at the goods door; stock and money replayed hourly",
            d.deliveries.len(),
            units,
            shops.len(),
            at_door
        ),
    ));
    v.push(check(
        "a Northfield joiner goes to Westworks by tram, a walk and the metro",
        c.story_ok,
        list(&c.story),
    ));
    let x = &r.disrupted;
    let acted = x
        .day
        .acted
        .clone()
        .map(|a| a.unwrap_or_else(|e| format!("refused: {e}")))
        .unwrap_or_default();
    v.push(check(
        "when the metro stops, trains wait at stations and people decide again",
        x.day.acted.as_ref().is_some_and(|a| a.is_ok())
            && x.held > 0
            && x.got_off + x.stayed_on > 0
            && x.moved_in_window.is_empty()
            && x.boarded_in_window.is_empty()
            && x.waited_on + x.rerouted + x.walked > 0,
        format!(
            "{acted}; {} held: {}; runs cancelled {}; decided again: {} kept waiting, {} went another way, {} walked, {} got off to walk, {} stayed on; {} journeys disrupted, {:.1} min later than planned on average, {} at most; moved while stopped: {}; boarded while stopped: {}",
            x.held,
            list(&x.held_runs),
            x.cancelled,
            x.waited_on,
            x.rerouted,
            x.walked,
            x.got_off,
            x.stayed_on,
            x.disrupted_journeys,
            x.later_mean_min,
            x.later_most_min,
            list(&x.moved_in_window),
            list(&x.boarded_in_window)
        ),
    ));
    v.push(check(
        "after the restart the metro is back on time within half an hour",
        x.after > 0 && x.after_off.is_empty(),
        format!(
            "stopped {} to {}; {} late departures, {} cancelled to get back to time; {} runs from {} on, off time or not run: {}",
            fmt_clock(x.from),
            fmt_clock(x.until),
            x.late,
            x.recovered,
            x.after,
            fmt_clock(x.until + 30 * MIN),
            list(&x.after_off)
        ),
    ));
    v.push(check(
        "no one is stranded on a platform or aboard by night",
        x.stranded == (0, 0, 0) && r.crowded.stranded == (0, 0, 0) && x.started == x.finished,
        format!(
            "at 02:00 after the stopped day: {} waiting, {} aboard, {} journeys open ({} set off, {} ended); after the crowded day: {} waiting, {} aboard, {} open",
            x.stranded.0,
            x.stranded.1,
            x.stranded.2,
            x.started,
            x.finished,
            r.crowded.stranded.0,
            r.crowded.stranded.1,
            r.crowded.stranded.2
        ),
    ));
    let k = &r.crowded;
    v.push(check(
        "full trams leave people behind, who wait for the next or go another way",
        k.left_behind > 0 && k.journeys_left > 0 && k.waited_on + k.rerouted + k.walked > 0 && k.over.is_empty() && k.peak <= CROWDED_PLACES && k.started == k.finished,
        format!(
            "trams of {} places: {} times someone was left behind, on {} journeys (arriving {:.1} min later than planned on average); most aboard {}; decided again {} times: {} kept waiting, {} went another way, {} walked; {} journeys set off, {} ended; overfull: {}",
            CROWDED_PLACES,
            k.left_behind,
            k.journeys_left,
            k.later_mean_min,
            k.peak,
            k.rethinks,
            k.waited_on,
            k.rerouted,
            k.walked,
            k.started,
            k.finished,
            list(&k.over)
        ),
    ));
    let rl = &r.reload;
    v.push(check(
        "a save in the rush loads and runs on the same",
        rl.0 && rl.1 > 0 && rl.2 > 0 && rl.3 == rl.4,
        format!(
            "saved at {} with {} on platforms and {} aboard; at midnight {:016x} and {:016x}",
            fmt_tick(at(t.day, 8, 10) + 30),
            rl.1,
            rl.2,
            rl.3,
            rl.4
        ),
    ));
    v.push(check(
        "a world with no lines saves no lines chunk",
        r.plain_save,
        "the dense district before any line is built",
    ));
    v
}

pub fn markdown(r: &TransitReport, build: &str, wall: &str) -> String {
    let mut md = String::new();
    md.push_str("# Metro and tram with changes between them (Section 46; T-22 G2 part 2, SYS-02/04/10/21)\n\n");
    md.push_str(&format!(
        "Fixture {TRANSIT_NAME} v{TRANSIT_VERSION}. Build: {build}. Wall time {wall} (the city built in {:.1} s; the clean day watched in {:.2} s).\n\n",
        r.built.build_s, r.clean.day.wall_s
    ));
    let pass = r.checks.iter().filter(|c| c.pass).count();
    md.push_str(&format!("{pass} of {} checks pass.\n\n", r.checks.len()));
    for c in &r.checks {
        md.push_str(&format!(
            "- {} {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    md.push_str("\n## The lines\n\n| line | mode | stops | length | end to end | sections | in service |\n|---|---|---|---|---|---|---|\n");
    for l in &r.built.lines {
        md.push_str(&format!(
            "| {} | {} | {} | {:.2} km | {} s | {} | {} |\n",
            l.0,
            l.1,
            l.2.join(", "),
            l.3 as f64 / 1000.0,
            l.4,
            l.5.iter()
                .map(|s| format!("{s} s"))
                .collect::<Vec<_>>()
                .join(", "),
            l.6
        ));
    }
    md.push_str("\nChanges on foot: ");
    md.push_str(&r.built.interchanges.join("; "));
    md.push_str(".\n\n## What the stops say (at noon)\n\n");
    for (name, lines) in &r.built.panels {
        md.push_str(&format!("- **{name}**: {}\n", lines.join(" / ")));
    }
    let c = &r.clean;
    md.push_str(&format!(
        "\n## A clean weekday\n\n{} journeys by line ({} by metro, {} by tram, {} changing between them), {} runs. Everyone arrived exactly when planned: {} of {}. On average {:.1} minutes quicker than walking (estimated), at most {} minutes. Most on platforms at once: {}.\n\n",
        c.done.len(),
        c.by_metro,
        c.by_tram,
        c.changes,
        c.ran,
        c.exact,
        c.done.len(),
        c.saved_mean_min,
        c.saved_most_min,
        c.day.most_waiting.0
    ));
    for s in &c.story {
        md.push_str(&format!("- {s}\n"));
    }
    let x = &r.disrupted;
    md.push_str(&format!(
        "\n## The metro stopped, {} to {}\n\n",
        fmt_clock(x.from),
        fmt_clock(x.until)
    ));
    for h in &x.held_runs {
        md.push_str(&format!("- {h}\n"));
    }
    md.push_str(&format!(
        "- {} runs cancelled while it was stopped, {} late departures after, {} cancelled to get back to time.\n- Decided again: {} kept waiting, {} went another way, {} walked, {} got off to walk, {} stayed on.\n",
        x.cancelled, x.late, x.recovered, x.waited_on, x.rerouted, x.walked, x.got_off, x.stayed_on
    ));
    md.push_str(&format!("\nEnd hash (clean day) {:016x}.\n", r.end_hash));
    md.push_str("\n## Not in this run\n\n- Trams do not queue in traffic or wait at lights: their way is the street graph, timed at 40 km/h with a loss per section.\n- One ticket per ride (no through tickets or daily caps); no season tickets.\n- Adults on their own only: children, dogs and shopping go on foot or by bus.\n- One line per stop; metro lines never cross (people change on foot); no branches or short workings.\n- Changes between a line and the bus or train are not planned.\n- The walk table to and from stops is worked out when the lines or the network change, not for road closures.\n- Trains and trams are not yet drawn as vehicles in the game (their riders are shown aboard).\n");
    md
}
