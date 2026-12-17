//! People on foot at junction crossings (SYS-10 with SYS-02, T-30 G2).
//!
//! Someone walking through a junction crosses some of its legs (worked out
//! by `Junctions::walk_legs`: keep left, cross as few roads as possible,
//! prefer the side road). They step off the kerb 3 m before the junction
//! and are clear 3 m after it. At the kerb, by the crossing on each leg:
//!
//! - **Zebra**: they walk straight on, unless a vehicle is already over the
//!   crossing. Vehicles give way to anyone on it or about to step on.
//! - **Signal**: they press the button and wait for the green man. At a
//!   junction with traffic lights the lights add a stage with every approach
//!   on red; without traffic lights the crossing has its own lights (one
//!   controller per junction), stopping vehicles that use those legs.
//! - **Unmarked** (the default, and what is left when a marked crossing is
//!   taken away): they wait for a gap. Following the Highway Code (rule H2),
//!   vehicles turning into or out of the road give way to people crossing or
//!   waiting to cross it, so only vehicles going straight on make them wait
//!   (at traffic lights, any vehicle with green). After 30 s they accept a
//!   shorter gap.
//!
//! No vehicle ever enters a junction while someone is on the crossing of a
//! leg it uses, and nobody steps on while a vehicle is over it. A walk with
//! no waiting takes exactly as long as before.
//!
//! People walking together (a parent and children) wait and cross together.
//!
//! None of this is kept until crossings matter: the first car or bus on the
//! roads, traffic lights or a signal crossing turn it on, and everyone
//! walking then is picked up. Until then a world saves exactly as before.

use crate::geo::{unit, CrossingKind, Turn};
use crate::model::*;
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::{Route, Tick};

pub use crate::bodies::KERB_BACK_MM;
/// At an unmarked crossing, wait for vehicles this close to the junction.
pub const WALK_GAP: Tick = 5;
/// After waiting this long, accept a shorter gap.
pub const PATIENCE: Tick = 30;
pub const SHORT_GAP: Tick = 2;
/// Vehicles give way to people this close to stepping on.
pub const STEP_SEE: Tick = 2;
/// Pedestrian lights without traffic lights: traffic goes at least this
/// long between green men, then amber, the green man, and time to clear.
pub const PEL_TRAFFIC: Tick = 20;
pub const PEL_AMBER: Tick = 3;
pub const PEL_WALK: Tick = 7;
pub const PEL_CLEAR: Tick = 5;
/// Nobody should wait at a kerb this long (invariant).
pub const WALK_STRANDED: Tick = 20 * 60;

/// The end of a walker's wait reason when a vehicle held at a collision
/// scene stands over their crossing (it moves when the scene clears).
pub const HELD_AT_SCENE: &str = " (held at a collision scene)";

/// Crossing between junctions: a gap this much longer than the crossing,
/// and vehicles this far either side of where they cross count as over it.
pub const STREET_GAP: Tick = 2;
pub const STREET_ZONE_MM: i64 = 3_000;

/// Prefix of a vehicle's wait reason when people on foot hold it.
pub const FOR_PEOPLE: &str = "giving way to people";

/// A vehicle's way through a junction, from its stop line, looked at this
/// far for anyone on a crossing (Section 70).
pub const PATH_STEPS: i64 = 20;
pub const PATH_STEP_MM: i64 = 1_000;
/// Room to spare between a vehicle's side and someone crossing.
pub const PATH_CLEAR_MM: i64 = 300;

/// After waiting this long to cross between junctions, they look for a
/// junction to cross at instead (G1 decision 8: "about 60 s").
pub const REPLAN_WAIT: Tick = 60;
/// How far along the road, either way, they look for a junction.
pub const REPLAN_LOOK_MM: i64 = 250_000;
/// The most extra walking they take on to cross at a junction (about two
/// and a half minutes at walking pace).
pub const REPLAN_EXTRA_MM: i64 = 200_000;

impl World {
    // ------------------------------------------------------- records

    /// Crossings start to matter (vehicles, lights or a signal crossing):
    /// everyone already walking is picked up, walking together as they set
    /// off together.
    pub(crate) fn walk_tracking_on(&mut self) {
        if self.walkers.tracking {
            return;
        }
        self.walkers.tracking = true;
        self.contact.swept_to = self.tick;
        let walking: Vec<(ResidentId, (PlaceId, PlaceId, Tick, i64))> = self
            .residents
            .iter()
            .filter_map(|r| match &r.state {
                ResState::Walking(t) => Some((r.id, (t.from, t.to, t.depart, t.route.length_mm))),
                _ => None,
            })
            .collect();
        for (rid, key) in &walking {
            let party = walking
                .iter()
                .find(|(_, k)| k == key)
                .map(|(r, _)| *r)
                .unwrap_or(*rid);
            self.walk_changed(*rid, Some(party));
        }
        // Signal crossings already there get their lights.
        self.sync_pelicans();
    }

    /// A save from before crossings acted on people (no `walkers` chunk):
    /// if it already has vehicles on the roads, traffic lights or a signal
    /// crossing, crossings matter from now on, as they would have had the
    /// world been made with this build.
    pub(crate) fn walkers_from_older_save(&mut self) {
        let signals = self
            .junctions
            .crossings
            .iter()
            .any(|c| !c.removed && c.kind == CrossingKind::Signal);
        if !self.traffic.movers.is_empty() || !self.traffic.lights.is_empty() || signals {
            self.walk_tracking_on();
        }
    }

    /// A Section 9 save: crossings were kept without their path on the
    /// ground. Lay every walk out again from its route (progress and waits
    /// are kept where the kerb is the same).
    pub(crate) fn walkers_from_section9_save(&mut self) {
        let old = self.walkers.walkers.clone();
        let now = self.tick;
        for o in old {
            let rid = o.who;
            let here = o.mm_at(now);
            self.walk_changed(rid, None);
            // Waiting at a junction's kerb: still waiting there, where they
            // stand (the crossing now starts at the corner, a little
            // further back than the old kerb, so it starts where they are).
            if !o.held {
                continue;
            }
            let Some(j) = o.kerb().and_then(|k| k.junction) else {
                continue;
            };
            let Some(w) = self.walkers.walker_mut(rid) else {
                continue;
            };
            let Some(i) = w
                .kerbs
                .iter()
                .position(|k| k.junction == Some(j) && k.off_mm > here)
            else {
                continue;
            };
            let k = &mut w.kerbs[i];
            k.kerb_mm = k.kerb_mm.max(here).min(k.off_mm);
            w.next = i as u32;
            w.held = true;
            w.held_at = o.held_at;
            w.waited = o.waited;
            w.why = o.why.clone();
            self.walk_step_at(rid, now);
            // Their arrival waits until they cross.
            self.walk_arrival(rid);
            self.contact_walker_changed(rid);
        }
    }

