//! Ambulances, the police car and the animal rescue van on the move
//! (SYS-27 COL-03). Records in `crate::emergency`.
//!
//! A vehicle is sent from its base in the towns: the crew get going, it
//! drives the county road to the boundary (on blue lights for a 999 call),
//! then the village roads by the real route, like any car, and pulls up
//! beside the scene (other drivers pull over for it). When the crew have
//! finished it drives on to the end of that road and back to the boundary,
//! dropping a dog at home on the way if it has one to take, and on to the
//! hospital or the vet in the towns with anyone aboard. Bringing someone
//! home works the same way the other way round. A vehicle that cannot get
//! where it is going (no open road) waits at the boundary and says why.

use crate::aid::{AID_HOME, AID_LEG};
use crate::emergency::*;
use crate::geo::Mode;
use crate::model::*;
use crate::transport::{kerb_path, CAR_MM_PER_TICK, REGION_LEG};
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::TICKS_PER_MINUTE;
use ec_sim_core::{PosMm, Route, Tick};

/// How long a crew wait at the door with a child before looking again
/// for a grown-up of theirs.
const WAIT_FOR_FAMILY: Tick = 10 * TICKS_PER_MINUTE;
const MIN: Tick = TICKS_PER_MINUTE;

/// On the county road under blue lights (15 km in about 13 minutes).
pub const BLUE_LEG: Tick = 13 * MIN;
/// The crew getting going after a 999 call.
pub fn mobilise(s: Service) -> Tick {
    match s {
        Service::Ambulance => 3 * MIN,
        Service::Police => 2 * MIN,
        Service::AnimalRescue => 10 * MIN,
        Service::Recovery => 15 * MIN,
        // A wholetime crew in the towns: the average turnout to primary
        // fires in England, 1 min 33 s (Home Office, year ending March 2026).
        Service::Fire => crate::fire::TURNOUT_WHOLETIME,
        Service::Medical => 3 * MIN,
    }
}
/// Collecting someone at the hospital or the vet to bring them home.
pub const PICK_UP: Tick = 20 * MIN;
/// Handing over at the hospital or vet, and at a home.
pub const HANDOVER_TOWNS: Tick = 15 * MIN;
pub const HANDOVER_HOME: Tick = 5 * MIN;

/// Body length and width of a responder (mm), by service: an ambulance (a
/// large van), a police car, the animal rescue van, the recovery truck.
pub fn responder_size(s: Service) -> (i64, i64) {
    match s {
        Service::Ambulance | Service::Medical => (6_500, 2_200),
        Service::Police => (4_800, 1_800),
        Service::AnimalRescue => (5_500, 2_000),
        Service::Recovery => (8_000, 2_500),
        // A pumping appliance on a 2-axle truck chassis.
        Service::Fire => (8_000, 2_500),
    }
}

/// Its length plus the gap behind it in a queue.
fn spacing(s: Service) -> i64 {
    responder_size(s).0 + 2_500
}

impl World {
    pub(crate) fn responder_wake(&mut self, u: ResponderId, t: Tick) {
        let r = &mut self.emergency.responders[u.index()];
        r.step += 1;
        let step = r.step;
        self.schedule(t, Event::ResponderStep { unit: u, step });
    }

    /// Send `u` to the scene of case `ci` for need `need`.
    pub(crate) fn send_responder(&mut self, u: ResponderId, ci: usize, need: usize) {
        let now = self.tick;
        let case = self.emergency.cases[ci].id;
        let r = &mut self.emergency.responders[u.index()];
        let service = r.service;
        r.job = Some(Task {
            case,
            home: false,
            need: need as u32,
            who: 0,
        });
        r.phase = Stage::Mobilising;
        r.until = now + mobilise(service);
        r.blue = matches!(service, Service::Ambulance | Service::Police);
        r.jobs += 1;
        r.note.clear();
        let name = r.name.clone();
        let n = &mut self.emergency.cases[ci].needs[need];
        n.state = NeedState::Sent;
        n.unit = Some(u);
        n.sent = Some(now);
        n.why.clear();
        let from = if self.is_aid(u) {
            "the next county"
        } else {
            "the towns"
        };
        self.case_note(ci, format!("{name} sent from {from}"));
        self.responder_wake(u, now + mobilise(service));
    }

