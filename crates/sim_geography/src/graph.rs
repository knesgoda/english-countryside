//! Geography: a small layered network graph with per-mode permissions and
//! closures, plus deterministic routing.

use ec_sim_core::ids::{BuildingId, EdgeId, NodeId, RepairId, RoadId};
pub use ec_sim_core::Route;
use ec_sim_core::{Dec, DecodeError, Enc, Persist, PosMm};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Walk,
    Cart,
    /// Private cars: public streets (and the regional road) only.
    Car,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeKind {
    /// Public street: walkers and carts.
    Street,
    /// Footpath or doorstep path: walkers only.
    Footpath,
    /// Rear service lane: carts and staff on foot; not a public walking route.
    ServiceLane,
    /// Yard surface inside a service yard: carts and walkers.
    Yard,
    /// Player-placed temporary service access: carts only.
    TemporaryServiceAccess,
    /// Internal stair between floors of one building: walkers only.
    Stair,
}

impl EdgeKind {
    pub fn allows(self, m: Mode) -> bool {
        match (self, m) {
            (EdgeKind::Street, _) => true,
            (EdgeKind::Yard, Mode::Car) => false,
            (EdgeKind::Yard, _) => true,
            (EdgeKind::Footpath, Mode::Walk) => true,
            (EdgeKind::Footpath, Mode::Cart) => false,
            (EdgeKind::ServiceLane, Mode::Cart) => true,
            (EdgeKind::ServiceLane, Mode::Walk) => false,
            (EdgeKind::TemporaryServiceAccess, Mode::Cart) => true,
            (EdgeKind::TemporaryServiceAccess, Mode::Walk) => false,
            (EdgeKind::Stair, Mode::Walk) => true,
            (EdgeKind::Stair, Mode::Cart) => false,
            (_, Mode::Car) => false,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            EdgeKind::Street => "street",
            EdgeKind::Footpath => "footpath",
            EdgeKind::ServiceLane => "service lane",
            EdgeKind::Yard => "yard",
            EdgeKind::TemporaryServiceAccess => "temporary service access",
            EdgeKind::Stair => "stair",
        }
    }
    pub fn code(self) -> u32 {
        match self {
            EdgeKind::Street => 0,
            EdgeKind::Footpath => 1,
            EdgeKind::ServiceLane => 2,
            EdgeKind::Yard => 3,
            EdgeKind::TemporaryServiceAccess => 4,
            EdgeKind::Stair => 5,
        }
    }
    pub fn from_code(c: u32) -> Result<Self, DecodeError> {
        Ok(match c {
            0 => EdgeKind::Street,
            1 => EdgeKind::Footpath,
            2 => EdgeKind::ServiceLane,
            3 => EdgeKind::Yard,
            4 => EdgeKind::TemporaryServiceAccess,
            5 => EdgeKind::Stair,
            _ => return Err(DecodeError(format!("bad edge kind {c}"))),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub id: NodeId,
    pub pos: PosMm,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edge {
    pub id: EdgeId,
    pub a: NodeId,
    pub b: NodeId,
    pub kind: EdgeKind,
    pub length_mm: i64,
    pub label: String,
    /// Set while a repair holds the edge closed.
    pub closed_by: Option<RepairId>,
    /// Removed edges stay as tombstones so that IDs are never reused.
    pub removed: bool,
    /// The road object this edge belongs to, if any (split pieces keep it).
    pub road: Option<RoadId>,
}

impl Edge {
    pub fn other(&self, n: NodeId) -> NodeId {
        if self.a == n {
            self.b
        } else {
            self.a
        }
    }
    pub fn usable(&self, m: Mode) -> bool {
        !self.removed && self.closed_by.is_none() && self.kind.allows(m)
    }
}

/// Building footprint used for placement validation. `min`/`max` always
/// hold its axis-aligned bounding box; a building turned off the square
/// (SYS-03) also has its true corners in `turn`, which the exact checks use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Footprint {
    pub building: BuildingId,
    pub min: PosMm,
    pub max: PosMm,
    /// The four corners of a turned building, in order round it (front
    /// left, front right, back right, back left). Not written with the
    /// graph: the placement record keeps them and puts them back on load.
    pub turn: Option<[PosMm; 4]>,
}

/// How far one turned shape may run into another, or a line into a turned
/// shape, and still count as only touching: corners are rounded to the
/// millimetre, so two houses built wall to wall at an angle can share a
/// millimetre or two of wall.
pub const TOUCH_MM: i64 = 5;

impl Footprint {
    /// An axis-aligned footprint.
    pub fn square(building: BuildingId, min: PosMm, max: PosMm) -> Footprint {
        Footprint {
            building,
            min,
            max,
            turn: None,
        }
    }

    /// A footprint with these corners (round it, in order). Kept as a box
    /// when its sides run along the axes.
    pub fn from_corners(building: BuildingId, c: [PosMm; 4]) -> Footprint {
        let min = PosMm::new(
            c.iter().map(|p| p.x).min().unwrap_or(0),
            c.iter().map(|p| p.y).min().unwrap_or(0),
            0,
        );
        let max = PosMm::new(
            c.iter().map(|p| p.x).max().unwrap_or(0),
            c.iter().map(|p| p.y).max().unwrap_or(0),
            0,
        );
        let square = (0..4).all(|i| {
            let (a, b) = (c[i], c[(i + 1) % 4]);
            a.x == b.x || a.y == b.y
        });
        Footprint {
            building,
            min,
            max,
            turn: (!square).then_some(c),
        }
    }

    /// Its corners in order round it.
    pub fn corners(&self) -> [PosMm; 4] {
        match self.turn {
            Some(c) => c,
            None => [
                PosMm::new(self.min.x, self.min.y, 0),
                PosMm::new(self.max.x, self.min.y, 0),
                PosMm::new(self.max.x, self.max.y, 0),
                PosMm::new(self.min.x, self.max.y, 0),
            ],
        }
    }

    /// Its plan area, mm².
    pub fn area_mm2(&self) -> i128 {
        let c = self.corners();
        let twice: i128 = (0..4)
            .map(|i| {
                let (a, b) = (c[i], c[(i + 1) % 4]);
                a.x as i128 * b.y as i128 - b.x as i128 * a.y as i128
            })
            .sum();
        twice.abs() / 2
    }

    /// True if `p` is inside it, edges included (for picking).
    pub fn contains(&self, p: PosMm) -> bool {
        if p.x < self.min.x || p.x > self.max.x || p.y < self.min.y || p.y > self.max.y {
            return false;
        }
        match self.turn {
            None => true,
            Some(c) => quad_depth(&c, p) >= 0,
        }
    }

    /// True if `p` is strictly inside it: for a turned footprint, more than
    /// `TOUCH_MM` in from every side.
    pub fn inside(&self, p: PosMm) -> bool {
        if p.x <= self.min.x || p.x >= self.max.x || p.y <= self.min.y || p.y >= self.max.y {
            return false;
        }
        match self.turn {
            None => true,
            Some(c) => quad_depth(&c, p) > TOUCH_MM as i128,
        }
    }

    /// True if the segment p-q passes through the interior of the footprint.
    pub fn blocks_segment(&self, p: PosMm, q: PosMm) -> bool {
        // Sample along the segment at 100 mm steps (integer only, deterministic).
        let len = p.dist_mm(q).max(1);
        let steps = (len / 100).max(1);
        for i in 0..=steps {
            let s = p.lerp(q, i, steps);
            if self.inside(s) {
                return true;
            }
        }
        false
    }

    /// True if the two footprints overlap. Touching is allowed (shared
    /// walls); two boxes must not overlap at all, and shapes that are turned
    /// may share up to `TOUCH_MM` of wall.
    pub fn overlaps(&self, o: &Footprint) -> bool {
        let boxes = self.min.x < o.max.x
            && self.max.x > o.min.x
            && self.min.y < o.max.y
            && self.max.y > o.min.y;
        if !boxes || (self.turn.is_none() && o.turn.is_none()) {
            return boxes;
        }
        let (a, b) = (self.corners(), o.corners());
        // Separating axes: the sides of both shapes.
        for poly in [&a, &b] {
            for i in 0..4 {
                let (p, q) = (poly[i], poly[(i + 1) % 4]);
                let (nx, ny) = (-(q.y - p.y) as i128, (q.x - p.x) as i128);
                let len = ec_sim_core::isqrt((nx * nx + ny * ny) as u128) as i128;
                if len == 0 {
                    continue;
                }
                let proj = |c: &[PosMm; 4]| {
                    let d: Vec<i128> = c
                        .iter()
                        .map(|v| v.x as i128 * nx + v.y as i128 * ny)
                        .collect();
                    (*d.iter().min().unwrap(), *d.iter().max().unwrap())
                };
                let ((a0, a1), (b0, b1)) = (proj(&a), proj(&b));
                let slack = TOUCH_MM as i128 * len;
                if a1 - b0 <= slack || b1 - a0 <= slack {
                    return false;
                }
            }
        }
        true
    }

    /// How far the two footprints run into one another, mm: the least
    /// distance one would have to move to stand clear (0 when they only
    /// touch or stand apart). Exact for boxes and turned shapes alike, by
    /// the same separating axes as [`Footprint::overlaps`].
    pub fn overlap_depth_mm(&self, o: &Footprint) -> i64 {
        let boxes = self.min.x < o.max.x
            && self.max.x > o.min.x
            && self.min.y < o.max.y
            && self.max.y > o.min.y;
        if !boxes {
            return 0;
        }
        let (a, b) = (self.corners(), o.corners());
        let mut least = i128::MAX;
        for poly in [&a, &b] {
            for i in 0..4 {
                let (p, q) = (poly[i], poly[(i + 1) % 4]);
                let (nx, ny) = (-(q.y - p.y) as i128, (q.x - p.x) as i128);
                let len = ec_sim_core::isqrt((nx * nx + ny * ny) as u128) as i128;
                if len == 0 {
                    continue;
                }
                let proj = |c: &[PosMm; 4]| {
                    let d: Vec<i128> = c
                        .iter()
                        .map(|v| v.x as i128 * nx + v.y as i128 * ny)
                        .collect();
                    (*d.iter().min().unwrap(), *d.iter().max().unwrap())
                };
                let ((a0, a1), (b0, b1)) = (proj(&a), proj(&b));
                let pen = (a1 - b0).min(b1 - a0);
                if pen <= 0 {
                    return 0;
                }
                least = least.min(pen / len);
            }
        }
        if least == i128::MAX {
            0
        } else {
            least as i64
        }
    }

    /// The footprint grown by `by` mm on every side (for clearances).
    pub fn grown(&self, by: i64) -> Footprint {
        match self.turn {
            None => Footprint::square(
                self.building,
                PosMm::new(self.min.x - by, self.min.y - by, 0),
                PosMm::new(self.max.x + by, self.max.y + by, 0),
            ),
            Some(c) => {
                let out = |i: usize, j: usize| {
                    let (dx, dy) = ((c[i].x - c[j].x) as i128, (c[i].y - c[j].y) as i128);
                    let len = (ec_sim_core::isqrt((dx * dx + dy * dy) as u128) as i128).max(1);
                    (dx * by as i128 / len, dy * by as i128 / len)
                };
                let mut g = c;
                for i in 0..4 {
                    let (ax, ay) = out(i, (i + 1) % 4);
                    let (bx, by2) = out(i, (i + 3) % 4);
                    g[i] = PosMm::new(c[i].x + (ax + bx) as i64, c[i].y + (ay + by2) as i64, 0);
                }
                Footprint::from_corners(self.building, g)
            }
        }
    }
}

/// How far `p` is inside the convex quad `c`, measured to its nearest side
/// (negative outside), mm.
fn quad_depth(c: &[PosMm; 4], p: PosMm) -> i128 {
    let twice: i128 = (0..4)
        .map(|i| {
            let (a, b) = (c[i], c[(i + 1) % 4]);
            a.x as i128 * b.y as i128 - b.x as i128 * a.y as i128
        })
        .sum();
    let sign = if twice < 0 { -1 } else { 1 };
    (0..4)
        .map(|i| {
            let (a, b) = (c[i], c[(i + 1) % 4]);
            let (ex, ey) = ((b.x - a.x) as i128, (b.y - a.y) as i128);
            let len = (ec_sim_core::isqrt((ex * ex + ey * ey) as u128) as i128).max(1);
            sign * cross(ex, ey, (p.x - a.x) as i128, (p.y - a.y) as i128) / len
        })
        .min()
        .unwrap_or(0)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RouteFail {
    /// A path exists in the built network but currently closed edges block it.
    Closed { closed_edges: Vec<EdgeId> },
    /// No path exists for this mode even if every closure were lifted.
    NoConnection,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Graph {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    /// adjacency[node] = edge ids sorted ascending (deterministic order).
    pub adjacency: Vec<Vec<EdgeId>>,
    pub footprints: Vec<Footprint>,
    pub path_requests: u64,
    /// Transient benchmark capture of route requests; never saved or hashed.
    pub route_log: Option<Vec<(NodeId, NodeId, Mode)>>,
    /// Banned turns for vehicles: (junction node, edge in, edge out), sorted.
    /// Derived from the junction records (never saved; the owner refreshes
    /// it after loading and after junction edits).
    pub turn_bans: Vec<(NodeId, EdgeId, EdgeId)>,
    /// Edges under too much flood water for a mode, sorted: (edge, mask),
    /// bit [`WATER_WALK`] for people on foot, [`WATER_WHEELS`] for cars,
    /// carts and every other vehicle. Derived from the water state (never
    /// saved; the owner refreshes it after loading and after each change).
    pub under_water: Vec<(EdgeId, u8)>,
}

/// [`Graph::under_water`] bit: too deep to walk through.
pub const WATER_WALK: u8 = 1;
/// [`Graph::under_water`] bit: too deep to drive through.
pub const WATER_WHEELS: u8 = 2;

/// The [`Graph::under_water`] bit that stops `mode`.
pub fn water_bit(mode: Mode) -> u8 {
    match mode {
        Mode::Walk => WATER_WALK,
        Mode::Cart | Mode::Car => WATER_WHEELS,
    }
}

impl Graph {
    pub fn add_node(&mut self, pos: PosMm, label: &str) -> NodeId {
        let id = NodeId(self.nodes.len() as u32);
        self.nodes.push(Node {
            id,
            pos,
            label: label.to_string(),
        });
        self.adjacency.push(Vec::new());
        id
    }
    pub fn add_edge(&mut self, a: NodeId, b: NodeId, kind: EdgeKind, label: &str) -> EdgeId {
        self.add_road_edge(a, b, kind, label, None)
    }
    /// An edge whose travel length is set rather than measured: a stair,
    /// whose length is the level walking it takes the same time as (so
    /// every trip over it takes the stair's real time).
    pub fn add_timed_edge(
        &mut self,
        a: NodeId,
        b: NodeId,
        kind: EdgeKind,
        label: &str,
        length_mm: i64,
    ) -> EdgeId {
        let id = self.add_road_edge(a, b, kind, label, None);
        self.edges[id.index()].length_mm = length_mm.max(1);
        id
    }
    pub fn add_road_edge(
        &mut self,
        a: NodeId,
        b: NodeId,
        kind: EdgeKind,
        label: &str,
        road: Option<RoadId>,
    ) -> EdgeId {
        let id = EdgeId(self.edges.len() as u32);
        let length_mm = self.nodes[a.index()]
            .pos
            .dist_mm(self.nodes[b.index()].pos)
            .max(1);
        self.edges.push(Edge {
            id,
            a,
            b,
            kind,
            length_mm,
            label: label.to_string(),
            closed_by: None,
            removed: false,
            road,
        });
        self.adjacency[a.index()].push(id);
        self.adjacency[b.index()].push(id);
        id
    }
    pub fn node(&self, n: NodeId) -> &Node {
        &self.nodes[n.index()]
    }
    pub fn edge(&self, e: EdgeId) -> &Edge {
        &self.edges[e.index()]
    }
    /// True if any built (non-removed) edge touches the node.
    pub fn is_network_node(&self, n: NodeId) -> bool {
        self.adjacency[n.index()]
            .iter()
            .any(|e| !self.edges[e.index()].removed)
    }

    /// Replace an edge with two edges meeting at a new node at `pos`. The old
    /// edge becomes a tombstone so its ID is never reused. Returns the new node.
    pub fn split_edge(&mut self, e: EdgeId, pos: PosMm, node_label: &str) -> NodeId {
        let old = self.edges[e.index()].clone();
        debug_assert!(!old.removed && old.closed_by.is_none());
        self.edges[e.index()].removed = true;
        let n = self.add_node(pos, node_label);
        self.add_road_edge(old.a, n, old.kind, &old.label, old.road);
        self.add_road_edge(n, old.b, old.kind, &old.label, old.road);
        n
    }

    pub fn connected_directly(&self, a: NodeId, b: NodeId) -> bool {
        self.adjacency[a.index()].iter().any(|e| {
            let ed = &self.edges[e.index()];
            !ed.removed && ed.other(a) == b
        })
    }

    fn banned(&self, n: NodeId, ein: EdgeId, eout: EdgeId) -> bool {
        self.turn_bans.binary_search(&(n, ein, eout)).is_ok()
    }

    fn dijkstra(
        &self,
        from: NodeId,
        to: NodeId,
        mode: Mode,
        ignore_closures: bool,
        avoid: &[EdgeId],
    ) -> Option<Route> {
        if mode != Mode::Walk && !self.turn_bans.is_empty() {
            return self.dijkstra_turns(None, from, to, mode, ignore_closures, avoid);
        }
        let n = self.nodes.len();
        let mut dist = vec![i64::MAX; n];
        let mut prev: Vec<Option<EdgeId>> = vec![None; n];
        let mut heap = BinaryHeap::new();
        dist[from.index()] = 0;
        heap.push(Reverse((0i64, from.0)));
        while let Some(Reverse((d, u))) = heap.pop() {
            let u = NodeId(u);
            if d > dist[u.index()] {
                continue;
            }
            if u == to {
                break;
            }
            for &eid in &self.adjacency[u.index()] {
                let e = &self.edges[eid.index()];
                let ok = !e.removed
                    && e.kind.allows(mode)
                    && (ignore_closures || self.open_for(e, mode))
                    && (avoid.is_empty() || avoid.binary_search(&eid).is_err());
                if !ok {
                    continue;
                }
                let v = e.other(u);
                let nd = d + e.length_mm;
                // Tie-break on node id via heap ordering; strict improvement only.
                if nd < dist[v.index()] {
                    dist[v.index()] = nd;
                    prev[v.index()] = Some(eid);
                    heap.push(Reverse((nd, v.0)));
                }
            }
        }
        if dist[to.index()] == i64::MAX {
            return None;
        }
        let mut nodes = vec![to];
        let mut edges = Vec::new();
        let mut cur = to;
        while cur != from {
            let eid = prev[cur.index()].expect("path");
            edges.push(eid);
            cur = self.edges[eid.index()].other(cur);
            nodes.push(cur);
        }
        nodes.reverse();
        edges.reverse();
        Some(Route {
            nodes,
            edges,
            length_mm: dist[to.index()],
        })
    }

    /// Shortest path that never makes a banned turn: the search runs over
    /// (edge, direction) states. With `via`, the vehicle arrives at `from`
    /// along that edge (so turns at `from` count, and it does not go back).
    fn dijkstra_turns(
        &self,
        via: Option<EdgeId>,
        from: NodeId,
        to: NodeId,
        mode: Mode,
        ignore_closures: bool,
        avoid: &[EdgeId],
    ) -> Option<Route> {
        if from == to {
            return Some(Route {
                nodes: vec![from],
                edges: vec![],
                length_mm: 0,
            });
        }
        // State 2e+1: on edge e having arrived at e.b; 2e: arrived at e.a.
        let state = |e: EdgeId, at: NodeId| {
            let ed = &self.edges[e.index()];
            e.index() * 2 + usize::from(ed.b == at && ed.a != at)
        };
        let at_of = |s: usize| {
            let ed = &self.edges[s / 2];
            if s % 2 == 1 {
                ed.b
            } else {
                ed.a
            }
        };
        const NONE: usize = usize::MAX;
        let ns = self.edges.len() * 2;
        let mut dist = vec![i64::MAX; ns];
        let mut prev = vec![NONE; ns];
        let mut heap = BinaryHeap::new();
        let ok = |e: &Edge| {
            !e.removed
                && e.kind.allows(mode)
                && (ignore_closures || self.open_for(e, mode))
                && (avoid.is_empty() || avoid.binary_search(&e.id).is_err())
        };
        for &eid in &self.adjacency[from.index()] {
            let e = &self.edges[eid.index()];
            if !ok(e) || Some(eid) == via || via.is_some_and(|v| self.banned(from, v, eid)) {
                continue;
            }
            let s = state(eid, e.other(from));
            if e.length_mm < dist[s] {
                dist[s] = e.length_mm;
                heap.push(Reverse((e.length_mm, s)));
            }
        }
        let mut goal = NONE;
        while let Some(Reverse((d, s))) = heap.pop() {
            if d > dist[s] {
                continue;
            }
            let u = at_of(s);
            if u == to {
                goal = s;
                break;
            }
            let ein = EdgeId((s / 2) as u32);
            for &eid in &self.adjacency[u.index()] {
                let e = &self.edges[eid.index()];
                if eid == ein || !ok(e) || self.banned(u, ein, eid) {
                    continue;
                }
                let t = state(eid, e.other(u));
                let nd = d + e.length_mm;
                if nd < dist[t] {
                    dist[t] = nd;
                    prev[t] = s;
                    heap.push(Reverse((nd, t)));
                }
            }
        }
        if goal == NONE {
            return None;
        }
        let mut edges = Vec::new();
        let mut nodes = vec![to];
        let mut s = goal;
        loop {
            let e = EdgeId((s / 2) as u32);
            edges.push(e);
            let u = at_of(s);
            nodes.push(self.edges[e.index()].other(u));
            if prev[s] == NONE {
                break;
            }
            s = prev[s];
        }
        nodes.reverse();
        edges.reverse();
        Some(Route {
            nodes,
            edges,
            length_mm: dist[goal],
        })
    }

    /// Shortest open route (no closures), never a banned turn. Not counted
    /// as a path request.
    pub fn route_open(&self, from: NodeId, to: NodeId, mode: Mode) -> Option<Route> {
        self.dijkstra(from, to, mode, false, &[])
    }

    /// Route for a vehicle already arriving at `from` along `via`: banned
    /// turns at `from` count, and it does not turn back. Not counted as a
    /// path request.
    pub fn route_via(&self, via: EdgeId, from: NodeId, to: NodeId, mode: Mode) -> Option<Route> {
        self.dijkstra_turns(Some(via), from, to, mode, false, &[])
    }

    /// Shortest open route that keeps off the edges in `avoid` (sorted),
    /// never a banned turn. Not counted as a path request.
    pub fn route_avoiding(
        &self,
        from: NodeId,
        to: NodeId,
        mode: Mode,
        avoid: &[EdgeId],
    ) -> Option<Route> {
        self.dijkstra(from, to, mode, false, avoid)
    }

    /// `route_via` that keeps off the edges in `avoid` (sorted).
    pub fn route_via_avoiding(
        &self,
        via: EdgeId,
        from: NodeId,
        to: NodeId,
        mode: Mode,
        avoid: &[EdgeId],
    ) -> Option<Route> {
        self.dijkstra_turns(Some(via), from, to, mode, false, avoid)
    }

    /// Too much flood water on `e` for `mode`.
    pub fn flooded_for(&self, e: EdgeId, mode: Mode) -> bool {
        if self.under_water.is_empty() {
            return false;
        }
        match self.under_water.binary_search_by_key(&e, |x| x.0) {
            Ok(i) => self.under_water[i].1 & water_bit(mode) != 0,
            Err(_) => false,
        }
    }

    /// Neither closed for works nor under too much water for `mode`.
    pub fn open_for(&self, e: &Edge, mode: Mode) -> bool {
        e.closed_by.is_none() && !self.flooded_for(e.id, mode)
    }

    /// Route for a mode. On failure, explains whether closures are the cause.
    pub fn route(&mut self, from: NodeId, to: NodeId, mode: Mode) -> Result<Route, RouteFail> {
        self.path_requests += 1;
        if let Some(log) = self.route_log.as_mut() {
            log.push((from, to, mode));
        }
        if let Some(r) = self.dijkstra(from, to, mode, false, &[]) {
            return Ok(r);
        }
        match self.dijkstra(from, to, mode, true, &[]) {
            Some(r) => {
                let closed: Vec<EdgeId> = r
                    .edges
                    .iter()
                    .copied()
                    .filter(|e| !self.open_for(&self.edges[e.index()], mode))
                    .collect();
                Err(RouteFail::Closed {
                    closed_edges: closed,
                })
            }
            None => Err(RouteFail::NoConnection),
        }
    }

    /// A route that may use edges closed for now (a timetable is planned
    /// for the road as built). Not a path request.
    pub fn route_through_closures(&self, from: NodeId, to: NodeId, mode: Mode) -> Option<Route> {
        self.dijkstra(from, to, mode, true, &[])
    }

    /// Every node a vehicle could get to from `from`, the way
    /// `route_through_closures` finds routes: through closures, never a
    /// banned turn, and (once there are bans) no turning back on the same
    /// road. One search for every node at once. Not a path request.
    pub fn reach_from(&self, from: NodeId, mode: Mode) -> Vec<bool> {
        self.reach_turns(from, mode, false)
    }

    /// Every node from which a vehicle could get to `to`, the same way.
    pub fn reach_to(&self, to: NodeId, mode: Mode) -> Vec<bool> {
        self.reach_turns(to, mode, true)
    }

    fn reach_turns(&self, at: NodeId, mode: Mode, backwards: bool) -> Vec<bool> {
        let ok = |e: &Edge| !e.removed && e.kind.allows(mode);
        if self.turn_bans.is_empty() {
            // Routes are then plain shortest paths over two-way roads.
            let mut seen = vec![false; self.nodes.len()];
            let mut stack = vec![at];
            seen[at.index()] = true;
            while let Some(u) = stack.pop() {
                for &eid in &self.adjacency[u.index()] {
                    let e = &self.edges[eid.index()];
                    if ok(e) {
                        let v = e.other(u);
                        if !seen[v.index()] {
                            seen[v.index()] = true;
                            stack.push(v);
                        }
                    }
                }
            }
            return seen;
        }
        // (edge, direction) states as in `dijkstra_turns`: 2e+1 on edge e
        // having arrived at e.b, 2e having arrived at e.a.
        let state = |e: EdgeId, at: NodeId| {
            let ed = &self.edges[e.index()];
            e.index() * 2 + usize::from(ed.b == at && ed.a != at)
        };
        let at_of = |s: usize| {
            let ed = &self.edges[s / 2];
            if s % 2 == 1 {
                ed.b
            } else {
                ed.a
            }
        };
        let mut nodes = vec![false; self.nodes.len()];
        nodes[at.index()] = true;
        let mut seen = vec![false; self.edges.len() * 2];
        let mut stack = Vec::new();
        if !backwards {
            // Setting off from `at` along any road.
            for &eid in &self.adjacency[at.index()] {
                let e = &self.edges[eid.index()];
                if ok(e) {
                    let s = state(eid, e.other(at));
                    if !seen[s] {
                        seen[s] = true;
                        stack.push(s);
                    }
                }
            }
            while let Some(s) = stack.pop() {
                let u = at_of(s);
                nodes[u.index()] = true;
                let ein = EdgeId((s / 2) as u32);
                for &eid in &self.adjacency[u.index()] {
                    let e = &self.edges[eid.index()];
                    if eid == ein || !ok(e) || self.banned(u, ein, eid) {
                        continue;
                    }
                    let t = state(eid, e.other(u));
                    if !seen[t] {
                        seen[t] = true;
                        stack.push(t);
                    }
                }
            }
        } else {
            // Arriving at `at` along any road; then who could have made
            // each arrival: someone setting off from the far end, or
            // arriving there along another road and turning onto it.
            for &eid in &self.adjacency[at.index()] {
                let e = &self.edges[eid.index()];
                if ok(e) {
                    let s = state(eid, at);
                    if !seen[s] {
                        seen[s] = true;
                        stack.push(s);
                    }
                }
            }
            while let Some(t) = stack.pop() {
                let eout = EdgeId((t / 2) as u32);
                let u = self.edges[eout.index()].other(at_of(t));
                nodes[u.index()] = true;
                for &ein in &self.adjacency[u.index()] {
                    let e = &self.edges[ein.index()];
                    if ein == eout || !ok(e) || self.banned(u, ein, eout) {
                        continue;
                    }
                    let s = state(ein, u);
                    if !seen[s] {
                        seen[s] = true;
                        stack.push(s);
                    }
                }
            }
        }
        nodes
    }

    /// Every node connected to `from` for a mode, counting edges that are
    /// closed for now (a route that `route` would report as `Closed` rather
    /// than `NoConnection`). Not a path request.
    pub fn connected_from(&self, from: NodeId, mode: Mode) -> Vec<bool> {
        let mut seen = vec![false; self.nodes.len()];
        let mut stack = vec![from];
        seen[from.index()] = true;
        while let Some(u) = stack.pop() {
            for &eid in &self.adjacency[u.index()] {
                let e = &self.edges[eid.index()];
                if !e.removed && e.kind.allows(mode) {
                    let v = e.other(u);
                    if !seen[v.index()] {
                        seen[v.index()] = true;
                        stack.push(v);
                    }
                }
            }
        }
        seen
    }

    /// Every node reachable from `from` for a mode over open edges (diagnostics
    /// and settlement; not a path request). Like routes, it keeps off ways
    /// closed for works or under too much water for `mode`.
    pub fn reachable_from(&self, from: NodeId, mode: Mode) -> Vec<bool> {
        let mut seen = vec![false; self.nodes.len()];
        let mut stack = vec![from];
        seen[from.index()] = true;
        while let Some(u) = stack.pop() {
            for &eid in &self.adjacency[u.index()] {
                let e = &self.edges[eid.index()];
                if e.usable(mode) && !self.flooded_for(eid, mode) {
                    let v = e.other(u);
                    if !seen[v.index()] {
                        seen[v.index()] = true;
                        stack.push(v);
                    }
                }
            }
        }
        seen
    }

    /// Component labels over every way that is built for `mode`, closed or
    /// not: who could reach whom once works end and water and snow go
    /// (Section 33: a pupil cut off for a while keeps their school place).
    pub fn components_built(&self, mode: Mode) -> Vec<u32> {
        let mut comp = vec![u32::MAX; self.nodes.len()];
        let mut next = 0;
        let mut stack = Vec::new();
        for start in 0..self.nodes.len() {
            if comp[start] != u32::MAX {
                continue;
            }
            comp[start] = next;
            stack.push(start);
            while let Some(u) = stack.pop() {
                for &eid in &self.adjacency[u] {
                    let e = &self.edges[eid.index()];
                    if !e.removed && e.kind.allows(mode) {
                        let v = e.other(NodeId(u as u32)).index();
                        if comp[v] == u32::MAX {
                            comp[v] = next;
                            stack.push(v);
                        }
                    }
                }
            }
            next += 1;
        }
        comp
    }

    /// Connected-component label of every node for `mode` (nodes that can
    /// reach each other share a label). Same answer as `reachable_from`, for
    /// all nodes at once.
    pub fn components(&self, mode: Mode) -> Vec<u32> {
        let mut comp = vec![u32::MAX; self.nodes.len()];
        let mut next = 0;
        let mut stack = Vec::new();
        for start in 0..self.nodes.len() {
            if comp[start] != u32::MAX {
                continue;
            }
            comp[start] = next;
            stack.push(start);
            while let Some(u) = stack.pop() {
                for &eid in &self.adjacency[u] {
                    let e = &self.edges[eid.index()];
                    if e.usable(mode) && !self.flooded_for(eid, mode) {
                        let v = e.other(NodeId(u as u32)).index();
                        if comp[v] == u32::MAX {
                            comp[v] = next;
                            stack.push(v);
                        }
                    }
                }
            }
            next += 1;
        }
        comp
    }

    /// Reachability probe that does not count as a path request (diagnostics only).
    pub fn reachable(&self, from: NodeId, to: NodeId, mode: Mode) -> bool {
        self.dijkstra(from, to, mode, false, &[]).is_some()
    }

    /// Position along a route after travelling `dist_mm` of its length (as
    /// its edges count it, so a stair's timed length is climbed over its
    /// whole time). Same as `pos_along` wherever edges are as long as they
    /// measure.
    pub fn pos_along_route(&self, route: &Route, dist_mm: i64) -> PosMm {
        if route.edges.len() + 1 != route.nodes.len() {
            return self.pos_along(&route.nodes, dist_mm);
        }
        let mut left = dist_mm.max(0);
        for (i, e) in route.edges.iter().enumerate() {
            let p = self.node(route.nodes[i]).pos;
            let q = self.node(route.nodes[i + 1]).pos;
            let l = self.edge(*e).length_mm.max(1);
            if left <= l {
                return p.lerp(q, left, l);
            }
            left -= l;
        }
        self.node(*route.nodes.last().unwrap()).pos
    }

    /// Position along a route after travelling `dist_mm` from its start.
    pub fn pos_along(&self, route_nodes: &[NodeId], dist_mm: i64) -> PosMm {
        if route_nodes.is_empty() {
            return PosMm::default();
        }
        let mut left = dist_mm.max(0);
        for w in route_nodes.windows(2) {
            let p = self.node(w[0]).pos;
            let q = self.node(w[1]).pos;
            let l = p.dist_mm(q).max(1);
            if left <= l {
                return p.lerp(q, left, l);
            }
            left -= l;
        }
        self.node(*route_nodes.last().unwrap()).pos
    }
}

impl Persist for Node {
    fn save(&self, e: &mut Enc) {
        e.put(&self.id);
        e.put(&self.pos);
        e.str(&self.label);
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(Node {
            id: d.get()?,
            pos: d.get()?,
            label: d.str()?,
        })
    }
}

impl Persist for Edge {
    fn save(&self, e: &mut Enc) {
        e.put(&self.id);
        e.put(&self.a);
        e.put(&self.b);
        e.u32(self.kind.code());
        e.i64(self.length_mm);
        e.str(&self.label);
        e.opt(&self.closed_by);
        e.bool(self.removed);
        e.opt(&self.road);
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(Edge {
            id: d.get()?,
            a: d.get()?,
            b: d.get()?,
            kind: EdgeKind::from_code(d.u32()?)?,
            length_mm: d.i64()?,
            label: d.str()?,
            closed_by: d.opt()?,
            removed: d.bool()?,
            road: d.opt()?,
        })
    }
}

/// Edge as written before road objects existed (saves up to graph format 1).
struct LegacyEdge(Edge);

impl Persist for LegacyEdge {
    fn save(&self, _e: &mut Enc) {
        unreachable!("legacy edges are only read")
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(LegacyEdge(Edge {
            id: d.get()?,
            a: d.get()?,
            b: d.get()?,
            kind: EdgeKind::from_code(d.u32()?)?,
            length_mm: d.i64()?,
            label: d.str()?,
            closed_by: d.opt()?,
            removed: d.bool()?,
            road: None,
        }))
    }
}

impl Persist for Footprint {
    fn save(&self, e: &mut Enc) {
        e.put(&self.building);
        e.put(&self.min);
        e.put(&self.max);
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(Footprint {
            building: d.get()?,
            min: d.get()?,
            max: d.get()?,
            turn: None,
        })
    }
}

impl Persist for Graph {
    fn save(&self, e: &mut Enc) {
        e.tag("graph2");
        e.vec(&self.nodes);
        e.nl();
        e.vec(&self.edges);
        e.nl();
        e.vec(&self.footprints);
        e.u64(self.path_requests);
        e.nl();
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        let nodes: Vec<Node>;
        let edges: Vec<Edge>;
        match d.tag()? {
            "graph2" => {
                nodes = d.vec()?;
                edges = d.vec()?;
            }
            "graph" => {
                nodes = d.vec()?;
                edges = d.vec::<LegacyEdge>()?.into_iter().map(|e| e.0).collect();
            }
            t => return Err(DecodeError(format!("bad graph tag `{t}`"))),
        }
        let footprints = d.vec()?;
        let path_requests = d.u64()?;
        let mut adjacency = vec![Vec::new(); nodes.len()];
        for e in &edges {
            adjacency[e.a.index()].push(e.id);
            adjacency[e.b.index()].push(e.id);
        }
        Ok(Graph {
            nodes,
            edges,
            adjacency,
            footprints,
            path_requests,
            route_log: None,
            turn_bans: Vec::new(),
            under_water: Vec::new(),
        })
    }
}

// ---------------------------------------------------------------- geometry

fn cross(ax: i128, ay: i128, bx: i128, by: i128) -> i128 {
    ax * by - ay * bx
}

/// Closest point to `p` on segment a-b, with its parameter as num/den.
pub fn closest_on_segment(p: PosMm, a: PosMm, b: PosMm) -> (PosMm, i128, i128) {
    let (dx, dy) = ((b.x - a.x) as i128, (b.y - a.y) as i128);
    let den = dx * dx + dy * dy;
    if den == 0 {
        return (a, 0, 1);
    }
    let num = ((p.x - a.x) as i128 * dx + (p.y - a.y) as i128 * dy).clamp(0, den);
    let q = PosMm::new(
        a.x + (dx * num / den) as i64,
        a.y + (dy * num / den) as i64,
        a.z + ((b.z - a.z) as i128 * num / den) as i64,
    );
    (q, num, den)
}

/// Proper crossing of segments p1-p2 and q1-q2 (parallel segments never
/// cross). Returns the crossing point and its parameter along p as num/den,
/// strictly inside p and inclusive on q.
pub fn segment_crossing(p1: PosMm, p2: PosMm, q1: PosMm, q2: PosMm) -> Option<(PosMm, i128, i128)> {
    let (rx, ry) = ((p2.x - p1.x) as i128, (p2.y - p1.y) as i128);
    let (sx, sy) = ((q2.x - q1.x) as i128, (q2.y - q1.y) as i128);
    let (wx, wy) = ((q1.x - p1.x) as i128, (q1.y - p1.y) as i128);
    let mut den = cross(rx, ry, sx, sy);
    if den == 0 {
        return None;
    }
    let mut t = cross(wx, wy, sx, sy);
    let mut u = cross(wx, wy, rx, ry);
    if den < 0 {
        den = -den;
        t = -t;
        u = -u;
    }
    if t <= 0 || t >= den || u < 0 || u > den {
        return None;
    }
    let pt = PosMm::new(
        p1.x + (rx * t / den) as i64,
        p1.y + (ry * t / den) as i64,
        p1.z,
    );
    Some((pt, t, den))
}

/// Quick bounding-box rejection before sampling a segment against a footprint.
pub fn bbox_overlaps(p: PosMm, q: PosMm, f: &Footprint) -> bool {
    p.x.min(q.x) < f.max.x
        && p.x.max(q.x) > f.min.x
        && p.y.min(q.y) < f.max.y
        && p.y.max(q.y) > f.min.y
}
