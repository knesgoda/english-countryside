//! Section 72: the stress day (T-20 at G5; SYS-24, SYS-25).
//!
//! PRD T-20: "Stress rapid construction, route edits, saves, accelerated
//! speed, peak travel and weather; profile memory/frame/tick/queue, retain
//! evidence."
//!
//! T-15's regions (a market town and a village with its own council, a
//! branch railway, every system a new game turns on) at 1,000, 3,000 and
//! 10,000 people live one ordinary weekday, midnight to midnight, twice
//! from the same start: as it comes, and stressed. The stressed day has
//! everything at once, through the morning rush:
//!
//! - **rapid construction**: from 07:00 a command every 30 game seconds,
//!   as a player clicking: the spine is taken north, five streets of 300 m
//!   are laid off it, both sides of each zoned (terraces, semis, detached
//!   houses, a Georgian terrace), then each plot built one at a time, until
//!   10:00;
//! - **route edits**: every five minutes from 07:00 to 10:00, in turn,
//!   works closing a street for half an hour, lights put on a junction (or
//!   off one that has them), a turn banned, a new street, that street taken
//!   away again (tried again later if refused), the ban lifted;
//! - **weather**: heavy rain held from 06:00 to 10:00 and snow from 16:30
//!   to 19:30 (the evening rush, with the winter roads on);
//! - **saves**: every game hour, each timed and loaded back (the game
//!   saves on its own thread of play, so a save is a pause the player sees);
//! - **peak travel**: the day is a weekday, so the rush is the town's own.
//!
//! Every busy second of both days is timed, and from those the game's
//! frames are worked out at each speed (1x, 30x, 60x and 300x, as T-15).
//! Each game minute the queues are counted (events waiting, vehicles on
//! the road and queued, people on foot and held at a kerb, open emergency
//! cases), every ten minutes the world is checked, every hour the save is
//! timed and the process's memory read. The stressed day is run again with
//! every event timed by kind (where the time goes, and that timing changes
//! nothing), and from a save made at 08:30 in the middle of it all (it must
//! end at the same midnight).

use crate::acceptance::Check;
use crate::geo::{EdgeKind, Turn};
use crate::scale::{
    frames_at, pct, weekday_start, Region, SpeedRow, SIM_SHARE_NS, SPEEDS, SPINE_X, TOWN_STREET,
};
use crate::weather::Sky;
use crate::world::{command_label, Command, World};
use crate::zoning::ZoneKind;
use ec_sim_core::ids::*;
use ec_sim_core::time::{fmt_tick, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};
use std::time::Instant;

pub const NAME: &str = "t20g5-stress";
const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;
/// The sizes stressed.
pub const SIZES: [usize; 3] = [1_000, 3_000, 10_000];
/// The Core size every budget must hold at, stressed (SYS-24's market
/// town).
pub const CORE: usize = 1_000;
/// Building: from, to, and a command every this often (game seconds).
pub const BUILD_FROM: Tick = 7 * HOUR;
pub const BUILD_TO: Tick = 10 * HOUR;
pub const BUILD_EVERY: Tick = 30;
/// Road edits: from, to, every.
pub const EDIT_FROM: Tick = 7 * HOUR;
pub const EDIT_TO: Tick = 10 * HOUR;
pub const EDIT_EVERY: Tick = 5 * MIN;
/// Works close a street this long.
pub const WORKS_MIN: u32 = 30;
/// The weather held: heavy rain through the morning, snow through the
/// evening rush.
pub const RAIN: (Tick, Tick) = (6 * HOUR, 10 * HOUR);
pub const SNOW: (Tick, Tick) = (16 * HOUR + 30 * MIN, 19 * HOUR + 30 * MIN);
/// The save the restored run starts from.
pub const RESTORE_AT: Tick = 8 * HOUR + 30 * MIN;
/// The world is checked this often.
pub const CHECK_EVERY: Tick = 10 * MIN;
/// The new streets: laid north of the town's last street, this far apart,
/// this long.
const ESTATE_GAP: i64 = 80;
const ESTATE_LEN: i64 = 300;
const ESTATE_STREETS: i64 = 5;
/// A stressed hour has settled when the stress has left no backlog: its
/// events waiting per household are within this of the same hour
/// unstressed, and so is the longest wait in a queue. Not its busy time:
/// the new estate fills with households all day (a third more at 1,000),
/// and they cost what they cost.
pub const SETTLED_RATIO: f64 = 1.25;
/// A wait in a queue this much (s) longer than unstressed is still settled
/// (a light's cycle or two).
pub const SETTLED_SLACK_S: f64 = 120.0;
/// Each stress window must settle within this many hours of its end.
pub const SETTLE_HOURS: u64 = 2;
/// Budgets (SYS-24, as T-15): a command and the game minute after it, a
/// save or a load, the process's memory.
pub const COMMAND_MS: f64 = 100.0;
pub const SAVE_MS: f64 = 1_000.0;
pub const MEMORY_MB: f64 = 2_048.0;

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

// ------------------------------------------------------------ the stress

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Build,
    Edit,
    Weather,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Build => "building",
            Kind::Edit => "road edit",
            Kind::Weather => "weather",
        }
    }
}

/// A stress command, as given.
#[derive(Clone, Debug)]
pub struct Done {
    pub t: Tick,
    pub kind: Kind,
    /// Which sort of command: see `sort_of`.
    pub sort: &'static str,
    pub what: String,
    pub ok: bool,
    /// What the world said (its refusal, when refused).
    pub said: String,
    /// The command itself (ns).
    pub ns: u64,
}

/// The sorts of road edit, each of which must be taken at least once.
pub const EDIT_SORTS: [&str; 5] = ["works", "lights", "turn", "new street", "street taken away"];

/// The sort of a stress command, for counting.
pub fn sort_of(c: &Command) -> &'static str {
    match c {
        Command::ScheduleWorks { .. } => "works",
        Command::SetJunctionLights { .. } => "lights",
        Command::SetTurnAllowed { .. } => "turn",
        Command::BuildRoad { .. } => "new street",
        Command::RemoveRoad { .. } => "street taken away",
        Command::ZoneFrontage { .. } => "zone",
        Command::DevelopPlot { .. } => "plot",
        Command::HoldWeather { .. } => "weather",
        _ => "other",
    }
}

/// One step of the estate, before the plots.
#[derive(Clone, Debug)]
enum Lay {
    Road(PosMm, PosMm),
    Zone(PosMm, PosMm, bool, ZoneKind),
}

/// Gives the stress commands as they fall due. Everything it gives is
/// worked out from the world at that moment, so a world loaded from a
/// save carries on with a copy of it exactly as the first would have.
#[derive(Clone, Debug)]
pub struct Stresser {
    pub day0: Tick,
    lay: Vec<Lay>,
    lay_next: usize,
    /// Zones laid, and the next plot to build (zone index, plot).
    zones: Vec<u32>,
    plot: (usize, u32),
    build_n: u64,
    edit_n: u64,
    /// The road the last new street made, and the turn last banned.
    spur: Option<RoadId>,
    banned: Option<MovementId>,
    weather_n: usize,
    pub log: Vec<Done>,
}