    /// Send `u` to bring casualty `k` of case `ci` home: they are collected
    /// at the hospital (or the vet) now.
    pub(crate) fn take_home(&mut self, u: ResponderId, ci: usize, k: usize) {
        let now = self.tick;
        let case = self.emergency.cases[ci].id;
        let a = self.emergency.cases[ci].casualties[k].actor;
        let r = &mut self.emergency.responders[u.index()];
        r.job = Some(Task {
            case,
            home: true,
            need: 0,
            who: k as u32,
        });
        r.phase = Stage::Mobilising;
        r.until = now + PICK_UP;
        r.blue = false;
        r.jobs += 1;
        r.note.clear();
        r.carrying.push(a);
        let name = r.name.clone();
        let x = &mut self.emergency.cases[ci].casualties[k];
        x.state = CasState::Aboard;
        x.unit = Some(u);
        let who = self.actor_name(a);
        self.case_note(ci, format!("{name} collecting {who} to bring them home"));
        self.responder_wake(u, now + PICK_UP);
    }

    /// Send truck `u` to bring seizure `s` of case `case` home from the
    /// police compound (collected there now).
    pub(crate) fn send_truck_home(&mut self, u: ResponderId, case: CaseId, s: u32) {
        let now = self.tick;
        let r = &mut self.emergency.responders[u.index()];
        r.job = Some(crate::police::return_task(case, s));
        r.phase = Stage::Mobilising;
        r.until = now + PICK_UP;
        r.blue = false;
        r.jobs += 1;
        r.note.clear();
        self.responder_wake(u, now + PICK_UP);
    }

    /// `u` pulls up beside its scene and comes to rest at `rest`.
    pub(crate) fn responder_arriving(&mut self, u: ResponderId, rest: Tick) {
        self.emergency.responders[u.index()].arriving = true;
        self.responder_wake(u, rest);
    }

    /// The case `u` is driving to, until it gets there.
    pub(crate) fn bound_for(&self, u: ResponderId) -> Option<CaseId> {
        let r = &self.emergency.responders[u.index()];
        let j = r.job.as_ref()?;
        (!j.home
            && r.phase == Stage::Driving
            && r.leg.as_ref().is_some_and(|l| l.dest == Dest::Scene))
        .then_some(j.case)
    }

    pub(crate) fn on_responder_step(&mut self, u: ResponderId, step: u64) {
        let Some(r) = self.emergency.responders.get(u.index()) else {
            return;
        };
        if r.step != step {
            return;
        }
        if r.service == Service::Fire {
            self.on_engine_step(u);
            return;
        }
        if r.service == Service::Medical {
            self.on_medical_step(u);
            return;
        }
        let now = self.tick;
        match r.phase {
            Stage::Base => {}
            Stage::Mobilising => {
                let aid = self.is_aid(u);
                let r = &mut self.emergency.responders[u.index()];
                r.phase = Stage::ToBoundary;
                r.until = now
                    + if aid {
                        AID_LEG
                    } else if r.blue {
                        BLUE_LEG
                    } else {
                        REGION_LEG
                    };
                let t = r.until;
                self.responder_wake(u, t);
            }
            Stage::ToBoundary => self.responder_enter(u),
            Stage::Held => self.responder_retry(u),
            Stage::Driving => {
                if self.emergency.responders[u.index()].arriving {
                    self.responder_on_scene(u);
                } else {
                    self.responder_leg_end(u);
                }
            }
            Stage::OnScene => {
                if !self.police_stay(u) {
                    self.responder_leave_scene(u)
                }
            }
            Stage::AtHome => self.responder_after_home(u),
            Stage::ToTowns => self.responder_in_towns(u),
            Stage::Handover => self.responder_done(u),
            Stage::ToBase => self.responder_free(u),
        }
    }

