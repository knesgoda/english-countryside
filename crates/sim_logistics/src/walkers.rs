//! People on foot at junction crossings (SYS-10 with SYS-02, T-30 G2).
//! Plain records; the rules live in the `sim` facade (`sim::crossings`).
//!
//! A person walking through a junction crosses some of its legs (which ones
//! is worked out from the way they come and go). Each such junction on their
//! way is a `Kerb`: where on their route they step off the kerb and where
//! they are clear on the far side. At each kerb they either walk straight
//! on or wait, and the time spent waiting is added to `waited`, so a walk
//! with no waiting takes exactly as long as before crossings had any effect.
//!
//! Records exist only once crossings matter (the first vehicle on the roads,
//! traffic lights or a signal crossing): until then nothing here is kept, so
//! a world with no traffic saves exactly as before.

use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Persist, PosMm, Tick};

/// A place on someone's walk where they cross a road: the legs of a
/// junction, or a street between junctions (at their door, or where a
/// footpath meets the road).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kerb {
    /// The junction they cross at (None: between junctions).
    pub junction: Option<JunctionId>,
    /// The route node they cross at.
    pub node: NodeId,
    /// The legs (approaches) they cross, by their crossings (junctions).
    pub legs: Vec<ApproachId>,
    /// Between junctions: the piece of street they cross.
    pub street: Option<EdgeId>,
    /// Distance along the route where they step off the kerb, and where they
    /// are clear on the far side (mm).
    pub kerb_mm: i64,
    pub off_mm: i64,
    /// Where their body goes from kerb to far kerb (SYS-27 COL-01): corner
    /// to corner across each road, on the ground. Walked evenly between
    /// `kerb_mm` and `off_mm`.
    pub path: Vec<PosMm>,
}

impl Persist for Kerb {
    fn save(&self, e: &mut Enc) {
        e.tag("Kerb2");
        self.junction.save(e);
        self.node.save(e);
        self.legs.save(e);
        self.street.save(e);
        self.kerb_mm.save(e);
        self.off_mm.save(e);
        self.path.save(e);
        e.nl();
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        match d.tag()? {
            // Section 9 saves: junction crossings only, no body path. The
            // world rebuilds every walk from its route after loading.
            "Kerb" => {
                let junction: JunctionId = Persist::load(d)?;
                let legs = Persist::load(d)?;
                let kerb_mm = Persist::load(d)?;
                let off_mm = Persist::load(d)?;
                Ok(Kerb {
                    junction: Some(junction),
                    node: NodeId(0),
                    legs,
                    street: None,
                    kerb_mm,
                    off_mm,
                    path: Vec::new(),
                })
            }
            "Kerb2" => Ok(Kerb {
                junction: Persist::load(d)?,
                node: Persist::load(d)?,
                legs: Persist::load(d)?,
                street: Persist::load(d)?,
                kerb_mm: Persist::load(d)?,
                off_mm: Persist::load(d)?,
                path: Persist::load(d)?,
            }),
            t => Err(DecodeError(format!("bad kerb `{t}`"))),
        }
    }
}

/// Someone on foot whose walk takes them over a junction crossing.
///
/// Their distance along the route at `t` is `(t - start - waited) * speed`,
/// held at the kerb while they wait.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Walker {
    pub who: ResidentId,
    /// Walking together: a parent and the children with them share one
    /// party and wait and cross together.
    pub party: ResidentId,
    /// Millimetres per tick while walking.
    pub speed: i64,
    /// When they set off (the trip's departure).
    pub start: Tick,
    pub route_mm: i64,
    pub kerbs: Vec<Kerb>,
    /// The kerb they are heading for or waiting at; `kerbs.len()` once past
    /// them all.
    pub next: u32,
    /// Waiting at the kerb of `kerbs[next]` since `held_at`.
    pub held: bool,
    pub held_at: Tick,
    /// Time spent waiting so far, not counting the current wait.
    pub waited: Tick,
    /// Stamp of the pending step event; older events are ignored.
    pub step: u64,
    /// Why they are waiting, for the inspector.
    pub why: String,
    /// Stopped where they are, wherever that is (SYS-27 COL-02): hit by a
    /// vehicle and down in the road, or staying with someone who was. Held
    /// here (distance along the route) rather than at a kerb.
    pub down_mm: Option<i64>,
    /// They gave up waiting to cross between junctions and walk round to a
    /// junction to cross there (G1 decision 8). Their way from there on is
    /// laid out afresh from the side of the road they were on.
    pub replan: Option<Replan>,
}

/// A walk re-planned at a kerb between junctions: where they stood when
/// they gave up waiting, and the route node (by distance along the route)
/// from which their way is laid out again, starting on the side of the road
/// they were on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replan {
    /// Distance along the route and where on the ground they stood.
    pub from_mm: i64,
    pub from_pos: PosMm,
    /// Distance along the route of the node the new layout starts from.
    pub at_mm: i64,
    /// On the left of the way on from that node (false: on the right).
    pub left: bool,
    /// The junction they walk round to, and the road they gave up crossing.
    pub junction: JunctionId,
    pub street: EdgeId,
    /// When they gave up.
    pub at: Tick,
}
persist_struct!(Replan {
    from_mm,
    from_pos,
    at_mm,
    left,
    junction,
    street,
    at
});

