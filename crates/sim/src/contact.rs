//! Physical contact between vehicles and people or dogs (SYS-27 COL-01 G1,
//! COL-02 incident contract; T-31 G1). Records in
//! `ec_sim_logistics::contact`; bodies in `crate::bodies`.
//!
//! - **Who is checked.** Anyone whose body is in the road: crossing it
//!   (from the kerb to the far kerb, a dog on a lead with its person), or out
//!   of place there in a scripted fault. In a watched area, everyone.
//! - **Against what.** The vehicles whose route passes where they are
//!   (worked out when they step off, and again when a vehicle sets off or
//!   the roads change); in a watched area, every vehicle.
//! - **How.** Every tick from the last check, in sub-steps short enough that
//!   neither body moves more than `SUB_MM` between them, the vehicle's box
//!   against the body's disc (swept: a car doing 30 mph moves 13 m a tick
//!   and still cannot pass through someone unseen). Bodies on different
//!   levels never touch, wherever they are on the map.
//! - **Drivers brake.** A driver who sees someone step into the road ahead
//!   brakes after a second's reaction: firmly enough to stop short if there
//!   is room, as hard as the car can (6.5 m/s²) if not, and waits until the
//!   road is clear. People crossing by the rules never need this: the rules
//!   keep vehicles away from them (Sections 9 and 10).
//! - **Incidents.** One incident for the first touch and any that follow
//!   between the same two within `ASSOC_TICKS`. Harmless contact (at most
//!   `HARMLESS_MM_S`) leaves people unhurt. Injury, response and police are
//!   G2: the incident records what they will need.
//!
//! Positions in a check depend only on the state between events, so the
//! result does not depend on how a run is split up, or on saves.

use crate::bodies::*;
use crate::model::*;
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::{PosMm, Tick};

/// No body moves further than this between sub-steps.
pub const SUB_MM: i64 = 250;
pub const MAX_SUBSTEPS: i64 = 128;
/// Contact at or below this relative speed is harmless (about 4.5 mph).
pub const HARMLESS_MM_S: i64 = 2_000;
/// Touches between the same vehicle and body this close together are one
/// incident.
pub const ASSOC_TICKS: Tick = 10;
/// Drivers react after this long, then brake.
pub const REACT_TICKS: Tick = 1;
/// Hardest braking (6.5 m/s²) and a firm stop (3.5 m/s²), mm per tick².
pub const DECEL_MAX: i64 = 6_500;
pub const DECEL_FIRM: i64 = 3_500;
/// Stopping short leaves this much room.
pub const SHORT_MM: i64 = 1_000;
/// A vehicle within this of where someone is in the road can reach them.
pub(crate) const REACH_MM: i64 = 30_000;
/// Roads this short next to a crossing count as part of it.
const SHORT_EDGE_MM: i64 = 15_000;

impl World {
    pub fn body_len(&self, id: MoverId) -> i64 {
        match id {
            MoverId::Car(_) => CAR_LEN_MM,
            MoverId::Bus(_) => BUS_LEN_MM,
            MoverId::Service(u) => self.responder_dims(u).0,
        }
    }

    pub fn body_half_width(&self, id: MoverId) -> i64 {
        match id {
            MoverId::Car(_) => CAR_W_MM / 2,
            MoverId::Bus(_) => BUS_W_MM / 2,
            MoverId::Service(u) => self.responder_dims(u).1 / 2,
        }
    }

    /// Body length and width of responder `u` (mm).
    pub fn responder_dims(&self, u: ResponderId) -> (i64, i64) {
        let s = self.emergency.responders[u.index()].service;
        crate::responders::responder_size(s)
    }
}

/// How to find a body's position at any tick of a check.
enum Track {
    /// Walking: their walk laid out on the ground, `back` behind them.
    Walk {
        rid: ResidentId,
        knots: Vec<(i64, PosMm)>,
        back: i64,
    },
    /// A scripted fault (index into the list).
    Fault(usize),
    /// Standing still (at a place).
    Still(PosMm),
    /// Nowhere to check (in a vehicle, gone).
    None,
}

/// First touch in one tick between a vehicle and a body.
#[derive(Clone)]
struct Hit {
    t: Tick,
    milli: u32,
    actor: Actor,
    mover: MoverId,
    pos: PosMm,
    rel: i64,
    speed: i64,
    sampled: bool,
}

impl Hit {
    fn clone_hit(&self) -> Hit {
        self.clone()
    }
}

/// What a check found.
#[derive(Default)]
struct Found {
    hits: Vec<Hit>,
    pair_ticks: u64,
    substeps: u64,
    layer_apart: u64,
    /// Where on the ground each vehicle's front is at a distance along its
    /// route, worked out once a check (a queued or held vehicle is near
    /// many bodies and stands still).
    lanes: std::collections::BTreeMap<(MoverId, i64), PosMm>,
}

impl World {
    // ------------------------------------------------------- bodies

    pub fn actor_radius(&self, a: Actor) -> i64 {
        match a {
            Actor::Resident(r) => {
                if is_adult(self.resident(r).age) {
                    ADULT_R_MM
                } else {
                    CHILD_R_MM
                }
            }
            Actor::Dog(_) => DOG_R_MM,
        }
    }

