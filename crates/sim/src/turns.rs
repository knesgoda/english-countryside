//! Turn bans at junctions (SYS-10 part 2b, T-30 G2).
//!
//! The player can ban a turn ("no right turn") at a junction. Cars, the
//! county bus and carts then route around it (the graph's turn-aware search),
//! and a vehicle already on its way with that turn still ahead of its stop
//! line takes another way from where it is. A ban is refused, with the
//! reason, if it would leave a home with a car no way to or from the towns,
//! leave a bus stop unreachable, or leave a vehicle on the road with no way
//! on. Lifting a ban is always allowed; journeys already planned keep their
//! way.

use crate::geo::Mode;
use crate::model::*;
use crate::traffic::STOP_BACK_MM;
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::Route;

impl World {
    /// The graph's banned turns, from the junction records.
    pub(crate) fn sync_turn_bans(&mut self) {
        let mut b: Vec<(NodeId, EdgeId, EdgeId)> = self
            .junctions
            .movements
            .iter()
            .filter(|m| !m.removed && !m.allowed)
            .filter(|m| !self.junctions.junctions[m.junction.index()].removed)
            .map(|m| {
                (
                    self.junctions.junctions[m.junction.index()].node,
                    self.junctions.approach(m.from).edge,
                    self.junctions.approach(m.to).edge,
                )
            })
            .collect();
        b.sort();
        b.dedup();
        self.graph.turn_bans = b;
    }

    pub(crate) fn cmd_set_turn(&mut self, m: MovementId, allowed: bool) -> Result<String, String> {
        self.set_turn_against(m, allowed, None)
    }

    /// Allow or ban one turn. A ban may not take from emergency vehicles a
    /// place they could reach (or get back from) in `pre`, or in the world
    /// as it is now when `pre` is None. A junction plan passes the reach
    /// from before any of its bans were lifted, so the plan is judged as a
    /// whole against the world before it.
    pub(crate) fn set_turn_against(
        &mut self,
        m: MovementId,
        allowed: bool,
        pre: Option<&[ServiceReach]>,
    ) -> Result<String, String> {
        let before = self.junctions.clone();
        // Who emergency vehicles can reach now (a ban may not take that away).
        let reach = (!allowed && pre.is_none()).then(|| self.service_reach());
        let reach = pre.or(reach.as_deref());
        let msg = self.junctions.set_allowed(m, allowed)?;
        self.sync_turn_bans();
        if allowed {
            return Ok(msg);
        }
        let fail = |w: &mut World, why: String| {
            w.junctions = before.clone();
            w.sync_turn_bans();
            Err(why)
        };
        if let Err(why) = self.check_car_homes() {
            return fail(self, why);
        }
        if let Err(why) = self.check_bus_stops() {
            return fail(self, why);
        }
        if let Some(pre) = reach {
            if let Err(why) = self.check_service_reach(pre) {
                return fail(self, why);
            }
        }
        // Vehicles on the road with the turn still ahead take another way.
        let mut fixes: Vec<(MoverId, Route)> = Vec::new();
        for mv in &self.traffic.movers {
            let Some(route) = self.mover_route_now(mv.id) else {
                continue;
            };
            match self.turn_reroute(&route, mv.mm_at(self.tick)) {
                Ok(None) => {}
                Ok(Some(r)) => fixes.push((mv.id, r)),
                Err(()) => {
                    let who = self.mover_name(mv.id);
                    return fail(
                        self,
                        format!("{who} would have no way on without that turn"),
                    );
                }
            }
        }
        for (id, route) in fixes {
            self.apply_reroute(id, route);
        }
        Ok(msg)
    }

    /// Every home with a car can still drive to the towns and back. One
    /// search each way from the county road answers it for every home at
    /// once, as a car would route (Section 69: a route each way per home
    /// took about 0.2 s in a town of 10,000).
    fn check_car_homes(&self) -> Result<(), String> {
        let Some(gw) = self.gateway_place() else {
            return Ok(());
        };
        let Some(g) = crate::transport::kerb_path(&self.graph, self.place(gw).node)
            .map(|k| *k.nodes.last().unwrap())
        else {
            return Ok(());
        };
        let mut homes: Vec<PlaceId> = self
            .transport
            .vehicles
            .iter()
            .filter(|v| v.state != VehicleState::Gone)
            .map(|v| self.households[v.owner.index()].home)
            .collect();
        homes.sort();
        homes.dedup();
        let back_from = self.graph.reach_from(g, Mode::Car);
        let to = self.graph.reach_to(g, Mode::Car);
        for h in homes {
            let Some(k) = crate::transport::kerb_path(&self.graph, self.place(h).node)
                .map(|k| *k.nodes.last().unwrap())
            else {
                continue;
            };
            let out = to[k.index()];
            let back = back_from[k.index()];
            if !(out && back) {
                return Err(format!(
                    "{} would have no way {} the towns by car",
                    self.place(h).name,
                    if out { "back from" } else { "to" }
                ));
            }
        }
        Ok(())
    }