impl Persist for Walker {
    fn save(&self, e: &mut Enc) {
        // Nobody stopped in the road and no re-plan: saved as before
        // (Sections 9 to 13); stopped in the road: as Sections 14 to 22.
        e.tag(if self.replan.is_some() {
            "Walker3"
        } else if self.down_mm.is_some() {
            "Walker2"
        } else {
            "Walker"
        });
        self.who.save(e);
        self.party.save(e);
        self.speed.save(e);
        self.start.save(e);
        self.route_mm.save(e);
        self.kerbs.save(e);
        self.next.save(e);
        self.held.save(e);
        self.held_at.save(e);
        self.waited.save(e);
        self.step.save(e);
        self.why.save(e);
        match &self.replan {
            Some(r) => {
                self.down_mm.save(e);
                r.save(e);
            }
            None => {
                if let Some(d) = self.down_mm {
                    d.save(e);
                }
            }
        }
        e.nl();
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        let v = match d.tag()? {
            "Walker" => 1,
            "Walker2" => 2,
            "Walker3" => 3,
            t => return Err(DecodeError(format!("bad walker record `{t}`"))),
        };
        let mut w = Walker {
            who: Persist::load(d)?,
            party: Persist::load(d)?,
            speed: Persist::load(d)?,
            start: Persist::load(d)?,
            route_mm: Persist::load(d)?,
            kerbs: Persist::load(d)?,
            next: Persist::load(d)?,
            held: Persist::load(d)?,
            held_at: Persist::load(d)?,
            waited: Persist::load(d)?,
            step: Persist::load(d)?,
            why: Persist::load(d)?,
            down_mm: None,
            replan: None,
        };
        match v {
            2 => w.down_mm = Some(Persist::load(d)?),
            3 => {
                w.down_mm = Persist::load(d)?;
                w.replan = Some(Persist::load(d)?);
            }
            _ => {}
        }
        Ok(w)
    }
}

impl Walker {
    /// The next kerb (or the end of the walk), or where they are stopped.
    pub fn cap_mm(&self) -> i64 {
        let c = self
            .kerbs
            .get(self.next as usize)
            .map(|k| k.kerb_mm)
            .unwrap_or(self.route_mm);
        match self.down_mm {
            Some(d) => c.min(d),
            None => c,
        }
    }
    /// Distance along the route at `t` (at the kerb while waiting).
    pub fn mm_at(&self, t: Tick) -> i64 {
        if self.held {
            return self.cap_mm();
        }
        let moving = t.saturating_sub(self.start + self.waited) as i64;
        (moving * self.speed).min(self.cap_mm())
    }
    /// When they reach `mm` along the route, walking from now on.
    pub fn time_to(&self, mm: i64) -> Tick {
        self.start + self.waited + ((mm + self.speed - 1) / self.speed).max(0) as Tick
    }
    pub fn kerb(&self) -> Option<&Kerb> {
        self.kerbs.get(self.next as usize)
    }
    /// Are they on the crossing of kerb `k` at `t`?
    pub fn on_crossing(&self, k: usize, t: Tick) -> bool {
        self.next as usize == k + 1 && !self.held && self.mm_at(t) < self.kerbs[k].off_mm
    }
}

/// A pedestrian crossing with its own lights at a junction without traffic
/// lights (a pelican): traffic goes until someone presses the button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WalkLight {
    /// Traffic may go; the red man shows.
    Traffic,
    /// Amber for traffic: stop.
    Amber,
    /// Red for traffic; the green man shows.
    Walk,
    /// Red for traffic while those already crossing finish; red man.
    Clear,
}
persist_unit_enum!(WalkLight {
    Traffic = 0,
    Amber = 1,
    Walk = 2,
    Clear = 3
});

impl WalkLight {
    pub fn label(self) -> &'static str {
        match self {
            WalkLight::Traffic => "traffic going (red man)",
            WalkLight::Amber => "amber for traffic",
            WalkLight::Walk => "green man",
            WalkLight::Clear => "clearing the crossing",
        }
    }
}

/// The signal crossings at one junction without traffic lights, run
/// together by one controller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pelican {
    pub junction: JunctionId,
    pub state: WalkLight,
    pub since: Tick,
    /// Stamp of the pending change; older ones are ignored.
    pub step: u64,
    pub pending: bool,
}
persist_struct!(Pelican {
    junction,
    state,
    since,
    step,
    pending
});

/// What one crossing has seen (cumulative).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CrossingStats {
    /// People who crossed.
    pub across: u64,
    /// Total and longest wait at the kerb (ticks).
    pub waited: Tick,
    pub longest: Tick,
    /// Times a vehicle gave way to people crossing or about to.
    pub gave_way: u64,
    /// Green-man stages shown (signal crossings).
    pub walk_stages: u64,
}
persist_struct!(CrossingStats {
    across,
    waited,
    longest,
    gave_way,
    walk_stages
});