    pub fn actor_name(&self, a: Actor) -> String {
        match a {
            Actor::Resident(r) => self.resident(r).name.clone(),
            Actor::Dog(d) => format!("{} the dog", self.dogs[d.index()].name),
        }
    }

    pub(crate) fn fault_of(&self, a: Actor, t: Tick) -> Option<usize> {
        self.contact
            .faults
            .iter()
            .position(|f| f.actor == a && t >= f.start && t <= f.end())
    }

    fn track(&self, a: Actor, t: Tick) -> Track {
        if let Some(i) = self.fault_of(a, t) {
            return Track::Fault(i);
        }
        let (rid, back) = match a {
            Actor::Resident(r) => (r, 0),
            Actor::Dog(d) => {
                if self.dog_away(d) {
                    return match self.dog_care_pos_at(d, t) {
                        Some(p) => Track::Still(p),
                        None => Track::None,
                    };
                }
                let dog = &self.dogs[d.index()];
                if dog.gone {
                    return Track::None;
                }
                match dog.with {
                    Some(r) => (r, LEAD_MM),
                    None => {
                        let home = self.households[dog.household.index()].home;
                        return Track::Still(self.graph.node(self.place(home).node).pos);
                    }
                }
            }
        };
        match &self.resident(rid).state {
            ResState::Walking(trip) => Track::Walk {
                rid,
                knots: self.walker_plan(rid, &trip.route).knots,
                back,
            },
            ResState::At(p) => Track::Still(self.graph.node(self.place(*p).node).pos),
            _ => Track::None,
        }
    }

    fn track_at(&self, tr: &Track, t: Tick) -> Option<PosMm> {
        match tr {
            Track::Walk { rid, knots, back } => {
                let d = self.walk_mm_at(*rid, t)? - back;
                Some(knot_at(knots, d))
            }
            Track::Fault(i) => self.contact.faults[*i].pos_at(t),
            Track::Still(p) => Some(*p),
            Track::None => None,
        }
    }

    /// Where a person or dog's body is at `t` (display and checks).
    pub fn actor_body_at(&self, a: Actor, t: Tick) -> Option<PosMm> {
        let tr = self.track(a, t);
        self.track_at(&tr, t)
    }

    /// "In the road: stepped into the road without looking (since 04:00:29)"
    /// while `a` is out in the road on a fault now.
    pub fn in_road_line(&self, a: Actor) -> Option<String> {
        let f = &self.contact.faults[self.fault_of(a, self.tick)?];
        Some(format!(
            "In the road: {} (since {})",
            f.kind.label(),
            ec_sim_core::time::fmt_tick(f.start)
        ))
    }

    /// Is `a` out in the road on a fault (stepped out, got loose) at `t`?
    pub fn in_road_now(&self, a: Actor, t: Tick) -> bool {
        self.fault_of(a, t).is_some()
    }

    /// A vehicle's box at `t`: front, rear (and whether it is on a road
    /// rather than its driveway).
    pub fn vehicle_body_at(&self, id: MoverId, t: Tick) -> Option<(PosMm, PosMm, bool)> {
        let (route, _) = self.mover_route_ref(id)?;
        let d = self.mover_mm_at(id, t)?;
        Some((
            self.lane_pos(route, d),
            self.lane_pos(route, d - self.body_len(id)),
            self.on_street(route, d),
        ))
    }

    // ------------------------------------------------------- exposure

    /// The nodes from which a vehicle can reach someone in the road at `n`.
    pub(crate) fn reach_nodes(&self, n: NodeId) -> Vec<NodeId> {
        let mut v = vec![n];
        for e in &self.graph.adjacency[n.index()] {
            let ed = self.graph.edge(*e);
            if !ed.removed
                && ed.kind == crate::geo::EdgeKind::Street
                && ed.length_mm < SHORT_EDGE_MM
            {
                v.push(ed.other(n));
            }
        }
        v
    }

    /// Where vehicle `id` reaches `nodes`, if its route still passes them.
    fn near_entry(
        &self,
        id: MoverId,
        nodes: &[NodeId],
        at: Tick,
        qa: &crate::traffic::QueueAhead,
    ) -> Option<Near> {
        let (route, _) = self.mover_route_ref(id)?;
        // Most vehicles never pass these nodes: leave them out before
        // working out where they are (a queued vehicle's place is found by
        // walking its queue). The same answer, sooner: someone stepping
        // off a kerb in the 10k town asked it of every vehicle (T-15).
        if !route.nodes.iter().any(|n| nodes.contains(n)) {
            return None;
        }
        let front = self.mover_mm_at_in(id, at, qa)?;
        let from = front - self.body_len(id) - REACH_MM;
        let mut cum = 0;
        for (i, n) in route.nodes.iter().enumerate() {
            if cum >= from && nodes.contains(n) {
                return Some(Near {
                    mover: id,
                    at_mm: cum,
                });
            }
            if let Some(e) = route.edges.get(i) {
                cum += self.graph.edge(*e).length_mm;
            }
        }
        None
    }

    pub(crate) fn near_all(&self, node: NodeId, from: Tick, until: Tick) -> Vec<Near> {
        let nodes = self.reach_nodes(node);
        let qa = self.queue_ahead();
        self.traffic
            .movers
            .iter()
            .filter(|m| m.start + m.waited <= until)
            .filter_map(|m| self.near_entry(m.id, &nodes, from, &qa))
            .collect()
    }

