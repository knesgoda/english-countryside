//! Metro and tram lines within the map, and the journeys made on them,
//! changing between lines on foot (T-22 G2 part 2; SYS-02, 04, 10, 21;
//! Section 46).
//!
//! **Stations and stops.** An underground station (`ec.metro_station`) is
//! a street entrance with its platform 20 m below (a design call: deep
//! enough to pass under cellars, services and foundations; no published
//! depth for the Tyne and Wear Metro's city-centre stations was found).
//! Between them run 40 m of
//! escalator (20 m at 30 degrees, at London Underground's 0.75 m/s) and
//! 50 m of passages and stairs: a timed way in the network, walked down
//! and up like any other, about a minute and a half each way. A tram stop
//! (`ec.tram_stop`) is a platform beside a street; the tram calls at the
//! point where its path meets the street. Both are built by the transport
//! authority with the line, as the railway is (Section 35): the parish
//! pays nothing (a design call).
//!
//! **Lines** (`BuildLine`) join two to twelve stations or stops of one
//! kind, in order, each serving only that line, at least 200 m apart. A
//! metro line runs in bored tunnels at platform depth, straight from
//! platform to platform: it passes under streets, lanes, brooks and
//! buildings without meeting any of them, and may not cross another
//! metro line's tunnels (lines meet only by changing on foot). A tram
//! line runs along the streets, by the shortest way between its stops: it
//! shares them with walkers and traffic and meets other ways only at the
//! network's junctions, where they already meet. Trams are timed along the
//! street and do not queue in traffic or stop at lights (a limit).
//!
//! **Service.** Every 10 minutes from each end, 06:00 to 23:30 Monday to
//! Saturday, and every 15 minutes 08:00 to 23:00 on Sundays (a design
//! call: Nexus runs the metro every 12 minutes a line off-peak and NET its
//! trams every 7 to 10 minutes in the day). Metro trains are Stadler
//! Class 555 five-car units: 600 places, 80 km/h; trams are Alstom
//! Citadis 302s (NET): 202 places, run at 40 km/h on the street. Each
//! section between stops loses 25 s (metro) or 15 s (tram) to speeding up
//! and slowing down; they stand 30 s (metro) or 20 s (tram) at each stop,
//! and at least 4 minutes at each end before going back. The fleet is
//! enough for the timetable, starting at the two ends, and a run leaves
//! only when a train or tram is at its end and ready: a late one sets off
//! late, and when one comes back so late that a later departure is
//! already due, the earlier one is cancelled to get back to time.
//!
//! **Disruption** (`SuspendLine`): the line stops for a while. Runs out on
//! it stop at the next stop and stand there with the doors open; nothing
//! leaves the ends. Those waiting, and those aboard a held train, decide
//! from where they are: wait for the line to restart, another line, or
//! walk, whichever gets them there first. When it restarts the held runs
//! go on, late, and the timetable recovers as above.
//!
//! **Passengers.** Adults on their own (no children, no dog) going between
//! two places on the map on a leg of their day take a line when, door to
//! door, it gets them there at least five minutes before walking would,
//! changing at most once. The journey is planned to the second from the
//! walk to the platform (by the real streets and escalators), the
//! timetable and the walk on, so the arrival they plan is the one they
//! make unless a train is full or the line stops. They pay at each
//! boarding from the household purse: £2.50 a metro ride (the Tyne and
//! Wear Metro's Pop Pay As You Go adult single cap from April 2026) and
//! £3.50 a tram ride (NET's adult contactless single from December 2025);
//! a change between operators is a new fare. A change is made on foot,
//! between a metro station and a tram stop at most 5 minutes' walk apart
//! (an interchange, listed on each line). Left on the platform by a full
//! train, they decide again: the next one, another way, or walking,
//! counting the people ahead of them in the queue (with more ahead than a
//! train holds, they expect to wait for a later one).
//! Nobody is moved anywhere a train, a tram or their feet did not take
//! them.

use crate::daily::weekday;
use crate::folk::WALK_MM_PER_TICK;
use crate::geo::{EdgeKind, Graph, Mode};
use crate::model::*;
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{fmt_clock, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, PosMm, Tick};
use ec_sim_economy::ledger::Account;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};
use std::sync::Arc;

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;

pub const METRO_DEF: &str = "ec.metro_station";
pub const TRAM_DEF: &str = "ec.tram_stop";
/// Platform depth below the street entrance.
pub const METRO_DEPTH_MM: i64 = 20_000;
/// Escalator length (20 m at 30 degrees) and speed.
pub const ESCALATOR_MM: i64 = 40_000;
pub const ESCALATOR_MM_PER_TICK: i64 = 750;
/// Passages, stairs and the ticket hall, walked.
pub const PASSAGE_MM: i64 = 50_000;

/// The way between a station's entrance and its platform as a walking
/// length: the escalator's time at walking pace, and the passages.
pub const fn access_walk_mm() -> i64 {
    (ESCALATOR_MM + ESCALATOR_MM_PER_TICK - 1) / ESCALATOR_MM_PER_TICK * WALK_MM_PER_TICK
        + PASSAGE_MM
}

/// 80 km/h and 40 km/h.
pub const METRO_MM_PER_TICK: i64 = 22_222;
pub const TRAM_MM_PER_TICK: i64 = 11_111;
pub const METRO_SECTION_LOSS: Tick = 25;
pub const TRAM_SECTION_LOSS: Tick = 15;
pub const METRO_DWELL: Tick = 30;
pub const TRAM_DWELL: Tick = 20;
pub const LAYOVER: Tick = 4 * MIN;
pub const HEADWAY: Tick = 10 * MIN;
pub const SUNDAY_HEADWAY: Tick = 15 * MIN;
pub const FIRST: Tick = 6 * HOUR;
pub const LAST: Tick = 23 * HOUR + 30 * MIN;
pub const FIRST_SUNDAY: Tick = 8 * HOUR;
pub const LAST_SUNDAY: Tick = 23 * HOUR;
pub const METRO_PLACES: u32 = 600;
pub const TRAM_PLACES: u32 = 202;
pub const METRO_FARE_P: i64 = 250;
pub const TRAM_FARE_P: i64 = 350;
/// A line is taken when it is this much quicker than walking.
pub const LINE_MARGIN: Tick = 5 * MIN;
/// Planning to arrive by a time: no more than this early.
pub const LINE_EARLY_MAX: Tick = 30 * MIN;
/// On the platform this long before the train is due.
pub const PLATFORM_EARLY: Tick = MIN;
/// The longest walk between two lines' stops that is an interchange.
pub const INTERCHANGE_MAX: Tick = 5 * MIN;
/// Waiting this long with nothing coming, they decide again.
pub const LINE_WAIT_MAX: Tick = 30 * MIN;
/// The longest walk to or from a stop a plan considers.
const ACCESS_MAX: Tick = 30 * MIN;
pub const MAX_STOPS: usize = 12;
pub const MIN_GAP_MM: i64 = 200_000;
pub const MAX_GAP_MM: i64 = 5_000_000;
pub const MAX_SUSPEND_MIN: u32 = 24 * 60;
/// Finished journeys kept for the panels and the checks.
const DONE_KEPT: usize = 4096;
const PAST_KEPT: usize = 64;

// ------------------------------------------------------------ records

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LineMode {
    Metro,
    Tram,
}
persist_unit_enum!(LineMode { Metro = 0, Tram = 1 });

impl LineMode {
    pub fn word(self) -> &'static str {
        match self {
            LineMode::Metro => "metro",
            LineMode::Tram => "tram",
        }
    }
    /// What runs on it.
    pub fn vehicle(self) -> &'static str {
        match self {
            LineMode::Metro => "train",
            LineMode::Tram => "tram",
        }
    }
    pub fn def(self) -> &'static str {
        match self {
            LineMode::Metro => METRO_DEF,
            LineMode::Tram => TRAM_DEF,
        }
    }
    pub fn place_kind(self) -> PlaceKind {
        match self {
            LineMode::Metro => PlaceKind::MetroStation,
            LineMode::Tram => PlaceKind::TramStop,
        }
    }
    pub fn mm_per_tick(self) -> i64 {
        match self {
            LineMode::Metro => METRO_MM_PER_TICK,
            LineMode::Tram => TRAM_MM_PER_TICK,
        }
    }
    pub fn section_loss(self) -> Tick {
        match self {
            LineMode::Metro => METRO_SECTION_LOSS,
            LineMode::Tram => TRAM_SECTION_LOSS,
        }
    }
    pub fn dwell(self) -> Tick {
        match self {
            LineMode::Metro => METRO_DWELL,
            LineMode::Tram => TRAM_DWELL,
        }
    }
    pub fn places(self) -> u32 {
        match self {
            LineMode::Metro => METRO_PLACES,
            LineMode::Tram => TRAM_PLACES,
        }
    }
    pub fn fare_p(self) -> i64 {
        match self {
            LineMode::Metro => METRO_FARE_P,
            LineMode::Tram => TRAM_FARE_P,
        }
    }
}

/// A line and its stops, in order from its first end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub id: u32,
    pub name: String,
    pub mode: LineMode,
    pub stops: Vec<PlaceId>,
    /// The last suspension: from, until (until <= from: none).
    pub suspended_from: Tick,
    pub suspended_until: Tick,
    /// Places in a train or tram (0: the usual). A stress setting for
    /// fixtures (`World::set_line_places`).
    pub places_each: u32,
}
persist_struct!(Line {
    id,
    name,
    mode,
    stops,
    suspended_from,
    suspended_until,
    places_each
});

impl Line {
    /// Suspended at `t`?
    pub fn suspended_at(&self, t: Tick) -> bool {
        self.suspended_from <= t && t < self.suspended_until
    }
}

