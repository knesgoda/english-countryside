//! Geography: a small layered network graph with per-mode permissions and
//! closures, plus deterministic routing.

use ec_sim_core::ids::{BuildingId, EdgeId, NodeId, RepairId};
use ec_sim_core::{Dec, DecodeError, Enc, Persist, PosMm};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Walk,
    Cart,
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
}

impl EdgeKind {
    pub fn allows(self, m: Mode) -> bool {
        match (self, m) {
            (EdgeKind::Street, _) => true,
            (EdgeKind::Yard, _) => true,
            (EdgeKind::Footpath, Mode::Walk) => true,
            (EdgeKind::Footpath, Mode::Cart) => false,
            (EdgeKind::ServiceLane, Mode::Cart) => true,
            (EdgeKind::ServiceLane, Mode::Walk) => false,
            (EdgeKind::TemporaryServiceAccess, Mode::Cart) => true,
            (EdgeKind::TemporaryServiceAccess, Mode::Walk) => false,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            EdgeKind::Street => "street",
            EdgeKind::Footpath => "footpath",
            EdgeKind::ServiceLane => "service lane",
            EdgeKind::Yard => "yard",
            EdgeKind::TemporaryServiceAccess => "temporary service access",
        }
    }
    fn code(self) -> u32 {
        match self {
            EdgeKind::Street => 0,
            EdgeKind::Footpath => 1,
            EdgeKind::ServiceLane => 2,
            EdgeKind::Yard => 3,
            EdgeKind::TemporaryServiceAccess => 4,
        }
    }
    fn from_code(c: u32) -> Result<Self, DecodeError> {
        Ok(match c {
            0 => EdgeKind::Street,
            1 => EdgeKind::Footpath,
            2 => EdgeKind::ServiceLane,
            3 => EdgeKind::Yard,
            4 => EdgeKind::TemporaryServiceAccess,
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

/// Axis-aligned building footprint used for placement validation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Footprint {
    pub building: BuildingId,
    pub min: PosMm,
    pub max: PosMm,
}

impl Footprint {
    /// True if the segment p-q passes through the interior of the footprint.
    pub fn blocks_segment(&self, p: PosMm, q: PosMm) -> bool {
        // Sample along the segment at 100 mm steps (integer only, deterministic).
        let len = p.dist_mm(q).max(1);
        let steps = (len / 100).max(1);
        for i in 0..=steps {
            let s = p.lerp(q, i, steps);
            if s.x > self.min.x && s.x < self.max.x && s.y > self.min.y && s.y < self.max.y {
                return true;
            }
        }
        false
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    pub nodes: Vec<NodeId>,
    pub edges: Vec<EdgeId>,
    pub length_mm: i64,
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
    pub fn connected_directly(&self, a: NodeId, b: NodeId) -> bool {
        self.adjacency[a.index()].iter().any(|e| {
            let ed = &self.edges[e.index()];
            !ed.removed && ed.other(a) == b
        })
    }

    fn dijkstra(
        &self,
        from: NodeId,
        to: NodeId,
        mode: Mode,
        ignore_closures: bool,
    ) -> Option<Route> {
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
                let ok =
                    !e.removed && e.kind.allows(mode) && (ignore_closures || e.closed_by.is_none());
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

    /// Route for a mode. On failure, explains whether closures are the cause.
    pub fn route(&mut self, from: NodeId, to: NodeId, mode: Mode) -> Result<Route, RouteFail> {
        self.path_requests += 1;
        if let Some(log) = self.route_log.as_mut() {
            log.push((from, to, mode));
        }
        if let Some(r) = self.dijkstra(from, to, mode, false) {
            return Ok(r);
        }
        match self.dijkstra(from, to, mode, true) {
            Some(r) => {
                let closed: Vec<EdgeId> = r
                    .edges
                    .iter()
                    .copied()
                    .filter(|e| self.edges[e.index()].closed_by.is_some())
                    .collect();
                Err(RouteFail::Closed {
                    closed_edges: closed,
                })
            }
            None => Err(RouteFail::NoConnection),
        }
    }

    /// Reachability probe that does not count as a path request (diagnostics only).
    pub fn reachable(&self, from: NodeId, to: NodeId, mode: Mode) -> bool {
        self.dijkstra(from, to, mode, false).is_some()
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
        })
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
        })
    }
}

impl Persist for Route {
    fn save(&self, e: &mut Enc) {
        e.vec(&self.nodes);
        e.vec(&self.edges);
        e.i64(self.length_mm);
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(Route {
            nodes: d.vec()?,
            edges: d.vec()?,
            length_mm: d.i64()?,
        })
    }
}

impl Persist for Graph {
    fn save(&self, e: &mut Enc) {
        e.tag("graph");
        e.vec(&self.nodes);
        e.nl();
        e.vec(&self.edges);
        e.nl();
        e.vec(&self.footprints);
        e.u64(self.path_requests);
        e.nl();
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        d.expect("graph")?;
        let nodes: Vec<Node> = d.vec()?;
        let edges: Vec<Edge> = d.vec()?;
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
        })
    }
}
