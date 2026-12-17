//! T-15 G2: scaling curves across the Core reference sizes (SYS-24; SYS-06,
//! SYS-25).
//!
//! PRD T-15: "G2 records scaling curves across Core reference sizes." SYS-24
//! names the Core reference world: "100, 1k and 10k residents, 2
//! settlements, fixed-seed daily routines, 1×/accelerated time, active
//! follow, weather, rail, restore", and the measures to agree budgets on:
//! "simulated minutes per second, P95 tick time, backlog and recovery, peak
//! memory, P95 route-edit response and checkpoint save/load latency".
//!
//! Each rung is one region laid out from a blank map through ordinary
//! commands, with every system a new game turns on: a market town (three
//! homes in four) and a village with its own parish council a lane's walk
//! west, a branch railway with a station at each, a bus stop at each, and
//! households moving in until every home is taken. Then one ordinary
//! weekday, midnight to midnight, is run from the same start several ways:
//!
//! - **timed**, with eight residents watched (the game's follow), every
//!   busy second timed on its own;
//! - **unwatched**, to measure what watching costs and show it changes
//!   nothing else;
//! - **profiled**, every event timed by kind, to name where the time goes;
//! - **restored**: run to noon, saved, loaded and run on to midnight; it
//!   must end exactly as the timed run did;
//! - **edited**: at 08:00, twenty road edits (closures for works, a new
//!   street, taking it away), each on its own copy, timed from the command
//!   to the end of the next game minute.
//!
//! The game runs the simulation in its frames: each frame runs the seconds
//! its speed owes (1x, 30x, 60x or 300x). From the timed seconds this
//! works out, for each speed at 30 frames a second with half of each frame
//! (16.7 ms) kept for the simulation, how long the simulation takes in each
//! frame, how many frames go over, and how much of the chosen speed the
//! game keeps over the day (a frame that overruns stretches; the game
//! never runs a backlog, it slows).
//!
//! These are cloud container numbers, not the reference Mac's: the curves'
//! shapes and the ratios between rungs carry over, the absolute times do
//! not. The headless command runs each rung in its own process so each
//! has its own memory figures.

use crate::acceptance::Check;
use crate::geo::EdgeKind;
use crate::town::{town_commands, Mix};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, day_of, fmt_tick, TICKS_PER_DAY, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};
use ec_sim_geography::built::PlaceKind;
use std::time::Instant;

pub const SCALE_NAME: &str = "t15-scale-curves";
pub const SCALE_VERSION: u32 = 1;
pub const SEED: u64 = 0xEC44_0001;
/// The rungs of the curve: the Core reference sizes and a point between
/// each.
pub const SIZES: [usize; 5] = [100, 300, 1_000, 3_000, 10_000];
/// The Core reference sizes (SYS-24).
pub const CORE_SIZES: [usize; 3] = [100, 1_000, 10_000];
/// Of the residents, the share living in the village (the rest in the
/// market town).
pub const VILLAGE_PCT: usize = 25;
/// How far west of the market town the village is laid out.
pub const VILLAGE_DX: i64 = -1_500;
/// Days allowed for households to take every home.
pub const FILL_DAYS: u64 = 12;
/// Residents watched (followed) through the timed day.
pub const WATCHED: usize = 8;
/// The game's speeds, simulated seconds per real second.
pub const SPEEDS: [u64; 4] = [1, 30, 60, 300];
/// Frames a second the game must hold (SYS-24: 30 fps minimum).
pub const FPS: u64 = 30;
/// Of each frame, the time the simulation may take (half of 33.3 ms; the
/// rest is kept for drawing and the interface).
pub const SIM_SHARE_NS: u64 = 16_666_667;
/// Road edits timed.
pub const EDITS: usize = 20;
/// When the edits are made: the morning rush.
pub const EDIT_HOUR: u64 = 8;

pub(crate) const SPINE_X: i64 = 280;
pub(crate) const TOWN_STREET: i64 = 600;
const VILLAGE_STREET: i64 = 300;
/// Residents per home the layouts give (checked by the report).
const PER_HOME_VILLAGE: f64 = 2.7;
const PER_HOME_DENSE: f64 = 2.0;
pub const TOWN_NAME: &str = "Hollowmere";
pub const VILLAGE_NAME: &str = "Fernley";
pub const VILLAGE_V: VillageId = VillageId(1);

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

/// The town's own mix: cottages and terraces for a small place, flats for
/// a bigger one.
pub fn town_mix(target: usize) -> Mix {
    if target <= 300 {
        Mix::Village
    } else {
        Mix::Dense
    }
}

/// Homes in the market town and the village for `target` residents.
pub fn homes_for(target: usize) -> (usize, usize) {
    let village_res = target * VILLAGE_PCT / 100;
    let town_res = target - village_res;
    let per = match town_mix(target) {
        Mix::Village => PER_HOME_VILLAGE,
        Mix::Dense => PER_HOME_DENSE,
    };
    (
        ((town_res as f64) / per).ceil() as usize,
        ((village_res as f64) / PER_HOME_VILLAGE).ceil().max(4.0) as usize,
    )
}

/// The y of each east-west street a layout lays out.
fn streets_y(cmds: &[Command]) -> Vec<i64> {
    cmds.iter()
        .filter_map(|c| match c {
            Command::BuildRoad {
                a,
                b,
                kind: EdgeKind::Street,
                ..
            } if a.y == b.y && a.x != b.x => Some(a.y / 1000),
            _ => None,
        })
        .collect()
}

/// A layout moved by (dx, dy) metres, without its link to the regional
/// road (the village joins the town by a lane instead).
fn shifted(cmds: Vec<Command>, dx: i64, dy: i64) -> Vec<Command> {
    let mv = |p: PosMm| PosMm::new(p.x + dx * 1000, p.y + dy * 1000, p.z);
    cmds.into_iter()
        .filter(|c| !matches!(c, Command::BuildRoad { a, .. } if a.x == 300_000 && a.y == 0))
        .map(|c| match c {
            Command::BuildRoad {
                a,
                b,
                kind,
                bend,
                raised,
            } => Command::BuildRoad {
                a: mv(a),
                b: mv(b),
                kind,
                bend: bend.map(mv),
                raised,
            },
            Command::PlaceBuilding { def, front, rot } => Command::PlaceBuilding {
                def,
                front: mv(front),
                rot,
            },
            c => c,
        })
        .collect()
}

