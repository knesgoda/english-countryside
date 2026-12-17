//! Bodies on the ground (SYS-27 COL-01, T-31 G1): where people, dogs and
//! vehicles physically are, not just how far along their route.
//!
//! - Vehicles keep left: their centre is `LANE_MM` left of the road's centre
//!   line, and their body is a box from the rear to the front (`mm` along the
//!   route is the front).
//! - People walk on the pavement, `PAVE_MM` from the centre line, on one side
//!   of each street. Which side, and where they cross, is planned for the
//!   whole walk (`walk_plan`): as few roads crossed as possible, crossing at
//!   junctions rather than between them where that costs no more. They cross
//!   between junctions only where they must (their door is on the other side,
//!   or a footpath meets the road on the other side).
//! - At a node they go round the corner between two roads, and across each
//!   road they cross from corner to corner. The crossing is walked evenly
//!   between the kerb and the far kerb (`Kerb::path`), which is at least as
//!   long on the route as it is on the ground.
//! - A dog on a lead walks just behind its person.
//!
//! Heights come from the network (bridges and their ramps), so a body on a
//! bridge is above one on the road beneath it.
//!
//! Walking time is still measured along the route: the body is placed on the
//! ground from the distance walked, so walks take exactly as long as before.

use crate::geo::{angle_key, unit, EdgeKind};
use crate::model::*;
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::{PosMm, Route, Tick};

/// Vehicle centre left of the centre line (keep left; as junction paths).
pub const LANE_MM: i64 = 2_000;
/// Edge of the carriageway (the kerb line) from the centre line.
pub const KERB_EDGE_MM: i64 = 3_500;
/// Where people walk on the pavement, from the centre line.
pub const PAVE_MM: i64 = 4_500;
/// A service lane has no pavement: its edge.
pub const SERVICE_EDGE_MM: i64 = 3_000;
/// A dog on a lead is this far behind its person.
pub const LEAD_MM: i64 = 700;
/// Body sizes: people and dogs are discs, vehicles boxes.
pub const ADULT_R_MM: i64 = 300;
pub const CHILD_R_MM: i64 = 250;
pub const DOG_R_MM: i64 = 250;
pub const CAR_LEN_MM: i64 = 4_200;
pub const CAR_W_MM: i64 = 1_800;
pub const BUS_LEN_MM: i64 = 11_000;
pub const BUS_W_MM: i64 = 2_500;
/// Bodies whose heights differ by this much are on different levels (a
/// bridge deck is 5 m up; two ways that cross need 4.5 m).
pub const LAYER_MM: i64 = 2_500;
/// A corner is never further than this from its node.
pub const CORNER_MAX_MM: i64 = 12_000;
/// The least kerb-to-kerb window on the route (Section 9's 3 m each side).
pub const KERB_BACK_MM: i64 = 3_000;

pub(crate) fn cross(a: (i64, i64), b: (i64, i64)) -> i64 {
    a.0 * b.1 - a.1 * b.0
}

/// Unit-1000 left normal of a heading.
pub(crate) fn left_of(h: (i64, i64)) -> (i64, i64) {
    (-h.1, h.0)
}

/// Pavement (or lane) offset of a way of this kind from its centre line.
pub fn pave_offset(k: EdgeKind) -> i64 {
    match k {
        EdgeKind::Street => PAVE_MM,
        EdgeKind::ServiceLane => SERVICE_EDGE_MM,
        _ => 0,
    }
}

fn lane_offset(k: EdgeKind) -> i64 {
    match k {
        EdgeKind::Street => LANE_MM,
        _ => 0,
    }
}

/// Does crossing a way of this kind mean crossing a road?
fn is_road(k: EdgeKind) -> bool {
    matches!(k, EdgeKind::Street | EdgeKind::ServiceLane)
}

/// The corner between spoke `u1` and the next spoke anticlockwise `u2`
/// (directions out from node `c`, length 1000): where the line `o1` to the
/// anticlockwise side of `u1` meets the line `o2` to the clockwise side of
/// `u2`. Nearly straight on: the point `o1` to the left of `u1`.
pub(crate) fn corner(c: PosMm, u1: (i64, i64), o1: i64, u2: (i64, i64), o2: i64) -> PosMm {
    let s = cross(u1, u2) as i128;
    let (x, y) = if s.abs() < 170_000 {
        if u1.0 * u2.0 + u1.1 * u2.1 < 0 {
            // Straight through: the offset line on that side.
            let n = left_of(u1);
            let o = (o1 + o2) / 2;
            (n.0 * o / 1000, n.1 * o / 1000)
        } else {
            // Doubling back: out along the middle of the two.
            let (mx, my) = unit(u1.0 + u2.0, u1.1 + u2.1);
            (mx * CORNER_MAX_MM / 1000, my * CORNER_MAX_MM / 1000)
        }
    } else {
        let px = (o2 as i128 * u1.0 as i128 + o1 as i128 * u2.0 as i128) * 1000 / s;
        let py = (o2 as i128 * u1.1 as i128 + o1 as i128 * u2.1 as i128) * 1000 / s;
        (px as i64, py as i64)
    };
    let l = ec_sim_core::isqrt((x as i128 * x as i128 + y as i128 * y as i128) as u128) as i64;
    let (x, y) = if l > CORNER_MAX_MM {
        (x * CORNER_MAX_MM / l, y * CORNER_MAX_MM / l)
    } else {
        (x, y)
    };
    PosMm::new(c.x + x, c.y + y, c.z)
}

