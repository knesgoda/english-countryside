//! Cars and buses at junction controls (SYS-10 part 2b, T-30 G2).
//!
//! Every car and bus on the village roads is a `Mover` (records in
//! `ec_sim_logistics::traffic`). At each junction on its route it stops at
//! the stop line of its approach and is let in only when the rules allow:
//!
//! - a Stop sign means a full stop first (`STOP_DWELL`);
//! - a vehicle follows the one in front through the junction no sooner than
//!   `HEADWAY` after it;
//! - nobody enters while a vehicle making a conflicting movement (crossing or
//!   merging, from the junction's conflict graph) is still inside;
//! - an approach without priority (Give Way or Stop) also gives way to any
//!   vehicle on a priority approach making a conflicting movement that is at
//!   its stop line or will be within `GAP`;
//! - nobody enters when the road ahead is queued back to the junction.
//!
//! Vehicles that cannot go wait at the stop line; later arrivals queue
//! behind them in order and go one at a time. Ties are broken by event
//! order, which is deterministic. A journey with no waiting takes exactly as
//! long as it did before junctions had any effect.
//!
//! Simplifications (documented in docs/sections/sys10_junctions.md):
//! vehicles stop and start at once (no acceleration), queue at fixed spacing,
//! take a fixed time to clear a junction, and there is one lane each way.

use crate::geo::{Mode, Sign, Turn};
use crate::model::*;
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::{PosMm, Route, Tick};
use std::collections::BTreeMap;

/// The stop line is this far back from the junction node.
pub const STOP_BACK_MM: i64 = 6_000;
/// A car and the gap behind it in a queue; a bus and its gap.
pub const CAR_SPACE_MM: i64 = 7_000;
pub const BUS_SPACE_MM: i64 = 14_000;
/// Following through a junction.
pub const HEADWAY: Tick = 2;
/// Why a vehicle waits at a junction when traffic held at a collision scene
/// ahead reaches back to it.
pub const SCENE_HELD: &str = "held: a collision ahead on ";
/// A full stop at a Stop sign.
pub const STOP_DWELL: Tick = 3;
/// A Give Way vehicle waits for a conflicting priority vehicle closer than
/// this to its stop line.
pub const GAP: Tick = 4;
/// Waits longer than this count as long in the junction panel.
pub const LONG_WAIT: Tick = 120;
/// Nobody should be queued this long under viable demand (invariant).
pub const STRANDED: Tick = 20 * 60;

/// Time to clear the junction from the stop line.
pub fn cross_ticks(turn: Turn) -> Tick {
    match turn {
        Turn::Left | Turn::Straight => 3,
        Turn::Right => 4,
    }
}

/// Why a vehicle may not enter yet: when to try again (None: when the
/// lights change), the reason, and the crossing if people on foot hold it.
pub(crate) type Blocked = (Option<Tick>, String, Option<CrossingId>);

impl World {
    /// The junctions on `route` where a vehicle starting at `from_mm` must
    /// be let in. A junction whose stop line it has already passed is not
    /// listed (it is committed).
    pub(crate) fn route_controls(&self, route: &Route, from_mm: i64) -> Vec<Control> {
        let mut out = Vec::new();
        if route.nodes.len() < 3 || self.junctions.junctions.is_empty() {
            return out;
        }
        let mut cum = 0i64;
        for i in 1..route.nodes.len() - 1 {
            let before = cum;
            cum += self.graph.edge(route.edges[i - 1]).length_mm;
            let n = route.nodes[i];
            if self.graph.node(n).pos.z != 0 {
                continue;
            }
            let Some(j) = self.junctions.junction_at(n) else {
                continue;
            };
            let (ein, eout) = (route.edges[i - 1], route.edges[i]);
            let find = |e: EdgeId| {
                j.approaches
                    .iter()
                    .copied()
                    .find(|a| self.junctions.approach(*a).edge == e)
            };
            let (Some(from), Some(to)) = (find(ein), find(eout)) else {
                continue;
            };
            if from == to {
                continue;
            }
            let Some(m) = self
                .junctions
                .live_movements(j.id)
                .find(|m| m.from == from && m.to == to)
            else {
                continue;
            };
            let stop = (cum - STOP_BACK_MM).max(before);
            if stop < from_mm {
                continue;
            }
            out.push(Control {
                junction: j.id,
                approach: from,
                movement: m.id,
                stop_mm: stop,
                at: i as u32,
            });
        }
        out
    }