/// The y (m) of each of the town's streets (they run west from its spine).
pub fn town_streets(w: &World) -> Vec<i64> {
    let x0 = (SPINE_X - TOWN_STREET) * 1000;
    let mut v: Vec<i64> = w
        .graph
        .edges
        .iter()
        .filter(|e| !e.removed && e.kind == EdgeKind::Street)
        .filter_map(|e| {
            let (a, b) = (w.graph.node(e.a).pos, w.graph.node(e.b).pos);
            (a.y == b.y && a.x.min(b.x) == x0).then_some(a.y / 1000)
        })
        .collect();
    v.sort();
    v.dedup();
    v
}

const WEATHER: [(Tick, Option<Sky>); 4] = [
    (RAIN.0, Some(Sky::HeavyRain)),
    (RAIN.1, None),
    (SNOW.0, Some(Sky::Snow)),
    (SNOW.1, None),
];

impl Stresser {
    /// The stress for the day starting at `day0` (a midnight).
    pub fn new(w: &World, day0: Tick) -> Stresser {
        let hi = town_streets(w).last().copied().unwrap_or(0);
        let top = hi + 40;
        let mut lay = Vec::new();
        let ys: Vec<i64> = (1..=ESTATE_STREETS).map(|k| top + ESTATE_GAP * k).collect();
        let mut from = top;
        for &y in &ys {
            lay.push(Lay::Road(m(SPINE_X, from), m(SPINE_X, y)));
            from = y;
        }
        for &y in &ys {
            lay.push(Lay::Road(m(SPINE_X, y), m(SPINE_X - ESTATE_LEN, y)));
        }
        let kinds = [
            ZoneKind::Terrace,
            ZoneKind::Semi,
            ZoneKind::Detached,
            ZoneKind::Georgian,
        ];
        for (&y, kind) in ys.iter().zip(kinds.iter().cycle().copied()) {
            for left in [true, false] {
                lay.push(Lay::Zone(
                    m(SPINE_X, y),
                    m(SPINE_X - ESTATE_LEN, y),
                    left,
                    kind,
                ));
            }
        }
        Stresser {
            day0,
            lay,
            lay_next: 0,
            zones: Vec::new(),
            plot: (0, 0),
            build_n: 0,
            edit_n: 0,
            spur: None,
            banned: None,
            weather_n: 0,
            log: Vec::new(),
        }
    }

    fn next_build(&self) -> Option<Tick> {
        let t = self.day0 + BUILD_FROM + self.build_n * BUILD_EVERY;
        (t < self.day0 + BUILD_TO).then_some(t)
    }

    fn next_edit(&self) -> Option<Tick> {
        let t = self.day0 + EDIT_FROM + self.edit_n * EDIT_EVERY;
        (t < self.day0 + EDIT_TO).then_some(t)
    }

    fn next_weather(&self) -> Option<Tick> {
        WEATHER.get(self.weather_n).map(|(t, _)| self.day0 + t)
    }

    /// When the next command falls due.
    pub fn next_due(&self) -> Option<Tick> {
        [self.next_build(), self.next_edit(), self.next_weather()]
            .into_iter()
            .flatten()
            .min()
    }

    fn give(&mut self, w: &mut World, kind: Kind, c: Command) -> bool {
        let what = command_label(&c);
        let sort = sort_of(&c);
        let i = Instant::now();
        let r = w.submit(c);
        let ns = i.elapsed().as_nanos() as u64;
        let ok = r.is_ok();
        self.log.push(Done {
            t: w.tick,
            kind,
            sort,
            what,
            ok,
            said: match r {
                Ok(s) | Err(s) => s,
            },
            ns,
        });
        ok
    }

    /// Give every command due at the world's tick.
    pub fn fire(&mut self, w: &mut World) {
        let t = w.tick;
        if self.next_weather() == Some(t) {
            let sky = WEATHER[self.weather_n].1;
            self.weather_n += 1;
            self.give(w, Kind::Weather, Command::HoldWeather { sky });
        }
        if self.next_build() == Some(t) {
            self.build_n += 1;
            self.build(w);
        }
        if self.next_edit() == Some(t) {
            let k = self.edit_n;
            self.edit_n += 1;
            self.edit(w, k);
        }
    }

    /// The next building step: the estate's roads and zones, then a plot
    /// at a time.
    fn build(&mut self, w: &mut World) {
        if let Some(step) = self.lay.get(self.lay_next).cloned() {
            self.lay_next += 1;
            match step {
                Lay::Road(a, b) => {
                    self.give(
                        w,
                        Kind::Build,
                        Command::BuildRoad {
                            a,
                            b,
                            kind: EdgeKind::Street,
                            bend: None,
                            raised: false,
                        },
                    );
                }
                Lay::Zone(a, b, left, kind) => {
                    let z = w.zoning.zones.len() as u32;
                    if self.give(w, Kind::Build, Command::ZoneFrontage { a, b, left, kind }) {
                        self.zones.push(z);
                    }
                }
            }
            return;
        }
        // A plot at a time, zone by zone.
        while let Some(&z) = self.zones.get(self.plot.0) {
            let plots = w.zoning.zones[z as usize].plots.len() as u32;
            if self.plot.1 >= plots {
                self.plot = (self.plot.0 + 1, 0);
                continue;
            }
            let p = self.plot.1;
            self.plot.1 += 1;
            if !w.zoning.zones[z as usize].plots[p as usize].free() {
                continue;
            }
            self.give(w, Kind::Build, Command::DevelopPlot { zone: z, plot: p });
            return;
        }
    }