    /// (Re)build `rid`'s record from their walk as it is now, keeping their
    /// progress, the time they have waited, and their wait if they are
    /// still at the same kerb. `party`: who they walk with (None: as before,
    /// or alone).
    pub(crate) fn walk_changed(&mut self, rid: ResidentId, party: Option<ResidentId>) {
        if !self.walkers.tracking {
            return;
        }
        let now = self.tick;
        let old = self.walkers.remove(rid);
        let ResState::Walking(t) = &self.resident(rid).state else {
            return;
        };
        let (route, start) = (t.route.clone(), t.depart);
        let old = old.filter(|o| o.start == start);
        let speed = self.walk_speed(rid);
        let here = match &old {
            Some(o) => o.mm_at(now),
            None => (now.saturating_sub(start) as i64 * speed).min(route.length_mm),
        };
        // Gave up crossing between junctions: the kerbs behind them stay as
        // they were, the rest are laid out from where they gave up.
        let replanned = old.as_ref().and_then(|o| {
            let rp = o.replan.as_ref()?;
            let ahead = self.replan_layout(&route, rp, false)?.kerbs;
            let mut kerbs: Vec<Kerb> = o
                .kerbs
                .iter()
                .filter(|k| k.off_mm <= rp.from_mm)
                .cloned()
                .collect();
            kerbs.extend(ahead);
            Some((kerbs, rp.clone()))
        });
        let (kerbs, replan) = match replanned {
            Some((k, rp)) => (k, Some(rp)),
            None => (self.walk_kerbs_cached(&route), None),
        };
        let next = kerbs
            .iter()
            .position(|k| k.kerb_mm >= here)
            .unwrap_or(kerbs.len());
        let mut w = Walker {
            who: rid,
            party: party.or(old.as_ref().map(|o| o.party)).unwrap_or(rid),
            speed,
            start,
            route_mm: route.length_mm,
            kerbs,
            next: next as u32,
            held: false,
            held_at: 0,
            waited: old.as_ref().map(|o| o.waited).unwrap_or(0),
            step: old.as_ref().map(|o| o.step + 1).unwrap_or(0),
            why: String::new(),
            down_mm: None,
            replan,
        };
        if let Some(o) = old.as_ref().filter(|o| o.down_mm.is_some()) {
            // Stopped in the road (hit, or staying with someone who was):
            // they stay where they are, whatever changed.
            w.down_mm = o.down_mm;
            w.held = true;
            w.held_at = o.held_at;
            w.why = o.why.clone();
            self.walkers.put(w);
            self.contact_walker_changed(rid);
            return;
        }
        let keep = old.as_ref().is_some_and(|o| {
            o.held
                && w.kerb()
                    .zip(o.kerb())
                    .is_some_and(|(a, b)| a.node == b.node && a.kerb_mm == here)
        });
        let was_held = old.as_ref().is_some_and(|o| o.held);
        if keep {
            let o = old.as_ref().unwrap();
            w.held = true;
            w.held_at = o.held_at;
            w.why = o.why.clone();
        } else if let Some(o) = old.as_ref().filter(|o| o.held) {
            // Released from a wait they no longer need.
            w.waited += now - o.held_at;
        }
        if w.kerbs.is_empty() && w.waited == 0 && !w.held && w.replan.is_none() {
            self.contact_walker_changed(rid);
            return; // nothing to cross and no time lost: nothing to keep
        }
        let (held, delayed) = (w.held, w.waited > 0 || was_held);
        self.walkers.put(w);
        if held {
            // Look again now: things may have changed.
            self.walk_step_at(rid, now);
        } else {
            self.walk_go_on(rid);
        }
        if delayed {
            self.walk_arrival(rid);
        }
        self.contact_walker_changed(rid);
    }

    /// Tooling and test hook: `rid`, at a place, walks to `dest` now,
    /// leading `with` (those of them at the same place), outside their day
    /// plan.
    #[doc(hidden)]
    pub fn walk_now(
        &mut self,
        rid: ResidentId,
        dest: PlaceId,
        with: &[ResidentId],
    ) -> Result<(), String> {
        let r = self.resident(rid);
        let ResState::At(here) = r.state else {
            return Err("not at a place".into());
        };
        let purpose = if dest == r.home {
            Purpose::Home
        } else {
            Purpose::Visit
        };
        self.start_walk(rid, here, dest, purpose, with)
            .map_err(|e| format!("{e:?}"))
    }

    /// Distance along their route of someone walking, at `t`.
    pub fn walk_mm_at(&self, rid: ResidentId, t: Tick) -> Option<i64> {
        let ResState::Walking(trip) = &self.resident(rid).state else {
            return None;
        };
        Some(match self.walkers.walker(rid) {
            Some(w) => w.mm_at(t),
            None => (t.saturating_sub(trip.depart) as i64 * self.walk_speed(rid))
                .min(trip.route.length_mm),
        })
    }

    /// They have arrived (or stopped walking): forget them.
    pub(crate) fn walk_ended(&mut self, rid: ResidentId) {
        self.walkers.remove(rid);
    }

    /// `rid` stops where they were at `t` (hit by a vehicle, or staying
    /// with someone who was) and stays there until `walker_up` (SYS-27
    /// COL-02). Their arrival is called off. Nothing happens to anyone not
    /// walking.
    pub(crate) fn walker_down(&mut self, rid: ResidentId, t: Tick, why: &str) {
        let Some(here) = self.walk_mm_at(rid, t) else {
            return;
        };
        if self.walkers.walker(rid).is_none() {
            let ResState::Walking(trip) = &self.resident(rid).state else {
                return;
            };
            let (route, start) = (trip.route.clone(), trip.depart);
            let kerbs = self.walk_kerbs_cached(&route);
            let next = kerbs
                .iter()
                .position(|k| k.kerb_mm >= here)
                .unwrap_or(kerbs.len());
            let speed = self.walk_speed(rid);
            self.walkers.put(Walker {
                who: rid,
                party: rid,
                speed,
                start,
                route_mm: route.length_mm,
                kerbs,
                next: next as u32,
                held: false,
                held_at: 0,
                waited: 0,
                step: 0,
                why: String::new(),
                down_mm: None,
                replan: None,
            });
        }
        let w = self.walkers.walker_mut(rid).unwrap();
        w.down_mm = Some(here);
        if !w.held {
            w.held = true;
            w.held_at = t;
        }
        w.step += 1;
        w.why = why.to_string();
        self.residents[rid.index()].trip_seq += 1;
        self.contact_walker_changed(rid);
    }