    /// Start (or restart after a reroute) a vehicle's motion along `route`,
    /// at the start of the route at `start` plus `waited` ticks already
    /// stopped. It continues from where `route_mm`-wise it is now.
    pub(crate) fn set_motion(
        &mut self,
        id: MoverId,
        route: &Route,
        start: Tick,
        waited: Tick,
        speed: i64,
        length_mm: i64,
    ) {
        let now = self.tick;
        // The first vehicle on the roads: people on foot start to matter.
        self.walk_tracking_on();
        let old = self.traffic.remove(id);
        let mut m = Mover {
            id,
            speed,
            length_mm,
            route_mm: route.length_mm,
            start,
            controls: vec![],
            next: 0,
            queued: false,
            line_at: 0,
            waited,
            step: old.as_ref().map(|o| o.step + 1).unwrap_or(0),
            why: String::new(),
            brake: None,
            lag_mm: 0,
        };
        let here = match &old {
            Some(o) => o.mm_at(now),
            None => m.mm_at(now),
        };
        // Same journey: keep the braking (and what braking cost it).
        if let Some(o) = old.as_ref().filter(|o| o.start == start) {
            m.lag_mm = o.lag_mm;
            m.brake = o.brake.clone();
        }
        m.controls = self.route_controls(route, here);
        if let Some(until) = m.brake.as_ref().map(|b| b.until.max(now)) {
            // Braking for someone in the road: it moves off when they are
            // clear, from wherever it has stopped.
            if old.as_ref().is_some_and(|o| o.control().is_none()) {
                self.cancel_motion_done(id);
            }
            self.forget_mover(id, false);
            m.why = "braking for someone in the road".into();
            self.traffic.put(m);
            self.traffic_step_at(id, until);
            self.contact_mover_moved(id);
            return;
        }
        // The old motion had passed its last control, so its end is already
        // scheduled: call that off, the new motion schedules its own.
        if old.as_ref().is_some_and(|o| o.control().is_none()) {
            self.cancel_motion_done(id);
        }
        // Still waiting at the same stop line: keep its place in the queue,
        // even if it now means to turn another way (a turn ban).
        let keep = old.as_ref().is_some_and(|o| {
            o.queued
                && m.controls.first().zip(o.control()).is_some_and(|(a, b)| {
                    a.junction == b.junction && a.approach == b.approach && a.stop_mm == here
                })
        });
        self.forget_mover(id, keep);
        if keep {
            let o = old.unwrap();
            m.queued = true;
            m.line_at = o.line_at;
            m.why = o.why;
            m.waited = o.waited;
            self.traffic.put(m);
            // A head of queue needs its retry back.
            let c = self.traffic.mover(id).unwrap().control().unwrap().clone();
            let head = self
                .traffic
                .at(c.junction)
                .and_then(|t| t.queue(c.approach).first().copied());
            if head == Some(id) {
                self.traffic_step_at(id, now);
            }
            self.contact_mover_moved(id);
            return;
        }
        if let Some(o) = &old {
            if o.queued {
                // Released from a queue it no longer needs to be in: the time
                // waited so far counts.
                m.waited = o.waited + now.saturating_sub(o.line_at);
                m.start = start;
            }
        }
        self.traffic.put(m);
        self.mover_go_on(id);
        self.contact_mover_moved(id);
    }

    /// Take a vehicle off every junction list (queues too, unless `keep`).
    /// A vehicle behind it that is now at the head of its queue is woken:
    /// followers have no retry of their own.
    fn forget_mover(&mut self, id: MoverId, keep_queue: bool) {
        let mut wake = Vec::new();
        for jt in &mut self.traffic.junctions {
            jt.coming.retain(|c| c.who != id);
            if !keep_queue {
                for q in &mut jt.queues {
                    let was_head = q.waiting.first() == Some(&id);
                    q.waiting.retain(|w| *w != id);
                    if was_head {
                        wake.extend(q.waiting.first().copied());
                    }
                }
            }
        }
        let now = self.tick;
        for w in wake {
            self.traffic_step_at(w, now);
        }
    }

    /// Call off the scheduled end of a vehicle's motion: the driver's
    /// arrival, or the end of the bus's leg.
    pub(crate) fn cancel_motion_done(&mut self, id: MoverId) {
        match id {
            MoverId::Car(v) => {
                if let VehicleState::Driven(rid) = self.transport.vehicles[v.index()].state {
                    let r = &mut self.residents[rid.index()];
                    if matches!(r.state, ResState::Driving(_)) {
                        r.trip_seq += 1;
                    }
                }
            }
            MoverId::Bus(b) => {
                if let Some(run) = self.bus.run_of_bus(b).map(|r| r.id) {
                    if let Some(r) = self.bus.run_mut(run) {
                        r.step += 1;
                    }
                }
            }
            MoverId::Service(u) => self.responder_cancel_done(u),
        }
    }

    /// A vehicle's journey has ended (or it left the roads): forget it.
    pub(crate) fn end_motion(&mut self, id: MoverId) {
        if self.traffic.remove(id).is_some() {
            self.forget_mover(id, false);
        }
    }

    pub(crate) fn traffic_step_at(&mut self, id: MoverId, t: Tick) {
        let Some(m) = self.traffic.mover_mut(id) else {
            return;
        };
        m.step += 1;
        let step = m.step;
        self.schedule(t, Event::TrafficStep { mover: id, step });
    }

    /// Moving on from its current point: schedule its arrival at the next
    /// stop line, or the end of its journey.
    pub(crate) fn mover_go_on(&mut self, id: MoverId) {
        // A collision ahead: it stops short of the scene (SYS-27).
        if self.scene_brake(id) {
            return;
        }
        let m = self.traffic.mover(id).unwrap().clone();
        match m.control() {
            Some(c) => {
                let at = m.time_to(c.stop_mm).max(self.tick);
                self.traffic.at_mut(c.junction).coming.push(Coming {
                    who: id,
                    approach: c.approach,
                    movement: c.movement,
                    at,
                });
                self.traffic_step_at(id, at);
            }
            None => {
                let end = m.time_to(m.route_mm).max(self.tick);
                self.motion_done(id, end);
            }
        }
    }

    /// The vehicle will reach the end of its route at `end`: hand back to
    /// whoever drives it.
    fn motion_done(&mut self, id: MoverId, end: Tick) {
        match id {
            MoverId::Car(v) => {
                let VehicleState::Driven(rid) = self.transport.vehicles[v.index()].state else {
                    return;
                };
                let r = &self.residents[rid.index()];
                let ResState::Driving(t) = &r.state else {
                    return;
                };
                let after = self.drive_times(t.from, t.to, t.route.length_mm).after;
                let arrive = end + after;
                let r = &mut self.residents[rid.index()];
                if let ResState::Driving(t) = &mut r.state {
                    t.arrive = arrive;
                }
                let seq = r.trip_seq;
                self.schedule(arrive, Event::Arrive { resident: rid, seq });
            }
            MoverId::Bus(b) => {
                let Some(run) = self.bus.run_of_bus(b).map(|r| r.id) else {
                    return;
                };
                if let Some(leg) = self.bus.run_mut(run).and_then(|r| r.leg.as_mut()) {
                    leg.arrive = end;
                }
                self.bus_leg_end_at(run, end);
            }
            MoverId::Service(u) => self.responder_motion_done(u, end),
        }
    }