    /// Road edit `k` of the morning: six kinds in turn, each round at
    /// another place in the town.
    fn edit(&mut self, w: &mut World, k: u64) {
        let round = (k / 6) as usize;
        let spread = |n: usize| -> usize {
            if n == 0 {
                0
            } else {
                (n * (2 * round + 1) / 12 + round * 7) % n
            }
        };
        let streets: Vec<EdgeId> = w
            .graph
            .edges
            .iter()
            .filter(|e| !e.removed && e.kind == EdgeKind::Street && e.road.is_some())
            .map(|e| e.id)
            .collect();
        let junctions: Vec<JunctionId> = w
            .junctions
            .junctions
            .iter()
            .filter(|j| !j.removed && j.approaches.len() >= 3)
            .map(|j| j.id)
            .collect();
        let j = junctions.get(spread(junctions.len())).copied();
        let x0 = SPINE_X - TOWN_STREET;
        let ys = town_streets(w);
        let y = ys.get(spread(ys.len())).copied().unwrap_or(0);
        match k % 6 {
            0 => {
                if let Some(&edge) = streets.get(spread(streets.len())) {
                    self.give(
                        w,
                        Kind::Edit,
                        Command::ScheduleWorks {
                            edge,
                            minutes: WORKS_MIN,
                            label: "T-20 works".into(),
                        },
                    );
                }
            }
            // Lights put on a junction, or switched off where it has them.
            1 => {
                if let Some(junction) = j {
                    let on = w.traffic.lights(junction).is_none();
                    self.give(w, Kind::Edit, Command::SetJunctionLights { junction, on });
                }
            }
            // A turn banned, or (the second time round) the ban lifted.
            2 | 5 if self.banned.is_some() => {
                let movement = self.banned.take().unwrap();
                if !self.give(
                    w,
                    Kind::Edit,
                    Command::SetTurnAllowed {
                        movement,
                        allowed: true,
                    },
                ) {
                    self.banned = Some(movement);
                }
            }
            2 | 5 => {
                let mv = j.and_then(|j| {
                    let ms: Vec<_> = w
                        .junctions
                        .movements
                        .iter()
                        .filter(|mv| mv.junction == j && mv.allowed && !mv.removed)
                        .collect();
                    ms.iter()
                        .find(|mv| mv.turn == Turn::Right)
                        .or(ms.first())
                        .map(|mv| mv.id)
                });
                if let Some(movement) = mv {
                    if self.give(
                        w,
                        Kind::Edit,
                        Command::SetTurnAllowed {
                            movement,
                            allowed: false,
                        },
                    ) {
                        self.banned = Some(movement);
                    }
                }
            }
            // A new street, or (the second time round) taken away again;
            // a street that could not be taken away is tried again.
            3 | 4 if self.spur.is_some() => {
                let road = self.spur.take().unwrap();
                if !self.give(w, Kind::Edit, Command::RemoveRoad { road }) {
                    self.spur = Some(road);
                }
            }
            3 | 4 => {
                let road = RoadId(w.roads.len() as u32);
                if self.give(
                    w,
                    Kind::Edit,
                    Command::BuildRoad {
                        a: m(x0, y),
                        b: m(x0 - 40, y + 20),
                        kind: EdgeKind::Street,
                        bend: None,
                        raised: false,
                    },
                ) {
                    self.spur = Some(road);
                }
            }
            _ => unreachable!(),
        }
    }
}

// ------------------------------------------------------------ the day

/// Counted each game minute.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sample {
    pub t: Tick,
    pub events: usize,
    pub vehicles: usize,
    pub queued: usize,
    /// The longest anyone queued now has been in their line (s).
    pub longest_line_s: u64,
    pub walking: usize,
    pub held: usize,
    pub longest_kerb_s: u64,
    pub cases: usize,
    pub sky: String,
    pub households: usize,
}

fn sample(w: &World) -> Sample {
    let t = w.tick;
    let queued: Vec<_> = w.traffic.movers.iter().filter(|m| m.queued).collect();
    let held: Vec<_> = w
        .walkers
        .walkers
        .iter()
        .filter(|x| x.held && x.down_mm.is_none())
        .collect();
    Sample {
        t,
        events: w.events.len(),
        households: w.live_households(),
        vehicles: w.traffic.movers.len(),
        queued: queued.len(),
        longest_line_s: queued
            .iter()
            .map(|m| t.saturating_sub(m.line_at))
            .max()
            .unwrap_or(0),
        walking: w.walkers.walkers.len(),
        held: held.len(),
        longest_kerb_s: held
            .iter()
            .map(|x| t.saturating_sub(x.held_at))
            .max()
            .unwrap_or(0),
        cases: w.emergency.cases.iter().filter(|c| c.open()).count(),
        sky: w.weather.now.sky.label().into(),
    }
}

/// An hour's save, timed (and loaded back).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hourly {
    pub t: Tick,
    pub save_kb: usize,
    pub save_ms: f64,
    pub load_ms: f64,
    pub loads: bool,
    pub rss_mb: Option<f64>,
    pub buildings: usize,
    pub homes_empty: usize,
}

/// How a day is run.
#[derive(Clone, Copy, Debug, Default)]
pub struct How {
    /// Check the world every `CHECK_EVERY`.
    pub check: bool,
    /// Save (and load back) every hour.
    pub saves: bool,
    /// Keep a save (and the stress) at this tick.
    pub keep_at: Option<Tick>,
}

/// A day (or the rest of one) run.
#[derive(Default)]
pub struct DayRun {
    /// Nanoseconds of each second of the day (index from its midnight),
    /// commands given in it included.
    pub cost: Vec<u64>,
    pub wall_s: f64,
    pub samples: Vec<Sample>,
    pub hourly: Vec<Hourly>,
    /// World checks: when, and the problems besides long queues.
    pub checked: usize,
    pub problems: Vec<(Tick, String)>,
    /// Checks at which someone had queued at one line over 20 minutes.
    pub long_queues: Vec<Tick>,
    /// Checks at which someone had waited at a kerb over 20 minutes.
    pub long_kerbs: Vec<Tick>,
    pub hash: u64,
    pub kept: Option<(String, Option<Stresser>)>,
}

/// Run `w` to `end`, giving `s`'s commands as they fall due. `day0` is the
/// day's midnight (costs are indexed from it). `rss` reads the process's
/// memory (kB), where it can be.
pub fn run(
    w: &mut World,
    mut s: Option<&mut Stresser>,
    day0: Tick,
    end: Tick,
    how: How,
    rss: &dyn Fn() -> Option<u64>,
) -> DayRun {
    let mut out = DayRun {
        cost: vec![0; (end - day0) as usize],
        ..Default::default()
    };
    let mut next_min = w.tick.div_ceil(MIN) * MIN;
    let t0 = Instant::now();
    while w.tick < end {
        let t = w.tick;
        let i = (t - day0) as usize;
        if let Some(s) = s.as_deref_mut() {
            while s.next_due().is_some_and(|d| d <= t) {
                let c = Instant::now();
                s.fire(w);
                out.cost[i] += c.elapsed().as_nanos() as u64;
            }
        }
        if t == next_min {
            next_min += MIN;
            out.samples.push(sample(w));
            if how.check && t.is_multiple_of(CHECK_EVERY) {
                out.checked += 1;
                for p in w.check_invariants() {
                    if p.contains(" has waited at JCT-") {
                        if out.long_queues.last() != Some(&t) {
                            out.long_queues.push(t);
                        }
                    } else if p.contains(" has waited at a kerb since ") {
                        if out.long_kerbs.last() != Some(&t) {
                            out.long_kerbs.push(t);
                        }
                    } else if out.problems.len() < 20 {
                        out.problems.push((t, p));
                    }
                }
            }
            if how.saves && t.is_multiple_of(HOUR) {
                let c = Instant::now();
                let text = w.save_string();
                let save_ms = c.elapsed().as_secs_f64() * 1e3;
                let c = Instant::now();
                let back = World::load_string(&text);
                let load_ms = c.elapsed().as_secs_f64() * 1e3;
                out.hourly.push(Hourly {
                    t,
                    save_kb: text.len() / 1024,
                    save_ms,
                    load_ms,
                    loads: back.is_ok_and(|b| b.state_hash() == w.state_hash()),
                    rss_mb: rss().map(|k| k as f64 / 1024.0),
                    buildings: w.buildings.len(),
                    homes_empty: w.vacant_homes().len(),
                });
            }
            if how.keep_at == Some(t) {
                out.kept = Some((w.save_string(), s.as_deref().cloned()));
            }
        }
        let next_ev = w.events.keys().next().map(|k| k.0);
        let stop = [
            next_ev,
            s.as_deref().and_then(|s| s.next_due()),
            Some(next_min),
            Some(end),
        ]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(end)
        .max(t + 1)
        .min(end);
        let c = Instant::now();
        if next_ev.is_some_and(|n| n <= t) {
            w.step();
        } else if w.harm_watch() {
            w.run_until(t + 1);
        } else {
            w.run_until(stop);
        }
        out.cost[i] += c.elapsed().as_nanos() as u64;
    }
    out.wall_s = t0.elapsed().as_secs_f64();
    out.hash = w.state_hash();
    out
}

