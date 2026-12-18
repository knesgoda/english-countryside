//! The railway and its commuter trains (SYS-10 rail; T-06, Section 35).
//!
//! **The line.** A branch line leaves the main line to the towns at the
//! map's edge (the rail gateway, south of where the county road comes in)
//! and is built a section at a time from its end (`BuildRailway`). It
//! cannot cross a road, a path or a brook on the level: it goes over on a
//! bridge, or the road goes over it (level crossings are a later section).
//! It cannot run through a building or a field. In England new lines and
//! stations are paid for by the Department for Transport and built by
//! Network Rail (the Restoring Your Railway reopenings), so the parish
//! pays nothing for either (a design call; a council's share is a G2
//! balance question).
//!
//! **Stations** (`ec.station`, a 45 m platform with a shelter, entered from
//! a street like a bus stop) are served once the line passes within 12 m of
//! the platform. The train company starts running trains when the first
//! station is served.
//!
//! **The service.** An hourly train leaves the towns at ten past, 06:10 to
//! 21:10 Monday to Saturday and 09:10 to 18:10 on Sundays (a design call:
//! many branch lines run hourly, and this one is back in the towns before
//! the hour). It takes 15 minutes to reach the branch,
//! runs at 50 mph to each station in turn (a minute at each, four to change
//! ends at the last), comes back calling at each again, and returns to the
//! towns. Its two-car Class 150 has 124 seats (Northern's figure) and room
//! for 42 standing: the DfT counts standing room on trips of 20 minutes or
//! less, as 35% of the seats on commuter trains where it has no measure.
//! Trains are real records (units of one or two cars).
//!
//! **Disruption.** 3.5% of Great Britain's trains were cancelled in the
//! year to March 2026 (ORR); each departure here is cancelled at that rate,
//! known when it is due to leave the towns. A cancelled or short-formed
//! (one car) train can also be set by command (`DisruptTrain`).
//!
//! **Passengers.** The fare is £5.09 a journey, the regional operators'
//! average fare per journey in 2024-25 (ORR), held for 2026 by the fare
//! freeze; children 5 to 15 pay half, under-fives travel free. Villagers
//! with no car going to or from the towns take the bus or the train,
//! whichever gets them there first. Anyone going between places in the
//! villages on their own takes the train when it gets them there at least
//! five minutes sooner than walking. They walk to the station nearest
//! them, wait on the platform in the order they came (three minutes early)
//! and board while there is room, paying from the household purse. When a
//! train is cancelled or full, each person waiting decides again from
//! where they stand: the next train, the bus, or (within the villages)
//! walking, whichever gets them there first; going to the towns with no
//! way within 75 minutes of reaching the platform, they give up and go
//! home. Nobody is moved anywhere a train did not take them.

use crate::bus::{GIVE_UP_WAIT, TOWN_CATCH};
use crate::construction::{road_points, CLEARANCE_MM, RAMP_MM};
use crate::daily::weekday;
use crate::model::*;
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{fmt_clock, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, PosMm, SimRng, Tick};
use std::sync::Arc;

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;

// ------------------------------------------------------------ the line

/// Where the branch leaves the main line: this far from where the county
/// road comes in (south of it).
pub const RAIL_GATEWAY_DY_MM: i64 = -230_000;
/// A section of line, shortest and longest.
pub const MIN_SECTION_MM: i64 = 20_000;
pub const MAX_SECTION_MM: i64 = 1_000_000;
/// A station is on the line when the line passes this close to its platform.
pub const STATION_REACH_MM: i64 = 12_000;

// ------------------------------------------------------------ the service

/// 50 mph on the branch (a Class 150 can do 75 mph; branch lines are
/// slower).
pub const LINE_MM_PER_TICK: i64 = 22_352;
/// From the towns to the branch, each way, off the map.
pub const TOWNS_LEG: Tick = 15 * MIN;
pub const TOWNS_KM: i64 = 15;
/// At each station, and at the last to change ends.
pub const DWELL: Tick = MIN;
pub const TURNAROUND: Tick = 4 * MIN;
/// A Class 150 car: half of Northern's 124 seats, and standing room of 35%
/// of them (the DfT's estimate for commuter trains).
pub const SEATS_PER_CAR: u32 = 62;
pub const STANDING_PER_CAR: u32 = 21;
pub const CARS: u32 = 2;
/// About this long a car (for drawing).
pub const CAR_LEN_MM: i64 = 20_000;
/// The fare (regional operators' average per journey, ORR 2024-25; frozen
/// for 2026). Children 5 to 15 half; under-fives free.
pub const FARE_P: i64 = 509;
pub const CHILD_FARE_P: i64 = 254;
/// Departures from the towns: ten past the hour.
pub const FIRST_WEEKDAY: Tick = 6 * HOUR + 10 * MIN;
pub const LAST_WEEKDAY: Tick = 21 * HOUR + 10 * MIN;
pub const FIRST_SUNDAY: Tick = 9 * HOUR + 10 * MIN;
pub const LAST_SUNDAY: Tick = 18 * HOUR + 10 * MIN;
/// On the platform this long before the train is due.
pub const PLATFORM_EARLY: Tick = 3 * MIN;
/// Within the villages, the train must beat walking door to door by this
/// much, and (when they must be somewhere by a time) get them there no
/// more than `RAIL_EARLY_MAX` early.
pub const RAIL_MARGIN: Tick = 5 * MIN;
pub const RAIL_EARLY_MAX: Tick = 30 * MIN;
/// Trains cancelled, per thousand (ORR: 3.5% in Great Britain, April 2025
/// to March 2026).
pub const CANCEL_PER_MILLE: u64 = 35;
const LOOKAHEAD_DAYS: u64 = 3;
/// Finished runs kept for the panels.
const PAST_KEPT: usize = 64;

// ------------------------------------------------------------ records

/// One section of line, from the end of the one before (or the rail
/// gateway) to `b`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    pub a: PosMm,
    pub b: PosMm,
    pub bend: Option<PosMm>,
    /// On a bridge (ramps at each end).
    pub raised: bool,
}
persist_struct!(Section { a, b, bend, raised });

/// Which way the train is going at a call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Half {
    /// Out from the towns.
    Out,
    /// The last station, where it changes ends.
    End,
    /// Back towards the towns.
    In,
}
persist_unit_enum!(Half {
    Out = 0,
    End = 1,
    In = 2
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrainCall {
    pub station: PlaceId,
    pub half: Half,
    /// How far along the line the platform is.
    pub chain_mm: i64,
    pub due: Tick,
    pub arrived: Option<Tick>,
    pub departed: Option<Tick>,
}
persist_struct!(TrainCall {
    station,
    half,
    chain_mm,
    due,
    arrived,
    departed
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrainPhase {
    /// Between calls, on or off the map.
    Running,
    /// Standing at `calls[next]`.
    AtStation,
    /// Back in the towns, or cancelled.
    Done,
}
persist_unit_enum!(TrainPhase {
    Running = 0,
    AtStation = 1,
    Done = 2
});

/// Someone on board.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrainRider {
    pub who: ResidentId,
    /// A station, or the towns.
    pub to: PlaceId,
    pub from: PlaceId,
    pub boarded: Tick,
    /// The adult a child rides with.
    pub with: Option<ResidentId>,
}
persist_struct!(TrainRider {
    who,
    to,
    from,
    boarded,
    with
});

/// One timetabled train: out of the towns, along the branch and back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrainRun {
    pub id: u32,
    pub unit: Option<u32>,
    /// Timetabled departure from the towns.
    pub leaves: Tick,
    pub cars: u32,
    pub places: u32,
    /// Why it did not run (empty if it ran).
    pub cancelled: String,
    pub phase: TrainPhase,
    pub calls: Vec<TrainCall>,
    /// The call it is heading for or standing at.
    pub next: u32,
    pub riders: Vec<TrainRider>,
    pub step: u64,
    /// On the branch at the gateway, and leaving it again.
    pub at_line: Tick,
    pub off_line: Tick,
    pub back_due: Tick,
    pub boarded: u32,
    pub left_behind: u32,
    /// The most on board at once.
    pub peak: u32,
}
persist_struct!(TrainRun {
    id,
    unit,
    leaves,
    cars,
    places,
    cancelled,
    phase,
    calls,
    next,
    riders,
    step,
    at_line,
    off_line,
    back_due,
    boarded,
    left_behind,
    peak
});

impl TrainRun {
    pub fn ran(&self) -> bool {
        self.cancelled.is_empty()
    }
}

/// A train (a unit of one or two cars), owned by the train company.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    pub id: u32,
    pub cars: u32,
    /// The run it is out on.
    pub run: Option<u32>,
    pub runs: u64,
    pub km: i64,
}
persist_struct!(Unit {
    id,
    cars,
    run,
    runs,
    km
});

/// Someone waiting on a platform, or in the towns, for a train.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RailWaiter {
    pub who: ResidentId,
    /// The station they are at, or the towns.
    pub at: PlaceId,
    /// The station they are going to, or the towns.
    pub to: PlaceId,
    pub since: Tick,
    pub carry: Vec<ResidentId>,
}
persist_struct!(RailWaiter {
    who,
    at,
    to,
    since,
    carry
});