    /// The police stay at the scene while anyone hurt is still in the road
    /// waiting for an ambulance. True if they stay.
    fn police_stay(&mut self, u: ResponderId) -> bool {
        let r = &self.emergency.responders[u.index()];
        if r.service != Service::Police {
            return false;
        }
        let Some(job) = r.job.clone() else {
            return false;
        };
        let ci = job.case.index();
        let down: Vec<Actor> = self.emergency.cases[ci]
            .casualties
            .iter()
            .filter(|x| {
                x.state == CasState::Down
                    && x.incident.is_some()
                    && x.hurt >= Hurt::Minor
                    && matches!(x.actor, Actor::Resident(_))
            })
            .map(|x| x.actor)
            .collect();
        if down.is_empty() {
            return false;
        }
        if self.emergency.responders[u.index()].note.is_empty() {
            let names: Vec<String> = down.iter().map(|a| self.actor_name(*a)).collect();
            self.case_note(
                ci,
                format!(
                    "the police stay with {} until an ambulance comes",
                    names.join(" and ")
                ),
            );
            self.emergency.responders[u.index()].note = "staying at the scene".into();
        }
        let now = self.tick;
        self.responder_wake(u, now + MIN);
        true
    }

    /// The node where the county road meets the village roads.
    pub(crate) fn boundary(&self) -> Option<NodeId> {
        self.bus_times().boundary
    }

    pub(crate) fn home_kerb(&self, p: PlaceId) -> Option<NodeId> {
        kerb_path(&self.graph, self.place(p).node).map(|r| *r.nodes.last().unwrap())
    }

    /// Where `u` must take whoever its home job is for.
    fn job_home(&self, u: ResponderId) -> Option<PlaceId> {
        let r = &self.emergency.responders[u.index()];
        let j = r.job.as_ref()?;
        if !j.home {
            return r.drops.first().map(|d| d.1);
        }
        if j.need == crate::police::RETURN_CAR {
            return self.car_home_of(u);
        }
        let x = &self.emergency.cases[j.case.index()].casualties[j.who as usize];
        match x.actor {
            Actor::Resident(rid) => Some(self.resident(rid).home),
            Actor::Dog(d) => {
                let h = self.dogs[d.index()].household;
                Some(self.households[h.index()].home)
            }
        }
    }

    /// At the boundary, coming in: drive to the scene, or to the home.
    fn responder_enter(&mut self, u: ResponderId) {
        let Some(b) = self.boundary() else {
            self.responder_hold(u, "there is no road from the towns into the village");
            return;
        };
        let Some(job) = self.emergency.responders[u.index()].job.clone() else {
            self.responder_free(u);
            return;
        };
        if job.home {
            let Some(home) = self.job_home(u) else {
                self.responder_hold(u, "nowhere to take them");
                return;
            };
            match self.home_kerb(home).and_then(|k| self.route_from(b, k)) {
                Some(route) => self.responder_drive(u, route, Dest::Home(home)),
                None => self.responder_hold(u, "there is no open road to their home"),
            }
            return;
        }
        match self.route_to_scene(b, job.case.index()) {
            Some(route) => self.responder_drive(u, route, Dest::Scene),
            None => {
                let why = "there is no open road to the scene from the county road";
                let ci = job.case.index();
                let n = &mut self.emergency.cases[ci].needs[job.need as usize];
                if n.why != why {
                    n.why = why.to_string();
                    let name = self.emergency.responders[u.index()].name.clone();
                    self.case_note(ci, format!("{name} held at the boundary: {why}"));
                }
                self.responder_hold(u, why);
            }
        }
    }

    /// A route between two nodes (an empty one if they are the same).
    pub(crate) fn route_from(&mut self, a: NodeId, b: NodeId) -> Option<Route> {
        if a == b {
            return Some(Route {
                nodes: vec![a],
                edges: vec![],
                length_mm: 0,
            });
        }
        self.graph.route(a, b, Mode::Car).ok()
    }

