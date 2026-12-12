//! Cars and work in the wider region (SYS-10, part 1).
//!
//! Villagers who find no work in the village may take a post in the towns
//! beyond the map. They drive there on the regional road in their
//! household's car and back again after the shift. Cars are real records:
//! bought through the ledger, parked at home or in the region, driven by one
//! resident at a time, passed on with the household, and never removed.

use crate::geo::{Mode, RouteFail};
use crate::model::*;
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Route, Tick};
use ec_sim_geography::graph::Graph;

const MIN: Tick = TICKS_PER_MINUTE;

/// Village driving speed, about 29 mph.
pub const CAR_MM_PER_TICK: i64 = 13_000;
/// From the front door to the car (or back), at either end in the village.
pub const KERB: Tick = 30;
/// From the county boundary to the towns, each way, off the map.
pub const REGION_LEG: Tick = 20 * MIN;
/// The same leg in kilometres, for fuel.
pub const REGION_KM: i64 = 15;
/// A used car, bought from savings when someone takes a post in the region.
pub const CAR_PRICE_P: i64 = 300_000;
/// Savings a household keeps on top of the price before it buys a car.
pub const CAR_BUFFER_P: i64 = 50_000;
/// Car tax and insurance, a week.
pub const CAR_WEEKLY_P: i64 = 1_200;
/// Fuel, per kilometre driven.
pub const FUEL_P_PER_KM: i64 = 15;
/// The region takes on at most one villager per this many village homes.
pub const HOMES_PER_REGIONAL_POST: usize = 4;

/// Posts offered in the region, in turn: title, start and end hour, days
/// (Monday = bit 0).
const POSTS: [(&str, u64, u64, u32); 4] = [
    ("Warehouse operative", 7, 15, 0b001_1111),
    ("Office clerk", 9, 17, 0b001_1111),
    ("Care assistant", 8, 16, 0b011_1110),
    ("Shop worker", 10, 18, 0b011_1110),
];

/// How a drive is split: getting to the car (or out of the region), the
/// drive itself, and getting from the car (or into the region).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DriveTimes {
    pub before: Tick,
    pub driving: Tick,
    pub after: Tick,
}

impl World {
    pub(crate) fn start_transport(&mut self) {
        self.transport.enabled = true;
    }

    pub fn is_region(&self, p: PlaceId) -> bool {
        self.place(p).kind == PlaceKind::Region
    }

    /// The place standing for the towns beyond the map, made the first time
    /// anyone takes work there. It sits at the county boundary, beside the
    /// gateway, as a second unit of the same building.
    #[doc(hidden)]
    pub fn region_place(&mut self) -> Option<PlaceId> {
        if let Some(p) = self.transport.region {
            return Some(p);
        }
        let gw = self.gateway_place()?;
        let g = self.place(gw).clone();
        let uid = UnitId(self.units.len() as u32);
        let aid = AccessId(self.accesses.len() as u32);
        let pid = PlaceId(self.places.len() as u32);
        self.units.push(Unit {
            id: uid,
            building: g.building,
            floor: 0,
            usage: UnitUse::Workplace,
            label: "Work in the towns".into(),
        });
        self.accesses.push(AccessPoint {
            id: aid,
            building: g.building,
            unit: uid,
            kind: AccessKind::Public,
            node: g.node,
            label: "regional road (to the towns)".into(),
        });
        let b = &mut self.buildings[g.building.index()];
        b.units.push(uid);
        b.accesses.push(aid);
        self.places.push(Place {
            id: pid,
            name: "the towns".into(),
            kind: PlaceKind::Region,
            building: g.building,
            unit: uid,
            access: aid,
            node: g.node,
        });
        self.transport.region = Some(pid);
        self.places_by_kind = Default::default();
        self.jobs_at = Default::default();
        Some(pid)
    }

    /// Is this job a post in the region?
    pub fn is_regional_job(&self, j: JobId) -> bool {
        self.transport.posts.contains(&j)
    }