    fn expose(&mut self, actor: Actor, node: NodeId, from: Tick, until: Tick) {
        let near = self.near_all(node, from, until);
        self.contact.exposures.retain(|e| e.actor != actor);
        self.contact.exposures.push(Exposure {
            actor,
            node,
            from,
            until,
            near,
        });
    }

    /// `rid` has just stepped off the kerb: they (and a dog with them) are
    /// in the road until they are over.
    pub(crate) fn stepped_on(&mut self, rid: ResidentId) {
        self.contact.stats.exposures += 1;
        self.expose_walker(rid);
        // Drivers who see them step off brake if they would otherwise reach
        // them (Section 70). Crossing by the rules this is seldom needed;
        // when the rules leave a gap (a vehicle that joined a junction's
        // traffic the same second they looked), it is what a driver does.
        let mut actors = vec![Actor::Resident(rid)];
        if let Some(d) = self.dog_with(rid) {
            actors.push(Actor::Dog(d));
        }
        let now = self.tick;
        for a in actors {
            let Some(until) = self
                .contact
                .exposures
                .iter()
                .find(|e| e.actor == a)
                .map(|e| e.until)
            else {
                continue;
            };
            self.drivers_see_at(a, now, until);
        }
    }

    fn expose_walker(&mut self, rid: ResidentId) {
        let now = self.tick;
        let Some(w) = self.walkers.walker(rid) else {
            return;
        };
        if w.held || w.next == 0 {
            return;
        }
        let k = &w.kerbs[w.next as usize - 1];
        if w.mm_at(now) > k.off_mm {
            return;
        }
        let (node, until) = (k.node, w.time_to(k.off_mm) + 1);
        let lag = (LEAD_MM + w.speed - 1) / w.speed;
        self.expose(Actor::Resident(rid), node, now, until);
        if let Some(d) = self.dog_with(rid) {
            self.expose(Actor::Dog(d), node, now, until + lag as Tick);
        }
    }

    /// `rid`'s walk was laid out again (or ended): their exposure follows.
    pub(crate) fn contact_walker_changed(&mut self, rid: ResidentId) {
        if self.contact.exposures.is_empty() {
            return;
        }
        let dog = self.dog_with(rid);
        self.contact.exposures.retain(|e| {
            e.actor != Actor::Resident(rid) && dog.is_none_or(|d| e.actor != Actor::Dog(d))
        });
        self.expose_walker(rid);
    }

    /// Vehicle `id` set off (or its route changed): which exposures it can
    /// reach.
    pub(crate) fn contact_mover_moved(&mut self, id: MoverId) {
        if self.contact.exposures.is_empty() {
            return;
        }
        let now = self.tick;
        for i in 0..self.contact.exposures.len() {
            let e = &self.contact.exposures[i];
            let nodes = self.reach_nodes(e.node);
            let entry = self.near_entry(id, &nodes, now, &self.queue_ahead());
            let e = &mut self.contact.exposures[i];
            e.near.retain(|n| n.mover != id);
            if let Some(n) = entry {
                let at = e.near.partition_point(|x| x.mover < id);
                e.near.insert(at, n);
            }
        }
    }

    /// The roads changed: every exposure finds its vehicles again.
    pub(crate) fn contact_network_changed(&mut self) {
        let now = self.tick;
        for i in 0..self.contact.exposures.len() {
            let (node, until) = (
                self.contact.exposures[i].node,
                self.contact.exposures[i].until,
            );
            self.contact.exposures[i].near = self.near_all(node, now, until);
        }
    }

    // ------------------------------------------------------- the check

    /// Check every tick from the last check up to (not including) `to`.
    /// Called before each tick's events and at the end of a run.
    pub(crate) fn contact_sweep(&mut self, to: Tick) {
        if !self.walkers.tracking {
            return;
        }
        let from = self.contact.swept_to;
        if to <= from {
            return;
        }
        self.contact.swept_to = to;
        let c = &mut self.contact;
        if c.exposures.is_empty() && c.watch.is_empty() {
            return;
        }
        // Pairs: (actor, vehicle, from, to, where on its route).
        let mut pairs: Vec<(Actor, MoverId, Tick, Tick, Option<i64>)> = Vec::new();
        for e in &self.contact.exposures {
            let (a, b) = (from.max(e.from), to.min(e.until + 1));
            if a >= b {
                continue;
            }
            for n in &e.near {
                pairs.push((e.actor, n.mover, a, b, Some(n.at_mm)));
            }
        }
        if !self.contact.watch.is_empty() {
            pairs.extend(self.watched_pairs(from, to));
        }
        pairs.sort_by_key(|p| (p.0, p.1, p.2));
        let mut merged: Vec<(Actor, MoverId, Tick, Tick, Option<i64>)> = Vec::new();
        for p in pairs {
            match merged.last_mut() {
                Some(m) if m.0 == p.0 && m.1 == p.1 => {
                    m.2 = m.2.min(p.2);
                    m.3 = m.3.max(p.3);
                    if p.4.is_none() {
                        m.4 = None;
                    }
                }
                _ => merged.push(p),
            }
        }
        let mut found = Found::default();
        // Nothing moves while the pairs are checked: where queued vehicles
        // stand is worked out once.
        let qa = self.queue_ahead();
        // Each body's track is laid out once, however many vehicles are
        // near it.
        let mut tracks: std::collections::BTreeMap<(Actor, Tick), Track> = Default::default();
        for (actor, mover, a, b, at) in merged {
            let tr = tracks
                .entry((actor, a))
                .or_insert_with(|| self.track(actor, a));
            self.check_pair(actor, mover, a, b, at, tr, &qa, &mut found);
        }
        let s = &mut self.contact.stats;
        s.pair_ticks += found.pair_ticks;
        s.substeps += found.substeps;
        s.layer_apart += found.layer_apart;
        found.hits.sort_by_key(|h| (h.t, h.milli, h.actor, h.mover));
        let mut changed_at: Option<Tick> = None;
        for h in found.hits {
            if changed_at.is_some_and(|t| h.t > t) {
                // An impact earlier in this check stopped people and
                // vehicles: look again from the tick after it.
                break;
            }
            if self.record_hit(h.clone_hit()) {
                changed_at = Some(h.t);
            }
        }
        if let Some(t) = changed_at {
            if t + 1 < to {
                self.contact.swept_to = t + 1;
                self.contact_sweep(to);
                return;
            }
        }
        // Someone out of the road before `to` has been checked all the way:
        // forget them now, so what is kept does not depend on how the run
        // was split up.
        self.contact.exposures.retain(|e| e.until >= to);
    }