    pub(crate) fn on_traffic_step(&mut self, id: MoverId, step: u64) {
        let now = self.tick;
        let Some(m) = self.traffic.mover(id) else {
            return;
        };
        if m.step != step {
            return;
        }
        if let Some(b) = &m.brake {
            if now >= b.until {
                self.release_brake(id);
                // Not into someone else still in the road ahead.
                self.hold_for_anyone_ahead(id);
            }
            return;
        }
        let Some(c) = m.control().cloned() else {
            return;
        };
        let queued = m.queued;
        if !queued {
            // At the stop line. A collision ahead: another way from here, if
            // there is one (SYS-27).
            if self.scene_detour(id) {
                return;
            }
            let jt = self.traffic.at_mut(c.junction);
            jt.coming.retain(|x| x.who != id);
            let ahead = jt.queue(c.approach).len();
            let m = self.traffic.mover_mut(id).unwrap();
            m.queued = true;
            m.line_at = now;
            // Drivers pull aside for an emergency vehicle on blue lights: it
            // goes to the front of the queue, behind any others already
            // there (Section 70: queued behind traffic held for one
            // collision, ambulances for three others waited all night).
            let first = self.goes_first(id);
            let front = if ahead > 0 && first {
                let q = self
                    .traffic
                    .at(c.junction)
                    .map(|t| t.queue(c.approach))
                    .unwrap_or(&[]);
                Some(q.iter().take_while(|w| self.goes_first(**w)).count())
            } else {
                None
            };
            if let Some(at) = front {
                self.traffic
                    .at_mut(c.junction)
                    .queue_mut(c.approach)
                    .insert(at, id);
                if at > 0 {
                    self.note_if_scene_ahead(id, &c);
                    self.traffic.mover_mut(id).unwrap().why =
                        format!("queueing at {} behind {at} let through first", c.junction);
                    return;
                }
            } else {
                if ahead > 0 {
                    self.traffic
                        .at_mut(c.junction)
                        .queue_mut(c.approach)
                        .push(id);
                    self.note_if_scene_ahead(id, &c);
                    let n = ahead as u32 + 1;
                    let s = self.traffic.stats_mut(c.approach);
                    s.most_queued = s.most_queued.max(n);
                    self.watch_queue(c.junction, n);
                    let why = format!(
                        "queueing at {} behind {ahead} {}",
                        c.junction,
                        if ahead == 1 { "vehicle" } else { "vehicles" }
                    );
                    self.traffic.mover_mut(id).unwrap().why = why;
                    return;
                }
                self.traffic
                    .at_mut(c.junction)
                    .queue_mut(c.approach)
                    .push(id);
                let s = self.traffic.stats_mut(c.approach);
                s.most_queued = s.most_queued.max(1);
                self.watch_queue(c.junction, 1);
            }
        } else if self
            .traffic
            .at(c.junction)
            .and_then(|t| t.queue(c.approach).first().copied())
            != Some(id)
        {
            // Not at the head (it will be woken when it is).
            return;
        }
        // A driver ignoring the controls (fixture hook, Section 17) goes
        // through lights and past people on foot; it is recorded.
        let ignoring = self.ignores_controls(id);
        match self.may_enter(id, &c, ignoring) {
            Ok(()) => {
                if ignoring {
                    self.note_breach(id, &c);
                }
                self.enter_junction(id, &c)
            }
            Err((retry, why, xing)) => {
                // Giving way to people on foot: counted once for each time
                // a vehicle stops for them.
                if let Some(x) = xing {
                    let before = &self.traffic.mover(id).unwrap().why;
                    if !before.starts_with(crate::crossings::FOR_PEOPLE) {
                        self.walkers.stats_mut(x).gave_way += 1;
                    }
                }
                // Held back by a collision scene ahead: everyone aboard,
                // and in the queue behind, is held up on their way.
                if let Some(road) = why.strip_prefix(SCENE_HELD) {
                    if !self.traffic.mover(id).unwrap().why.starts_with(SCENE_HELD) {
                        let note =
                            format!("{}: a collision ahead on {road}", crate::folk::HELD_UP[1]);
                        let queue: Vec<MoverId> = self
                            .traffic
                            .at(c.junction)
                            .map(|t| t.queue(c.approach).to_vec())
                            .unwrap_or_default();
                        for m in std::iter::once(id).chain(queue.into_iter().filter(|m| *m != id)) {
                            self.note_aboard(m, &note);
                        }
                    }
                }
                self.traffic.mover_mut(id).unwrap().why = why;
                match retry {
                    Some(t) => self.traffic_step_at(id, t.max(now + 1)),
                    // At red: woken when the lights give it green.
                    None => self.lights_demand(c.junction),
                }
            }
        }
    }

    /// Joining a queue whose head is held back by a collision scene: those
    /// aboard are held up on their way too (Section 72 review: the queue was
    /// noted only when its head was first held).
    fn note_if_scene_ahead(&mut self, id: MoverId, c: &Control) {
        let road = self
            .traffic
            .at(c.junction)
            .and_then(|t| t.queue(c.approach).first().copied())
            .filter(|h| *h != id)
            .and_then(|h| self.traffic.mover(h))
            .and_then(|m| m.why.strip_prefix(SCENE_HELD).map(str::to_string));
        if let Some(road) = road {
            let note = format!("{}: a collision ahead on {road}", crate::folk::HELD_UP[1]);
            self.note_aboard(id, &note);
        }
    }

    /// Is `id` an emergency vehicle on blue lights?
    /// Does traffic let `id` through first: on blue lights, or a van or
    /// truck without them on its way to a scene that waits for it (the
    /// police there wave it past the traffic they hold; Section 70: an
    /// animal rescue van queued behind 350 cars held for the dog it was
    /// coming for).
    pub(crate) fn goes_first(&self, id: MoverId) -> bool {
        let MoverId::Service(u) = id else {
            return false;
        };
        let r = &self.emergency.responders[u.index()];
        r.blue
            || r.job.as_ref().is_some_and(|t| {
                !t.home
                    && self
                        .emergency
                        .cases
                        .get(t.case.index())
                        .is_some_and(|c| c.open())
            })
    }