/// Is corner `c` (between spokes `c` and `c + 1`) no corner at all: the
/// pavement going straight on past a junction with no road on that side?
/// The same test `corner` makes.
fn straight_on(sp: &[Spoke], c: usize) -> bool {
    let (a, b) = (sp[c].dir, sp[(c + 1) % sp.len()].dir);
    cross(a, b).abs() < 170_000 && a.0 * b.0 + a.1 * b.1 < 0
}

/// One way out of a node, as seen by someone on foot.
#[derive(Clone, Debug)]
pub struct Spoke {
    pub dir: (i64, i64),
    pub edge: EdgeId,
    /// The junction leg, at a junction.
    pub approach: Option<ApproachId>,
    /// A main-road leg.
    pub main: bool,
    /// Crossing it means crossing a road.
    pub road: bool,
    /// Its pavement line from its centre line.
    pub off: i64,
}

/// One way round a node: from corner `c0` (corner `c` is between spoke `c`
/// and the next anticlockwise), across `count` spokes, clockwise (leaving
/// on the left of the way they go) or anticlockwise (on the right).
#[derive(Clone, Copy, Debug)]
struct Way {
    k: usize,
    c0: usize,
    count: usize,
    acw: bool,
}

impl Way {
    /// The spokes crossed, in order.
    fn crossed(self) -> impl Iterator<Item = usize> {
        let Way { k, c0, acw, .. } = self;
        (0..self.count).map(move |j| {
            if acw {
                (c0 + 1 + j) % k
            } else {
                (c0 + k - j) % k
            }
        })
    }
    /// The corners visited, in order (one more than the spokes crossed).
    fn corners(self) -> impl Iterator<Item = usize> {
        let Way { k, c0, acw, .. } = self;
        (0..=self.count).map(move |j| if acw { (c0 + j) % k } else { (c0 + k - j) % k })
    }
    fn out_left(self) -> bool {
        !self.acw
    }
}

/// The two ways round a node of `k` spokes, in by spoke `ia` (on its left
/// or right) and out by spoke `ib`: clockwise across `c0, c0-1, ...` to the
/// corner on the left of the way out, or anticlockwise across `c0+1, ...`
/// to the corner on its right.
fn ways(k: usize, ia: usize, ib: usize, in_left: bool) -> [Way; 2] {
    // All indices are below k, so one or two subtractions wrap them.
    let wrap = |mut x: usize| {
        while x >= k {
            x -= k;
        }
        x
    };
    let c0 = if !in_left {
        ia
    } else if ia == 0 {
        k - 1
    } else {
        ia - 1
    };
    [
        Way {
            k,
            c0,
            count: wrap(c0 + k - ib),
            acw: false,
        },
        Way {
            k,
            c0,
            count: wrap(ib + 2 * k - c0 - 1),
            acw: true,
        },
    ]
}

/// Where a node's spokes sit in a walk's list of them.
#[derive(Clone, Copy, Debug)]
struct NodeSpokes {
    start: usize,
    k: usize,
    ia: usize,
    ib: usize,
    /// Directions filled in.
    dirs: bool,
}

/// Cost of a way: roads crossed, of those between junctions, main-road legs.
type Cost = (u32, u32, u32);

/// Walk layouts remembered at most (a few thousand distinct walks is a
/// busy town).
const KERB_CACHE_MAX: usize = 50_000;

fn add(a: Cost, b: Cost) -> Cost {
    (a.0 + b.0, a.1 + b.1, a.2 + b.2)
}

/// Side of the way they walk, on a street: 0 left, 1 right; 2 not on a
/// street (footpath, yard).
const LEFT: usize = 0;
const RIGHT: usize = 1;
const OFF: usize = 2;

/// A walk laid out on the ground.
#[derive(Clone, Debug, Default)]
pub struct WalkPlan {
    /// Where they cross roads, in order.
    pub kerbs: Vec<Kerb>,
    /// Body position by distance along the route: (mm, point), in order.
    pub knots: Vec<(i64, PosMm)>,
}

impl World {
    fn is_street_edge(&self, e: EdgeId) -> bool {
        self.graph.edge(e).kind == EdgeKind::Street
    }

    fn spoke(&self, n: NodeId, e: EdgeId) -> Spoke {
        let ed = self.graph.edge(e);
        let p = self.graph.node(n).pos;
        let o = self.graph.node(ed.other(n)).pos;
        Spoke {
            dir: unit(o.x - p.x, o.y - p.y),
            edge: e,
            approach: None,
            main: false,
            road: is_road(ed.kind),
            off: pave_offset(ed.kind),
        }
    }