    /// Every body and vehicle in a watched area.
    fn watched_pairs(
        &self,
        from: Tick,
        to: Tick,
    ) -> Vec<(Actor, MoverId, Tick, Tick, Option<i64>)> {
        let inside = |p: PosMm| {
            self.contact.watch.iter().any(|w| {
                let (dx, dy) = ((p.x - w.centre.x) as i128, (p.y - w.centre.y) as i128);
                let r = (w.radius_mm + REACH_MM) as i128;
                dx * dx + dy * dy <= r * r
            })
        };
        // Anywhere in the area at any tick of the stretch (the margin covers
        // the ground between ticks), not just at its ends: a car can pass
        // right through the area between two events.
        let movers: Vec<MoverId> = self
            .traffic
            .movers
            .iter()
            .map(|m| m.id)
            .filter(|id| {
                (from..=to).any(|t| {
                    self.vehicle_body_at(*id, t)
                        .is_some_and(|(f, r, _)| inside(f) || inside(r))
                })
            })
            .collect();
        if movers.is_empty() {
            return vec![];
        }
        let mut actors: Vec<Actor> = self
            .residents
            .iter()
            .filter(|r| matches!(r.state, ResState::Walking(_)))
            .map(|r| Actor::Resident(r.id))
            .collect();
        actors.extend(
            self.dogs
                .iter()
                .filter(|d| !d.gone && d.with.is_some())
                .map(|d| Actor::Dog(d.id)),
        );
        actors.extend(self.contact.faults.iter().map(|f| f.actor));
        actors.sort();
        actors.dedup();
        let mut out = Vec::new();
        for a in actors {
            let near = (from..=to).any(|t| self.actor_body_at(a, t).is_some_and(inside));
            if !near {
                continue;
            }
            for m in &movers {
                out.push((a, *m, from, to, None));
            }
        }
        out
    }

