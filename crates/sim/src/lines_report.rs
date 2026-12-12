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
use crate::geo::EdgeKind;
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
    road(&mut out, (SPINE_X, NORTH_FROM), (SPINE_X, NORTH_TO), EdgeKind::Street);
    for y in ESTATE_STREETS {
        road(&mut out, (SPINE_X, y), (SPINE_X - ESTATE_LEN, y), EdgeKind::Street);
    }
    for ly in [1_370, 1_430, 1_490] {
        road(&mut out, (SPINE_X, ly), (SPINE_X - ESTATE_LEN, ly), EdgeKind::ServiceLane);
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
        members: vec![member("Chidi", 38, Some("Joiner")), member("Ngozi", 36, None)],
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
/// the 07:40 from Westworks is between Westworks and Market.
pub const SUSPEND_AT: (u64, u64, u64) = (7, 41, 0);
pub const SUSPEND_MIN: u32 = 40;
/// Places in a tram on the crowded twin.
pub const CROWDED_PLACES: u32 = 6;

// ------------------------------------------------------------ watching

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
    pub wall_s: f64,
}

/// Watch `w` through `[start, end)`: walks, escalators, runs, books.
fn watch(w: &mut World, start: Tick, end: Tick) -> Day {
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
    let mut next_sample = start + 5 * MIN;
    while w.tick < end {
        let next_ev = w.events.keys().next().map(|k| k.0).unwrap_or(end);
        let next_ck = due.keys().next().copied().unwrap_or(end);
        let t = next_ev.min(next_ck).min(end).min(next_hour).min(next_sample);
        if t > w.tick {
            w.run_until(t);
            continue;
        }
        let now = w.tick;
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
            next_sample += 5 * MIN;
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
                        day.depth_misses
                            .push(format!("{} aboard at {} m, {}", r.name, z / 1000, fmt_tick(now)));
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
                    let want = if down { -depth } else { -METRO_DEPTH_MM + depth };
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
    day.stats_after = w.lines.stats.clone();
    day.wall_s = t0.elapsed().as_secs_f64();
    day
}