/// A disruption set by command, for the train leaving the towns at
/// `leaves`: cancelled, or one car instead of two.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Disruption {
    pub leaves: Tick,
    pub cancel: bool,
}
persist_struct!(Disruption { leaves, cancel });

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RailStats {
    pub runs: u64,
    pub cancelled: u64,
    pub short_formed: u64,
    pub boardings: u64,
    pub fares_p: i64,
    pub left_behind: u64,
    /// After a cancelled or full train: kept waiting, walked, took the bus,
    /// gave up.
    pub waited_on: u64,
    pub walked: u64,
    pub by_bus: u64,
    pub gave_up: u64,
    /// Journeys within the villages, and to or from the towns.
    pub village_trips: u64,
    pub town_trips: u64,
}
persist_struct!(RailStats {
    runs,
    cancelled,
    short_formed,
    boardings,
    fares_p,
    left_behind,
    waited_on,
    walked,
    by_bus,
    gave_up,
    village_trips,
    town_trips
});

/// The railway and its trains (`rail` save chunk).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rail {
    pub sections: Vec<Section>,
    /// The train company runs trains (a station has been served).
    pub running: bool,
    pub runs: Vec<TrainRun>,
    pub past: Vec<TrainRun>,
    pub units: Vec<Unit>,
    pub waiting: Vec<RailWaiter>,
    pub disrupt: Vec<Disruption>,
    /// Departures cancelled (announced), the last few days'.
    pub cancelled: Vec<Tick>,
    /// Who gave up getting to the towns today.
    pub off_work: Vec<(ResidentId, u64)>,
    pub stats: RailStats,
    pub next_run: u32,
    /// Places in a car (0: the usual, seats and standing). A stress setting
    /// for fixtures (`World::set_train_places`).
    pub places_per_car: u32,
}
persist_struct!(Rail {
    sections,
    running,
    runs,
    past,
    units,
    waiting,
    disrupt,
    cancelled,
    off_work,
    stats,
    next_run,
    places_per_car
});

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.rail);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Rail, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.rail != Rail::default()
}

/// The line laid out, its stations and the timetable's shape (cached until
/// the line or the network changes).
#[derive(Clone, Debug, Default)]
pub struct RailTimes {
    /// The line's points from the rail gateway, and how far along each is.
    pub pts: Vec<PosMm>,
    pub cum: Vec<i64>,
    /// Stations on the line in order from the gateway (station, chainage).
    pub stations: Vec<(PlaceId, i64)>,
    /// Calls in order: (station, half, chainage, time after leaving the
    /// towns).
    pub calls: Vec<(PlaceId, Half, i64, Tick)>,
    /// Leaving the branch, and back in the towns, after leaving the towns.
    pub off_line: Tick,
    pub back: Tick,
}

impl RailTimes {
    /// Where along the line a point is, and how far from it.
    pub fn locate(&self, p: PosMm) -> Option<(i64, i64)> {
        let mut best: Option<(i64, i64)> = None;
        for (k, w) in self.pts.windows(2).enumerate() {
            let (a, b) = (flat(w[0]), flat(w[1]));
            let (q, _, _) = crate::geo::closest_on_segment(flat(p), a, b);
            let d = q.dist_mm(flat(p));
            if best.is_none_or(|x| d < x.1) {
                best = Some((self.cum[k] + a.dist_mm(q), d));
            }
        }
        best
    }

    /// The point `chain` along the line.
    pub fn pos(&self, chain: i64) -> PosMm {
        if self.pts.is_empty() {
            return PosMm::new(0, 0, 0);
        }
        for (k, w) in self.pts.windows(2).enumerate() {
            let len = self.cum[k + 1] - self.cum[k];
            if chain <= self.cum[k + 1] && len > 0 {
                let d = (chain - self.cum[k]).max(0);
                return w[0].lerp(w[1], d, len);
            }
        }
        *self.pts.last().unwrap()
    }

    pub fn length(&self) -> i64 {
        self.cum.last().copied().unwrap_or(0)
    }

    /// The boarding and alighting calls for a trip from `from` to `to`
    /// (None: the towns), in the same direction.
    pub fn board_off(
        &self,
        from: Option<PlaceId>,
        to: Option<PlaceId>,
    ) -> Option<(Option<usize>, Option<usize>)> {
        match (from, to) {
            (None, Some(s)) => self
                .calls
                .iter()
                .position(|c| c.0 == s && c.1 != Half::In)
                .map(|j| (None, Some(j))),
            (Some(s), None) => self
                .calls
                .iter()
                .position(|c| c.0 == s && c.1 != Half::Out)
                .map(|i| (Some(i), None)),
            (Some(a), Some(b)) if a != b => {
                for (i, c) in self.calls.iter().enumerate() {
                    if c.0 != a {
                        continue;
                    }
                    for (j, d) in self.calls.iter().enumerate().skip(i + 1) {
                        if d.0 == b && same_way(c.1, d.1) {
                            return Some((Some(i), Some(j)));
                        }
                    }
                }
                None
            }
            _ => None,
        }
    }
}

/// Does the train company cancel the train leaving the towns at `leaves`
/// (3.5% of them, drawn for each departure)?
pub fn cancelled_by_company(seed: u64, leaves: Tick) -> bool {
    let mut rng = SimRng::stream(seed, "railcancel", leaves);
    rng.below(1000) < CANCEL_PER_MILLE
}

/// Legs of the day an adult may take the train for within the villages.
pub fn village_train_purpose(p: Purpose) -> bool {
    matches!(
        p,
        Purpose::Home
            | Purpose::Work
            | Purpose::Shopping
            | Purpose::Leisure
            | Purpose::Visit
            | Purpose::Appointment
            | Purpose::Funeral
            | Purpose::Event
    )
}

/// Can someone ride from a call on half `a` to a call on half `b` (later in
/// the run) without riding through the end of the line?
fn same_way(a: Half, b: Half) -> bool {
    matches!(
        (a, b),
        (Half::Out, Half::Out)
            | (Half::Out, Half::End)
            | (Half::End, Half::In)
            | (Half::In, Half::In)
    )
}

fn flat(p: PosMm) -> PosMm {
    PosMm::new(p.x, p.y, 0)
}

fn line_ticks(mm: i64) -> Tick {
    ((mm.abs() + LINE_MM_PER_TICK - 1) / LINE_MM_PER_TICK) as Tick
}

/// The height of the piece p-q where it is `num/den` of the way along.
fn z_along(p: PosMm, q: PosMm, num: i128, den: i128) -> i64 {
    if den == 0 {
        return p.z;
    }
    p.z + ((q.z - p.z) as i128 * num / den) as i64
}

/// Where the pieces p-q and r-s meet in plan, their ends included.
/// (`segment_crossing` leaves out the first piece's ends, so a section of
/// line ending exactly where a road bends, or a road ending exactly where
/// the line bends, was let across on the level.) Pieces on one line meet
/// where they overlap.
pub(crate) fn pieces_meet(p: PosMm, q: PosMm, r: PosMm, s: PosMm) -> Option<PosMm> {
    let cross = |ax: i128, ay: i128, bx: i128, by: i128| ax * by - ay * bx;
    let (rx, ry) = ((q.x - p.x) as i128, (q.y - p.y) as i128);
    let (sx, sy) = ((s.x - r.x) as i128, (s.y - r.y) as i128);
    let (wx, wy) = ((r.x - p.x) as i128, (r.y - p.y) as i128);
    let den = cross(rx, ry, sx, sy);
    if den != 0 {
        let (mut t, mut u, mut d) = (cross(wx, wy, sx, sy), cross(wx, wy, rx, ry), den);
        if d < 0 {
            (t, u, d) = (-t, -u, -d);
        }
        if t < 0 || t > d || u < 0 || u > d {
            return None;
        }
        return Some(PosMm::new(
            p.x + (rx * t / d) as i64,
            p.y + (ry * t / d) as i64,
            0,
        ));
    }
    // Parallel: they meet only on one line, where they overlap.
    if cross(wx, wy, rx, ry) != 0 || cross(wx, wy, sx, sy) != 0 {
        return None;
    }
    let on = |x: PosMm, a: PosMm, b: PosMm| {
        let (dx, dy) = ((b.x - a.x) as i128, (b.y - a.y) as i128);
        let len2 = dx * dx + dy * dy;
        if len2 == 0 {
            return x.x == a.x && x.y == a.y;
        }
        let dot = (x.x - a.x) as i128 * dx + (x.y - a.y) as i128 * dy;
        (0..=len2).contains(&dot)
    };
    [r, s]
        .into_iter()
        .find(|x| on(*x, p, q))
        .or_else(|| [p, q].into_iter().find(|x| on(*x, r, s)))
        .map(flat)
}

/// The height of the piece p-q at the point `x` on it (in plan).
fn z_at(p: PosMm, q: PosMm, x: PosMm) -> i64 {
    let (_, n, d) = crate::geo::closest_on_segment(x, flat(p), flat(q));
    z_along(p, q, n, d)
}

/// One end of a rail trip: the station and the walk to or from it (None: the towns).
type RailEnd = Option<(PlaceId, Tick)>;

impl World {
    // ------------------------------------------------------------ the line

    /// Where the branch leaves the main line, if the county road comes in.
    pub fn rail_gateway(&self) -> Option<PosMm> {
        if !self.transport.enabled {
            return None;
        }
        let gw = self.gateway_place()?;
        let p = self.graph.node(self.place(gw).node).pos;
        Some(PosMm::new(p.x, p.y + RAIL_GATEWAY_DY_MM, 0))
    }

    /// The end of the line, where the next section starts.
    pub fn line_end(&self) -> Option<PosMm> {
        match self.rail.sections.last() {
            Some(s) => Some(s.b),
            None => self.rail_gateway(),
        }
    }

    /// The line's points from the gateway (with bridge heights).
    pub fn line_points(&self) -> Vec<PosMm> {
        let mut pts: Vec<PosMm> = Vec::new();
        for s in &self.rail.sections {
            let p = road_points(s.a, s.b, s.bend, s.raised);
            let skip = usize::from(!pts.is_empty());
            pts.extend(p.into_iter().skip(skip));
        }
        pts
    }

