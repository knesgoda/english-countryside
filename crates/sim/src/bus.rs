//! The county bus (SYS-10, part 2a).
//!
//! Once the village has a bus stop, the county bus company runs an hourly bus
//! from the towns, Monday to Saturday, 06:00 to 19:00. Each run crosses the
//! county boundary, calls at every stop it can reach (nearest first) and goes
//! back to the towns. Villagers who work in the towns and have no car walk to
//! their stop, wait in the order they came, get on while there are seats, pay
//! the fare, ride, get off and walk on. Nobody is moved anywhere the bus did
//! not take them: a full bus leaves people waiting, a call the bus cannot
//! make (a road closed or gone) is cancelled with the reason, and people who
//! give up go home and miss work.
//!
//! Buses are real records (`BUS` ids) owned by the county bus company in the
//! towns. Their drivers live in the towns and are not village residents.

use crate::daily::weekday;
use crate::geo::{Mode, RouteFail};
use crate::model::*;
use crate::transport::{kerb_path, REGION_KM, REGION_LEG};
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{fmt_clock, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};
use std::sync::Arc;

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;

/// About 25 mph on village roads.
pub const BUS_MM_PER_TICK: i64 = 11_000;
/// A single-decker.
pub const BUS_SEATS: u32 = 30;
/// A single fare (the £3 cap on English bus fares in 2026). Children ride free.
pub const BUS_FARE_P: i64 = 300;
/// First and last departures from the towns, on the hour.
pub const FIRST_HOUR: u64 = 6;
pub const LAST_HOUR: u64 = 19;
/// Time the timetable allows at each stop.
pub const CALL_DWELL: Tick = MIN;
/// Per person getting on or off, and the shortest stop.
const BOARD_TICKS: Tick = 4;
const MIN_DWELL: Tick = 20;
/// Planners aim to be at the stop this long before the bus is due.
pub const STOP_EARLY: Tick = 2 * MIN;
/// In the towns, people need this long to reach the bus station.
pub const TOWN_CATCH: Tick = 5 * MIN;
/// Someone at a village stop gives up when no bus will take them within this
/// long of arriving at the stop.
pub const GIVE_UP_WAIT: Tick = 75 * MIN;
/// A bus held by a closed road tries again after this long.
const HELD_RETRY: Tick = 5 * MIN;
/// Second buses the company will put on one departure.
const MAX_DUPLICATES: u32 = 6;
/// How many days ahead the planners look in the timetable.
const LOOKAHEAD_DAYS: u64 = 3;

/// The timetable's shape: the stops the bus can reach from the county
/// boundary (counting roads closed for now), in calling order, with the time
/// from leaving the towns to each call, and back to the towns.
#[derive(Clone, Debug, Default)]
pub struct BusTimes {
    /// Where the regional road meets the village roads.
    pub boundary: Option<NodeId>,
    /// (stop, kerb node, time after leaving the towns).
    pub stops: Vec<(PlaceId, NodeId, Tick)>,
    pub back: Tick,
}

impl BusTimes {
    pub fn offset(&self, stop: PlaceId) -> Option<Tick> {
        self.stops.iter().find(|s| s.0 == stop).map(|s| s.2)
    }
}

fn bus_ticks(length_mm: i64) -> Tick {
    ((length_mm + BUS_MM_PER_TICK - 1) / BUS_MM_PER_TICK) as Tick
}

fn hour_of(t: Tick) -> u64 {
    (t % TICKS_PER_DAY) / HOUR
}

impl World {
    // ------------------------------------------------------------ timetable

    /// The timetable's shape (cached until the network changes).
    pub fn bus_times(&self) -> Arc<BusTimes> {
        self.bus_times
            .get_or_init(|| Arc::new(self.compute_bus_times()))
            .clone()
    }

    fn compute_bus_times(&self) -> BusTimes {
        let g = &self.graph;
        let Some(gw) = self.gateway_place() else {
            return BusTimes::default();
        };
        let Some(gk) = kerb_path(g, self.place(gw).node).map(|r| *r.nodes.last().unwrap()) else {
            return BusTimes::default();
        };
        let mut cands: Vec<(i64, PlaceId, NodeId)> = Vec::new();
        for p in self.places.iter().filter(|p| p.kind == PlaceKind::BusStop) {
            let Some(k) = kerb_path(g, p.node).map(|r| *r.nodes.last().unwrap()) else {
                continue;
            };
            if let Some(r) = g.route_through_closures(gk, k, Mode::Car) {
                cands.push((r.length_mm, p.id, k));
            }
        }
        cands.sort();
        let mut t = REGION_LEG;
        let mut cur = gk;
        let mut stops = Vec::new();
        for (_, p, k) in cands {
            let len = g
                .route_through_closures(cur, k, Mode::Car)
                .map(|r| r.length_mm)
                .unwrap_or(0);
            t += bus_ticks(len);
            stops.push((p, k, t));
            t += CALL_DWELL;
            cur = k;
        }
        let len = g
            .route_through_closures(cur, gk, Mode::Car)
            .map(|r| r.length_mm)
            .unwrap_or(0);
        BusTimes {
            boundary: Some(gk),
            stops,
            back: t + bus_ticks(len) + REGION_LEG,
        }
    }