/// A metro train or a tram, kept by the operator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vehicle {
    pub id: u32,
    pub line: u32,
    /// The end it is at or heading for (0: the first stop's).
    pub end: u8,
    /// Ready to leave again (after its layover).
    pub ready: Tick,
    pub run: Option<u32>,
    pub runs: u64,
    /// Metres run.
    pub run_m: i64,
}
persist_struct!(Vehicle {
    id,
    line,
    end,
    ready,
    run,
    runs,
    run_m
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineCall {
    pub stop: PlaceId,
    pub due: Tick,
    pub arrived: Option<Tick>,
    pub departed: Option<Tick>,
}
persist_struct!(LineCall {
    stop,
    due,
    arrived,
    departed
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunPhase {
    /// At its first stop, waiting for a train or tram, or its time.
    Waiting,
    /// Between `calls[next - 1]` and `calls[next]`.
    Running,
    /// Standing at `calls[next]`.
    AtStop,
    /// Held at `calls[next]` while the line is suspended.
    Held,
    Done,
}
persist_unit_enum!(RunPhase {
    Waiting = 0,
    Running = 1,
    AtStop = 2,
    Held = 3,
    Done = 4
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineRider {
    pub who: ResidentId,
    pub from: PlaceId,
    pub to: PlaceId,
    pub boarded: Tick,
}
persist_struct!(LineRider {
    who,
    from,
    to,
    boarded
});

/// One timetabled trip from one end of a line to the other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineRun {
    pub id: u32,
    pub line: u32,
    /// 0: from the first stop; 1: back from the last.
    pub dir: u8,
    /// Timetabled departure from its first stop.
    pub leaves: Tick,
    pub vehicle: Option<u32>,
    pub places: u32,
    /// Why it did not run (empty if it ran).
    pub cancelled: String,
    pub phase: RunPhase,
    /// Calls in the order it makes them.
    pub calls: Vec<LineCall>,
    pub next: u32,
    pub riders: Vec<LineRider>,
    pub step: u64,
    pub boarded: u32,
    pub left_behind: u32,
    pub peak: u32,
}
persist_struct!(LineRun {
    id,
    line,
    dir,
    leaves,
    vehicle,
    places,
    cancelled,
    phase,
    calls,
    next,
    riders,
    step,
    boarded,
    left_behind,
    peak
});

impl LineRun {
    pub fn ran(&self) -> bool {
        self.cancelled.is_empty()
    }
}

/// Someone on a platform waiting for a train or tram.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineWaiter {
    pub who: ResidentId,
    pub at: PlaceId,
    pub line: u32,
    pub dir: u8,
    /// Where they will get off.
    pub to: PlaceId,
    pub since: Tick,
}
persist_struct!(LineWaiter {
    who,
    at,
    line,
    dir,
    to,
    since
});

/// One ride of a journey: on at `from` at `on`, off at `to` at `off`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ride {
    pub line: u32,
    pub run: u32,
    pub from: PlaceId,
    pub on: Tick,
    pub to: PlaceId,
    pub off: Tick,
}
persist_struct!(Ride {
    line,
    run,
    from,
    on,
    to,
    off
});

/// One leg of a planned journey: on `line` going `dir`, from `board` to
/// `alight`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JLeg {
    pub line: u32,
    pub dir: u8,
    pub board: PlaceId,
    pub alight: PlaceId,
}
persist_struct!(JLeg {
    line,
    dir,
    board,
    alight
});

/// A journey under way: for the leg of the day `(gen, idx)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Journey {
    pub who: ResidentId,
    pub gen: u64,
    pub idx: u32,
    pub from: PlaceId,
    pub dest: PlaceId,
    pub purpose: Purpose,
    /// The rides still to make, from `legs[k]`.
    pub legs: Vec<JLeg>,
    pub k: u32,
    pub set_off: Tick,
    /// When they planned to get there, setting off.
    pub planned: Tick,
    pub rides: Vec<Ride>,
    pub left_behind: u32,
    /// The line stopped while they were on their way.
    pub disrupted: bool,
    /// They gave up the lines and walked the rest.
    pub walked: bool,
}
persist_struct!(Journey {
    who,
    gen,
    idx,
    from,
    dest,
    purpose,
    legs,
    k,
    set_off,
    planned,
    rides,
    left_behind,
    disrupted,
    walked
});

/// A finished journey (the panels and the checks).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JourneyDone {
    pub who: ResidentId,
    pub from: PlaceId,
    pub dest: PlaceId,
    pub set_off: Tick,
    pub planned: Tick,
    pub arrived: Tick,
    pub rides: Vec<Ride>,
    pub left_behind: u32,
    pub disrupted: bool,
    pub walked: bool,
}
persist_struct!(JourneyDone {
    who,
    from,
    dest,
    set_off,
    planned,
    arrived,
    rides,
    left_behind,
    disrupted,
    walked
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LineStats {
    pub runs: u64,
    /// Not run: the line was suspended, or to get back to time.
    pub cancelled: u64,
    pub recovered: u64,
    /// Left more than a minute after the timetable.
    pub late: u64,
    pub held: u64,
    pub boardings: u64,
    pub fares_p: i64,
    pub left_behind: u64,
    pub transfers: u64,
    pub journeys: u64,
    pub journeys_done: u64,
    /// Deciding again: kept waiting, went another way by line, walked,
    /// got off a held train or tram to walk.
    pub waited_on: u64,
    pub rerouted: u64,
    pub walked: u64,
    pub got_off: u64,
    pub stayed_on: u64,
}
persist_struct!(LineStats {
    runs,
    cancelled,
    recovered,
    late,
    held,
    boardings,
    fares_p,
    left_behind,
    transfers,
    journeys,
    journeys_done,
    waited_on,
    rerouted,
    walked,
    got_off,
    stayed_on
});

/// The lines, their trains and trams, and those using them (`lines` save
/// chunk).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lines {
    pub lines: Vec<Line>,
    pub vehicles: Vec<Vehicle>,
    pub runs: Vec<LineRun>,
    pub past: Vec<LineRun>,
    pub waiting: Vec<LineWaiter>,
    pub journeys: Vec<Journey>,
    pub done: Vec<JourneyDone>,
    pub stats: LineStats,
    pub next_run: u32,
}
persist_struct!(Lines {
    lines,
    vehicles,
    runs,
    past,
    waiting,
    journeys,
    done,
    stats,
    next_run
});

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.lines);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Lines, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.lines != Lines::default()
}

/// Legs of the day an adult may take a line for.
pub fn line_purpose(p: Purpose) -> bool {
    crate::rail::village_train_purpose(p)
}

fn ticks_for(len: i64, speed: i64) -> Tick {
    ((len + speed - 1) / speed.max(1)).max(0) as Tick
}

/// Seconds to walk `mm` (as walks are timed).
pub fn walk_ticks(mm: i64) -> Tick {
    ticks_for(mm, WALK_MM_PER_TICK)
}

// ------------------------------------------------------------ the layout

/// One line laid out: where its stops are, the way between them and the
/// timetable's shape.
#[derive(Clone, Debug, Default)]
pub struct LineGeom {
    /// Each stop's point on the line (platform, or the street beside the
    /// stop).
    pub pts: Vec<PosMm>,
    /// Section k (stop k to k + 1): its points, length and running time.
    pub secs: Vec<Vec<PosMm>>,
    pub sec_mm: Vec<i64>,
    pub sec_ticks: Vec<Tick>,
    /// For each direction, in calling order: (stop index, due in, due out)
    /// after leaving the first stop.
    pub calls: [Vec<(usize, Tick, Tick)>; 2],
    /// From leaving one end to reaching the other.
    pub run_ticks: Tick,
    pub length_mm: i64,
}

impl LineGeom {
    /// Calling order for a direction.
    pub fn order(&self, dir: u8) -> &[(usize, Tick, Tick)] {
        &self.calls[dir as usize & 1]
    }
    /// Where along section `k` the vehicle is, `num` of `den` of the way,
    /// going `dir`.
    pub fn along(&self, k: usize, dir: u8, num: i64, den: i64) -> PosMm {
        let pts = &self.secs[k];
        let len = self.sec_mm[k];
        if pts.len() < 2 || len == 0 || den == 0 {
            return pts.first().copied().unwrap_or(PosMm::new(0, 0, 0));
        }
        let mut d = len * num.clamp(0, den) / den;
        if dir == 1 {
            d = len - d;
        }
        for w in pts.windows(2) {
            let l = w[0].dist_mm(w[1]);
            if d <= l {
                return w[0].lerp(w[1], d, l.max(1));
            }
            d -= l;
        }
        *pts.last().unwrap()
    }
}

/// Every line laid out, the walks to and from their stops, and the
/// interchanges (cached until a line or the network changes).
#[derive(Clone, Debug, Default)]
pub struct LinesCache {
    pub geoms: Vec<LineGeom>,
    /// Walking distance from each stop's platform to every node.
    pub walk: BTreeMap<PlaceId, Arc<Vec<i64>>>,
    /// (line a, stop x, line b, stop y, walk): a change on foot.
    pub interchanges: Vec<(u32, PlaceId, u32, PlaceId, Tick)>,
    /// The line each stop is on.
    pub line_of: BTreeMap<PlaceId, u32>,
}

impl LinesCache {
    /// Seconds walking from stop `s` to node `n` (None: no way).
    pub fn walk_from(&self, s: PlaceId, n: NodeId) -> Option<Tick> {
        let d = *self.walk.get(&s)?.get(n.index())?;
        (d != i64::MAX).then(|| walk_ticks(d))
    }
}

/// Walking distances from `from` to every node, as routes go.
fn walk_dists(g: &Graph, from: NodeId) -> Vec<i64> {
    let n = g.nodes.len();
    let mut dist = vec![i64::MAX; n];
    let mut heap = BinaryHeap::new();
    dist[from.index()] = 0;
    heap.push(Reverse((0i64, from.0)));
    while let Some(Reverse((d, u))) = heap.pop() {
        if d > dist[u as usize] {
            continue;
        }
        for &eid in &g.adjacency[u as usize] {
            let e = &g.edges[eid.index()];
            if e.removed || !e.kind.allows(Mode::Walk) || !g.open_for(e, Mode::Walk) {
                continue;
            }
            let v = e.other(NodeId(u));
            let nd = d + e.length_mm;
            if nd < dist[v.index()] {
                dist[v.index()] = nd;
                heap.push(Reverse((nd, v.0)));
            }
        }
    }
    dist
}

/// Where a tram stop's path meets the street.
pub(crate) fn tram_point(g: &Graph, node: NodeId) -> Option<NodeId> {
    g.adjacency[node.index()]
        .iter()
        .map(|e| &g.edges[e.index()])
        .find(|e| !e.removed && e.kind == EdgeKind::Footpath)
        .map(|e| e.other(node))
        .filter(|s| {
            g.adjacency[s.index()]
                .iter()
                .any(|e| !g.edges[e.index()].removed && g.edges[e.index()].kind == EdgeKind::Street)
        })
}