    /// The timetable's shape (cached).
    pub fn rail_times(&self) -> Arc<RailTimes> {
        self.rail_times
            .get_or_init(|| Arc::new(self.compute_rail_times()))
            .clone()
    }

    fn compute_rail_times(&self) -> RailTimes {
        let pts = self.line_points();
        let mut cum = vec![0i64];
        for w in pts.windows(2) {
            cum.push(cum.last().unwrap() + flat(w[0]).dist_mm(flat(w[1])));
        }
        let mut t = RailTimes {
            pts,
            cum,
            ..RailTimes::default()
        };
        if t.pts.len() < 2 {
            return t;
        }
        let mut stations: Vec<(PlaceId, i64)> = Vec::new();
        for p in self.places.iter().filter(|p| p.kind == PlaceKind::Station) {
            let Some(c) = self.platform_centre(p.id) else {
                continue;
            };
            if let Some((chain, d)) = t.locate(c) {
                if d <= STATION_REACH_MM {
                    stations.push((p.id, chain));
                }
            }
        }
        stations.sort_by_key(|s| (s.1, s.0));
        let mut calls = Vec::new();
        let mut at = TOWNS_LEG;
        let mut prev = 0i64;
        let n = stations.len();
        for (k, (s, chain)) in stations.iter().enumerate() {
            at += line_ticks(chain - prev);
            let last = k + 1 == n;
            calls.push((*s, if last { Half::End } else { Half::Out }, *chain, at));
            at += if last { TURNAROUND } else { DWELL };
            prev = *chain;
        }
        for (s, chain) in stations.iter().rev().skip(1) {
            at += line_ticks(prev - chain);
            calls.push((*s, Half::In, *chain, at));
            at += DWELL;
            prev = *chain;
        }
        at += line_ticks(prev);
        t.off_line = at;
        t.back = at + TOWNS_LEG;
        t.stations = stations;
        t.calls = calls;
        t
    }

    /// The middle of a station's platform.
    fn platform_centre(&self, p: PlaceId) -> Option<PosMm> {
        let b = self.place(p).building;
        let f = self.graph.footprints.iter().find(|f| f.building == b)?;
        Some(PosMm::new(
            (f.min.x + f.max.x) / 2,
            (f.min.y + f.max.y) / 2,
            0,
        ))
    }

    /// Why a piece of new line p-q cannot be built, if it cannot.
    fn line_piece_blocked(&self, p: PosMm, q: PosMm, earlier: &[PosMm]) -> Option<String> {
        if let Some(why) = self
            .prop_near_line(p, q, crate::bodies::KERB_EDGE_MM)
            .or_else(|| self.annexe_near_line(p, q, crate::bodies::KERB_EDGE_MM))
        {
            return Some(why);
        }
        if let Some(f) = self
            .graph
            .footprints
            .iter()
            .find(|f| crate::geo::bbox_overlaps(p, q, f) && f.blocks_segment(p, q))
        {
            return Some(format!(
                "would run through {}",
                self.buildings[f.building.index()].name
            ));
        }
        if let Some(why) = self.field_in_way(p, q) {
            return Some(why);
        }
        if let Some(why) = self.castle_in_way(p, q, crate::geo::EdgeKind::Street) {
            return Some(why);
        }
        // Nor through a house's garden (Section 51).
        if let Some(why) = self.garden_in_way(p, q) {
            return Some(why);
        }
        for e in self.graph.edges.iter().filter(|e| !e.removed) {
            let (ea, eb) = (self.graph.node(e.a).pos, self.graph.node(e.b).pos);
            if let Some(why) = level_crossing(p, q, ea, eb) {
                let _ = why;
                return Some(format!(
                    "would cross {} on the level: take the railway over it on a bridge, or the road over the railway",
                    e.label
                ));
            }
        }
        for b in &self.water.brooks {
            for s in b.points.windows(2) {
                let hit =
                    pieces_meet(flat(p), flat(q), flat(s[0]), flat(s[1])).map(|x| z_at(p, q, x));
                if hit.is_some_and(|z| z <= 0) {
                    return Some(format!(
                        "would cross {} on the level: build that stretch as a bridge",
                        b.name
                    ));
                }
            }
        }
        for w in earlier.windows(2) {
            if crate::geo::segment_crossing(flat(p), flat(q), flat(w[0]), flat(w[1])).is_some() {
                return Some("would cross the railway itself".into());
            }
        }
        None
    }

    /// Why a road piece p-q (with heights) would cross the railway on the
    /// level, if it would.
    pub(crate) fn rail_in_way_of_road(&self, p: PosMm, q: PosMm) -> Option<String> {
        if self.rail.sections.is_empty() {
            return None;
        }
        let pts = self.line_points();
        for w in pts.windows(2) {
            if level_crossing(w[0], w[1], p, q).is_some() {
                return Some("would cross the railway on the level: build a bridge over it".into());
            }
        }
        None
    }

    /// Why a building with this footprint cannot stand here because of the
    /// railway, if it cannot.
    pub(crate) fn rail_under(&self, f: &crate::geo::Footprint) -> Option<String> {
        if self.rail.sections.is_empty() {
            return None;
        }
        let pts = self.line_points();
        pts.windows(2)
            .any(|w| crate::geo::bbox_overlaps(w[0], w[1], f) && f.blocks_segment(w[0], w[1]))
            .then(|| "would stand on the railway".to_string())
    }

    /// Why a field with these corners cannot be laid out because of the
    /// railway, if it cannot.
    pub(crate) fn rail_through_field(&self, corners: &[PosMm]) -> Option<String> {
        if self.rail.sections.is_empty() || corners.len() < 3 {
            return None;
        }
        let pts = self.line_points();
        let n = corners.len();
        for w in pts.windows(2) {
            let inside = crate::farm::inside(corners, flat(w[0]));
            let crosses = (0..n).any(|i| {
                crate::farm::segs_meet(flat(w[0]), flat(w[1]), corners[i], corners[(i + 1) % n])
            });
            if inside || crosses {
                return Some("the railway runs through it".into());
            }
        }
        None
    }

    /// Why a brook along these points cannot be added because of the
    /// railway, if it cannot (it must pass under a bridge).
    pub(crate) fn rail_across_brook(&self, points: &[PosMm]) -> Option<String> {
        if self.rail.sections.is_empty() {
            return None;
        }
        let pts = self.line_points();
        for w in pts.windows(2) {
            for s in points.windows(2) {
                let hit = pieces_meet(flat(w[0]), flat(w[1]), flat(s[0]), flat(s[1]))
                    .map(|x| z_at(w[0], w[1], x));
                if hit.is_some_and(|z| z <= 0) {
                    return Some("would cross the railway where it is on the level".into());
                }
            }
        }
        None
    }

    /// Where a new section to `to` would start, and its length, or why it
    /// cannot be built.
    fn plan_railway(
        &self,
        to: PosMm,
        bend: Option<PosMm>,
        raised: bool,
    ) -> Result<(PosMm, i64), String> {
        let Some(from) = self.line_end() else {
            return Err("no railway reaches the map here (no county road comes in)".into());
        };
        let to = PosMm::new(to.x, to.y, 0);
        let pts = road_points(from, to, bend, raised);
        let len: i64 = pts.windows(2).map(|w| flat(w[0]).dist_mm(flat(w[1]))).sum();
        if len < MIN_SECTION_MM {
            return Err(format!(
                "too short ({} m; at least {} m)",
                len / 1000,
                MIN_SECTION_MM / 1000
            ));
        }
        if len > MAX_SECTION_MM {
            return Err(format!(
                "too long ({} m; at most {} m a section)",
                len / 1000,
                MAX_SECTION_MM / 1000
            ));
        }
        if raised && len < 2 * RAMP_MM {
            return Err(format!(
                "a bridge needs at least {} m for its ramps",
                2 * RAMP_MM / 1000
            ));
        }
        let earlier = self.line_points();
        // The new section's own first piece meets the line at its end.
        let before: Vec<PosMm> = if earlier.len() >= 2 {
            earlier[..earlier.len() - 1].to_vec()
        } else {
            vec![]
        };
        for w in pts.windows(2) {
            if let Some(why) = self.line_piece_blocked(w[0], w[1], &before) {
                return Err(why);
            }
        }
        Ok((from, len))
    }

    /// What building the next section to `to` would do (the rail tool's
    /// preview).
    pub fn preview_railway(
        &self,
        to: PosMm,
        bend: Option<PosMm>,
        raised: bool,
    ) -> Result<String, String> {
        let (_, len) = self.plan_railway(to, bend, raised)?;
        Ok(format!(
            "would build {} m of railway{} (paid for by the Department for Transport)",
            len / 1000,
            if raised { " on a bridge" } else { "" }
        ))
    }

    pub(crate) fn cmd_build_railway(
        &mut self,
        to: PosMm,
        bend: Option<PosMm>,
        raised: bool,
    ) -> Result<String, String> {
        let (from, len) = self.plan_railway(to, bend, raised)?;
        let to = PosMm::new(to.x, to.y, 0);
        self.rail.sections.push(Section {
            a: from,
            b: to,
            bend,
            raised,
        });
        self.rail_times = Default::default();
        let served_before = self.rail.running;
        self.rail_network_changed();
        let times = self.rail_times();
        let mut msg = format!(
            "railway built: {} m{} (the line is now {} m from the main line)",
            len / 1000,
            if raised { " on a bridge" } else { "" },
            times.length() / 1000
        );
        if !served_before && self.rail.running {
            msg.push_str("; the train company starts running trains to the villages");
        }
        Ok(msg)
    }

