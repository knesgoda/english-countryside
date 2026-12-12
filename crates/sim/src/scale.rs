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

const SPINE_X: i64 = 280;
const TOWN_STREET: i64 = 600;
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
        .filter(|c| {
            !matches!(c, Command::BuildRoad { a, .. } if a.x == 300_000 && a.y == 0)
        })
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
    while !w.vacant_homes().is_empty() && days < FILL_DAYS {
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

#[allow(dead_code)]
fn _unused(_: Check, _: Tick, _: &str) -> String {
    let _ = (TICKS_PER_MINUTE, fmt_tick(0));
    String::new()
}

pub static DBG: [std::sync::atomic::AtomicU64; 16] = [const { std::sync::atomic::AtomicU64::new(0) }; 16];