    /// `rid` gets up and walks on from where they stopped.
    pub(crate) fn walker_up(&mut self, rid: ResidentId) {
        let now = self.tick;
        let Some(w) = self.walkers.walker_mut(rid) else {
            return;
        };
        if w.down_mm.is_none() {
            return;
        }
        w.waited += now.saturating_sub(w.held_at);
        w.held = false;
        w.down_mm = None;
        w.why.clear();
        w.step += 1;
        self.walk_arrival(rid);
        self.walk_go_on(rid);
        // Still on a crossing: in the road until they are over.
        self.contact_walker_changed(rid);
    }

    /// Is `rid` stopped in the road?
    pub fn walker_is_down(&self, rid: ResidentId) -> bool {
        self.walkers
            .walker(rid)
            .is_some_and(|w| w.down_mm.is_some())
    }

    fn walk_step_at(&mut self, rid: ResidentId, t: Tick) {
        let Some(w) = self.walkers.walker_mut(rid) else {
            return;
        };
        w.step += 1;
        let step = w.step;
        self.schedule(
            t,
            Event::WalkStep {
                resident: rid,
                step,
            },
        );
    }

    /// Walking on: their next kerb, if any (the end of the walk is the
    /// trip's own arrival).
    fn walk_go_on(&mut self, rid: ResidentId) {
        let w = self.walkers.walker(rid).unwrap();
        if let Some(k) = w.kerb() {
            let at = w.time_to(k.kerb_mm).max(self.tick);
            self.walk_step_at(rid, at);
        }
    }

    /// Their arrival moved: call off the old one and set the new one.
    fn walk_arrival(&mut self, rid: ResidentId) {
        let w = self.walkers.walker(rid).unwrap();
        let (held, arrive) = (w.held, w.time_to(w.route_mm));
        let r = &mut self.residents[rid.index()];
        let ResState::Walking(t) = &mut r.state else {
            return;
        };
        r.trip_seq += 1;
        if held {
            return; // set again when they cross
        }
        t.arrive = arrive.max(self.tick);
        let (seq, at) = (r.trip_seq, t.arrive);
        self.schedule(at, Event::Arrive { resident: rid, seq });
    }

    // ------------------------------------------------------- at the kerb

    pub(crate) fn on_walk_step(&mut self, rid: ResidentId, step: u64) {
        let now = self.tick;
        let Some(w) = self.walkers.walker(rid) else {
            return;
        };
        if w.step != step {
            return;
        }
        let Some(k) = w.kerb().cloned() else {
            return;
        };
        // Everyone walking with them who is at this kerb now.
        let party = w.party;
        let near: Vec<ResidentId> = match k.junction {
            Some(j) => self.walkers.at(j).to_vec(),
            None => self.walkers.walkers.iter().map(|x| x.who).collect(),
        };
        let members: Vec<ResidentId> = near
            .into_iter()
            .filter(|o| {
                self.walkers.walker(*o).is_some_and(|x| {
                    x.party == party && x.kerb() == Some(&k) && x.mm_at(now) >= k.kerb_mm
                })
            })
            .collect();
        let mut verdict = self.may_cross(rid, &k, true);
        // Their first look at this kerb, and only a gap to wait for: once in
        // a while, they do not look properly and step out anyway (Section
        // 70). Not into a vehicle standing over the crossing, nor against a
        // red man: a lapse is not looking for a gap, nothing more.
        let first_look = self.walkers.walker(rid).is_some_and(|w| !w.held);
        let gap_wait =
            matches!(&verdict, Err((_, why)) if why.starts_with(crate::safety::GAP_WAIT));
        let lapse =
            first_look && gap_wait && self.may_cross(rid, &k, false).is_ok() && self.lapse_now(rid);
        if lapse {
            verdict = Ok(());
        }
        match verdict {
            Ok(()) => {
                let road = if lapse {
                    match k.junction {
                        Some(_) => k
                            .legs
                            .first()
                            .map(|l| self.approach_label(*l))
                            .unwrap_or_else(|| "the road".into()),
                        None => self.street_name(&k),
                    }
                } else {
                    String::new()
                };
                for m in &members {
                    self.step_on(*m);
                }
                if lapse {
                    self.stepped_out(&members, road);
                }
            }
            Err((retry, why)) => {
                // Between junctions, after a minute at the kerb: they look
                // once for a junction to cross at instead.
                let due = (k.junction.is_none())
                    .then(|| self.walkers.walker(rid))
                    .flatten()
                    .filter(|w| w.held && w.replan.is_none() && w.down_mm.is_none())
                    .map(|w| w.held_at + REPLAN_WAIT);
                if due == Some(now) && self.cross_elsewhere(rid, &k, &members) {
                    return;
                }
                for m in &members {
                    self.hold_walker(*m, &why);
                }
                let due = self
                    .walkers
                    .walker(rid)
                    .filter(|w| k.junction.is_none() && w.replan.is_none())
                    .map(|w| w.held_at + REPLAN_WAIT)
                    .filter(|d| *d > now);
                match retry {
                    Some(t) => {
                        let t = t.max(now + 1);
                        self.walk_step_at(rid, due.map_or(t, |d| d.min(t)))
                    }
                    // The button is pressed: woken by the green man.
                    None => {
                        if let Some(j) = k.junction {
                            self.walk_request(j)
                        }
                    }
                }
            }
        }
    }