    /// The road with a collision scene ahead of `id` that leaves no room
    /// for it past `c`'s junction, if one does (emergency vehicles are
    /// never held). Judged from the scenes, not from what it last waited
    /// for: a vehicle held there also waits at the lights or gives way in
    /// turn, and is still held (Section 70).
    pub(crate) fn scene_holds(&self, id: MoverId, c: &Control) -> Option<String> {
        if matches!(id, MoverId::Service(_)) || !self.emergency.cases.iter().any(|x| x.open()) {
            return None;
        }
        let m = self.traffic.mover(id)?;
        let (route, _) = self.mover_route_ref(id)?;
        let next = m
            .controls
            .get(m.next as usize + 1)
            .map_or(m.route_mm, |n| n.stop_mm);
        let (room, road) = self.scene_room_on(route, c.stop_mm + STOP_BACK_MM, next)?;
        (room < m.length_mm).then_some(road)
    }

    /// Was traffic out of junction `j` held for a collision scene until
    /// lately: a scene there now, or cleared less than [`STRANDED`] ago, on
    /// a road out of it before the next junction. Judged from where the
    /// scenes are, not from what the vehicles last waited for: the one held
    /// at the line also waits at the lights or gives way in turn, and once
    /// the scene clears it goes and the next in the queue has waited the
    /// whole time (Section 70).
    pub(crate) fn scene_held_lately(&self, j: usize) -> bool {
        let now = self.tick;
        let lately: Vec<EdgeId> = self
            .emergency
            .cases
            .iter()
            .filter(|c| {
                c.scene
                    .cleared
                    .is_none_or(|t| now.saturating_sub(t) <= STRANDED)
            })
            .map(|c| c.scene.edge)
            .collect();
        if lately.is_empty() {
            return false;
        }
        let jn = &self.junctions.junctions[j];
        for a in &jn.approaches {
            let ap = self.junctions.approach(*a);
            if ap.removed {
                continue;
            }
            let (mut e, mut n) = (ap.edge, jn.node);
            // Along the arm to the next junction (through bends and other
            // plain nodes where the road just goes on).
            for _ in 0..64 {
                if lately.contains(&e) {
                    return true;
                }
                n = self.graph.edge(e).other(n);
                if self.junctions.junction_at(n).is_some() {
                    break;
                }
                let mut on = self.graph.adjacency[n.index()]
                    .iter()
                    .filter(|x| **x != e && self.graph.edge(**x).kind.allows(Mode::Car));
                match (on.next(), on.next()) {
                    (Some(x), None) => e = *x,
                    _ => break,
                }
            }
        }
        false
    }

    /// May `id`, at the head of its approach, enter now? Err with when to
    /// try again (None: when the lights give it green) and why it waits.
    fn may_enter(&self, id: MoverId, c: &Control, ignore: bool) -> Result<(), Blocked> {
        let now = self.tick;
        let m = self.traffic.mover(id).unwrap();
        let ap = self.junctions.approach(c.approach);
        let jt = self.traffic.at(c.junction);
        // Traffic lights take over from the signs: go only on green.
        let lit = self.aspect(c.junction, c.approach);
        if let Some(a) = lit {
            if a != Aspect::Green && !ignore {
                return Err((None, format!("waiting at the lights ({})", a.label()), None));
            }
        }
        // People on foot on (or about to step on) a crossing it would use,
        // or pedestrian lights showing red to traffic.
        if !ignore {
            if let Some(b) = self.walkers_block(c) {
                return Err(b);
            }
            if let Some(b) = self.walker_in_path(id, c) {
                return Err(b);
            }
        }
        // At a Stop sign each vehicle stops at the line itself: from when it
        // got there, or when the one in front went.
        if lit.is_none() && ap.sign == Sign::Stop {
            let at_line = jt
                .and_then(|j| j.last_in(c.approach))
                .map_or(m.line_at, |t| t.max(m.line_at));
            if now < at_line + STOP_DWELL {
                return Err((
                    Some(at_line + STOP_DWELL),
                    "stopped at the Stop line".into(),
                    None,
                ));
            }
        }
        if let Some(t) = jt.and_then(|j| j.last_in(c.approach)) {
            if now < t + HEADWAY {
                return Err((
                    Some(t + HEADWAY),
                    "following the vehicle in front".into(),
                    None,
                ));
            }
        }
        let Some(jt) = jt else {
            return Ok(());
        };
        // Someone conflicting is still inside.
        if let Some(x) = jt
            .inside
            .iter()
            .filter(|x| x.until > now && x.who != id && self.conflicting(x.movement, c.movement))
            .max_by_key(|x| x.until)
        {
            return Err((
                Some(x.until),
                format!(
                    "waiting for {} to clear the junction",
                    self.mover_name(x.who)
                ),
                None,
            ));
        }
        // Give way to priority traffic about to cross our path. On the main
        // road, a vehicle turning right gives way to oncoming traffic.
        // Traffic standing still at the line does not hold up a vehicle let
        // through first (`goes_first`), and one held there by a collision scene ahead holds
        // up nobody (it would wait for the ambulance that waits for it).
        let turn = self.junctions.movements[c.movement.index()].turn;
        if lit.is_none() && (!ap.priority || turn == Turn::Right) {
            let first = self.goes_first(id);
            let soon = jt
                .coming
                .iter()
                .filter(|x| x.who != id && x.at < now + GAP)
                .map(|x| (x.who, x.approach, x.movement, x.at))
                .chain(jt.queues.iter().filter(|_| !first).filter_map(|q| {
                    let w = *q.waiting.first()?;
                    let hc = self.traffic.mover(w)?.control()?;
                    if self.scene_holds(w, hc).is_some() {
                        return None;
                    }
                    Some((w, q.approach, hc.movement, now))
                }))
                .filter(|x| x.0 != id && x.1 != c.approach)
                .filter(|x| self.junctions.approach(x.1).priority)
                .filter(|x| {
                    !ap.priority || self.junctions.movements[x.2.index()].turn != Turn::Right
                })
                .filter(|x| self.conflicting(x.2, c.movement))
                .min_by_key(|x| (x.3, x.0));
            if let Some((_, a, _, at)) = soon {
                return Err((
                    Some(at.max(now) + 1),
                    format!("giving way to traffic on {}", self.approach_label(a)),
                    None,
                ));
            }
        }
        // Keep the junction clear when traffic held at a collision scene
        // ahead reaches back to it (emergency vehicles go through).
        if let Some(road) = self.scene_holds(id, c) {
            return Err((Some(now + HEADWAY), format!("{SCENE_HELD}{road}"), None));
        }
        if let Some(b) = self.queued_back(id, c) {
            return Err(b);
        }
        Ok(())
    }