    /// The ways out of node `n` that matter to someone walking through it
    /// from `ein` to `eout`, anticlockwise from east: at a junction its legs,
    /// elsewhere the roads there; plus the ways they come and go by. Empty
    /// where no road meets (nothing to go round or cross).
    pub fn walk_spokes(&self, n: NodeId, ein: EdgeId, eout: EdgeId) -> Vec<Spoke> {
        let mut out: Vec<Spoke> = Vec::new();
        if let Some(j) = self.junctions.junction_at(n) {
            for a in &j.approaches {
                let ap = self.junctions.approach(*a);
                let kind = self.graph.edge(ap.edge).kind;
                out.push(Spoke {
                    dir: ap.dir,
                    edge: ap.edge,
                    approach: Some(*a),
                    main: ap.priority,
                    road: is_road(kind),
                    off: pave_offset(kind),
                });
            }
        } else {
            for e in &self.graph.adjacency[n.index()] {
                let ed = self.graph.edge(*e);
                if !ed.removed && is_road(ed.kind) {
                    out.push(self.spoke(n, *e));
                }
            }
        }
        if out.is_empty() {
            return out;
        }
        for e in [ein, eout] {
            if !out.iter().any(|s| s.edge == e) {
                let mut s = self.spoke(n, e);
                // A way they walk along is never one they cross.
                s.road = false;
                out.push(s);
            }
        }
        out.sort_by_key(|s| (angle_key(s.dir), s.edge));
        out
    }

    /// As `walk_spokes`, onto the end of `out`: the first, how many, and
    /// the ways in and out among them. Where only the ways in and out meet
    /// (most nodes along a street) their order round the node needs no
    /// directions, which are left to be filled in only if a corner there is
    /// wanted (`fill_dirs`).
    fn push_walk_spokes(
        &self,
        n: NodeId,
        junction: bool,
        ein: EdgeId,
        eout: EdgeId,
        out: &mut Vec<Spoke>,
    ) -> Option<NodeSpokes> {
        let start = out.len();
        if !junction {
            let mut roads = 0;
            let (mut rin, mut rout, mut other) = (false, false, false);
            for e in &self.graph.adjacency[n.index()] {
                let ed = self.graph.edge(*e);
                if ed.removed || !is_road(ed.kind) {
                    continue;
                }
                roads += 1;
                if *e == ein {
                    rin = true;
                } else if *e == eout {
                    rout = true;
                } else {
                    other = true;
                }
            }
            if roads == 0 {
                return None;
            }
            if !other {
                for (e, road) in [(ein, rin), (eout, rout)] {
                    out.push(Spoke {
                        dir: (0, 0),
                        edge: e,
                        approach: None,
                        main: false,
                        road,
                        off: pave_offset(self.graph.edge(e).kind),
                    });
                }
                return Some(NodeSpokes {
                    start,
                    k: 2,
                    ia: 0,
                    ib: 1,
                    dirs: false,
                });
            }
        }
        let sp = self.walk_spokes(n, ein, eout);
        if sp.is_empty() {
            return None;
        }
        let ia = sp.iter().position(|x| x.edge == ein).unwrap();
        let ib = sp.iter().position(|x| x.edge == eout).unwrap();
        let k = sp.len();
        out.extend(sp);
        Some(NodeSpokes {
            start,
            k,
            ia,
            ib,
            dirs: true,
        })
    }

    fn fill_dirs(&self, n: NodeId, sp: &mut [Spoke]) {
        let p = self.graph.node(n).pos;
        for s in sp {
            let o = self.graph.node(self.graph.edge(s.edge).other(n)).pos;
            s.dir = unit(o.x - p.x, o.y - p.y);
        }
    }

    fn corner_at(&self, n: NodeId, sp: &[Spoke], c: usize) -> PosMm {
        let k = sp.len();
        let (a, b) = (&sp[c], &sp[(c + 1) % k]);
        corner(self.graph.node(n).pos, a.dir, a.off, b.dir, b.off)
    }