    /// The line, a station or the roads changed: start the trains once a
    /// station is served.
    pub(crate) fn rail_network_changed(&mut self) {
        self.rail_times = Default::default();
        if self.rail.running || self.rail.sections.is_empty() {
            return;
        }
        if self.rail_times().stations.is_empty() {
            return;
        }
        self.rail.running = true;
        self.log("the train company starts running trains to the villages");
        let now = self.tick;
        self.schedule_train_leave(now);
    }

    pub(crate) fn cmd_disrupt_train(
        &mut self,
        leaves: Tick,
        cancel: bool,
    ) -> Result<String, String> {
        if !self.rail.running {
            return Err("no trains run yet".into());
        }
        if leaves <= self.tick {
            return Err("that train has already left".into());
        }
        if !self
            .rail_departures(leaves)
            .first()
            .is_some_and(|d| *d == leaves)
        {
            return Err(format!(
                "no train leaves the towns at {}",
                fmt_clock(leaves)
            ));
        }
        self.rail.disrupt.retain(|d| d.leaves != leaves);
        self.rail.disrupt.push(Disruption { leaves, cancel });
        self.rail.disrupt.sort_by_key(|d| d.leaves);
        Ok(if cancel {
            format!(
                "the {} train from the towns will be cancelled",
                fmt_clock(leaves)
            )
        } else {
            format!(
                "the {} train from the towns will run with one car instead of two",
                fmt_clock(leaves)
            )
        })
    }

    /// A stress setting for fixtures: places in each car.
    #[doc(hidden)]
    pub fn set_train_places(&mut self, per_car: u32) {
        self.rail.places_per_car = per_car;
    }

    fn places_per_car(&self) -> u32 {
        if self.rail.places_per_car > 0 {
            self.rail.places_per_car
        } else {
            SEATS_PER_CAR + STANDING_PER_CAR
        }
    }

    // ------------------------------------------------------------ timetable

    /// Departures from the towns at or after `t`, for the next few days
    /// (cancelled ones included).
    pub fn rail_departures(&self, t: Tick) -> Vec<Tick> {
        let first = t / TICKS_PER_DAY + 1;
        let mut v = Vec::new();
        for day in first..first + LOOKAHEAD_DAYS {
            let (a, b) = if weekday(day) == 6 {
                (FIRST_SUNDAY, LAST_SUNDAY)
            } else {
                (FIRST_WEEKDAY, LAST_WEEKDAY)
            };
            let mut d = a;
            while d <= b {
                let x = (day - 1) * TICKS_PER_DAY + d;
                if x >= t {
                    v.push(x);
                }
                d += HOUR;
            }
        }
        v
    }

    fn departure_cancelled(&self, leaves: Tick) -> bool {
        self.rail.cancelled.binary_search(&leaves).is_ok()
    }

    /// The station nearest `place` on foot that trains call at, and the
    /// planning estimate of the walk (none from the station itself).
    pub fn station_near(&self, place: PlaceId) -> Option<(PlaceId, Tick)> {
        if !self.rail.running {
            return None;
        }
        let times = self.rail_times();
        if times.stations.iter().any(|s| s.0 == place) {
            return Some((place, 0));
        }
        let reach = self.walk_reach(self.place(place).node);
        times
            .stations
            .iter()
            .filter(|s| reach[self.place(s.0).node.index()])
            .map(|s| (self.walk_est(place, s.0), s.0))
            .min()
            .map(|(t, s)| (s, t))
    }

    /// The stations a trip from `a` to `b` would use (None: the towns).
    fn rail_ends(&self, a: PlaceId, b: PlaceId) -> Option<(RailEnd, RailEnd)> {
        let from = if self.is_region(a) {
            None
        } else {
            Some(self.station_near(a)?)
        };
        let to = if self.is_region(b) {
            None
        } else {
            Some(self.station_near(b)?)
        };
        if from.is_none() && to.is_none() {
            return None;
        }
        if let (Some(x), Some(y)) = (from, to) {
            if x.0 == y.0 {
                return None;
            }
        }
        Some((from, to))
    }

    /// By train from `a` to `b` setting off no earlier than `dep`: when to
    /// set off, and when they get there (the timetable, skipping trains
    /// already cancelled).
    pub fn rail_trip(&self, a: PlaceId, b: PlaceId, dep: Tick) -> Option<(Tick, Tick)> {
        let (from, to) = self.rail_ends(a, b)?;
        let times = self.rail_times();
        let (i, j) = times.board_off(from.map(|x| x.0), to.map(|x| x.0))?;
        let walk_to = from.map(|x| x.1).unwrap_or(0);
        let walk_on = to.map(|x| x.1).unwrap_or(0);
        // On the platform already: no walk, no margin.
        let lead = match from {
            Some((s, _)) if s == a => 0,
            Some(_) => walk_to + PLATFORM_EARLY,
            None => TOWN_CATCH,
        };
        let off_i = i.map(|i| times.calls[i].3).unwrap_or(0);
        let arr_of = |leaves: Tick| match j {
            Some(j) => leaves + times.calls[j].3 + walk_on,
            None => leaves + times.back,
        };
        let earliest = (dep + lead).saturating_sub(off_i);
        let leaves = self
            .rail_departures(earliest)
            .into_iter()
            .find(|l| l + off_i >= dep + lead && !self.departure_cancelled(*l))?;
        let set = match from {
            Some(_) => leaves + off_i - lead,
            None => dep,
        };
        Some((set, arr_of(leaves)))
    }

    /// The latest train from `a` to `b` that gets there by `by`: when to
    /// set off, and when they get there.
    pub fn rail_trip_by(&self, a: PlaceId, b: PlaceId, by: Tick) -> Option<(Tick, Tick)> {
        let (from, to) = self.rail_ends(a, b)?;
        let times = self.rail_times();
        let (i, j) = times.board_off(from.map(|x| x.0), to.map(|x| x.0))?;
        let walk_to = from.map(|x| x.1).unwrap_or(0);
        let walk_on = to.map(|x| x.1).unwrap_or(0);
        let lead = match from {
            Some((s, _)) if s == a => 0,
            Some(_) => walk_to + PLATFORM_EARLY,
            None => TOWN_CATCH,
        };
        let off_i = i.map(|i| times.calls[i].3).unwrap_or(0);
        let arr_of = |leaves: Tick| match j {
            Some(j) => leaves + times.calls[j].3 + walk_on,
            None => leaves + times.back,
        };
        let deps = self.rail_departures(by.saturating_sub(LOOKAHEAD_DAYS * TICKS_PER_DAY / 2));
        let leaves = deps
            .into_iter()
            .rev()
            .find(|l| arr_of(*l) <= by && !self.departure_cancelled(*l) && l + off_i >= lead)?;
        Some(((leaves + off_i).saturating_sub(lead), arr_of(leaves)))
    }

    /// Within the villages: the train, if it gets there at least five
    /// minutes before walking would.
    pub fn village_train(&self, a: PlaceId, b: PlaceId, dep: Tick) -> Option<(Tick, Tick)> {
        if !self.rail.running || self.is_region(a) || self.is_region(b) {
            return None;
        }
        let (set, arr) = self.rail_trip(a, b, dep)?;
        (arr + RAIL_MARGIN <= dep + self.walk_est(a, b)).then_some((set, arr))
    }

    /// Within the villages, the latest train that gets there by `by`, if it
    /// is at least five minutes quicker door to door than walking and gets
    /// there no more than half an hour early.
    pub fn village_train_by(&self, a: PlaceId, b: PlaceId, by: Tick) -> Option<(Tick, Tick)> {
        if !self.rail.running || self.is_region(a) || self.is_region(b) {
            return None;
        }
        let (set, arr) = self.rail_trip_by(a, b, by)?;
        (arr - set + RAIL_MARGIN <= self.walk_est(a, b) && arr + RAIL_EARLY_MAX >= by)
            .then_some((set, arr))
    }

    /// Does `rid`, setting off from `here` on `act` at `dep`, take the train
    /// within the villages? Adults on their own (no children, no dog) on a
    /// leg of their day take it when it gets them there at least five
    /// minutes before walking would.
    pub(crate) fn takes_village_train(
        &self,
        rid: ResidentId,
        here: PlaceId,
        act: &Activity,
        dep: Tick,
    ) -> Option<(Tick, Tick)> {
        if !self.rail.running
            || !act.carry.is_empty()
            || !village_train_purpose(act.purpose)
            || !is_adult(self.resident(rid).age)
            || self.dog_with(rid).is_some()
        {
            return None;
        }
        self.village_train(here, act.dest, dep)
    }

    /// To or from the towns without a car: by bus or train, whichever gets
    /// there first (the bus on a tie).
    pub fn transit_trip(&self, a: PlaceId, b: PlaceId, dep: Tick) -> Option<(Tick, Tick)> {
        let bus = self.bus_only_trip(a, b, dep);
        let rail = self.rail_trip(a, b, dep);
        match (bus, rail) {
            (Some(x), Some(y)) => Some(if y.1 < x.1 { y } else { x }),
            (x, None) => x,
            (None, y) => y,
        }
    }

    /// The latest bus or train that gets there by `by` (the bus on a tie).
    pub fn transit_trip_by(&self, a: PlaceId, b: PlaceId, by: Tick) -> Option<(Tick, Tick)> {
        let bus = self.bus_only_trip_by(a, b, by);
        let rail = self.rail_trip_by(a, b, by);
        match (bus, rail) {
            (Some(x), Some(y)) => Some(if y.0 > x.0 { y } else { x }),
            (x, None) => x,
            (None, y) => y,
        }
    }