    /// The car someone in `h` uses to get to work, if `rid` may have it:
    /// one with no commuter, or whose commuter no longer works in the region
    /// from this household.
    pub(crate) fn free_car_for(&self, rid: ResidentId) -> Option<VehicleId> {
        let h = self.resident(rid).household;
        self.transport
            .cars_of(h)
            .find(|v| match v.commuter {
                None => true,
                Some(c) if c == rid => true,
                Some(c) => {
                    let o = self.resident(c);
                    o.state == ResState::Gone
                        || o.household != h
                        || !o.job.is_some_and(|j| self.is_regional_job(j))
                }
            })
            .map(|v| v.id)
    }

    /// The car `rid` drives to work, if they hold a regional post.
    pub fn commuter_car(&self, rid: ResidentId) -> Option<VehicleId> {
        self.transport
            .vehicles
            .iter()
            .find(|v| v.commuter == Some(rid) && v.state != VehicleState::Gone)
            .map(|v| v.id)
    }

    /// How many posts the region offers villagers: one per four homes built.
    fn regional_capacity(&self) -> usize {
        let homes = self.kind_index()[PlaceKind::Home as usize].len();
        homes.div_ceil(HOMES_PER_REGIONAL_POST).max(1)
    }

    /// `rid` found no work in the village. If the region has room and the
    /// household has a car for them (or can buy one), they take a post
    /// there. Returns the job.
    pub(crate) fn take_regional_post(&mut self, rid: ResidentId) -> Option<JobId> {
        self.take_regional_post_as(rid, false)
    }

    /// As `take_regional_post`; `moved_with_it`: a newcomer starting the
    /// job they moved with (the regional economy), who need not look.
    pub(crate) fn take_regional_post_as(
        &mut self,
        rid: ResidentId,
        moved_with_it: bool,
    ) -> Option<JobId> {
        if !self.transport.enabled {
            return None;
        }
        let held = self
            .transport
            .posts
            .iter()
            .filter(|j| self.jobs[j.index()].holder.is_some())
            .count();
        // The regional economy has no fixed number of posts: people find
        // them at the usual rate instead (below).
        if !self.regional.on && held >= self.regional_capacity() {
            return None;
        }
        let r = self.resident(rid);
        let (h, home) = (r.household, r.home);
        // A car they can use, or the savings for one (checked first: it is
        // cheap, and most people looking for work have neither).
        let car = self.free_car_for(rid);
        let cash = self.households[h.index()].cash_p;
        let by_car = car.is_some() || cash >= CAR_PRICE_P + CAR_BUFFER_P;
        // Otherwise the bus, from a stop within walking distance, with a
        // week of fares in hand.
        let by_bus = !by_car && self.transit_with_fares(home, cash);
        if !by_car && !by_bus {
            if self.regional.on {
                let note = if self.rail.running {
                    "looking for work: no car, not the savings for one, and no bus or train to the towns"
                } else {
                    "looking for work: no car, not the savings for one, and no bus to the towns"
                };
                let r = &mut self.residents[rid.index()];
                if r.last_note != note {
                    r.last_note = note.into();
                }
            }
            return None;
        }
        // Nobody takes up a post they cannot drive to over a shut county
        // road (T-25).
        if by_car && self.road_shut() {
            return None;
        }
        if self.regional.on {
            // There must be a road out for a car, or the bus, before anyone
            // applies.
            if by_car {
                let gw = self.gateway_place()?;
                if self.drive_route(home, gw).is_err() {
                    return None;
                }
            }
            if !moved_with_it && !self.regional_search(rid) {
                return None;
            }
        }
        let car = if by_car {
            // There must be a road out for a car.
            let gw = self.gateway_place()?;
            if self.drive_route(home, gw).is_err() {
                return None;
            }
            Some(match car {
                Some(v) => v,
                None => self.buy_car(h, home),
            })
        } else {
            None
        };
        let region = self.region_place()?;
        // Under tenure (Section 39) the towns pay what jobs pay: the post is
        // in the trade of the villager's tenth of the pay spread.
        let trade = if self.tenure.on {
            Some(self.towns_trade(rid))
        } else {
            None
        };
        let job = match self.transport.posts.iter().copied().find(|j| {
            self.jobs[j.index()].holder.is_none()
                && trade.is_none_or(|t| self.jobs[j.index()].title == t.0)
        }) {
            Some(j) => j,
            None => {
                let (title, s, e, days) =
                    trade.unwrap_or(POSTS[self.transport.posts.len() % POSTS.len()]);
                let id = JobId(self.jobs.len() as u32);
                self.jobs.push(Job {
                    id,
                    place: region,
                    title: title.into(),
                    holder: None,
                    start_tod: s * TICKS_PER_HOUR,
                    end_tod: e * TICKS_PER_HOUR,
                    days,
                });
                self.transport.posts.push(id);
                self.jobs_at = Default::default();
                id
            }
        };
        self.jobs[job.index()].holder = Some(rid);
        if let Some(car) = car {
            self.transport.vehicles[car.index()].commuter = Some(rid);
        }
        let title = self.jobs[job.index()].title.clone();
        let how = if car.is_some() {
            "driving there"
        } else {
            "going by bus"
        };
        let r = &mut self.residents[rid.index()];
        r.job = Some(job);
        r.seeking_work = false;
        r.last_note = format!("started work as {title} in the towns, {how}");
        Some(job)
    }