    /// The points a walk over spokes `crossed` goes through, from corner to
    /// corner (`corners`, one more than `crossed`; spoke `crossed[i]` lies
    /// between `corners[i]` and `corners[i + 1]`). A corner that is no
    /// corner, the pavement going straight on past a junction with no road
    /// on that side, stands level with the far kerb of each arm crossed from
    /// it: the crossing goes over the arm's mouth, not slant through the
    /// junction where traffic turning between the other arms goes (found by
    /// the T-15 scale runs, where most junctions are T-junctions).
    fn crossing_points(
        &self,
        n: NodeId,
        sp: &[Spoke],
        corners: &[usize],
        crossed: &[usize],
    ) -> Vec<PosMm> {
        let c = self.graph.node(n).pos;
        let at: Vec<PosMm> = corners.iter().map(|&x| self.corner_at(n, sp, x)).collect();
        let along = |p: PosMm, u: (i64, i64)| ((p.x - c.x) * u.0 + (p.y - c.y) * u.1) / 1000;
        // Corner `i` moved out along spoke `x` until level with corner `o`.
        let level = |i: usize, x: usize, o: usize| -> PosMm {
            let u = sp[x].dir;
            let d = along(at[o], u) - along(at[i], u);
            if d <= 0 {
                return at[i];
            }
            PosMm::new(at[i].x + u.0 * d / 1000, at[i].y + u.1 * d / 1000, at[i].z)
        };
        let mut pts = Vec::with_capacity(at.len() + 1);
        for i in 0..at.len() {
            if !straight_on(sp, corners[i]) {
                pts.push(at[i]);
                continue;
            }
            if i > 0 {
                pts.push(level(i, crossed[i - 1], i - 1));
            }
            if i < crossed.len() {
                let p = level(i, crossed[i], i + 1);
                if pts.last() != Some(&p) {
                    pts.push(p);
                }
            }
        }
        pts
    }

    /// Lay out a walk along `route`: which side of each street, where they
    /// cross, and where their body is along the way.
    pub fn walk_plan(&self, route: &Route) -> WalkPlan {
        self.lay_out_walk(route, true, None)
    }