    /// `rid` (with `members`, those walking with them at this kerb) has
    /// waited a minute to cross the street at `k`, between junctions: they
    /// walk round to the nearest junction along that road and cross there,
    /// if that crosses fewer roads between junctions and adds at most
    /// `REPLAN_EXTRA_MM` of walking. False (and nothing changed) if there is
    /// no such junction: they keep waiting.
    fn cross_elsewhere(&mut self, rid: ResidentId, k: &Kerb, members: &[ResidentId]) -> bool {
        let now = self.tick;
        let Some(street) = k.street else {
            return false;
        };
        let ResState::Walking(trip) = &self.resident(rid).state else {
            return false;
        };
        let (old, to) = (trip.route.clone(), trip.to);
        // Everyone in the party is going the same way.
        if members.iter().any(|m| {
            !matches!(&self.resident(*m).state, ResState::Walking(t) if t.to == to && t.route == old)
        }) {
            return false;
        }
        // Where the kerb's node is on their route.
        let mut cum = 0;
        let mut i = 0;
        while i < old.edges.len() && (old.nodes[i] != k.node || cum < k.kerb_mm || i == 0) {
            cum += self.graph.edge(old.edges[i]).length_mm;
            i += 1;
        }
        if old.nodes.get(i) != Some(&k.node) || i >= old.edges.len() {
            return false;
        }
        let Some(w) = self.walkers.walker(rid) else {
            return false;
        };
        let mid_now = w.kerbs[w.next as usize..]
            .iter()
            .filter(|x| x.junction.is_none())
            .count();
        let here = w.mm_at(now);
        let Some(pos) = self.walker_body_at(rid, now) else {
            return false;
        };
        let dest = self.place(to).node;
        let road = self.graph.edge(street).road;
        let dpos = self.graph.node(k.node).pos;
        // The first junction each way along the road.
        let mut best: Option<(i64, JunctionId, Route, Replan)> = None;
        let mut firsts: Vec<EdgeId> = self.graph.adjacency[k.node.index()]
            .iter()
            .copied()
            .filter(|e| {
                let ed = self.graph.edge(*e);
                !ed.removed && ed.kind == crate::geo::EdgeKind::Street && ed.road == road
            })
            .collect();
        firsts.sort();
        for e0 in firsts {
            let (mut nodes, mut edges) = (vec![k.node], vec![]);
            let (mut n, mut e, mut len) = (k.node, e0, 0i64);
            let j = loop {
                let ed = self.graph.edge(e);
                if !self.graph.open_for(ed, crate::geo::Mode::Walk) {
                    break None;
                }
                len += ed.length_mm;
                if len > REPLAN_LOOK_MM {
                    break None;
                }
                n = ed.other(n);
                nodes.push(n);
                edges.push(e);
                if let Some(j) = self.junctions.junction_at(n) {
                    break Some(j.id);
                }
                let next = self.graph.adjacency[n.index()].iter().copied().find(|x| {
                    let xd = self.graph.edge(*x);
                    *x != e
                        && !xd.removed
                        && xd.kind == crate::geo::EdgeKind::Street
                        && xd.road == road
                });
                match next {
                    Some(x) => e = x,
                    None => break None,
                }
            };
            let Some(j) = j else { continue };
            let jn = self.junctions.junctions[j.index()].node;
            let Some(on) = self.graph.route_open(jn, dest, crate::geo::Mode::Walk) else {
                continue;
            };
            nodes.extend(&on.nodes[1..]);
            edges.extend(&on.edges);
            let rest_len = len + on.length_mm;
            let extra = rest_len - (old.length_mm - cum);
            if extra > REPLAN_EXTRA_MM {
                continue;
            }
            let route = Route {
                nodes: old.nodes[..i].iter().chain(&nodes).copied().collect(),
                edges: old.edges[..i].iter().chain(&edges).copied().collect(),
                length_mm: cum + rest_len,
            };
            // Which side of the way on they stand.
            let npos = self.graph.node(nodes[1]).pos;
            let l = crate::bodies::left_of(unit(npos.x - dpos.x, npos.y - dpos.y));
            let left = (pos.x - dpos.x) * l.0 + (pos.y - dpos.y) * l.1 >= 0;
            let rp = Replan {
                from_mm: here,
                from_pos: pos,
                at_mm: cum,
                left,
                junction: j,
                street,
                at: now,
            };
            let Some(plan) = self.replan_layout(&route, &rp, false) else {
                continue;
            };
            let mid = plan.kerbs.iter().filter(|x| x.junction.is_none()).count();
            if mid >= mid_now {
                continue;
            }
            if best.as_ref().is_none_or(|b| (extra, j) < (b.0, b.1)) {
                best = Some((extra, j, route, rp));
            }
        }
        let Some((_, j, route, rp)) = best else {
            return false;
        };
        let road_name = self.street_name(k);
        let at_j = self.junction_with(j, street);
        let waited = now.saturating_sub(self.walkers.walker(rid).map_or(now, |w| w.held_at));
        for m in members {
            let Some(pos) = self.walker_body_at(*m, now) else {
                continue;
            };
            let from_mm = self.walk_mm_at(*m, now).unwrap_or(rp.from_mm);
            let r = &mut self.residents[m.index()];
            if let ResState::Walking(t) = &mut r.state {
                t.route = route.clone();
            }
            r.last_note = format!(
                "gave up waiting to cross {road_name} after {waited}s; walking round to cross at {at_j}"
            );
            if let Some(w) = self.walkers.walker_mut(*m) {
                w.replan = Some(Replan {
                    from_mm,
                    from_pos: pos,
                    ..rp.clone()
                });
            }
            self.walk_changed(*m, None);
        }
        true
    }

    fn hold_walker(&mut self, m: ResidentId, why: &str) {
        let now = self.tick;
        let w = self.walkers.walker_mut(m).unwrap();
        w.step += 1;
        w.why = why.to_string();
        if w.held {
            return;
        }
        w.held = true;
        w.held_at = now;
        // Their arrival is set again when they cross.
        self.residents[m.index()].trip_seq += 1;
    }

    fn step_on(&mut self, m: ResidentId) {
        let now = self.tick;
        let w = self.walkers.walker_mut(m).unwrap();
        let k = w.kerbs[w.next as usize].clone();
        let was_held = w.held;
        let wait = if was_held { now - w.held_at } else { 0 };
        w.held = false;
        w.waited += wait;
        w.why.clear();
        w.next += 1;
        for leg in &k.legs {
            if let Some(c) = self.junctions.crossing_on(*leg).map(|c| c.id) {
                let s = self.walkers.stats_mut(c);
                s.across += 1;
                s.waited += wait;
                s.longest = s.longest.max(wait);
            }
        }
        if let Some(j) = k.junction {
            if self.watched(j).is_some() {
                // Over each road in turn, evenly from kerb to far kerb.
                let w = self.walkers.walker(m).unwrap();
                let (n, d) = (k.legs.len() as i64, k.off_mm - k.kerb_mm);
                let legs: Vec<(ApproachId, Tick, Tick)> = k
                    .legs
                    .iter()
                    .enumerate()
                    .map(|(i, l)| {
                        let i = i as i64;
                        (
                            *l,
                            w.time_to(k.kerb_mm + d * i / n),
                            w.time_to(k.kerb_mm + d * (i + 1) / n),
                        )
                    })
                    .collect();
                self.watch_on_foot(j, &legs, wait);
            }
        }
        if k.junction.is_none() {
            let s = &mut self.contact.stats;
            s.street_crossings += 1;
            s.street_waited += wait;
            s.street_longest = s.street_longest.max(wait);
        }
        if was_held {
            self.walk_arrival(m);
        }
        self.walk_go_on(m);
        // Their body is in the road until they are over.
        self.stepped_on(m);
    }

    /// Does movement `m` take vehicles over the crossing of leg `a`?
    fn uses_leg(&self, m: MovementId, a: ApproachId) -> bool {
        let mv = &self.junctions.movements[m.index()];
        mv.from == a || mv.to == a
    }

    fn crossing_kind(&self, a: ApproachId) -> CrossingKind {
        self.junctions
            .crossing_on(a)
            .map(|c| c.kind)
            .unwrap_or(CrossingKind::Unmarked)
    }

    /// Is the green man showing at `j`'s signal crossings?
    pub fn green_man(&self, j: JunctionId) -> bool {
        match self.traffic.lights(j) {
            Some(l) => l.state == LightState::Walk,
            None => self
                .walkers
                .pelican(j)
                .is_some_and(|p| p.state == WalkLight::Walk),
        }
    }

