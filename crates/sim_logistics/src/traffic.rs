//! Vehicles under junction control (SYS-10 part 2b, T-30 G2). Plain
//! records; the rules live in the `sim` facade (`sim::traffic`).
//!
//! A car or bus moving on the village roads is a `Mover`: how far along its
//! route it is, how fast it goes, and the junctions on the way where it must
//! be let in (its `controls`). At each stop line it either goes on, joins the
//! queue on that approach, or waits at the head of the queue for its turn.
//! Each junction keeps who is crossing it, who is queued on each approach,
//! who is on the way, and when each approach last let a vehicle in.

use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Persist, Tick};

/// Which vehicle is moving.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MoverId {
    Car(VehicleId),
    Bus(BusId),
}

impl Persist for MoverId {
    fn save(&self, e: &mut Enc) {
        match self {
            MoverId::Car(v) => {
                e.tag("car");
                e.put(v)
            }
            MoverId::Bus(b) => {
                e.tag("bus");
                e.put(b)
            }
        }
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(match d.tag()? {
            "car" => MoverId::Car(d.get()?),
            "bus" => MoverId::Bus(d.get()?),
            t => return Err(DecodeError(format!("bad mover `{t}`"))),
        })
    }
}

impl std::fmt::Display for MoverId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MoverId::Car(v) => write!(f, "{v}"),
            MoverId::Bus(b) => write!(f, "{b}"),
        }
    }
}

/// A junction on a vehicle's route where it must be let in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Control {
    pub junction: JunctionId,
    /// The approach it comes in on and the movement it makes.
    pub approach: ApproachId,
    pub movement: MovementId,
    /// Distance along the route of the stop line (mm).
    pub stop_mm: i64,
    /// Index of the junction node in the route.
    pub at: u32,
}
persist_struct!(Control {
    junction,
    approach,
    movement,
    stop_mm,
    at
});

/// A car or bus moving on the village roads.
///
/// Its distance along the route at `t` is `(t - start - waited) * speed`:
/// time spent stopped at stop lines is added to `waited`, so a journey with
/// no waiting takes exactly as long as before junctions had any effect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mover {
    pub id: MoverId,
    /// Millimetres per tick while moving.
    pub speed: i64,
    /// Length plus the gap behind it in a queue (mm).
    pub length_mm: i64,
    /// Length of the route it is following (mm).
    pub route_mm: i64,
    /// When it was (or will be) at the start of the route, moving.
    pub start: Tick,
    pub controls: Vec<Control>,
    /// The control it is heading for or waiting at; `controls.len()` once
    /// past them all.
    pub next: u32,
    /// Waiting at the stop line of `controls[next]` since `line_at`.
    pub queued: bool,
    pub line_at: Tick,
    /// Time stopped so far on this journey (ticks), not counting the
    /// current wait.
    pub waited: Tick,
    /// Stamp of its pending step event; older events are ignored.
    pub step: u64,
    /// Why it is waiting, for the inspector.
    pub why: String,
}
persist_struct!(Mover {
    id,
    speed,
    length_mm,
    route_mm,
    start,
    controls,
    next,
    queued,
    line_at,
    waited,
    step,
    why
});

impl Mover {
    /// Where the next stop line is (or the end of the route).
    pub fn cap_mm(&self) -> i64 {
        self.controls
            .get(self.next as usize)
            .map(|c| c.stop_mm)
            .unwrap_or(self.route_mm)
    }
    /// Distance along the route at `t` (at the stop line while queued).
    pub fn mm_at(&self, t: Tick) -> i64 {
        if self.queued {
            return self.cap_mm();
        }
        let moving = t.saturating_sub(self.start + self.waited) as i64;
        (moving * self.speed).min(self.cap_mm())
    }
    /// When it reaches `mm` along the route, moving from now on.
    pub fn time_to(&self, mm: i64) -> Tick {
        self.start + self.waited + ((mm + self.speed - 1) / self.speed).max(0) as Tick
    }
    pub fn control(&self) -> Option<&Control> {
        self.controls.get(self.next as usize)
    }
}