    /// Lay out a walk. `start`: given (after giving up crossing between
    /// junctions, G1 decision 8), the side of the first street they start
    /// on; they then cross between junctions only where nothing else will
    /// do, and may cross the road they turn back on at a junction.
    fn lay_out_walk(&self, route: &Route, with_knots: bool, start: Option<usize>) -> WalkPlan {
        let mid_first = start.is_some();
        let nodes = &route.nodes;
        let edges = &route.edges;
        let k = edges.len();
        let mut plan = WalkPlan::default();
        if k == 0 {
            if let Some(n) = nodes.first() {
                plan.knots.push((0, self.graph.node(*n).pos));
            }
            return plan;
        }
        // The ways out of each node on the way (none where no road meets,
        // or where they double back), with the way in and the way out; and
        // the junction there, if any.
        let mut flat: Vec<Spoke> = Vec::with_capacity(2 * k);
        let mut at: Vec<Option<NodeSpokes>> = Vec::with_capacity(k);
        let mut jn: Vec<Option<JunctionId>> = Vec::with_capacity(k);
        at.push(None);
        jn.push(None);
        for i in 1..k {
            let (ein, eout) = (edges[i - 1], edges[i]);
            let j = self.junctions.junction_at(nodes[i]).map(|j| j.id);
            jn.push(j);
            if ein == eout {
                // Turning back: at a junction, after giving up crossing
                // between junctions, they may cross the road there.
                let cross_back = mid_first && j.is_some() && self.is_street_edge(ein);
                at.push(if cross_back {
                    self.push_walk_spokes(nodes[i], true, ein, eout, &mut flat)
                } else {
                    None
                });
                continue;
            }
            at.push(self.push_walk_spokes(nodes[i], j.is_some(), ein, eout, &mut flat));
        }
        const INF: Option<(Cost, usize, usize)> = None;
        // best[i][s]: cheapest way to be on edge i on side s, with the side
        // on edge i-1 and the way taken at node i.
        let mut best: Vec<[Option<(Cost, usize, usize)>; 3]> = vec![[INF; 3]; k];
        if let Some(s0) = start.filter(|s| *s != OFF && self.is_street_edge(edges[0])) {
            best[0][s0] = Some(((0, 0, 0), s0, 0));
        } else if self.is_street_edge(edges[0]) {
            best[0][LEFT] = Some(((0, 0, 0), LEFT, 0));
            best[0][RIGHT] = Some(((0, 0, 0), RIGHT, 0));
        } else {
            best[0][OFF] = Some(((0, 0, 0), OFF, 0));
        }
        for i in 1..k {
            let (ein, eout) = (edges[i - 1], edges[i]);
            let out_street = self.is_street_edge(eout);
            let junction = jn[i].is_some();
            for s in [LEFT, RIGHT, OFF] {
                let Some((c, _, _)) = best[i - 1][s] else {
                    continue;
                };
                let Some(ns) = at[i] else {
                    // No road here: same side (or none); doubling back
                    // turns their left into their right.
                    let s2 = if !out_street {
                        OFF
                    } else if ein == eout && s != OFF {
                        1 - s
                    } else if s == OFF {
                        LEFT
                    } else {
                        s
                    };
                    relax(&mut best[i][s2], (c, s, 0), mid_first);
                    continue;
                };
                let sp = &flat[ns.start..ns.start + ns.k];
                if ein == eout {
                    // Turning back at a junction: keep to the same pavement
                    // (their left becomes their right), or cross the road.
                    if s == OFF {
                        relax(&mut best[i][LEFT], (c, s, 0), mid_first);
                        continue;
                    }
                    relax(&mut best[i][1 - s], (c, s, 0), mid_first);
                    let leg = &sp[ns.ia];
                    let cost = add(c, (1, 0, leg.main as u32));
                    relax(&mut best[i][s], (cost, s, 1), mid_first);
                    continue;
                }
                if !ns.dirs {
                    // Only the ways in and out meet here: keep to the left
                    // (way 0) or the right (way 1) of the way out, crossing
                    // the way in to change sides.
                    let cross = if sp[0].road { (1, 1, 0) } else { (0, 0, 0) };
                    for (wi, to) in [(0, LEFT), (1, RIGHT)] {
                        let changes = (s == RIGHT) != (to == RIGHT);
                        let s2 = if out_street { to } else { OFF };
                        let cost = if changes { add(c, cross) } else { c };
                        relax(&mut best[i][s2], (cost, s, wi), mid_first);
                    }
                    continue;
                }
                for (wi, w) in ways(ns.k, ns.ia, ns.ib, s != RIGHT).iter().enumerate() {
                    let mut cost = (0, 0, 0);
                    for x in w.crossed() {
                        if sp[x].road {
                            cost.0 += 1;
                            if junction {
                                cost.2 += sp[x].main as u32;
                            } else {
                                cost.1 += 1;
                            }
                        }
                    }
                    let s2 = if !out_street {
                        OFF
                    } else if w.out_left() {
                        LEFT
                    } else {
                        RIGHT
                    };
                    relax(&mut best[i][s2], (add(c, cost), s, wi), mid_first);
                }
            }
        }
        // Cheapest finish, then back to the start.
        let mut s = [LEFT, RIGHT, OFF]
            .into_iter()
            .filter(|s| best[k - 1][*s].is_some())
            .min_by_key(|s| order(best[k - 1][*s].unwrap().0, mid_first))
            .unwrap_or(OFF);
        let mut side = vec![OFF; k];
        let mut way = vec![0usize; k];
        for i in (0..k).rev() {
            side[i] = s;
            let (_, prev, wi) = best[i][s].unwrap();
            way[i] = wi;
            s = prev;
        }
        // Lay it out.
        let len = route.length_mm;
        let ends = |i: usize, at: NodeId, toward: NodeId, s: usize| -> PosMm {
            let p = self.graph.node(at).pos;
            if s == OFF {
                return p;
            }
            let q = self.graph.node(toward).pos;
            let h = if i == 0 {
                unit(q.x - p.x, q.y - p.y)
            } else {
                unit(p.x - q.x, p.y - q.y)
            };
            let l = left_of(h);
            let sign = if s == LEFT { 1 } else { -1 };
            PosMm::new(
                p.x + sign * l.0 * PAVE_MM / 1000,
                p.y + sign * l.1 * PAVE_MM / 1000,
                p.z,
            )
        };
        if with_knots {
            plan.knots.push((0, ends(0, nodes[0], nodes[1], side[0])));
        }
        let mut cum = 0i64;
        let mut floor = 0i64;
        // Knots up to the end of the last crossing (kept by `to_kerb`).
        let mut crossed_to = plan.knots.len();
        for i in 1..k {
            cum += self.graph.edge(edges[i - 1]).length_mm;
            let n = nodes[i];
            let Some(ns) = at[i] else {
                // Off the streets (a footpath, a footbridge): on the way
                // itself, at its height.
                if with_knots && side[i - 1] == OFF && edges[i - 1] != edges[i] {
                    let at = cum.max(floor);
                    node_knot(&mut plan.knots, cum, floor, self.graph.node(n).pos);
                    floor = at;
                }
                continue;
            };
            if edges[i - 1] == edges[i] {
                // Turning back at a junction (see above).
                let sp = &flat[ns.start..ns.start + ns.k];
                let in_left = side[i - 1] != RIGHT;
                let ia = ns.ia;
                let c0 = if in_left { (ia + ns.k - 1) % ns.k } else { ia };
                let at = cum.max(floor);
                if way[i] == 0 {
                    if with_knots {
                        node_knot(&mut plan.knots, cum, floor, self.corner_at(n, sp, c0));
                    }
                    floor = at;
                    continue;
                }
                let c1 = if in_left { ia } else { (ia + ns.k - 1) % ns.k };
                let pts = self.crossing_points(n, sp, &[c0, c1], &[ia]);
                let ground = pts[0].dist_mm(pts[1]);
                let half = KERB_BACK_MM.max(ground / 2);
                let kerb_mm = (cum - half).max(floor).min(len);
                let off_mm = (cum + half).min(len).max(kerb_mm);
                if with_knots {
                    to_kerb(&mut plan.knots, crossed_to, kerb_mm);
                    plan.knots.push((kerb_mm, pts[0]));
                    plan.knots.push((off_mm, pts[1]));
                    crossed_to = plan.knots.len();
                }
                floor = off_mm;
                plan.kerbs.push(Kerb {
                    junction: jn[i],
                    node: n,
                    legs: sp[ia].approach.into_iter().collect(),
                    street: None,
                    kerb_mm,
                    off_mm,
                    path: pts,
                });
                continue;
            }
            let w = ways(ns.k, ns.ia, ns.ib, side[i - 1] != RIGHT)[way[i]];
            if (w.count > 0 || with_knots) && !ns.dirs {
                self.fill_dirs(n, &mut flat[ns.start..ns.start + ns.k]);
            }
            let sp = &flat[ns.start..ns.start + ns.k];
            if w.count == 0 {
                let at = cum.max(floor);
                if with_knots {
                    node_knot(&mut plan.knots, cum, floor, self.corner_at(n, sp, w.c0));
                }
                floor = at;
                continue;
            }
            let corners: Vec<usize> = w.corners().collect();
            let crossed: Vec<usize> = w.crossed().collect();
            let pts = self.crossing_points(n, sp, &corners, &crossed);
            // Across: evenly from the first corner to the last.
            let ground: i64 = pts.windows(2).map(|p| p[0].dist_mm(p[1])).sum();
            let half = KERB_BACK_MM.max(ground / 2);
            let kerb_mm = (cum - half).max(floor).min(len);
            let off_mm = (cum + half).min(len).max(kerb_mm);
            let span = off_mm - kerb_mm;
            if with_knots {
                to_kerb(&mut plan.knots, crossed_to, kerb_mm);
                let mut walked = 0;
                for (pi, p) in pts.iter().enumerate() {
                    if pi > 0 {
                        walked += pts[pi - 1].dist_mm(*p);
                    }
                    let at = kerb_mm + span * walked / ground.max(1);
                    plan.knots.push((at, *p));
                }
                crossed_to = plan.knots.len();
            }
            floor = off_mm;
            let mut roads = w.crossed().filter(|x| sp[*x].road).peekable();
            if let Some(&first) = roads.peek() {
                let j = jn[i];
                plan.kerbs.push(Kerb {
                    junction: j,
                    node: n,
                    legs: if j.is_some() {
                        roads.filter_map(|x| sp[x].approach).collect()
                    } else {
                        vec![]
                    },
                    street: if j.is_none() {
                        Some(sp[first].edge)
                    } else {
                        None
                    },
                    kerb_mm,
                    off_mm,
                    path: pts,
                });
            }
        }
        if with_knots {
            plan.knots
                .push((len.max(floor), ends(k, nodes[k], nodes[k - 1], side[k - 1])));
        }
        plan
    }