    /// Is the road out of `c`'s junction queued back to it, with no room
    /// for `id`? Keep the junction clear. Blue lights pass the queue on the
    /// other side of the road; a responder without them (an animal rescue
    /// van) waits like anyone, unless that queue is held for a collision
    /// scene, where the police wave it through (Section 70, review of PR 76).
    pub(crate) fn queued_back(&self, id: MoverId, c: &Control) -> Option<Blocked> {
        let (k, a2, room) = self.exit_queue_room(c)?;
        if self.blue(id) {
            return None;
        }
        let q = self.traffic.at(k).map(|t| t.queue(a2)).unwrap_or(&[]);
        let scene = || {
            q.first().is_some_and(|h| {
                self.traffic
                    .mover(*h)
                    .and_then(|m| m.control())
                    .is_some_and(|hc| self.scene_holds(*h, hc).is_some())
            })
        };
        if self.goes_first(id) && scene() {
            return None;
        }
        let len = self.traffic.mover(id)?.length_mm;
        let used: i64 = q
            .iter()
            .filter_map(|w| self.traffic.mover(*w))
            .map(|w| w.length_mm)
            .sum();
        (used > 0 && used + len > room).then(|| {
            (
                Some(self.tick + HEADWAY),
                "the road ahead is queued back to the junction".into(),
                None,
            )
        })
    }

    /// An emergency vehicle on blue lights?
    pub(crate) fn blue(&self, id: MoverId) -> bool {
        matches!(id, MoverId::Service(u) if self.emergency.responders[u.index()].blue)
    }

    /// The junction at the far end of the movement's exit road, the approach
    /// it arrives on there, and the room (mm) between that stop line and
    /// this junction.
    pub(crate) fn exit_queue_room(&self, c: &Control) -> Option<(JunctionId, ApproachId, i64)> {
        let mv = &self.junctions.movements[c.movement.index()];
        let out = self.junctions.approach(mv.to);
        let e = self.graph.edge(out.edge);
        let here = self.junctions.junctions[c.junction.index()].node;
        let far = e.other(here);
        let k = self.junctions.junction_at(far)?;
        let a2 = k
            .approaches
            .iter()
            .copied()
            .find(|a| self.junctions.approach(*a).edge == e.id)?;
        Some((k.id, a2, (e.length_mm - STOP_BACK_MM).max(0)))
    }

    fn enter_junction(&mut self, id: MoverId, c: &Control) {
        let now = self.tick;
        let turn = self.junctions.movements[c.movement.index()].turn;
        let jt = self.traffic.at_mut(c.junction);
        jt.inside.retain(|x| x.until > now);
        jt.inside.push(Inside {
            who: id,
            movement: c.movement,
            until: now + cross_ticks(turn),
        });
        jt.set_last_in(c.approach, now);
        let q = jt.queue_mut(c.approach);
        q.retain(|w| *w != id);
        let next_head = q.first().copied();
        let m = self.traffic.mover_mut(id).unwrap();
        let w = now.saturating_sub(m.line_at);
        m.waited += w;
        m.queued = false;
        m.next += 1;
        m.why.clear();
        let s = self.traffic.stats_mut(c.approach);
        s.through += 1;
        s.waited += w;
        s.longest = s.longest.max(w);
        self.watch_in(c.junction, c.movement, w, now + cross_ticks(turn));
        self.mover_go_on(id);
        if let Some(h) = next_head {
            self.traffic_step_at(h, now + HEADWAY);
        }
        self.update_estimate(id);
    }

    /// Keep the driver's expected arrival (used by planners) up to date.
    pub(crate) fn update_estimate(&mut self, id: MoverId) {
        let MoverId::Car(v) = id else {
            return;
        };
        let VehicleState::Driven(rid) = self.transport.vehicles[v.index()].state else {
            return;
        };
        let Some(m) = self.traffic.mover(id) else {
            return;
        };
        let end = m.time_to(m.route_mm);
        let r = &self.residents[rid.index()];
        let ResState::Driving(t) = &r.state else {
            return;
        };
        let after = self.drive_times(t.from, t.to, t.route.length_mm).after;
        if let ResState::Driving(t) = &mut self.residents[rid.index()].state {
            t.arrive = t.arrive.max(end + after);
        }
    }

    /// Do two movements at one junction cross or merge?
    pub fn conflicting(&self, a: MovementId, b: MovementId) -> bool {
        if a == b {
            return false;
        }
        let key = (a.min(b), a.max(b));
        self.junctions
            .conflicts
            .binary_search_by_key(&key, |c| (c.a, c.b))
            .is_ok()
    }

    pub fn mover_name(&self, id: MoverId) -> String {
        match id {
            MoverId::Car(v) => match self.transport.vehicles[v.index()].state {
                VehicleState::Driven(r) => format!("{}'s car", self.resident(r).name),
                _ => format!("{v}"),
            },
            MoverId::Bus(b) => format!("the county bus ({b})"),
            MoverId::Service(u) => self
                .emergency
                .responders
                .get(u.index())
                .map(|r| format!("the {}", r.name.to_lowercase()))
                .unwrap_or_else(|| format!("{u}")),
        }
    }

