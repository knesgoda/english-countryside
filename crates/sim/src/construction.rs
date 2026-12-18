//! Building a village from nothing (SYS-01/02/21 starting point): roads and
//! buildings are placed only through validated commands. Each command works on
//! a copy of the network and is committed whole, or not at all.

use crate::content::{self, BuildingDef};
use crate::geo::Mode;
use crate::geo::{
    bbox_overlaps, closest_on_segment, segment_crossing, EdgeKind, Footprint, Graph, Road,
};
use crate::model::*;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::PosMm;
use ec_sim_economy::finance::BusinessKind;
use std::collections::BTreeMap;

/// Road ends snap to an existing junction or road within this distance.
pub const SNAP_MM: i64 = 3_000;
pub const MIN_ROAD_MM: i64 = 3_000;
pub const MAX_ROAD_MM: i64 = 300_000;
/// A front door must be this close to a street; a goods door to a cart way.
pub const DOOR_REACH_MM: i64 = 25_000;
/// Points closer than this to a road end use that end instead of a new junction.
const MERGE_MM: i64 = 1_000;
/// In freedom mode (GP-001, Section 75) a building's walls may run this
/// far into a neighbour's: eaves (300 to 600 mm on an English house), a
/// porch or a bay window tucked under the next roof. Any further and the
/// two would share rooms, which is not decoration: refused.
pub const FREE_OVERLAP_MM: i64 = 1_000;
/// Height of one storey, for stair landings.
pub const STOREY_MM: i64 = 3_000;
/// One storey of stairs as level walking that takes as long: 13 m, about
/// 10 s at walking pace (a 3 m rise climbed at roughly 0.3 m/s, the usual
/// rate on domestic stairs). Up and down take the same time for now.
/// Provisional, to calibrate with lifts and taller buildings.
pub const STAIR_MM_PER_STOREY: i64 = 13_000;
/// Deck height of a raised road and the length of each ramp.
pub const BRIDGE_Z_MM: i64 = 5_000;
pub const RAMP_MM: i64 = 20_000;
/// Vertical gap at which two crossing ways do not meet.
pub const CLEARANCE_MM: i64 = 4_500;
/// Spacing of the points a curve or bridge is laid out on.
const STEP_MM: i64 = 8_000;

/// Points a road follows: a straight line, or a quadratic curve through the
/// bend's pull; raised roads ramp up to deck height and back down.
pub fn road_points(a: PosMm, b: PosMm, bend: Option<PosMm>, raised: bool) -> Vec<PosMm> {
    let c = bend.unwrap_or(PosMm::new((a.x + b.x) / 2, (a.y + b.y) / 2, 0));
    let est = a.dist_mm(c) + c.dist_mm(b);
    let n = if bend.is_none() && !raised {
        1
    } else {
        (est / STEP_MM).clamp(2, 40)
    };
    let mut pts: Vec<PosMm> = (0..=n)
        .map(|i| {
            let (u, t, nn) = ((n - i) as i128, i as i128, (n * n) as i128);
            let f = |pa: i64, pc: i64, pb: i64| {
                ((u * u * pa as i128 + 2 * u * t * pc as i128 + t * t * pb as i128) / nn) as i64
            };
            PosMm::new(f(a.x, c.x, b.x), f(a.y, c.y, b.y), 0)
        })
        .collect();
    if raised {
        let mut cum = vec![0i64];
        for w in pts.windows(2) {
            cum.push(cum.last().unwrap() + w[0].dist_mm(w[1]));
        }
        let total = *cum.last().unwrap();
        for (p, d) in pts.iter_mut().zip(&cum) {
            p.z = (d.min(&(total - d)) * BRIDGE_Z_MM / RAMP_MM).min(BRIDGE_Z_MM);
        }
    }
    pts
}

/// Can a new road or path join an edge of this kind?
fn joinable(k: EdgeKind) -> bool {
    !matches!(k, EdgeKind::TemporaryServiceAccess | EdgeKind::Stair)
}

fn kind_name(k: EdgeKind) -> &'static str {
    match k {
        EdgeKind::Street => "Road",
        EdgeKind::Footpath => "Footpath",
        EdgeKind::ServiceLane => "Service lane",
        EdgeKind::Yard => "Yard",
        EdgeKind::TemporaryServiceAccess => "Temporary access",
        EdgeKind::Stair => "Stair",
    }
}

enum Anchor {
    Node(NodeId),
    OnEdge(EdgeId, PosMm),
    Free(PosMm),
}

fn resolve(g: &Graph, p: PosMm) -> Anchor {
    let mut best: Option<(i64, NodeId)> = None;
    for n in &g.nodes {
        // A node with no edges is a door waiting for a road (for example a
        // goods-in placed before its service lane): roads may join it.
        // A demolished building's door is nothing to join (Section 76).
        let joins = n.pos.z == 0
            && n.label != crate::demolition::GONE_NODE
            && (!g.is_network_node(n.id)
                || g.adjacency[n.id.index()].iter().any(|e| {
                    let e = g.edge(*e);
                    !e.removed && joinable(e.kind)
                }));
        let d = n.pos.dist_mm(p);
        if joins && d <= SNAP_MM && best.is_none_or(|(bd, _)| d < bd) {
            best = Some((d, n.id));
        }
    }
    if let Some((_, n)) = best {
        return Anchor::Node(n);
    }
    match nearest_on_edges(g, p, SNAP_MM, joinable, &[]) {
        Some((e, q)) => Anchor::OnEdge(e, q),
        None => Anchor::Free(p),
    }
}

/// Nearest point on a usable edge accepted by `filter`, within `reach`, whose
/// connecting segment from `p` does not pass through any footprint.
pub(crate) fn nearest_on_edges(
    g: &Graph,
    p: PosMm,
    reach: i64,
    filter: fn(EdgeKind) -> bool,
    footprints: &[Footprint],
) -> Option<(EdgeId, PosMm)> {
    let mut best: Option<(i64, EdgeId, PosMm)> = None;
    for e in &g.edges {
        if e.removed || e.closed_by.is_some() || !filter(e.kind) {
            continue;
        }
        let (a, b) = (g.node(e.a).pos, g.node(e.b).pos);
        let (q, _, _) = closest_on_segment(p, a, b);
        let d = q.dist_mm(p);
        if d > reach || best.as_ref().is_some_and(|(bd, _, _)| d >= *bd) {
            continue;
        }
        if footprints
            .iter()
            .any(|f| bbox_overlaps(p, q, f) && f.blocks_segment(p, q))
        {
            continue;
        }
        best = Some((d, e.id, q));
    }
    best.map(|(_, e, q)| (e, q))
}

/// Node at `q` on edge `e`: an existing end if close enough, else a split.
pub(crate) fn join_at(g: &mut Graph, e: EdgeId, q: PosMm, label: &str) -> Result<NodeId, String> {
    let ed = g.edge(e).clone();
    if ed.closed_by.is_some() {
        return Err(format!(
            "{} is closed for repair and cannot be joined",
            ed.label
        ));
    }
    for end in [ed.a, ed.b] {
        if g.node(end).pos.dist_mm(q) < MERGE_MM {
            return Ok(end);
        }
    }
    Ok(g.split_edge(e, q, label))
}

/// The first joinable road (other than this one, and not already meeting
/// `cur`) whose plan line passes exactly through `q`, with its height there.
fn vertex_on_road(g: &Graph, q: PosMm, rid: RoadId, cur: NodeId) -> Option<(EdgeId, i64)> {
    g.edges.iter().find_map(|e| {
        if e.removed || !joinable(e.kind) || e.road == Some(rid) || e.a == cur || e.b == cur {
            return None;
        }
        let (qa, qb) = (g.node(e.a).pos, g.node(e.b).pos);
        let (dx, dy) = ((qb.x - qa.x) as i128, (qb.y - qa.y) as i128);
        let (wx, wy) = ((q.x - qa.x) as i128, (q.y - qa.y) as i128);
        let len2 = dx * dx + dy * dy;
        let dot = dx * wx + dy * wy;
        if len2 == 0 || dx * wy - dy * wx != 0 || dot < 0 || dot > len2 {
            return None;
        }
        Some((e.id, qa.z + ((qb.z - qa.z) as i128 * dot / len2) as i64))
    })
}

fn apply_anchor(g: &mut Graph, a: Anchor, label: &str) -> Result<NodeId, String> {
    match a {
        Anchor::Node(n) => Ok(n),
        Anchor::OnEdge(e, q) => join_at(g, e, q, label),
        Anchor::Free(p) => Ok(g.add_node(p, label)),
    }
}