    /// The places on `route` where its walker crosses a road.
    /// `walk_kerbs`, remembered until the roads or junctions change.
    pub(crate) fn walk_kerbs_cached(&mut self, route: &Route) -> Vec<Kerb> {
        let key = (
            route.nodes.first().copied().unwrap_or(NodeId(0)),
            route.edges.clone(),
        );
        if let Some(k) = self.walk_kerb_cache.get(&key) {
            debug_assert_eq!(*k, self.walk_kerbs(route), "stale walk layout");
            return k.clone();
        }
        let k = self.walk_kerbs(route);
        if self.walk_kerb_cache.len() >= KERB_CACHE_MAX {
            self.walk_kerb_cache.clear();
        }
        self.walk_kerb_cache.insert(key, k.clone());
        k
    }

    pub fn walk_kerbs(&self, route: &Route) -> Vec<Kerb> {
        self.lay_out_walk(route, false, None).kerbs
    }

    /// The layout of a re-planned walk (G1 decision 8) from `rp`'s node on:
    /// the rest of the route laid out again, starting on the side of the
    /// road they were on, crossing between junctions only where nothing else
    /// will do. Knots start where they stood. None if the route no longer
    /// has that node where it was.
    pub(crate) fn replan_layout(
        &self,
        route: &Route,
        rp: &Replan,
        with_knots: bool,
    ) -> Option<WalkPlan> {
        let mut cum = 0;
        let mut i = 0;
        while i < route.edges.len() && cum < rp.at_mm {
            cum += self.graph.edge(route.edges[i]).length_mm;
            i += 1;
        }
        if cum != rp.at_mm || i >= route.edges.len() {
            return None;
        }
        let rest = Route {
            nodes: route.nodes[i..].to_vec(),
            edges: route.edges[i..].to_vec(),
            length_mm: route.length_mm - cum,
        };
        let start = if rp.left { LEFT } else { RIGHT };
        let p = self.lay_out_walk(&rest, with_knots, Some(start));
        let kerbs = p
            .kerbs
            .into_iter()
            .map(|mut k| {
                k.kerb_mm += cum;
                k.off_mm += cum;
                k
            })
            .collect();
        let mut knots = Vec::new();
        if with_knots {
            knots.push((rp.from_mm, rp.from_pos));
            knots.extend(p.knots.into_iter().map(|(d, pos)| (d + cum, pos)));
        }
        Some(WalkPlan { kerbs, knots })
    }