    /// From `from` to the far end of the scene's road, passing the scene:
    /// whichever way gets there sooner.
    fn route_to_scene(&mut self, from: NodeId, ci: usize) -> Option<Route> {
        let sc = self.emergency.cases[ci].scene.clone();
        let ed = self.graph.edge(sc.edge).clone();
        // The scene's own section closed (works): wait like any closure.
        if ed.removed || ed.closed_by.is_some() {
            return None;
        }
        let mut best: Option<(i64, Route)> = None;
        for (near, far) in [(ed.a, ed.b), (ed.b, ed.a)] {
            let Some(mut r) = self.route_from(from, near) else {
                continue;
            };
            let to_scene = r.length_mm
                + if near == ed.a {
                    sc.off_mm
                } else {
                    ed.length_mm - sc.off_mm
                };
            r.nodes.push(far);
            r.edges.push(sc.edge);
            r.length_mm += ed.length_mm;
            if best.as_ref().is_none_or(|b| to_scene < b.0) {
                best = Some((to_scene, r));
            }
        }
        best.map(|b| b.1)
    }

    fn responder_hold(&mut self, u: ResponderId, why: &str) {
        let now = self.tick;
        let r = &mut self.emergency.responders[u.index()];
        r.phase = Stage::Held;
        r.note = format!("waiting at the boundary: {why}");
        self.responder_wake(u, now + RETRY);
    }

    /// Held: try again (coming in, or going on from where it is).
    fn responder_retry(&mut self, u: ResponderId) {
        let r = &self.emergency.responders[u.index()];
        let served = match &r.job {
            Some(j) if j.home => {
                (!r.carrying.is_empty() || self.towing(u).is_some()) && r.at.is_none()
            }
            Some(j) => {
                self.emergency.cases[j.case.index()].needs[j.need as usize].state == NeedState::Sent
            }
            None => false,
        };
        match r.at {
            Some(at) if !served => self.responder_next(u, at),
            _ => self.responder_enter(u),
        }
    }

    /// Set off on the village roads along `route`.
    pub(crate) fn responder_drive(&mut self, u: ResponderId, route: Route, dest: Dest) {
        let now = self.tick;
        let r = &mut self.emergency.responders[u.index()];
        r.phase = Stage::Driving;
        r.note.clear();
        r.arriving = false;
        r.at = route.nodes.first().copied();
        r.leg = Some(Leg {
            route: route.clone(),
            depart: now,
            dest,
        });
        if route.edges.is_empty() {
            self.responder_wake(u, now);
            return;
        }
        self.emergency.responders[u.index()].at = None;
        let s = self.emergency.responders[u.index()].service;
        self.set_motion(
            MoverId::Service(u),
            &route,
            now,
            0,
            CAR_MM_PER_TICK,
            spacing(s),
        );
        // Not off into someone still in the road in front of it.
        let id = MoverId::Service(u);
        if self.traffic.mover(id).is_some_and(|m| m.brake.is_none()) {
            self.hold_for_anyone_ahead(id);
        }
    }

    /// Its motion along the route ends at `end`.
    pub(crate) fn responder_motion_done(&mut self, u: ResponderId, end: Tick) {
        self.responder_wake(u, end);
    }

    /// Call off the end of its motion (it is braking or rerouting). Only a
    /// vehicle on its way has one: pulled up (or pulling up) at the scene,
    /// its next wake is the crew's, and that stands.
    pub(crate) fn responder_cancel_done(&mut self, u: ResponderId) {
        let r = &mut self.emergency.responders[u.index()];
        if r.phase == Stage::Driving && !r.arriving {
            r.step += 1;
        }
    }