    /// A car an arriving household already owns, parked in the towns for
    /// its driver to bring in (the regional economy).
    pub(crate) fn bring_car(&mut self, h: HouseholdId, towns: PlaceId) -> VehicleId {
        let id = VehicleId(self.transport.vehicles.len() as u32);
        let day = self.tick / TICKS_PER_DAY + 1;
        self.transport.vehicles.push(Vehicle {
            id,
            owner: h,
            state: VehicleState::Parked(towns),
            commuter: None,
            driven_m: 0,
            bought_at: day,
            note: "came with the household".into(),
        });
        self.log(format!("{h} arrived with its own car ({id})"));
        id
    }

    /// A household buys a used car from savings; it is parked at home.
    #[doc(hidden)]
    pub fn buy_car(&mut self, h: HouseholdId, home: PlaceId) -> VehicleId {
        let id = VehicleId(self.transport.vehicles.len() as u32);
        let day = self.tick / TICKS_PER_DAY + 1;
        self.move_money(
            Account::Household(h),
            Account::External,
            CAR_PRICE_P,
            "bought a used car",
            None,
        );
        self.transport.vehicles.push(Vehicle {
            id,
            owner: h,
            state: VehicleState::Parked(home),
            commuter: None,
            driven_m: 0,
            bought_at: day,
            note: "bought for work in the region".into(),
        });
        self.log(format!("{h} bought a used car ({id})"));
        id
    }

    /// Should this leg be driven? Trips to and from the region are; the
    /// village is small enough to walk.
    pub(crate) fn drives(&self, here: PlaceId, dest: PlaceId) -> bool {
        self.transport.enabled && (self.is_region(here) || self.is_region(dest))
    }

    /// Door to door by car: on foot to the street, by road, on foot from
    /// the street. Starts and ends at the two places' nodes. Round a
    /// collision if there is a way (SYS-27); records nothing.
    pub(crate) fn drive_route(&mut self, from: PlaceId, to: PlaceId) -> Result<Route, RouteFail> {
        self.drive_plan(from, to).map(|(r, _)| r)
    }

    /// As `drive_route`, with the case it goes round (if it does).
    #[allow(clippy::type_complexity)]
    fn drive_plan(
        &mut self,
        from: PlaceId,
        to: PlaceId,
    ) -> Result<(Route, Option<(usize, Route)>), RouteFail> {
        let (a, b) = (self.place(from).node, self.place(to).node);
        self.drive_path_now(a, b)
    }

    /// How a drive between these places is split in time.
    pub fn drive_times(&self, from: PlaceId, to: PlaceId, length_mm: i64) -> DriveTimes {
        self.drive_times_at(from, to, length_mm, CAR_MM_PER_TICK)
    }

    /// As `drive_times`, driving at `speed` mm a tick (slower on ice and
    /// snow).
    pub fn drive_times_at(
        &self,
        from: PlaceId,
        to: PlaceId,
        length_mm: i64,
        speed: i64,
    ) -> DriveTimes {
        let speed = speed.max(1);
        DriveTimes {
            before: if self.is_region(from) {
                REGION_LEG
            } else {
                KERB
            },
            driving: ((length_mm + speed - 1) / speed) as Tick,
            after: if self.is_region(to) { REGION_LEG } else { KERB },
        }
    }