    /// Where `rid`'s walk goes on the ground: their re-planned layout if
    /// they gave up crossing between junctions, else the usual one.
    pub fn walker_plan(&self, rid: ResidentId, route: &Route) -> WalkPlan {
        if let Some(rp) = self.walkers.walker(rid).and_then(|w| w.replan.as_ref()) {
            if let Some(p) = self.replan_layout(route, rp, true) {
                return p;
            }
        }
        self.walk_plan(route)
    }

    /// Where on the ground someone walking is at `t` (None if not walking).
    pub fn walker_body_at(&self, rid: ResidentId, t: Tick) -> Option<PosMm> {
        self.walker_body_behind(rid, t, 0)
    }

    /// As `walker_body_at`, `back` mm behind them along their way (a dog on
    /// a lead).
    pub fn walker_body_behind(&self, rid: ResidentId, t: Tick, back: i64) -> Option<PosMm> {
        let ResState::Walking(trip) = &self.resident(rid).state else {
            return None;
        };
        let d = self.walk_mm_at(rid, t)? - back;
        // On a crossing: their record has the path (no need to plan).
        if let Some(w) = self.walkers.walker(rid) {
            for k in &w.kerbs {
                if d >= k.kerb_mm && d <= k.off_mm && k.path.len() >= 2 {
                    return Some(path_at(&k.path, d - k.kerb_mm, k.off_mm - k.kerb_mm));
                }
            }
        }
        let plan = self.walker_plan(rid, &trip.route);
        Some(knot_at(&plan.knots, d))
    }

    /// Body position of a vehicle following `route` with its front `d` mm
    /// along it: centre of its lane at `d`.
    pub fn lane_pos(&self, route: &Route, d: i64) -> PosMm {
        let nodes = &route.nodes;
        let edges = &route.edges;
        if edges.is_empty() {
            return nodes
                .first()
                .map(|n| self.graph.node(*n).pos)
                .unwrap_or_default();
        }
        let d = d.clamp(0, route.length_mm);
        let mut cum = 0;
        for (i, e) in edges.iter().enumerate() {
            let l = self.graph.edge(*e).length_mm.max(1);
            if d <= cum + l || i + 1 == edges.len() {
                return self.lane_on_edge(route, i, (d - cum).clamp(0, l), l);
            }
            cum += l;
        }
        self.graph.node(*nodes.last().unwrap()).pos
    }

    /// The lane `s` along route edge `i` (length `l`). Along the edge the
    /// lane is the centre line moved sideways by the lane offset, so a
    /// vehicle at the stop line stands where the stop line is; only inside
    /// a junction's mouth (or a bend's) does it bend towards the mitred
    /// point at the node, so the lane's extra or lost length at a turn is
    /// taken up there.
    fn lane_on_edge(&self, route: &Route, i: usize, s: i64, l: i64) -> PosMm {
        let (na, nb) = (route.nodes[i], route.nodes[i + 1]);
        let (pa, pb) = (self.graph.node(na).pos, self.graph.node(nb).pos);
        let o = lane_offset(self.graph.edge(route.edges[i]).kind);
        let straight = |t: i64| {
            let c = pa.lerp(pb, t, l);
            if o == 0 {
                return c;
            }
            let lf = left_of(unit(pb.x - pa.x, pb.y - pa.y));
            PosMm::new(c.x + lf.0 * o / 1000, c.y + lf.1 * o / 1000, c.z)
        };
        let last = route.nodes.len() - 1;
        // How far into the edge the bend at each end reaches.
        let zone = |node: usize, toward: PosMm, at: PosMm| -> i64 {
            if node == 0 || node == last {
                return 0;
            }
            let m = self.lane_point(route, node);
            let u = unit(toward.x - at.x, toward.y - at.y);
            let along = ((m.x - at.x) * u.0 + (m.y - at.y) * u.1) / 1000;
            (along.max(0) + LANE_MM).max(PAVE_MM).min(l / 2)
        };
        let (za, zb) = (zone(i, pb, pa), zone(i + 1, pa, pb));
        if za > 0 && s < za {
            return self.lane_point(route, i).lerp(straight(za), s, za);
        }
        if zb > 0 && s > l - zb {
            return straight(l - zb).lerp(self.lane_point(route, i + 1), s - (l - zb), zb);
        }
        straight(s)
    }

    /// The lane's point at route node `i` (mitred at bends and turns).
    fn lane_point(&self, route: &Route, i: usize) -> PosMm {
        let nodes = &route.nodes;
        let edges = &route.edges;
        let p = self.graph.node(nodes[i]).pos;
        let dir = |e: EdgeId| {
            let o = self.graph.node(self.graph.edge(e).other(nodes[i])).pos;
            unit(o.x - p.x, o.y - p.y)
        };
        if i == 0 || i == nodes.len() - 1 {
            let e = if i == 0 { edges[0] } else { edges[i - 1] };
            let o = lane_offset(self.graph.edge(e).kind);
            if o == 0 {
                return p;
            }
            let u = dir(e);
            // Heading: out along e at the start, in along e at the end.
            let h = if i == 0 { u } else { (-u.0, -u.1) };
            let l = left_of(h);
            return PosMm::new(p.x + l.0 * o / 1000, p.y + l.1 * o / 1000, p.z);
        }
        let (ea, eb) = (edges[i - 1], edges[i]);
        let (ua, ub) = (dir(ea), dir(eb));
        let (oa, ob) = (
            lane_offset(self.graph.edge(ea).kind),
            lane_offset(self.graph.edge(eb).kind),
        );
        // Left of the way in is clockwise of `ea`; left of the way out is
        // anticlockwise of `eb`: the corner from `eb` round to `ea`.
        corner(p, ub, ob, ua, oa)
    }