/// True if segment q lies along segment p (within 0.5 m of its line) and the
/// two share more than a metre of length.
fn collinear_overlap(p1: PosMm, p2: PosMm, q1: PosMm, q2: PosMm) -> bool {
    let (rx, ry) = ((p2.x - p1.x) as i128, (p2.y - p1.y) as i128);
    let len2 = rx * rx + ry * ry;
    if len2 == 0 {
        return false;
    }
    let len = ec_sim_core::isqrt(len2 as u128) as i128;
    let off = |q: PosMm| ((q.x - p1.x) as i128 * ry - (q.y - p1.y) as i128 * rx).abs() / len;
    if off(q1) > 500 || off(q2) > 500 {
        return false;
    }
    let t = |q: PosMm| ((q.x - p1.x) as i128 * rx + (q.y - p1.y) as i128 * ry) / len;
    let (a, b) = (t(q1).min(t(q2)), t(q1).max(t(q2)));
    a.max(0) + (MERGE_MM as i128) < b.min(len)
}

/// Rotate a local offset by quarter turns (counter-clockwise).
pub fn rotate(x: i64, y: i64, rot: u32) -> (i64, i64) {
    match rot % 4 {
        0 => (x, y),
        1 => (-y, x),
        2 => (-x, -y),
        _ => (y, -x),
    }
}

/// World footprint of a definition placed with its front centre at `front`.
pub fn footprint_of(def: &BuildingDef, front: PosMm, rot: u32) -> (PosMm, PosMm) {
    let (ax, ay) = rotate(-def.width_mm / 2, 0, rot);
    let (bx, by) = rotate(def.width_mm / 2, def.depth_mm, rot);
    (
        PosMm::new(front.x + ax.min(bx), front.y + ay.min(by), 0),
        PosMm::new(front.x + ax.max(bx), front.y + ay.max(by), 0),
    )
}

pub fn access_pos(a: &content::AccessDef, front: PosMm, rot: u32) -> PosMm {
    let (x, y) = rotate(a.x, a.y, rot);
    PosMm::new(front.x + x, front.y + y, 0)
}

/// The largest facing component a command may give (a thousand kilometres
/// in mm).
pub const MAX_FACE: i64 = 1_000_000_000;

/// Where a building stands (SYS-03): its front centre, and the way its front
/// faces as a direction on the ground. Only the direction counts, not its
/// length, and the sim turns it with whole numbers only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pose {
    pub front: PosMm,
    pub face: (i64, i64),
}

impl Pose {
    /// A quarter-turn placement (`rot` counter-clockwise turns from facing
    /// south, the way `PlaceBuilding` places).
    pub fn quarter(front: PosMm, rot: u32) -> Pose {
        let face = match rot % 4 {
            0 => (0, -1),
            1 => (1, 0),
            2 => (0, 1),
            _ => (-1, 0),
        };
        Pose { front, face }
    }

    /// Why this pose cannot be used, if it cannot.
    pub fn check(&self) -> Result<(), String> {
        let (x, y) = self.face;
        if x == 0 && y == 0 {
            return Err("a building must face some way (its facing was nil)".into());
        }
        if x.abs() > MAX_FACE || y.abs() > MAX_FACE {
            return Err(format!(
                "its facing is given with numbers too large (at most {MAX_FACE} each)"
            ));
        }
        Ok(())
    }

    /// Facing off the square (not along an axis).
    pub fn turned(&self) -> bool {
        self.face.0 != 0 && self.face.1 != 0
    }

    /// The facing's length times a million, the divisor that turns it into
    /// a unit direction.
    fn scale(&self) -> i128 {
        let (x, y) = (self.face.0 as i128, self.face.1 as i128);
        (ec_sim_core::isqrt(((x * x + y * y) as u128) * 1_000_000_000_000) as i128).max(1)
    }

    /// The world position of a local offset: `x` across the front (to the
    /// right of someone facing the building), `y` back from the front into
    /// the building. Exact for quarter turns; otherwise rounded to the
    /// nearest millimetre.
    pub fn at(&self, x: i64, y: i64) -> PosMm {
        let (fx, fy) = (self.face.0 as i128, self.face.1 as i128);
        let n = self.scale();
        let (x, y) = (x as i128 * 1_000_000, y as i128 * 1_000_000);
        let dx = div_round(-x * fy - y * fx, n);
        let dy = div_round(x * fx - y * fy, n);
        PosMm::new(self.front.x + dx as i64, self.front.y + dy as i64, 0)
    }

    /// The corners of a definition's footprint, in order round it (front
    /// left, front right, back right, back left).
    pub fn corners(&self, def: &BuildingDef) -> [PosMm; 4] {
        let (w, d) = (def.width_mm / 2, def.depth_mm);
        [self.at(-w, 0), self.at(w, 0), self.at(w, d), self.at(-w, d)]
    }

    /// The footprint a definition would have here.
    pub fn footprint(&self, def: &BuildingDef, building: BuildingId) -> Footprint {
        if self.turned() {
            Footprint::from_corners(building, self.corners(def))
        } else {
            let c = self.corners(def);
            let min = PosMm::new(c[0].x.min(c[2].x), c[0].y.min(c[2].y), 0);
            let max = PosMm::new(c[0].x.max(c[2].x), c[0].y.max(c[2].y), 0);
            Footprint::square(building, min, max)
        }
    }

    pub fn access(&self, a: &content::AccessDef) -> PosMm {
        self.at(a.x, a.y)
    }
}

/// Where a building goes: placed by its front and facing (a definition's
/// own size and shape), or fitted to a shape given by its corners (a house
/// on a plot along a street, Section 51: its walls on the plot's lines).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    Pose(Pose),
    /// Corners in order round it: front left, front right, back right,
    /// back left (left and right as seen from the street).
    Shape([PosMm; 4]),
}

impl Site {
    pub fn check(&self) -> Result<(), String> {
        match self {
            Site::Pose(p) => p.check(),
            Site::Shape(c) => {
                if crate::zoning::convex(c) {
                    Ok(())
                } else {
                    Err("its corners do not make a proper four-sided shape".into())
                }
            }
        }
    }

    /// The middle of its front.
    pub fn front(&self) -> PosMm {
        match self {
            Site::Pose(p) => p.front,
            Site::Shape(c) => PosMm::new((c[0].x + c[1].x) / 2, (c[0].y + c[1].y) / 2, 0),
        }
    }

    pub fn corners(&self, def: &BuildingDef) -> [PosMm; 4] {
        match self {
            Site::Pose(p) => p.corners(def),
            Site::Shape(c) => *c,
        }
    }

    pub fn footprint(&self, def: &BuildingDef, building: BuildingId) -> Footprint {
        match self {
            Site::Pose(p) => p.footprint(def, building),
            Site::Shape(c) => Footprint::from_corners(building, *c),
        }
    }

    /// Where a door of the definition is: on a shape, at the same share of
    /// the way across and back as on the definition.
    pub fn access(&self, def: &BuildingDef, a: &content::AccessDef) -> PosMm {
        match self {
            Site::Pose(p) => p.access(a),
            Site::Shape(c) => {
                let w = def.width_mm.max(1) as i128;
                let d = def.depth_mm.max(1) as i128;
                let u = ((a.x as i128 + w / 2).clamp(0, w), w);
                let v = (a.y as i128).clamp(0, d);
                let along = |p: PosMm, q: PosMm, (n, den): (i128, i128)| {
                    PosMm::new(
                        p.x + div_round((q.x - p.x) as i128 * n, den) as i64,
                        p.y + div_round((q.y - p.y) as i128 * n, den) as i64,
                        0,
                    )
                };
                let front = along(c[0], c[1], u);
                let back = along(c[3], c[2], u);
                along(front, back, (v, d))
            }
        }
    }
}

/// `n / d` rounded to the nearest whole number (halves away from zero),
/// for `d > 0`.
fn div_round(n: i128, d: i128) -> i128 {
    if n >= 0 {
        (n + d / 2) / d
    } else {
        -((-n + d / 2) / d)
    }
}

/// The pose that faces the street nearest `near` (within `reach` mm) and
/// stands back from its middle line by `setback` mm, with the front centre
/// opposite `near`. None if no street is that close.
pub fn street_pose(g: &Graph, near: PosMm, setback: i64, reach: i64) -> Option<Pose> {
    let mut best: Option<(i64, EdgeId, PosMm)> = None;
    for e in &g.edges {
        // A street shut for works cannot take a front door (as when placing).
        if e.removed || e.closed_by.is_some() || e.kind != EdgeKind::Street {
            continue;
        }
        let (a, b) = (g.node(e.a).pos, g.node(e.b).pos);
        let (q, _, _) = closest_on_segment(PosMm::new(near.x, near.y, a.z), a, b);
        let q = PosMm::new(q.x, q.y, 0);
        let d = q.dist_mm(PosMm::new(near.x, near.y, 0));
        if d > reach || best.is_some_and(|(bd, _, _)| d >= bd) {
            continue;
        }
        best = Some((d, e.id, q));
    }
    let (_, e, q) = best?;
    let (a, b) = (g.node(g.edge(e).a).pos, g.node(g.edge(e).b).pos);
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    // A side of the street: the one `near` is on (the left of a-b if it is
    // on the line itself).
    let (mut nx, mut ny) = (-dy, dx);
    let side = (near.x - q.x) as i128 * nx as i128 + (near.y - q.y) as i128 * ny as i128;
    if side < 0 {
        (nx, ny) = (dy, -dx);
    }
    // Facing the street: from the building towards the line.
    let face = (-nx, -ny);
    let len = (ec_sim_core::isqrt((nx as i128 * nx as i128 + ny as i128 * ny as i128) as u128)
        as i128)
        .max(1);
    let front = PosMm::new(
        q.x + div_round(nx as i128 * setback as i128, len) as i64,
        q.y + div_round(ny as i128 * setback as i128, len) as i64,
        0,
    );
    let pose = Pose { front, face };
    pose.check().ok()?;
    Some(pose)
}