    /// Where emergency vehicles set off from: the county road from the towns
    /// (ambulance, police, the county's fire engine) and each village fire
    /// station; for each, which road nodes they can reach and which can get
    /// back to them, as a vehicle would route.
    pub(crate) fn service_reach(&self) -> Vec<ServiceReach> {
        let kerb = |p: PlaceId| {
            crate::transport::kerb_path(&self.graph, self.place(p).node)
                .map(|k| *k.nodes.last().unwrap())
        };
        let mut v = Vec::new();
        if let Some(g) = self.gateway_place().and_then(kerb) {
            v.push(ServiceReach {
                from: None,
                to: self.graph.reach_from(g, Mode::Car),
                back: self.graph.reach_to(g, Mode::Car),
            });
        }
        for p in self
            .places
            .iter()
            .filter(|p| p.kind == PlaceKind::FireStation)
        {
            if let Some(k) = kerb(p.id) {
                v.push(ServiceReach {
                    from: Some(p.id),
                    to: self.graph.reach_from(k, Mode::Car),
                    back: self.graph.reach_to(k, Mode::Car),
                });
            }
        }
        v
    }

    /// Places emergency vehicles must keep reaching: every building (bus
    /// stops have their own check; fields, gateways and stops for the
    /// trains and trams are not driven to).
    pub(crate) fn service_targets(&self) -> Vec<(PlaceId, NodeId)> {
        self.places
            .iter()
            .filter(|p| {
                !matches!(
                    p.kind,
                    PlaceKind::Gateway
                        | PlaceKind::Region
                        | PlaceKind::BusStop
                        | PlaceKind::Field
                        | PlaceKind::MetroStation
                        | PlaceKind::TramStop
                )
            })
            .filter_map(|p| {
                crate::transport::kerb_path(&self.graph, p.node)
                    .map(|k| (p.id, *k.nodes.last().unwrap()))
            })
            .collect()
    }

    /// No place emergency vehicles could reach (and leave) before is cut
    /// off now.
    fn check_service_reach(&self, pre: &[ServiceReach]) -> Result<(), String> {
        let now = self.service_reach();
        let targets = self.service_targets();
        for (a, b) in pre.iter().zip(&now) {
            for &(p, k) in &targets {
                let lost_in = a.to[k.index()] && !b.to[k.index()];
                let lost_out = a.back[k.index()] && !b.back[k.index()];
                if !(lost_in || lost_out) {
                    continue;
                }
                let who = match a.from {
                    None => "emergency vehicles from the towns".to_string(),
                    Some(st) => format!("the fire engine from {}", self.place(st).name),
                };
                return Err(if lost_in {
                    format!("{who} could no longer reach {}", self.place(p).name)
                } else {
                    format!("{who} could no longer get back from {}", self.place(p).name)
                });
            }
        }
        Ok(())
    }

    /// The county bus can still reach every stop from the towns and leave.
    fn check_bus_stops(&self) -> Result<(), String> {
        if !self.bus.enabled {
            return Ok(());
        }
        let Some(gw) = self.gateway_place() else {
            return Ok(());
        };
        let Some(g) = crate::transport::kerb_path(&self.graph, self.place(gw).node)
            .map(|k| *k.nodes.last().unwrap())
        else {
            return Ok(());
        };
        for p in self.places.iter().filter(|p| p.kind == PlaceKind::BusStop) {
            let Some(k) =
                crate::transport::kerb_path(&self.graph, p.node).map(|k| *k.nodes.last().unwrap())
            else {
                continue;
            };
            let reach = self.graph.route_through_closures(g, k, Mode::Car).is_some()
                && self.graph.route_through_closures(k, g, Mode::Car).is_some();
            if !reach {
                return Err(format!("the county bus could not serve {}", p.name));
            }
        }
        Ok(())
    }

    /// The route a vehicle on the road is following now.
    pub(crate) fn mover_route_now(&self, id: MoverId) -> Option<Route> {
        match id {
            MoverId::Car(v) => {
                let VehicleState::Driven(rid) = self.transport.vehicles[v.index()].state else {
                    return None;
                };
                match &self.resident(rid).state {
                    ResState::Driving(t) => Some(t.route.clone()),
                    _ => None,
                }
            }
            MoverId::Bus(b) => {
                let leg = self.bus.run_of_bus(b)?.leg.as_ref()?;
                Some(leg.route.clone())
            }
            MoverId::Service(u) => self.responder_route_ref(u).map(|(r, _)| r.clone()),
        }
    }