/// Straight sections no longer than `most` metres.
fn sections(a: (i64, i64), b: (i64, i64), most: i64) -> Vec<((i64, i64), (i64, i64))> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx.abs().max(dy.abs());
    let n = ((len + most - 1) / most).max(1);
    (0..n)
        .map(|i| {
            (
                (a.0 + dx * i / n, a.1 + dy * i / n),
                (a.0 + dx * (i + 1) / n, a.1 + dy * (i + 1) / n),
            )
        })
        .collect()
}

/// The systems a new game turns on (as `ec_game` does), before anything is
/// built; public works in Creative, so the layout is paid for.
pub fn new_game_systems() -> Vec<Command> {
    vec![
        Command::SetHealthcare { on: true },
        Command::SetHarm { on: true },
        // Now and then someone on foot steps out without looking, about as
        // often as in Great Britain per mile walked (Section 70).
        Command::SetLapses {
            per_million: crate::safety::LAPSE_PER_MILLION,
        },
        Command::SetMedical { on: true },
        Command::SetWeather { on: true },
        Command::SetWinterRoads { on: true },
        Command::SetPublicWorks {
            mode: crate::works::WorksMode::Creative,
            grant_p: crate::works::START_GRANT_P,
        },
        Command::SetRegionalEconomy { on: true },
        Command::SetFunerals { on: true },
        Command::SetGrants { on: true },
        Command::SetTenure { on: true },
        Command::SetGateways { on: true },
        Command::SetVisitors { on: true },
        Command::SetUtilities { on: true },
        Command::SetCalendar {
            start_year: crate::eras::BASE_YEAR,
            mode: crate::eras::EraMode::Historical,
        },
        Command::SetBuildingCondition {
            on: true,
            parish_repairs: true,
        },
    ]
}

/// One rung's region, built and lived in.
pub struct Region {
    pub w: World,
    pub target: usize,
    pub town_homes: usize,
    pub village_homes: usize,
    /// Commands refused while laying it out (none expected).
    pub refused: Vec<String>,
    pub commands: usize,
    pub fill_days: u64,
    pub build_s: f64,
    pub stations: Vec<PlaceId>,
    /// The railway's line, y (metres).
    pub line_y: i64,
}

/// Lay out a rung's region and let households take its homes.
pub fn region(target: usize, seed: u64) -> Region {
    let mut r = lay_out(target, seed);
    fill(&mut r);
    r
}

/// Let households take the region's homes (at most `FILL_DAYS`).
pub fn fill(r: &mut Region) {
    let t0 = Instant::now();
    let w = &mut r.w;
    let start = w.tick;
    let mut days = 0;
    let homes = w
        .places
        .iter()
        .filter(|p| p.kind == PlaceKind::Home)
        .count();
    // Every home taken, or all but one in a hundred (a home the market
    // prices out stays empty a while).
    while w.vacant_homes().len() * 100 > homes && days < FILL_DAYS {
        days += 1;
        w.run_until(start + days * TICKS_PER_DAY);
    }
    r.fill_days = days;
    r.build_s += t0.elapsed().as_secs_f64();
}

/// Lay out a rung's region, with newcomers welcome but none arrived yet.
pub fn lay_out(target: usize, seed: u64) -> Region {
    let t0 = Instant::now();
    let mut w = World::blank(seed);
    let mut refused = Vec::new();
    let mut n = 0;
    let mut go = |w: &mut World, c: Command, refused: &mut Vec<String>| -> Option<String> {
        n += 1;
        let label = crate::world::command_label(&c);
        match w.submit(c) {
            Ok(s) => Some(s),
            Err(e) => {
                refused.push(format!("{label}: {e}"));
                None
            }
        }
    };
    for c in new_game_systems() {
        go(&mut w, c, &mut refused);
    }
    // Nobody moves in until both places are built.
    go(
        &mut w,
        Command::SetSettlement {
            enabled: false,
            max_households: 0,
        },
        &mut refused,
    );
    let (town_homes, village_homes) = homes_for(target);
    let town = town_commands(town_homes, town_mix(target), TOWN_STREET);
    let lo = *streets_y(&town).iter().min().unwrap_or(&0);
    for c in town {
        go(&mut w, c, &mut refused);
    }
    // The village: founded first, so what is built there is its.
    let village = shifted(
        town_commands(village_homes, Mix::Village, VILLAGE_STREET),
        VILLAGE_DX,
        lo,
    );
    let ys = streets_y(&village);
    let vlo = *ys.iter().min().unwrap_or(&lo);
    let vx = SPINE_X + VILLAGE_DX;
    go(
        &mut w,
        Command::FoundVillage {
            name: VILLAGE_NAME.into(),
            centre: m(vx - VILLAGE_STREET / 2, lo),
            own_council: true,
        },
        &mut refused,
    );
    go(
        &mut w,
        Command::RenameVillage {
            village: crate::region::FIRST,
            name: TOWN_NAME.into(),
        },
        &mut refused,
    );
    for c in village {
        go(&mut w, c, &mut refused);
    }
    // The lane from the town's last street to the village's.
    for (a, b) in sections((SPINE_X - TOWN_STREET, lo), (vx, lo), 200) {
        go(
            &mut w,
            Command::BuildRoad {
                a: m(a.0, a.1),
                b: m(b.0, b.1),
                kind: EdgeKind::Street,
                bend: None,
                raised: false,
            },
            &mut refused,
        );
    }
    // Bus stops by each spine.
    go(
        &mut w,
        Command::PlaceBuilding {
            def: "ec.bus_stop".into(),
            front: m(SPINE_X + 4, 12),
            rot: 3,
        },
        &mut refused,
    );
    go(
        &mut w,
        Command::PlaceBuilding {
            def: "ec.bus_stop".into(),
            front: m(vx + 4, lo + 12),
            rot: 3,
        },
        &mut refused,
    );
    // The railway: from the main line south past the town's last street,
    // then west to beyond the village, a station below each spine.
    let line_y = lo.min(vlo) - 80;
    let mut stations = Vec::new();
    for (x, top) in [(SPINE_X, lo - 40), (vx, vlo - 40)] {
        for (a, b) in sections((x, top), (x, line_y + 15), 200) {
            go(
                &mut w,
                Command::BuildRoad {
                    a: m(a.0, a.1),
                    b: m(b.0, b.1),
                    kind: EdgeKind::Street,
                    bend: None,
                    raised: false,
                },
                &mut refused,
            );
        }
        let before = w.places.len();
        go(
            &mut w,
            Command::PlaceBuilding {
                def: "ec.station".into(),
                front: m(x, line_y + 10),
                rot: 2,
            },
            &mut refused,
        );
        stations.extend(
            w.places[before..]
                .iter()
                .filter(|p| p.kind == PlaceKind::Station)
                .map(|p| p.id),
        );
    }
    if let Some(g) = w.rail_gateway() {
        let (gx, gy) = (g.x / 1000, g.y / 1000);
        let mut legs = Vec::new();
        if (line_y - gy).abs() >= 20 {
            legs.push((gx, line_y));
        }
        let west = vx - 120;
        for (_, b) in sections((gx, line_y), (west, line_y), 900) {
            legs.push(b);
        }
        for (x, y) in legs {
            go(
                &mut w,
                Command::BuildRailway {
                    to: m(x, y),
                    bend: None,
                    raised: false,
                },
                &mut refused,
            );
        }
    } else {
        refused.push("railway: no main line".into());
    }
    go(
        &mut w,
        Command::SetSettlement {
            enabled: true,
            max_households: u32::MAX,
        },
        &mut refused,
    );
    Region {
        w,
        target,
        town_homes,
        village_homes,
        refused,
        commands: n,
        fill_days: 0,
        build_s: t0.elapsed().as_secs_f64(),
        stations,
        line_y,
    }
}