    /// Does the train get someone from `a` to `b` sooner than the bus?
    pub(crate) fn rail_beats_bus(&self, a: PlaceId, b: PlaceId, dep: Tick) -> bool {
        match (self.rail_trip(a, b, dep), self.bus_only_trip(a, b, dep)) {
            (Some(r), Some(x)) => r.1 < x.1,
            (Some(_), None) => true,
            (None, _) => !self.bus.enabled,
        }
    }

    /// Is there a bus stop or a station near home that the bus or a train
    /// calls at?
    pub fn transit_near(&self, home: PlaceId) -> bool {
        (self.bus.enabled && self.stop_near(home).is_some())
            || (self.rail.running && self.station_near(home).is_some())
    }

    /// As `transit_near`, over every way built: a stop or station cut off
    /// from home only for now (works, flood water, deep snow) still counts.
    pub fn transit_near_built(&self, home: PlaceId) -> bool {
        let reach = self.walk_reach_built(self.place(home).node);
        let near = |p: PlaceId| p == home || reach[self.place(p).node.index()];
        (self.bus.enabled && self.bus_times().stops.iter().any(|s| near(s.0)))
            || (self.rail.running && self.rail_times().stations.iter().any(|s| near(s.0)))
    }

    /// Is a station the trains call at within walking reach of `place`
    /// over every way built (cut off only for now still counts)?
    fn station_near_built(&self, place: PlaceId) -> bool {
        if !self.rail.running {
            return false;
        }
        let reach = self.walk_reach_built(self.place(place).node);
        self.rail_times()
            .stations
            .iter()
            .any(|s| s.0 == place || reach[self.place(s.0).node.index()])
    }

    /// Why the walk from the nearest station to `place` is shut for now
    /// (the nearest as the crow flies of those reached over ways built:
    /// Section 65 review, not the first in the timetable).
    fn station_cut_reason(&mut self, place: PlaceId) -> String {
        let times = self.rail_times();
        let to = self.place(place).node;
        let reach = self.walk_reach_built(to);
        let at = self.graph.node(to).pos;
        let mut near: Vec<PlaceId> = times
            .stations
            .iter()
            .map(|s| s.0)
            .filter(|s| reach[self.place(*s).node.index()])
            .collect();
        near.sort_by_key(|s| (self.graph.node(self.place(*s).node).pos.dist_mm(at), *s));
        for s in near {
            if let Err(crate::geo::RouteFail::Closed { closed_edges }) =
                self.graph
                    .route(self.place(s).node, to, crate::geo::Mode::Walk)
            {
                return self
                    .flooded_reason(&closed_edges, crate::geo::Mode::Walk)
                    .unwrap_or_else(|| self.closed_reason(&closed_edges));
            }
        }
        "the way from the station is closed".into()
    }

    /// Can someone living at `home` with `cash` get to the towns by bus or
    /// train, with a week of fares in hand?
    pub(crate) fn transit_with_fares(&self, home: PlaceId, cash: i64) -> bool {
        (self.bus.enabled && cash >= 10 * self.bus.fare_p && self.stop_near(home).is_some())
            || (self.rail.running && cash >= 10 * FARE_P && self.station_near(home).is_some())
    }

    /// Did `rid` give up getting to the towns by train today?
    pub fn rail_off_work(&self, rid: ResidentId, day: u64) -> bool {
        self.rail.off_work.iter().any(|x| x.0 == rid && x.1 == day)
    }

    // ------------------------------------------------------------ service

    fn schedule_train_leave(&mut self, after: Tick) {
        if let Some(t) = self.rail_departures(after).first().copied() {
            self.schedule(t, Event::TrainLeave { leaves: t });
        }
    }

    /// A train is due to leave the towns.
    pub(crate) fn on_train_leave(&mut self, leaves: Tick) {
        if !self.rail.running || leaves != self.tick {
            return;
        }
        self.schedule_train_leave(leaves + 1);
        // Forget old cancellations and who stayed off work.
        let day = leaves / TICKS_PER_DAY + 1;
        self.rail
            .cancelled
            .retain(|c| *c + 2 * TICKS_PER_DAY > leaves);
        self.rail.off_work.retain(|x| x.1 >= day);
        let times = self.rail_times();
        if times.calls.is_empty() {
            return;
        }
        let scripted = self
            .rail
            .disrupt
            .iter()
            .position(|d| d.leaves == leaves)
            .map(|i| self.rail.disrupt.remove(i));
        self.rail.disrupt.retain(|d| d.leaves > leaves);
        let cancel = match &scripted {
            Some(d) if d.cancel => Some("cancelled by the train company".to_string()),
            Some(_) => None,
            None => cancelled_by_company(self.seed, leaves)
                .then(|| "cancelled by the train company".to_string()),
        };
        let short = scripted.as_ref().is_some_and(|d| !d.cancel);
        let cars = if short { 1 } else { CARS };
        let id = self.rail.next_run;
        self.rail.next_run += 1;
        let calls: Vec<TrainCall> = times
            .calls
            .iter()
            .map(|c| TrainCall {
                station: c.0,
                half: c.1,
                chain_mm: c.2,
                due: leaves + c.3,
                arrived: None,
                departed: None,
            })
            .collect();
        let mut run = TrainRun {
            id,
            unit: None,
            leaves,
            cars,
            places: cars * self.places_per_car(),
            cancelled: String::new(),
            phase: TrainPhase::Running,
            calls,
            next: 0,
            riders: vec![],
            step: 0,
            at_line: leaves + TOWNS_LEG,
            off_line: leaves + times.off_line,
            back_due: leaves + times.back,
            boarded: 0,
            left_behind: 0,
            peak: 0,
        };
        if let Some(why) = cancel {
            run.cancelled = why;
            run.phase = TrainPhase::Done;
            self.rail.stats.cancelled += 1;
            if let Err(i) = self.rail.cancelled.binary_search(&leaves) {
                self.rail.cancelled.insert(i, leaves);
            }
            self.log(format!(
                "the {} train from the towns was cancelled",
                fmt_clock(leaves)
            ));
            self.keep_past(run.clone());
            self.train_cancelled(&run);
            return;
        }
        if short {
            self.rail.stats.short_formed += 1;
            self.log(format!(
                "the {} train from the towns runs with one car instead of two",
                fmt_clock(leaves)
            ));
        }
        let unit = self.free_train_unit(cars);
        self.rail.units[unit as usize].run = Some(id);
        run.unit = Some(unit);
        self.rail.stats.runs += 1;
        self.rail.runs.push(run);
        self.train_board_in_towns(id);
        let due = self.train_run(id).calls[0].due;
        self.train_wake(id, due);
    }

    fn free_train_unit(&mut self, cars: u32) -> u32 {
        if let Some(u) = self
            .rail
            .units
            .iter()
            .find(|u| u.run.is_none() && u.cars == cars)
        {
            return u.id;
        }
        let id = self.rail.units.len() as u32;
        self.rail.units.push(Unit {
            id,
            cars,
            run: None,
            runs: 0,
            km: 0,
        });
        id
    }

    fn train_run(&self, id: u32) -> &TrainRun {
        self.rail.runs.iter().find(|r| r.id == id).unwrap()
    }

    fn train_run_mut(&mut self, id: u32) -> &mut TrainRun {
        self.rail.runs.iter_mut().find(|r| r.id == id).unwrap()
    }

    fn keep_past(&mut self, run: TrainRun) {
        self.rail.past.push(run);
        if self.rail.past.len() > PAST_KEPT {
            let extra = self.rail.past.len() - PAST_KEPT;
            self.rail.past.drain(..extra);
        }
    }

    fn train_wake(&mut self, id: u32, t: Tick) {
        let r = self.train_run_mut(id);
        r.step += 1;
        let step = r.step;
        self.schedule(t, Event::TrainStep { run: id, step });
    }

    pub(crate) fn on_train_step(&mut self, id: u32, step: u64) {
        let Some(r) = self.rail.runs.iter().find(|r| r.id == id) else {
            return;
        };
        if r.step != step {
            return;
        }
        let now = self.tick;
        let k = r.next as usize;
        match r.phase {
            TrainPhase::Running if k < r.calls.len() => {
                // Into the station: off, then on.
                let station = r.calls[k].station;
                let wait = if r.calls[k].half == Half::End {
                    TURNAROUND
                } else {
                    DWELL
                };
                let due = r.calls[k].due;
                {
                    let r = self.train_run_mut(id);
                    r.phase = TrainPhase::AtStation;
                    r.calls[k].arrived = Some(now);
                }
                self.train_alight(id, station);
                self.train_board_at(id, k);
                self.train_wake(id, due + wait);
            }
            TrainPhase::Running => self.train_back_in_towns(id),
            TrainPhase::AtStation => {
                // Anyone who reached the platform while it stood there.
                self.train_board_at(id, k);
                let (n, back) = {
                    let r = self.train_run_mut(id);
                    r.calls[k].departed = Some(now);
                    r.next += 1;
                    r.phase = TrainPhase::Running;
                    (r.next as usize, r.back_due)
                };
                let calls = self.train_run(id).calls.len();
                if n < calls {
                    let due = self.train_run(id).calls[n].due;
                    self.train_wake(id, due);
                } else {
                    self.train_wake(id, back);
                }
            }
            TrainPhase::Done => {}
        }
    }

    /// Riders for `station` get off and go on with their day.
    fn train_alight(&mut self, id: u32, station: PlaceId) {
        let (off, stay): (Vec<TrainRider>, Vec<TrainRider>) =
            std::mem::take(&mut self.train_run_mut(id).riders)
                .into_iter()
                .partition(|x| x.to == station);
        self.train_run_mut(id).riders = stay;
        for x in &off {
            self.residents[x.who.index()].state = ResState::At(station);
            self.part_touch(x.who);
        }
        for x in off.iter().filter(|x| x.with.is_none()) {
            self.after_train(x.who, station);
        }
    }