    /// Pulled up beside the scene: the crew get to work.
    fn responder_on_scene(&mut self, u: ResponderId) {
        let now = self.tick;
        let Some(job) = self.emergency.responders[u.index()].job.clone() else {
            return;
        };
        let ci = job.case.index();
        let r = &mut self.emergency.responders[u.index()];
        r.arriving = false;
        r.phase = Stage::OnScene;
        let (service, name) = (r.service, r.name.clone());
        let c = &self.emergency.cases[ci];
        let work = match service {
            Service::Ambulance => {
                let k = c.needs[job.need as usize].for_who.unwrap_or(0) as usize;
                match c.casualties.get(k).map(|x| x.hurt) {
                    Some(Hurt::Minor) => TREAT_MINOR,
                    Some(Hurt::Serious) => TREAT_SERIOUS,
                    Some(Hurt::Fatal) => CONFIRM_DEATH,
                    _ => 5 * MIN,
                }
            }
            Service::Police => {
                let person = c
                    .casualties
                    .iter()
                    .filter(|x| x.incident.is_some() && matches!(x.actor, Actor::Resident(_)))
                    .map(|x| x.hurt)
                    .max();
                match person {
                    Some(Hurt::Fatal) => POLICE_FATAL,
                    Some(Hurt::Serious) => POLICE_SERIOUS,
                    _ => POLICE_DOG,
                }
            }
            Service::AnimalRescue => VAN_AT_SCENE,
            Service::Recovery => crate::police::LOAD_CAR,
            // Fire engines (`crate::fire`) and medical ambulances
            // (`crate::medical`) are never sent to a case.
            Service::Fire | Service::Medical => 5 * MIN,
        };
        let reported = c.reported.unwrap_or(c.at);
        let n = &mut self.emergency.cases[ci].needs[job.need as usize];
        n.state = NeedState::Working;
        n.arrived = Some(now);
        if service == Service::Recovery {
            // Called by the police later: timed from then, and not an
            // emergency response.
            let asked = n.asked;
            self.case_note(
                ci,
                format!(
                    "{name} arrived, {} min after the police called it",
                    now.saturating_sub(asked) / MIN
                ),
            );
        } else {
            self.emergency.stats.arrivals += 1;
            self.emergency.stats.response_ticks += now.saturating_sub(reported);
            self.case_note(
                ci,
                format!(
                    "{name} arrived, {} min after the call",
                    now.saturating_sub(reported) / MIN
                ),
            );
        }
        self.emergency.responders[u.index()].until = now + work;
        self.responder_wake(u, now + work);
    }

    /// Finished at the scene: drive on.
    fn responder_leave_scene(&mut self, u: ResponderId) {
        self.finished_at_scene(u);
        let id = MoverId::Service(u);
        let case = self.emergency.responders[u.index()]
            .job
            .as_ref()
            .map(|j| j.case);
        let r = &self.emergency.responders[u.index()];
        let serious_aboard = r.carrying.iter().any(|a| {
            matches!(a, Actor::Resident(_))
                && !case.is_some_and(|c| self.arrested_in(c, *a))
                && !r.drops.iter().any(|d| d.0 == *a)
        });
        let r = &mut self.emergency.responders[u.index()];
        r.blue = serious_aboard;
        r.phase = Stage::Driving;
        if let Some(l) = r.leg.as_mut() {
            l.dest = Dest::Onward;
        }
        if let Some(job) = r.job.clone() {
            let ci = job.case.index();
            self.emergency.cases[ci]
                .scene
                .held
                .retain(|h| h.mover != id);
        }
        if self.traffic.mover(id).is_some() {
            self.release_held(id);
        } else {
            // It reached the end of the road without pulling up: on from
            // there.
            let at = self.emergency.responders[u.index()].at;
            match at {
                Some(n) => self.responder_next(u, n),
                None => self.responder_enter(u),
            }
        }
    }

    /// At the end of a leg on the village roads.
    fn responder_leg_end(&mut self, u: ResponderId) {
        let now = self.tick;
        let id = MoverId::Service(u);
        let Some(leg) = self.emergency.responders[u.index()].leg.take() else {
            return;
        };
        self.end_motion(id);
        let at = *leg.route.nodes.last().unwrap();
        let r = &mut self.emergency.responders[u.index()];
        r.driven_m += leg.route.length_mm / 1000;
        r.at = Some(at);
        match leg.dest {
            Dest::Scene => {
                // Got to the end of the road without pulling up beside the
                // scene (it was on no way it could take): it is there now.
                r.leg = Some(Leg {
                    route: Route {
                        nodes: vec![at],
                        edges: vec![],
                        length_mm: 0,
                    },
                    depart: now,
                    dest: Dest::Scene,
                });
                self.responder_on_scene(u);
            }
            Dest::Onward => self.responder_next(u, at),
            Dest::Home(_) => {
                r.phase = Stage::AtHome;
                r.until = now + HANDOVER_HOME;
                self.responder_wake(u, now + HANDOVER_HOME);
            }
            Dest::Boundary => self.responder_out(u),
            // Fire engines are stepped by `crate::fire`, medical ambulances
            // by `crate::medical`.
            Dest::Fire(_) | Dest::Station(_) | Dest::Patient(_) => {}
        }
    }