    /// Departures from the towns at or after `t`, for the next few days.
    pub fn bus_departures(&self, t: Tick) -> Vec<Tick> {
        let first = t / TICKS_PER_DAY + 1;
        let mut v = Vec::new();
        for day in first..first + LOOKAHEAD_DAYS {
            if weekday(day) >= 6 {
                continue; // no Sunday service
            }
            for h in FIRST_HOUR..=LAST_HOUR {
                let d = (day - 1) * TICKS_PER_DAY + h * HOUR;
                if d >= t {
                    v.push(d);
                }
            }
        }
        v
    }

    /// The stop nearest `place` on foot that the bus calls at, and the
    /// planning estimate of the walk.
    pub fn stop_near(&self, place: PlaceId) -> Option<(PlaceId, Tick)> {
        let times = self.bus_times();
        if times.stops.is_empty() {
            return None;
        }
        let reach = self.walk_reach(self.place(place).node);
        times
            .stops
            .iter()
            .filter(|s| reach[self.place(s.0).node.index()])
            .map(|s| (self.walk_est(place, s.0), s.0))
            .min()
            .map(|(t, s)| (s, t))
    }

    /// Does a leg between these places go by bus or train for someone
    /// without a car?
    pub fn is_bus_leg(&self, a: PlaceId, b: PlaceId) -> bool {
        (self.bus.enabled || self.rail.running) && self.is_region(a) != self.is_region(b)
    }

    /// Does `rid` take the bus or the train to and from the towns (no car of
    /// their own)?
    pub fn rides_bus(&self, rid: ResidentId) -> bool {
        (self.bus.enabled || self.rail.running)
            && self.commuter_car(rid).is_none()
            && !self.own_car_to_hand(rid)
    }

    /// By bus from `a` to `b` setting off no earlier than `dep`: when to set
    /// off, and when they get there. One of the two is the towns.
    pub fn bus_only_trip(&self, a: PlaceId, b: PlaceId, dep: Tick) -> Option<(Tick, Tick)> {
        if !self.bus.enabled {
            return None;
        }
        let times = self.bus_times();
        if self.is_region(b) {
            let (stop, walk) = self.stop_near(a)?;
            let off = times.offset(stop)?;
            let min_leave = (dep + STOP_EARLY + walk).saturating_sub(off);
            let leaves = *self.bus_departures(min_leave).first()?;
            Some((leaves + off - STOP_EARLY - walk, leaves + times.back))
        } else {
            let (stop, walk) = self.stop_near(b)?;
            let off = times.offset(stop)?;
            let leaves = *self.bus_departures(dep + TOWN_CATCH).first()?;
            Some((dep, leaves + off + walk))
        }
    }

    /// The latest bus from `a` to `b` that gets there by `by`: when to set
    /// off, and when they get there.
    pub fn bus_only_trip_by(&self, a: PlaceId, b: PlaceId, by: Tick) -> Option<(Tick, Tick)> {
        if !self.bus.enabled {
            return None;
        }
        let times = self.bus_times();
        let from = by.saturating_sub(LOOKAHEAD_DAYS * TICKS_PER_DAY / 2);
        let deps = self.bus_departures(from);
        if self.is_region(b) {
            let (stop, walk) = self.stop_near(a)?;
            let off = times.offset(stop)?;
            let leaves = deps.into_iter().rev().find(|l| l + times.back <= by)?;
            Some((
                (leaves + off).saturating_sub(STOP_EARLY + walk),
                leaves + times.back,
            ))
        } else {
            let (stop, walk) = self.stop_near(b)?;
            let off = times.offset(stop)?;
            let leaves = deps.into_iter().rev().find(|l| l + off + walk <= by)?;
            Some((leaves.saturating_sub(TOWN_CATCH), leaves + off + walk))
        }
    }

    /// When the bus is next due at `stop` after `t` (the timetable).
    pub fn next_call_at(&self, stop: PlaceId, t: Tick) -> Option<Tick> {
        let off = self.bus_times().offset(stop)?;
        self.bus_departures(t.saturating_sub(off))
            .into_iter()
            .map(|l| l + off)
            .find(|c| *c >= t)
    }

    // ------------------------------------------------------------ service

    /// A bus stop was built. In a world with transport, the county starts
    /// running buses.
    pub(crate) fn bus_stop_built(&mut self) {
        if !self.transport.enabled || self.bus.enabled {
            return;
        }
        self.bus.enabled = true;
        self.bus.seats = BUS_SEATS;
        self.bus.fare_p = BUS_FARE_P;
        self.log("the county bus company starts a service to the village");
        let now = self.tick;
        self.schedule_bus_leave(now);
    }

    fn schedule_bus_leave(&mut self, after: Tick) {
        if let Some(t) = self.bus_departures(after).first().copied() {
            let day = t / TICKS_PER_DAY + 1;
            self.schedule(
                t,
                Event::BusLeave {
                    day,
                    hour: hour_of(t),
                },
            );
        }
    }