/// The midnight that starts the first ordinary weekday at least a whole
/// day after `t`.
pub fn weekday_start(t: Tick) -> Tick {
    let mut d = day_of(t) + 2;
    while crate::daily::weekday(d) >= 5 {
        d += 1;
    }
    at(d, 0, 0)
}

/// Time spent by kind of work (events by kind, the contact and district
/// sweeps), when a world's `profile` is set.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Profile {
    /// Kind: (times, nanoseconds).
    pub by: std::collections::BTreeMap<&'static str, (u64, u128)>,
}

impl Profile {
    pub fn add(&mut self, what: &'static str, ns: u128) {
        let e = self.by.entry(what).or_insert((0, 0));
        e.0 += 1;
        e.1 += ns;
    }

    pub fn total_ns(&self) -> u128 {
        self.by.values().map(|v| v.1).sum()
    }

    /// The kinds, most time first.
    pub fn ranked(&self) -> Vec<(&'static str, u64, u128)> {
        let mut v: Vec<_> = self.by.iter().map(|(k, v)| (*k, v.0, v.1)).collect();
        v.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(b.0)));
        v
    }
}

// ------------------------------------------------------------ the day

/// A day run second by second, each advance timed.
pub struct TimedDay {
    pub start: Tick,
    pub wall_s: f64,
    /// Nanoseconds for each second of the day (index from `start`). A
    /// stretch with nothing to do is skipped in one go; its time is on its
    /// first second.
    pub cost: Vec<u64>,
    pub hash: u64,
    /// Without what watching adds (the watch list and its commands).
    pub hash_unwatched: u64,
}

/// Run `w` from `start` (where it must be) to the next midnight, timing
/// each advance. The world ends as `run_until` would leave it.
pub fn run_day(w: &mut World) -> TimedDay {
    let start = w.tick;
    let end = start + TICKS_PER_DAY;
    let mut cost = vec![0u64; TICKS_PER_DAY as usize];
    let t0 = Instant::now();
    while w.tick < end {
        let t = w.tick;
        let next = w.events.keys().next().map(|k| k.0);
        let i = Instant::now();
        if next.is_some_and(|n| n <= t) {
            w.step();
        } else if w.harm_watch() {
            w.run_until(t + 1);
        } else {
            w.run_until(next.unwrap_or(end).min(end));
        }
        cost[(t - start) as usize] += i.elapsed().as_nanos() as u64;
    }
    TimedDay {
        start,
        wall_s: t0.elapsed().as_secs_f64(),
        cost,
        hash: w.state_hash(),
        hash_unwatched: w.hash_without(&["fidelity", "journal"]),
    }
}

/// The `p`th percentile of sorted values.
pub fn pct(sorted: &[u64], p: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    sorted[((sorted.len() as f64 - 1.0) * p).round() as usize]
}

/// How the game would run the timed day at one speed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpeedRow {
    pub speed: u64,
    pub frames: u64,
    /// Frames with simulation work in them.
    pub busy_frames: u64,
    /// Simulation time in a busy frame: 95th percentile and worst (ms).
    pub busy_p95_ms: f64,
    pub worst_ms: f64,
    /// Frames whose simulation took more than its share (16.7 ms).
    pub over_share: u64,
    /// Frames slower than 30 a second.
    pub slow_frames: u64,
    /// The longest run of slow frames, seconds of real time.
    pub longest_slow_s: f64,
    /// Of the chosen speed, how much the game keeps over the day (%).
    pub kept_pct: f64,
}

/// The game's loop over a timed day at `speed`: each frame adds the real
/// time since the last (at most 0.25 s) times the speed to what it owes,
/// runs the whole seconds owed, and takes the longer of a 30 fps frame and
/// the time kept for drawing (16.7 ms) plus the simulation's.
pub fn frames_at(cost: &[u64], speed: u64) -> SpeedRow {
    let frame_s = 1.0 / FPS as f64;
    let draw_s = frame_s - SIM_SHARE_NS as f64 / 1e9;
    let mut owed = 0.0f64;
    let mut dt = frame_s;
    let mut i = 0usize;
    let mut wall = 0.0f64;
    let (mut frames, mut slow, mut over) = (0u64, 0u64, 0u64);
    let (mut run, mut longest) = (0.0f64, 0.0f64);
    let mut busy: Vec<u64> = Vec::new();
    while i < cost.len() {
        owed += dt.min(0.25) * speed as f64;
        let n = owed.floor() as usize;
        owed -= n as f64;
        let mut ns = 0u64;
        for c in cost.iter().skip(i).take(n) {
            ns += c;
        }
        i += n;
        if n > 0 {
            busy.push(ns);
        }
        let took = (draw_s + ns as f64 / 1e9).max(frame_s);
        frames += 1;
        if ns > SIM_SHARE_NS {
            over += 1;
        }
        if took > frame_s * 1.000_001 {
            slow += 1;
            run += took;
            longest = longest.max(run);
        } else {
            run = 0.0;
        }
        wall += took;
        dt = took;
    }
    busy.sort_unstable();
    SpeedRow {
        speed,
        frames,
        busy_frames: busy.len() as u64,
        busy_p95_ms: pct(&busy, 0.95) as f64 / 1e6,
        worst_ms: busy.last().copied().unwrap_or(0) as f64 / 1e6,
        over_share: over,
        slow_frames: slow,
        longest_slow_s: longest,
        kept_pct: (cost.len() as f64 / speed as f64) / wall * 100.0,
    }
}