/// Everyone on foot whose walk crosses a junction leg, and the pedestrian
/// lights at junctions without traffic lights.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Walkers {
    /// Crossings matter (vehicles, lights or signal crossings exist). Once
    /// on, stays on.
    pub tracking: bool,
    /// Sorted by who.
    pub walkers: Vec<Walker>,
    /// Sorted by junction.
    pub pelicans: Vec<Pelican>,
    /// Indexed by crossing id (grown as needed).
    pub stats: Vec<CrossingStats>,
    /// Derived: walkers with a kerb at each junction (indexed by junction;
    /// not saved, rebuilt on load).
    pub by_junction: Vec<Vec<ResidentId>>,
}

impl Persist for Walkers {
    fn save(&self, e: &mut Enc) {
        e.tag("Walkers");
        self.tracking.save(e);
        self.walkers.save(e);
        self.pelicans.save(e);
        self.stats.save(e);
        e.nl();
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        d.expect("Walkers")?;
        let mut w = Walkers {
            tracking: Persist::load(d)?,
            walkers: Persist::load(d)?,
            pelicans: Persist::load(d)?,
            stats: Persist::load(d)?,
            by_junction: Vec::new(),
        };
        w.reindex();
        Ok(w)
    }
}

impl Walkers {
    pub fn walker(&self, r: ResidentId) -> Option<&Walker> {
        self.walkers
            .binary_search_by_key(&r, |w| w.who)
            .ok()
            .map(|i| &self.walkers[i])
    }
    pub fn walker_mut(&mut self, r: ResidentId) -> Option<&mut Walker> {
        self.walkers
            .binary_search_by_key(&r, |w| w.who)
            .ok()
            .map(|i| &mut self.walkers[i])
    }
    /// Add or replace.
    pub fn put(&mut self, w: Walker) {
        self.unindex(w.who);
        let who = w.who;
        let js: Vec<JunctionId> = w.kerbs.iter().filter_map(|k| k.junction).collect();
        match self.walkers.binary_search_by_key(&w.who, |x| x.who) {
            Ok(i) => self.walkers[i] = w,
            Err(i) => self.walkers.insert(i, w),
        }
        self.index(who, &js);
    }
    pub fn remove(&mut self, r: ResidentId) -> Option<Walker> {
        let i = self.walkers.binary_search_by_key(&r, |w| w.who).ok()?;
        self.unindex(r);
        Some(self.walkers.remove(i))
    }
    /// Walkers with a kerb at `j`, in id order.
    pub fn at(&self, j: JunctionId) -> &[ResidentId] {
        self.by_junction
            .get(j.index())
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }
    fn index(&mut self, who: ResidentId, js: &[JunctionId]) {
        for j in js {
            if self.by_junction.len() <= j.index() {
                self.by_junction.resize_with(j.index() + 1, Vec::new);
            }
            let v = &mut self.by_junction[j.index()];
            if let Err(i) = v.binary_search(&who) {
                v.insert(i, who);
            }
        }
    }
    fn unindex(&mut self, who: ResidentId) {
        let Ok(i) = self.walkers.binary_search_by_key(&who, |w| w.who) else {
            return;
        };
        let js: Vec<JunctionId> = self.walkers[i]
            .kerbs
            .iter()
            .filter_map(|k| k.junction)
            .collect();
        for j in js {
            if let Some(v) = self.by_junction.get_mut(j.index()) {
                if let Ok(i) = v.binary_search(&who) {
                    v.remove(i);
                }
            }
        }
    }
    /// Rebuild the derived index (after loading).
    pub fn reindex(&mut self) {
        self.by_junction.clear();
        let all: Vec<(ResidentId, Vec<JunctionId>)> = self
            .walkers
            .iter()
            .map(|w| (w.who, w.kerbs.iter().filter_map(|k| k.junction).collect()))
            .collect();
        for (who, js) in all {
            self.index(who, &js);
        }
    }
    pub fn pelican(&self, j: JunctionId) -> Option<&Pelican> {
        self.pelicans
            .binary_search_by_key(&j, |p| p.junction)
            .ok()
            .map(|i| &self.pelicans[i])
    }
    pub fn pelican_mut(&mut self, j: JunctionId) -> Option<&mut Pelican> {
        self.pelicans
            .binary_search_by_key(&j, |p| p.junction)
            .ok()
            .map(|i| &mut self.pelicans[i])
    }
    pub fn stats(&self, c: CrossingId) -> CrossingStats {
        self.stats.get(c.index()).cloned().unwrap_or_default()
    }
    pub fn stats_mut(&mut self, c: CrossingId) -> &mut CrossingStats {
        if self.stats.len() <= c.index() {
            self.stats
                .resize_with(c.index() + 1, CrossingStats::default);
        }
        &mut self.stats[c.index()]
    }
}