    pub(crate) fn on_bus_leave(&mut self, _day: u64, hour: u64) {
        if !self.bus.enabled {
            return;
        }
        let after = self.tick + 1;
        self.schedule_bus_leave(after);
        let times = self.bus_times();
        if times.stops.is_empty() {
            return; // no stop the bus can reach
        }
        for k in 0..=self.bus.duplicates_at(hour) {
            self.start_run(&times, k > 0);
        }
        // More people waiting in the towns than these buses took: the
        // company sends another bus at once.
        let leaves = self.tick;
        while let Some(region) = self.transport.region {
            let waiting = self
                .bus
                .waiting
                .iter()
                .any(|w| w.at == region && w.since + TOWN_CATCH <= leaves);
            if !waiting {
                break;
            }
            let before = self.bus.waiting.len();
            self.start_run(&times, true);
            if self.bus.waiting.len() == before {
                break; // nobody could get on (no stop for them)
            }
        }
    }

    /// A bus in the depot, or a new one if all are out.
    fn free_bus(&mut self) -> BusId {
        if let Some(b) = self.bus.buses.iter().find(|b| b.state == BusState::Depot) {
            return b.id;
        }
        let id = BusId(self.bus.buses.len() as u32);
        self.bus.buses.push(Bus {
            id,
            state: BusState::Depot,
            driven_m: 0,
            runs: 0,
            note: "single-decker, county bus company".into(),
        });
        self.log(format!("the county bus company brings out {id}"));
        id
    }

    fn start_run(&mut self, times: &BusTimes, duplicate: bool) -> u32 {
        let leaves = self.tick;
        let bus = self.free_bus();
        let id = self.bus.next_run;
        self.bus.next_run += 1;
        let calls = times
            .stops
            .iter()
            .map(|(s, _, off)| Call {
                stop: *s,
                due: leaves + off,
                arrived: None,
                departed: None,
                cancelled: String::new(),
            })
            .collect();
        self.bus.runs.push(Run {
            id,
            bus,
            leaves,
            duplicate,
            phase: RunPhase::ToBoundary,
            calls,
            next: 0,
            at: times.boundary.unwrap_or(NodeId(0)),
            leg: None,
            riders: vec![],
            step: 0,
            back_due: leaves + times.back,
            note: String::new(),
        });
        self.bus.buses[bus.index()].state = BusState::OnRun(id);
        self.bus.stats.runs += 1;
        if duplicate {
            self.bus.stats.duplicates += 1;
        }
        self.board_in_towns(id);
        if self.bus_can_enter(id) {
            self.run_step_at(id, leaves + REGION_LEG);
        } else {
            self.hold_in_towns(id);
        }
        id
    }

    fn hold_in_towns(&mut self, run: u32) {
        let now = self.tick;
        if let Some(r) = self.bus.run_mut(run) {
            r.phase = RunPhase::HeldInTowns;
            r.note = "held in the towns: the road into the village is closed".into();
        }
        self.run_step_at(run, now + HELD_RETRY);
    }

    /// Can the bus get from the boundary to any of its calls now?
    fn bus_can_enter(&mut self, run: u32) -> bool {
        // Not over a shut county road (T-25).
        if self.road_shut() {
            return false;
        }
        let Some(r) = self.bus.run(run) else {
            return false;
        };
        let at = r.at;
        let stops: Vec<PlaceId> = r.calls.iter().map(|c| c.stop).collect();
        stops.into_iter().any(|s| {
            let k = self.stop_kerb(s);
            k.is_some_and(|k| self.graph.route(at, k, Mode::Car).is_ok())
        })
    }

    fn stop_kerb(&self, stop: PlaceId) -> Option<NodeId> {
        kerb_path(&self.graph, self.place(stop).node).map(|r| *r.nodes.last().unwrap())
    }

    /// The bus sets off on its leg; junction controls decide when it gets
    /// to the end of it.
    fn bus_motion(&mut self, run: u32, route: &ec_sim_core::Route) {
        let (bus, depart) = {
            let r = self.bus.run(run).unwrap();
            (r.bus, r.leg.as_ref().unwrap().depart)
        };
        self.set_motion(
            MoverId::Bus(bus),
            route,
            depart,
            0,
            BUS_MM_PER_TICK,
            crate::traffic::BUS_SPACE_MM,
        );
    }

    /// The bus reaches the end of its leg at `t`.
    pub(crate) fn bus_leg_end_at(&mut self, run: u32, t: Tick) {
        self.run_step_at(run, t);
    }

    fn run_step_at(&mut self, run: u32, t: Tick) {
        let Some(r) = self.bus.run_mut(run) else {
            return;
        };
        r.step += 1;
        let step = r.step;
        self.schedule(t, Event::BusStep { run, step });
    }