/// What a building placement would do, for the preview and the command.
#[derive(Clone, Debug)]
pub struct BuildingPreview {
    pub min: PosMm,
    pub max: PosMm,
    /// Its corners in order round it (front left, front right, back right,
    /// back left): a turned building's true shape.
    pub corners: [PosMm; 4],
    pub ok: bool,
    pub reason: Option<String>,
    pub warnings: Vec<String>,
    /// With public works on: what the parish would pay for it (a public
    /// building), and the levy its builder would pay the parish (a home or
    /// shop), in pence.
    pub cost_p: i64,
    pub levy_p: i64,
    /// A government grant toward it (GP-040).
    pub grant: Option<crate::grants::GrantOffer>,
}

impl World {
    // ------------------------------------------------------------ roads

    /// Where a road end placed at `p` would land after snapping.
    pub fn road_snap(&self, p: PosMm) -> PosMm {
        match resolve(&self.graph, p) {
            Anchor::Node(n) => self.graph.node(n).pos,
            Anchor::OnEdge(_, q) => q,
            Anchor::Free(p) => p,
        }
    }

    /// Check a road without building it. Ok carries the message the build
    /// would report.
    pub fn preview_road(
        &self,
        a: PosMm,
        b: PosMm,
        kind: EdgeKind,
        bend: Option<PosMm>,
        raised: bool,
    ) -> Result<String, String> {
        let mut g = self.graph.clone();
        let rid = RoadId(self.roads.len() as u32);
        let msg = self.plan_road(&mut g, a, b, kind, bend, raised, rid)?;
        let q = self.works_quote(&Command::BuildRoad {
            a,
            b,
            kind,
            bend,
            raised,
        });
        if let Some(why) = self.works_refusal(&q) {
            return Err(why);
        }
        Ok(match q {
            Some(q) => format!(
                "{msg}; {}",
                self.works_price_note(q.p, q.payer, q.grant.as_ref())
            ),
            None => msg,
        })
    }

    pub(crate) fn cmd_build_road(
        &mut self,
        a: PosMm,
        b: PosMm,
        kind: EdgeKind,
        bend: Option<PosMm>,
        raised: bool,
    ) -> Result<String, String> {
        let mut g = self.graph.clone();
        let rid = RoadId(self.roads.len() as u32);
        let msg = self.plan_road(&mut g, a, b, kind, bend, raised, rid)?;
        let name = self.road_name(kind);
        self.graph = g;
        self.roads.push(Road {
            id: rid,
            kind,
            name,
            a,
            b,
            bend,
            raised,
            removed: false,
        });
        let mut msg = msg;
        for label in self.connect_stranded_service_accesses() {
            msg.push_str(&format!("; {label} can now take deliveries"));
        }
        self.network_changed();
        Ok(msg)
    }