/// A timed road edit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditRow {
    pub what: String,
    pub ok: bool,
    /// The command itself (ms).
    pub submit_ms: f64,
    /// The game minute after it (ms).
    pub minute_ms: f64,
}

/// One rung of the curve.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rung {
    pub target: usize,
    pub mix: String,
    pub residents: usize,
    pub town_people: usize,
    pub village_people: usize,
    pub households: usize,
    pub homes: usize,
    pub vacant: usize,
    pub buildings: usize,
    pub edges: usize,
    pub junctions: usize,
    pub cars: usize,
    pub stations: usize,
    pub refused: Vec<String>,
    pub invariants_start: usize,
    pub invariants_end: usize,
    pub build_s: f64,
    pub fill_days: u64,
    pub day: String,
    pub watched: usize,
    /// The timed day, watched (s), and the same day unwatched (s).
    pub day_s: f64,
    pub unwatched_s: f64,
    pub watch_same: bool,
    pub busy_ticks: u64,
    pub tick_p50_us: f64,
    pub tick_p95_us: f64,
    pub tick_p99_us: f64,
    pub tick_max_ms: f64,
    pub tick_max_at: String,
    pub speeds: Vec<SpeedRow>,
    /// Where the time went: kind, times, ms.
    pub profile: Vec<(String, u64, f64)>,
    pub profiled_same: bool,
    pub peak_vehicles: usize,
    pub peak_walking: usize,
    pub collisions: usize,
    pub hurt: usize,
    pub save_kb: usize,
    pub save_ms: f64,
    pub load_ms: f64,
    pub restore_same: bool,
    pub edits: Vec<EditRow>,
    pub base_minute_ms: f64,
    pub hash: u64,
    /// Filled in by the headless runner (its own process per rung).
    pub rss_world_mb: Option<f64>,
    pub rss_peak_mb: Option<f64>,
}