    pub(crate) fn on_bus_step(&mut self, run: u32, step: u64) {
        let Some(r) = self.bus.run(run) else {
            return;
        };
        if r.step != step {
            return; // superseded
        }
        let now = self.tick;
        match r.phase {
            RunPhase::HeldInTowns => {
                if self.bus_can_enter(run) {
                    let r = self.bus.run_mut(run).unwrap();
                    r.phase = RunPhase::ToBoundary;
                    r.note.clear();
                    self.run_step_at(run, now + REGION_LEG);
                } else {
                    self.run_step_at(run, now + HELD_RETRY);
                }
            }
            RunPhase::ToBoundary => {
                // The county road shut while it was on its way in (T-25):
                // it turns back and waits in the towns.
                if let Some(why) = self.road_shut_why() {
                    let r = self.bus.run_mut(run).unwrap();
                    r.phase = RunPhase::HeldInTowns;
                    r.note = format!("turned back to the towns: {why}");
                    self.run_step_at(run, now + REGION_LEG);
                    return;
                }
                self.gateway_bus(true);
                self.bus_next_leg(run)
            }
            RunPhase::Held => self.bus_next_leg(run),
            RunPhase::Driving => {
                let b = self.bus.run(run).unwrap().bus;
                self.end_motion(MoverId::Bus(b));
                let r = self.bus.run_mut(run).unwrap();
                let leg = r.leg.take().unwrap();
                r.at = *leg.route.nodes.last().unwrap();
                let (bus, heading_back) = (r.bus, r.next as usize >= r.calls.len());
                self.bus.buses[bus.index()].driven_m += leg.route.length_mm / 1000;
                if heading_back {
                    self.bus_out_or_wait(run);
                } else {
                    self.bus_call(run);
                }
            }
            RunPhase::AtStop => {
                let r = self.bus.run_mut(run).unwrap();
                let i = r.next as usize;
                r.calls[i].departed = Some(now);
                r.next += 1;
                self.bus_next_leg(run);
            }
            RunPhase::ToTowns => self.bus_back_in_towns(run),
        }
    }

    /// From where the bus is, drive to the next call it can reach; calls it
    /// cannot reach are cancelled with the reason. After the last call, back
    /// to the boundary; if even that road is closed, wait.
    fn bus_next_leg(&mut self, run: u32) {
        let now = self.tick;
        let r = self.bus.run(run).unwrap().clone();
        let mut skipped: Vec<(usize, String)> = Vec::new();
        for i in r.next as usize..r.calls.len() {
            if !r.calls[i].cancelled.is_empty() {
                continue;
            }
            let Some(k) = self.stop_kerb(r.calls[i].stop) else {
                skipped.push((i, "the stop has no road beside it".into()));
                continue;
            };
            match self.graph.route(r.at, k, Mode::Car) {
                Ok(route) => {
                    for (j, why) in skipped {
                        self.cancel_call(run, j, &why);
                    }
                    let arrive = now + bus_ticks(route.length_mm);
                    let rr = self.bus.run_mut(run).unwrap();
                    rr.next = i as u32;
                    rr.phase = RunPhase::Driving;
                    rr.note.clear();
                    rr.leg = Some(BusLeg {
                        route: route.clone(),
                        depart: now,
                        arrive,
                    });
                    self.bus_motion(run, &route);
                    return;
                }
                Err(RouteFail::Closed { .. }) => {
                    skipped.push((i, "the road is closed for repair".into()))
                }
                Err(RouteFail::NoConnection) => skipped.push((i, "there is no road to it".into())),
            }
        }
        for (j, why) in skipped {
            self.cancel_call(run, j, &why);
        }
        let ncalls = r.calls.len() as u32;
        let boundary = self.bus_times().boundary.unwrap_or(r.at);
        if r.at == boundary {
            self.bus.run_mut(run).unwrap().next = ncalls;
            self.bus_out_or_wait(run);
            return;
        }
        match self.graph.route(r.at, boundary, Mode::Car) {
            Ok(route) => {
                let arrive = now + bus_ticks(route.length_mm);
                let rr = self.bus.run_mut(run).unwrap();
                rr.next = ncalls;
                rr.phase = RunPhase::Driving;
                rr.note.clear();
                rr.leg = Some(BusLeg {
                    route: route.clone(),
                    depart: now,
                    arrive,
                });
                self.bus_motion(run, &route);
            }
            Err(_) => {
                let rr = self.bus.run_mut(run).unwrap();
                rr.next = ncalls;
                rr.phase = RunPhase::Held;
                rr.note = "waiting: the road back to the towns is closed".into();
                self.run_step_at(run, now + HELD_RETRY);
            }
        }
    }

    /// At the boundary on the way back: over the county road to the towns,
    /// or, while it is shut, wait there (T-25).
    fn bus_out_or_wait(&mut self, run: u32) {
        let now = self.tick;
        if let Some(why) = self.road_shut_why() {
            let rr = self.bus.run_mut(run).unwrap();
            rr.phase = RunPhase::Held;
            rr.note = format!("waiting at the county boundary: {why}");
            self.run_step_at(run, now + HELD_RETRY);
            return;
        }
        let rr = self.bus.run_mut(run).unwrap();
        rr.phase = RunPhase::ToTowns;
        rr.note.clear();
        self.gateway_bus(false);
        self.run_step_at(run, now + REGION_LEG);
    }