    /// Planning estimate for a drive, like `walk_est` for walks.
    pub(crate) fn drive_est(&self, a: PlaceId, b: PlaceId) -> Tick {
        let pa = self.graph.node(self.place(a).node).pos;
        let pb = self.graph.node(self.place(b).node).pos;
        let d = pa.dist_mm(pb) * 5 / 4;
        let t = self.drive_times(a, b, d);
        t.before + t.driving + t.after + MIN
    }

    /// Where a driver (and their car) is during a drive, and whether they
    /// are on the map at all (beyond the boundary they are not).
    pub fn drive_pos(&self, rid: ResidentId, tick: Tick) -> (PosMm, bool) {
        let r = self.resident(rid);
        let ResState::Driving(t) = &r.state else {
            return (self.resident_pos_at(rid, tick), false);
        };
        let speed = self.car_speed(rid);
        let dt = self.drive_times_at(t.from, t.to, t.route.length_mm, speed);
        let since = tick.saturating_sub(t.depart);
        let start = *t.route.nodes.first().unwrap();
        let end = *t.route.nodes.last().unwrap();
        if since < dt.before {
            return (self.graph.node(start).pos, !self.is_region(t.from));
        }
        let d = match self
            .transport
            .driven_by(rid)
            .and_then(|c| self.mover_mm_at(MoverId::Car(c), tick))
        {
            Some(d) => d,
            None => (since - dt.before) as i64 * speed,
        };
        if d >= t.route.length_mm {
            return (self.graph.node(end).pos, !self.is_region(t.to));
        }
        (self.graph.pos_along(&t.route.nodes, d), true)
    }

    /// Tooling and test hook: `rid`, at a place where a household car is
    /// parked, drives it to `dest` now, outside their day plan.
    #[doc(hidden)]
    pub fn drive_now(&mut self, rid: ResidentId, dest: PlaceId) -> Result<(), String> {
        let r = self.resident(rid);
        let ResState::At(here) = r.state else {
            return Err("not at a place".into());
        };
        let purpose = if dest == r.home {
            Purpose::Home
        } else {
            Purpose::Work
        };
        let act = Activity {
            depart_at: self.tick,
            dest,
            purpose,
            carry: vec![],
        };
        self.start_drive(rid, here, &act)
    }

    /// `rid` sets off by car from `here` for `act`. Err with the reason if
    /// they cannot (no car here, or no road).
    pub(crate) fn start_drive(
        &mut self,
        rid: ResidentId,
        here: PlaceId,
        act: &Activity,
    ) -> Result<(), String> {
        // The gateway contract (T-25): no drive over a shut county road.
        let crosses = self.is_region(here) || self.is_region(act.dest);
        if crosses {
            if let Some(why) = self.road_shut_why() {
                self.gateway.book.drives_refused += 1;
                return Err(why);
            }
        }
        let h = self.resident(rid).household;
        // Their own car if they commute, otherwise any household car here.
        let car = self
            .transport
            .cars_of(h)
            .filter(|v| v.state == VehicleState::Parked(here))
            .min_by_key(|v| (v.commuter != Some(rid), v.id))
            .map(|v| v.id);
        let Some(car) = car else {
            return Err("the car is not here".into());
        };
        let (route, round) = match self.drive_plan(here, act.dest) {
            Ok(r) => r,
            Err(RouteFail::Closed { closed_edges }) => {
                return Err(self
                    .flooded_reason(&closed_edges, crate::geo::Mode::Car)
                    .unwrap_or_else(|| "the road is closed".into()))
            }
            Err(RouteFail::NoConnection) => return Err("there is no road for the car".into()),
        };
        // Counted as going round only now it is setting off.
        self.drive_set_off(&route, round);
        if crosses {
            self.gateway_drive(self.is_region(here));
        }
        self.clock_off(rid, here);
        // Slower on ice and snow (SYS-13 part 5), stretch by stretch.
        let driving = self.drive_ticks_now(rid, &route);
        let dt = DriveTimes {
            driving,
            ..self.drive_times(here, act.dest, route.length_mm)
        };
        let trip = Trip {
            from: here,
            to: act.dest,
            route,
            depart: self.tick,
            arrive: self.tick + dt.before + dt.driving + dt.after,
            purpose: act.purpose,
        };
        let dest_name = self.place(act.dest).name.clone();
        self.transport.vehicles[car.index()].state = VehicleState::Driven(rid);
        let start = trip.depart + dt.before;
        let route = trip.route.clone();
        let r = &mut self.residents[rid.index()];
        r.trip_seq += 1;
        r.state = ResState::Driving(trip);
        r.last_note = format!("driving to {dest_name}");
        self.part_touch(rid);
        // Junction controls decide when it gets there.
        let speed = self.car_speed(rid);
        self.set_motion(
            MoverId::Car(car),
            &route,
            start,
            0,
            speed,
            crate::traffic::CAR_SPACE_MM,
        );
        Ok(())
    }