    /// May `rid` step off kerb `k` now? Err with when to look again (None:
    /// when the green man shows) and why they wait.
    /// May `rid` step off kerb `k` now? With `gaps` false, gaps in the
    /// traffic are not waited for (what is left: whether a lapse may take
    /// them across).
    fn may_cross(
        &self,
        rid: ResidentId,
        k: &Kerb,
        gaps: bool,
    ) -> Result<(), (Option<Tick>, String)> {
        let now = self.tick;
        let Some(j) = k.junction else {
            return self.may_cross_street(rid, k, gaps);
        };
        let w = self.walkers.walker(rid).unwrap();
        let waited_here = if w.held { now - w.held_at } else { 0 };
        let lit = self.traffic.lights(j).is_some();
        let jt = self.traffic.at(j);
        for leg in &k.legs {
            let kind = self.crossing_kind(*leg);
            let road = self.approach_label(*leg);
            if kind == CrossingKind::Signal && !self.green_man(j) {
                return Err((None, format!("waiting for the green man to cross {road}")));
            }
            // A vehicle in the junction coming from or going to this arm,
            // or any other whose way out passes over this crossing (Section
            // 70: a car turning right on a tight T crosses the third arm;
            // people do not step out in front of it). Not one going
            // straight through on the other road.
            if let Some(t) = jt.and_then(|t| {
                t.inside
                    .iter()
                    .filter(|i| {
                        i.until > now
                            && (self.uses_leg(i.movement, *leg)
                                || self.way_over(rid, i.who, i.until, k))
                    })
                    .map(|i| i.until)
                    .max()
            }) {
                return Err((Some(t), format!("waiting for a vehicle to clear {road}")));
            }
            if kind == CrossingKind::Unmarked && gaps {
                let gap = if waited_here >= PATIENCE {
                    SHORT_GAP
                } else {
                    WALK_GAP
                };
                // At traffic lights, vehicles with green; elsewhere vehicles
                // going straight on (turning ones give way, rule H2).
                let coming = jt.is_some_and(|t| {
                    t.coming.iter().any(|c| {
                        c.at <= now + gap
                            && self.uses_leg(c.movement, *leg)
                            && if lit {
                                self.aspect(j, c.approach) == Some(Aspect::Green)
                            } else {
                                self.junctions.movements[c.movement.index()].turn == Turn::Straight
                            }
                    })
                });
                if coming {
                    return Err((
                        Some(now + 1),
                        format!("{} on {road}", crate::safety::GAP_WAIT),
                    ));
                }
            }
        }
        Ok(())
    }

    /// Crossing a street between junctions (no crossing there, no right of
    /// way): they wait until no vehicle can reach the crossing before they
    /// are over, as if every vehicle near moved off at once at full speed,
    /// with `STREET_GAP` to spare. Vehicles standing over the crossing (a
    /// queue) are waited for too.
    fn may_cross_street(
        &self,
        rid: ResidentId,
        k: &Kerb,
        gaps: bool,
    ) -> Result<(), (Option<Tick>, String)> {
        let now = self.tick;
        let w = self.walkers.walker(rid).unwrap();
        let cross_t = ((k.off_mm - k.kerb_mm + w.speed - 1) / w.speed) as Tick;
        let horizon = now + cross_t + STREET_GAP;
        let road = self.street_name(k);
        let qa = self.queue_ahead();
        for m in &self.traffic.movers {
            let Some((route, _)) = self.mover_route_ref(m.id) else {
                continue;
            };
            // Most vehicles never pass this kerb: leave them out before
            // working out where they are (a queued vehicle's place is found
            // by walking its queue). The same answer, sooner (T-15).
            if !route.nodes.contains(&k.node) {
                continue;
            }
            // Not on the road yet (its queue reaches back past where its
            // route starts): nothing there to wait for.
            if !self.mover_on_road_in(m.id, now, &qa) {
                continue;
            }
            let front = self.mover_mm_at_in(m.id, now, &qa).unwrap_or(0);
            let rear = front - self.body_len(m.id);
            let Some(at) = node_mm_on(&self.graph, route, k.node, rear - STREET_ZONE_MM) else {
                continue;
            };
            if rear > at + STREET_ZONE_MM {
                continue;
            }
            // Held at a collision scene (Section 14): it does not move until
            // the scene clears, so only where it stops matters. One that
            // stops short of the crossing is no danger; one standing over it
            // is waited for.
            if let Some(b) = m
                .brake
                .as_ref()
                .filter(|b| b.until >= crate::emergency::HOLD)
            {
                if b.stop_mm < at - STREET_ZONE_MM {
                    continue;
                }
                return Err((
                    Some(now + 1),
                    format!(
                        "waiting for {} to move on along {road}{HELD_AT_SCENE}",
                        self.mover_name(m.id)
                    ),
                ));
            }
            if front >= at - STREET_ZONE_MM {
                return Err((
                    Some(now + 1),
                    format!(
                        "waiting for {} to move on along {road}",
                        self.mover_name(m.id)
                    ),
                ));
            }
            let go = (m.start + m.waited).max(now);
            let arrive = go + ((at - STREET_ZONE_MM - front) / m.speed.max(1)) as Tick;
            if gaps && arrive <= horizon {
                return Err((
                    Some(now + 1),
                    format!("{} on {road}", crate::safety::GAP_WAIT),
                ));
            }
        }
        Ok(())
    }

    /// Does vehicle `id`, in a junction until `until`, pass over the
    /// crossing at kerb `k` on its way out: its body within reach of
    /// someone (`rid`) on it, from its back now to its front when it is
    /// clear? If where it is cannot be told, it is taken to.
    fn way_over(&self, rid: ResidentId, id: MoverId, until: Tick, k: &Kerb) -> bool {
        let now = self.tick;
        let (Some((route, _)), Some(front), Some(m)) = (
            self.mover_route_ref(id),
            self.mover_mm_at(id, now),
            self.traffic.mover(id),
        ) else {
            return true;
        };
        let span = k.off_mm - k.kerb_mm;
        if k.path.len() < 2 || span <= 0 {
            return true;
        }
        let pts: Vec<ec_sim_core::PosMm> = (0..=span / 500)
            .map(|i| i * 500)
            .chain(std::iter::once(span))
            .map(|d| crate::bodies::path_at(&k.path, d, span))
            .collect();
        let reach =
            self.body_half_width(id) + self.actor_radius(Actor::Resident(rid)) + PATH_CLEAR_MM;
        let to =
            (front + m.speed * until.saturating_sub(now) as i64 + PATH_STEP_MM).min(m.route_mm);
        let mut d = (front - self.body_len(id)).max(0);
        while d <= to {
            let q = self.lane_pos(route, d);
            if pts
                .iter()
                .any(|p| crate::bodies::same_level(q, *p) && q.dist_mm(*p) <= reach)
            {
                return true;
            }
            d += PATH_STEP_MM;
        }
        false
    }