/// A vehicle crossing a junction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inside {
    pub who: MoverId,
    pub movement: MovementId,
    /// Clear of the junction at.
    pub until: Tick,
}
persist_struct!(Inside {
    who,
    movement,
    until
});

/// A vehicle on its way to a junction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Coming {
    pub who: MoverId,
    pub approach: ApproachId,
    pub movement: MovementId,
    /// At the stop line at.
    pub at: Tick,
}
persist_struct!(Coming {
    who,
    approach,
    movement,
    at
});

/// Vehicles queued on one approach, first to go first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Queue {
    pub approach: ApproachId,
    pub waiting: Vec<MoverId>,
}
persist_struct!(Queue { approach, waiting });

/// Traffic at one junction.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JunctionTraffic {
    pub inside: Vec<Inside>,
    /// Sorted by approach.
    pub queues: Vec<Queue>,
    pub coming: Vec<Coming>,
    /// When each approach last let a vehicle in (sorted by approach).
    pub last_in: Vec<(ApproachId, Tick)>,
}
persist_struct!(JunctionTraffic {
    inside,
    queues,
    coming,
    last_in
});

impl JunctionTraffic {
    pub fn queue(&self, a: ApproachId) -> &[MoverId] {
        self.queues
            .iter()
            .find(|q| q.approach == a)
            .map(|q| q.waiting.as_slice())
            .unwrap_or(&[])
    }
    pub fn queue_mut(&mut self, a: ApproachId) -> &mut Vec<MoverId> {
        let i = match self.queues.iter().position(|q| q.approach == a) {
            Some(i) => i,
            None => {
                self.queues.push(Queue {
                    approach: a,
                    waiting: Vec::new(),
                });
                self.queues.sort_by_key(|q| q.approach);
                self.queues.iter().position(|q| q.approach == a).unwrap()
            }
        };
        &mut self.queues[i].waiting
    }
    pub fn last_in(&self, a: ApproachId) -> Option<Tick> {
        self.last_in.iter().find(|x| x.0 == a).map(|x| x.1)
    }
    pub fn set_last_in(&mut self, a: ApproachId, t: Tick) {
        match self.last_in.iter_mut().find(|x| x.0 == a) {
            Some(x) => x.1 = t,
            None => {
                self.last_in.push((a, t));
                self.last_in.sort_by_key(|x| x.0);
            }
        }
    }
}

/// What one approach has seen (cumulative).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ApproachStats {
    /// Vehicles let in.
    pub through: u64,
    /// Total and longest wait at the stop line (ticks).
    pub waited: Tick,
    pub longest: Tick,
    /// Most vehicles queued at once.
    pub most_queued: u32,
}
persist_struct!(ApproachStats {
    through,
    waited,
    longest,
    most_queued
});

/// Where traffic lights are in their sequence for the approach whose turn
/// it is (every other approach sees red).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightState {
    Green,
    Amber,
    /// Red and amber together: green is next.
    RedAmber,
    /// Red for every approach; the green man shows at the junction's signal
    /// crossings.
    Walk,
    /// Red for every approach while people already crossing finish.
    Clear,
}
persist_unit_enum!(LightState {
    Green = 0,
    Amber = 1,
    RedAmber = 2,
    Walk = 3,
    Clear = 4
});

/// What one approach sees.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aspect {
    Red,
    RedAmber,
    Green,
    Amber,
}

impl Aspect {
    pub fn label(self) -> &'static str {
        match self {
            Aspect::Red => "red",
            Aspect::RedAmber => "red and amber",
            Aspect::Green => "green",
            Aspect::Amber => "amber",
        }
    }
}