/// The residents to watch: four from each place, spread through them.
pub fn pick_watched(w: &World) -> Vec<ResidentId> {
    let mut out = Vec::new();
    for v in [crate::region::FIRST, VILLAGE_V] {
        let people: Vec<ResidentId> = w
            .households
            .iter()
            .filter(|h| !h.members.is_empty() && w.village_of_household(h.id) == v)
            .flat_map(|h| h.members.iter().copied())
            .collect();
        let mut people = people;
        people.sort();
        let n = people.len();
        for k in 0..WATCHED / 2 {
            if n > 0 {
                let r = people[(n * (2 * k + 1)) / WATCHED];
                if !out.contains(&r) {
                    out.push(r);
                }
            }
        }
    }
    out
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

/// The road edits made at 08:00: works closing a street in use for an hour
/// (ten streets spread through the region), a new street off the end of a
/// town street (five), and taking such a street away again (five).
fn edits_at(w: &World) -> Vec<(String, Vec<Command>, Command)> {
    let streets: Vec<(EdgeId, String)> = w
        .graph
        .edges
        .iter()
        .filter(|e| !e.removed && e.kind == EdgeKind::Street && e.road.is_some())
        .map(|e| (e.id, e.label.clone()))
        .collect();
    let mut out = Vec::new();
    let n = streets.len().max(1);
    for k in 0..EDITS / 2 {
        let (edge, label) = &streets[(n * (2 * k + 1)) / EDITS % n];
        out.push((
            format!("works close {label} for an hour"),
            vec![],
            Command::ScheduleWorks {
                edge: *edge,
                minutes: 60,
                label: "T-15 edit".into(),
            },
        ));
    }
    let ys: Vec<i64> = {
        let mut v: Vec<i64> = w
            .graph
            .edges
            .iter()
            .filter(|e| !e.removed && e.kind == EdgeKind::Street)
            .filter_map(|e| {
                let (a, b) = (w.graph.node(e.a).pos, w.graph.node(e.b).pos);
                (a.y == b.y && a.x.min(b.x) == (SPINE_X - TOWN_STREET) * 1000).then_some(a.y / 1000)
            })
            .collect();
        v.sort();
        v.dedup();
        v
    };
    let spur = |y: i64| Command::BuildRoad {
        a: m(SPINE_X - TOWN_STREET, y),
        b: m(SPINE_X - TOWN_STREET - 40, y + 20),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    };
    let half = EDITS / 4;
    for k in 0..half {
        let y = ys.get(k * ys.len().max(1) / half).copied().unwrap_or(0);
        out.push((
            format!("new street off the town's street at y {y} m"),
            vec![],
            spur(y),
        ));
    }
    for k in 0..half {
        let y = ys.get(k * ys.len().max(1) / half).copied().unwrap_or(0);
        let road = RoadId(w.roads.len() as u32);
        out.push((
            format!("take away the new street at y {y} m"),
            vec![spur(y)],
            Command::RemoveRoad { road },
        ));
    }
    out
}

/// Measure one rung (everything but memory, which the runner adds).
pub fn rung(target: usize) -> (Rung, Region) {
    rung_in(region(target, SEED))
}

/// Measure a rung's region, built and lived in.
pub fn rung_in(mut reg: Region) -> (Rung, Region) {
    let target = reg.target;
    let w = &mut reg.w;
    let start = weekday_start(w.tick);
    w.run_until(start);
    let mut r = Rung {
        target,
        mix: format!("{:?}", town_mix(target)),
        refused: reg.refused.clone(),
        build_s: reg.build_s,
        fill_days: reg.fill_days,
        day: format!(
            "{} {}",
            crate::daily::weekday_name(day_of(start)),
            fmt_tick(start)
        ),
        stations: reg.stations.len(),
        ..Default::default()
    };
    let people = |w: &World, v: VillageId| -> usize {
        w.households
            .iter()
            .filter(|h| w.village_of_household(h.id) == v)
            .map(|h| h.members.len())
            .sum()
    };
    r.residents = w.population();
    r.town_people = people(w, crate::region::FIRST);
    r.village_people = people(w, VILLAGE_V);
    r.households = w.live_households();
    r.homes = w
        .places
        .iter()
        .filter(|p| p.kind == PlaceKind::Home)
        .count();
    r.vacant = w.vacant_homes().len();
    r.buildings = w.buildings.len() - 1;
    r.edges = w.graph.edges.iter().filter(|e| !e.removed).count();
    r.junctions = w.junctions.junctions.iter().filter(|j| !j.removed).count();
    r.cars = w.transport.vehicles.len();
    r.invariants_start = w.check_invariants().len();
    let (inc0, cases0) = (w.contact.incidents.len(), w.emergency.cases.len());
    // The same start, unwatched.
    let mut plain = w.clone();
    for rid in pick_watched(w) {
        if w.submit(Command::Watch { resident: rid }).is_ok() {
            r.watched += 1;
        }
    }
    let at_start = w.clone();
    let timed = run_day(w);
    let plain_day = run_day(&mut plain);
    drop(plain);
    r.day_s = timed.wall_s;
    r.unwatched_s = plain_day.wall_s;
    r.watch_same = timed.hash_unwatched == plain_day.hash_unwatched;
    r.hash = timed.hash;
    r.invariants_end = w.check_invariants().len();
    r.collisions = w.contact.incidents[inc0..]
        .iter()
        .filter(|i| !i.harmless)
        .count();
    r.hurt = w.emergency.cases.len() - cases0;
    let mut busy: Vec<u64> = timed.cost.iter().copied().filter(|c| *c > 0).collect();
    busy.sort_unstable();
    r.busy_ticks = busy.len() as u64;
    r.tick_p50_us = pct(&busy, 0.5) as f64 / 1e3;
    r.tick_p95_us = pct(&busy, 0.95) as f64 / 1e3;
    r.tick_p99_us = pct(&busy, 0.99) as f64 / 1e3;
    let (max_i, max_c) = timed
        .cost
        .iter()
        .enumerate()
        .max_by_key(|(i, c)| (**c, std::cmp::Reverse(*i)))
        .map(|(i, c)| (i, *c))
        .unwrap_or((0, 0));
    r.tick_max_ms = max_c as f64 / 1e6;
    r.tick_max_at = fmt_tick(start + max_i as Tick);
    r.speeds = SPEEDS.iter().map(|s| frames_at(&timed.cost, *s)).collect();
    drop(timed);
    // Profiled: where the time goes, and how busy the roads are.
    let mut prof = at_start.clone();
    prof.profile = Some(Default::default());
    let end = start + TICKS_PER_DAY;
    let mut t = start;
    while t < end {
        t += TICKS_PER_MINUTE;
        prof.run_until(t);
        r.peak_vehicles = r.peak_vehicles.max(prof.traffic.movers.len());
        r.peak_walking = r.peak_walking.max(prof.walkers.walkers.len());
    }
    r.profiled_same = prof.state_hash() == r.hash;
    let p = prof.profile.take().unwrap_or_default();
    r.profile = p
        .ranked()
        .into_iter()
        .map(|(k, c, ns)| (k.to_string(), c, ns as f64 / 1e6))
        .collect();
    drop(prof);
    // Restored: saved at noon, loaded, run on.
    let mut noon = at_start.clone();
    noon.run_until(start + 12 * 3_600);
    let t_save = Instant::now();
    let text = noon.save_string();
    r.save_ms = ms(t_save);
    r.save_kb = text.len() / 1024;
    let t_load = Instant::now();
    let loaded = World::load_string(&text);
    r.load_ms = ms(t_load);
    drop(text);
    r.restore_same = match loaded {
        Ok(mut back) => {
            back.run_until(end);
            back.state_hash() == r.hash
        }
        Err(_) => false,
    };
    drop(noon);
    // Road edits at 08:00, each on its own copy.
    let mut eight = at_start;
    eight.run_until(start + EDIT_HOUR * 3_600);
    let mut base = Vec::new();
    for _ in 0..3 {
        let mut c = eight.clone();
        let i = Instant::now();
        c.run_until(c.tick + TICKS_PER_MINUTE);
        base.push(ms(i));
    }
    base.sort_by(|a, b| a.total_cmp(b));
    r.base_minute_ms = base[1];
    for (what, before, cmd) in edits_at(&eight) {
        let mut c = eight.clone();
        let mut ok = true;
        for b in before {
            ok &= c.submit(b).is_ok();
        }
        let i = Instant::now();
        ok &= c.submit(cmd).is_ok();
        let submit_ms = ms(i);
        let i = Instant::now();
        c.run_until(c.tick + TICKS_PER_MINUTE);
        let minute_ms = ms(i);
        r.edits.push(EditRow {
            what,
            ok,
            submit_ms,
            minute_ms,
        });
    }
    reg.w = eight;
    (r, reg)
}

// ------------------------------------------------------------ passing a rung between processes

fn esc(s: &str) -> String {
    s.replace(['\t', '\n'], " ")
}

impl Rung {
    /// One line per field, `key<TAB>value`; lists as repeated keys.
    pub fn to_text(&self) -> String {
        let mut o = String::new();
        let mut kv = |k: &str, v: String| {
            o.push_str(k);
            o.push('\t');
            o.push_str(&v);
            o.push('\n');
        };
        kv("target", self.target.to_string());
        kv("mix", esc(&self.mix));
        for (k, v) in [
            ("residents", self.residents),
            ("town_people", self.town_people),
            ("village_people", self.village_people),
            ("households", self.households),
            ("homes", self.homes),
            ("vacant", self.vacant),
            ("buildings", self.buildings),
            ("edges", self.edges),
            ("junctions", self.junctions),
            ("cars", self.cars),
            ("stations", self.stations),
            ("invariants_start", self.invariants_start),
            ("invariants_end", self.invariants_end),
            ("watched", self.watched),
            ("peak_vehicles", self.peak_vehicles),
            ("peak_walking", self.peak_walking),
            ("collisions", self.collisions),
            ("hurt", self.hurt),
            ("save_kb", self.save_kb),
        ] {
            kv(k, v.to_string());
        }
        for (k, v) in [
            ("build_s", self.build_s),
            ("day_s", self.day_s),
            ("unwatched_s", self.unwatched_s),
            ("tick_p50_us", self.tick_p50_us),
            ("tick_p95_us", self.tick_p95_us),
            ("tick_p99_us", self.tick_p99_us),
            ("tick_max_ms", self.tick_max_ms),
            ("save_ms", self.save_ms),
            ("load_ms", self.load_ms),
            ("base_minute_ms", self.base_minute_ms),
        ] {
            kv(k, format!("{v}"));
        }
        for (k, v) in [
            ("watch_same", self.watch_same),
            ("profiled_same", self.profiled_same),
            ("restore_same", self.restore_same),
        ] {
            kv(k, v.to_string());
        }
        kv("fill_days", self.fill_days.to_string());
        kv("busy_ticks", self.busy_ticks.to_string());
        kv("day", esc(&self.day));
        kv("tick_max_at", esc(&self.tick_max_at));
        kv("hash", format!("{:016x}", self.hash));
        if let Some(x) = self.rss_world_mb {
            kv("rss_world_mb", format!("{x}"));
        }
        if let Some(x) = self.rss_peak_mb {
            kv("rss_peak_mb", format!("{x}"));
        }
        for x in &self.refused {
            kv("refused", esc(x));
        }
        for x in &self.speeds {
            kv(
                "speed",
                format!(
                    "{} {} {} {} {} {} {} {} {}",
                    x.speed,
                    x.frames,
                    x.busy_frames,
                    x.busy_p95_ms,
                    x.worst_ms,
                    x.over_share,
                    x.slow_frames,
                    x.longest_slow_s,
                    x.kept_pct
                ),
            );
        }
        for (k, c, t) in &self.profile {
            kv("profile", format!("{c} {t} {}", esc(k)));
        }
        for e in &self.edits {
            kv(
                "edit",
                format!("{} {} {} {}", e.ok, e.submit_ms, e.minute_ms, esc(&e.what)),
            );
        }
        o
    }

    pub fn from_text(text: &str) -> Result<Rung, String> {
        let mut r = Rung::default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('\t') else {
                continue;
            };
            let bad = |e: &dyn std::fmt::Display| format!("{k}: `{v}`: {e}");
            let u = |v: &str| v.parse::<usize>().map_err(|e| bad(&e));
            let f = |v: &str| v.parse::<f64>().map_err(|e| bad(&e));
            let b = |v: &str| v.parse::<bool>().map_err(|e| bad(&e));
            match k {
                "target" => r.target = u(v)?,
                "mix" => r.mix = v.into(),
                "residents" => r.residents = u(v)?,
                "town_people" => r.town_people = u(v)?,
                "village_people" => r.village_people = u(v)?,
                "households" => r.households = u(v)?,
                "homes" => r.homes = u(v)?,
                "vacant" => r.vacant = u(v)?,
                "buildings" => r.buildings = u(v)?,
                "edges" => r.edges = u(v)?,
                "junctions" => r.junctions = u(v)?,
                "cars" => r.cars = u(v)?,
                "stations" => r.stations = u(v)?,
                "invariants_start" => r.invariants_start = u(v)?,
                "invariants_end" => r.invariants_end = u(v)?,
                "watched" => r.watched = u(v)?,
                "peak_vehicles" => r.peak_vehicles = u(v)?,
                "peak_walking" => r.peak_walking = u(v)?,
                "collisions" => r.collisions = u(v)?,
                "hurt" => r.hurt = u(v)?,
                "save_kb" => r.save_kb = u(v)?,
                "build_s" => r.build_s = f(v)?,
                "day_s" => r.day_s = f(v)?,
                "unwatched_s" => r.unwatched_s = f(v)?,
                "tick_p50_us" => r.tick_p50_us = f(v)?,
                "tick_p95_us" => r.tick_p95_us = f(v)?,
                "tick_p99_us" => r.tick_p99_us = f(v)?,
                "tick_max_ms" => r.tick_max_ms = f(v)?,
                "save_ms" => r.save_ms = f(v)?,
                "load_ms" => r.load_ms = f(v)?,
                "base_minute_ms" => r.base_minute_ms = f(v)?,
                "watch_same" => r.watch_same = b(v)?,
                "profiled_same" => r.profiled_same = b(v)?,
                "restore_same" => r.restore_same = b(v)?,
                "fill_days" => r.fill_days = u(v)? as u64,
                "busy_ticks" => r.busy_ticks = u(v)? as u64,
                "day" => r.day = v.into(),
                "tick_max_at" => r.tick_max_at = v.into(),
                "hash" => r.hash = u64::from_str_radix(v, 16).map_err(|e| bad(&e))?,
                "rss_world_mb" => r.rss_world_mb = Some(f(v)?),
                "rss_peak_mb" => r.rss_peak_mb = Some(f(v)?),
                "refused" => r.refused.push(v.into()),
                "speed" => {
                    let x: Vec<&str> = v.split(' ').collect();
                    if x.len() != 9 {
                        return Err(bad(&"expected 9 numbers"));
                    }
                    r.speeds.push(SpeedRow {
                        speed: u(x[0])? as u64,
                        frames: u(x[1])? as u64,
                        busy_frames: u(x[2])? as u64,
                        busy_p95_ms: f(x[3])?,
                        worst_ms: f(x[4])?,
                        over_share: u(x[5])? as u64,
                        slow_frames: u(x[6])? as u64,
                        longest_slow_s: f(x[7])?,
                        kept_pct: f(x[8])?,
                    });
                }
                "profile" => {
                    let mut x = v.splitn(3, ' ');
                    let (c, t, name) = (x.next(), x.next(), x.next());
                    match (c, t, name) {
                        (Some(c), Some(t), Some(name)) => {
                            r.profile.push((name.into(), u(c)? as u64, f(t)?))
                        }
                        _ => return Err(bad(&"expected times, ms and a name")),
                    }
                }
                "edit" => {
                    let mut x = v.splitn(4, ' ');
                    match (x.next(), x.next(), x.next(), x.next()) {
                        (Some(ok), Some(s), Some(m), Some(what)) => r.edits.push(EditRow {
                            what: what.into(),
                            ok: b(ok)?,
                            submit_ms: f(s)?,
                            minute_ms: f(m)?,
                        }),
                        _ => return Err(bad(&"expected ok, ms, ms and what")),
                    }
                }
                _ => return Err(format!("unknown field `{k}`")),
            }
        }
        if r.target == 0 {
            return Err("no target".into());
        }
        Ok(r)
    }

    /// Route-edit response: command plus the game minute after (ms), 95th
    /// percentile.
    pub fn edit_p95_ms(&self) -> f64 {
        let mut v: Vec<u64> = self
            .edits
            .iter()
            .map(|e| ((e.submit_ms + e.minute_ms) * 1000.0) as u64)
            .collect();
        v.sort_unstable();
        pct(&v, 0.95) as f64 / 1000.0
    }

    /// Simulated seconds a wall second, run flat out.
    pub fn sim_per_wall(&self) -> f64 {
        TICKS_PER_DAY as f64 / self.day_s.max(1e-9)
    }

    pub fn speed(&self, s: u64) -> Option<&SpeedRow> {
        self.speeds.iter().find(|x| x.speed == s)
    }
}