    /// Goods-in doors and yard gates placed before any cart way reached them
    /// join the nearest one now in reach. Returns the doors joined.
    fn connect_stranded_service_accesses(&mut self) -> Vec<String> {
        let mut joined = Vec::new();
        for i in 0..self.accesses.len() {
            let a = &self.accesses[i];
            if a.kind != AccessKind::Service {
                continue;
            }
            let n = a.node;
            let stranded = !self.graph.adjacency[n.index()].iter().any(|e| {
                let ed = self.graph.edge(*e);
                !ed.removed && ed.kind.allows(crate::geo::Mode::Cart)
            });
            if !stranded {
                continue;
            }
            let p = self.graph.node(n).pos;
            let fps = self.graph.footprints.clone();
            let filter: fn(EdgeKind) -> bool =
                |k| matches!(k, EdgeKind::Street | EdgeKind::ServiceLane | EdgeKind::Yard);
            if let Some((e, q)) = nearest_on_edges(&self.graph, p, DOOR_REACH_MM, filter, &fps) {
                let mut g = self.graph.clone();
                if let Ok(s) = join_at(&mut g, e, q, "doorstep") {
                    let building = self.buildings[self.accesses[i].building.index()]
                        .name
                        .clone();
                    g.add_edge(n, s, EdgeKind::Yard, &format!("{building} yard"));
                    self.graph = g;
                    joined.push(self.accesses[i].label.clone());
                }
            }
        }
        joined
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn plan_road(
        &self,
        g: &mut Graph,
        a: PosMm,
        b: PosMm,
        kind: EdgeKind,
        bend: Option<PosMm>,
        raised: bool,
        rid: RoadId,
    ) -> Result<String, String> {
        if !matches!(
            kind,
            EdgeKind::Street | EdgeKind::Footpath | EdgeKind::ServiceLane
        ) {
            return Err(format!(
                "{} cannot be built with the road tool",
                kind.label()
            ));
        }
        let label = self.road_name(kind);
        let ra = resolve(g, a);
        let a_free = matches!(ra, Anchor::Free(_));
        let na = apply_anchor(g, ra, "junction")?;
        let rb = match resolve(g, b) {
            // A loose end just made for this road is not a door to join.
            Anchor::Node(n) if a_free && n == na => Anchor::Free(b),
            r => r,
        };
        let nb = apply_anchor(g, rb, "junction")?;
        if na == nb {
            return Err("both ends meet at the same point".into());
        }
        let (pa, pb) = (g.node(na).pos, g.node(nb).pos);
        let pts = road_points(pa, pb, bend, raised);
        let len: i64 = pts.windows(2).map(|w| w[0].dist_mm(w[1])).sum();
        if len < MIN_ROAD_MM {
            return Err(format!(
                "too short ({} m; at least {} m)",
                len / 1000,
                MIN_ROAD_MM / 1000
            ));
        }
        if raised && len < 2 * RAMP_MM {
            return Err(format!(
                "a bridge needs at least {} m for its ramps",
                2 * RAMP_MM / 1000
            ));
        }
        if len > MAX_ROAD_MM {
            return Err(format!(
                "too long ({} m; at most {} m per section)",
                len / 1000,
                MAX_ROAD_MM / 1000
            ));
        }
        for w in pts.windows(2) {
            if let Some(f) = g
                .footprints
                .iter()
                .find(|f| bbox_overlaps(w[0], w[1], f) && f.blocks_segment(w[0], w[1]))
            {
                return Err(format!(
                    "would run through {}",
                    self.buildings[f.building.index()].name
                ));
            }
            // Props keep their ground (Section 80); a bridge passes over.
            if !raised {
                if let Some(why) = self.prop_in_way(w[0], w[1], kind) {
                    return Err(why);
                }
                let clear = if kind == EdgeKind::Street {
                    crate::bodies::KERB_EDGE_MM
                } else {
                    crate::props::WAY_CLEAR_MM
                };
                if let Some(why) = self.annexe_near_line(w[0], w[1], clear) {
                    return Err(why);
                }
            }
            // The railway is crossed on a bridge (Section 35).
            if let Some(why) = self.rail_in_way_of_road(w[0], w[1]) {
                return Err(why);
            }
            // Nor through a castle's walls (a footpath may pass through
            // a gatehouse; Section 58).
            if let Some(why) = self.castle_in_way(w[0], w[1], kind) {
                return Err(why);
            }
            // A farm's field keeps its land (SYS-12); a footpath may cross it.
            if kind != EdgeKind::Footpath {
                if let Some(why) = self.field_in_way(w[0], w[1]) {
                    return Err(why);
                }
            }
            // Nor through a house's garden (Section 51).
            if let Some(why) = self.garden_in_way(w[0], w[1]) {
                return Err(why);
            }
            // A road laid along an existing one would look joined but not be.
            if w[0].z == 0 && w[1].z == 0 {
                if let Some(e) = g.edges.iter().find(|e| {
                    let (qa, qb) = (g.node(e.a).pos, g.node(e.b).pos);
                    !e.removed
                        && joinable(e.kind)
                        && qa.z == 0
                        && qb.z == 0
                        && collinear_overlap(w[0], w[1], qa, qb)
                }) {
                    return Err(format!(
                        "would run along {}; start or end on it instead",
                        e.label
                    ));
                }
            }
        }
        if pts.len() == 2 && g.connected_directly(na, nb) {
            return Err("those points are already joined".into());
        }
        let mut cur = na;
        let mut junctions = 0;
        let mut over: Vec<String> = Vec::new();
        let last = pts.len() - 2;
        for (k, w) in pts.windows(2).enumerate() {
            let (p, q) = (w[0], w[1]);
            let end_node = if k == last { Some(nb) } else { None };
            // Crossings with existing roads along this piece.
            let mut hits: Vec<(i128, i128, EdgeId, PosMm)> = Vec::new();
            for e in &g.edges {
                if e.removed
                    || !joinable(e.kind)
                    || e.road == Some(rid)
                    || [e.a, e.b].iter().any(|n| *n == cur || Some(*n) == end_node)
                {
                    continue;
                }
                let (qa, qb) = (g.node(e.a).pos, g.node(e.b).pos);
                let Some((pt, t, den)) = segment_crossing(p, q, qa, qb) else {
                    continue;
                };
                let z_new = p.z + ((q.z - p.z) as i128 * t / den) as i64;
                // The existing road's height where it is crossed, from its
                // own plan position (not a 3D distance).
                let z_old = closest_on_segment(pt, qa, qb).0.z;
                if (z_new - z_old).abs() >= CLEARANCE_MM {
                    if !over.contains(&e.label) {
                        over.push(e.label.clone());
                    }
                    continue;
                }
                if z_new.abs() > 500 || z_old.abs() > 500 {
                    return Err(format!(
                        "would meet {} part way up a slope; raise it fully or keep both at ground level",
                        e.label
                    ));
                }
                hits.push((t, den, e.id, PosMm::new(pt.x, pt.y, 0)));
            }
            // Order along the piece (compare t1/d1 < t2/d2 exactly).
            hits.sort_by(|x, y| (x.0 * y.1).cmp(&(y.0 * x.1)).then(x.2.cmp(&y.2)));
            for (_, _, e, pt) in &hits {
                let n = join_at(g, *e, *pt, "junction")?;
                if n != cur && Some(n) != end_node {
                    g.add_road_edge(cur, n, kind, &label, Some(rid));
                    cur = n;
                    junctions += 1;
                }
            }
            let next = match end_node {
                Some(n) => n,
                // A bend or bridge vertex that falls exactly on an existing
                // road: neither neighbouring piece sees a strict crossing.
                None => match vertex_on_road(g, q, rid, cur) {
                    Some((e, z_old)) if (q.z - z_old).abs() >= CLEARANCE_MM => {
                        let l = g.edge(e).label.clone();
                        if !over.contains(&l) {
                            over.push(l);
                        }
                        g.add_node(q, "bridge")
                    }
                    Some((e, z_old)) if q.z.abs() > 500 || z_old.abs() > 500 => {
                        return Err(format!(
                            "would meet {} part way up a slope; raise it fully or keep both at ground level",
                            g.edge(e).label
                        ));
                    }
                    Some((e, _)) => {
                        let n = join_at(g, e, PosMm::new(q.x, q.y, 0), "junction")?;
                        if n != cur {
                            junctions += 1;
                        }
                        n
                    }
                    None => g.add_node(q, if q.z > 0 { "bridge" } else { "bend" }),
                },
            };
            if next != cur && !g.connected_directly(cur, next) {
                g.add_road_edge(cur, next, kind, &label, Some(rid));
            }
            cur = next;
        }
        let mut msg = format!("built {label}: {} m", len / 1000);
        if bend.is_some() {
            msg.push_str(", curved");
        }
        if raised {
            msg.push_str(", on a bridge");
            if !over.is_empty() {
                msg.push_str(&format!(" over {}", over.join(", ")));
            }
        }
        if junctions > 0 {
            msg.push_str(&format!(", {junctions} new junction(s)"));
        }
        Ok(msg)
    }

    /// Name the next road of a kind: "Road 3", "Footpath 1", ...
    pub(crate) fn road_name(&self, kind: EdgeKind) -> String {
        let n = self.roads.iter().filter(|r| r.kind == kind).count();
        format!("{} {}", kind_name(kind), n + 1)
    }

    // ------------------------------------------------------------ buildings

    pub fn preview_building(&self, def_id: &str, front: PosMm, rot: u32) -> BuildingPreview {
        self.preview_place(&Command::PlaceBuilding {
            def: def_id.to_string(),
            front,
            rot,
        })
    }

    /// What placing a building at any angle would do (SYS-03).
    pub fn preview_building_at(&self, def_id: &str, pose: Pose) -> BuildingPreview {
        self.preview_place(&Command::PlaceBuildingAt {
            def: def_id.to_string(),
            front: pose.front,
            face_x: pose.face.0,
            face_y: pose.face.1,
        })
    }

    /// What placing a building in freedom mode would do (GP-001).
    pub fn preview_building_free(&self, def_id: &str, pose: Pose) -> BuildingPreview {
        self.preview_place(&Command::PlaceBuildingFree {
            def: def_id.to_string(),
            front: pose.front,
            face_x: pose.face.0,
            face_y: pose.face.1,
        })
    }

    /// The preview of a `PlaceBuilding`, `PlaceBuildingAt` or
    /// `PlaceBuildingFree` command.
    pub(crate) fn preview_place(&self, c: &Command) -> BuildingPreview {
        let Some((def_id, pose)) = placing(c) else {
            unreachable!("only placing commands are previewed here")
        };
        let at = match &pose {
            Ok(p) => p.front,
            Err(_) => c.placed_front().unwrap_or_default(),
        };
        let refused = |reason: String| BuildingPreview {
            min: at,
            max: at,
            corners: [at; 4],
            ok: false,
            reason: Some(reason),
            warnings: vec![],
            cost_p: 0,
            levy_p: 0,
            grant: None,
        };
        let def = match self.def_or_reason(def_id) {
            Ok(d) => d,
            Err(e) => return refused(e),
        };
        let pose = match pose {
            Ok(p) => p,
            Err(e) => return refused(e),
        };
        let fp = pose.footprint(&def, BuildingId(self.buildings.len() as u32));
        let (min, max, corners) = (fp.min, fp.max, fp.corners());
        let mut g = self.graph.clone();
        let q = self.works_quote(c);
        let cost_p = q.as_ref().map_or(0, |q| q.p);
        let grant = q.as_ref().and_then(|q| q.grant.clone());
        let levy_p = if self.works.mode == crate::works::WorksMode::Off {
            0
        } else {
            crate::works::building_levy(&def)
        };
        // Nothing before its time (SYS-15), then the site, then the
        // money.
        let planned = self
            .available_now(def_id)
            .and_then(|_| self.unlocked(def_id))
            .and_then(|_| self.plan_building(&mut g, &def, Site::Pose(pose), None, c.placed_free()))
            .and_then(|(_, warnings)| match self.works_refusal(&q) {
                Some(why) => Err(why),
                None => Ok(warnings),
            });
        let (ok, reason, warnings) = match planned {
            Ok(w) => (true, None, w),
            Err(r) => (false, Some(r), vec![]),
        };
        BuildingPreview {
            min,
            max,
            corners,
            ok,
            reason,
            warnings,
            cost_p,
            levy_p,
            grant,
        }
    }

    /// Lays out the footprint and door connections on `g`. Returns the access
    /// nodes in definition order, plus warnings.
    pub(crate) fn plan_building(
        &self,
        g: &mut Graph,
        def: &BuildingDef,
        site: Site,
        own_plot: Option<(u32, u32)>,
        free: bool,
    ) -> Result<(Vec<NodeId>, Vec<String>), String> {
        site.check()?;
        let fp = site.footprint(def, BuildingId(self.buildings.len() as u32));
        let mut warnings = Vec::new();
        for o in g.footprints.iter().filter(|f| f.overlaps(&fp)) {
            let name = &self.buildings[o.building.index()].name;
            if !free {
                return Err(format!("overlaps {name}"));
            }
            // Freedom mode (GP-001): decoration may overlap, structure and
            // ways in may not.
            let depth = o.overlap_depth_mm(&fp);
            if depth > FREE_OVERLAP_MM {
                return Err(format!(
                    "runs {} into {name}: even in freedom mode walls may run into a neighbour's by {} at most",
                    metres(depth),
                    metres(FREE_OVERLAP_MM)
                ));
            }
            if let Some(a) = self.buildings[o.building.index()]
                .accesses
                .iter()
                .find(|a| {
                    let n = g.node(self.accesses[a.index()].node).pos;
                    // On the new wall line counts: a door opening onto a wall
                    // is blocked (review).
                    n.z == 0 && fp.contains(n)
                })
            {
                let label = &self.accesses[a.index()].label;
                let door = label.strip_prefix(name.as_str()).unwrap_or(label).trim();
                return Err(format!("would block {name}'s {}", door.to_lowercase()));
            }
            if let Some(a) = def
                .accesses
                .iter()
                .find(|a| a.floor == 0 && o.contains(site.access(def, a)))
            {
                return Err(format!(
                    "its {} would open into {name}",
                    a.label.to_lowercase()
                ));
            }
            warnings.push(format!(
                "walls run {} into {name} (freedom mode)",
                metres(depth)
            ));
        }
        for e in &g.edges {
            if e.removed {
                continue;
            }
            let (p, q) = (g.node(e.a).pos, g.node(e.b).pos);
            if bbox_overlaps(p, q, &fp) && fp.blocks_segment(p, q) {
                return Err(format!("would sit on {}", e.label));
            }
        }
        if let Some(why) = self.designed_street_under(&fp) {
            return Err(why);
        }
        if let Some(why) = self.prop_under(&fp) {
            return Err(why);
        }
        if let Some(why) = self.annexe_under(&fp) {
            return Err(why);
        }
        if let Some(b) = self.brook_under(&fp) {
            return Err(format!("would stand in {b}"));
        }
        if let Some(f) = self.field_under(&fp) {
            return Err(format!("would stand in {f}"));
        }
        if let Some(d) = self.defence_under(&fp) {
            return Err(format!("would stand on {d}"));
        }
        if let Some(why) = self.rail_under(&fp) {
            return Err(why);
        }
        if let Some(why) = self.castle_under(&fp) {
            return Err(why);
        }
        // Not on a plot zoned along a street, or in a plot's garden
        // (Section 51), unless this is that plot's own house.
        if let Some(why) = self.plot_under(&fp, own_plot) {
            return Err(why);
        }
        g.footprints.push(fp);
        let mut nodes = Vec::new();
        // Door and landing nodes by (x, y, floor), shared by doors at one spot.
        let mut spots: std::collections::BTreeMap<(i64, i64, u32), NodeId> = Default::default();
        for a in &def.accesses {
            let p = site.access(def, a);
            if a.floor > 0 {
                let Some(&ground) = spots.get(&(a.x, a.y, 0)) else {
                    return Err(format!("{}: upper door has no stair door below it", def.id));
                };
                let mut below = ground;
                for f in 1..=a.floor {
                    below = match spots.get(&(a.x, a.y, f)) {
                        Some(n) => *n,
                        None => {
                            let pz = PosMm::new(p.x, p.y, f as i64 * STOREY_MM);
                            let n = g.add_node(pz, &format!("floor {f} landing"));
                            g.add_timed_edge(
                                below,
                                n,
                                EdgeKind::Stair,
                                &format!("{} stair", def.name),
                                STAIR_MM_PER_STOREY,
                            );
                            spots.insert((a.x, a.y, f), n);
                            n
                        }
                    };
                }
                nodes.push(below);
                continue;
            }
            if let Some(n) = spots.get(&(a.x, a.y, 0)) {
                nodes.push(*n);
                continue;
            }
            let n = g.add_node(p, a.label);
            spots.insert((a.x, a.y, 0), n);
            let (filter, kind): (fn(EdgeKind) -> bool, EdgeKind) = match a.kind {
                AccessKind::Service => (
                    |k| matches!(k, EdgeKind::Street | EdgeKind::ServiceLane | EdgeKind::Yard),
                    EdgeKind::Yard,
                ),
                _ => (|k| k == EdgeKind::Street, EdgeKind::Footpath),
            };
            let fps = g.footprints.clone();
            match nearest_on_edges(g, p, DOOR_REACH_MM, filter, &fps) {
                Some((e, q)) => {
                    let s = join_at(g, e, q, "doorstep")?;
                    let label = match kind {
                        EdgeKind::Yard => format!("{} yard", def.name),
                        _ => format!("{} path", def.name),
                    };
                    g.add_edge(n, s, kind, &label);
                }
                None => match a.kind {
                    AccessKind::Service => warnings.push(format!(
                        "{} has no cart way within {} m: deliveries cannot reach it yet",
                        a.label,
                        DOOR_REACH_MM / 1000
                    )),
                    _ => {
                        return Err(format!(
                            "{} needs a street within {} m",
                            a.label,
                            DOOR_REACH_MM / 1000
                        ))
                    }
                },
            }
            nodes.push(n);
        }
        // An underground station (Section 46): its platform lies below the
        // entrance, reached by the escalators and passages, timed.
        if def.id == crate::lines::METRO_DEF && nodes.len() == 2 {
            let top = g.node(nodes[1]).pos;
            let plat = g.add_node(
                PosMm::new(top.x, top.y, top.z - crate::lines::METRO_DEPTH_MM),
                "platform",
            );
            g.add_timed_edge(
                nodes[1],
                plat,
                EdgeKind::Stair,
                &format!("{} escalators", def.name),
                crate::lines::access_walk_mm(),
            );
            nodes[0] = plat;
        }
        Ok((nodes, warnings))
    }

    /// A new building's name: "Cottage 3"; a station takes its village's
    /// name ("Thornley station").
    fn new_building_name(&self, def: &content::BuildingDef, front: PosMm, same: usize) -> String {
        if def.id == "ec.station" && !self.region.villages.is_empty() {
            let v = crate::region::nearest(&self.region.villages, front);
            let base = format!("{} station", self.village_name(v));
            if !self.buildings.iter().any(|b| b.name == base) {
                return base;
            }
        }
        format!("{} {}", def.name, same + 1)
    }

    /// `PlaceBuilding` and `PlaceBuildingAt`.
    pub(crate) fn cmd_place_building(&mut self, c: &Command) -> Result<String, String> {
        let Some((def_id, pose)) = placing(c) else {
            unreachable!("only placing commands are placed here")
        };
        let def_id = def_id.to_string();
        // Built mirrored (Section 74): a definition the same both ways
        // round is refused with the reason.
        let mirror = def_id.ends_with(crate::looks::MIRRORED);
        let def = self.def_or_reason(&def_id)?;
        let pose = pose?;
        let turned = matches!(
            c,
            Command::PlaceBuildingAt { .. } | Command::PlaceBuildingFree { .. }
        );
        let (b, m) = self.build_on_free(&def, Site::Pose(pose), None, turned, c.placed_free())?;
        if mirror {
            self.looks_built_mirrored(b);
            return Ok(format!("{m} (mirrored)"));
        }
        Ok(m)
    }

    /// Builds `def` on `site`: named `name` (or as usual), fitted to a plot
    /// (`plot`: zone and plot, whose own land it may stand on), and its
    /// true corners kept when `record` (a building placed at any angle, or
    /// fitted to a shape).
    pub(crate) fn build_on(
        &mut self,
        def: &BuildingDef,
        site: Site,
        named: Option<(String, (u32, u32))>,
        record: bool,
    ) -> Result<(BuildingId, String), String> {
        self.build_on_free(def, site, named, record, false)
    }

    /// [`World::build_on`], in freedom mode when `free` (GP-001).
    pub(crate) fn build_on_free(
        &mut self,
        def: &BuildingDef,
        site: Site,
        named: Option<(String, (u32, u32))>,
        record: bool,
        free: bool,
    ) -> Result<(BuildingId, String), String> {
        let def = def.clone();
        let front = site.front();
        let own_plot = named.as_ref().map(|n| n.1);
        let mut g = self.graph.clone();
        let (nodes, warnings) = self.plan_building(&mut g, &def, site, own_plot, free)?;
        self.graph = g;
        let bid = BuildingId(self.buildings.len() as u32);
        let same = self.building_defs.iter().filter(|d| *d == def.id).count();
        let name = match named {
            Some((n, _)) => n,
            None => self.new_building_name(&def, front, same),
        };
        let mut units = Vec::new();
        for u in &def.units {
            let id = UnitId(self.units.len() as u32);
            self.units.push(Unit {
                id,
                building: bid,
                floor: u.floor,
                usage: u.usage,
                label: u.label.to_string(),
            });
            units.push(id);
        }
        let mut accesses = Vec::new();
        for (a, n) in def.accesses.iter().zip(&nodes) {
            let id = AccessId(self.accesses.len() as u32);
            self.accesses.push(AccessPoint {
                id,
                building: bid,
                unit: units[a.unit],
                kind: a.kind,
                node: *n,
                label: format!("{name} {}", a.label),
            });
            accesses.push(id);
        }
        self.buildings.push(Building {
            id: bid,
            name: name.clone(),
            units: units.clone(),
            accesses: accesses.clone(),
        });
        self.building_defs.push(def.id.to_string());
        if record {
            // Where and which way it stands (SYS-03).
            let face = match site {
                Site::Pose(p) => p.face,
                Site::Shape(c) => crate::zoning::outward(&c),
            };
            self.placement.placed.push(crate::placement::Placed {
                building: bid,
                front,
                face,
                corners: site.corners(&def).to_vec(),
            });
        }
        // Heritage: its record starts today.
        self.condition_built(bid);
        let mut unit_places = Vec::new();
        for (ui, u) in def.units.iter().enumerate() {
            let pick = |svc: bool| {
                let mine = |a: &&content::AccessDef| {
                    a.unit == ui && (a.kind == AccessKind::Service) == svc
                };
                def.accesses
                    .iter()
                    .position(|a| mine(&a) && a.floor == u.floor)
                    .or_else(|| def.accesses.iter().position(|a| mine(&a)))
            };
            let Some(ai) = pick(false).or_else(|| pick(true)) else {
                unit_places.push(None);
                continue;
            };
            let pid = PlaceId(self.places.len() as u32);
            // The first unit carries the building's name; others add their own.
            let pname = if ui == 0 && (def.units.len() == 1 || u.usage != UnitUse::Dwelling) {
                name.clone()
            } else {
                format!("{name}, {}", u.label.to_lowercase())
            };
            self.places.push(Place {
                id: pid,
                name: pname.clone(),
                kind: u.place,
                building: bid,
                unit: units[ui],
                access: accesses[ai],
                node: nodes[ai],
            });
            unit_places.push(Some(pid));
            if u.usage == UnitUse::Retail {
                if let Some(si) = pick(true) {
                    let sid = ShopId(self.shops.len() as u32);
                    self.shops.push(Shop {
                        id: sid,
                        name: pname,
                        place: pid,
                        unit: units[ui],
                        service_access: accesses[si],
                        shelf_units: 0,
                        till_p: 0,
                        price_p: if self.finance.enabled {
                            crate::economy::OPENING_PRICE_P
                        } else {
                            240
                        },
                        // Open while the staff are due: a village shop runs
                        // seven till seven (the frozen acceptance fixture
                        // keeps its own 07:30-18:00).
                        opens: def
                            .jobs
                            .iter()
                            .filter(|j| j.unit == ui)
                            .map(|j| j.start)
                            .min()
                            .unwrap_or(7 * ec_sim_core::TICKS_PER_HOUR),
                        closes: def
                            .jobs
                            .iter()
                            .filter(|j| j.unit == ui)
                            .map(|j| j.end)
                            .max()
                            .unwrap_or(19 * ec_sim_core::TICKS_PER_HOUR),
                        sales_units: 0,
                        unmet_visits: 0,
                        last_unmet: None,
                    });
                    if def.opening_stock > 0 {
                        self.shops[sid.index()].shelf_units = def.opening_stock;
                        self.transfer(
                            Ledger::Stock,
                            Account::External,
                            Account::Shelf(sid),
                            def.opening_stock,
                            "opening stock",
                            None,
                        );
                    }
                }
            }
        }
        let mut first_job: BTreeMap<usize, JobId> = BTreeMap::new();
        for j in &def.jobs {
            if let Some(place) = unit_places[j.unit] {
                let id = JobId(self.jobs.len() as u32);
                first_job.entry(j.unit).or_insert(id);
                self.jobs.push(Job {
                    id,
                    place,
                    title: j.title.to_string(),
                    holder: None,
                    start_tod: j.start,
                    end_tod: j.end,
                    days: j.days,
                });
            }
        }
        // Each trading unit is run by a business; the first job listed for it
        // is the proprietor's. Schools are public and run by the parish.
        if self.finance.enabled {
            for (ui, u) in def.units.iter().enumerate() {
                let Some(place) = unit_places[ui] else {
                    continue;
                };
                let kind = match u.place {
                    PlaceKind::Shop => BusinessKind::Shop,
                    PlaceKind::Pub => BusinessKind::Pub,
                    PlaceKind::Workshop => BusinessKind::Workshop,
                    PlaceKind::Depot => BusinessKind::Carrier,
                    PlaceKind::Farm => BusinessKind::Farm,
                    _ => continue,
                };
                let shop = self.shops.iter().find(|s| s.place == place).map(|s| s.id);
                self.open_business(place, kind, shop, first_job.get(&ui).copied());
            }
        }
        self.network_changed();
        if def.units.iter().any(|u| u.place == PlaceKind::BusStop) {
            self.bus_stop_built();
        }
        let mut msg = format!("built {name}");
        for w in warnings {
            msg.push_str("; warning: ");
            msg.push_str(&w);
        }
        Ok((bid, msg))
    }

    /// Household size limit for a dwelling place.
    pub fn dwelling_capacity(&self, place: PlaceId) -> u32 {
        let p = self.place(place);
        let b = &self.buildings[p.building.index()];
        let def = self
            .building_defs
            .get(b.id.index())
            .and_then(|d| self.def_ref(d));
        let cap = match def {
            Some(def) => b
                .units
                .iter()
                .position(|u| *u == p.unit)
                .and_then(|i| def.units.get(i))
                .map(|u| u.capacity)
                .unwrap_or(4),
            None => 4,
        };
        // A bedroom added by building works (Section 54).
        cap + self.rooms_added(b.id)
    }
}

// ---------------------------------------------------------------- removal

/// What removing a road would do, shown before the player commits.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RemovalReport {
    /// Places that can be reached on foot from the region now but not after.
    pub cut_off: Vec<PlaceId>,
    /// Goods-in approaches that lose cart access from the region.
    pub deliveries_cut: Vec<AccessId>,
    /// People walking along the road who will take another way.
    pub rerouted: Vec<ResidentId>,
    /// People walking along it who will turn back.
    pub turned_back: Vec<ResidentId>,
    /// People who drive to work in the towns and would have no road out for
    /// the car: they give up those posts.
    pub commutes_lost: Vec<ResidentId>,
}