    /// The road crossed at a kerb between junctions.
    pub fn street_name(&self, k: &Kerb) -> String {
        match k.street {
            Some(e) => match self.graph.edge(e).road {
                Some(r) => self.roads[r.index()].name.clone(),
                None => self.graph.edge(e).label.clone(),
            },
            None => "the road".into(),
        }
    }

    /// Is anyone on a crossing at `c`'s junction that vehicle `id`'s way
    /// through it passes over, whichever arm the crossing is on? The
    /// junction's rules only look at the arms a movement comes from and goes
    /// to (Section 70: on a tight T junction a car turning right drove over
    /// the crossing on the third arm, at 30 mph, with someone on it).
    /// People lying in the road at a scene are left to its cordon.
    pub(crate) fn walker_in_path(
        &self,
        id: MoverId,
        c: &Control,
    ) -> Option<crate::traffic::Blocked> {
        if !self.walkers.tracking {
            return None;
        }
        let j = c.junction;
        let people = self.walkers.at(j);
        if people.is_empty() {
            return None;
        }
        let now = self.tick;
        let (route, _) = self.mover_route_ref(id)?;
        let hw = self.body_half_width(id);
        let mut path: Option<Vec<ec_sim_core::PosMm>> = None;
        for who in people {
            let Some(w) = self.walkers.walker(*who) else {
                continue;
            };
            if w.down_mm.is_some() {
                continue;
            }
            for (ki, k) in w.kerbs.iter().enumerate() {
                if k.junction != Some(j) || !w.on_crossing(ki, now) {
                    continue;
                }
                let path = path.get_or_insert_with(|| {
                    (0..=PATH_STEPS)
                        .map(|i| self.lane_pos(route, c.stop_mm + i * PATH_STEP_MM))
                        .collect()
                });
                let reach = hw + self.actor_radius(Actor::Resident(*who)) + PATH_CLEAR_MM;
                let until = w.time_to(k.off_mm).max(now + 1);
                let mut t = now;
                while t <= until {
                    let Some(p) = self.walker_body_at(*who, t) else {
                        break;
                    };
                    if path
                        .iter()
                        .any(|q| crate::bodies::same_level(*q, p) && q.dist_mm(p) <= reach)
                    {
                        let road = k
                            .legs
                            .first()
                            .map(|l| self.approach_label(*l))
                            .unwrap_or_else(|| "the road".into());
                        let xing = k
                            .legs
                            .first()
                            .and_then(|l| self.junctions.crossing_on(*l))
                            .map(|x| x.id);
                        return Some((Some(until), format!("{FOR_PEOPLE} crossing {road}"), xing));
                    }
                    t += 1;
                }
            }
        }
        None
    }

    /// Must vehicle `id`, at the head of its approach, wait for people on
    /// foot? The retry time, the reason and the crossing concerned.
    pub(crate) fn walkers_block(&self, c: &Control) -> Option<crate::traffic::Blocked> {
        if !self.walkers.tracking {
            return None;
        }
        let now = self.tick;
        let j = c.junction;
        let mv = &self.junctions.movements[c.movement.index()];
        let lit = self.traffic.lights(j).is_some();
        let turning = mv.turn != Turn::Straight;
        if let Some(p) = self.walkers.pelican(j) {
            if p.state != WalkLight::Traffic
                && [mv.from, mv.to]
                    .iter()
                    .any(|a| self.crossing_kind(*a) == CrossingKind::Signal)
            {
                return Some((
                    None,
                    format!(
                        "stopped at the pedestrian crossing lights ({})",
                        p.state.label()
                    ),
                    None,
                ));
            }
        }
        for leg in [mv.from, mv.to] {
            let Some(x) = self.junctions.crossing_on(leg) else {
                continue;
            };
            let (cid, kind) = (x.id, x.kind);
            let road = self.approach_label(leg);
            for who in self.walkers.at(j) {
                let w = self.walkers.walker(*who).unwrap();
                for (ki, k) in w.kerbs.iter().enumerate() {
                    if k.junction != Some(j) || !k.legs.contains(&leg) {
                        continue;
                    }
                    if w.on_crossing(ki, now) {
                        return Some((
                            Some(w.time_to(k.off_mm).max(now + 1)),
                            format!("{FOR_PEOPLE} crossing {road}"),
                            Some(cid),
                        ));
                    }
                    if w.next as usize != ki {
                        continue;
                    }
                    let yields = match kind {
                        CrossingKind::Zebra => true,
                        CrossingKind::Unmarked => !lit && turning,
                        CrossingKind::Signal => false,
                    };
                    if !yields {
                        continue;
                    }
                    let what = if kind == CrossingKind::Zebra {
                        format!("{FOR_PEOPLE} at the zebra on {road}")
                    } else {
                        format!("{FOR_PEOPLE} waiting to cross {road} (turning)")
                    };
                    if w.held {
                        // Someone down in the road, or staying with them, is
                        // not waiting to cross: the scene's own cordon keeps
                        // traffic off them. Giving way to them held turning
                        // traffic, and the ambulance queued behind it, for
                        // ever (found by the T-15 scale runs).
                        if w.down_mm.is_some() {
                            continue;
                        }
                        return Some((Some(now + 1), what, Some(cid)));
                    }
                    let at = w.time_to(k.kerb_mm);
                    if at <= now + STEP_SEE {
                        return Some((Some(at.max(now + 1)), what, Some(cid)));
                    }
                }
            }
        }
        None
    }

    // ------------------------------------------------------- signals

    /// Someone is waiting for the green man at `j`.
    pub(crate) fn ped_demand(&self, j: JunctionId) -> bool {
        self.walkers.at(j).iter().any(|r| {
            self.walkers.walker(*r).is_some_and(|w| {
                w.held
                    && w.kerb().is_some_and(|k| {
                        k.junction == Some(j)
                            && k.legs
                                .iter()
                                .any(|a| self.crossing_kind(*a) == CrossingKind::Signal)
                    })
            })
        })
    }

    /// Wake everyone waiting at a kerb at `j` to look again now.
    pub(crate) fn wake_walkers(&mut self, j: JunctionId) {
        let held: Vec<ResidentId> = self
            .walkers
            .at(j)
            .iter()
            .copied()
            .filter(|r| {
                self.walkers
                    .walker(*r)
                    .is_some_and(|w| w.held && w.kerb().is_some_and(|k| k.junction == Some(j)))
            })
            .collect();
        let now = self.tick;
        for r in held {
            self.walk_step_at(r, now);
        }
    }

    /// The green man shows at `j`: count it and let people go.
    pub(crate) fn walk_stage_started(&mut self, j: JunctionId) {
        let xs: Vec<CrossingId> = self
            .junctions
            .crossings
            .iter()
            .filter(|c| c.junction == j && !c.removed && c.kind == CrossingKind::Signal)
            .map(|c| c.id)
            .collect();
        for c in xs {
            self.walkers.stats_mut(c).walk_stages += 1;
        }
        self.wake_walkers(j);
    }