    /// The bus cannot make a call: people waiting there are told, and anyone
    /// on board for that stop gets off at the next call instead (or rides
    /// back to the towns if there is none).
    fn cancel_call(&mut self, run: u32, i: usize, why: &str) {
        let r = self.bus.run_mut(run).unwrap();
        r.calls[i].cancelled = why.to_string();
        let stop = r.calls[i].stop;
        let leaves = r.leaves;
        let instead = r.calls[i + 1..]
            .iter()
            .find(|c| c.cancelled.is_empty())
            .map(|c| c.stop)
            .or(self.transport.region);
        let moved: Vec<ResidentId> = r
            .riders
            .iter()
            .filter(|x| x.to == stop)
            .map(|x| x.who)
            .collect();
        if let Some(instead) = instead {
            for x in r.riders.iter_mut().filter(|x| x.to == stop) {
                x.to = instead;
            }
            for who in &moved {
                if let ResState::Riding { to, .. } = &mut self.residents[who.index()].state {
                    *to = instead;
                }
            }
        }
        self.bus.stats.calls_cancelled += 1;
        let stop_name = self.place(stop).name.clone();
        self.log(format!(
            "the {} bus did not call at {stop_name}: {why}",
            fmt_clock(leaves)
        ));
        let waiting: Vec<ResidentId> = self
            .bus
            .waiting
            .iter()
            .filter(|w| w.at == stop)
            .map(|w| w.who)
            .collect();
        for who in waiting {
            let msg = format!(
                "the {} bus could not get to {stop_name}: {why}",
                fmt_clock(leaves)
            );
            self.bus_missed(who, &msg);
        }
    }

    /// The bus is at the stop of its next call: people get off, people
    /// waiting get on while there are seats, and it waits for its time.
    fn bus_call(&mut self, run: u32) {
        let now = self.tick;
        let r = self.bus.run_mut(run).unwrap();
        r.phase = RunPhase::AtStop;
        let i = r.next as usize;
        r.calls[i].arrived = Some(now);
        let stop = r.calls[i].stop;
        let due = r.calls[i].due;
        let (off, stay): (Vec<Rider>, Vec<Rider>) = std::mem::take(&mut r.riders)
            .into_iter()
            .partition(|x| x.to == stop);
        r.riders = stay;
        for x in &off {
            self.residents[x.who.index()].state = ResState::At(stop);
            self.part_touch(x.who);
        }
        let mut moved = off.len() as u64;
        let (boarded, mut left) = self.board_at_stop(run, stop);
        moved += boarded;
        // Another bus on the same departure is right behind: nobody is left
        // behind yet.
        let leaves = self.bus.run(run).unwrap().leaves;
        let behind = self.bus.runs.iter().any(|r| {
            r.id != run
                && r.leaves == leaves
                && r.calls
                    .iter()
                    .any(|c| c.stop == stop && c.arrived.is_none() && c.cancelled.is_empty())
        });
        if behind {
            left.clear();
        }
        let ready = now + (BOARD_TICKS * moved).max(MIN_DWELL);
        let depart = ready.max(due + CALL_DWELL);
        self.run_step_at(run, depart);
        for x in off.iter().filter(|x| x.with.is_none()) {
            self.after_bus(x.who, stop);
        }
        if !left.is_empty() {
            let r = self.bus.run(run).unwrap();
            let hour = hour_of(r.leaves);
            let leaves = r.leaves;
            for who in &left {
                self.bus.stats.left_behind += 1;
                self.bus_missed(*who, "the bus was full");
            }
            self.add_duplicate(hour, leaves, left.len());
        }
    }

    /// People were left behind: the company puts another bus on that
    /// departure from the next day.
    fn add_duplicate(&mut self, hour: u64, leaves: Tick, left: usize) {
        let n = self.bus.duplicates_at(hour);
        if n >= MAX_DUPLICATES {
            return;
        }
        match self.bus.duplicates.iter_mut().find(|(h, _)| *h == hour) {
            Some(x) => x.1 = n + 1,
            None => {
                self.bus.duplicates.push((hour, 1));
                self.bus.duplicates.sort();
            }
        }
        self.log(format!(
            "{left} people were left behind by the {} bus: another bus runs at that time from tomorrow",
            fmt_clock(leaves)
        ));
    }

    /// Board people waiting at `stop` for the towns, in the order they came.
    /// Returns how many got on, and who was left behind for want of seats.
    fn board_at_stop(&mut self, run: u32, stop: PlaceId) -> (u64, Vec<ResidentId>) {
        let Some(region) = self.transport.region else {
            return (0, vec![]);
        };
        let queue: Vec<Waiter> = self
            .bus
            .waiting
            .iter()
            .filter(|w| w.at == stop && self.is_region(w.to))
            .cloned()
            .collect();
        let mut moved = 0;
        let mut left = Vec::new();
        for w in queue {
            let used = self.bus.run(run).unwrap().riders.len() as u32;
            let need = 1 + w.carry.len() as u32;
            if used + need > self.bus.seats {
                left.push(w.who);
                continue;
            }
            let h = self.resident(w.who).household;
            if self.finance.enabled && self.households[h.index()].cash_p < self.bus.fare_p {
                self.give_up_bus(w.who, "could not pay the bus fare");
                continue;
            }
            self.board(run, &w, region);
            moved += need as u64;
        }
        (moved, left)
    }