pub(crate) enum WalkFix {
    Reroute(ec_sim_core::Route, PlaceId),
    TurnBack(ec_sim_core::Route, PlaceId),
}

impl World {
    pub(crate) fn road_edges(&self, r: RoadId) -> Vec<EdgeId> {
        self.graph
            .edges
            .iter()
            .filter(|e| !e.removed && e.road == Some(r))
            .map(|e| e.id)
            .collect()
    }

    /// For a walker or driver whose remaining way uses a removed edge, the
    /// new route (same start, same travelled prefix) to the destination or
    /// back where they came from.
    fn walk_fix(&self, g: &mut Graph, rid: ResidentId) -> Option<Result<WalkFix, ()>> {
        self.trip_fix(g, rid, |g, e, _| g.edge(e).removed, false)
            .map(|(_, fix)| fix)
    }

    /// For a walker or driver whose way ahead (after the piece they are on)
    /// uses an edge `blocked` for them (`true`: driving), the first such edge
    /// and the new route (same start, same travelled prefix) to the
    /// destination or back where they came from. A driver coming home from
    /// the towns is sent back there only if `back_to_region`.
    pub(crate) fn trip_fix(
        &self,
        g: &mut Graph,
        rid: ResidentId,
        blocked: impl Fn(&Graph, EdgeId, bool) -> bool,
        back_to_region: bool,
    ) -> Option<(EdgeId, Result<WalkFix, ()>)> {
        let (t, drive) = match &self.resident(rid).state {
            ResState::Walking(t) => (t, false),
            ResState::Driving(t) => (t, true),
            _ => return None,
        };
        if t.route.edges.is_empty() {
            return None;
        }
        let since = self.tick.saturating_sub(t.depart);
        let done = if drive {
            let dt = self.drive_times(t.from, t.to, t.route.length_mm);
            self.transport
                .driven_by(rid)
                .and_then(|c| self.traffic.mover(MoverId::Car(c)))
                .map(|m| m.mm_at(self.tick))
                .unwrap_or((since.saturating_sub(dt.before) as i64) * self.car_speed(rid))
        } else {
            self.walk_mm_at(rid, self.tick)
                .unwrap_or((since as i64) * self.walk_speed(rid))
        };
        let mut cum = 0;
        let mut i = 0;
        while i + 1 < t.route.edges.len() && cum + g.edge(t.route.edges[i]).length_mm <= done {
            cum += g.edge(t.route.edges[i]).length_mm;
            i += 1;
        }
        // They finish the piece they are on; only the way ahead matters.
        let first = *t.route.edges[i + 1..]
            .iter()
            .find(|e| blocked(g, **e, drive))?;
        let here = t.route.nodes[i + 1];
        let prefix_len = cum + g.edge(t.route.edges[i]).length_mm;
        let join = |p: ec_sim_core::Route| ec_sim_core::Route {
            nodes: t.route.nodes[..=i + 1]
                .iter()
                .chain(&p.nodes[1..])
                .copied()
                .collect(),
            edges: t.route.edges[..=i]
                .iter()
                .chain(&p.edges)
                .copied()
                .collect(),
            length_mm: prefix_len + p.length_mm,
        };
        let find = |g: &mut Graph, to: NodeId| {
            if drive {
                crate::transport::drive_path(g, here, to)
            } else {
                g.route(here, to, crate::geo::Mode::Walk)
            }
        };
        if let Ok(p) = find(g, self.place(t.to).node) {
            return Some((first, Ok(WalkFix::Reroute(join(p), t.to))));
        }
        // A driver coming home from the towns is never sent back there with
        // no road home (unless they can wait there for it to open).
        if drive && self.is_region(t.from) && !back_to_region {
            return Some((first, Err(())));
        }
        if let Ok(p) = find(g, self.place(t.from).node) {
            return Some((first, Ok(WalkFix::TurnBack(join(p), t.from))));
        }
        Some((first, Err(())))
    }