/// The street way between two tram points (nodes in order).
pub(crate) fn tram_way(g: &Graph, a: NodeId, b: NodeId) -> Option<Vec<NodeId>> {
    g.route_through_closures(a, b, Mode::Car).map(|r| r.nodes)
}

pub(crate) fn plan_cross(p: PosMm, q: PosMm, r: PosMm, s: PosMm) -> bool {
    let c = |a: PosMm, b: PosMm, c: PosMm| -> i128 {
        (b.x - a.x) as i128 * (c.y - a.y) as i128 - (b.y - a.y) as i128 * (c.x - a.x) as i128
    };
    let (d1, d2, d3, d4) = (c(r, s, p), c(r, s, q), c(p, q, r), c(p, q, s));
    (d1 > 0) != (d2 > 0) && d1 != 0 && d2 != 0 && (d3 > 0) != (d4 > 0) && d3 != 0 && d4 != 0
}

impl World {
    pub fn lines_cache(&self) -> Arc<LinesCache> {
        self.lines_cache
            .get_or_init(|| Arc::new(self.compute_lines_cache()))
            .clone()
    }

    fn compute_lines_cache(&self) -> LinesCache {
        let mut c = LinesCache::default();
        for l in &self.lines.lines {
            c.geoms.push(self.line_geom(l).unwrap_or_default());
            for s in &l.stops {
                c.line_of.insert(*s, l.id);
                let n = self.place(*s).node;
                c.walk.insert(*s, Arc::new(walk_dists(&self.graph, n)));
            }
        }
        for a in &self.lines.lines {
            for b in &self.lines.lines {
                if a.id == b.id {
                    continue;
                }
                for x in &a.stops {
                    for y in &b.stops {
                        if let Some(t) = c.walk_from(*x, self.place(*y).node) {
                            if t <= INTERCHANGE_MAX {
                                c.interchanges.push((a.id, *x, b.id, *y, t));
                            }
                        }
                    }
                }
            }
        }
        c
    }

    /// Lay out a line: its stops' points, its sections and its timetable's
    /// shape. Err: why it cannot run.
    pub(crate) fn line_geom(&self, l: &Line) -> Result<LineGeom, String> {
        self.line_geom_on(&self.graph, l)
    }

    /// A line that a changed network (`net`) would leave with no way
    /// between two of its stops: refused before the change is made, so
    /// runs and riders out on it are never left without a way.
    pub(crate) fn line_broken_by(&self, net: &Graph) -> Option<String> {
        self.lines.lines.iter().find_map(|l| {
            self.line_geom_on(net, l).err().map(|e| {
                format!(
                    "the {} line's {}s would have no way: {e}",
                    l.name,
                    l.mode.vehicle()
                )
            })
        })
    }

    fn line_geom_on(&self, net: &Graph, l: &Line) -> Result<LineGeom, String> {
        let mut g = LineGeom::default();
        let mut tram_nodes = Vec::new();
        for s in &l.stops {
            let n = self.place(*s).node;
            match l.mode {
                LineMode::Metro => g.pts.push(net.node(n).pos),
                LineMode::Tram => {
                    let t = tram_point(net, n)
                        .ok_or_else(|| format!("{} is not beside a street", self.place(*s).name))?;
                    tram_nodes.push(t);
                    g.pts.push(net.node(t).pos);
                }
            }
        }
        for k in 0..l.stops.len().saturating_sub(1) {
            let pts = match l.mode {
                LineMode::Metro => vec![g.pts[k], g.pts[k + 1]],
                LineMode::Tram => tram_way(net, tram_nodes[k], tram_nodes[k + 1])
                    .ok_or_else(|| {
                        format!(
                            "no street joins {} and {}",
                            self.place(l.stops[k]).name,
                            self.place(l.stops[k + 1]).name
                        )
                    })?
                    .iter()
                    .map(|n| net.node(*n).pos)
                    .collect(),
            };
            let mm: i64 = pts.windows(2).map(|w| w[0].dist_mm(w[1])).sum();
            g.sec_ticks
                .push(ticks_for(mm, l.mode.mm_per_tick()) + l.mode.section_loss());
            g.sec_mm.push(mm);
            g.secs.push(pts);
        }
        g.length_mm = g.sec_mm.iter().sum();
        let n = l.stops.len();
        let dwell = l.mode.dwell();
        for dir in 0..2u8 {
            let idx: Vec<usize> = if dir == 0 {
                (0..n).collect()
            } else {
                (0..n).rev().collect()
            };
            let mut v = Vec::new();
            let mut t = 0;
            for (c, &s) in idx.iter().enumerate() {
                if c > 0 {
                    let sec = if dir == 0 { s - 1 } else { s };
                    t += g.sec_ticks[sec];
                }
                let out = if c == 0 || c + 1 == n { t } else { t + dwell };
                v.push((s, t, out));
                t = out;
            }
            g.calls[dir as usize] = v;
        }
        g.run_ticks = g.calls[0].last().map(|c| c.1).unwrap_or(0);
        Ok(g)
    }

    pub fn lines_running(&self) -> bool {
        !self.lines.lines.is_empty()
    }

    pub fn line(&self, id: u32) -> &Line {
        &self.lines.lines[id as usize]
    }

    pub fn line_places(&self, id: u32) -> u32 {
        let l = self.line(id);
        if l.places_each > 0 {
            l.places_each
        } else {
            l.mode.places()
        }
    }

    /// Fixtures: places in each of a line's trains or trams (0: usual).
    pub fn set_line_places(&mut self, id: u32, places: u32) {
        if let Some(l) = self.lines.lines.get_mut(id as usize) {
            l.places_each = places;
        }
    }

    // ------------------------------------------------------------ building

    /// A line's shape, or why it cannot run: its stops not too close nor
    /// too far apart, and (metro) its tunnels not crossing another line's
    /// (`skip`: the line itself, when it is being changed).
    pub(crate) fn line_shape(&self, line: &Line, skip: Option<u32>) -> Result<LineGeom, String> {
        let geom = self.line_geom(line)?;
        let stops = &line.stops;
        let mode = line.mode;
        for (k, w) in geom.pts.windows(2).enumerate() {
            let d = PosMm::new(w[0].x, w[0].y, 0).dist_mm(PosMm::new(w[1].x, w[1].y, 0));
            if d < MIN_GAP_MM {
                return Err(format!(
                    "{} and {} are closer than {} m",
                    self.place(stops[k]).name,
                    self.place(stops[k + 1]).name,
                    MIN_GAP_MM / 1000
                ));
            }
            if geom.sec_mm[k] > MAX_GAP_MM {
                return Err(format!(
                    "{} and {} are more than {} km apart",
                    self.place(stops[k]).name,
                    self.place(stops[k + 1]).name,
                    MAX_GAP_MM / 1_000_000
                ));
            }
        }
        if mode == LineMode::Metro {
            let cache = self.lines_cache();
            for (other, og) in self.lines.lines.iter().zip(&cache.geoms) {
                if other.mode != LineMode::Metro || Some(other.id) == skip {
                    continue;
                }
                for p in geom.pts.windows(2) {
                    for q in og.pts.windows(2) {
                        if plan_cross(p[0], p[1], q[0], q[1]) {
                            return Err(format!(
                                "the tunnels would cross the {} line's: lines meet only by changing on foot",
                                other.name
                            ));
                        }
                    }
                }
            }
        }
        Ok(geom)
    }

    /// Why the metro station or tram stop at `p` cannot come down now
    /// (Section 99): a train or tram out on its line, someone's journey
    /// through it, or the line without it unable to run.
    pub(crate) fn line_stop_busy(&self, p: PlaceId, name: &str) -> Option<String> {
        let l = self.lines.lines.iter().find(|l| l.stops.contains(&p))?;
        if self
            .lines
            .runs
            .iter()
            .any(|r| r.line == l.id && r.phase != RunPhase::Done)
        {
            return Some(format!(
                "the {} line is running: wait until no {} is out on it",
                l.name,
                l.mode.vehicle()
            ));
        }
        let through = self
            .lines
            .journeys
            .iter()
            .filter(|j| {
                let r = self.resident(j.who);
                j.gen == r.plan_gen
                    && j.idx == r.plan_idx
                    && j.legs.iter().any(|x| x.board == p || x.alight == p)
            })
            .count();
        if through > 0 {
            return Some(format!(
                "{through} {} on a journey through {name}: wait until it is quiet",
                if through == 1 {
                    "person is"
                } else {
                    "people are"
                }
            ));
        }
        if l.stops.len() > 2 {
            let mut shorter = l.clone();
            shorter.stops.retain(|s| *s != p);
            if let Err(e) = self.line_shape(&shorter, Some(l.id)) {
                return Some(format!(
                    "without {name} the {} line could not run: {e}",
                    l.name
                ));
            }
        }
        None
    }

    /// The metro station or tram stop at `p` closes (Section 99): its line
    /// no longer calls there, or, with only one stop left, closes (its
    /// trains or trams stand idle; the stop left may join a new line).
    /// Everyone plans the rest of the day again. What happened, for the
    /// message.
    pub(crate) fn line_stop_closes(&mut self, p: PlaceId, name: &str) -> Vec<String> {
        let mut said = Vec::new();
        let Some(li) = self.lines.lines.iter().position(|l| l.stops.contains(&p)) else {
            return said;
        };
        let l = &mut self.lines.lines[li];
        if l.stops.len() > 2 {
            l.stops.retain(|s| *s != p);
            said.push(format!("the {} line no longer calls at {name}", l.name));
        } else {
            l.stops.clear();
            said.push(format!(
                "the {} line closes: it needs two {}",
                l.name,
                match l.mode {
                    LineMode::Metro => "stations",
                    LineMode::Tram => "stops",
                }
            ));
        }
        self.lines.waiting.retain(|w| w.at != p && w.to != p);
        self.lines_cache = Default::default();
        let mut hs: Vec<HouseholdId> = self
            .households
            .iter()
            .filter(|h| !h.members.is_empty())
            .map(|h| h.id)
            .collect();
        hs.sort();
        let t = self.tick;
        for h in hs {
            self.schedule(t, Event::Replan { household: h });
        }
        said
    }