// ------------------------------------------------------------ one size

/// One hour of both days.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HourRow {
    pub hour: u64,
    pub p95_us: f64,
    pub plain_p95_us: f64,
    pub max_ms: f64,
    pub plain_max_ms: f64,
    pub queued: usize,
    pub plain_queued: usize,
    /// Events waiting per household, on average over the hour.
    pub events_hh: f64,
    pub plain_events_hh: f64,
    /// The longest anyone waited in a queue in the hour (s).
    pub longest_line_s: u64,
    pub plain_longest_line_s: u64,
    pub settled: bool,
}

/// One size, stressed.
#[derive(Clone, Debug, Default)]
pub struct SizeRun {
    pub target: usize,
    pub residents: usize,
    pub households: usize,
    pub layout_refused: usize,
    pub build_s: f64,
    pub fill_days: u64,
    pub day: String,
    pub buildings_before: usize,
    pub buildings_after: usize,
    pub homes_before: usize,
    pub homes_after: usize,
    pub log: Vec<Done>,
    pub day_s: f64,
    pub plain_s: f64,
    /// Busy seconds: p50, p95, p99 (µs), worst (ms, at), stressed and
    /// plain.
    pub tick: [f64; 4],
    pub tick_at: String,
    pub plain_tick: [f64; 4],
    /// The morning (07:00 to 10:00), stressed and plain: p95 (µs), worst (ms).
    pub rush: [f64; 2],
    pub plain_rush: [f64; 2],
    pub speeds: Vec<SpeedRow>,
    pub plain_speeds: Vec<SpeedRow>,
    pub hours: Vec<HourRow>,
    /// The first hour each window (morning, evening) has settled by.
    pub settled_by: [Option<u64>; 2],
    pub checked: usize,
    pub problems: Vec<(Tick, String)>,
    pub plain_problems: Vec<(Tick, String)>,
    pub long_queues: Vec<Tick>,
    pub plain_long_queues: Vec<Tick>,
    pub long_kerbs: Vec<Tick>,
    pub plain_long_kerbs: Vec<Tick>,
    /// Command and the game minute after it (ms), by kind: p95, worst.
    pub response: Vec<(Kind, usize, f64, f64)>,
    pub hourly: Vec<Hourly>,
    pub peak: Sample,
    pub plain_peak: Sample,
    /// Events still waiting at midnight, stressed and plain.
    pub events_end: (usize, usize),
    pub rain_seen: usize,
    pub snow_seen: usize,
    pub profile: Vec<(String, u64, f64)>,
    pub profiled_same: bool,
    pub restore_same: bool,
    pub restore_kb: usize,
    pub hash: u64,
    pub rss_peak_mb: Option<f64>,
    /// Per-minute and hourly figures, as CSV (kept as evidence).
    pub minutes_csv: String,
    pub hourly_csv: String,
}

/// Long waits (a queue at one line, or someone at a kerb, over 20 minutes)
/// are no more often under stress: at no more checks than unstressed, give
/// or take a quarter (or two checks). At 10,000 the town jams at the peak
/// either way (Section 69); the stress must not make it worse.
pub fn waits_no_worse(stressed: usize, plain: usize) -> bool {
    let (a, b) = (stressed as f64, plain as f64);
    a <= (b * SETTLED_RATIO).max(b + 2.0)
}

/// A stressed hour has settled: its events waiting per household within
/// `SETTLED_RATIO` of the unstressed hour's, and its longest wait in a
/// queue within the same ratio (or `SETTLED_SLACK_S` more).
pub fn settled(events_hh: f64, plain_events_hh: f64, longest_s: u64, plain_longest_s: u64) -> bool {
    let (l, pl) = (longest_s as f64, plain_longest_s as f64);
    events_hh <= plain_events_hh * SETTLED_RATIO
        && l <= (pl * SETTLED_RATIO).max(pl + SETTLED_SLACK_S)
}

fn busy_stats(cost: &[u64]) -> ([f64; 4], usize) {
    let mut busy: Vec<u64> = cost.iter().copied().filter(|c| *c > 0).collect();
    busy.sort_unstable();
    let (mi, mc) = cost
        .iter()
        .enumerate()
        .max_by_key(|(i, c)| (**c, std::cmp::Reverse(*i)))
        .map(|(i, c)| (i, *c))
        .unwrap_or((0, 0));
    (
        [
            pct(&busy, 0.5) as f64 / 1e3,
            pct(&busy, 0.95) as f64 / 1e3,
            pct(&busy, 0.99) as f64 / 1e3,
            mc as f64 / 1e6,
        ],
        mi,
    )
}

fn window(cost: &[u64], from: Tick, to: Tick) -> [f64; 2] {
    let w = &cost[from as usize..(to as usize).min(cost.len())];
    let (s, _) = busy_stats(w);
    [s[1], s[3]]
}

fn peak(samples: &[Sample]) -> Sample {
    let mut p = Sample::default();
    for s in samples {
        p.events = p.events.max(s.events);
        p.vehicles = p.vehicles.max(s.vehicles);
        p.queued = p.queued.max(s.queued);
        p.longest_line_s = p.longest_line_s.max(s.longest_line_s);
        p.walking = p.walking.max(s.walking);
        p.held = p.held.max(s.held);
        p.longest_kerb_s = p.longest_kerb_s.max(s.longest_kerb_s);
        p.cases = p.cases.max(s.cases);
    }
    p
}