    /// A drive has ended: the car is parked where the driver is, and the
    /// fuel is paid for.
    pub(crate) fn end_drive(&mut self, rid: ResidentId, trip: &Trip) {
        let Some(car) = self.transport.driven_by(rid) else {
            return;
        };
        self.end_motion(MoverId::Car(car));
        let mut metres = trip.route.length_mm / 1000;
        if self.is_region(trip.from) || self.is_region(trip.to) {
            metres += REGION_KM * 1000;
        }
        let v = &mut self.transport.vehicles[car.index()];
        v.state = VehicleState::Parked(trip.to);
        v.driven_m += metres;
        let h = v.owner;
        let fuel = metres * FUEL_P_PER_KM / 1000;
        if self.finance.enabled && fuel > 0 {
            let paid =
                self.move_money(Account::Household(h), Account::External, fuel, "fuel", None);
            self.transport.spend(h, paid);
        }
    }

    /// Weekly car tax and insurance, on payday.
    pub(crate) fn car_running_costs(&mut self) {
        for i in 0..self.transport.vehicles.len() {
            let v = &self.transport.vehicles[i];
            if v.state == VehicleState::Gone {
                continue;
            }
            let h = v.owner;
            let paid = self.move_money(
                Account::Household(h),
                Account::External,
                CAR_WEEKLY_P,
                "car tax and insurance",
                None,
            );
            self.transport.spend(h, paid);
        }
    }

    /// `from`'s cars now belong to `to` (people moving in together, children
    /// taken in, an estate to the first heir). Cars parked at the old home
    /// are moved to the new one.
    pub(crate) fn pass_cars(
        &mut self,
        from: HouseholdId,
        to: HouseholdId,
        only_of: Option<&[ResidentId]>,
    ) {
        let (old_home, new_home) = (
            self.households[from.index()].home,
            self.households[to.index()].home,
        );
        for v in &mut self.transport.vehicles {
            if v.owner != from || v.state == VehicleState::Gone {
                continue;
            }
            if let Some(unit) = only_of {
                if !v.commuter.is_some_and(|c| unit.contains(&c)) {
                    continue;
                }
            }
            v.owner = to;
            if v.state == VehicleState::Parked(old_home) {
                v.state = VehicleState::Parked(new_home);
            }
        }
    }

    /// A household ended with no family: its cars are sold to the region.
    /// A car the police hold is sold when they release it
    /// (`crate::police`).
    pub(crate) fn sell_cars(&mut self, h: HouseholdId) {
        for v in &mut self.transport.vehicles {
            if v.owner == h && matches!(v.state, VehicleState::Held(_)) {
                v.commuter = None;
                v.note = "to be sold when the police release it: the household ended".into();
                continue;
            }
            if v.owner == h && v.state != VehicleState::Gone {
                v.state = VehicleState::Gone;
                v.commuter = None;
                v.note = "sold: the household ended with no family to pass it to".into();
            }
        }
    }