// ------------------------------------------------------------ the report

/// A proposed budget (SYS-24: to be agreed by the founder from the first
/// baseline; G5 measures them on the reference Mac).
pub struct Budget {
    pub name: &'static str,
    pub limit: String,
    /// Within it at each rung, with the measured value.
    pub at: Vec<(usize, bool, String)>,
}

pub fn budgets(rungs: &[Rung]) -> Vec<Budget> {
    let core: Vec<&Rung> = rungs
        .iter()
        .filter(|r| CORE_SIZES.contains(&r.target))
        .collect();
    let mut out = Vec::new();
    let mut add = |name: &'static str, limit: String, f: &dyn Fn(&Rung) -> (bool, String)| {
        out.push(Budget {
            name,
            limit,
            at: core
                .iter()
                .map(|r| {
                    let (ok, v) = f(r);
                    (r.target, ok, v)
                })
                .collect(),
        });
    };
    add(
        "Real time never drops below 30 frames a second",
        "1x: no frame's simulation over its 16.7 ms".into(),
        &|r| {
            let x = r.speed(1).cloned().unwrap_or_default();
            (x.over_share == 0, format!("worst {:.1} ms", x.worst_ms))
        },
    );
    add(
        "P95 frame under 33.3 ms at every speed (SYS-24)",
        "the simulation's P95 share of a busy frame at most 16.7 ms, 1x to 300x".into(),
        &|r| {
            let worst = r
                .speeds
                .iter()
                .map(|x| x.busy_p95_ms)
                .fold(0.0f64, f64::max);
            (
                worst <= SIM_SHARE_NS as f64 / 1e6,
                format!("worst P95 {worst:.1} ms"),
            )
        },
    );
    add(
        "Fast speeds keep their pace",
        "60x keeps 99% of its speed over the day".into(),
        &|r| {
            let x = r.speed(60).cloned().unwrap_or_default();
            (x.kept_pct >= 99.0, format!("{:.1}%", x.kept_pct))
        },
    );
    add(
        "Fastest speed keeps its pace",
        "300x keeps 95% of its speed over the day".into(),
        &|r| {
            let x = r.speed(300).cloned().unwrap_or_default();
            (x.kept_pct >= 95.0, format!("{:.1}%", x.kept_pct))
        },
    );
    add(
        "Simulated minutes a second, flat out",
        "at least 60 (an hour of game time in a minute)".into(),
        &|r| {
            let v = r.sim_per_wall() / 60.0;
            (v >= 60.0, format!("{v:.0}"))
        },
    );
    add("P95 busy second", "at most 1 ms".into(), &|r| {
        (r.tick_p95_us <= 1_000.0, format!("{:.0} us", r.tick_p95_us))
    });
    add(
        "P95 road-edit response",
        "at most 100 ms (the command and the game minute after it)".into(),
        &|r| {
            let v = r.edit_p95_ms();
            (v <= 100.0, format!("{v:.0} ms"))
        },
    );
    add(
        "Checkpoint save and load",
        "each at most 1 s".into(),
        &|r| {
            (
                r.save_ms <= 1_000.0 && r.load_ms <= 1_000.0,
                format!("{:.0} / {:.0} ms", r.save_ms, r.load_ms),
            )
        },
    );
    add(
        "Peak memory",
        "at most 2 GB (a 16 GB Mac, with room for the game and the system)".into(),
        &|r| match r.rss_peak_mb {
            Some(v) => (v <= 2_048.0, format!("{v:.0} MB")),
            None => (false, "not measured".into()),
        },
    );
    out
}

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