    /// The button is pressed at `j`.
    fn walk_request(&mut self, j: JunctionId) {
        if self.traffic.lights(j).is_some() {
            self.lights_demand(j);
        } else {
            self.pelican_request(j);
        }
    }

    /// Pedestrian lights at junctions without traffic lights: one
    /// controller for each junction with a signal crossing. Run after any
    /// change to crossings, lights or roads.
    pub(crate) fn sync_pelicans(&mut self) {
        let want: Vec<JunctionId> = self
            .junctions
            .junctions
            .iter()
            .filter(|j| !j.removed && self.traffic.lights(j.id).is_none())
            .filter(|j| {
                self.junctions
                    .crossings
                    .iter()
                    .any(|c| c.junction == j.id && !c.removed && c.kind == CrossingKind::Signal)
            })
            .map(|j| j.id)
            .collect();
        let gone: Vec<JunctionId> = self
            .walkers
            .pelicans
            .iter()
            .map(|p| p.junction)
            .filter(|j| !want.contains(j))
            .collect();
        for j in gone {
            let i = self
                .walkers
                .pelicans
                .binary_search_by_key(&j, |p| p.junction)
                .unwrap();
            self.walkers.pelicans.remove(i);
            self.wake_heads(j);
            self.wake_walkers(j);
        }
        if want.is_empty() {
            return;
        }
        self.walk_tracking_on();
        let now = self.tick;
        for j in want {
            if let Err(i) = self
                .walkers
                .pelicans
                .binary_search_by_key(&j, |p| p.junction)
            {
                self.walkers.pelicans.insert(
                    i,
                    Pelican {
                        junction: j,
                        state: WalkLight::Traffic,
                        since: now,
                        step: 0,
                        pending: false,
                    },
                );
                // Anyone already waiting there looks again under the lights.
                self.wake_walkers(j);
            }
        }
    }

    fn pelican_step_at(&mut self, j: JunctionId, t: Tick) {
        let Some(p) = self.walkers.pelican_mut(j) else {
            return;
        };
        p.step += 1;
        p.pending = true;
        let step = p.step;
        self.schedule(t, Event::PelicanStep { junction: j, step });
    }

    fn pelican_request(&mut self, j: JunctionId) {
        let now = self.tick;
        if let Some(p) = self.walkers.pelican(j) {
            if p.state == WalkLight::Traffic && !p.pending {
                let t = now.max(p.since + PEL_TRAFFIC);
                self.pelican_step_at(j, t);
            }
        }
    }

    pub(crate) fn on_pelican_step(&mut self, j: JunctionId, step: u64) {
        let now = self.tick;
        let Some(p) = self.walkers.pelican(j).cloned() else {
            return;
        };
        if p.step != step {
            return;
        }
        self.walkers.pelican_mut(j).unwrap().pending = false;
        let set = |w: &mut World, s: WalkLight| {
            let p = w.walkers.pelican_mut(j).unwrap();
            p.state = s;
            p.since = now;
        };
        match p.state {
            WalkLight::Traffic => {
                if !self.ped_demand(j) {
                    return;
                }
                if now < p.since + PEL_TRAFFIC {
                    self.pelican_step_at(j, p.since + PEL_TRAFFIC);
                } else {
                    set(self, WalkLight::Amber);
                    self.pelican_step_at(j, now + PEL_AMBER);
                }
            }
            WalkLight::Amber => {
                set(self, WalkLight::Walk);
                self.pelican_step_at(j, now + PEL_WALK);
                self.walk_stage_started(j);
            }
            WalkLight::Walk => {
                set(self, WalkLight::Clear);
                self.pelican_step_at(j, now + PEL_CLEAR);
            }
            WalkLight::Clear => {
                set(self, WalkLight::Traffic);
                self.wake_heads(j);
                if self.ped_demand(j) {
                    self.pelican_step_at(j, now + PEL_TRAFFIC);
                }
            }
        }
    }

    // ------------------------------------------------------- edits

    /// Crossings, lights or controls at `j` changed: pedestrian lights to
    /// match, and whoever waits there looks again.
    pub(crate) fn crossings_changed(&mut self, j: JunctionId) {
        if self
            .junctions
            .crossings
            .iter()
            .any(|c| c.junction == j && !c.removed && c.kind == CrossingKind::Signal)
            || self.traffic.lights(j).is_some()
        {
            self.walk_tracking_on();
        }
        self.sync_pelicans();
        self.wake_walkers(j);
    }

    /// The network changed: walks follow split roads, kerbs are worked out
    /// again from where everyone is.
    pub(crate) fn walkers_network_changed(&mut self) {
        if !self.walkers.tracking {
            return;
        }
        let walking: Vec<ResidentId> = self
            .residents
            .iter()
            .filter(|r| matches!(r.state, ResState::Walking(_)))
            .map(|r| r.id)
            .collect();
        for rid in walking {
            let split = match &self.resident(rid).state {
                ResState::Walking(t) => self.resplit_route(&t.route),
                _ => None,
            };
            if let Some(r) = split {
                if let ResState::Walking(t) = &mut self.residents[rid.index()].state {
                    t.route = r;
                }
            }
            self.walk_changed(rid, None);
        }
        // Records of people no longer walking go.
        let stale: Vec<ResidentId> = self
            .walkers
            .walkers
            .iter()
            .map(|w| w.who)
            .filter(|r| !matches!(self.resident(*r).state, ResState::Walking(_)))
            .collect();
        for r in stale {
            self.walkers.remove(r);
        }
        self.sync_pelicans();
    }

    // ------------------------------------------------------- inspection

    /// "waiting to cross ..." for the person panel.
    pub fn walker_wait_line(&self, rid: ResidentId) -> Option<String> {
        let w = self.walkers.walker(rid)?;
        if !w.held {
            return None;
        }
        let k = w.kerb()?;
        let at = match k.junction {
            Some(j) => format!("{j}"),
            None => self.street_name(k),
        };
        Some(format!(
            "at the kerb at {at}: {} ({}s)",
            w.why,
            self.tick.saturating_sub(w.held_at)
        ))
    }

    /// "walking round to cross at the junction with Road 1 (JCT-0003); gave
    /// up crossing Road 2 at Day 1 14:02:11" for the person panel while a
    /// re-planned walk goes on.
    pub fn walker_replan_line(&self, rid: ResidentId) -> Option<String> {
        let w = self.walkers.walker(rid)?;
        let rp = w.replan.as_ref()?;
        let road = match self.graph.edge(rp.street).road {
            Some(r) => self.roads[r.index()].name.clone(),
            None => self.graph.edge(rp.street).label.clone(),
        };
        Some(format!(
            "walking round to cross at {}; gave up crossing {road} at {}",
            self.junction_with(rp.junction, rp.street),
            ec_sim_core::time::fmt_tick(rp.at)
        ))
    }