    /// Is distance `d` along `route` on a road (not a driveway or path)?
    pub fn on_street(&self, route: &Route, d: i64) -> bool {
        let mut cum = 0;
        for e in &route.edges {
            let l = self.graph.edge(*e).length_mm;
            if d < cum + l {
                return self.graph.edge(*e).kind == EdgeKind::Street;
            }
            cum += l;
        }
        route
            .edges
            .last()
            .is_some_and(|e| self.graph.edge(*e).kind == EdgeKind::Street)
    }
}

fn relax(slot: &mut Option<(Cost, usize, usize)>, v: (Cost, usize, usize), mid_first: bool) {
    if slot.is_none_or(|s| order(v.0, mid_first) < order(s.0, mid_first)) {
        *slot = Some(v);
    }
}

/// How costs compare: roads crossed first, then those between junctions;
/// or, once someone has given up crossing between junctions, those first.
fn order(c: Cost, mid_first: bool) -> Cost {
    if mid_first {
        (c.1, c.0, c.2)
    } else {
        c
    }
}

/// Point `d` along a polyline of total walked length `span` (the points are
/// spread evenly by their own lengths).
pub fn path_at(path: &[PosMm], d: i64, span: i64) -> PosMm {
    let ground: i64 = path.windows(2).map(|p| p[0].dist_mm(p[1])).sum();
    if ground == 0 || span <= 0 {
        return path[0];
    }
    let mut want = d.clamp(0, span) * ground / span;
    for w in path.windows(2) {
        let l = w[0].dist_mm(w[1]);
        if want <= l {
            return w[0].lerp(w[1], want, l.max(1));
        }
        want -= l;
    }
    *path.last().unwrap()
}

/// Point at `d` along knots (mm, point).
/// A knot at a node `cum` along a walk. A node inside the last crossing's
/// span (a short way beside a junction) gets none: they walked past it
/// while crossing, and a knot there, at the crossing's end, would make
/// them jump back into the road (Section 70).
fn node_knot(knots: &mut Vec<(i64, PosMm)>, cum: i64, floor: i64, p: PosMm) {
    if cum >= floor {
        knots.push((cum, p));
    }
}

/// Before a crossing from `kerb_mm`: knots at or past it (nodes within the
/// crossing's span) go, for the same reason; the start of the walk and the
/// ends of earlier crossings (the first `keep`) stay.
fn to_kerb(knots: &mut Vec<(i64, PosMm)>, keep: usize, kerb_mm: i64) {
    while knots.len() > keep && knots.last().is_some_and(|k| k.0 >= kerb_mm) {
        knots.pop();
    }
}

pub fn knot_at(knots: &[(i64, PosMm)], d: i64) -> PosMm {
    if knots.is_empty() {
        return PosMm::default();
    }
    if d <= knots[0].0 {
        return knots[0].1;
    }
    for w in knots.windows(2) {
        if d <= w[1].0 {
            let span = w[1].0 - w[0].0;
            if span <= 0 {
                return w[1].1;
            }
            return w[0].1.lerp(w[1].1, d - w[0].0, span);
        }
    }
    knots.last().unwrap().1
}

/// Does a disc at `p` (radius `r`) touch a box from `rear` to `front`
/// (half width `hw`)? Heights must be on one level.
pub fn touches(front: PosMm, rear: PosMm, hw: i64, p: PosMm, r: i64) -> bool {
    let (dx, dy) = ((front.x - rear.x) as i128, (front.y - rear.y) as i128);
    let (px, py) = ((p.x - rear.x) as i128, (p.y - rear.y) as i128);
    let l2 = dx * dx + dy * dy;
    let (r, hw) = (r as i128, hw as i128);
    if l2 == 0 {
        return px * px + py * py <= (r + hw) * (r + hw);
    }
    let l = ec_sim_core::isqrt(l2 as u128) as i128;
    let along = (px * dx + py * dy) / l;
    let lat = (px * dy - py * dx) / l;
    let ca = along.clamp(0, l);
    let cl = lat.clamp(-hw, hw);
    let (ea, el) = (along - ca, lat - cl);
    ea * ea + el * el <= r * r
}

/// Same level?
pub fn same_level(a: PosMm, b: PosMm) -> bool {
    (a.z - b.z).abs() < LAYER_MM
}