/// What every rung must show, whatever the times.
pub fn checks(rungs: &[Rung]) -> Vec<Check> {
    let all = |f: &dyn Fn(&Rung) -> bool| rungs.iter().all(f);
    let list = |f: &dyn Fn(&Rung) -> String| {
        rungs
            .iter()
            .map(|r| format!("{}: {}", r.target, f(r)))
            .collect::<Vec<_>>()
            .join("; ")
    };
    let sizes: Vec<usize> = rungs.iter().map(|r| r.target).collect();
    vec![
        check(
            "Every Core reference size is measured",
            CORE_SIZES.iter().all(|s| sizes.contains(s)),
            format!("rungs {sizes:?}"),
        ),
        check(
            "Each region is laid out by ordinary commands and lived in, in both places",
            all(&|r| {
                r.refused.is_empty()
                    && r.stations == 2
                    && r.town_people > 0
                    && r.village_people > 0
                    && r.vacant * 100 <= r.homes
            }),
            list(&|r| {
                format!(
                    "{} refused, {} in the town, {} in the village, {} of {} homes empty, {} stations",
                    r.refused.len(),
                    r.town_people,
                    r.village_people,
                    r.vacant,
                    r.homes,
                    r.stations
                )
            }),
        ),
        check(
            "Each region is near its size",
            all(&|r| r.residents * 10 >= r.target * 8 && r.residents * 10 <= r.target * 12),
            list(&|r| format!("{} residents", r.residents)),
        ),
        check(
            "The world is sound before and after the timed day",
            all(&|r| r.invariants_start == 0 && r.invariants_end == 0),
            list(&|r| format!("{} then {} problems", r.invariants_start, r.invariants_end)),
        ),
        check(
            "Watching eight people changes nothing else",
            all(&|r| r.watched == WATCHED && r.watch_same),
            list(&|r| format!("{} watched, same: {}", r.watched, r.watch_same)),
        ),
        check(
            "Profiling changes nothing",
            all(&|r| r.profiled_same),
            list(&|r| r.profiled_same.to_string()),
        ),
        check(
            "A save at noon loads and runs on to the same midnight",
            all(&|r| r.restore_same),
            list(&|r| {
                format!(
                    "{} KB, save {:.0} ms, load {:.0} ms, same: {}",
                    r.save_kb, r.save_ms, r.load_ms, r.restore_same
                )
            }),
        ),
        check(
            "Every road edit is taken",
            all(&|r| r.edits.len() == EDITS && r.edits.iter().all(|e| e.ok)),
            list(&|r| {
                format!(
                    "{} of {}",
                    r.edits.iter().filter(|e| e.ok).count(),
                    r.edits.len()
                )
            }),
        ),
    ]
}

