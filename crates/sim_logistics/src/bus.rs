//! The county bus (SYS-10, part 2): buses, runs, people waiting at stops and
//! riding. Plain records; the rules live in the `sim` facade (`sim::bus`).
//!
//! A run is one journey of the timetable: out of the towns, across the county
//! boundary, calling at each village stop, and back to the towns. Buses are
//! real records owned by the county bus company; a bus is in the depot in the
//! towns or out on a run. People waiting are kept in the order they arrived.

use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Persist, Route, Tick};

/// Where a bus is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BusState {
    /// In the company's depot in the towns.
    Depot,
    /// Out on this run.
    OnRun(u32),
}

impl Persist for BusState {
    fn save(&self, e: &mut Enc) {
        match self {
            BusState::Depot => e.tag("depot"),
            BusState::OnRun(r) => {
                e.tag("run");
                e.u32(*r)
            }
        }
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(match d.tag()? {
            "depot" => BusState::Depot,
            "run" => BusState::OnRun(d.u32()?),
            t => return Err(DecodeError(format!("bad bus state `{t}`"))),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bus {
    pub id: BusId,
    pub state: BusState,
    /// Distance driven on the village roads and to the towns, whole metres.
    pub driven_m: i64,
    pub runs: u64,
    pub note: String,
}
persist_struct!(Bus {
    id,
    state,
    driven_m,
    runs,
    note
});

/// What a run is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunPhase {
    /// Waiting in the towns for a road into the village to reopen.
    HeldInTowns,
    /// Between the towns and the county boundary, off the map.
    ToBoundary,
    /// Driving on the village roads (`leg` is set).
    Driving,
    /// Standing at the stop of `calls[next]`.
    AtStop,
    /// Stopped on the map at `at`: the road on is closed.
    Held,
    /// Between the county boundary and the towns, off the map.
    ToTowns,
}
persist_unit_enum!(RunPhase { HeldInTowns = 0, ToBoundary = 1, Driving = 2, AtStop = 3, Held = 4, ToTowns = 5 });

/// One timetabled call at a village stop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    pub stop: PlaceId,
    /// When the timetable says the bus is there.
    pub due: Tick,
    pub arrived: Option<Tick>,
    pub departed: Option<Tick>,
    /// Why the bus did not call, if it could not.
    pub cancelled: String,
}
persist_struct!(Call {
    stop,
    due,
    arrived,
    departed,
    cancelled
});

/// The piece of road a bus is driving now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BusLeg {
    pub route: Route,
    pub depart: Tick,
    pub arrive: Tick,
}
persist_struct!(BusLeg {
    route,
    depart,
    arrive
});

/// Someone on board.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rider {
    pub who: ResidentId,
    /// Where they get off: a village stop, or the towns.
    pub to: PlaceId,
    pub boarded: Tick,
    /// The adult a child rides with (children pay no fare).
    pub with: Option<ResidentId>,
}
persist_struct!(Rider {
    who,
    to,
    boarded,
    with
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub id: u32,
    pub bus: BusId,
    /// Timetabled departure from the towns.
    pub leaves: Tick,
    /// A second bus on the same timetable, put on for demand.
    pub duplicate: bool,
    pub phase: RunPhase,
    pub calls: Vec<Call>,
    /// The call the bus is heading for or standing at; `calls.len()` once it
    /// is heading back to the towns.
    pub next: u32,
    /// The node the bus is at, or left last (the boundary while off the map).
    pub at: NodeId,
    pub leg: Option<BusLeg>,
    pub riders: Vec<Rider>,
    /// Stamp of the run's pending step event; older events are ignored.
    pub step: u64,
    /// When the timetable has it back in the towns.
    pub back_due: Tick,
    pub note: String,
}
persist_struct!(Run {
    id,
    bus,
    leaves,
    duplicate,
    phase,
    calls,
    next,
    at,
    leg,
    riders,
    step,
    back_due,
    note
});

/// Someone waiting for a bus: at a village stop for the towns, or in the
/// towns for the village.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waiter {
    pub who: ResidentId,
    /// The stop, or the towns.
    pub at: PlaceId,
    /// Where they are going in the end (the towns, or a village place).
    pub to: PlaceId,
    pub since: Tick,
    /// Children travelling with them.
    pub carry: Vec<ResidentId>,
}
persist_struct!(Waiter {
    who,
    at,
    to,
    since,
    carry
});