    /// For a vehicle `done_mm` along `route`: Ok(None) if no banned turn is
    /// ahead of it (a turn whose stop line it has passed is committed),
    /// Ok(Some) with the same way so far and a new way on from the end of
    /// the piece it is on, or Err if there is none.
    pub(crate) fn turn_reroute(&self, route: &Route, done_mm: i64) -> Result<Option<Route>, ()> {
        let g = &self.graph;
        if g.turn_bans.is_empty() || route.edges.len() < 2 {
            return Ok(None);
        }
        let car = |e: EdgeId| g.edge(e).kind.allows(Mode::Car);
        // Cumulative distance at each node.
        let mut cum = vec![0i64; route.nodes.len()];
        for (i, e) in route.edges.iter().enumerate() {
            cum[i + 1] = cum[i] + g.edge(*e).length_mm;
        }
        let banned_ahead = (1..route.nodes.len() - 1).any(|k| {
            let stop = (cum[k] - STOP_BACK_MM).max(cum[k - 1]);
            stop >= done_mm
                && g.turn_bans
                    .binary_search(&(route.nodes[k], route.edges[k - 1], route.edges[k]))
                    .is_ok()
        });
        if !banned_ahead {
            return Ok(None);
        }
        // The last node a car can reach (then on foot to the door).
        let Some(last_car) = route.edges.iter().rposition(|e| car(*e)) else {
            return Ok(None);
        };
        let kb = last_car + 1;
        let first_car = route.edges.iter().position(|e| car(*e)).unwrap();
        // The piece it is on now.
        let i = (0..route.edges.len())
            .find(|i| cum[i + 1] > done_mm)
            .unwrap_or(route.edges.len() - 1);
        let (start, tail) = if i < first_car {
            // Still walking to the car: a fresh route from the kerb.
            let s = first_car;
            (s, g.route_open(route.nodes[s], route.nodes[kb], Mode::Car))
        } else {
            let s = i + 1;
            if s >= kb {
                return Ok(None);
            }
            (
                s,
                g.route_via(route.edges[i], route.nodes[s], route.nodes[kb], Mode::Car),
            )
        };
        let tail = tail.ok_or(())?;
        let mut nodes = route.nodes[..=start].to_vec();
        let mut edges = route.edges[..start].to_vec();
        nodes.extend(&tail.nodes[1..]);
        edges.extend(&tail.edges);
        nodes.extend(&route.nodes[kb + 1..]);
        edges.extend(&route.edges[kb..]);
        let length_mm = edges.iter().map(|e| g.edge(*e).length_mm).sum();
        Ok(Some(Route {
            nodes,
            edges,
            length_mm,
        }))
    }

    /// A vehicle on the road takes `route` (the same way so far) from now.
    fn apply_reroute(&mut self, id: MoverId, route: Route) {
        let Some(m) = self.traffic.mover(id).cloned() else {
            return;
        };
        match id {
            MoverId::Car(v) => {
                let VehicleState::Driven(rid) = self.transport.vehicles[v.index()].state else {
                    return;
                };
                let ResState::Driving(t) = &self.resident(rid).state else {
                    return;
                };
                let dt = self.drive_times_at(t.from, t.to, route.length_mm, self.car_speed(rid));
                let r = &mut self.residents[rid.index()];
                if let ResState::Driving(t) = &mut r.state {
                    t.arrive = t.depart + dt.before + dt.driving + dt.after + m.waited;
                    t.route = route.clone();
                }
                r.trip_seq += 1;
                r.last_note = "took another way: a turn ahead was banned".into();
                self.set_motion(id, &route, m.start, m.waited, m.speed, m.length_mm);
            }
            MoverId::Bus(b) => {
                let Some(run) = self.bus.run_of_bus(b).map(|r| r.id) else {
                    return;
                };
                if let Some(leg) = self.bus.run_mut(run).and_then(|r| r.leg.as_mut()) {
                    leg.route = route.clone();
                }
                self.set_motion(id, &route, m.start, m.waited, m.speed, m.length_mm);
            }
            MoverId::Service(u) => {
                if let Some(leg) = self.emergency.responders[u.index()].leg.as_mut() {
                    leg.route = route.clone();
                }
                self.set_motion(id, &route, m.start, m.waited, m.speed, m.length_mm);
            }
        }
    }
}

/// Who emergency vehicles from one base can reach, by road node.
pub(crate) struct ServiceReach {
    /// None: the county road from the towns; Some: a village fire station.
    pub from: Option<PlaceId>,
    pub to: Vec<bool>,
    pub back: Vec<bool>,
}