    /// Sweep one vehicle against one body over ticks `a..b`.
    #[allow(clippy::too_many_arguments)]
    fn check_pair(
        &self,
        actor: Actor,
        id: MoverId,
        a: Tick,
        b: Tick,
        at_mm: Option<i64>,
        tr: &Track,
        qa: &crate::traffic::QueueAhead,
        found: &mut Found,
    ) {
        let Some((route, _)) = self.mover_route_ref(id) else {
            return;
        };
        let (len, hw, r) = (
            self.body_len(id),
            self.body_half_width(id),
            self.actor_radius(actor),
        );
        for t in a..b {
            // Still waiting to get onto its route: nothing on the road.
            if !self.mover_on_road_in(id, t + 1, qa) {
                continue;
            }
            let (Some(d0), Some(d1)) = (
                self.mover_mm_at_in(id, t, qa),
                self.mover_mm_at_in(id, t + 1, qa),
            ) else {
                return;
            };
            if let Some(at) = at_mm {
                if d1.max(d0) < at - REACH_MM || d0.min(d1) - len > at + REACH_MM {
                    continue;
                }
            }
            // A fault may start or end inside the check.
            let tr_t = match (&tr, self.fault_of(actor, t)) {
                (Track::Fault(_), Some(i)) => Track::Fault(i),
                (_, Some(i)) => Track::Fault(i),
                (Track::Fault(_), None) => self.track(actor, t),
                _ => Track::None,
            };
            let tr_now = if matches!(tr_t, Track::None) {
                tr
            } else {
                &tr_t
            };
            // A vehicle standing still all tick, and someone on their way
            // across or getting up from the road: they pick their way
            // between queued cars, which stand nose to tail here with no
            // gaps, so no contact (Section 70: 300,000 such in a fortnight
            // at a busy junction's queue, and a casualty "hit" by the car
            // that had stopped beside them each time they got up). Someone
            // out in the road on a fault who walks into its side still is
            // one, harmless (T-31 G1).
            if d0 == d1 && !matches!(tr_now, Track::Fault(_)) {
                continue;
            }
            let (Some(p0), Some(p1)) = (self.track_at(tr_now, t), self.track_at(tr_now, t + 1))
            else {
                continue;
            };
            let f0 = *found
                .lanes
                .entry((id, d0))
                .or_insert_with(|| self.lane_pos(route, d0));
            let f1 = *found
                .lanes
                .entry((id, d1))
                .or_insert_with(|| self.lane_pos(route, d1));
            // Far apart on the map all tick: nothing to check.
            let reach = f0.dist_mm(f1) + p0.dist_mm(p1) + len + 2 * r + 2 * hw;
            let gap = |p: PosMm, q: PosMm| {
                let (dx, dy) = ((p.x - q.x) as i128, (p.y - q.y) as i128);
                ec_sim_core::isqrt((dx * dx + dy * dy) as u128) as i64
            };
            if gap(f0, p0) > reach && gap(f1, p1) > reach {
                continue;
            }
            found.pair_ticks += 1;
            let moved = (d1 - d0).abs() + p0.dist_mm(p1);
            let n = (moved / SUB_MM + 1).clamp(1, MAX_SUBSTEPS);
            let mut apart_seen = false;
            for k in 0..n {
                found.substeps += 1;
                let d = d0 + (d1 - d0) * k / n;
                if !self.on_street(route, d) {
                    continue;
                }
                let front = self.lane_pos(route, d);
                let rear = self.lane_pos(route, d - len);
                let p = p0.lerp(p1, k, n);
                if !touches(front, rear, hw, p, r) {
                    continue;
                }
                let mid = front.lerp(rear, 1, 2);
                if !same_level(mid, p) {
                    if !apart_seen {
                        found.layer_apart += 1;
                        apart_seen = true;
                    }
                    continue;
                }
                let (vx, vy) = (f1.x - f0.x, f1.y - f0.y);
                let (ax, ay) = (p1.x - p0.x, p1.y - p0.y);
                let rel = norm(vx - ax, vy - ay);
                // Would a check once a tick (no sweep) have seen it? Only
                // the sample at the tick itself.
                let sample = |d: i64, p: PosMm| {
                    let fr = self.lane_pos(route, d);
                    let re = self.lane_pos(route, d - len);
                    self.on_street(route, d)
                        && touches(fr, re, hw, p, r)
                        && same_level(fr.lerp(re, 1, 2), p)
                };
                let sampled = sample(d0, p0) || sample(d1, p1);
                found.hits.push(Hit {
                    t,
                    milli: (k * 1000 / n) as u32,
                    actor,
                    mover: id,
                    pos: p,
                    rel,
                    speed: norm(vx, vy),
                    sampled,
                });
                break;
            }
        }
    }

    /// Record a touch; true if it was a new impact that hurt someone (and
    /// so changed where people and vehicles are from then on).
    fn record_hit(&mut self, h: Hit) -> bool {
        // At most one incident of a pair is open at a time (a new one starts
        // only when none is), so only the pair's latest can be: found by
        // index rather than by searching every incident since the world
        // began, which a busy town did hundreds of times a second (T-15).
        let index = self.incident_of_pair.get_or_insert_with(|| {
            let mut m = std::collections::BTreeMap::new();
            for (i, x) in self.contact.incidents.iter().enumerate() {
                m.insert((x.vehicle, x.actor), i);
            }
            m
        });
        let open = index
            .get(&(h.mover, h.actor))
            .copied()
            .filter(|&i| self.contact.incidents[i].last + ASSOC_TICKS >= h.t);
        if let Some(i) = open {
            let inc = &mut self.contact.incidents[i];
            if h.t > inc.last + 1 {
                inc.contacts += 1;
            }
            inc.last = inc.last.max(h.t);
            inc.sampled |= h.sampled;
            return false;
        }
        let id = IncidentId(self.contact.incidents.len() as u32);
        let (place, cause) = self.describe_contact(h.actor, h.mover, h.t);
        // A vehicle standing still hurts nobody: they walked into it, or a
        // track jump moved them against it (Section 70: someone getting up
        // after treatment, "hit" again by the stopped car each time).
        let harmless = h.rel <= HARMLESS_MM_S || h.speed == 0;
        let inc = Incident {
            id,
            at: h.t,
            at_milli: h.milli,
            vehicle: h.mover,
            actor: h.actor,
            pos: h.pos,
            rel_mm_s: h.rel,
            vehicle_mm_s: h.speed,
            harmless,
            contacts: 1,
            last: h.t,
            sampled: h.sampled,
            place,
            cause,
        };
        let line = incident_line(self, &inc);
        if let Some(index) = self.incident_of_pair.as_mut() {
            index.insert((inc.vehicle, inc.actor), self.contact.incidents.len());
        }
        self.contact.incidents.push(inc);
        self.log(line);
        // Did it follow from going through a control (Section 17)?
        self.controls_impact(id);
        if self.emergency.harm && !harmless {
            self.on_impact(id);
            return true;
        }
        false
    }