    /// Send `rid`, on foot or at the wheel, on `route` (same start, same
    /// travelled prefix) to `to`, noting why. Somewhere other than where
    /// they were going is a trip with purpose `back` (None: home, or out).
    /// The household, if it was a care trip that now fails: it replans.
    pub(crate) fn redirect_trip(
        &mut self,
        rid: ResidentId,
        route: ec_sim_core::Route,
        to: PlaceId,
        note: String,
        back: Option<Purpose>,
    ) -> Option<HouseholdId> {
        let mut broken = None;
        let care = self.on_care_trip(rid);
        let tick = self.tick;
        let res = self.resident(rid);
        let Some(t) = res.state.trip() else {
            return broken;
        };
        let arrive = if matches!(res.state, ResState::Driving(_)) {
            let dt = self.drive_times_at(t.from, to, route.length_mm, self.car_speed(rid));
            t.depart + dt.before + dt.driving + dt.after
        } else {
            let speed = self.walk_speed(rid);
            t.depart + ((route.length_mm + speed - 1) / speed) as ec_sim_core::Tick
        };
        let res = &mut self.residents[rid.index()];
        let home = res.home;
        let Some(t) = res.state.trip_mut() else {
            return broken;
        };
        if care && to != t.to {
            res.today.missed += 1;
            res.exception(tick, note.clone());
            broken = Some(res.household);
        }
        let Some(t) = res.state.trip_mut() else {
            return broken;
        };
        t.arrive = arrive;
        // Farm workers stay on farm work wherever they end up (SYS-12):
        // the farm sends them on again from there.
        if to != t.to && t.purpose != Purpose::FarmWork {
            t.purpose = match back {
                Some(p) => p,
                None if to == home => Purpose::Home,
                None => Purpose::Leisure,
            };
        }
        t.to = to;
        t.route = route;
        let arrive = t.arrive.max(self.tick);
        res.trip_seq += 1;
        res.last_note = note;
        let seq = res.trip_seq;
        if let ResState::Driving(t) = &res.state {
            // The car goes on under junction control along the new way.
            let (route, depart, from, to) = (t.route.clone(), t.depart, t.from, t.to);
            let before = self.drive_times(from, to, route.length_mm).before;
            if let Some(car) = self.transport.driven_by(rid) {
                let id = MoverId::Car(car);
                let waited = self.traffic.mover(id).map(|m| m.waited).unwrap_or(0);
                let speed = self.car_speed(rid);
                self.set_motion(
                    id,
                    &route,
                    depart + before,
                    waited,
                    speed,
                    crate::traffic::CAR_SPACE_MM,
                );
                return broken;
            }
        }
        self.schedule(arrive, crate::world::Event::Arrive { resident: rid, seq });
        broken
    }