    /// From `at`: a dog to drop at home first, then back to the boundary.
    fn responder_next(&mut self, u: ResponderId, at: NodeId) {
        while let Some((_, home)) = self.emergency.responders[u.index()].drops.first().cloned() {
            match self.home_kerb(home).and_then(|k| self.route_from(at, k)) {
                Some(route) => {
                    self.responder_drive(u, route, Dest::Home(home));
                    return;
                }
                // No way home: the dog stays aboard and comes back from
                // the towns later.
                None => {
                    self.emergency.responders[u.index()].drops.remove(0);
                }
            }
        }
        let Some(b) = self.boundary() else {
            self.responder_hold(u, "there is no road back to the towns");
            return;
        };
        if at == b {
            self.responder_out(u);
            return;
        }
        match self.route_from(at, b) {
            Some(route) => self.responder_drive(u, route, Dest::Boundary),
            None => {
                self.emergency.responders[u.index()].at = Some(at);
                self.responder_hold(u, "there is no open road back to the county road");
            }
        }
    }

    fn responder_after_home(&mut self, u: ResponderId) {
        let Some(home) = self.job_home(u) else {
            let at = self.emergency.responders[u.index()].at;
            if let Some(n) = at {
                self.responder_next(u, n);
            }
            return;
        };
        self.hand_over_at_home(u, home);
        self.car_returned(u, home);
        // A child brought to their family with no grown-up of theirs in
        // yet: the crew wait there with them (Section 65), or take them on
        // to wherever in the villages a grown-up of theirs now is (Section
        // 65 review).
        let waiting: Vec<(usize, ResidentId)> = self.emergency.responders[u.index()]
            .drops
            .iter()
            .enumerate()
            .filter_map(|(i, (a, p))| match a {
                Actor::Resident(r) if *p == home => Some((i, *r)),
                _ => None,
            })
            .collect();
        for (i, r) in waiting {
            let to = self.family_place(r);
            if to != home {
                self.emergency.responders[u.index()].drops[i].1 = to;
            }
        }
        if self.emergency.responders[u.index()]
            .drops
            .iter()
            .any(|(a, p)| *p == home && matches!(a, Actor::Resident(_)))
        {
            let now = self.tick;
            let r = &mut self.emergency.responders[u.index()];
            r.phase = Stage::AtHome;
            r.until = now + WAIT_FOR_FAMILY;
            self.responder_wake(u, now + WAIT_FOR_FAMILY);
            return;
        }
        let at = self.emergency.responders[u.index()].at;
        match at {
            Some(n) => self.responder_next(u, n),
            None => self.responder_enter(u),
        }
    }

    /// Off the village roads at the boundary: to the towns, or (the next
    /// county's, with nobody aboard) straight back to its own county.
    fn responder_out(&mut self, u: ResponderId) {
        let now = self.tick;
        let r = &self.emergency.responders[u.index()];
        if self.is_aid(u) && r.carrying.is_empty() {
            self.responder_done(u);
            return;
        }
        let r = &mut self.emergency.responders[u.index()];
        r.phase = Stage::ToTowns;
        r.at = None;
        r.until = now + if r.blue { BLUE_LEG } else { REGION_LEG };
        let t = r.until;
        self.responder_wake(u, t);
    }

    fn responder_in_towns(&mut self, u: ResponderId) {
        let now = self.tick;
        self.car_to_compound(u);
        let r = &mut self.emergency.responders[u.index()];
        r.at = None;
        r.blue = false;
        if r.carrying.is_empty() {
            self.responder_done(u);
            return;
        }
        r.phase = Stage::Handover;
        r.until = now + HANDOVER_TOWNS;
        self.hand_over_in_towns(u);
        self.responder_wake(u, now + HANDOVER_TOWNS);
    }