    /// Board people waiting in the towns, in the order they came, for the
    /// run about to leave.
    fn board_in_towns(&mut self, run: u32) {
        let Some(region) = self.transport.region else {
            return;
        };
        let r = self.bus.run(run).unwrap();
        let leaves = r.leaves;
        let calls: Vec<PlaceId> = r
            .calls
            .iter()
            .filter(|c| c.cancelled.is_empty())
            .map(|c| c.stop)
            .collect();
        let queue: Vec<Waiter> = self
            .bus
            .waiting
            .iter()
            .filter(|w| w.at == region && w.since + TOWN_CATCH <= leaves)
            .cloned()
            .collect();
        for w in queue {
            let used = self.bus.run(run).unwrap().riders.len() as u32;
            if used + 1 + w.carry.len() as u32 > self.bus.seats {
                continue;
            }
            // The call nearest on foot to where they are going.
            let reach = self.walk_reach(self.place(w.to).node);
            let Some(to) = calls
                .iter()
                .filter(|s| reach[self.place(**s).node.index()])
                .map(|s| (self.walk_est(w.to, *s), *s))
                .min()
                .map(|x| x.1)
            else {
                continue;
            };
            self.board(run, &w, to);
        }
    }

    /// `w` (and any children with them) get on, getting off at `to`. The
    /// adult pays the fare.
    fn board(&mut self, run: u32, w: &Waiter, to: PlaceId) {
        let now = self.tick;
        self.bus.waiting.retain(|x| x.who != w.who);
        let bus = self.bus.run(run).unwrap().bus;
        let purpose = {
            let r = self.resident(w.who);
            r.plan
                .get(r.plan_idx as usize)
                .map(|a| a.purpose)
                .unwrap_or(Purpose::Home)
        };
        let mut riders = vec![Rider {
            who: w.who,
            to,
            boarded: now,
            with: None,
        }];
        for c in &w.carry {
            if self.resident(*c).state == ResState::At(w.at) {
                riders.push(Rider {
                    who: *c,
                    to,
                    boarded: now,
                    with: Some(w.who),
                });
            }
        }
        let note = if self.is_region(to) {
            "on the bus to the towns".to_string()
        } else {
            format!("on the bus to {}", self.places[to.index()].name)
        };
        for x in &riders {
            let r = &mut self.residents[x.who.index()];
            r.trip_seq += 1;
            r.state = ResState::Riding {
                bus,
                to,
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
        self.bus.stats.boardings += riders.len() as u64;
        self.bus.run_mut(run).unwrap().riders.extend(riders);
        if self.finance.enabled && self.bus.fare_p > 0 {
            let h = self.resident(w.who).household;
            let paid = self.move_money(
                Account::Household(h),
                Account::External,
                self.bus.fare_p,
                "bus fare",
                None,
            );
            self.bus.spend(h, paid);
            self.bus.stats.fares_p += paid;
        }
    }

    /// The run is back in the towns: everyone on board gets off there, and
    /// the bus goes back to the depot.
    fn bus_back_in_towns(&mut self, run: u32) {
        let Some(i) = self.bus.runs.iter().position(|r| r.id == run) else {
            return;
        };
        let r = self.bus.runs.remove(i);
        let b = &mut self.bus.buses[r.bus.index()];
        b.state = BusState::Depot;
        b.runs += 1;
        b.driven_m += 2 * REGION_KM * 1000;
        let Some(region) = self.transport.region else {
            debug_assert!(r.riders.is_empty());
            return;
        };
        for x in &r.riders {
            self.residents[x.who.index()].state = ResState::At(region);
        }
        for x in &r.riders {
            self.part_touch(x.who);
        }
        for x in r.riders.iter().filter(|x| x.with.is_none()) {
            self.after_bus(x.who, region);
        }
    }

    /// `rid` got off at `place`: the leg ends there, or they go on from it.
    fn after_bus(&mut self, rid: ResidentId, place: PlaceId) {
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

    // ------------------------------------------------------------ waiting

    /// Set off by bus on `act`: walk to the stop, or wait here (at a stop,
    /// or in the towns).
    pub(crate) fn bus_depart(&mut self, rid: ResidentId, here: PlaceId, act: &Activity) {
        if self.is_region(here) || self.place(here).kind == PlaceKind::BusStop {
            // Off work: waiting for the bus home is not paid time.
            self.clock_off(rid, here);
            self.join_queue(rid, here, act.dest, act.carry.clone());
            return;
        }
        match self.stop_near(here) {
            Some((stop, _)) => {
                self.leave_queue(rid);
                if let Err(f) = self.start_walk(rid, here, stop, act.purpose, &act.carry) {
                    let why = match f {
                        RouteFail::Closed { .. } => "the way to the bus stop is closed",
                        RouteFail::NoConnection => "there is no way to the bus stop",
                    };
                    self.give_up_bus(rid, why);
                }
            }
            None => self.give_up_bus(rid, "no bus calls within walking distance"),
        }
    }

    fn join_queue(&mut self, rid: ResidentId, at: PlaceId, to: PlaceId, carry: Vec<ResidentId>) {
        let now = self.tick;
        if let Some(w) = self.bus.waiting.iter_mut().find(|w| w.who == rid) {
            if w.at == at {
                w.to = to;
                w.carry = carry;
                return;
            }
        }
        self.leave_queue(rid);
        self.bus.waiting.push(Waiter {
            who: rid,
            at,
            to,
            since: now,
            carry,
        });
        let note = if self.is_region(at) {
            match self.bus_departures(now + TOWN_CATCH).first() {
                Some(t) => format!("in the towns, waiting for the {} bus home", fmt_clock(*t)),
                None => "in the towns, waiting for a bus home".into(),
            }
        } else {
            let name = self.place(at).name.clone();
            match self.next_call_at(at, now) {
                Some(t) => format!(
                    "waiting at {name} for the bus to the towns (due {})",
                    fmt_clock(t)
                ),
                None => format!("waiting at {name} for a bus to the towns"),
            }
        };
        self.residents[rid.index()].last_note = note;
        if !self.is_region(at) {
            self.schedule(
                now + GIVE_UP_WAIT,
                Event::BusWait {
                    resident: rid,
                    since: now,
                },
            );
        }
        // A bus may be standing here (or still in the towns) right now.
        let standing = self
            .bus
            .runs
            .iter()
            .find(|r| match r.phase {
                RunPhase::AtStop => r.calls.get(r.next as usize).is_some_and(|c| c.stop == at),
                RunPhase::HeldInTowns => self.is_region(at),
                _ => false,
            })
            .map(|r| r.id);
        if let Some(run) = standing {
            if self.is_region(at) {
                self.board_in_towns(run);
            } else {
                let (_, left) = self.board_at_stop(run, at);
                for who in left {
                    self.bus_missed(who, "the bus was full");
                }
            }
        }
    }

    /// `rid` stops waiting for a bus or a train.
    pub(crate) fn leave_queue(&mut self, rid: ResidentId) {
        self.leave_bus_queue(rid);
        self.leave_rail_queue(rid);
        self.leave_line_queue(rid);
    }

    /// `rid` stops waiting for a bus.
    pub(crate) fn leave_bus_queue(&mut self, rid: ResidentId) {
        if self.bus.enabled {
            self.bus.waiting.retain(|w| w.who != rid);
        }
    }

    /// A bus went without `rid` (full, or it could not call). At a village
    /// stop they wait for the next one if it comes soon enough, otherwise
    /// they give up; in the towns they wait.
    fn bus_missed(&mut self, rid: ResidentId, why: &str) {
        let Some(w) = self.bus.waiter(rid).cloned() else {
            return;
        };
        let now = self.tick;
        if self.is_region(w.at) {
            let note = format!("waiting in the towns: {why}");
            let r = &mut self.residents[rid.index()];
            if r.last_note != note {
                r.exception(now, note.clone());
                r.last_note = note;
            }
            return;
        }
        let next = self.next_call_at(w.at, now + 1);
        match next {
            Some(t) if t <= w.since + GIVE_UP_WAIT => {
                let note = format!("waiting for the {} bus: {why}", fmt_clock(t));
                let r = &mut self.residents[rid.index()];
                r.exception(now, note.clone());
                r.last_note = note;
            }
            _ => self.give_up_bus(rid, why),
        }
    }

    pub(crate) fn on_bus_wait(&mut self, rid: ResidentId, since: Tick) {
        let Some(w) = self.bus.waiter(rid) else {
            return;
        };
        if w.since == since && !self.is_region(w.at) {
            self.give_up_bus(rid, "no bus came");
        }
    }

    /// `rid` will not get to the towns today: they stop waiting, miss work,
    /// and the household plans the rest of the day.
    pub(crate) fn give_up_bus(&mut self, rid: ResidentId, why: &str) {
        let carry = self
            .bus
            .waiter(rid)
            .map(|w| w.carry.clone())
            .unwrap_or_default();
        self.leave_queue(rid);
        // From the stop, home (the household then plans the rest of the day).
        let (home, state) = {
            let r = self.resident(rid);
            (r.home, r.state.clone())
        };
        if let ResState::At(here) = state {
            if here != home && self.place(here).kind == PlaceKind::BusStop {
                let _ = self.start_walk(rid, here, home, Purpose::Home, &carry);
            }
        }
        let now = self.tick;
        let day = now / TICKS_PER_DAY + 1;
        // Going to a funeral in the towns today (heritage), not to work.
        let funeral = self.funerals.open.iter().any(|f| {
            f.slot / TICKS_PER_DAY + 1 == day
                && self.is_region(f.place)
                && f.mourners.contains(&rid)
        });
        let note = if funeral {
            format!("did not get to the funeral in the towns: {why}")
        } else {
            format!("did not get to work in the towns: {why}")
        };
        self.log(format!("{rid} {note}"));
        if let Some(region) = self.transport.region {
            self.step_note(rid, region, &note);
        }
        let r = &mut self.residents[rid.index()];
        r.exception(now, note.clone());
        r.last_note = note;
        r.today.missed += 1;
        let h = r.household;
        if !self.bus.is_off_work(rid, day) {
            self.bus.off_work.push((rid, day));
        }
        self.bus.stats.gave_up += 1;
        self.schedule(now, Event::Replan { household: h });
    }

    /// Forget who stayed off work on earlier days.
    pub(crate) fn bus_new_day(&mut self, day: u64) {
        self.bus.off_work.retain(|x| x.1 >= day);
    }

    // ------------------------------------------------------------ queries

    /// Where a bus is on the map, if it is on the map.
    pub fn bus_pos_at(&self, b: BusId, tick: Tick) -> Option<PosMm> {
        let r = self.bus.run_of_bus(b)?;
        match r.phase {
            RunPhase::Driving => {
                let leg = r.leg.as_ref()?;
                if let Some(p) = self.mover_pos_at(MoverId::Bus(b), &leg.route, tick) {
                    return Some(p);
                }
                let d = (tick.saturating_sub(leg.depart) as i64) * BUS_MM_PER_TICK;
                Some(
                    self.graph
                        .pos_along(&leg.route.nodes, d.min(leg.route.length_mm)),
                )
            }
            RunPhase::AtStop | RunPhase::Held => Some(self.graph.node(r.at).pos),
            _ => None,
        }
    }

    /// Where someone on a bus is: with the bus, or at the boundary while the
    /// bus is beyond it.
    pub fn rider_pos_at(&self, b: BusId, tick: Tick) -> PosMm {
        self.bus_pos_at(b, tick).unwrap_or_else(|| {
            let n = self.bus_times().boundary.unwrap_or(NodeId(0));
            self.graph.node(n).pos
        })
    }

    /// When a rider gets off, as the timetable has it.
    pub fn ride_due(&self, b: BusId, to: PlaceId) -> Tick {
        match self.bus.run_of_bus(b) {
            Some(r) if self.is_region(to) => r.back_due.max(self.tick),
            Some(r) => r
                .calls
                .iter()
                .find(|c| c.stop == to)
                .map(|c| c.due)
                .unwrap_or(r.back_due)
                .max(self.tick),
            None => self.tick,
        }
    }

    /// The day's timetable at a stop, for the stop panel.
    pub fn stop_lines(&self, stop: PlaceId) -> Vec<String> {
        if !self.bus.enabled {
            return vec!["No bus yet: buses run in villages with work in the towns".into()];
        }
        let times = self.bus_times();
        let Some(off) = times.offset(stop) else {
            return vec![
                "The bus cannot reach this stop: there is no road to it from the county road"
                    .into(),
            ];
        };
        let now = self.tick;
        let next: Vec<String> = self
            .bus_departures(now.saturating_sub(off))
            .into_iter()
            .map(|l| l + off)
            .filter(|c| *c >= now)
            .take(4)
            .map(fmt_clock)
            .collect();
        let mut v = vec![
            "County bus to the towns: hourly, Monday to Saturday".into(),
            format!("Next buses here: {}", next.join(", ")),
        ];
        let waiting: Vec<String> = self
            .bus
            .waiting
            .iter()
            .filter(|w| w.at == stop)
            .map(|w| {
                format!(
                    "{} (since {})",
                    self.resident(w.who).name,
                    fmt_clock(w.since)
                )
            })
            .collect();
        v.push(if waiting.is_empty() {
            "Nobody waiting".into()
        } else {
            format!("Waiting: {}", waiting.join(", "))
        });
        v.push(format!(
            "Fare {}, children free; {} seats",
            self.money_of_day(self.bus.fare_p),
            self.bus.seats
        ));
        v
    }

    /// Lines for the village panel.
    pub fn bus_lines(&self) -> Vec<String> {
        if !self.bus.enabled {
            return vec![];
        }
        let riding: usize = self.bus.runs.iter().map(|r| r.riders.len()).sum();
        let on_map = self
            .bus
            .runs
            .iter()
            .filter(|r| {
                matches!(
                    r.phase,
                    RunPhase::Driving | RunPhase::AtStop | RunPhase::Held
                )
            })
            .count();
        let riders = self
            .transport
            .posts
            .iter()
            .filter_map(|j| self.jobs[j.index()].holder)
            .filter(|r| self.commuter_car(*r).is_none())
            .count();
        let s = &self.bus.stats;
        let n = self.bus.buses.len();
        vec![format!(
            "County bus: {n} {} ({on_map} in the village), {riding} on board, {} waiting; {riders} go to work by bus; {} left behind, {} calls missed so far",
            if n == 1 { "bus" } else { "buses" },
            self.bus.waiting.len(),
            s.left_behind,
            s.calls_cancelled
        )]
    }
}