    /// "Main Street from the east": which road, and which way the traffic
    /// on it comes from.
    pub fn approach_label(&self, a: ApproachId) -> String {
        let (x, y) = self.junctions.approach(a).dir;
        let from = if x.abs() >= y.abs() {
            if x > 0 {
                "east"
            } else {
                "west"
            }
        } else if y > 0 {
            "north"
        } else {
            "south"
        };
        format!("{} from the {from}", self.approach_name(a))
    }

    pub fn approach_name(&self, a: ApproachId) -> String {
        let ap = self.junctions.approach(a);
        match ap.road {
            Some(r) => self.roads[r.index()].name.clone(),
            None => self.graph.edge(ap.edge).label.clone(),
        }
    }

    /// Distance along its route of a vehicle at `t`, standing in its queue
    /// (display: queued vehicles stand one behind another).
    pub fn mover_mm_at(&self, id: MoverId, t: Tick) -> Option<i64> {
        let m = self.traffic.mover(id)?;
        let Some(c) = m.control() else {
            return Some(m.mm_at(t));
        };
        let queue = self
            .traffic
            .at(c.junction)
            .map(|j| j.queue(c.approach))
            .unwrap_or(&[]);
        let mut back = c.stop_mm;
        for w in queue {
            if *w == id {
                return Some(back.max(0));
            }
            back -= self
                .traffic
                .mover(*w)
                .map(|x| x.length_mm)
                .unwrap_or(CAR_SPACE_MM);
        }
        // Moving up to the back of the queue.
        Some(m.mm_at(t).min(back.max(0)).max(0))
    }

    /// A fresh record of where queued vehicles stand, filled in queue by
    /// queue as `mover_mm_at_in` asks. Working out a queue once lets a
    /// sweep that asks where many vehicles are answer each without walking
    /// a long queue every time (a jam of hundreds of cars made that the
    /// slowest thing in the simulation, T-15).
    pub(crate) fn queue_ahead(&self) -> QueueAhead {
        QueueAhead::default()
    }

    /// As `mover_mm_at`, with queues worked out once in `qa` (which must not
    /// outlive a change to the traffic).
    pub(crate) fn mover_mm_at_in(&self, id: MoverId, t: Tick, qa: &QueueAhead) -> Option<i64> {
        let m = self.traffic.mover(id)?;
        if m.control().is_none() {
            return Some(m.mm_at(t));
        }
        self.mover_slot_in(id, t, qa).map(|d| d.max(0))
    }

    /// Is vehicle `id` on the road at `t`? Not while its queue reaches back
    /// past the start of its route: it is still waiting to get on (in its
    /// drive, or beyond the edge of the map), and has no body on the road
    /// to meet anyone with, or for anyone crossing to wait for (Section 70:
    /// the T-31 G5 dense run found a hundred cars stacked where their
    /// routes began, touching everyone who crossed there).
    pub(crate) fn mover_on_road_in(&self, id: MoverId, t: Tick, qa: &QueueAhead) -> bool {
        match self.traffic.mover(id) {
            Some(m) if m.control().is_some() => {
                self.mover_slot_in(id, t, qa).is_some_and(|d| d >= 0)
            }
            Some(_) => true,
            None => false,
        }
    }

    /// Where a vehicle under control stands in (or moves up to) its queue at
    /// `t`: before the start of its route (negative) if the queue is longer
    /// than the road behind the stop line.
    fn mover_slot_in(&self, id: MoverId, t: Tick, qa: &QueueAhead) -> Option<i64> {
        let m = self.traffic.mover(id)?;
        let c = m.control()?;
        let mut queues = qa.queues.borrow_mut();
        let (ahead, total) = queues.entry((c.junction, c.approach)).or_insert_with(|| {
            let queue = self
                .traffic
                .at(c.junction)
                .map(|j| j.queue(c.approach))
                .unwrap_or(&[]);
            let mut ahead = BTreeMap::new();
            let mut back = 0;
            for w in queue {
                ahead.entry(*w).or_insert(back);
                back += self
                    .traffic
                    .mover(*w)
                    .map(|x| x.length_mm)
                    .unwrap_or(CAR_SPACE_MM);
            }
            (ahead, back)
        });
        if let Some(a) = ahead.get(&id) {
            return Some(c.stop_mm - a);
        }
        // Moving up to the back of the queue.
        let back = c.stop_mm - *total;
        Some(m.mm_at(t).min(back))
    }

    /// Network edits: rebuild every vehicle's junctions from where it is.
    /// A road built onto one a vehicle is following splits it; the vehicle
    /// follows the new pieces (same way, same length), so the new junction
    /// is on its route.
    pub(crate) fn traffic_network_changed(&mut self) {
        let ids: Vec<MoverId> = self.traffic.movers.iter().map(|m| m.id).collect();
        for id in ids {
            let split = self.resplit_mover_route(id);
            let Some((route, start)) = self.mover_route(id) else {
                continue;
            };
            let m = self.traffic.mover(id).unwrap();
            // Same way and the same junctions ahead: it carries on as it
            // was. Setting it off again would call off its arrival and book
            // it afresh, for every vehicle on the roads at every edit.
            if !split
                && self.route_controls(&route, m.mm_at(self.tick))
                    == m.controls[(m.next as usize).min(m.controls.len())..]
            {
                continue;
            }
            let m = m.clone();
            self.set_motion(id, &route, start, m.waited, m.speed, m.length_mm);
        }
        let live = self.junctions.junctions.len();
        for (i, jt) in self.traffic.junctions.iter_mut().enumerate() {
            if i >= live || self.junctions.junctions[i].removed {
                jt.queues.clear();
                jt.coming.clear();
            }
        }
        self.lights_network_changed();
        self.contact_network_changed();
    }