    /// Its work done: back at base (the next county's go home first).
    fn responder_done(&mut self, u: ResponderId) {
        if !self.is_aid(u) {
            self.responder_free(u);
            return;
        }
        let now = self.tick;
        let r = &mut self.emergency.responders[u.index()];
        r.phase = Stage::ToBase;
        r.until = now + AID_HOME;
        r.job = None;
        r.blue = false;
        r.drops.clear();
        r.leg = None;
        r.at = None;
        r.note.clear();
        self.responder_wake(u, now + AID_HOME);
    }

    /// Back at base and free for the next call.
    fn responder_free(&mut self, u: ResponderId) {
        let r = &mut self.emergency.responders[u.index()];
        r.phase = Stage::Base;
        r.job = None;
        r.blue = false;
        r.drops.clear();
        r.leg = None;
        r.at = None;
        r.note.clear();
        self.dispatch_waiting();
    }

    /// The roads changed: anyone held at the boundary looks again, and so
    /// does every call waiting for a road.
    pub(crate) fn emergency_network_changed(&mut self) {
        if self.emergency.cases.is_empty() {
            return;
        }
        let now = self.tick;
        let held: Vec<ResponderId> = self
            .emergency
            .responders
            .iter()
            .filter(|r| r.phase == Stage::Held)
            .map(|r| r.id)
            .collect();
        for u in held {
            self.responder_wake(u, now);
        }
        self.dispatch_waiting();
    }

    // ------------------------------------------------------- where

    /// The route and when it set off, while `u` is on the village roads.
    pub fn responder_route_ref(&self, u: ResponderId) -> Option<(&Route, Tick)> {
        let l = self.emergency.responders.get(u.index())?.leg.as_ref()?;
        Some((&l.route, l.depart))
    }

    /// Where `u` is at `t` (its middle), if on the village roads.
    pub fn responder_pos_at(&self, u: ResponderId, t: Tick) -> Option<PosMm> {
        let id = MoverId::Service(u);
        if self.traffic.mover(id).is_some() {
            let (f, r, _) = self.vehicle_body_at(id, t)?;
            return Some(f.lerp(r, 1, 2));
        }
        let r = &self.emergency.responders[u.index()];
        r.at.map(|n| self.graph.node(n).pos)
    }

    /// "On its way to CASE-0001 (blue lights)" and the like.
    pub fn responder_doing(&self, r: &Responder) -> String {
        if r.service == Service::Fire {
            return self.engine_doing(r);
        }
        if r.service == Service::Medical {
            return self.medical_doing(r);
        }
        // The job as a task ("a call to CASE-0001", "bringing Robin home")
        // and who it is for.
        let (task, who) = match &r.job {
            Some(j) if j.home && j.need == crate::police::RETURN_CAR => {
                let n = "a car from the police compound".to_string();
                (format!("bringing {n} home"), n)
            }
            Some(j) if j.home => {
                let x = &self.emergency.cases[j.case.index()].casualties[j.who as usize];
                let n = self.actor_name(x.actor);
                (format!("bringing {n} home"), n)
            }
            Some(j) => (format!("a call to {}", j.case), format!("{}", j.case)),
            None => (String::new(), String::new()),
        };
        let blue = if r.blue { " on blue lights" } else { "" };
        let aid = self.is_aid(r.id);
        match r.phase {
            Stage::Base if aid => "at base in the next county".into(),
            Stage::Base => "at base in the towns".into(),
            Stage::Mobilising => format!("getting ready to go out ({task})"),
            Stage::ToBoundary if aid => format!("on its way from the next county{blue} ({task})"),
            Stage::ToBoundary => format!("on the county road{blue} ({task})"),
            Stage::Driving => match r.leg.as_ref().map(|l| l.dest) {
                Some(Dest::Scene) => format!("on its way to {who}{blue}"),
                Some(Dest::Home(p)) => format!("taking {who} home to {}", self.place(p).name),
                _ => format!("leaving the village{blue}"),
            },
            Stage::Held => r.note.clone(),
            Stage::OnScene => format!("at the scene of {who}"),
            Stage::AtHome => format!("handing over at home ({who})"),
            Stage::ToTowns => format!("on the county road back to the towns{blue}"),
            Stage::Handover => "handing over in the towns".into(),
            Stage::ToBase => "on its way back to the next county".into(),
        }
    }
}