    pub(crate) fn cmd_build_line(
        &mut self,
        mode: LineMode,
        name: &str,
        stops: &[PlaceId],
    ) -> Result<String, String> {
        if name.trim().is_empty() {
            return Err("a line needs a name".into());
        }
        if self.lines.lines.iter().any(|l| l.name == name) {
            return Err(format!("there is already a line called {name}"));
        }
        if stops.len() < 2 || stops.len() > MAX_STOPS {
            return Err(format!("a line has 2 to {MAX_STOPS} stops"));
        }
        let kind = mode.place_kind();
        for (i, s) in stops.iter().enumerate() {
            if s.index() >= self.places.len() || self.place(*s).kind != kind {
                return Err(format!(
                    "stop {} is not a {}",
                    i + 1,
                    match mode {
                        LineMode::Metro => "metro station",
                        LineMode::Tram => "tram stop",
                    }
                ));
            }
            if stops[..i].contains(s) {
                return Err(format!("{} is on the line twice", self.place(*s).name));
            }
            if let Some(l) = self.lines.lines.iter().find(|l| l.stops.contains(s)) {
                return Err(format!(
                    "{} already serves the {} line",
                    self.place(*s).name,
                    l.name
                ));
            }
        }
        let line = Line {
            id: self.lines.lines.len() as u32,
            name: name.to_string(),
            mode,
            stops: stops.to_vec(),
            suspended_from: 0,
            suspended_until: 0,
            places_each: 0,
        };
        let geom = self.line_shape(&line, None)?;
        // Enough trains or trams to keep the timetable, at each end.
        let per_end = (geom.run_ticks + LAYOVER).div_ceil(HEADWAY).max(1) as u32;
        let id = line.id;
        self.lines.lines.push(line);
        for end in 0..2u8 {
            for _ in 0..per_end {
                let vid = self.lines.vehicles.len() as u32;
                self.lines.vehicles.push(Vehicle {
                    id: vid,
                    line: id,
                    end,
                    ready: 0,
                    run: None,
                    runs: 0,
                    run_m: 0,
                });
            }
        }
        self.lines_cache = Default::default();
        let now = self.tick;
        for dir in 0..2u8 {
            if let Some(t) = self.line_departures_from(id, now).first().copied() {
                self.schedule(
                    t,
                    Event::LineLeave {
                        line: id,
                        dir,
                        leaves: t,
                    },
                );
            }
        }
        let names: Vec<String> = stops.iter().map(|s| self.place(*s).name.clone()).collect();
        Ok(format!(
            "the {} line ({}): {}, {:.1} km, {} {}s",
            name,
            mode.word(),
            names.join(", "),
            geom.length_mm as f64 / 1_000_000.0,
            2 * per_end,
            mode.vehicle()
        ))
    }

    pub(crate) fn cmd_suspend_line(&mut self, id: u32, minutes: u32) -> Result<String, String> {
        if id as usize >= self.lines.lines.len() {
            return Err("no such line".into());
        }
        if minutes > MAX_SUSPEND_MIN {
            return Err(format!(
                "a line can be stopped for at most {} hours",
                MAX_SUSPEND_MIN / 60
            ));
        }
        let now = self.tick;
        let name = self.line(id).name.clone();
        if minutes == 0 {
            if !self.line(id).suspended_at(now) {
                return Err(format!("the {name} line is running"));
            }
            self.lines.lines[id as usize].suspended_until = now;
            self.line_restart(id);
            return Ok(format!("the {name} line running again"));
        }
        let until = now + minutes as Tick * MIN;
        {
            let l = &mut self.lines.lines[id as usize];
            if !l.suspended_at(now) {
                l.suspended_from = now;
            }
            l.suspended_until = until;
        }
        self.schedule(
            until,
            Event::LineResume {
                line: id,
                at: until,
            },
        );
        self.log(format!(
            "the {name} line is suspended until {}",
            fmt_clock(until)
        ));
        // Those waiting decide what to do.
        let why = format!("the {name} line is suspended until {}", fmt_clock(until));
        let waiting: Vec<ResidentId> = self
            .lines
            .waiting
            .iter()
            .filter(|w| w.line == id)
            .map(|w| w.who)
            .collect();
        for who in waiting {
            self.line_mark_disrupted(who);
            self.line_rethink(who, &why);
        }
        Ok(format!(
            "the {name} line suspended for {} minutes, until {}",
            minutes,
            fmt_clock(until)
        ))
    }

    pub(crate) fn on_line_resume(&mut self, id: u32, at: Tick) {
        if self
            .lines
            .lines
            .get(id as usize)
            .is_none_or(|l| l.suspended_until != at)
        {
            return;
        }
        self.line_restart(id);
    }

    fn line_restart(&mut self, id: u32) {
        let name = self.line(id).name.clone();
        self.log(format!("the {name} line is running again"));
        let now = self.tick;
        let ids: Vec<u32> = self
            .lines
            .runs
            .iter()
            .filter(|r| r.line == id)
            .filter(|r| {
                r.phase == RunPhase::Held || (r.phase == RunPhase::Waiting && r.vehicle.is_some())
            })
            .map(|r| r.id)
            .collect();
        for r in ids {
            let t = match self.line_run(r).phase {
                RunPhase::Held => now,
                _ => {
                    let v = self.line_run(r).vehicle.unwrap();
                    self.lines.vehicles[v as usize]
                        .ready
                        .max(now)
                        .max(self.line_run(r).leaves)
                }
            };
            self.line_wake(r, t);
        }
    }

    // ------------------------------------------------------------ timetable

    /// The first stop's departures at or after `t`, for the rest of today
    /// and tomorrow.
    pub fn line_departures_from(&self, _id: u32, t: Tick) -> Vec<Tick> {
        let first = t / TICKS_PER_DAY + 1;
        let mut v = Vec::new();
        for day in first..first + 2 {
            let (a, b, h) = day_service(day);
            let mut d = a;
            while d <= b {
                let x = (day - 1) * TICKS_PER_DAY + d;
                if x >= t {
                    v.push(x);
                }
                d += h;
            }
        }
        v
    }

    /// The first departure from a line's first stop at or after `t`.
    fn next_leaves(&self, t: Tick) -> Option<Tick> {
        let day = t / TICKS_PER_DAY + 1;
        for day in day..day + 3 {
            let (a, b, h) = day_service(day);
            let base = (day - 1) * TICKS_PER_DAY;
            let lo = base + a;
            if t <= lo {
                return Some(lo);
            }
            let k = (t - lo).div_ceil(h);
            let x = lo + k * h;
            if x <= base + b {
                return Some(x);
            }
        }
        None
    }

    /// Will the run leaving the first stop at `leaves` run as timetabled
    /// (not cancelled or held by the line's suspension)?
    fn run_ok(&self, l: &Line, g: &LineGeom, leaves: Tick) -> bool {
        if l.suspended_until <= l.suspended_from {
            return true;
        }
        let (from, until) = (l.suspended_from, l.suspended_until);
        !(leaves < until && leaves + g.run_ticks > from)
    }

    /// The first run going `dir` due at its call `c` at or after `t`:
    /// (when it left its first stop, due at the call).
    fn next_call(
        &self,
        l: &Line,
        g: &LineGeom,
        dir: u8,
        c: usize,
        t: Tick,
    ) -> Option<(Tick, Tick)> {
        let off = g.order(dir)[c].1;
        let mut d = self.next_leaves(t.saturating_sub(off))?;
        for _ in 0..300 {
            if d + off >= t && self.run_ok(l, g, d) {
                return Some((d, d + off));
            }
            d = self.next_leaves(d + 1)?;
        }
        None
    }

    // ------------------------------------------------------------ planning