    /// Follow the new pieces of any road on its way that was split. True
    /// if its route changed.
    fn resplit_mover_route(&mut self, id: MoverId) -> bool {
        match id {
            MoverId::Car(v) => {
                let VehicleState::Driven(rid) = self.transport.vehicles[v.index()].state else {
                    return false;
                };
                let ResState::Driving(t) = &self.resident(rid).state else {
                    return false;
                };
                let Some(r) = self.resplit_route(&t.route) else {
                    return false;
                };
                if let ResState::Driving(t) = &mut self.residents[rid.index()].state {
                    t.route = r;
                }
                true
            }
            MoverId::Bus(b) => {
                let Some(run) = self.bus.run_of_bus(b).map(|r| r.id) else {
                    return false;
                };
                let Some(r) = self
                    .bus
                    .run(run)
                    .and_then(|r| r.leg.as_ref())
                    .and_then(|l| self.resplit_route(&l.route))
                else {
                    return false;
                };
                if let Some(leg) = self.bus.run_mut(run).and_then(|r| r.leg.as_mut()) {
                    leg.route = r;
                }
                true
            }
            MoverId::Service(u) => {
                let Some(r) = self
                    .emergency
                    .responders
                    .get(u.index())
                    .and_then(|r| r.leg.as_ref())
                    .and_then(|l| self.resplit_route(&l.route))
                else {
                    return false;
                };
                if let Some(leg) = self.emergency.responders[u.index()].leg.as_mut() {
                    leg.route = r;
                }
                true
            }
        }
    }

    /// `route` through edges that have since been split by a road built
    /// onto them, through the new pieces instead. None if none was split.
    pub(crate) fn resplit_route(&self, route: &Route) -> Option<Route> {
        if !route.edges.iter().any(|e| self.graph.edge(*e).removed) {
            return None;
        }
        let mut nodes = vec![route.nodes[0]];
        let mut edges = Vec::new();
        let mut changed = false;
        for (i, e) in route.edges.iter().enumerate() {
            let b = route.nodes[i + 1];
            let ed = self.graph.edge(*e);
            if ed.removed {
                if let Some((ns, es)) = self.split_pieces(*e, route.nodes[i], b) {
                    nodes.extend(ns);
                    edges.extend(es);
                    changed = true;
                    continue;
                }
            }
            nodes.push(b);
            edges.push(*e);
        }
        if !changed {
            return None;
        }
        let length_mm = edges.iter().map(|e| self.graph.edge(*e).length_mm).sum();
        Some(Route {
            nodes,
            edges,
            length_mm,
        })
    }

    /// The live pieces of removed edge `old` from `a` to `b`: edges of the
    /// same road and kind, no longer in all than `old` was (to rounding).
    /// Nodes returned exclude `a`.
    fn split_pieces(
        &self,
        old: EdgeId,
        a: NodeId,
        b: NodeId,
    ) -> Option<(Vec<NodeId>, Vec<EdgeId>)> {
        let o = self.graph.edge(old);
        let max = o.length_mm + 1_000;
        let mut stack: Vec<(NodeId, Vec<NodeId>, Vec<EdgeId>, i64)> = vec![(a, vec![], vec![], 0)];
        while let Some((n, ns, es, len)) = stack.pop() {
            if n == b && !es.is_empty() {
                return Some((ns, es));
            }
            for e in &self.graph.adjacency[n.index()] {
                let ed = self.graph.edge(*e);
                if ed.removed || ed.road != o.road || ed.kind != o.kind {
                    continue;
                }
                let next = ed.other(n);
                let l = len + ed.length_mm;
                if l > max || next == a || ns.contains(&next) {
                    continue;
                }
                let mut ns2 = ns.clone();
                ns2.push(next);
                let mut es2 = es.clone();
                es2.push(*e);
                stack.push((next, ns2, es2, l));
            }
        }
        None
    }

    /// The route a vehicle is following and when it was at its start.
    fn mover_route(&self, id: MoverId) -> Option<(Route, Tick)> {
        self.mover_route_ref(id).map(|(r, t)| (r.clone(), t))
    }

    /// As `mover_route`, borrowed.
    pub fn mover_route_ref(&self, id: MoverId) -> Option<(&Route, Tick)> {
        match id {
            MoverId::Car(v) => {
                let VehicleState::Driven(rid) = self.transport.vehicles[v.index()].state else {
                    return None;
                };
                let ResState::Driving(t) = &self.resident(rid).state else {
                    return None;
                };
                let before = self.drive_times(t.from, t.to, t.route.length_mm).before;
                Some((&t.route, t.depart + before))
            }
            MoverId::Bus(b) => {
                let r = self.bus.run_of_bus(b)?;
                let leg = r.leg.as_ref()?;
                Some((&leg.route, leg.depart))
            }
            MoverId::Service(u) => self.responder_route_ref(u),
        }
    }

    /// Position on the map of a vehicle under junction control at `t`.
    pub fn mover_pos_at(&self, id: MoverId, route: &Route, t: Tick) -> Option<PosMm> {
        let d = self.mover_mm_at(id, t)?;
        Some(self.graph.pos_along(&route.nodes, d.min(route.length_mm)))
    }

    /// Why a vehicle is stopped at a junction now, if it is: "at JCT-0002
    /// on Road 3 from the south: giving way to ... (4s)".
    pub fn mover_wait_line(&self, id: MoverId) -> Option<String> {
        let m = self.traffic.mover(id)?;
        if !m.queued {
            return None;
        }
        let c = m.control()?;
        let ahead = self
            .traffic
            .at(c.junction)
            .and_then(|t| t.queue(c.approach).iter().position(|w| *w == id))
            .unwrap_or(0);
        let why = if ahead > 0 {
            format!(
                "queueing behind {ahead} {}",
                if ahead == 1 { "vehicle" } else { "vehicles" }
            )
        } else if let Some(a) = self
            .aspect(c.junction, c.approach)
            .filter(|a| *a != Aspect::Green)
        {
            // The lights may have changed since the driver stopped.
            format!("waiting at the lights ({})", a.label())
        } else {
            m.why.clone()
        };
        Some(format!(
            "stopped at {} on {}: {why} ({}s)",
            c.junction,
            self.approach_label(c.approach),
            self.tick.saturating_sub(m.line_at)
        ))
    }

    /// The same for a driver, by who is driving.
    pub fn driver_wait_line(&self, rid: ResidentId) -> Option<String> {
        let car = self.transport.driven_by(rid)?;
        self.mover_wait_line(MoverId::Car(car))
    }