    /// Board those waiting at call `k`'s station who can go where they are
    /// going on this train, in the order they came, while there is room.
    fn train_board_at(&mut self, id: u32, k: usize) {
        let r = self.train_run(id);
        let (station, half) = (r.calls[k].station, r.calls[k].half);
        let ahead: Vec<(PlaceId, Half)> = r.calls[k + 1..]
            .iter()
            .map(|c| (c.station, c.half))
            .collect();
        let region = self.transport.region;
        let queue: Vec<RailWaiter> = self
            .rail
            .waiting
            .iter()
            .filter(|w| w.at == station)
            .filter(|w| {
                if Some(w.to) == region {
                    half != Half::Out
                } else {
                    ahead.iter().any(|(s, h)| *s == w.to && same_way(half, *h))
                }
            })
            .cloned()
            .collect();
        let mut left = Vec::new();
        for w in queue {
            if !self.train_board(id, &w) {
                left.push(w.who);
            }
        }
        let when = fmt_clock(self.train_run(id).calls[k].due);
        for who in left {
            if self.rail.waiting.iter().any(|w| w.who == who) {
                self.rail.stats.left_behind += 1;
                self.train_run_mut(id).left_behind += 1;
                self.rail_rethink(who, &format!("the {when} train was full"));
            }
        }
    }

    /// Board those waiting in the towns for the villages.
    fn train_board_in_towns(&mut self, id: u32) {
        let Some(region) = self.transport.region else {
            return;
        };
        let r = self.train_run(id);
        let leaves = r.leaves;
        let calls: Vec<PlaceId> = r
            .calls
            .iter()
            .filter(|c| c.half != Half::In)
            .map(|c| c.station)
            .collect();
        let queue: Vec<RailWaiter> = self
            .rail
            .waiting
            .iter()
            .filter(|w| w.at == region && w.since + TOWN_CATCH <= leaves && calls.contains(&w.to))
            .cloned()
            .collect();
        let mut left = Vec::new();
        for w in queue {
            if !self.train_board(id, &w) {
                left.push(w.who);
            }
        }
        // Left behind in the towns: the next train or the bus, whichever
        // gets them there first, decided now (as on a village platform).
        let when = fmt_clock(leaves);
        for who in left {
            if self.rail.waiting.iter().any(|w| w.who == who) {
                self.rail.stats.left_behind += 1;
                self.train_run_mut(id).left_behind += 1;
                self.rail_rethink(who, &format!("the {when} train was full"));
            }
        }
    }

    /// The fare for `who` (an adult, or a child with them).
    fn fare_for(&self, who: ResidentId, child: bool) -> i64 {
        if !child {
            return FARE_P;
        }
        match self.resident(who).age {
            0..=4 => 0,
            5..=15 => CHILD_FARE_P,
            _ => FARE_P,
        }
    }

    /// `w` (and any children with them) get on, if there is room and they
    /// can pay. Returns false if they were left on the platform.
    fn train_board(&mut self, id: u32, w: &RailWaiter) -> bool {
        let now = self.tick;
        let kids: Vec<ResidentId> = w
            .carry
            .iter()
            .copied()
            .filter(|c| self.resident(*c).state == ResState::At(w.at))
            .collect();
        let r = self.train_run(id);
        if r.riders.len() as u32 + 1 + kids.len() as u32 > r.places {
            return false;
        }
        let fare =
            self.fare_for(w.who, false) + kids.iter().map(|c| self.fare_for(*c, true)).sum::<i64>();
        let h = self.resident(w.who).household;
        if self.finance.enabled && self.households[h.index()].cash_p < fare {
            self.rail_rethink_without_train(w.who, "could not pay the train fare");
            return true;
        }
        self.rail.waiting.retain(|x| x.who != w.who);
        let purpose = {
            let r = self.resident(w.who);
            r.plan
                .get(r.plan_idx as usize)
                .map(|a| a.purpose)
                .unwrap_or(Purpose::Home)
        };
        let note = if self.is_region(w.to) {
            "on the train to the towns".to_string()
        } else {
            format!("on the train to {}", self.place(w.to).name)
        };
        let mut riders = vec![TrainRider {
            who: w.who,
            to: w.to,
            from: w.at,
            boarded: now,
            with: None,
        }];
        riders.extend(kids.iter().map(|c| TrainRider {
            who: *c,
            to: w.to,
            from: w.at,
            boarded: now,
            with: Some(w.who),
        }));
        for x in &riders {
            let r = &mut self.residents[x.who.index()];
            r.trip_seq += 1;
            r.state = ResState::Train {
                run: id,
                to: w.to,
                since: now,
                purpose: if x.with.is_some() {
                    Purpose::Home
                } else {
                    purpose
                },
            };
            r.last_note = note.clone();
            self.part_touch(x.who);
        }
        let n = riders.len() as u32;
        self.rail.stats.boardings += n as u64;
        if self.is_region(w.to) || self.is_region(w.at) {
            self.rail.stats.town_trips += 1;
        } else {
            self.rail.stats.village_trips += 1;
        }
        {
            let r = self.train_run_mut(id);
            r.riders.extend(riders);
            r.boarded += n;
            r.peak = r.peak.max(r.riders.len() as u32);
        }
        if self.finance.enabled && fare > 0 {
            let paid = self.move_money(
                Account::Household(h),
                Account::External,
                fare,
                "train fare",
                None,
            );
            self.rail.stats.fares_p += paid;
        }
        true
    }

    /// The train is back in the towns: everyone left on board gets off
    /// there, and the unit goes back to the depot.
    fn train_back_in_towns(&mut self, id: u32) {
        let Some(i) = self.rail.runs.iter().position(|r| r.id == id) else {
            return;
        };
        let mut r = self.rail.runs.remove(i);
        r.phase = TrainPhase::Done;
        let line_km = self.rail_times().length() / 1_000_000;
        if let Some(u) = r.unit {
            let u = &mut self.rail.units[u as usize];
            u.run = None;
            u.runs += 1;
            u.km += 2 * (TOWNS_KM + line_km);
        }
        let riders = std::mem::take(&mut r.riders);
        self.keep_past(r);
        let Some(region) = self.transport.region else {
            debug_assert!(riders.is_empty());
            return;
        };
        for x in &riders {
            self.residents[x.who.index()].state = ResState::At(region);
            self.part_touch(x.who);
        }
        for x in riders.iter().filter(|x| x.with.is_none()) {
            self.after_train(x.who, region);
        }
    }

    /// `rid` got off at `place`: the leg ends there, or they go on from it.
    fn after_train(&mut self, rid: ResidentId, place: PlaceId) {
        let r = self.resident(rid);
        let (gen, idx) = (r.plan_gen, r.plan_idx);
        match r.plan.get(idx as usize) {
            Some(a) if a.dest == place => {
                let (purpose, depart) = (a.purpose, a.depart_at);
                let seq = r.trip_seq;
                self.arrived(rid, place, purpose, depart, seq);
            }
            Some(_) => self.on_depart(rid, gen, idx),
            None => {}
        }
    }

    /// A train will not run: everyone it would have taken decides again.
    fn train_cancelled(&mut self, run: &TrainRun) {
        let region = self.transport.region;
        let waiting: Vec<RailWaiter> = self.rail.waiting.clone();
        for w in waiting {
            let when = if Some(w.at) == region {
                (w.since + TOWN_CATCH <= run.leaves
                    && run
                        .calls
                        .iter()
                        .any(|c| c.station == w.to && c.half != Half::In))
                .then_some(run.leaves)
            } else {
                run.calls.iter().enumerate().find_map(|(k, c)| {
                    let goes = if Some(w.to) == region {
                        c.half != Half::Out
                    } else {
                        run.calls[k + 1..]
                            .iter()
                            .any(|d| d.station == w.to && same_way(c.half, d.half))
                    };
                    (c.station == w.at && goes).then_some(c.due)
                })
            };
            if let Some(t) = when {
                self.rail_rethink(w.who, &format!("the {} train was cancelled", fmt_clock(t)));
            }
        }
    }

    // ------------------------------------------------------------ passengers

    /// Set off by train on `act`: walk to the station, or wait here (on the
    /// platform, or in the towns).
    pub(crate) fn rail_depart(&mut self, rid: ResidentId, here: PlaceId, act: &Activity) {
        let dest = act.dest;
        let Some((from, to)) = self.rail_ends(here, dest) else {
            // In the towns, with the way from the station shut only for
            // now (works, flood water, deep snow): they wait there and try
            // again, as drivers do, rather than staying the night (Section
            // 65: parents kept in the towns by a water main dug up in Pump
            // Lane never came for their children).
            if self.is_region(here) && self.station_near_built(dest) {
                let why = self.station_cut_reason(dest);
                let note = format!("{}: {why}", crate::folk::HELD_UP[2]);
                let now = self.tick;
                if self.residents[rid.index()].last_note != note {
                    self.log(format!("{rid} {note}"));
                    let r = &mut self.residents[rid.index()];
                    r.exception(now, note.clone());
                    r.last_note = note;
                }
                let r = &self.residents[rid.index()];
                let (stamp, idx) = (r.plan_gen, r.plan_idx);
                self.schedule(
                    now + 15 * MIN,
                    Event::Depart {
                        resident: rid,
                        stamp,
                        idx,
                    },
                );
                return;
            }
            self.rail_give_up(rid, "no train goes there");
            return;
        };
        let region = self.transport.region;
        let to_place = match to {
            Some((s, _)) => s,
            None => match region {
                Some(r) => r,
                None => return,
            },
        };
        match from {
            Some((s, _)) if s != here => {
                self.leave_queue(rid);
                if self
                    .start_walk(rid, here, s, act.purpose, &act.carry)
                    .is_err()
                {
                    self.rail_give_up(rid, "the way to the station is closed");
                    return;
                }
                if act.carry.is_empty() {
                    let dest_name = if self.is_region(dest) {
                        "the towns".to_string()
                    } else {
                        self.place(dest).name.clone()
                    };
                    let note = format!(
                        "{} by train: walking to {}",
                        act.purpose.towards(&dest_name),
                        self.place(s).name
                    );
                    self.residents[rid.index()].last_note = note;
                }
            }
            _ => {
                // Here: on the platform, or in the towns.
                self.clock_off(rid, here);
                self.leave_bus_queue(rid);
                self.join_rail_queue(rid, here, to_place, act.carry.clone());
            }
        }
    }