    /// Where the contact happened and what the body was doing there.
    fn describe_contact(&self, a: Actor, id: MoverId, t: Tick) -> (String, String) {
        let road = self
            .mover_route_ref(id)
            .and_then(|(route, _)| {
                let d = self.mover_mm_at(id, t)?;
                let mut cum = 0;
                for e in &route.edges {
                    let l = self.graph.edge(*e).length_mm;
                    if d < cum + l {
                        let ed = self.graph.edge(*e);
                        return Some(match ed.road {
                            Some(r) => self.roads[r.index()].name.clone(),
                            None => ed.label.clone(),
                        });
                    }
                    cum += l;
                }
                None
            })
            .unwrap_or_else(|| "the road".into());
        if let Some(i) = self.fault_of(a, t) {
            let f = &self.contact.faults[i];
            return (road, f.kind.label().to_string());
        }
        let rid = match a {
            Actor::Resident(r) => Some(r),
            Actor::Dog(d) => self.dogs[d.index()].with,
        };
        let on_kerb = rid.and_then(|r| {
            let w = self.walkers.walker(r)?;
            let k = w.kerbs.get((w.next as usize).checked_sub(1)?)?;
            Some(k.clone())
        });
        match on_kerb {
            Some(k) => match k.junction {
                Some(j) => {
                    let kinds: Vec<&str> = k
                        .legs
                        .iter()
                        .map(|l| {
                            crate::crossings::crossing_word(
                                self.junctions
                                    .crossing_on(*l)
                                    .map(|c| c.kind)
                                    .unwrap_or(crate::geo::CrossingKind::Unmarked),
                            )
                        })
                        .collect();
                    (
                        format!("{road}, at {j}"),
                        format!("crossing ({})", kinds.join(", ")),
                    )
                }
                None => (road, "crossing between junctions".into()),
            },
            None => {
                let down = rid
                    .and_then(|r| self.walkers.walker(r))
                    .is_some_and(|w| w.down_mm.is_some());
                // Never by what is watched: the record is the same
                // whoever looks (COL-05).
                let what = if down {
                    "down in the road"
                } else {
                    "in the road, not crossing"
                };
                (road, what.into())
            }
        }
    }

    // ------------------------------------------------------- faults

    /// Test and fixture hook (T-31): `who`, at their door, goes out into
    /// the road in front of it at `speed` mm per tick, to `into_mm` from the
    /// centre line (positive: their own side; `LANE_MM` is the middle of
    /// the near lane), stays `dwell` ticks and comes back. Drivers who see
    /// them brake.
    #[doc(hidden)]
    pub fn fault_into_road(
        &mut self,
        who: Actor,
        into_mm: i64,
        speed: i64,
        dwell: Tick,
    ) -> Result<(), String> {
        let home = match who {
            Actor::Resident(r) => match self.resident(r).state {
                ResState::At(p) => p,
                _ => return Err("not at a place".into()),
            },
            Actor::Dog(d) => {
                let dog = &self.dogs[d.index()];
                if dog.with.is_some() || dog.gone {
                    return Err("the dog is not at home".into());
                }
                self.households[dog.household.index()].home
            }
        };
        let door = self.place(home).node;
        let kp = crate::transport::kerb_path(&self.graph, door).ok_or("no road")?;
        let j = *kp.nodes.last().unwrap();
        let jp = self.graph.node(j).pos;
        let street = self.graph.adjacency[j.index()]
            .iter()
            .copied()
            .find(|e| {
                let ed = self.graph.edge(*e);
                !ed.removed && ed.kind == crate::geo::EdgeKind::Street
            })
            .ok_or("no street at the door")?;
        let o = self.graph.node(self.graph.edge(street).other(j)).pos;
        let u = crate::geo::unit(o.x - jp.x, o.y - jp.y);
        let dp = self.graph.node(door).pos;
        let mut n = left_of(u);
        if cross(u, (dp.x - jp.x, dp.y - jp.y)) < 0 {
            n = (-n.0, -n.1);
        }
        let at = |off: i64| PosMm::new(jp.x + n.0 * off / 1000, jp.y + n.1 * off / 1000, jp.z);
        let kind = match who {
            Actor::Resident(_) => FaultKind::StepOut,
            Actor::Dog(_) => FaultKind::DogLoose,
        };
        let f = Fault {
            actor: who,
            kind,
            start: self.tick,
            speed,
            path: vec![dp, at(PAVE_MM), at(into_mm)],
            dwell,
            node: j,
            hold: None,
        };
        let end = f.end();
        self.walk_tracking_on();
        self.contact.faults.push(f.clone());
        self.contact.stats.exposures += 1;
        self.expose(who, j, self.tick, end);
        let line = format!(
            "{} {} outside {}",
            self.actor_name(who),
            kind.label(),
            self.place(home).name
        );
        self.log(line);
        self.drivers_see(&f);
        Ok(())
    }

    /// Test and fixture hook: check every body near `centre`, not only
    /// those in the road (a watched area).
    #[doc(hidden)]
    pub fn watch_area(&mut self, centre: PosMm, radius_mm: i64) {
        self.walk_tracking_on();
        self.contact.watch.push(Watch { centre, radius_mm });
    }

    /// `a`, out in the road on a fault at `t`, stops there (hit, or with
    /// someone who was) until `fault_up`. False if not on a fault.
    pub(crate) fn fault_down(&mut self, a: Actor, t: Tick) -> bool {
        let Some(i) = self.fault_of(a, t) else {
            return false;
        };
        let f = &mut self.contact.faults[i];
        if f.hold.is_none() {
            f.hold = Some((t, crate::emergency::HOLD));
        }
        self.contact.exposures.retain(|e| e.actor != a);
        true
    }