/// Traffic lights at a junction. Each approach has green in turn (split
/// phasing: no two approaches ever have green together), changing for
/// traffic that is waiting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lights {
    pub junction: JunctionId,
    /// Approaches in the order they get green.
    pub order: Vec<ApproachId>,
    /// Index into `order` of the approach whose turn it is.
    pub phase: u32,
    pub state: LightState,
    pub since: Tick,
    /// Stamp of the pending change check; older ones are ignored.
    pub step: u64,
    /// A check is pending (otherwise resting on green).
    pub pending: bool,
    /// Greens given so far.
    pub greens: u64,
    /// The signal plan: shortest green once given, and longest while others
    /// wait (seconds).
    pub min_green: Tick,
    pub max_green: Tick,
}
persist_struct!(Lights {
    junction,
    order,
    phase,
    state,
    since,
    step,
    pending,
    greens,
    min_green,
    max_green
});

impl Lights {
    /// The approach whose turn it is.
    pub fn current(&self) -> ApproachId {
        self.order[self.phase as usize]
    }
    pub fn aspect(&self, a: ApproachId) -> Aspect {
        if self.current() != a {
            return Aspect::Red;
        }
        match self.state {
            LightState::Green => Aspect::Green,
            LightState::Amber => Aspect::Amber,
            LightState::RedAmber => Aspect::RedAmber,
            LightState::Walk | LightState::Clear => Aspect::Red,
        }
    }
}

/// All vehicles under junction control.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Traffic {
    /// Sorted by id.
    pub movers: Vec<Mover>,
    /// Indexed by junction id (grown as needed).
    pub junctions: Vec<JunctionTraffic>,
    /// Indexed by approach id (grown as needed).
    pub stats: Vec<ApproachStats>,
    /// Junctions with traffic lights, sorted by junction.
    pub lights: Vec<Lights>,
}
persist_struct!(Traffic {
    movers,
    junctions,
    stats,
    lights
});

impl Traffic {
    pub fn mover(&self, id: MoverId) -> Option<&Mover> {
        self.movers
            .binary_search_by_key(&id, |m| m.id)
            .ok()
            .map(|i| &self.movers[i])
    }
    pub fn mover_mut(&mut self, id: MoverId) -> Option<&mut Mover> {
        self.movers
            .binary_search_by_key(&id, |m| m.id)
            .ok()
            .map(|i| &mut self.movers[i])
    }
    /// Add or replace.
    pub fn put(&mut self, m: Mover) {
        match self.movers.binary_search_by_key(&m.id, |x| x.id) {
            Ok(i) => self.movers[i] = m,
            Err(i) => self.movers.insert(i, m),
        }
    }
    pub fn remove(&mut self, id: MoverId) -> Option<Mover> {
        self.movers
            .binary_search_by_key(&id, |m| m.id)
            .ok()
            .map(|i| self.movers.remove(i))
    }
    pub fn at(&self, j: JunctionId) -> Option<&JunctionTraffic> {
        self.junctions.get(j.index())
    }
    pub fn at_mut(&mut self, j: JunctionId) -> &mut JunctionTraffic {
        if self.junctions.len() <= j.index() {
            self.junctions
                .resize_with(j.index() + 1, JunctionTraffic::default);
        }
        &mut self.junctions[j.index()]
    }
    pub fn lights(&self, j: JunctionId) -> Option<&Lights> {
        self.lights
            .binary_search_by_key(&j, |l| l.junction)
            .ok()
            .map(|i| &self.lights[i])
    }
    pub fn lights_mut(&mut self, j: JunctionId) -> Option<&mut Lights> {
        self.lights
            .binary_search_by_key(&j, |l| l.junction)
            .ok()
            .map(|i| &mut self.lights[i])
    }
    pub fn stats(&self, a: ApproachId) -> ApproachStats {
        self.stats.get(a.index()).cloned().unwrap_or_default()
    }
    pub fn stats_mut(&mut self, a: ApproachId) -> &mut ApproachStats {
        if self.stats.len() <= a.index() {
            self.stats
                .resize_with(a.index() + 1, ApproachStats::default);
        }
        &mut self.stats[a.index()]
    }
}