/// The report, as markdown.
pub fn markdown(rungs: &[Rung], host: &str, build: &str) -> String {
    let cks = checks(rungs);
    let passed = cks.iter().filter(|c| c.pass).count();
    let mut o = format!(
        "# T-15 G2: scaling curves across the Core reference sizes\n\n\
Fixture {SCALE_NAME} v{SCALE_VERSION}, seed 0x{SEED:X}. Build: {build}. Host: {host}.\n\
**Cloud container numbers, not the reference Mac's.** Each rung ran in its own process, one after another.\n\n\
{passed} of {} checks pass.\n\n",
        cks.len()
    );
    for c in &cks {
        o.push_str(&format!(
            "- {} {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    o.push_str("\n## The regions\n\n| target | town mix | residents (town + village) | households | homes (empty) | buildings | road pieces | junctions | cars | build + fill s (days) | day timed |\n|---|---|---|---|---|---|---|---|---|---|---|\n");
    for r in rungs {
        o.push_str(&format!(
            "| {} | {} | {} ({} + {}) | {} | {} ({}) | {} | {} | {} | {} | {:.1} ({}) | {} |\n",
            r.target,
            r.mix,
            r.residents,
            r.town_people,
            r.village_people,
            r.households,
            r.homes,
            r.vacant,
            r.buildings,
            r.edges,
            r.junctions,
            r.cars,
            r.build_s,
            r.fill_days,
            r.day
        ));
    }
    o.push_str("\n## The curves\n\nOne ordinary weekday, midnight to midnight, eight people watched, run flat out. It runs first, on a fresh copy of the world; the same day unwatched runs second and is a little quicker each time (a warm machine: watching adds no work to the simulation, it only keeps a note of who is watched), so the day's time here leans slow.\n\n| target | residents | day s | sim min per s | busy seconds | busy second p50 / p95 / p99 us | worst second ms (at) | peak vehicles | peak walking | collisions (hurt) | save KB | save / load ms | edit p95 ms | memory MB (one world / peak) |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for r in rungs {
        let mem = match (r.rss_world_mb, r.rss_peak_mb) {
            (Some(a), Some(b)) => format!("{a:.0} / {b:.0}"),
            _ => "not measured".into(),
        };
        o.push_str(&format!(
            "| {} | {} | {:.2} | {:.0} | {} | {:.1} / {:.1} / {:.1} | {:.1} ({}) | {} | {} | {} ({}) | {} | {:.0} / {:.0} | {:.1} | {} |\n",
            r.target,
            r.residents,
            r.day_s,
            r.sim_per_wall() / 60.0,
            r.busy_ticks,
            r.tick_p50_us,
            r.tick_p95_us,
            r.tick_p99_us,
            r.tick_max_ms,
            r.tick_max_at,
            r.peak_vehicles,
            r.peak_walking,
            r.collisions,
            r.hurt,
            r.save_kb,
            r.save_ms,
            r.load_ms,
            r.edit_p95_ms(),
            mem
        ));
    }
    o.push_str(&format!(
        "\n## At the game's speeds\n\nThe game runs the simulation in its frames. Modelled from the timed day at {FPS} frames a second, with {:.1} ms of each frame kept for drawing and the interface and the rest ({:.1} ms) for the simulation; a frame that runs long stretches, and the next owes more (at most a quarter second's worth), as the game's own loop does. Nothing is ever skipped: a slow stretch runs the game slower than chosen.\n\n| target | speed | busy frames | busy frame p95 ms | worst frame ms | frames over 16.7 ms | frames under 30 fps | longest slow stretch s | speed kept |\n|---|---|---|---|---|---|---|---|---|\n",
        1000.0 / FPS as f64 - SIM_SHARE_NS as f64 / 1e6,
        SIM_SHARE_NS as f64 / 1e6
    ));
    for r in rungs {
        for x in &r.speeds {
            o.push_str(&format!(
                "| {} | {}x | {} of {} | {:.2} | {:.1} | {} | {} | {:.1} | {:.1}% |\n",
                r.target,
                x.speed,
                x.busy_frames,
                x.frames,
                x.busy_p95_ms,
                x.worst_ms,
                x.over_share,
                x.slow_frames,
                x.longest_slow_s,
                x.kept_pct
            ));
        }
    }
    o.push_str("\n## Proposed budgets\n\nSYS-24 asks for budgets agreed from the first baseline, before candidates are compared. These are proposals for the G2 review; G5 measures them on the reference Mac (Apple M5, 16 GB). Cloud container figures only say how far each is.\n\n| budget | limit |");
    for r in rungs.iter().filter(|r| CORE_SIZES.contains(&r.target)) {
        o.push_str(&format!(" {} |", r.target));
    }
    o.push_str("\n|---|---|");
    for _ in rungs.iter().filter(|r| CORE_SIZES.contains(&r.target)) {
        o.push_str("---|");
    }
    o.push('\n');
    for b in budgets(rungs) {
        o.push_str(&format!("| {} | {} |", b.name, b.limit));
        for (_, ok, v) in &b.at {
            o.push_str(&format!(" {} {} |", if *ok { "within" } else { "OVER" }, v));
        }
        o.push('\n');
    }
    o.push_str("\n## Where the time goes\n\nThe same day profiled, each event timed by kind, and the contact and district sweeps around each busy second and through the quiet seconds between them. Top ten at each size.\n");
    for r in rungs {
        let total: f64 = r.profile.iter().map(|p| p.2).sum();
        o.push_str(&format!(
            "\n**{} residents** ({:.0} ms in all)\n\n| work | times | ms | share |\n|---|---|---|---|\n",
            r.target, total
        ));
        for (k, c, t) in r.profile.iter().take(10) {
            o.push_str(&format!(
                "| {k} | {c} | {t:.1} | {:.1}% |\n",
                t / total.max(1e-9) * 100.0
            ));
        }
    }
    o.push_str("\n## Road edits at 08:00\n\nEach on its own copy of the world at 08:00 on the timed day: the command, then the game minute after it, against the same minute with no edit.\n\n| target | edit | taken | command ms | minute after ms | minute with no edit ms |\n|---|---|---|---|---|---|\n");
    for r in rungs {
        for e in &r.edits {
            o.push_str(&format!(
                "| {} | {} | {} | {:.2} | {:.1} | {:.1} |\n",
                r.target,
                e.what,
                if e.ok { "yes" } else { "REFUSED" },
                e.submit_ms,
                e.minute_ms,
                r.base_minute_ms
            ));
        }
    }
    o.push_str("\n## Hashes\n\n");
    for r in rungs {
        o.push_str(&format!(
            "- {}: {:016x} (day watched {:.2} s, unwatched, run second, {:.2} s)\n",
            r.target, r.hash, r.day_s, r.unwatched_s
        ));
    }
    o
}

#[cfg(test)]
#[path = "scale_tests.rs"]
mod fix_tests;