    /// `a` gets up and goes back to their door the way they came.
    pub(crate) fn fault_up(&mut self, a: Actor) {
        let now = self.tick;
        let mut back = None;
        for f in &mut self.contact.faults {
            if f.actor != a {
                continue;
            }
            if let Some((x, u)) = f.hold {
                if u > now {
                    f.hold = Some((x, now.max(x)));
                    back = Some((f.node, f.end()));
                }
            }
        }
        if let Some((node, end)) = back {
            self.expose(a, node, now, end);
        }
    }

    /// Drivers heading for someone who has just gone into the road brake.
    fn drivers_see(&mut self, f: &Fault) {
        // When they leave the pavement (the driver sees them then).
        let to_kerb = f.path[0].dist_mm(f.path[1]);
        let seen = f.start + ((to_kerb + f.speed - 1) / f.speed.max(1)) as Tick;
        self.drivers_see_at(f.actor, seen, f.end());
    }

    /// `members` (walking together) have just stepped off the kerb into
    /// `road` without looking (Section 70; drivers who see them have braked
    /// as they stepped on): the lapse is recorded.
    pub(crate) fn stepped_out(&mut self, members: &[ResidentId], road: String) {
        let mut bodies = 0;
        for m in members {
            bodies += 1 + self.dog_with(*m).is_some() as u64;
        }
        let names: Vec<String> = members
            .iter()
            .map(|m| self.resident(*m).name.clone())
            .collect();
        for m in members {
            self.residents[m.index()].last_note =
                format!("stepped out into {road} without looking");
        }
        self.log(format!(
            "{} stepped out into {road} without looking",
            names.join(" and ")
        ));
        self.note_lapse(members.to_vec(), bodies, road);
    }

    /// Drivers near `actor`, in the road from `seen` until `end`, see them
    /// and brake if they can (after `REACT_TICKS`).
    fn drivers_see_at(&mut self, actor: Actor, seen: Tick, end: Tick) {
        let ids: Vec<MoverId> = self
            .contact
            .exposures
            .iter()
            .find(|e| e.actor == actor)
            .map(|e| e.near.iter().map(|n| n.mover).collect())
            .unwrap_or_default();
        for id in ids {
            let Some(m) = self.traffic.mover(id).cloned() else {
                continue;
            };
            if m.queued || m.brake.is_some() || !self.looking(id) {
                continue;
            }
            let Some((tc, dc)) = self.first_touch(actor, id, self.tick, end + 1) else {
                continue;
            };
            let at = (seen + REACT_TICKS).max(self.tick + 1);
            let v = m.speed;
            let db = m.mm_at(at);
            let room = dc - db - SHORT_MM;
            // Less grip on a wet, snowy or icy road (SYS-13 part 5).
            let (max, firm) = self.decels_at(id, db);
            let decel = if room > 0 && v * v / (2 * room) <= max {
                (v * v / (2 * room) + 1).max(firm)
            } else {
                max
            };
            let stop_mm = db + v * v / (2 * decel);
            if stop_mm > m.cap_mm() || tc < at {
                // A stop line comes first, or it is on them before the
                // driver can react: no braking to model.
                continue;
            }
            let stopped = at + (v / decel) as Tick + 1;
            let until = end.max(stopped) + 2;
            self.brake_now(
                id,
                Brake {
                    at,
                    from_mm: db,
                    decel,
                    stop_mm,
                    until,
                },
            );
            self.contact.stats.brakes += 1;
            if self.first_touch(actor, id, self.tick, end + 1).is_none() {
                self.contact.stats.stopped_short += 1;
            }
        }
    }

    /// Ahead of time: the first tick vehicle `id` would touch `actor`
    /// between `a` and `b` as things stand, and its front's distance then.
    fn first_touch(&self, actor: Actor, id: MoverId, a: Tick, b: Tick) -> Option<(Tick, i64)> {
        let mut f = Found::default();
        let tr = self.track(actor, a);
        self.check_pair(actor, id, a, b, None, &tr, &self.queue_ahead(), &mut f);
        let h = f.hits.into_iter().min_by_key(|h| (h.t, h.milli))?;
        let d0 = self.mover_mm_at(id, h.t)?;
        let d1 = self.mover_mm_at(id, h.t + 1)?;
        Some((h.t, d0 + (d1 - d0) * h.milli as i64 / 1000))
    }

    /// Start braking: its next stop line and its end are scheduled again
    /// once it moves off.
    fn brake_now(&mut self, id: MoverId, b: Brake) {
        let until = b.until;
        let past_all = self
            .traffic
            .mover(id)
            .is_some_and(|m| m.control().is_none());
        if past_all {
            self.cancel_motion_done(id);
        }
        for jt in &mut self.traffic.junctions {
            jt.coming.retain(|c| c.who != id);
        }
        let m = self.traffic.mover_mut(id).unwrap();
        m.brake = Some(b);
        m.why = "braking for someone in the road".into();
        self.traffic_step_at(id, until);
    }

    /// The road is clear: move off from where it stopped.
    pub(crate) fn release_brake(&mut self, id: MoverId) {
        let now = self.tick;
        let m = self.traffic.mover_mut(id).unwrap();
        let pos = m.mm_at(now);
        m.brake = None;
        let ticks = (pos + m.speed - 1) / m.speed;
        let waited = now as i64 - m.start as i64 - ticks;
        m.waited = waited.max(m.waited as i64) as Tick;
        m.lag_mm = (now as i64 - m.start as i64 - m.waited as i64) * m.speed - pos;
        m.why.clear();
        self.mover_go_on(id);
        self.update_estimate(id);
    }