    /// Check a road removal and report its consequences.
    pub fn preview_remove_road(&self, r: RoadId) -> Result<RemovalReport, String> {
        let road = self.roads.get(r.index()).ok_or("no such road")?;
        if road.removed {
            return Err(format!("{} is already gone", road.name));
        }
        let edges = self.road_edges(r);
        if let Some(e) = edges
            .iter()
            .find(|e| self.graph.edge(**e).closed_by.is_some())
        {
            return Err(format!(
                "{} is closed for repair; wait until the works finish",
                self.graph.edge(*e).label
            ));
        }
        let mut g = self.graph.clone();
        for e in &edges {
            g.edges[e.index()].removed = true;
        }
        if let Some(why) = self.line_broken_by(&g) {
            return Err(format!("{} cannot go: {why}", road.name));
        }
        let mut rep = RemovalReport::default();
        if let Some(gw) = self.gateway_place() {
            let from = self.place(gw).node;
            let (before, after) = (
                self.graph.reachable_from(from, crate::geo::Mode::Walk),
                g.reachable_from(from, crate::geo::Mode::Walk),
            );
            for p in &self.places {
                if p.id != gw && before[p.node.index()] && !after[p.node.index()] {
                    rep.cut_off.push(p.id);
                }
            }
            let (before, after) = (
                self.graph.reachable_from(from, crate::geo::Mode::Cart),
                g.reachable_from(from, crate::geo::Mode::Cart),
            );
            for a in self
                .accesses
                .iter()
                .filter(|a| a.kind == AccessKind::Service)
            {
                if before[a.node.index()] && !after[a.node.index()] {
                    rep.deliveries_cut.push(a.id);
                }
            }
        }
        let mut stranded = 0;
        for res in &self.residents {
            match self.walk_fix(&mut g, res.id) {
                None => {}
                Some(Ok(WalkFix::Reroute(..))) => rep.rerouted.push(res.id),
                Some(Ok(WalkFix::TurnBack(..))) => rep.turned_back.push(res.id),
                Some(Err(())) => stranded += 1,
            }
        }
        if stranded > 0 {
            return Err(format!(
                "{stranded} people travelling on it would be stranded with no way on or back; wait for them to pass"
            ));
        }
        // The county bus: a bus in the village must not be on the road, must
        // still have a road back to the towns, and must still reach the stop
        // of everyone on board. A bus still coming from the towns (off the
        // map) must still reach the stop of everyone on board from the
        // county boundary.
        if self.bus.enabled {
            let boundary = self.bus_times().boundary;
            for r in &self.bus.runs {
                let on_map = matches!(
                    r.phase,
                    RunPhase::Driving | RunPhase::AtStop | RunPhase::Held
                );
                let coming = matches!(r.phase, RunPhase::HeldInTowns | RunPhase::ToBoundary);
                if !on_map && !coming {
                    continue;
                }
                let from = if on_map {
                    if let Some(leg) = &r.leg {
                        if leg.route.edges.iter().any(|e| edges.contains(e)) {
                            return Err(format!(
                                "the county bus ({}) is on {}; wait a minute for it to pass",
                                r.bus, road.name
                            ));
                        }
                    }
                    let from = r
                        .leg
                        .as_ref()
                        .map(|l| *l.route.nodes.last().unwrap())
                        .unwrap_or(r.at);
                    let back = boundary
                        .is_some_and(|b| g.route_through_closures(from, b, Mode::Car).is_some());
                    if !back {
                        return Err(format!(
                            "the county bus ({}) would have no road back to the towns; wait until it has gone",
                            r.bus
                        ));
                    }
                    from
                } else {
                    match boundary {
                        Some(b) => b,
                        None => continue,
                    }
                };
                let lost = r
                    .riders
                    .iter()
                    .filter(|x| !self.is_region(x.to))
                    .filter(|x| {
                        crate::transport::kerb_path(&g, self.place(x.to).node)
                            .and_then(|k| {
                                g.route_through_closures(from, *k.nodes.last().unwrap(), Mode::Car)
                            })
                            .is_none()
                    })
                    .count();
                if lost > 0 {
                    return Err(if on_map {
                        format!(
                            "{lost} people on the county bus would not get to their stop; wait until it has gone"
                        )
                    } else {
                        format!(
                            "{lost} people on the county bus coming from the towns would not get to their stop; wait until they are home"
                        )
                    });
                }
            }
        }
        // People at work in the towns must still be able to get home (by car
        // or by bus), and those who go there from home must still have a way
        // out.
        if let (Some(gw), Some(region)) = (self.gateway_place(), self.transport.region) {
            let gw = self.place(gw).node;
            let ways = WaysOut::new(&g, gw, &self.places);
            // Only a way the removal itself takes counts (Section 72:
            // while works shut the road out, every removal was refused,
            // the works blamed on it).
            let before = WaysOut::new(&self.graph, gw, &self.places);
            let mut away = 0;
            let mut away_bus = 0;
            for res in &self.residents {
                // (Drivers coming home are rerouted or counted as stranded
                // above; drivers heading out who are turned back are fine.)
                let in_towns = match &res.state {
                    ResState::At(p) => *p == region,
                    ResState::Driving(t) => t.to == region && !rep.turned_back.contains(&res.id),
                    ResState::Riding { to, .. } => *to == region,
                    _ => false,
                };
                if !in_towns {
                    continue;
                }
                let home = self.place(res.home).node;
                if self.commuter_car(res.id).is_some() {
                    if ways.loses_car(&g, &before, &self.graph, home) {
                        away += 1;
                    }
                } else if self.bus.enabled && before.by_bus(home) && !ways.by_bus(home) {
                    away_bus += 1;
                }
            }
            if away > 0 {
                return Err(format!(
                    "{away} people driving to or at work in the towns would have no road home for the car; wait until they are back"
                ));
            }
            if away_bus > 0 {
                return Err(format!(
                    "{away_bus} people at work in the towns would have no bus home; wait until they are back"
                ));
            }
            for &j in &self.transport.posts {
                let Some(rid) = self.jobs[j.index()].holder else {
                    continue;
                };
                let home = self.place(self.resident(rid).home).node;
                let lost = if self.commuter_car(rid).is_some() {
                    ways.loses_car(&g, &before, &self.graph, home)
                } else {
                    before.by_bus(home) && !ways.by_bus(home)
                };
                if lost {
                    rep.commutes_lost.push(rid);
                }
            }
            rep.commutes_lost.sort();
        }
        Ok(rep)
    }