    /// One line per car a household owns, for the house panel.
    pub fn car_lines(&self, h: HouseholdId) -> Vec<String> {
        self.transport
            .cars_of(h)
            .map(|v| {
                let at = match v.state {
                    VehicleState::Parked(p) if p == self.households[h.index()].home => {
                        "parked at home".to_string()
                    }
                    VehicleState::Parked(p) => format!("parked in {}", self.place(p).name),
                    VehicleState::Driven(r) => format!("{} is driving it", self.resident(r).name),
                    VehicleState::Gone => "sold".to_string(),
                    VehicleState::Held(_) => self.held_car_line(v.id),
                };
                let user = v
                    .commuter
                    .map(|c| format!(", {} drives it to work", self.resident(c).name))
                    .unwrap_or_default();
                format!("Car {}: {at}{user}, {} km driven", v.id, v.driven_m / 1000)
            })
            .collect()
    }

    /// Lines for the village panel.
    pub fn transport_lines(&self) -> Vec<String> {
        if !self.transport.enabled {
            return vec![];
        }
        let cars = self
            .transport
            .vehicles
            .iter()
            .filter(|v| v.state != VehicleState::Gone)
            .count();
        let held = self
            .transport
            .posts
            .iter()
            .filter(|j| self.jobs[j.index()].holder.is_some())
            .count();
        if cars == 0 && held == 0 {
            let need = if self.bus.enabled {
                "a car, or the bus"
            } else {
                "a car, or a bus stop for the county bus"
            };
            return vec![format!(
                "Work in the region: none yet (villagers need {need})"
            )];
        }
        let driving = self
            .residents
            .iter()
            .filter(|r| matches!(r.state, ResState::Driving(_)))
            .count();
        if self.regional.on {
            return vec![format!(
                "Cars: {cars} ({driving} on the road)   work in the region: {held} post(s) held"
            )];
        }
        vec![format!(
            "Cars: {cars} ({driving} on the road)   work in the region: {held} of {} posts",
            self.regional_capacity()
        )]
    }
}

/// From a node to the nearest node a car can use, on foot: the doorstep path
/// to the street. Empty for nodes on the road itself.
pub(crate) fn kerb_path(g: &Graph, start: NodeId) -> Option<Route> {
    let car_node = |n: NodeId| {
        g.adjacency[n.index()]
            .iter()
            .any(|e| g.edge(*e).usable(Mode::Car))
    };
    let mut prev: Vec<Option<(NodeId, EdgeId)>> = vec![None; g.nodes.len()];
    let mut seen = vec![false; g.nodes.len()];
    let mut queue = std::collections::VecDeque::from([start]);
    seen[start.index()] = true;
    while let Some(u) = queue.pop_front() {
        if car_node(u) {
            let mut nodes = vec![u];
            let mut edges = Vec::new();
            let mut cur = u;
            while let Some((p, e)) = prev[cur.index()] {
                nodes.push(p);
                edges.push(e);
                cur = p;
            }
            nodes.reverse();
            edges.reverse();
            let length_mm = edges.iter().map(|e| g.edge(*e).length_mm).sum();
            return Some(Route {
                nodes,
                edges,
                length_mm,
            });
        }
        for &e in &g.adjacency[u.index()] {
            let ed = g.edge(e);
            if !ed.usable(Mode::Walk) {
                continue;
            }
            let v = ed.other(u);
            if !seen[v.index()] {
                seen[v.index()] = true;
                prev[v.index()] = Some((u, e));
                queue.push_back(v);
            }
        }
    }
    None
}

/// Door to door by car between two nodes on `g`: on foot to the street, by
/// road, on foot from the street.
pub(crate) fn drive_path(g: &mut Graph, from: NodeId, to: NodeId) -> Result<Route, RouteFail> {
    let (Some(a), Some(b)) = (kerb_path(g, from), kerb_path(g, to)) else {
        return Err(RouteFail::NoConnection);
    };
    let (ka, kb) = (*a.nodes.last().unwrap(), *b.nodes.last().unwrap());
    let mid = g.route(ka, kb, Mode::Car)?;
    let mut nodes = a.nodes.clone();
    let mut edges = a.edges.clone();
    nodes.extend(mid.nodes.iter().skip(1));
    edges.extend(mid.edges.iter());
    // The far end, walked from the kerb to the door.
    for (i, n) in b.nodes.iter().rev().enumerate().skip(1) {
        nodes.push(*n);
        edges.push(b.edges[b.edges.len() - i]);
    }
    Ok(Route {
        length_mm: a.length_mm + mid.length_mm + b.length_mm,
        nodes,
        edges,
    })
}