/// Stress one size's region (built and lived in).
pub fn stress(reg: Region, rss: &dyn Fn() -> Option<u64>) -> SizeRun {
    let Region {
        mut w,
        target,
        refused,
        build_s,
        fill_days,
        ..
    } = reg;
    let day0 = weekday_start(w.tick);
    w.run_until(day0);
    let end = day0 + TICKS_PER_DAY;
    let homes = |w: &World| {
        w.places
            .iter()
            .filter(|p| p.kind == crate::model::PlaceKind::Home)
            .count()
    };
    let mut r = SizeRun {
        target,
        residents: w.population(),
        households: w.live_households(),
        layout_refused: refused.len(),
        build_s,
        fill_days,
        day: format!(
            "{} {}",
            crate::daily::weekday_name(ec_sim_core::time::day_of(day0)),
            fmt_tick(day0)
        ),
        buildings_before: w.buildings.len(),
        homes_before: homes(&w),
        ..Default::default()
    };
    let start = w.clone();
    // As it comes.
    let mut plain = start.clone();
    let p = run(
        &mut plain,
        None,
        day0,
        end,
        How {
            check: true,
            ..Default::default()
        },
        rss,
    );
    // The simulation's own time (commands included), not the checks and
    // saves around it.
    r.plain_s = p.cost.iter().sum::<u64>() as f64 / 1e9;
    r.events_end.1 = plain.events.len();
    drop(plain);
    // Stressed.
    let mut st = Stresser::new(&w, day0);
    let mut d = run(
        &mut w,
        Some(&mut st),
        day0,
        end,
        How {
            check: true,
            saves: true,
            keep_at: Some(day0 + RESTORE_AT),
        },
        rss,
    );
    r.day_s = d.cost.iter().sum::<u64>() as f64 / 1e9;
    r.hash = d.hash;
    r.events_end.0 = w.events.len();
    r.buildings_after = w.buildings.len();
    r.homes_after = homes(&w);
    r.log = st.log.clone();
    let (ts, ti) = busy_stats(&d.cost);
    r.tick = ts;
    r.tick_at = fmt_tick(day0 + ti as Tick);
    r.plain_tick = busy_stats(&p.cost).0;
    r.rush = window(&d.cost, EDIT_FROM, EDIT_TO);
    r.plain_rush = window(&p.cost, EDIT_FROM, EDIT_TO);
    r.speeds = SPEEDS.iter().map(|s| frames_at(&d.cost, *s)).collect();
    r.plain_speeds = SPEEDS.iter().map(|s| frames_at(&p.cost, *s)).collect();
    for h in 0..24u64 {
        let a = window(&d.cost, h * HOUR, (h + 1) * HOUR);
        let b = window(&p.cost, h * HOUR, (h + 1) * HOUR);
        let hour = |x: &DayRun| -> Vec<Sample> {
            x.samples
                .iter()
                .filter(|s| s.t >= day0 + h * HOUR && s.t < day0 + (h + 1) * HOUR)
                .cloned()
                .collect()
        };
        let (sa, sb) = (hour(&d), hour(&p));
        let q = |v: &[Sample]| v.iter().map(|s| s.queued).max().unwrap_or(0);
        let l = |v: &[Sample]| v.iter().map(|s| s.longest_line_s).max().unwrap_or(0);
        let e = |v: &[Sample]| {
            v.iter()
                .map(|s| s.events as f64 / s.households.max(1) as f64)
                .sum::<f64>()
                / v.len().max(1) as f64
        };
        let row = HourRow {
            hour: h,
            p95_us: a[0],
            plain_p95_us: b[0],
            max_ms: a[1],
            plain_max_ms: b[1],
            queued: q(&sa),
            plain_queued: q(&sb),
            events_hh: e(&sa),
            plain_events_hh: e(&sb),
            longest_line_s: l(&sa),
            plain_longest_line_s: l(&sb),
            settled: false,
        };
        r.hours.push(HourRow {
            settled: settled(
                row.events_hh,
                row.plain_events_hh,
                row.longest_line_s,
                row.plain_longest_line_s,
            ),
            ..row
        });
    }
    for (k, end_of) in [EDIT_TO.max(RAIN.1), SNOW.1].into_iter().enumerate() {
        let from = end_of.div_ceil(HOUR);
        r.settled_by[k] =
            (from..24).find(|h| r.hours[*h as usize..].iter().take(2).all(|x| x.settled));
    }
    r.checked = d.checked;
    r.problems = d.problems.clone();
    r.plain_problems = p.problems.clone();
    r.long_queues = d.long_queues.clone();
    r.plain_long_queues = p.long_queues.clone();
    r.long_kerbs = d.long_kerbs.clone();
    r.plain_long_kerbs = p.long_kerbs.clone();
    for kind in [Kind::Build, Kind::Edit, Kind::Weather] {
        let mut v: Vec<f64> = r
            .log
            .iter()
            .filter(|x| x.kind == kind)
            .map(|x| {
                let i = (x.t - day0) as usize;
                d.cost[i..(i + MIN as usize).min(d.cost.len())]
                    .iter()
                    .sum::<u64>() as f64
                    / 1e6
            })
            .collect();
        v.sort_by(|a, b| a.total_cmp(b));
        let n = v.len();
        let p95 = if n == 0 {
            0.0
        } else {
            v[((n as f64 - 1.0) * 0.95).round() as usize]
        };
        r.response
            .push((kind, n, p95, v.last().copied().unwrap_or(0.0)));
    }
    r.hourly = d.hourly.clone();
    r.peak = peak(&d.samples);
    r.plain_peak = peak(&p.samples);
    let window_skies = |from: Tick, to: Tick, sky: &str| {
        d.samples
            .iter()
            .filter(|s| s.t >= day0 + from && s.t < day0 + to)
            .filter(|s| s.sky == sky)
            .count()
    };
    r.rain_seen = window_skies(RAIN.0, RAIN.1, Sky::HeavyRain.label());
    r.snow_seen = window_skies(SNOW.0, SNOW.1, Sky::Snow.label());
    r.minutes_csv = minutes_csv(&d, &p, day0);
    r.hourly_csv = hourly_csv(&d.hourly, day0);
    // Restored from 08:30, with the stress carrying on.
    if let Some((text, Some(mut s2))) = d.kept.take() {
        r.restore_kb = text.len() / 1024;
        r.restore_same = match World::load_string(&text) {
            Ok(mut back) => {
                drop(text);
                let x = run(&mut back, Some(&mut s2), day0, end, How::default(), rss);
                x.hash == r.hash && s2.log.len() == r.log.len()
            }
            Err(_) => false,
        };
    }
    drop(d);
    drop(p);
    // Profiled: where the time goes under stress (and timing changes
    // nothing).
    let mut prof = start;
    prof.profile = Some(Default::default());
    let mut s3 = Stresser::new(&prof, day0);
    let x = run(&mut prof, Some(&mut s3), day0, end, How::default(), rss);
    r.profiled_same = x.hash == r.hash;
    r.profile = prof
        .profile
        .take()
        .unwrap_or_default()
        .ranked()
        .into_iter()
        .map(|(k, c, ns)| (k.to_string(), c, ns as f64 / 1e6))
        .collect();
    r.rss_peak_mb = rss()
        .map(|k| k as f64 / 1024.0)
        .into_iter()
        .chain(r.hourly.iter().filter_map(|h| h.rss_mb))
        .reduce(f64::max);
    r
}