    pub(crate) fn cmd_remove_road(&mut self, r: RoadId) -> Result<String, String> {
        let rep = self.preview_remove_road(r)?;
        for e in self.road_edges(r) {
            self.graph.edges[e.index()].removed = true;
        }
        self.roads[r.index()].removed = true;
        let name = self.roads[r.index()].name.clone();
        let mut g = self.graph.clone();
        // Households whose school run was turned back: they replan.
        let mut care_broken: Vec<HouseholdId> = Vec::new();
        for rid in rep.rerouted.iter().chain(&rep.turned_back) {
            let fix = self.walk_fix(&mut g, *rid);
            let (route, to, note) = match fix {
                Some(Ok(WalkFix::Reroute(route, to))) => {
                    (route, to, format!("took another way: {name} was removed"))
                }
                Some(Ok(WalkFix::TurnBack(route, to))) => (
                    route,
                    to,
                    format!("turned back: {name} was removed and there is no other way"),
                ),
                _ => continue,
            };
            if let Some(h) = self.redirect_trip(*rid, route, to, note, None) {
                care_broken.push(h);
            }
        }
        // Commuters with no way out give up their posts in the towns.
        for rid in &rep.commutes_lost {
            let by_car = self.commuter_car(*rid);
            if let Some(car) = by_car {
                self.transport.vehicles[car.index()].commuter = None;
            }
            if let Some((title, _)) = self.give_up_job(*rid) {
                let tick = self.tick;
                let note = if by_car.is_some() {
                    format!(
                        "gave up work as {title}: {name} was removed and the car has no road out"
                    )
                } else {
                    format!(
                        "gave up work as {title}: {name} was removed and no bus calls near home"
                    )
                };
                let res = &mut self.residents[rid.index()];
                res.seeking_work = true;
                res.exception(tick, note.clone());
                res.last_note = note;
            }
        }
        self.network_changed();
        care_broken.sort();
        care_broken.dedup();
        for h in care_broken {
            let t = self.tick;
            self.schedule(t, crate::world::Event::Replan { household: h });
        }
        let mut msg = format!("removed {name}");
        let n = |v: usize, what: &str| format!("; {v} {what}");
        if !rep.cut_off.is_empty() {
            msg.push_str(&n(
                rep.cut_off.len(),
                "place(s) can no longer be reached on foot",
            ));
        }
        if !rep.deliveries_cut.is_empty() {
            msg.push_str(&n(rep.deliveries_cut.len(), "goods-in(s) lost cart access"));
        }
        if !rep.rerouted.is_empty() {
            msg.push_str(&n(rep.rerouted.len(), "on it took another way"));
        }
        if !rep.turned_back.is_empty() {
            msg.push_str(&n(rep.turned_back.len(), "on it turned back"));
        }
        if !rep.commutes_lost.is_empty() {
            msg.push_str(&n(
                rep.commutes_lost.len(),
                "gave up work in the towns (no way out by car or bus)",
            ));
        }
        Ok(msg)
    }
}

/// Who still has a way out to the towns on a network, worked out once for
/// the whole town: by car, from the kerb by the door to the boundary's kerb
/// on roads open now; by bus, a walk (roads closed for now counted) to a
/// stop the bus still reaches from the boundary (closed roads counted too,
/// as the timetable is planned on the roads as built). The same answers as
/// a route search for each home, which at 10,000 people meant thousands of
/// searches each time a street was taken away (T-15).
pub(crate) struct WaysOut {
    /// Labels: kerbs that share one can reach each other by car now.
    car: Vec<u32>,
    /// The same on the roads built, open or not.
    car_built: Vec<u32>,
    gw_kerb: Option<NodeId>,
    /// Labels: who can walk to whom, closed or not.
    walk: Vec<u32>,
    /// The walk labels of stops the bus reaches.
    served: std::collections::BTreeSet<u32>,
}

impl WaysOut {
    pub(crate) fn new(g: &Graph, gw: NodeId, places: &[Place]) -> WaysOut {
        let gw_kerb = crate::transport::kerb_path(g, gw).map(|r| *r.nodes.last().unwrap());
        let car = g.components(Mode::Car);
        let car_built = g.components_built(Mode::Car);
        let walk = g.components_built(Mode::Walk);
        let mut served = std::collections::BTreeSet::new();
        if let Some(b) = gw_kerb {
            let built = &car_built;
            for p in places.iter().filter(|p| p.kind == PlaceKind::BusStop) {
                if crate::transport::kerb_path(g, p.node)
                    .is_some_and(|k| built[k.nodes.last().unwrap().index()] == built[b.index()])
                {
                    served.insert(walk[p.node.index()]);
                }
            }
        }
        WaysOut {
            car,
            car_built,
            gw_kerb,
            walk,
            served,
        }
    }

    /// Can a car get between the boundary and `home` on roads open now?
    pub(crate) fn by_car(&self, g: &Graph, home: NodeId) -> bool {
        self.gw_kerb.is_some_and(|b| {
            crate::transport::kerb_path(g, home)
                .is_some_and(|k| self.car[k.nodes.last().unwrap().index()] == self.car[b.index()])
        })
    }

    /// Can a car get between the boundary and `home` on the roads built,
    /// open or not?
    pub(crate) fn by_car_built(&self, g: &Graph, home: NodeId) -> bool {
        self.gw_kerb.is_some_and(|b| {
            crate::transport::kerb_path(g, home).is_some_and(|k| {
                self.car_built[k.nodes.last().unwrap().index()] == self.car_built[b.index()]
            })
        })
    }

    /// Would `home` lose its way by car to the boundary, `self` being after
    /// a change to `g0` (`before`'s graph) that leaves `g`: for good (on the
    /// roads built), or for now (on the roads open now) where it had one.
    pub(crate) fn loses_car(&self, g: &Graph, before: &WaysOut, g0: &Graph, home: NodeId) -> bool {
        (before.by_car_built(g0, home) && !self.by_car_built(g, home))
            || (before.by_car(g0, home) && !self.by_car(g, home))
    }

    /// Does the bus call at a stop within a walk of `home`?
    pub(crate) fn by_bus(&self, home: NodeId) -> bool {
        self.served.contains(&self.walk[home.index()])
    }
}

/// The definition and pose a placing command asks for (None for any other
/// command).
pub(crate) fn placing(c: &Command) -> Option<(&str, Result<Pose, String>)> {
    match c {
        Command::PlaceBuilding { def, front, rot } => Some((
            def.as_str(),
            if *rot > 3 {
                Err("rotation must be 0 to 3 quarter turns".into())
            } else {
                Ok(Pose::quarter(*front, *rot))
            },
        )),
        Command::PlaceBuildingAt {
            def,
            front,
            face_x,
            face_y,
        }
        | Command::PlaceBuildingFree {
            def,
            front,
            face_x,
            face_y,
        } => {
            let pose = Pose {
                front: *front,
                face: (*face_x, *face_y),
            };
            Some((def.as_str(), pose.check().map(|_| pose)))
        }
        _ => None,
    }
}

impl Command {
    /// The definition a placing command builds.
    pub fn placed_def(&self) -> Option<&str> {
        placing(self).map(|(d, _)| d)
    }

    /// Where a placing command puts the building's front centre.
    pub fn placed_front(&self) -> Option<PosMm> {
        match self {
            Command::PlaceBuilding { front, .. }
            | Command::PlaceBuildingAt { front, .. }
            | Command::PlaceBuildingFree { front, .. } => Some(*front),
            _ => None,
        }
    }

    /// Whether a placing command is in freedom mode (GP-001).
    pub fn placed_free(&self) -> bool {
        matches!(self, Command::PlaceBuildingFree { .. })
    }
}

/// A length in mm for a message: "0.6 m".
fn metres(mm: i64) -> String {
    format!("{:.1} m", mm as f64 / 1000.0)
}