/// What a household spent on bus fares, this week and last.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FareBook {
    pub household: HouseholdId,
    pub week_p: i64,
    pub last_week_p: i64,
}
persist_struct!(FareBook {
    household,
    week_p,
    last_week_p
});

/// Running totals since the service began.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BusStats {
    pub runs: u64,
    pub duplicates: u64,
    pub boardings: u64,
    pub fares_p: i64,
    /// Times someone was left at a stop because the bus was full.
    pub left_behind: u64,
    /// Calls the bus could not make (road closed or gone).
    pub calls_cancelled: u64,
    /// Times someone gave up waiting and missed work.
    pub gave_up: u64,
}
persist_struct!(BusStats {
    runs,
    duplicates,
    boardings,
    fares_p,
    left_behind,
    calls_cancelled,
    gave_up
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BusService {
    /// Runs while the village has a bus stop (worlds with transport only).
    pub enabled: bool,
    pub seats: u32,
    pub fare_p: i64,
    pub buses: Vec<Bus>,
    /// Runs under way, in the order they started.
    pub runs: Vec<Run>,
    pub next_run: u32,
    /// In the order they arrived.
    pub waiting: Vec<Waiter>,
    /// Second buses the company puts on, by hour of departure from the towns
    /// (6 to 19), after people were left behind.
    pub duplicates: Vec<(u64, u32)>,
    /// Fare spending by household, sorted by household.
    pub books: Vec<FareBook>,
    /// People who gave up on getting to work today, with the day.
    pub off_work: Vec<(ResidentId, u64)>,
    pub stats: BusStats,
}
persist_struct!(BusService {
    enabled,
    seats,
    fare_p,
    buses,
    runs,
    next_run,
    waiting,
    duplicates,
    books,
    off_work,
    stats
});

impl BusService {
    pub fn run(&self, id: u32) -> Option<&Run> {
        self.runs.iter().find(|r| r.id == id)
    }
    pub fn run_mut(&mut self, id: u32) -> Option<&mut Run> {
        self.runs.iter_mut().find(|r| r.id == id)
    }
    /// The run a bus is on.
    pub fn run_of_bus(&self, b: BusId) -> Option<&Run> {
        match self.buses.get(b.index())?.state {
            BusState::OnRun(r) => self.run(r),
            BusState::Depot => None,
        }
    }
    pub fn waiter(&self, r: ResidentId) -> Option<&Waiter> {
        self.waiting.iter().find(|w| w.who == r)
    }
    /// Add to a household's fares this week.
    pub fn spend(&mut self, h: HouseholdId, p: i64) {
        match self.books.binary_search_by_key(&h, |b| b.household) {
            Ok(i) => self.books[i].week_p += p,
            Err(i) => self.books.insert(
                i,
                FareBook {
                    household: h,
                    week_p: p,
                    last_week_p: 0,
                },
            ),
        }
    }
    pub fn last_week_p(&self, h: HouseholdId) -> i64 {
        self.books
            .binary_search_by_key(&h, |b| b.household)
            .map(|i| self.books[i].last_week_p)
            .unwrap_or(0)
    }
    pub fn roll_week(&mut self) {
        for b in &mut self.books {
            b.last_week_p = std::mem::take(&mut b.week_p);
        }
    }
    pub fn duplicates_at(&self, hour: u64) -> u32 {
        self.duplicates
            .iter()
            .find(|(h, _)| *h == hour)
            .map(|x| x.1)
            .unwrap_or(0)
    }
    pub fn is_off_work(&self, r: ResidentId, day: u64) -> bool {
        self.off_work.contains(&(r, day))
    }
}