fn minutes_csv(d: &DayRun, p: &DayRun, day0: Tick) -> String {
    let mut s = String::from(
        "minute,sim_ms,plain_sim_ms,events,plain_events,vehicles,plain_vehicles,queued,plain_queued,longest_line_s,plain_longest_line_s,households,plain_households,walking,held,longest_kerb_s,cases,sky\n",
    );
    for (i, a) in d.samples.iter().enumerate() {
        let b = p.samples.get(i).cloned().unwrap_or_default();
        let k = ((a.t - day0) / MIN) as usize;
        let ms = |c: &[u64]| {
            c[k * MIN as usize..((k + 1) * MIN as usize).min(c.len())]
                .iter()
                .sum::<u64>() as f64
                / 1e6
        };
        s.push_str(&format!(
            "{},{:.3},{:.3},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
            ec_sim_core::time::fmt_hm(a.t),
            ms(&d.cost),
            ms(&p.cost),
            a.events,
            b.events,
            a.vehicles,
            b.vehicles,
            a.queued,
            b.queued,
            a.longest_line_s,
            b.longest_line_s,
            a.households,
            b.households,
            a.walking,
            a.held,
            a.longest_kerb_s,
            a.cases,
            a.sky
        ));
    }
    s
}

fn hourly_csv(h: &[Hourly], day0: Tick) -> String {
    let mut s =
        String::from("hour,save_kb,save_ms,load_ms,loads_same,rss_mb,buildings,homes_empty\n");
    for x in h {
        s.push_str(&format!(
            "{},{},{:.1},{:.1},{},{},{},{}\n",
            (x.t - day0) / HOUR,
            x.save_kb,
            x.save_ms,
            x.load_ms,
            x.loads,
            x.rss_mb.map(|v| format!("{v:.0}")).unwrap_or_default(),
            x.buildings,
            x.homes_empty
        ));
    }
    s
}

// ------------------------------------------------------------ the report

impl SizeRun {
    pub fn count(&self, kind: Kind) -> (usize, usize) {
        let v: Vec<&Done> = self.log.iter().filter(|x| x.kind == kind).collect();
        (v.iter().filter(|x| x.ok).count(), v.len())
    }

    /// Road edits of each sort: (sort, taken, given).
    pub fn edit_sorts(&self) -> Vec<(&'static str, usize, usize)> {
        EDIT_SORTS
            .iter()
            .map(|&k| {
                let v: Vec<&Done> = self
                    .log
                    .iter()
                    .filter(|x| x.kind == Kind::Edit && x.sort == k)
                    .collect();
                (k, v.iter().filter(|x| x.ok).count(), v.len())
            })
            .collect()
    }

    pub fn homes_built(&self) -> usize {
        self.homes_after - self.homes_before
    }

    pub fn response(&self, kind: Kind) -> (usize, f64, f64) {
        self.response
            .iter()
            .find(|r| r.0 == kind)
            .map(|r| (r.1, r.2, r.3))
            .unwrap_or_default()
    }

    pub fn worst_save(&self) -> (f64, f64) {
        self.hourly.iter().fold((0.0f64, 0.0f64), |a, h| {
            (a.0.max(h.save_ms), a.1.max(h.load_ms))
        })
    }

    pub fn speed(&self, s: u64) -> SpeedRow {
        self.speeds
            .iter()
            .find(|x| x.speed == s)
            .cloned()
            .unwrap_or_default()
    }

    pub fn sim_min_per_s(&self) -> f64 {
        TICKS_PER_DAY as f64 / self.day_s.max(1e-9) / 60.0
    }

    /// Each budget: name, limit, within it, measured.
    pub fn budgets(&self) -> Vec<(&'static str, &'static str, bool, String)> {
        let one = self.speed(1);
        let worst_p95 = self
            .speeds
            .iter()
            .map(|x| x.busy_p95_ms)
            .fold(0.0f64, f64::max);
        let (save, load) = self.worst_save();
        let resp = [Kind::Build, Kind::Edit]
            .iter()
            .map(|k| self.response(*k).1)
            .fold(0.0f64, f64::max);
        vec![
            (
                "Real time never drops below 30 frames a second",
                "1x: no frame's simulation over 16.7 ms",
                one.over_share == 0,
                format!("worst {:.1} ms", one.worst_ms),
            ),
            (
                "P95 frame under 33.3 ms at every speed",
                "simulation's P95 share of a busy frame at most 16.7 ms",
                worst_p95 <= SIM_SHARE_NS as f64 / 1e6,
                format!("worst P95 {worst_p95:.1} ms"),
            ),
            (
                "60x keeps its pace",
                "99% of its speed over the day",
                self.speed(60).kept_pct >= 99.0,
                format!("{:.1}%", self.speed(60).kept_pct),
            ),
            (
                "300x keeps its pace",
                "95% of its speed over the day",
                self.speed(300).kept_pct >= 95.0,
                format!("{:.1}%", self.speed(300).kept_pct),
            ),
            (
                "Simulated minutes a second, flat out",
                "at least 60",
                self.sim_min_per_s() >= 60.0,
                format!("{:.0}", self.sim_min_per_s()),
            ),
            (
                "P95 busy second",
                "at most 1 ms",
                self.tick[1] <= 1_000.0,
                format!("{:.0} us", self.tick[1]),
            ),
            (
                "P95 command response",
                "at most 100 ms (the command and the game minute after it)",
                resp <= COMMAND_MS,
                format!("{resp:.1} ms"),
            ),
            (
                "Every hourly save and load",
                "each at most 1 s",
                save <= SAVE_MS && load <= SAVE_MS,
                format!("worst {save:.0} / {load:.0} ms"),
            ),
            (
                "Peak memory",
                "at most 2 GB",
                self.rss_peak_mb.is_some_and(|v| v <= MEMORY_MB),
                self.rss_peak_mb
                    .map(|v| format!("{v:.0} MB"))
                    .unwrap_or_else(|| "not measured".into()),
            ),
        ]
    }
}