    /// "the junction with Road 1" (the other roads there than `street`'s),
    /// and its id.
    pub fn junction_with(&self, j: JunctionId, street: EdgeId) -> String {
        let own = self.graph.edge(street).road;
        let mut names: Vec<String> = Vec::new();
        for a in &self.junctions.junctions[j.index()].approaches {
            let ap = self.junctions.approach(*a);
            if ap.road.is_some() && ap.road == own {
                continue;
            }
            let n = self.approach_name(*a);
            if !names.contains(&n) {
                names.push(n);
            }
        }
        names.sort();
        match names.split_last() {
            None => format!("the junction ({j})"),
            Some((last, [])) => format!("the junction with {last} ({j})"),
            Some((last, rest)) => {
                format!("the junction with {} and {last} ({j})", rest.join(", "))
            }
        }
    }

    /// Panel lines for the crossings at `j`.
    pub fn crossing_lines(&self, j: JunctionId) -> Vec<String> {
        let mut v = Vec::new();
        let Some(jn) = self
            .junctions
            .junctions
            .get(j.index())
            .filter(|x| !x.removed)
        else {
            return v;
        };
        if let Some(p) = self.walkers.pelican(j) {
            v.push(format!(
                "  Pedestrian lights: {} ({}s)",
                p.state.label(),
                self.tick.saturating_sub(p.since)
            ));
        }
        for a in &jn.approaches {
            let Some(c) = self.junctions.crossing_on(*a) else {
                continue;
            };
            let s = self.walkers.stats(c.id);
            let waiting = self
                .walkers
                .at(j)
                .iter()
                .filter(|r| {
                    self.walkers.walker(**r).is_some_and(|w| {
                        w.held
                            && w.kerb()
                                .is_some_and(|k| k.junction == Some(j) && k.legs.contains(a))
                    })
                })
                .count();
            if s.across == 0 && waiting == 0 && s.walk_stages == 0 {
                continue;
            }
            let mean10 = (s.waited * 10).checked_div(s.across).unwrap_or(0);
            let mut line = format!(
                "  Crossing {} ({}): {} across, wait avg {}.{}s, longest {}s; {} waiting now",
                self.approach_label(*a),
                crossing_word(c.kind),
                s.across,
                mean10 / 10,
                mean10 % 10,
                s.longest,
                waiting
            );
            if s.gave_way > 0 {
                line.push_str(&format!("; vehicles gave way {} times", s.gave_way));
            }
            if s.walk_stages > 0 {
                line.push_str(&format!("; {} green men", s.walk_stages));
            }
            v.push(line);
        }
        v
    }

    /// Checks: records match walks, nobody on a crossing with a vehicle over
    /// it, nobody waiting for ever, pedestrian lights consistent.
    pub fn walker_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        let ws = &self.walkers;
        if !ws.tracking {
            if !ws.walkers.is_empty() || !ws.pelicans.is_empty() {
                v.push("walker records kept while crossings are not tracked".into());
            }
            return v;
        }
        let now = self.tick;
        for w in &ws.walkers {
            let name = &self.resident(w.who).name;
            match &self.resident(w.who).state {
                ResState::Walking(t) if t.depart == w.start => {}
                _ => v.push(format!(
                    "{name} has a crossing record but is not on that walk"
                )),
            }
            // Someone down after a collision is held where they are, not
            // at a kerb (the emergency checks cover them).
            let down = w.down_mm.is_some();
            if w.next as usize > w.kerbs.len()
                || (w.held && !down && w.next as usize >= w.kerbs.len())
            {
                v.push(format!("{name}'s crossing record is past its end"));
            }
            // Waiting for a vehicle held at an open scene ends when it
            // clears (the emergency checks cover the scene).
            let scene =
                w.why.ends_with(HELD_AT_SCENE) && self.emergency.cases.iter().any(|c| c.open());
            if w.held && !down && !scene && now.saturating_sub(w.held_at) > WALK_STRANDED {
                v.push(format!(
                    "{name} has waited at a kerb since {}",
                    ec_sim_core::time::fmt_tick(w.held_at)
                ));
            }
            for (ki, k) in w.kerbs.iter().enumerate() {
                if !w.on_crossing(ki, now) {
                    continue;
                }
                let Some(kj) = k.junction else {
                    continue;
                };
                // A driver who went in against the controls is recorded
                // (Section 17); nobody else may.
                let over = self.traffic.at(kj).is_some_and(|t| {
                    t.inside.iter().any(|i| {
                        i.until > now
                            && k.legs.iter().any(|a| self.uses_leg(i.movement, *a))
                            && !self.inside_on_breach(i, kj)
                    })
                });
                if over {
                    v.push(format!(
                        "{name} is on a crossing at {kj} with a vehicle over it"
                    ));
                }
            }
        }
        // Anyone waiting for the green man has a stage coming.
        let mut green_wait: Vec<JunctionId> = ws
            .walkers
            .iter()
            .filter(|w| w.held)
            .filter_map(|w| w.kerb().and_then(|k| k.junction))
            .filter(|j| self.ped_demand(*j))
            .collect();
        green_wait.sort();
        green_wait.dedup();
        for j in green_wait {
            let coming = match (self.traffic.lights(j), ws.pelican(j)) {
                (Some(l), _) => l.pending,
                (None, Some(p)) => p.pending,
                (None, None) => false,
            };
            if !coming {
                v.push(format!(
                    "people wait for the green man at {j} and it will not come"
                ));
            }
        }
        for p in &ws.pelicans {
            if self.traffic.lights(p.junction).is_some() {
                v.push(format!(
                    "{} has pedestrian lights and traffic lights",
                    p.junction
                ));
            }
            if p.state != WalkLight::Traffic && !p.pending {
                v.push(format!("pedestrian lights at {} are stuck", p.junction));
            }
        }
        v
    }
}

pub fn crossing_word(k: CrossingKind) -> &'static str {
    match k {
        CrossingKind::Unmarked => "unmarked",
        CrossingKind::Zebra => "zebra",
        CrossingKind::Signal => "signal",
    }
}

/// Distance along `route` of its first pass through `node` at or after
/// `from_mm`.
pub(crate) fn node_mm_on(
    g: &crate::geo::Graph,
    route: &Route,
    node: NodeId,
    from_mm: i64,
) -> Option<i64> {
    let mut cum = 0;
    for (i, n) in route.nodes.iter().enumerate() {
        if *n == node && cum >= from_mm {
            return Some(cum);
        }
        if let Some(e) = route.edges.get(i) {
            cum += g.edge(*e).length_mm;
        }
    }
    None
}