    /// Lines for the junction panel: queues, waits and throughput.
    pub fn junction_traffic_lines(&self, j: JunctionId) -> Vec<String> {
        let mut v = Vec::new();
        let Some(jn) = self
            .junctions
            .junctions
            .get(j.index())
            .filter(|x| !x.removed)
        else {
            return v;
        };
        let jt = self.traffic.at(j);
        if let Some(l) = self.lights_line(j) {
            v.push(l);
        }
        for a in &jn.approaches {
            let s = self.traffic.stats(*a);
            let q = jt.map(|t| t.queue(*a).len()).unwrap_or(0);
            let avg = s.waited.checked_div(s.through).unwrap_or(0);
            let control = match self.aspect(j, *a) {
                Some(x) => format!("lights, {}", x.label()),
                None => self.junctions.approach(*a).sign.label().to_string(),
            };
            v.push(format!(
                "  {} ({}): {} through, wait avg {}s, longest {}s, most queued {}{}",
                self.approach_label(*a),
                control,
                s.through,
                avg,
                s.longest,
                s.most_queued,
                if q > 0 {
                    format!("; {q} waiting now")
                } else {
                    String::new()
                }
            ));
        }
        if let Some(jt) = jt {
            let inside: Vec<String> = jt
                .inside
                .iter()
                .filter(|x| x.until > self.tick)
                .map(|x| self.mover_name(x.who))
                .collect();
            if !inside.is_empty() {
                v.push(format!("  Crossing now: {}", inside.join(", ")));
            }
        }
        v
    }

    /// Traffic checks: queues and junction lists agree with the vehicles;
    /// no two conflicting movements inside a junction at once; nobody is
    /// stranded in a queue.
    pub fn traffic_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        let now = self.tick;
        for (j, jt) in self.traffic.junctions.iter().enumerate() {
            let live: Vec<&Inside> = jt.inside.iter().filter(|x| x.until > now).collect();
            for (i, a) in live.iter().enumerate() {
                for b in &live[i + 1..] {
                    if self.conflicting(a.movement, b.movement) {
                        v.push(format!(
                            "JCT-{j:04}: {} and {} are inside on conflicting movements",
                            a.who, b.who
                        ));
                    }
                }
            }
            for q in &jt.queues {
                // A queue held at the line for a collision scene ahead
                // waits for the scene (its case has checks of its own), and
                // takes a while to get going once it clears: not stranded.
                // Judged only for a queue that has waited that long.
                let mut scene: Option<bool> = None;
                for w in &q.waiting {
                    match self.traffic.mover(*w) {
                        Some(m)
                            if m.queued
                                && m.control().is_some_and(|c| c.approach == q.approach) =>
                        {
                            if now.saturating_sub(m.line_at) > STRANDED
                                && !*scene.get_or_insert_with(|| self.scene_held_lately(j))
                            {
                                let head = q
                                    .waiting
                                    .first()
                                    .filter(|h| *h != w)
                                    .and_then(|h| self.traffic.mover(*h))
                                    .map(|h| format!("; first {}: {}", h.id, h.why))
                                    .unwrap_or_default();
                                v.push(format!(
                                    "{w} has waited at JCT-{j:04} since {} ({}{head})",
                                    m.line_at, m.why
                                ));
                            }
                        }
                        _ => v.push(format!(
                            "{w} is in a queue at JCT-{j:04} but not waiting there"
                        )),
                    }
                }
            }
        }
        for l in &self.traffic.lights {
            if l.pending {
                continue;
            }
            // Resting on green: nobody may be waiting at red.
            let jt = self.traffic.at(l.junction);
            for a in &l.order {
                let waiting = jt.map(|t| t.queue(*a).len()).unwrap_or(0);
                if waiting > 0 && (l.state != LightState::Green || l.current() != *a) {
                    v.push(format!(
                        "{waiting} waiting at red at {} and the lights will not change",
                        l.junction
                    ));
                }
            }
        }
        for m in &self.traffic.movers {
            if m.queued {
                let Some(c) = m.control() else {
                    v.push(format!("{} is queued past its last junction", m.id));
                    continue;
                };
                let n = self
                    .traffic
                    .at(c.junction)
                    .map(|t| t.queue(c.approach).iter().filter(|w| **w == m.id).count())
                    .unwrap_or(0);
                if n != 1 {
                    v.push(format!(
                        "{} is queued but in {n} queues at {}",
                        m.id, c.junction
                    ));
                }
            }
            let alive = match m.id {
                MoverId::Car(c) => match self.transport.vehicles[c.index()].state {
                    VehicleState::Driven(r) => {
                        matches!(self.resident(r).state, ResState::Driving(_))
                    }
                    // Seized and still where it stopped, waiting for the
                    // recovery truck.
                    VehicleState::Held(case) => self.car_held_by(c, case),
                    _ => false,
                },
                MoverId::Bus(b) => self
                    .bus
                    .run_of_bus(b)
                    .is_some_and(|r| r.phase == RunPhase::Driving && r.leg.is_some()),
                MoverId::Service(u) => self.emergency.responders.get(u.index()).is_some_and(|r| {
                    matches!(
                        r.phase,
                        crate::emergency::Stage::Driving | crate::emergency::Stage::OnScene
                    ) && r.leg.is_some()
                }),
            };
            if !alive {
                v.push(format!("{} is in traffic but not on the road", m.id));
            }
        }
        v
    }
}

/// Each queued vehicle's place in its queue (see `World::queue_ahead`):
/// for each (junction, approach) asked about, the length of the vehicles
/// ahead of each one in it, and the whole queue's length.
#[derive(Default)]
pub(crate) struct QueueAhead {
    queues: std::cell::RefCell<BTreeMap<(JunctionId, ApproachId), QueuePlaces>>,
}

/// One queue's places: the length ahead of each vehicle, and the whole.
type QueuePlaces = (BTreeMap<MoverId, i64>, i64);