pub fn checks(runs: &[SizeRun]) -> Vec<Check> {
    let list = |f: &dyn Fn(&SizeRun) -> String| {
        runs.iter()
            .map(|r| format!("{}: {}", r.target, f(r)))
            .collect::<Vec<_>>()
            .join("; ")
    };
    let all = |f: &dyn Fn(&SizeRun) -> bool| !runs.is_empty() && runs.iter().all(f);
    let refusals = |r: &SizeRun| {
        r.log
            .iter()
            .filter(|x| !x.ok)
            .all(|x| !x.said.trim().is_empty())
    };
    let core = runs.iter().find(|r| r.target == CORE);
    let mut out = vec![
        check(
            "Each region is laid out by ordinary commands and lived in",
            all(&|r| {
                r.layout_refused == 0
                    && r.residents * 10 >= r.target * 8
                    && r.residents * 10 <= r.target * 12
            }),
            list(&|r| format!("{} residents, {} households", r.residents, r.households)),
        ),
        check(
            "Rapid construction: a command every 30 s from 07:00 to 10:00, nearly all taken, homes built",
            all(&|r| {
                let (ok, n) = r.count(Kind::Build);
                n as u64 == (BUILD_TO - BUILD_FROM) / BUILD_EVERY
                    && ok * 100 >= n * 95
                    && r.homes_built() >= 100
                    && refusals(r)
            }),
            list(&|r| {
                let (ok, n) = r.count(Kind::Build);
                format!("{ok} of {n} taken, {} homes built", r.homes_built())
            }),
        ),
        check(
            "Route edits every five minutes through the rush, every sort taken, each refusal with its reason",
            all(&|r| {
                let (_, n) = r.count(Kind::Edit);
                n as u64 == (EDIT_TO - EDIT_FROM) / EDIT_EVERY
                    && r.edit_sorts().iter().all(|x| x.1 > 0)
                    && refusals(r)
            }),
            list(&|r| {
                let (ok, n) = r.count(Kind::Edit);
                let sorts: Vec<String> = r
                    .edit_sorts()
                    .iter()
                    .map(|(k, ok, n)| format!("{k} {ok}/{n}"))
                    .collect();
                format!("{ok} of {n} taken ({})", sorts.join(", "))
            }),
        ),
        check(
            "Weather: heavy rain held through the morning rush, snow through the evening's",
            all(&|r| {
                r.count(Kind::Weather) == (4, 4)
                    && r.rain_seen as u64 == (RAIN.1 - RAIN.0) / MIN
                    && r.snow_seen as u64 == (SNOW.1 - SNOW.0) / MIN
            }),
            list(&|r| format!("rain {} minutes, snow {}", r.rain_seen, r.snow_seen)),
        ),
        check(
            "A save every game hour, each loading back to the same world",
            all(&|r| r.hourly.len() == 24 && r.hourly.iter().all(|h| h.loads)),
            list(&|r| {
                let (s, l) = r.worst_save();
                format!(
                    "{} saves, worst save {s:.0} ms, load {l:.0} ms, {} KB at midnight",
                    r.hourly.len(),
                    r.hourly.last().map_or(0, |h| h.save_kb)
                )
            }),
        ),
        check(
            "The world stays sound under stress (checked every ten minutes; long waits no more often than unstressed)",
            all(&|r| {
                r.checked == 144
                    && r.problems.is_empty()
                    && waits_no_worse(r.long_queues.len(), r.plain_long_queues.len())
                    && waits_no_worse(r.long_kerbs.len(), r.plain_long_kerbs.len())
            }),
            list(&|r| {
                format!(
                    "{} checks, {} problems{}; long waits at checks (unstressed / stressed): queues {} / {}, kerbs {} / {}",
                    r.checked,
                    r.problems.len(),
                    r.problems
                        .first()
                        .map(|(t, p)| format!(" (first {} {p})", fmt_tick(*t)))
                        .unwrap_or_default(),
                    r.plain_long_queues.len(),
                    r.long_queues.len(),
                    r.plain_long_kerbs.len(),
                    r.long_kerbs.len()
                )
            }),
        ),
        check(
            "The same stress gives the same world: timed by kind, and from a save made at 08:30 in the middle of it",
            all(&|r| r.profiled_same && r.restore_same),
            list(&|r| {
                format!(
                    "profiled same {}, restored same {} ({} KB)",
                    r.profiled_same, r.restore_same, r.restore_kb
                )
            }),
        ),
        check(
            "After each stress the day settles within two hours (no backlog: events waiting per household and waits in queues back near the unstressed day's)",
            all(&|r| {
                r.settled_by[0].is_some_and(|h| h <= EDIT_TO / HOUR + SETTLE_HOURS)
                    && r.settled_by[1].is_some_and(|h| h <= SNOW.1.div_ceil(HOUR) + SETTLE_HOURS)
            }),
            list(&|r| {
                let f = |x: Option<u64>| x.map_or("not that day".into(), |h| format!("{h:02}:00"));
                format!(
                    "morning by {}, evening by {}",
                    f(r.settled_by[0]),
                    f(r.settled_by[1])
                )
            }),
        ),
        check(
            "Memory, frames, ticks and queues profiled and kept for every size",
            all(&|r| {
                r.minutes_csv.lines().count() == 1 + 1440
                    && r.hourly_csv.lines().count() == 1 + 24
                    && !r.profile.is_empty()
                    && r.speeds.len() == SPEEDS.len()
            }),
            list(&|r| {
                format!(
                    "{} minutes, {} hours, {} kinds of work, memory {}",
                    r.minutes_csv.lines().count() - 1,
                    r.hourly_csv.lines().count() - 1,
                    r.profile.len(),
                    r.rss_peak_mb
                        .map(|v| format!("{v:.0} MB"))
                        .unwrap_or_else(|| "not read".into())
                )
            }),
        ),
    ];
    // Only judged where 1,000 was run (`--sizes` may leave it out).
    if let Some(r) = core {
        let over: Vec<String> = r
            .budgets()
            .iter()
            .filter(|b| !b.2)
            .map(|b| format!("{}: {}", b.0, b.3))
            .collect();
        out.push(check(
            "At 1,000 people every budget holds under stress",
            over.is_empty(),
            if over.is_empty() {
                "all within".into()
            } else {
                over.join("; ")
            },
        ));
    }
    out
}