    /// A driver about to move off waits while anyone in the road would be
    /// in its way (it was stopped for someone else, or stood still while
    /// they came out beside it).
    pub(crate) fn hold_for_anyone_ahead(&mut self, id: MoverId) {
        let now = self.tick;
        let mut until = None;
        for f in &self.contact.faults {
            let end = f.end();
            // Down in the road after a collision: the scene holds traffic.
            if end < now || f.held_at(now) {
                continue;
            }
            if self.first_touch(f.actor, id, now, end + 1).is_some() {
                until = Some(until.unwrap_or(0).max(end + 2));
            }
        }
        // With harm on (G2), drivers also wait for anyone else crossing
        // in front of them as they move off (someone hurt walking on to the
        // kerb once the crew are done).
        if self.emergency.harm {
            for e in &self.contact.exposures {
                if e.until < now || self.contact.faults.iter().any(|f| f.actor == e.actor) {
                    continue;
                }
                if let Actor::Resident(r) = e.actor {
                    if self.walker_is_down(r) {
                        continue;
                    }
                }
                if self.first_touch(e.actor, id, now, e.until + 1).is_some() {
                    until = Some(until.unwrap_or(0).max(e.until + 2));
                }
            }
        }
        let Some(until) = until else {
            return;
        };
        let Some(pos) = self.traffic.mover(id).map(|m| m.mm_at(now)) else {
            return;
        };
        let firm = self.decels_at(id, pos).1;
        self.brake_now(
            id,
            Brake {
                at: now,
                from_mm: pos,
                decel: firm,
                stop_mm: pos,
                until,
            },
        );
        self.traffic.mover_mut(id).unwrap().why = "waiting for someone in the road".into();
    }

    // ------------------------------------------------------- inspection

    /// Incident lines for the inspector and reports.
    pub fn incident_lines(&self) -> Vec<String> {
        self.contact
            .incidents
            .iter()
            .map(|i| incident_line(self, i))
            .collect()
    }

    /// Village panel lines: contacts so far and the latest one. Nothing
    /// while no vehicle is tracked.
    pub fn contact_lines(&self) -> Vec<String> {
        if !self.walkers.tracking {
            return Vec::new();
        }
        let c = &self.contact;
        let harmless = c.incidents.iter().filter(|i| i.harmless).count();
        let mut v = vec![format!(
            "People and vehicles: {} contacts ({} harmless); drivers braked for someone {} times ({} stopped short); {} crossings away from a junction",
            c.incidents.len(),
            harmless,
            c.stats.brakes,
            c.stats.stopped_short,
            c.stats.street_crossings
        )];
        if let Some(i) = c.incidents.last() {
            v.push(format!("  Latest: {}", incident_line(self, i)));
        }
        v
    }

    /// Checks: exposures name live bodies, incidents in order, faults sane.
    pub fn contact_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        if !self.walkers.tracking && self.contact != Default::default() {
            v.push("contact records kept while vehicles are not tracked".into());
        }
        for (i, inc) in self.contact.incidents.iter().enumerate() {
            if inc.id.index() != i {
                v.push(format!("incident {} out of order", inc.id));
            }
            if inc.last < inc.at {
                v.push(format!("incident {} ends before it starts", inc.id));
            }
        }
        for d in &self.dogs {
            if let Some(r) = d.with {
                if self.resident(r).household != d.household {
                    v.push(format!("{} is out with someone not of its household", d.id));
                }
            }
        }
        v
    }

    /// Fixture hook: run with `contact_sweep` from now, ignoring anything
    /// before (used when a test starts tracking mid-run).
    #[doc(hidden)]
    pub fn contact_now(&mut self) {
        self.contact.swept_to = self.tick;
    }
}

fn norm(x: i64, y: i64) -> i64 {
    ec_sim_core::isqrt((x as i128 * x as i128 + y as i128 * y as i128) as u128) as i64
}

/// "INC-0000 14:02:05 Pat Ford and Lou Lowe's car on Road 1: 29 mph
/// (relative), stepped into the road without looking".
pub fn incident_line(w: &World, i: &Incident) -> String {
    let mph10 = i.rel_mm_s * 10 * 3600 / 1_609_344;
    let what = if i.harmless {
        "harmless contact, unhurt".to_string()
    } else if let Some(h) = w.hurt_in(i.id) {
        // With harm on (G2): what it did.
        format!("impact: {}", h.label())
    } else if w.emergency.harm {
        "impact".to_string()
    } else {
        "impact; injury outcome is decided at G2".to_string()
    };
    format!(
        "{} {}.{:03} {} and {} on {}: {}.{} mph between them ({}), {}{}",
        i.id,
        ec_sim_core::time::fmt_tick(i.at),
        i.at_milli,
        w.actor_name(i.actor),
        w.mover_name(i.vehicle),
        i.place,
        mph10 / 10,
        mph10 % 10,
        what,
        i.cause,
        if i.contacts > 1 {
            format!(" ({} touches)", i.contacts)
        } else {
            String::new()
        }
    )
}