    fn join_rail_queue(
        &mut self,
        rid: ResidentId,
        at: PlaceId,
        to: PlaceId,
        carry: Vec<ResidentId>,
    ) {
        let now = self.tick;
        if let Some(w) = self.rail.waiting.iter_mut().find(|w| w.who == rid) {
            if w.at == at {
                w.to = to;
                w.carry = carry;
                return;
            }
        }
        self.rail.waiting.retain(|w| w.who != rid);
        self.rail.waiting.push(RailWaiter {
            who: rid,
            at,
            to,
            since: now,
            carry,
        });
        let next = self.next_train_line(rid, now);
        self.residents[rid.index()].last_note = next;
        self.schedule(
            now + GIVE_UP_WAIT,
            Event::RailWait {
                resident: rid,
                since: now,
            },
        );
    }

    /// "waiting for the 07:52 train to Brookside": the first that calls at
    /// or after `t`.
    fn next_train_line(&self, rid: ResidentId, t: Tick) -> String {
        let Some(w) = self.rail.waiting.iter().find(|w| w.who == rid) else {
            return String::new();
        };
        let to = if self.is_region(w.to) {
            "the towns".to_string()
        } else {
            self.place(w.to).name.clone()
        };
        let dest = self
            .resident(rid)
            .plan
            .get(self.resident(rid).plan_idx as usize)
            .map(|a| a.dest)
            .unwrap_or(w.to);
        match self.rail_trip(w.at, dest, t) {
            Some((set, _)) if !self.is_region(w.at) => {
                format!("waiting for the {} train to {to}", fmt_clock(set))
            }
            Some(_) => format!("in the towns, waiting for the train to {to}"),
            None => format!("waiting for a train to {to}"),
        }
    }

    pub(crate) fn leave_rail_queue(&mut self, rid: ResidentId) {
        if !self.rail.waiting.is_empty() {
            self.rail.waiting.retain(|w| w.who != rid);
        }
    }

    pub(crate) fn on_rail_wait(&mut self, rid: ResidentId, since: Tick) {
        if self
            .rail
            .waiting
            .iter()
            .any(|w| w.who == rid && w.since == since)
        {
            self.rail_rethink(rid, "no train came");
        }
    }

    /// A train they were waiting for was cancelled or full: from where they
    /// stand, the next train, the bus, or walking, whichever gets them there
    /// first. Going to the towns with no way within 75 minutes of reaching
    /// the platform, they give up.
    fn rail_rethink(&mut self, rid: ResidentId, why: &str) {
        let Some(w) = self.rail.waiting.iter().find(|w| w.who == rid).cloned() else {
            return;
        };
        let r = self.resident(rid);
        let (gen, idx) = (r.plan_gen, r.plan_idx);
        let Some(act) = r.plan.get(idx as usize).cloned() else {
            self.leave_rail_queue(rid);
            return;
        };
        let now = self.tick;
        let here = w.at;
        // A later train than the one that went (or did not come).
        let train = self
            .rail_trip(here, act.dest, now + 1)
            .filter(|t| self.is_region(here) || t.0 <= w.since + GIVE_UP_WAIT);
        let other = if self.is_region(here) || self.is_region(act.dest) {
            self.bus
                .enabled
                .then(|| self.bus_only_trip(here, act.dest, now))
                .flatten()
                .map(|x| x.1)
        } else {
            Some(now + self.walk_est(here, act.dest))
        };
        match (train, other) {
            (Some(t), o) if o.is_none_or(|o| t.1 <= o) => {
                self.rail.stats.waited_on += 1;
                let next = self.next_train_line(rid, now + 1);
                let note = format!("{why}: {next}");
                let r = &mut self.residents[rid.index()];
                r.exception(now, note.clone());
                r.last_note = note;
            }
            (_, Some(_)) => {
                let walking = !self.is_region(here) && !self.is_region(act.dest);
                if walking {
                    self.rail.stats.walked += 1;
                } else {
                    self.rail.stats.by_bus += 1;
                }
                let how = if walking { "walking" } else { "taking the bus" };
                let to = if self.is_region(act.dest) {
                    "the towns".to_string()
                } else {
                    self.place(act.dest).name.clone()
                };
                let note = format!("{why}: {how} to {to} instead");
                {
                    let r = &mut self.residents[rid.index()];
                    r.exception(now, note.clone());
                    r.last_note = note.clone();
                }
                self.leave_rail_queue(rid);
                if walking {
                    // Straight there on foot (the planner's choice would be
                    // the train again for this leg).
                    if self
                        .start_walk(rid, here, act.dest, act.purpose, &act.carry)
                        .is_err()
                    {
                        self.on_depart(rid, gen, idx);
                    }
                } else {
                    self.bus_depart(rid, here, &act);
                }
                self.residents[rid.index()].last_note = note;
            }
            (_, None) => self.rail_give_up(rid, why),
        }
    }

    /// Can `rid`'s household pay the train fare for them and the children
    /// with them?
    pub(crate) fn can_pay_train(&self, rid: ResidentId, carry: &[ResidentId]) -> bool {
        if !self.finance.enabled {
            return true;
        }
        let fare =
            self.fare_for(rid, false) + carry.iter().map(|c| self.fare_for(*c, true)).sum::<i64>();
        self.households[self.resident(rid).household.index()].cash_p >= fare
    }

    /// Is there a bus from `here` to `dest` that `rid`'s household can pay
    /// for?
    pub(crate) fn bus_they_can_pay(&self, rid: ResidentId, here: PlaceId, dest: PlaceId) -> bool {
        // From the towns the bus takes everyone home, as at its stop there
        // (`board_in_towns`): the fare is a return, checked on the way out
        // (Section 37: a shop worker who could not pay the train fare home
        // was left in the towns for three days).
        self.bus.enabled
            && (!self.finance.enabled
                || self.is_region(here)
                || self.households[self.resident(rid).household.index()].cash_p >= self.bus.fare_p)
            && self.bus_only_trip(here, dest, self.tick).is_some()
    }

    /// No train for them after all (they could not pay): another way, or
    /// give up. To or from the towns, the bus if they can pay for it.
    fn rail_rethink_without_train(&mut self, rid: ResidentId, why: &str) {
        let Some(w) = self.rail.waiting.iter().find(|w| w.who == rid).cloned() else {
            return;
        };
        let r = self.resident(rid);
        let Some(act) = r.plan.get(r.plan_idx as usize).cloned() else {
            self.leave_rail_queue(rid);
            return;
        };
        if !self.is_region(w.at) && !self.is_region(act.dest) {
            self.leave_rail_queue(rid);
            self.rail.stats.walked += 1;
            let note = format!("{why}: walking instead");
            if self
                .start_walk(rid, w.at, act.dest, act.purpose, &act.carry)
                .is_err()
            {
                self.rail_give_up(rid, why);
                return;
            }
            self.residents[rid.index()].last_note = note;
            return;
        }
        if self.bus_they_can_pay(rid, w.at, act.dest) {
            self.leave_rail_queue(rid);
            self.rail.stats.by_bus += 1;
            let note = format!("{why}: taking the bus instead");
            self.residents[rid.index()].exception(self.tick, note.clone());
            self.bus_depart(rid, w.at, &act);
            self.residents[rid.index()].last_note = note;
            return;
        }
        self.rail_give_up(rid, why);
    }

    /// `rid` will not get there today: they stop waiting, go home and the
    /// household plans the rest of the day.
    pub(crate) fn rail_give_up(&mut self, rid: ResidentId, why: &str) {
        let carry = self
            .rail
            .waiting
            .iter()
            .find(|w| w.who == rid)
            .map(|w| w.carry.clone())
            .unwrap_or_default();
        self.leave_rail_queue(rid);
        let now = self.tick;
        let day = now / TICKS_PER_DAY + 1;
        let (home, state) = {
            let r = self.resident(rid);
            (r.home, r.state.clone())
        };
        let mut in_towns = false;
        if let ResState::At(here) = state {
            in_towns = self.is_region(here);
            if here != home && self.place(here).kind == PlaceKind::Station {
                let _ = self.start_walk(rid, here, home, Purpose::Home, &carry);
            }
        }
        let towns = self.transport.region.is_some_and(|r| {
            let x = self.resident(rid);
            x.plan.get(x.plan_idx as usize).is_some_and(|a| a.dest == r)
        });
        let note = if towns {
            format!("did not get to the towns: {why}")
        } else {
            format!("did not go by train: {why}")
        };
        self.log(format!("{rid} {note}"));
        let r = &mut self.residents[rid.index()];
        r.exception(now, note.clone());
        r.last_note = note;
        r.today.missed += 1;
        let h = r.household;
        if towns && !self.rail_off_work(rid, day) {
            self.rail.off_work.push((rid, day));
        }
        self.rail.stats.gave_up += 1;
        if !in_towns {
            self.schedule(now, Event::Replan { household: h });
        }
    }