pub fn markdown(runs: &[SizeRun], host: &str, build: &str, wall: &str) -> String {
    let cks = checks(runs);
    let pass = cks.iter().filter(|c| c.pass).count();
    let mut s = format!(
        "# Section 72: the stress day (T-20 at G5)\n\nBuild {build}, {host}, {wall}. {pass}/{} checks pass. `cargo run --release -p ec_headless -- t20g5`.\n\n",
        cks.len()
    );
    for c in &cks {
        s.push_str(&format!(
            "- [{}] {}: {}\n",
            if c.pass { "x" } else { " " },
            c.name,
            c.detail
        ));
    }
    s.push_str("\n## Budgets under stress\n\n| budget | limit |");
    for r in runs {
        s.push_str(&format!(" {} |", r.target));
    }
    s.push_str("\n|---|---|");
    for _ in runs {
        s.push_str("---|");
    }
    s.push('\n');
    if let Some(first) = runs.first() {
        for (i, b) in first.budgets().iter().enumerate() {
            s.push_str(&format!("| {} | {} |", b.0, b.1));
            for r in runs {
                let x = &r.budgets()[i];
                s.push_str(&format!(
                    " {} {} |",
                    if x.2 { "within," } else { "OVER," },
                    x.3
                ));
            }
            s.push('\n');
        }
    }
    for r in runs {
        s.push_str(&format!(
            "\n## {} people ({} residents, {} households), {}\n\n",
            r.target, r.residents, r.households, r.day
        ));
        let (bo, bn) = r.count(Kind::Build);
        let (eo, en) = r.count(Kind::Edit);
        s.push_str(&format!(
            "Built and filled in {:.0} s ({} days). The day: {:.2} s unstressed, {:.2} s stressed ({:.0} simulated minutes a second). Building: {bo} of {bn} commands taken, {} homes and {} buildings added. Road edits: {eo} of {en} taken. Events waiting at midnight: {} stressed, {} unstressed.\n\n",
            r.build_s,
            r.fill_days,
            r.plain_s,
            r.day_s,
            r.sim_min_per_s(),
            r.homes_built(),
            r.buildings_after - r.buildings_before,
            r.events_end.0,
            r.events_end.1
        ));
        let refused: Vec<String> = r
            .log
            .iter()
            .filter(|x| !x.ok)
            .take(6)
            .map(|x| {
                format!(
                    "{} {} ({}): {}",
                    fmt_tick(x.t),
                    x.what,
                    x.kind.label(),
                    x.said
                )
            })
            .collect();
        if !refused.is_empty() {
            s.push_str(&format!("Refused (first {}):\n\n", refused.len()));
            for x in refused {
                s.push_str(&format!("- {x}\n"));
            }
            s.push('\n');
        }
        s.push_str(
            "| busy seconds | p50 us | p95 us | p99 us | worst ms |\n|---|---|---|---|---|\n",
        );
        s.push_str(&format!(
            "| unstressed | {:.1} | {:.1} | {:.1} | {:.1} |\n| stressed | {:.1} | {:.1} | {:.1} | {:.1} (at {}) |\n| 07:00 to 10:00 unstressed | | {:.1} | | {:.1} |\n| 07:00 to 10:00 stressed | | {:.1} | | {:.1} |\n\n",
            r.plain_tick[0], r.plain_tick[1], r.plain_tick[2], r.plain_tick[3],
            r.tick[0], r.tick[1], r.tick[2], r.tick[3], r.tick_at,
            r.plain_rush[0], r.plain_rush[1], r.rush[0], r.rush[1]
        ));
        s.push_str("| speed | busy frame P95 ms (unstressed / stressed) | worst frame ms | frames over 16.7 ms | longest slow stretch s | speed kept |\n|---|---|---|---|---|---|\n");
        for (a, b) in r.plain_speeds.iter().zip(&r.speeds) {
            s.push_str(&format!(
                "| {}x | {:.2} / {:.2} | {:.1} / {:.1} | {} / {} | {:.1} / {:.1} | {:.1}% / {:.1}% |\n",
                a.speed,
                a.busy_p95_ms,
                b.busy_p95_ms,
                a.worst_ms,
                b.worst_ms,
                a.over_share,
                b.over_share,
                a.longest_slow_s,
                b.longest_slow_s,
                a.kept_pct,
                b.kept_pct
            ));
        }
        s.push_str("\n| commands | given | response P95 ms | worst ms |\n|---|---|---|---|\n");
        for (k, n, p95, worst) in &r.response {
            s.push_str(&format!(
                "| {} | {n} | {p95:.1} | {worst:.1} |\n",
                k.label()
            ));
        }
        let (sv, ld) = r.worst_save();
        s.push_str(&format!(
            "\nSaves: 24, worst save {sv:.0} ms, worst load {ld:.0} ms, {} KB at 00:00 and {} KB at 23:00. Memory (the process, sizes run in turn): {}.\n\n",
            r.hourly.first().map_or(0, |h| h.save_kb),
            r.hourly.last().map_or(0, |h| h.save_kb),
            r.rss_peak_mb
                .map(|v| format!("{v:.0} MB at most"))
                .unwrap_or_else(|| "not read".into())
        ));
        s.push_str("| queues, most at once | unstressed | stressed |\n|---|---|---|\n");
        let (a, b) = (&r.plain_peak, &r.peak);
        for (name, x, y) in [
            ("events waiting", a.events, b.events),
            ("vehicles on the road", a.vehicles, b.vehicles),
            ("vehicles queued", a.queued, b.queued),
            (
                "longest in a queue (s)",
                a.longest_line_s as usize,
                b.longest_line_s as usize,
            ),
            ("people on foot", a.walking, b.walking),
            ("held at a kerb", a.held, b.held),
            (
                "longest at a kerb (s)",
                a.longest_kerb_s as usize,
                b.longest_kerb_s as usize,
            ),
            ("open emergency cases", a.cases, b.cases),
        ] {
            s.push_str(&format!("| {name} | {x} | {y} |\n"));
        }
        s.push_str(&format!(
            "\nLong waits, at checks every ten minutes (unstressed / stressed): someone queued at one line over 20 minutes {} / {}{}; someone waiting at a kerb over 20 minutes {} / {}{}. Other problems unstressed: {}{}.\n\n",
            r.plain_long_queues.len(),
            r.long_queues.len(),
            match (r.long_queues.first(), r.long_queues.last()) {
                (Some(a), Some(b)) => format!(" ({} to {})", fmt_tick(*a), fmt_tick(*b)),
                _ => String::new(),
            },
            r.plain_long_kerbs.len(),
            r.long_kerbs.len(),
            match (r.long_kerbs.first(), r.long_kerbs.last()) {
                (Some(a), Some(b)) => format!(" ({} to {})", fmt_tick(*a), fmt_tick(*b)),
                _ => String::new(),
            },
            r.plain_problems.len(),
            r.plain_problems
                .first()
                .map(|(t, p)| format!(" (first {} {p})", fmt_tick(*t)))
                .unwrap_or_default()
        ));
        s.push_str("Each hour, unstressed / stressed. Settled: events waiting per household and the longest wait in a queue back near the unstressed hour's (busy time is not judged: the estate fills all day).\n\n| hour | P95 busy second us | worst ms | most queued | longest queue wait s | events per household | settled |\n|---|---|---|---|---|---|---|\n");
        for h in &r.hours {
            s.push_str(&format!(
                "| {:02}:00 | {:.1} / {:.1} | {:.1} / {:.1} | {} / {} | {} / {} | {:.2} / {:.2} | {} |\n",
                h.hour,
                h.plain_p95_us,
                h.p95_us,
                h.plain_max_ms,
                h.max_ms,
                h.plain_queued,
                h.queued,
                h.plain_longest_line_s,
                h.longest_line_s,
                h.plain_events_hh,
                h.events_hh,
                if h.settled { "yes" } else { "no" }
            ));
        }
        s.push_str("\nWhere the time goes, stressed:\n\n| work | times | ms | share |\n|---|---|---|---|\n");
        let total: f64 = r.profile.iter().map(|p| p.2).sum();
        for (k, c, ms) in r.profile.iter().take(8) {
            s.push_str(&format!(
                "| {k} | {c} | {ms:.1} | {:.1}% |\n",
                if total > 0.0 { ms / total * 100.0 } else { 0.0 }
            ));
        }
    }
    s
}

#[cfg(test)]
#[path = "t20g5_tests.rs"]
mod tests;
