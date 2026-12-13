//! Junctions as editable objects (SYS-02 FD-24, T-30 G0 contract).
//!
//! A junction is any ground-level node where three or more vehicle arms meet.
//! Each arm is an approach; each ordered pair of different approaches is a
//! turning movement; each approach has a pedestrian crossing record. The
//! conflict graph lists pairs of movements whose paths cross or merge, for
//! modern English left-hand traffic.
//!
//! Records are persistent and keep their IDs when the network around them is
//! edited: approaches are matched by road and direction, movements by their
//! approaches, crossings by their approach. Removed records stay as
//! tombstones so IDs are never reused. Defaults (priority and Give Way) are
//! regenerated unless the player has edited the junction.
//!
//! Effects on traffic (yielding, queues, signals) arrive with vehicles in
//! SYS-10; G0 covers identity, the conflict graph and deterministic edits.

use crate::graph::{segment_crossing, EdgeKind, Graph};
use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, persist_unit_enum, PosMm};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    None,
    GiveWay,
    Stop,
}
persist_unit_enum!(Sign { None = 0, GiveWay = 1, Stop = 2 });

impl Sign {
    pub fn label(self) -> &'static str {
        match self {
            Sign::None => "priority (no sign)",
            Sign::GiveWay => "Give Way",
            Sign::Stop => "Stop",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    Left,
    Straight,
    Right,
}
persist_unit_enum!(Turn { Left = 0, Straight = 1, Right = 2 });

impl Turn {
    pub fn label(self) -> &'static str {
        match self {
            Turn::Left => "left",
            Turn::Straight => "straight on",
            Turn::Right => "right",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrossingKind {
    /// Lawful uncontrolled crossing (no markings).
    Unmarked,
    Zebra,
    Signal,
}
persist_unit_enum!(CrossingKind { Unmarked = 0, Zebra = 1, Signal = 2 });

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConflictKind {
    /// Paths cross inside the junction.
    Crossing,
    /// Paths join the same exit.
    Merging,
}
persist_unit_enum!(ConflictKind { Crossing = 0, Merging = 1 });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Junction {
    pub id: JunctionId,
    pub node: NodeId,
    /// Live approaches, ordered anticlockwise from east.
    pub approaches: Vec<ApproachId>,
    /// Set once the player edits a control; defaults are then left alone.
    pub manual: bool,
    pub removed: bool,
}
persist_struct!(Junction {
    id,
    node,
    approaches,
    manual,
    removed
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Approach {
    pub id: ApproachId,
    pub junction: JunctionId,
    /// Current incident edge (changes if the arm is split; the ID does not).
    pub edge: EdgeId,
    pub road: Option<RoadId>,
    /// Direction from the junction out along the arm, scaled to length 1000.
    pub dir: (i64, i64),
    pub priority: bool,
    pub sign: Sign,
    pub removed: bool,
}
persist_struct!(Approach {
    id,
    junction,
    edge,
    road,
    dir,
    priority,
    sign,
    removed
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Movement {
    pub id: MovementId,
    pub junction: JunctionId,
    pub from: ApproachId,
    pub to: ApproachId,
    pub turn: Turn,
    /// Player turn ban clears this.
    pub allowed: bool,
    pub removed: bool,
}
persist_struct!(Movement {
    id,
    junction,
    from,
    to,
    turn,
    allowed,
    removed
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Crossing {
    pub id: CrossingId,
    pub junction: JunctionId,
    pub approach: ApproachId,
    pub kind: CrossingKind,
    pub removed: bool,
}
persist_struct!(Crossing {
    id,
    junction,
    approach,
    kind,
    removed
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conflict {
    pub a: MovementId,
    pub b: MovementId,
    pub kind: ConflictKind,
}
persist_struct!(Conflict { a, b, kind });

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Junctions {
    pub junctions: Vec<Junction>,
    pub approaches: Vec<Approach>,
    pub movements: Vec<Movement>,
    pub crossings: Vec<Crossing>,
    /// Derived from geometry; sorted. Rebuilt on every refresh.
    pub conflicts: Vec<Conflict>,
}
persist_struct!(Junctions {
    junctions,
    approaches,
    movements,
    crossings,
    conflicts
});

/// Kinds that carry vehicles through a junction.
pub fn vehicle_arm(k: EdgeKind) -> bool {
    matches!(k, EdgeKind::Street | EdgeKind::ServiceLane)
}

pub fn unit(dx: i64, dy: i64) -> (i64, i64) {
    let l = ec_sim_core::isqrt((dx as i128 * dx as i128 + dy as i128 * dy as i128) as u128) as i64;
    if l == 0 {
        (1000, 0)
    } else {
        (dx * 1000 / l, dy * 1000 / l)
    }
}

/// Anticlockwise angular order starting from east (integer, no trig).
pub fn angle_key(d: (i64, i64)) -> impl Ord {
    let half = if d.1 > 0 || (d.1 == 0 && d.0 > 0) {
        0
    } else {
        1
    };
    (half, AngleWithin(d))
}

#[derive(PartialEq, Eq)]
struct AngleWithin((i64, i64));
impl PartialOrd for AngleWithin {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for AngleWithin {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        // a before b if b is anticlockwise of a (cross > 0).
        let c = self.0 .0 * o.0 .1 - self.0 .1 * o.0 .0;
        0.cmp(&c)
    }
}

fn dot(a: (i64, i64), b: (i64, i64)) -> i64 {
    a.0 * b.0 + a.1 * b.1
}

/// Turn made entering along `from` (driving towards the node) and leaving
/// along `to`. Straight within about 35 degrees.
pub fn classify(from: (i64, i64), to: (i64, i64)) -> Turn {
    let h = (-from.0, -from.1);
    if dot(h, to) > 820_000 {
        return Turn::Straight;
    }
    if h.0 * to.1 - h.1 * to.0 > 0 {
        Turn::Left
    } else {
        Turn::Right
    }
}

const PATH_R: i64 = 8; // metres out along each arm where paths start/end
const LANE_W: i64 = 2; // metres left of the centre line (left-hand traffic)

/// Entry and exit points (mm) of a movement's path through the junction.
fn path(centre: PosMm, from: (i64, i64), to: (i64, i64)) -> (PosMm, PosMm) {
    // Entering: heading h = -from; keep left => offset by left normal of h.
    let h = (-from.0, -from.1);
    let left_h = (-h.1, h.0);
    let left_out = (-to.1, to.0);
    let p = |d: (i64, i64), n: (i64, i64)| {
        PosMm::new(
            centre.x + d.0 * PATH_R + n.0 * LANE_W,
            centre.y + d.1 * PATH_R + n.1 * LANE_W,
            0,
        )
    };
    (p(from, left_h), p(to, left_out))
}

impl Junctions {
    pub fn approach(&self, a: ApproachId) -> &Approach {
        &self.approaches[a.index()]
    }
    pub fn junction_at(&self, n: NodeId) -> Option<&Junction> {
        self.junctions.iter().find(|j| j.node == n && !j.removed)
    }
    /// The live crossing over approach `a`.
    pub fn crossing_on(&self, a: ApproachId) -> Option<&Crossing> {
        self.crossings
            .iter()
            .find(|c| !c.removed && c.approach == a)
    }

    /// The legs (approaches) a person on foot crosses going through junction
    /// `j`, coming in along edge `ein` and leaving along `eout` (either may
    /// be a footpath rather than a road).
    ///
    /// They come in on the left of the way they are walking (keep left) and
    /// go round the junction that way, crossing each road in between; or
    /// they cross the road they came along first and go round the other way.
    /// Whichever crosses fewer roads; on a tie, fewer main-road legs; then
    /// the left-hand way. Integer only (no trigonometry).
    pub fn walk_legs(
        &self,
        g: &Graph,
        j: JunctionId,
        ein: EdgeId,
        eout: EdgeId,
    ) -> Vec<ApproachId> {
        let Some(jn) = self.junctions.get(j.index()).filter(|x| !x.removed) else {
            return vec![];
        };
        if ein == eout {
            return vec![];
        }
        let n = jn.node;
        let mut spokes: Vec<((i64, i64), EdgeId, Option<ApproachId>)> = jn
            .approaches
            .iter()
            .map(|a| {
                let ap = self.approach(*a);
                (ap.dir, ap.edge, Some(*a))
            })
            .collect();
        for e in [ein, eout] {
            if !spokes.iter().any(|s| s.1 == e) {
                let np = g.node(n).pos;
                let o = g.node(g.edge(e).other(n)).pos;
                spokes.push((unit(o.x - np.x, o.y - np.y), e, None));
            }
        }
        spokes.sort_by_key(|s| (angle_key(s.0), s.1));
        let k = spokes.len();
        let ia = spokes.iter().position(|s| s.1 == ein).unwrap();
        let ib = spokes.iter().position(|s| s.1 == eout).unwrap();
        // Round to the right (clockwise, from the left-hand kerb).
        let mut cw = Vec::new();
        let mut i = (ia + k - 1) % k;
        while i != ib {
            cw.extend(spokes[i].2);
            i = (i + k - 1) % k;
        }
        // Across the road they came along, then round to the left.
        let mut acw: Vec<ApproachId> = spokes[ia].2.into_iter().collect();
        let mut i = (ia + 1) % k;
        while i != ib {
            acw.extend(spokes[i].2);
            i = (i + 1) % k;
        }
        let main = |v: &[ApproachId]| v.iter().filter(|a| self.approach(**a).priority).count();
        if (acw.len(), main(&acw)) < (cw.len(), main(&cw)) {
            acw
        } else {
            cw
        }
    }

    pub fn live_movements(&self, j: JunctionId) -> impl Iterator<Item = &Movement> {
        self.movements
            .iter()
            .filter(move |m| m.junction == j && !m.removed)
    }

    fn set_defaults(&mut self, j: JunctionId) {
        let aps = self.junctions[j.index()].approaches.clone();
        // Main road: the pair of arms closest to opposite, preferring a pair on
        // the same road; ties go to lower IDs.
        let mut best: Option<((bool, i64), usize, usize)> = None;
        for i in 0..aps.len() {
            for k in i + 1..aps.len() {
                let (a, b) = (self.approach(aps[i]), self.approach(aps[k]));
                let same = a.road.is_some() && a.road == b.road;
                let key = (!same, dot(a.dir, b.dir));
                if best.as_ref().is_none_or(|(bk, _, _)| key < *bk) {
                    best = Some((key, i, k));
                }
            }
        }
        for (i, a) in aps.iter().enumerate() {
            let main = best.as_ref().is_some_and(|(_, x, y)| i == *x || i == *y);
            let ap = &mut self.approaches[a.index()];
            ap.priority = main;
            ap.sign = if main { Sign::None } else { Sign::GiveWay };
        }
    }

    /// Bring junction records in line with the graph. Deterministic; keeps
    /// IDs of everything that still exists.
    pub fn refresh(&mut self, g: &Graph) {
        for n in &g.nodes {
            let mut arms: Vec<(EdgeId, Option<RoadId>, (i64, i64))> = if n.pos.z == 0 {
                g.adjacency[n.id.index()]
                    .iter()
                    .map(|e| g.edge(*e))
                    .filter(|e| !e.removed && vehicle_arm(e.kind))
                    .map(|e| {
                        let o = g.node(e.other(n.id)).pos;
                        (e.id, e.road, unit(o.x - n.pos.x, o.y - n.pos.y))
                    })
                    .collect()
            } else {
                vec![]
            };
            arms.sort_by_key(|a| (angle_key(a.2), a.0));
            let existing = self.junctions.iter().position(|j| j.node == n.id);
            if arms.len() < 3 {
                if let Some(ji) = existing {
                    if !self.junctions[ji].removed {
                        self.retire(JunctionId(ji as u32));
                    }
                }
                continue;
            }
            let jid = match existing {
                Some(ji) => {
                    // Back after being retired: its old arms are gone, so
                    // the new ones get the automatic defaults (it used to
                    // keep `manual`, leaving every new arm on Give Way).
                    if self.junctions[ji].removed {
                        self.junctions[ji].manual = false;
                    }
                    self.junctions[ji].removed = false;
                    JunctionId(ji as u32)
                }
                None => {
                    let id = JunctionId(self.junctions.len() as u32);
                    self.junctions.push(Junction {
                        id,
                        node: n.id,
                        approaches: vec![],
                        manual: false,
                        removed: false,
                    });
                    id
                }
            };
            // Match arms to approach records (by road and direction, then edge).
            let old: Vec<ApproachId> = self
                .approaches
                .iter()
                .filter(|a| a.junction == jid && !a.removed)
                .map(|a| a.id)
                .collect();
            let mut used = vec![false; old.len()];
            let mut live = Vec::new();
            let mut added = false;
            for (edge, road, dir) in &arms {
                let hit = old.iter().enumerate().position(|(i, a)| {
                    let a = &self.approaches[a.index()];
                    !used[i]
                        && ((a.road.is_some() && a.road == *road && dot(a.dir, *dir) > 966_000)
                            || a.edge == *edge)
                });
                let id = match hit {
                    Some(i) => {
                        used[i] = true;
                        let ap = &mut self.approaches[old[i].index()];
                        ap.edge = *edge;
                        ap.dir = *dir;
                        ap.road = *road;
                        old[i]
                    }
                    None => {
                        added = true;
                        let id = ApproachId(self.approaches.len() as u32);
                        self.approaches.push(Approach {
                            id,
                            junction: jid,
                            edge: *edge,
                            road: *road,
                            dir: *dir,
                            priority: false,
                            sign: Sign::GiveWay,
                            removed: false,
                        });
                        id
                    }
                };
                live.push(id);
            }
            for (i, a) in old.iter().enumerate() {
                if !used[i] {
                    self.approaches[a.index()].removed = true;
                }
            }
            let changed =
                added || used.iter().any(|u| !u) || self.junctions[jid.index()].approaches != live;
            self.junctions[jid.index()].approaches = live.clone();
            // Movements for each ordered pair; crossings for each approach.
            for m in self.movements.iter_mut().filter(|m| m.junction == jid) {
                m.removed = !(live.contains(&m.from) && live.contains(&m.to));
            }
            for &f in &live {
                for &t in &live {
                    if f == t {
                        continue;
                    }
                    let turn = classify(self.approach(f).dir, self.approach(t).dir);
                    match self.movements.iter().position(|m| m.from == f && m.to == t) {
                        Some(mi) => self.movements[mi].turn = turn,
                        None => {
                            let id = MovementId(self.movements.len() as u32);
                            self.movements.push(Movement {
                                id,
                                junction: jid,
                                from: f,
                                to: t,
                                turn,
                                allowed: true,
                                removed: false,
                            });
                        }
                    }
                }
            }
            for c in self.crossings.iter_mut().filter(|c| c.junction == jid) {
                c.removed = !live.contains(&c.approach);
            }
            for &a in &live {
                if !self.crossings.iter().any(|c| c.approach == a) {
                    let id = CrossingId(self.crossings.len() as u32);
                    self.crossings.push(Crossing {
                        id,
                        junction: jid,
                        approach: a,
                        kind: CrossingKind::Unmarked,
                        removed: false,
                    });
                }
            }
            if changed && !self.junctions[jid.index()].manual {
                self.set_defaults(jid);
            }
        }
        self.rebuild_conflicts(g);
    }

    fn retire(&mut self, j: JunctionId) {
        self.junctions[j.index()].removed = true;
        self.junctions[j.index()].approaches.clear();
        for a in self.approaches.iter_mut().filter(|a| a.junction == j) {
            a.removed = true;
        }
        for m in self.movements.iter_mut().filter(|m| m.junction == j) {
            m.removed = true;
        }
        for c in self.crossings.iter_mut().filter(|c| c.junction == j) {
            c.removed = true;
        }
    }

    fn rebuild_conflicts(&mut self, g: &Graph) {
        let mut out = Vec::new();
        for j in self.junctions.iter().filter(|j| !j.removed) {
            let centre = g.node(j.node).pos;
            let ms: Vec<&Movement> = self.live_movements(j.id).collect();
            for i in 0..ms.len() {
                for k in i + 1..ms.len() {
                    let (a, b) = (ms[i], ms[k]);
                    if a.from == b.from {
                        continue; // diverging from one approach: no conflict
                    }
                    let kind = if a.to == b.to {
                        Some(ConflictKind::Merging)
                    } else {
                        let (a1, a2) =
                            path(centre, self.approach(a.from).dir, self.approach(a.to).dir);
                        let (b1, b2) =
                            path(centre, self.approach(b.from).dir, self.approach(b.to).dir);
                        segment_crossing(a1, a2, b1, b2).map(|_| ConflictKind::Crossing)
                    };
                    if let Some(kind) = kind {
                        out.push(Conflict {
                            a: a.id,
                            b: b.id,
                            kind,
                        });
                    }
                }
            }
        }
        out.sort_by_key(|c| (c.a, c.b));
        self.conflicts = out;
    }

    /// Conflicts involving one movement.
    pub fn conflicts_of(&self, m: MovementId) -> impl Iterator<Item = &Conflict> {
        self.conflicts.iter().filter(move |c| c.a == m || c.b == m)
    }
}

impl Junctions {
    /// Player edit: set the sign on one approach. The junction keeps manual
    /// controls from then on.
    pub fn set_sign(&mut self, a: ApproachId, sign: Sign) -> Result<String, String> {
        let ap = self
            .approaches
            .get(a.index())
            .filter(|ap| !ap.removed)
            .ok_or_else(|| format!("{a} is not a current approach"))?;
        let j = ap.junction;
        let ap = &mut self.approaches[a.index()];
        ap.sign = sign;
        ap.priority = sign == Sign::None;
        self.junctions[j.index()].manual = true;
        Ok(format!("{a} at {j}: {}", sign.label()))
    }

    pub fn set_crossing(&mut self, c: CrossingId, kind: CrossingKind) -> Result<String, String> {
        let x = self
            .crossings
            .get(c.index())
            .filter(|x| !x.removed)
            .ok_or_else(|| format!("{c} is not a current crossing"))?;
        let j = x.junction;
        self.crossings[c.index()].kind = kind;
        self.junctions[j.index()].manual = true;
        Ok(format!(
            "{c} at {j}: {}",
            match kind {
                CrossingKind::Unmarked => "unmarked crossing",
                CrossingKind::Zebra => "zebra crossing",
                CrossingKind::Signal => "signal-controlled crossing",
            }
        ))
    }

    /// Allow or ban one turn. At least one way out of every approach stays
    /// allowed (a vehicle cannot turn back at the stop line).
    pub fn set_allowed(&mut self, m: MovementId, allowed: bool) -> Result<String, String> {
        let mv = self
            .movements
            .get(m.index())
            .filter(|x| !x.removed)
            .ok_or_else(|| format!("{m} is not a current turn"))?
            .clone();
        if mv.allowed == allowed {
            return Err(format!(
                "that turn is already {}",
                if allowed { "allowed" } else { "banned" }
            ));
        }
        if !allowed
            && !self
                .live_movements(mv.junction)
                .any(|x| x.from == mv.from && x.id != m && x.allowed)
        {
            return Err("that is the last way out of this approach".into());
        }
        self.movements[m.index()].allowed = allowed;
        self.junctions[mv.junction.index()].manual = true;
        Ok(format!(
            "{} turn {} at {}",
            mv.turn.label(),
            if allowed { "allowed" } else { "banned" },
            mv.junction
        ))
    }

    /// Back to automatic defaults: main-road priority, Give Way elsewhere,
    /// unmarked crossings, every turn allowed.
    pub fn reset(&mut self, j: JunctionId) -> Result<String, String> {
        if self.junctions.get(j.index()).is_none_or(|x| x.removed) {
            return Err(format!("{j} is not a current junction"));
        }
        self.junctions[j.index()].manual = false;
        self.set_defaults(j);
        for c in self.crossings.iter_mut().filter(|c| c.junction == j) {
            c.kind = CrossingKind::Unmarked;
        }
        for m in self.movements.iter_mut().filter(|m| m.junction == j) {
            m.allowed = true;
        }
        Ok(format!("{j} reset to automatic controls"))
    }
}