    /// The quickest journey by line from `a` to `b` setting off at `dep`
    /// (on the platform `early` before the first train is due), with at
    /// most one change; walking all the way is not compared.
    pub fn line_plan_from(&self, a: PlaceId, b: PlaceId, dep: Tick) -> Option<LinePlan> {
        if !self.lines_running() || a == b {
            return None;
        }
        let cache = self.lines_cache();
        let (an, bn) = (self.place(a).node, self.place(b).node);
        let mut best: Option<LinePlan> = None;
        let consider = |p: LinePlan, best: &mut Option<LinePlan>| {
            let better = match best {
                None => true,
                Some(x) => (p.arrive, p.legs.len()) < (x.arrive, x.legs.len()),
            };
            if better {
                *best = Some(p);
            }
        };
        for l in &self.lines.lines {
            let g = &cache.geoms[l.id as usize];
            if g.secs.is_empty() {
                continue;
            }
            for dir in 0..2u8 {
                let order = g.order(dir);
                for c in 0..order.len() {
                    let s = l.stops[order[c].0];
                    let Some(wa) = cache.walk_from(s, an) else {
                        continue;
                    };
                    if wa > ACCESS_MAX {
                        continue;
                    }
                    // On the platform by the time it is due (a tick before, at
                    // the end of the line, where it leaves as it comes in),
                    // and a minute before if there is time.
                    let early = if s == a { 0 } else { PLATFORM_EARLY };
                    let Some((d, due)) =
                        self.next_call(l, g, dir, c, dep + wa + Tick::from(c == 0))
                    else {
                        continue;
                    };
                    let set_off = dep.max(due.saturating_sub(wa + early));
                    for call in order.iter().skip(c + 1) {
                        let x = l.stops[call.0];
                        let off_at = d + call.1;
                        let leg = JLeg {
                            line: l.id,
                            dir,
                            board: s,
                            alight: x,
                        };
                        if let Some(wb) = cache.walk_from(x, bn) {
                            if wb <= ACCESS_MAX {
                                consider(
                                    LinePlan {
                                        legs: vec![leg.clone()],
                                        set_off,
                                        arrive: off_at + wb,
                                        boards: vec![due],
                                    },
                                    &mut best,
                                );
                            }
                        }
                        // One change, on foot.
                        for ic in cache
                            .interchanges
                            .iter()
                            .filter(|i| i.0 == l.id && i.1 == x)
                        {
                            let l2 = self.line(ic.2);
                            let g2 = &cache.geoms[l2.id as usize];
                            let at_y = off_at + ic.4;
                            for dir2 in 0..2u8 {
                                let o2 = g2.order(dir2);
                                let Some(c2) = o2.iter().position(|q| l2.stops[q.0] == ic.3) else {
                                    continue;
                                };
                                let Some((d2, due2)) =
                                    self.next_call(l2, g2, dir2, c2, at_y + Tick::from(c2 == 0))
                                else {
                                    continue;
                                };
                                for q in o2.iter().skip(c2 + 1) {
                                    let z = l2.stops[q.0];
                                    let Some(wb) = cache.walk_from(z, bn) else {
                                        continue;
                                    };
                                    if wb > ACCESS_MAX {
                                        continue;
                                    }
                                    consider(
                                        LinePlan {
                                            legs: vec![
                                                leg.clone(),
                                                JLeg {
                                                    line: l2.id,
                                                    dir: dir2,
                                                    board: ic.3,
                                                    alight: z,
                                                },
                                            ],
                                            set_off,
                                            arrive: d2 + q.1 + wb,
                                            boards: vec![due, due2],
                                        },
                                        &mut best,
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
        best
    }

    /// From `a` to `b` setting off at `dep`: a line, if it gets them there
    /// at least five minutes before walking would.
    pub fn town_line(&self, a: PlaceId, b: PlaceId, dep: Tick) -> Option<LinePlan> {
        if !self.lines_running() || self.is_region(a) || self.is_region(b) {
            return None;
        }
        let p = self.line_plan_from(a, b, dep)?;
        (p.arrive + LINE_MARGIN <= dep + self.walk_est(a, b)).then_some(p)
    }

    /// The latest journey by line from `a` to `b` that gets there by `by`,
    /// if it is at least five minutes quicker door to door than walking and
    /// gets there no more than half an hour early: (set off, arrive).
    pub fn town_line_by(&self, a: PlaceId, b: PlaceId, by: Tick) -> Option<(Tick, Tick)> {
        if !self.lines_running() || self.is_region(a) || self.is_region(b) {
            return None;
        }
        let walk = self.walk_est(a, b);
        let (mut lo, mut hi) = (by.saturating_sub(2 * HOUR), by);
        // The latest set-off whose journey arrives by `by`.
        let ok = |t: Tick| self.line_plan_from(a, b, t).filter(|p| p.arrive <= by);
        let mut found = ok(lo)?;
        while lo < hi {
            let mid = lo + (hi - lo).div_ceil(2);
            match ok(mid) {
                Some(p) => {
                    lo = mid;
                    found = p;
                }
                None => hi = mid - 1,
            }
        }
        let set = found.set_off;
        (found.arrive - set + LINE_MARGIN <= walk && found.arrive + LINE_EARLY_MAX >= by)
            .then_some((set, found.arrive))
    }

    /// Fares for a plan's rides.
    fn plan_fare(&self, legs: &[JLeg]) -> i64 {
        legs.iter().map(|l| self.line(l.line).mode.fare_p()).sum()
    }

    /// Does `rid`, setting off from `here` on `act` at `dep`, take a line?
    /// Adults on their own (no children, no dog) on a leg of their day,
    /// when it gets them there at least five minutes before walking would
    /// and they can pay.
    pub fn takes_town_line(
        &self,
        rid: ResidentId,
        here: PlaceId,
        act: &Activity,
        dep: Tick,
    ) -> Option<LinePlan> {
        if !self.lines_running()
            || !act.carry.is_empty()
            || !line_purpose(act.purpose)
            || !is_adult(self.resident(rid).age)
            || self.dog_with(rid).is_some()
        {
            return None;
        }
        let p = self.town_line(here, act.dest, dep)?;
        if self.finance.enabled {
            let h = self.resident(rid).household;
            if self.households[h.index()].cash_p < self.plan_fare(&p.legs) {
                return None;
            }
        }
        Some(p)
    }
}

/// A journey by line: the rides, when to set off, when they get there,
/// and when each train or tram is due where they get on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinePlan {
    pub legs: Vec<JLeg>,
    pub set_off: Tick,
    pub arrive: Tick,
    pub boards: Vec<Tick>,
}

/// Service hours and headway for a day: (first, last, every).
pub fn day_service(day: u64) -> (Tick, Tick, Tick) {
    if weekday(day) == 6 {
        (FIRST_SUNDAY, LAST_SUNDAY, SUNDAY_HEADWAY)
    } else {
        (FIRST, LAST, HEADWAY)
    }
}

// ------------------------------------------------------------ service

impl World {
    pub(crate) fn line_run(&self, id: u32) -> &LineRun {
        self.lines.runs.iter().find(|r| r.id == id).unwrap()
    }

    fn line_run_mut(&mut self, id: u32) -> &mut LineRun {
        self.lines.runs.iter_mut().find(|r| r.id == id).unwrap()
    }

    fn line_wake(&mut self, id: u32, t: Tick) {
        let r = self.line_run_mut(id);
        r.step += 1;
        let step = r.step;
        self.schedule(t, Event::LineStep { run: id, step });
    }

    fn keep_line_past(&mut self, run: LineRun) {
        self.lines.past.push(run);
        if self.lines.past.len() > PAST_KEPT {
            let extra = self.lines.past.len() - PAST_KEPT;
            self.lines.past.drain(..extra);
        }
    }

    /// A run is due to leave its first stop.
    pub(crate) fn on_line_leave(&mut self, id: u32, dir: u8, leaves: Tick) {
        if id as usize >= self.lines.lines.len() || leaves != self.tick {
            return;
        }
        if let Some(t) = self.line_departures_from(id, leaves + 1).first().copied() {
            self.schedule(
                t,
                Event::LineLeave {
                    line: id,
                    dir,
                    leaves: t,
                },
            );
        }
        let cache = self.lines_cache();
        let g = &cache.geoms[id as usize];
        if g.secs.is_empty() {
            return;
        }
        let l = self.line(id).clone();
        let calls: Vec<LineCall> = g
            .order(dir)
            .iter()
            .map(|c| LineCall {
                stop: l.stops[c.0],
                due: leaves + c.1,
                arrived: None,
                departed: None,
            })
            .collect();
        let rid = self.lines.next_run;
        self.lines.next_run += 1;
        let mut run = LineRun {
            id: rid,
            line: id,
            dir,
            leaves,
            vehicle: None,
            places: self.line_places(id),
            cancelled: String::new(),
            phase: RunPhase::Waiting,
            calls,
            next: 0,
            riders: vec![],
            step: 0,
            boarded: 0,
            left_behind: 0,
            peak: 0,
        };
        if l.suspended_at(leaves) {
            run.cancelled = format!("the {} line was suspended", l.name);
            run.phase = RunPhase::Done;
            self.lines.stats.cancelled += 1;
            self.keep_line_past(run);
            return;
        }
        self.lines.runs.push(run);
        self.line_assign(id, dir);
    }

    /// Give a train or tram ready at a line's end to the run waiting
    /// there: the latest one due by the time it is ready (any earlier one
    /// still waiting is cancelled, to get back to time), or the next due.
    fn line_assign(&mut self, id: u32, end: u8) {
        let now = self.tick;
        loop {
            let Some(v) = self
                .lines
                .vehicles
                .iter()
                .filter(|v| v.line == id && v.end == end && v.run.is_none())
                .min_by_key(|v| (v.ready, v.id))
                .map(|v| v.id)
            else {
                return;
            };
            let ready = self.lines.vehicles[v as usize].ready.max(now);
            let mut waiting: Vec<(Tick, u32)> = self
                .lines
                .runs
                .iter()
                .filter(|r| {
                    r.line == id
                        && r.dir == end
                        && r.phase == RunPhase::Waiting
                        && r.vehicle.is_none()
                })
                .map(|r| (r.leaves, r.id))
                .collect();
            if waiting.is_empty() {
                return;
            }
            waiting.sort();
            let pick = waiting
                .iter()
                .rev()
                .find(|x| x.0 <= ready)
                .copied()
                .unwrap_or(waiting[0]);
            for (leaves, r) in waiting.iter().filter(|x| x.0 < pick.0) {
                self.line_cancel_late(*r, *leaves, pick.0);
            }
            self.lines.vehicles[v as usize].run = Some(pick.1);
            self.line_run_mut(pick.1).vehicle = Some(v);
            if self.line(id).suspended_at(now) {
                continue;
            }
            let go = ready.max(pick.0);
            self.line_wake(pick.1, go);
        }
    }

    /// A run that never got a train or tram: the next one takes its
    /// passengers.
    fn line_cancel_late(&mut self, id: u32, leaves: Tick, next: Tick) {
        let Some(i) = self.lines.runs.iter().position(|r| r.id == id) else {
            return;
        };
        let mut r = self.lines.runs.remove(i);
        let l = self.line(r.line).clone();
        r.cancelled = format!(
            "no {} to run it: the {} goes instead",
            l.mode.vehicle(),
            fmt_clock(next)
        );
        r.phase = RunPhase::Done;
        self.lines.stats.cancelled += 1;
        self.lines.stats.recovered += 1;
        self.log(format!(
            "the {} {} on the {} line was cancelled to get back to time",
            fmt_clock(leaves),
            l.mode.vehicle(),
            l.name
        ));
        self.keep_line_past(r);
    }

    pub(crate) fn on_line_step(&mut self, id: u32, step: u64) {
        let Some(r) = self.lines.runs.iter().find(|r| r.id == id) else {
            return;
        };
        if r.step != step {
            return;
        }
        let now = self.tick;
        let k = r.next as usize;
        let line = r.line;
        let suspended = self.line(line).suspended_at(now);
        match r.phase {
            RunPhase::Waiting => {
                if suspended {
                    return;
                }
                // Away from the first stop.
                if now > r.leaves + MIN {
                    self.lines.stats.late += 1;
                }
                self.lines.stats.runs += 1;
                {
                    let r = self.line_run_mut(id);
                    r.calls[0].arrived = Some(now);
                    r.phase = RunPhase::AtStop;
                }
                self.line_board_at(id, 0);
                self.line_depart_stop(id);
            }
            RunPhase::Running => {
                let last = k + 1 == r.calls.len();
                let stop = r.calls[k].stop;
                {
                    let r = self.line_run_mut(id);
                    r.calls[k].arrived = Some(now);
                    r.phase = RunPhase::AtStop;
                }
                self.line_alight(id, stop);
                if last {
                    self.line_run_end(id);
                    return;
                }
                if suspended {
                    self.line_hold(id);
                    return;
                }
                self.line_board_at(id, k);
                let dwell = self.line(line).mode.dwell();
                self.line_wake(id, now + dwell);
            }
            RunPhase::AtStop | RunPhase::Held => {
                if suspended {
                    if r.phase == RunPhase::AtStop {
                        self.line_hold(id);
                    }
                    return;
                }
                // Anyone who reached the platform while it stood there.
                self.line_board_at(id, k);
                self.line_depart_stop(id);
            }
            RunPhase::Done => {}
        }
    }

    /// Doors shut: off to the next stop.
    fn line_depart_stop(&mut self, id: u32) {
        let now = self.tick;
        let cache = self.lines_cache();
        let (line, dir, k) = {
            let r = self.line_run_mut(id);
            let k = r.next as usize;
            r.calls[k].departed = Some(now);
            r.next += 1;
            r.phase = RunPhase::Running;
            (r.line, r.dir, k)
        };
        let g = &cache.geoms[line as usize];
        let s = g.order(dir)[k].0;
        let sec = if dir == 0 { s } else { s - 1 };
        self.line_wake(id, now + g.sec_ticks[sec]);
    }

    /// The line is suspended: the run stands here with the doors open, and
    /// those aboard decide whether to stay on.
    fn line_hold(&mut self, id: u32) {
        {
            let r = self.line_run_mut(id);
            r.phase = RunPhase::Held;
        }
        self.lines.stats.held += 1;
        let r = self.line_run(id);
        let stop = r.calls[r.next as usize].stop;
        let riders: Vec<ResidentId> = r.riders.iter().map(|x| x.who).collect();
        for who in riders {
            self.line_mark_disrupted(who);
            self.line_rider_rethink(id, who, stop);
        }
    }

    /// The end of the line: everyone gets off, and the train or tram waits
    /// for its next run back.
    fn line_run_end(&mut self, id: u32) {
        let Some(i) = self.lines.runs.iter().position(|r| r.id == id) else {
            return;
        };
        let mut r = self.lines.runs.remove(i);
        r.phase = RunPhase::Done;
        let now = self.tick;
        let cache = self.lines_cache();
        let len_m = cache.geoms[r.line as usize].length_mm / 1000;
        let end = if r.dir == 0 { 1 } else { 0 };
        if let Some(v) = r.vehicle {
            let v = &mut self.lines.vehicles[v as usize];
            v.run = None;
            v.end = end;
            v.ready = now + LAYOVER;
            v.runs += 1;
            v.run_m += len_m;
        }
        let stop = r.calls.last().map(|c| c.stop);
        let riders = std::mem::take(&mut r.riders);
        let line = r.line;
        self.keep_line_past(r);
        if let Some(stop) = stop {
            for x in &riders {
                self.residents[x.who.index()].state = ResState::At(stop);
                self.part_touch(x.who);
            }
            for x in &riders {
                self.after_line(x.who, stop);
            }
        }
        self.line_assign(line, end);
    }

    /// Riders for `stop` get off and go on.
    fn line_alight(&mut self, id: u32, stop: PlaceId) {
        let now = self.tick;
        let line = self.line_run(id).line;
        let (off, stay): (Vec<LineRider>, Vec<LineRider>) =
            std::mem::take(&mut self.line_run_mut(id).riders)
                .into_iter()
                .partition(|x| x.to == stop);
        self.line_run_mut(id).riders = stay;
        for x in &off {
            self.residents[x.who.index()].state = ResState::At(stop);
            self.part_touch(x.who);
            if let Some(j) = self.lines.journeys.iter_mut().find(|j| j.who == x.who) {
                j.rides.push(Ride {
                    line,
                    run: id,
                    from: x.from,
                    on: x.boarded,
                    to: stop,
                    off: now,
                });
                j.k += 1;
            }
        }
        for x in &off {
            self.after_line(x.who, stop);
        }
    }

    /// Board those waiting at call `k` for this line and direction, in the
    /// order they came, while there is room.
    fn line_board_at(&mut self, id: u32, k: usize) {
        let r = self.line_run(id);
        let (line, dir, stop) = (r.line, r.dir, r.calls[k].stop);
        let queue: Vec<LineWaiter> = self
            .lines
            .waiting
            .iter()
            .filter(|w| w.at == stop && w.line == line && w.dir == dir)
            .cloned()
            .collect();
        let mut left = Vec::new();
        for w in queue {
            if self.resident(w.who).state != ResState::At(w.at) {
                self.lines.waiting.retain(|x| x.who != w.who);
                continue;
            }
            if !self.line_board(id, &w) {
                left.push(w.who);
            }
        }
        if left.is_empty() {
            return;
        }
        let (when, word) = {
            let r = self.line_run(id);
            (fmt_clock(r.calls[k].due), self.line(r.line).mode.vehicle())
        };
        for who in left {
            if self.lines.waiting.iter().any(|w| w.who == who) {
                self.lines.stats.left_behind += 1;
                self.line_run_mut(id).left_behind += 1;
                if let Some(j) = self.lines.journeys.iter_mut().find(|j| j.who == who) {
                    j.left_behind += 1;
                }
                self.line_rethink(who, &format!("the {when} {word} was full"));
            }
        }
    }

    /// `w` gets on, if there is room and they can pay. False: left on the
    /// platform.
    fn line_board(&mut self, id: u32, w: &LineWaiter) -> bool {
        let now = self.tick;
        let r = self.line_run(id);
        if r.riders.len() as u32 >= r.places {
            return false;
        }
        let mode = self.line(r.line).mode;
        let fare = mode.fare_p();
        let h = self.resident(w.who).household;
        if self.finance.enabled && self.households[h.index()].cash_p < fare {
            self.leave_line_queue(w.who);
            self.line_walk_instead(
                w.who,
                w.at,
                &format!("could not pay the {} fare", mode.word()),
            );
            return true;
        }
        self.lines.waiting.retain(|x| x.who != w.who);
        let purpose = self
            .lines
            .journeys
            .iter()
            .find(|j| j.who == w.who)
            .map(|j| j.purpose)
            .unwrap_or(Purpose::Home);
        let note = format!("on the {} to {}", mode.vehicle(), self.place(w.to).name);
        {
            let r = &mut self.residents[w.who.index()];
            r.trip_seq += 1;
            r.state = ResState::Line {
                run: id,
                to: w.to,
                since: now,
                purpose,
            };
            r.last_note = note;
        }
        self.part_touch(w.who);
        self.lines.stats.boardings += 1;
        {
            let r = self.line_run_mut(id);
            r.riders.push(LineRider {
                who: w.who,
                from: w.at,
                to: w.to,
                boarded: now,
            });
            r.boarded += 1;
            r.peak = r.peak.max(r.riders.len() as u32);
        }
        if self.finance.enabled && fare > 0 {
            let reason = match mode {
                LineMode::Metro => "metro fare",
                LineMode::Tram => "tram fare",
            };
            let paid =
                self.move_money(Account::Household(h), Account::External, fare, reason, None);
            self.lines.stats.fares_p += paid;
        }
        true
    }
}

// ------------------------------------------------------------ passengers

impl World {
    /// The journey `rid` is on, if it is still for the leg of the day they
    /// are on.
    fn live_journey(&self, rid: ResidentId) -> Option<&Journey> {
        let r = self.resident(rid);
        self.lines
            .journeys
            .iter()
            .find(|j| j.who == rid)
            .filter(|j| j.gen == r.plan_gen && j.idx == r.plan_idx)
    }

    fn drop_journey(&mut self, rid: ResidentId) {
        if !self.lines.journeys.is_empty() {
            self.lines.journeys.retain(|j| j.who != rid);
        }
    }

    fn line_mark_disrupted(&mut self, rid: ResidentId) {
        if let Some(j) = self.lines.journeys.iter_mut().find(|j| j.who == rid) {
            j.disrupted = true;
        }
    }

    pub(crate) fn leave_line_queue(&mut self, rid: ResidentId) {
        if !self.lines.waiting.is_empty() {
            self.lines.waiting.retain(|w| w.who != rid);
        }
    }

    /// Set off on `act` by line, as planned.
    pub(crate) fn line_depart(
        &mut self,
        rid: ResidentId,
        here: PlaceId,
        act: &Activity,
        plan: LinePlan,
    ) {
        let now = self.tick;
        let (gen, idx) = {
            let r = self.resident(rid);
            (r.plan_gen, r.plan_idx)
        };
        self.drop_journey(rid);
        self.lines.journeys.push(Journey {
            who: rid,
            gen,
            idx,
            from: here,
            dest: act.dest,
            purpose: act.purpose,
            legs: plan.legs,
            k: 0,
            set_off: now,
            planned: plan.arrive,
            rides: vec![],
            left_behind: 0,
            disrupted: false,
            walked: false,
        });
        self.lines.stats.journeys += 1;
        self.line_go_on(rid, here);
    }

    /// On with the journey from `here`: to the next platform, onto it, or
    /// on foot to where they are going.
    fn line_go_on(&mut self, rid: ResidentId, here: PlaceId) {
        let Some(j) = self.live_journey(rid).cloned() else {
            self.drop_journey(rid);
            return;
        };
        let (gen, idx) = (j.gen, j.idx);
        if let Some(leg) = j.legs.get(j.k as usize) {
            if leg.board == here {
                self.line_join(rid, here);
                return;
            }
            let mode = self.line(leg.line).mode;
            let stop = leg.board;
            if self.start_walk(rid, here, stop, j.purpose, &[]).is_err() {
                self.drop_journey(rid);
                self.residents[rid.index()].state = ResState::At(here);
                self.on_depart(rid, gen, idx);
                return;
            }
            let dest_name = self.place(j.dest).name.clone();
            let changing = j.k > 0;
            let note = if changing {
                format!(
                    "{} : changing to the {} at {}",
                    j.purpose.towards(&dest_name),
                    mode.word(),
                    self.place(stop).name
                )
                .replace(" : ", ": ")
            } else {
                format!(
                    "{} by {}: walking to {}",
                    j.purpose.towards(&dest_name),
                    mode.word(),
                    self.place(stop).name
                )
            };
            self.residents[rid.index()].last_note = note;
            return;
        }
        // Off the last train or tram: walk the rest.
        if self.start_walk(rid, here, j.dest, j.purpose, &[]).is_err() {
            self.drop_journey(rid);
            self.residents[rid.index()].state = ResState::At(here);
            self.on_depart(rid, gen, idx);
        }
    }

    /// `rid` reached `stop` on foot (the walk has ended). True if they wait
    /// there for a train or tram (their journey goes on from it).
    pub(crate) fn line_wait_here(&mut self, rid: ResidentId, stop: PlaceId) -> bool {
        let on = self
            .live_journey(rid)
            .is_some_and(|j| j.legs.get(j.k as usize).is_some_and(|l| l.board == stop));
        if !on {
            self.drop_journey(rid);
            return false;
        }
        self.residents[rid.index()].state = ResState::At(stop);
        self.part_touch(rid);
        self.line_join(rid, stop);
        true
    }

    /// `rid` reached `place` on foot: the end of a journey by line?
    pub(crate) fn line_reached(&mut self, rid: ResidentId, place: PlaceId) {
        let Some(i) = self
            .lines
            .journeys
            .iter()
            .position(|j| j.who == rid && j.dest == place)
        else {
            return;
        };
        let j = self.lines.journeys.remove(i);
        self.lines.stats.journeys_done += 1;
        self.lines.done.push(JourneyDone {
            who: rid,
            from: j.from,
            dest: j.dest,
            set_off: j.set_off,
            planned: j.planned,
            arrived: self.tick,
            rides: j.rides,
            left_behind: j.left_behind,
            disrupted: j.disrupted,
            walked: j.walked,
        });
        if self.lines.done.len() > DONE_KEPT {
            let extra = self.lines.done.len() - DONE_KEPT;
            self.lines.done.drain(..extra);
        }
    }

    /// Onto the platform to wait.
    fn line_join(&mut self, rid: ResidentId, stop: PlaceId) {
        let Some(j) = self.live_journey(rid).cloned() else {
            return;
        };
        let Some(leg) = j.legs.get(j.k as usize).cloned() else {
            return;
        };
        let now = self.tick;
        self.clock_off(rid, stop);
        self.leave_queue(rid);
        self.lines.waiting.push(LineWaiter {
            who: rid,
            at: stop,
            line: leg.line,
            dir: leg.dir,
            to: leg.alight,
            since: now,
        });
        let note = self.next_line_note(rid);
        self.residents[rid.index()].last_note = note;
        self.schedule(
            now + LINE_WAIT_MAX,
            Event::LineWait {
                resident: rid,
                since: now,
            },
        );
        if self.line(leg.line).suspended_at(now) {
            let until = self.line(leg.line).suspended_until;
            let why = format!(
                "the {} line is suspended until {}",
                self.line(leg.line).name,
                fmt_clock(until)
            );
            self.line_mark_disrupted(rid);
            self.line_rethink(rid, &why);
        }
    }

    /// "waiting for the 07:42 metro to Westworks".
    fn next_line_note(&self, rid: ResidentId) -> String {
        let Some(w) = self.lines.waiting.iter().find(|w| w.who == rid) else {
            return String::new();
        };
        let l = self.line(w.line);
        let cache = self.lines_cache();
        let g = &cache.geoms[w.line as usize];
        let c = g.order(w.dir).iter().position(|q| l.stops[q.0] == w.at);
        let to = self.place(w.to).name.clone();
        match c.and_then(|c| self.next_call(l, g, w.dir, c, self.tick)) {
            Some((_, due)) => format!(
                "waiting for the {} {} to {to}",
                fmt_clock(due),
                l.mode.word()
            ),
            None => format!("waiting for a {} to {to}", l.mode.word()),
        }
    }

    pub(crate) fn on_line_wait(&mut self, rid: ResidentId, since: Tick) {
        let Some(w) = self
            .lines
            .waiting
            .iter()
            .find(|w| w.who == rid && w.since == since)
        else {
            return;
        };
        let word = self.line(w.line).mode.vehicle();
        self.line_rethink(rid, &format!("no {word} came"));
    }

    /// Off a train or tram at `stop`: on with the journey, or (if their day
    /// changed meanwhile) with the day.
    fn after_line(&mut self, rid: ResidentId, stop: PlaceId) {
        if self.live_journey(rid).is_some() {
            let changing = self
                .live_journey(rid)
                .is_some_and(|j| (j.k as usize) < j.legs.len());
            if changing {
                self.lines.stats.transfers += 1;
            }
            self.line_go_on(rid, stop);
            return;
        }
        self.drop_journey(rid);
        let r = self.resident(rid);
        let (gen, idx) = (r.plan_gen, r.plan_idx);
        match r.plan.get(idx as usize) {
            Some(a) if a.dest == stop => {
                let (purpose, depart) = (a.purpose, a.depart_at);
                let seq = r.trip_seq;
                self.arrived(rid, stop, purpose, depart, seq);
            }
            Some(_) => self.on_depart(rid, gen, idx),
            None => {}
        }
    }

    /// The train or tram they waited for went without them (full), or the
    /// line stopped, or none came: from where they stand, wait on, another
    /// way by line, or walk, whichever gets them there first.
    fn line_rethink(&mut self, rid: ResidentId, why: &str) {
        let Some(w) = self.lines.waiting.iter().find(|w| w.who == rid).cloned() else {
            return;
        };
        let Some(j) = self.live_journey(rid).cloned() else {
            self.leave_line_queue(rid);
            self.drop_journey(rid);
            return;
        };
        let now = self.tick;
        let here = w.at;
        let cache = self.lines_cache();
        let walk = cache
            .walk_from(here, self.place(j.dest).node)
            .map(|t| now + t);
        let mut plan = self.line_plan_from(here, j.dest, now + 1);
        // They can see the queue: with more ahead of them than a train or
        // tram has places, they expect to wait for a later one.
        let ahead = self
            .lines
            .waiting
            .iter()
            .take_while(|x| x.who != rid)
            .filter(|x| x.at == here && x.line == w.line && x.dir == w.dir)
            .count() as Tick;
        let skip = ahead / Tick::from(self.line_places(w.line).max(1));
        let same_line = |p: &LinePlan| {
            p.legs
                .first()
                .is_some_and(|l| l.board == here && l.line == w.line && l.dir == w.dir)
        };
        if skip > 0 && plan.as_ref().is_some_and(same_line) {
            let every = day_service(now / TICKS_PER_DAY + 1).2;
            plan = self.line_plan_from(here, j.dest, now + 1 + skip * every);
        }
        match (plan, walk) {
            (Some(p), wk) if wk.is_none_or(|t| p.arrive < t) => {
                let same = p.legs.first().is_some_and(|l| l.board == here);
                if same {
                    self.lines.stats.waited_on += 1;
                } else {
                    self.lines.stats.rerouted += 1;
                }
                if let Some(x) = self.lines.journeys.iter_mut().find(|x| x.who == rid) {
                    x.legs = p.legs;
                    x.k = 0;
                }
                if same {
                    // Still on this platform: their place in the queue
                    // stands, for the train or tram they now wait for.
                    let leg = self.live_journey(rid).unwrap().legs[0].clone();
                    if let Some(x) = self.lines.waiting.iter_mut().find(|x| x.who == rid) {
                        x.line = leg.line;
                        x.dir = leg.dir;
                        x.to = leg.alight;
                    }
                    let next = self.next_line_note(rid);
                    let note = format!("{why}: {next}");
                    let r = &mut self.residents[rid.index()];
                    r.exception(now, note.clone());
                    r.last_note = note;
                } else {
                    self.leave_line_queue(rid);
                    let note = format!("{why}: going another way by line");
                    self.residents[rid.index()].exception(now, note);
                    self.line_go_on(rid, here);
                }
            }
            _ => {
                self.leave_line_queue(rid);
                self.line_walk_instead(rid, here, why);
            }
        }
    }

    /// Give up the lines for this leg: walk from `here`.
    fn line_walk_instead(&mut self, rid: ResidentId, here: PlaceId, why: &str) {
        let Some(j) = self.live_journey(rid).cloned() else {
            self.drop_journey(rid);
            return;
        };
        self.lines.stats.walked += 1;
        if let Some(x) = self.lines.journeys.iter_mut().find(|x| x.who == rid) {
            x.walked = true;
            x.k = x.legs.len() as u32;
        }
        let note = format!("{why}: walking to {} instead", self.place(j.dest).name);
        let now = self.tick;
        self.residents[rid.index()].exception(now, note.clone());
        self.line_go_on(rid, here);
        self.residents[rid.index()].last_note = note;
    }

    /// Aboard a train or tram held at `stop`: stay on until the line
    /// restarts, or get off and go another way, whichever is sooner.
    fn line_rider_rethink(&mut self, id: u32, rid: ResidentId, stop: PlaceId) {
        let Some(j) = self.live_journey(rid).cloned() else {
            return;
        };
        let Some(x) = self
            .line_run(id)
            .riders
            .iter()
            .find(|x| x.who == rid)
            .cloned()
        else {
            return;
        };
        let now = self.tick;
        let r = self.line_run(id);
        let l = self.line(r.line);
        let cache = self.lines_cache();
        let g = &cache.geoms[r.line as usize];
        let k = r.next as usize;
        let order = g.order(r.dir);
        let off_c = order.iter().position(|q| l.stops[q.0] == x.to);
        // Staying on: off where they meant to get off once it goes again,
        // then the rest as planned.
        let restart = l.suspended_until.max(now);
        let stay = off_c
            .map(|e| restart + (order[e].1 - order[k].2))
            .and_then(|t| {
                if (j.k as usize) + 1 < j.legs.len() {
                    self.line_plan_from(x.to, j.dest, t).map(|p| p.arrive)
                } else {
                    cache
                        .walk_from(x.to, self.place(j.dest).node)
                        .map(|w| t + w)
                }
            });
        let walk = cache
            .walk_from(stop, self.place(j.dest).node)
            .map(|t| now + t);
        let other = self.line_plan_from(stop, j.dest, now + 1);
        let leave = match stay {
            None => true,
            Some(s) => walk.is_some_and(|w| w < s) || other.as_ref().is_some_and(|p| p.arrive < s),
        };
        let name = l.name.clone();
        if !leave {
            self.lines.stats.stayed_on += 1;
            let note = format!(
                "held at {}: the {name} line is suspended until {}; staying on",
                self.place(stop).name,
                fmt_clock(restart)
            );
            let r = &mut self.residents[rid.index()];
            r.exception(now, note.clone());
            r.last_note = note;
            return;
        }
        // Off here.
        self.lines.stats.got_off += 1;
        let line = self.line_run(id).line;
        self.line_run_mut(id).riders.retain(|y| y.who != rid);
        self.residents[rid.index()].state = ResState::At(stop);
        self.part_touch(rid);
        if let Some(jj) = self.lines.journeys.iter_mut().find(|jj| jj.who == rid) {
            jj.rides.push(Ride {
                line,
                run: id,
                from: x.from,
                on: x.boarded,
                to: stop,
                off: now,
            });
        }
        let why = format!(
            "held at {}: the {name} line is suspended",
            self.place(stop).name
        );
        let walk_first = match (&other, walk) {
            (Some(p), Some(w)) => w <= p.arrive,
            (None, _) => true,
            (Some(_), None) => false,
        };
        if walk_first {
            self.line_walk_instead(rid, stop, &why);
        } else {
            self.lines.stats.rerouted += 1;
            if let Some(jj) = self.lines.journeys.iter_mut().find(|jj| jj.who == rid) {
                jj.legs = other.unwrap().legs;
                jj.k = 0;
            }
            self.residents[rid.index()].exception(now, format!("{why}: going another way by line"));
            self.line_go_on(rid, stop);
        }
    }
}

// ------------------------------------------------------------ queries

impl World {
    /// Where a run's train or tram is at `t` (as late as it is running).
    pub fn line_run_pos_at(&self, id: u32, t: Tick) -> Option<PosMm> {
        let r = self.lines.runs.iter().find(|r| r.id == id)?;
        let cache = self.lines_cache();
        let g = cache.geoms.get(r.line as usize)?;
        let order = g.order(r.dir);
        let k = r.next as usize;
        if order.len() != r.calls.len() || g.secs.is_empty() {
            return None;
        }
        match r.phase {
            RunPhase::Waiting => g.pts.get(order[0].0).copied(),
            RunPhase::AtStop | RunPhase::Held => {
                g.pts.get(order[k.min(order.len() - 1)].0).copied()
            }
            RunPhase::Running => {
                let from = r.calls[k - 1].departed?;
                let s = order[k - 1].0;
                let sec = if r.dir == 0 { s } else { s - 1 };
                let total = g.sec_ticks[sec] as i64;
                let done = (t.saturating_sub(from) as i64).min(total);
                Some(g.along(sec, r.dir, done, total))
            }
            RunPhase::Done => None,
        }
    }

    /// Where someone aboard run `id` is.
    pub fn line_rider_pos_at(&self, id: u32, t: Tick) -> PosMm {
        self.line_run_pos_at(id, t).unwrap_or(PosMm::new(0, 0, 0))
    }

    /// When a rider gets off at `to`, as things stand.
    pub fn line_due(&self, id: u32, to: PlaceId) -> Tick {
        let Some(r) = self.lines.runs.iter().find(|r| r.id == id) else {
            return self.tick;
        };
        let late = match r.phase {
            RunPhase::Running | RunPhase::AtStop | RunPhase::Held => {
                let k = (r.next as usize).min(r.calls.len() - 1);
                r.calls[..=k]
                    .iter()
                    .rev()
                    .find_map(|c| c.arrived.map(|a| a.saturating_sub(c.due)))
                    .unwrap_or(0)
            }
            _ => 0,
        };
        r.calls
            .iter()
            .skip(r.next as usize)
            .find(|c| c.stop == to)
            .map(|c| c.due + late)
            .unwrap_or(self.tick)
            .max(self.tick)
    }

    /// "on the Westworks line metro to Westworks, due 07:51".
    pub fn line_ride_line(&self, id: u32, to: PlaceId) -> String {
        let Some(r) = self.lines.runs.iter().find(|r| r.id == id) else {
            return "on a train or tram".into();
        };
        let l = self.line(r.line);
        let held = if r.phase == RunPhase::Held {
            format!(
                " (held at {} until {})",
                self.place(r.calls[r.next as usize].stop).name,
                fmt_clock(l.suspended_until)
            )
        } else {
            String::new()
        };
        format!(
            "on the {} {} to {}, due {}{held}",
            l.name,
            l.mode.vehicle(),
            self.place(to).name,
            fmt_clock(self.line_due(id, to))
        )
    }

    /// A station's or stop's panel: its line, the next departures each
    /// way, who is waiting and where to change.
    pub fn line_stop_lines(&self, stop: PlaceId) -> Vec<String> {
        let mut v = Vec::new();
        let cache = self.lines_cache();
        let Some(&id) = cache.line_of.get(&stop) else {
            v.push("No line calls here yet".into());
            return v;
        };
        let l = self.line(id);
        let g = &cache.geoms[id as usize];
        let now = self.tick;
        v.push(format!("{} line ({})", l.name, l.mode.word()));
        if l.suspended_at(now) {
            v.push(format!("Suspended until {}", fmt_clock(l.suspended_until)));
        }
        for dir in 0..2u8 {
            let order = g.order(dir);
            let Some(c) = order.iter().position(|q| l.stops[q.0] == stop) else {
                continue;
            };
            if c + 1 == order.len() {
                continue;
            }
            let to = self.place(l.stops[order.last().unwrap().0]).name.clone();
            let mut t = now;
            let mut next = Vec::new();
            for _ in 0..3 {
                match self.next_call(l, g, dir, c, t) {
                    Some((_, due)) => {
                        next.push(fmt_clock(due));
                        t = due + 1;
                    }
                    None => break,
                }
            }
            if !next.is_empty() {
                v.push(format!("To {to}: {}", next.join(", ")));
            }
        }
        let n = self.lines.waiting.iter().filter(|w| w.at == stop).count();
        if n > 0 {
            v.push(format!("{n} waiting"));
        }
        for ic in cache.interchanges.iter().filter(|i| i.1 == stop) {
            v.push(format!(
                "Change for the {} line at {} ({} min walk)",
                self.line(ic.2).name,
                self.place(ic.3).name,
                ic.4.div_ceil(MIN)
            ));
        }
        v
    }

    /// The village panel: each line, its trains or trams and today's use.
    pub fn line_summary_lines(&self) -> Vec<String> {
        let mut v = Vec::new();
        for l in &self.lines.lines {
            let fleet = self
                .lines
                .vehicles
                .iter()
                .filter(|x| x.line == l.id)
                .count();
            let out = self
                .lines
                .runs
                .iter()
                .filter(|r| r.line == l.id && r.phase != RunPhase::Waiting)
                .count();
            if l.stops.is_empty() {
                v.push(format!("{} line ({}): closed", l.name, l.mode.word()));
                continue;
            }
            v.push(format!(
                "{} line ({}): {} stops, {} {}s, {} out now{}",
                l.name,
                l.mode.word(),
                l.stops.len(),
                fleet,
                l.mode.vehicle(),
                out,
                if l.suspended_at(self.tick) {
                    format!(", suspended until {}", fmt_clock(l.suspended_until))
                } else {
                    String::new()
                }
            ));
        }
        if !self.lines.lines.is_empty() {
            let s = &self.lines.stats;
            v.push(format!(
                "Lines: {} boardings, {} changes, {} journeys, fares £{}.{:02}",
                s.boardings,
                s.transfers,
                s.journeys_done,
                s.fares_p / 100,
                s.fares_p % 100
            ));
        }
        v
    }
}

// ------------------------------------------------------------ invariants

impl World {
    /// Riders, waiters, trains and trams in order: everyone aboard a run is
    /// on it (and only it), no run carries more than its places, everyone
    /// waiting is on their platform, and no train or tram is on two runs.
    pub fn lines_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        if self.lines.lines.is_empty() {
            return v;
        }
        let mut aboard: BTreeMap<ResidentId, u32> = BTreeMap::new();
        let mut used: BTreeMap<u32, u32> = BTreeMap::new();
        for r in &self.lines.runs {
            if r.riders.len() as u32 > r.places {
                v.push(format!(
                    "line run {} carries {} with {} places",
                    r.id,
                    r.riders.len(),
                    r.places
                ));
            }
            for x in &r.riders {
                if aboard.insert(x.who, r.id).is_some() {
                    v.push(format!("{} is aboard two runs", x.who));
                }
                match &self.resident(x.who).state {
                    ResState::Line { run, to, .. } if *run == r.id && *to == x.to => {}
                    s => v.push(format!(
                        "{} is aboard line run {} but is {:?}",
                        x.who, r.id, s
                    )),
                }
            }
            if let Some(veh) = r.vehicle {
                if let Some(o) = used.insert(veh, r.id) {
                    v.push(format!("vehicle {veh} is on runs {o} and {}", r.id));
                }
                if self.lines.vehicles[veh as usize].run != Some(r.id) {
                    v.push(format!(
                        "line run {} has vehicle {veh}, which is not on it",
                        r.id
                    ));
                }
            } else if r.phase != RunPhase::Waiting {
                v.push(format!("line run {} is out with no train or tram", r.id));
            }
        }
        for r in &self.residents {
            if let ResState::Line { run, .. } = r.state {
                if aboard.get(&r.id) != Some(&run) {
                    v.push(format!(
                        "{} is on line run {run} but not among its riders",
                        r.id
                    ));
                }
            }
        }
        let mut seen = std::collections::BTreeSet::new();
        for w in &self.lines.waiting {
            if !seen.insert(w.who) {
                v.push(format!("{} waits on two platforms", w.who));
            }
            if self.resident(w.who).state != ResState::At(w.at) {
                v.push(format!("{} waits at {} but is not there", w.who, w.at));
            }
        }
        let mut js = std::collections::BTreeSet::new();
        for j in &self.lines.journeys {
            if !js.insert(j.who) {
                v.push(format!("{} is on two journeys", j.who));
            }
        }
        v
    }
}