    // ------------------------------------------------------------ queries

    /// Where a run's train is on the map, if it is on the map.
    pub fn train_pos_at(&self, id: u32, t: Tick) -> Option<PosMm> {
        let r = self.rail.runs.iter().find(|r| r.id == id)?;
        let chain = train_chain_at(r, t)?;
        Some(self.rail_times().pos(chain))
    }

    /// Where someone on a train is: with it, or at the gateway while it is
    /// beyond the map.
    pub fn train_rider_pos_at(&self, id: u32, t: Tick) -> PosMm {
        self.train_pos_at(id, t)
            .or_else(|| self.rail_times().pts.first().copied())
            .or_else(|| self.rail_gateway())
            .unwrap_or(PosMm::new(0, 0, 0))
    }

    /// When a rider gets off, as the timetable has it.
    pub fn train_due(&self, id: u32, to: PlaceId) -> Tick {
        match self.rail.runs.iter().find(|r| r.id == id) {
            Some(r) if self.is_region(to) => r.back_due.max(self.tick),
            Some(r) => r
                .calls
                .iter()
                .skip(r.next as usize)
                .find(|c| c.station == to)
                .map(|c| c.due)
                .unwrap_or(r.back_due)
                .max(self.tick),
            None => self.tick,
        }
    }

    /// A station's panel: the next trains each way and who is waiting.
    pub fn rail_station_lines(&self, station: PlaceId) -> Vec<String> {
        let mut v = Vec::new();
        if !self.rail.running {
            v.push("No trains run yet: the railway must pass the platform".into());
            return v;
        }
        let times = self.rail_times();
        if !times.stations.iter().any(|s| s.0 == station) {
            v.push(format!(
                "Trains do not call: the railway does not pass within {} m of the platform",
                STATION_REACH_MM / 1000
            ));
            return v;
        }
        let now = self.tick;
        let mut next: Vec<String> = Vec::new();
        for leaves in self.rail_departures(now.saturating_sub(times.back)) {
            for c in times.calls.iter().filter(|c| c.0 == station) {
                let due = leaves + c.3;
                if due < now || next.len() >= 4 {
                    continue;
                }
                let way = match c.1 {
                    Half::Out => "away from the towns",
                    Half::End => "the end of the line, then back to the towns",
                    Half::In => "to the towns",
                };
                let gone = if self.departure_cancelled(leaves) {
                    " (cancelled)"
                } else {
                    ""
                };
                next.push(format!("{} {way}{gone}", fmt_clock(due)));
            }
            if next.len() >= 4 {
                break;
            }
        }
        for r in &self.rail.runs {
            if r.phase == TrainPhase::AtStation
                && r.calls
                    .get(r.next as usize)
                    .is_some_and(|c| c.station == station)
            {
                v.push(format!(
                    "In the platform now: the {} from the towns, {} aboard",
                    fmt_clock(r.leaves),
                    r.riders.len()
                ));
            }
        }
        v.push(format!("Next trains: {}", next.join("; ")));
        let waiting: Vec<String> = self
            .rail
            .waiting
            .iter()
            .filter(|w| w.at == station)
            .map(|w| {
                format!(
                    "{} (since {})",
                    self.resident(w.who).name,
                    fmt_clock(w.since)
                )
            })
            .collect();
        if !waiting.is_empty() {
            v.push(format!("Waiting: {}", waiting.join(", ")));
        }
        v.push(format!(
            "Fare {} (children half, under-fives free); {} places a train",
            self.money_of_day(FARE_P),
            CARS * self.places_per_car()
        ));
        v
    }

    /// The village panel's railway lines.
    pub fn rail_lines(&self) -> Vec<String> {
        if self.rail.sections.is_empty() {
            return vec![];
        }
        let times = self.rail_times();
        let mut v = vec![format!(
            "Railway: {} m from the main line, {} station{} served",
            times.length() / 1000,
            times.stations.len(),
            if times.stations.len() == 1 { "" } else { "s" }
        )];
        if !self.rail.running {
            return v;
        }
        let on: usize = self.rail.runs.iter().map(|r| r.riders.len()).sum();
        let out = self.rail.runs.len();
        let s = &self.rail.stats;
        v.push(format!(
            "Trains: {out} out now, {on} on board, {} waiting; {} ran, {} cancelled, {} short of a car",
            self.rail.waiting.len(),
            s.runs,
            s.cancelled,
            s.short_formed
        ));
        v.push(format!(
            "Journeys {} ({} within the villages, {} to or from the towns); fares {}",
            s.boardings,
            s.village_trips,
            s.town_trips,
            self.money_of_day(s.fares_p)
        ));
        if s.left_behind + s.walked + s.by_bus + s.gave_up > 0 {
            v.push(format!(
                "Left on the platform {}; then waited {}, walked {}, took the bus {}, gave up {}",
                s.left_behind, s.waited_on, s.walked, s.by_bus, s.gave_up
            ));
        }
        v
    }

    /// A rider's line for the person panel.
    pub fn train_line(&self, id: u32, to: PlaceId) -> String {
        let to_name = if self.is_region(to) {
            "the towns".to_string()
        } else {
            self.place(to).name.clone()
        };
        let unit = self
            .rail
            .runs
            .iter()
            .find(|r| r.id == id)
            .map(|r| {
                format!(
                    "the {} from the towns ({} car{})",
                    fmt_clock(r.leaves),
                    r.cars,
                    if r.cars == 1 { "" } else { "s" }
                )
            })
            .unwrap_or_else(|| "a train".into());
        format!(
            "on {unit} to {to_name} (due {})",
            fmt_clock(self.train_due(id, to))
        )
    }

    /// Railway checks: nobody on board twice or over the places, every
    /// rider listed on their train, everyone waiting where they wait.
    pub fn rail_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        if self.rail == Rail::default() {
            return v;
        }
        let mut seen: Vec<ResidentId> = Vec::new();
        for r in &self.rail.runs {
            if r.riders.len() as u32 > r.places {
                v.push(format!(
                    "train {} has {} on board, over its {} places",
                    r.id,
                    r.riders.len(),
                    r.places
                ));
            }
            if !r.ran() || r.unit.is_none() {
                v.push(format!("train {} is out without a unit", r.id));
            }
            if let Some(u) = r.unit {
                if self.rail.units.get(u as usize).and_then(|u| u.run) != Some(r.id) {
                    v.push(format!("train {}'s unit {u} is not on it", r.id));
                }
            }
            for x in &r.riders {
                if seen.contains(&x.who) {
                    v.push(format!("{} is on board twice", x.who));
                }
                seen.push(x.who);
                match &self.resident(x.who).state {
                    ResState::Train { run, to, .. } if *run == r.id && *to == x.to => {}
                    s => v.push(format!(
                        "{} is listed on train {} but is {:?}",
                        x.who, r.id, s
                    )),
                }
            }
        }
        for res in &self.residents {
            if let ResState::Train { run, .. } = res.state {
                let listed = self
                    .rail
                    .runs
                    .iter()
                    .any(|r| r.id == run && r.riders.iter().any(|x| x.who == res.id));
                if !listed {
                    v.push(format!("{} is on train {run} but not listed", res.id));
                }
            }
        }
        for u in &self.rail.units {
            if let Some(run) = u.run {
                if !self
                    .rail
                    .runs
                    .iter()
                    .any(|r| r.id == run && r.unit == Some(u.id))
                {
                    v.push(format!(
                        "unit {} is out on train {run}, which is not running",
                        u.id
                    ));
                }
            }
        }
        let mut waiters: Vec<ResidentId> = Vec::new();
        for w in &self.rail.waiting {
            if waiters.contains(&w.who) {
                v.push(format!("{} waits for a train twice", w.who));
            }
            waiters.push(w.who);
            if self.resident(w.who).state != ResState::At(w.at) {
                v.push(format!(
                    "{} waits for a train at {} but is {:?}",
                    w.who,
                    self.place(w.at).name,
                    self.resident(w.who).state
                ));
            }
            if self.bus.waiter(w.who).is_some() {
                v.push(format!("{} waits for a bus and a train", w.who));
            }
        }
        v
    }
}

/// How far along the line a run's train is at `t`, if it is on the map.
pub fn train_chain_at(r: &TrainRun, t: Tick) -> Option<i64> {
    if r.phase == TrainPhase::Done || t < r.at_line || t >= r.off_line {
        return None;
    }
    // The timeline: on at the gateway, each call (arrive, leave), off at
    // the gateway.
    let mut pts: Vec<(Tick, i64)> = vec![(r.at_line, 0)];
    for c in &r.calls {
        let stay = if c.half == Half::End {
            TURNAROUND
        } else {
            DWELL
        };
        pts.push((c.due, c.chain_mm));
        pts.push((c.due + stay, c.chain_mm));
    }
    pts.push((r.off_line, 0));
    for w in pts.windows(2) {
        let ((t0, c0), (t1, c1)) = (w[0], w[1]);
        if t >= t0 && t < t1 {
            let span = (t1 - t0) as i64;
            return Some(c0 + (c1 - c0) * (t - t0) as i64 / span.max(1));
        }
    }
    None
}

/// Do the pieces p-q and r-s cross at less than a bridge's clearance? The
/// heights are each piece's own (bridges and their ramps).
fn level_crossing(p: PosMm, q: PosMm, r: PosMm, s: PosMm) -> Option<PosMm> {
    let x = pieces_meet(flat(p), flat(q), flat(r), flat(s))?;
    ((z_at(p, q, x) - z_at(r, s, x)).abs() < CLEARANCE_MM).then_some(x)
}

#[cfg(test)]
#[path = "rail_tests.rs"]
mod tests;
