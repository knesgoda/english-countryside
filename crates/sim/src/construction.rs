//! Building a village from nothing (SYS-01/02/21 starting point): roads and
//! buildings are placed only through validated commands. Each command works on
//! a copy of the network and is committed whole, or not at all.

use crate::content::{self, BuildingDef};
use crate::geo::{bbox_overlaps, closest_on_segment, segment_crossing, EdgeKind, Footprint, Graph};
use crate::model::*;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::PosMm;

/// Road ends snap to an existing junction or road within this distance.
pub const SNAP_MM: i64 = 3_000;
pub const MIN_ROAD_MM: i64 = 3_000;
pub const MAX_ROAD_MM: i64 = 300_000;
/// A front door must be this close to a street; a goods door to a cart way.
pub const DOOR_REACH_MM: i64 = 25_000;
/// Points closer than this to a road end use that end instead of a new junction.
const MERGE_MM: i64 = 1_000;
/// Height of one storey, for stair landings.
pub const STOREY_MM: i64 = 3_000;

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
        let joins = n.pos.z == 0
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
fn nearest_on_edges(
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
fn join_at(g: &mut Graph, e: EdgeId, q: PosMm, label: &str) -> Result<NodeId, String> {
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

/// What a building placement would do, for the preview and the command.
#[derive(Clone, Debug)]
pub struct BuildingPreview {
    pub min: PosMm,
    pub max: PosMm,
    pub ok: bool,
    pub reason: Option<String>,
    pub warnings: Vec<String>,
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
    pub fn preview_road(&self, a: PosMm, b: PosMm, kind: EdgeKind) -> Result<String, String> {
        let mut g = self.graph.clone();
        self.plan_road(&mut g, a, b, kind)
    }

    pub(crate) fn cmd_build_road(
        &mut self,
        a: PosMm,
        b: PosMm,
        kind: EdgeKind,
    ) -> Result<String, String> {
        let mut g = self.graph.clone();
        let msg = self.plan_road(&mut g, a, b, kind)?;
        self.graph = g;
        self.network_changed();
        Ok(msg)
    }

    fn plan_road(
        &self,
        g: &mut Graph,
        a: PosMm,
        b: PosMm,
        kind: EdgeKind,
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
        let built_before = self
            .journal
            .iter()
            .filter(|j| {
                j.accepted && matches!(&j.command, Command::BuildRoad { kind: k, .. } if *k == kind)
            })
            .count();
        let label = format!("{} {}", kind_name(kind), built_before + 1);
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
        let len = pa.dist_mm(pb);
        if len < MIN_ROAD_MM {
            return Err(format!(
                "too short ({} m; at least {} m)",
                len / 1000,
                MIN_ROAD_MM / 1000
            ));
        }
        if len > MAX_ROAD_MM {
            return Err(format!(
                "too long ({} m; at most {} m per section)",
                len / 1000,
                MAX_ROAD_MM / 1000
            ));
        }
        if let Some(f) = g
            .footprints
            .iter()
            .find(|f| bbox_overlaps(pa, pb, f) && f.blocks_segment(pa, pb))
        {
            return Err(format!(
                "would run through {}",
                self.buildings[f.building.index()].name
            ));
        }
        if g.connected_directly(na, nb) {
            return Err("those points are already joined".into());
        }
        // A road laid along an existing one would look joined but not be.
        if let Some(e) = g.edges.iter().find(|e| {
            !e.removed
                && joinable(e.kind)
                && collinear_overlap(pa, pb, g.node(e.a).pos, g.node(e.b).pos)
        }) {
            return Err(format!(
                "would run along {}; start or end on it instead",
                e.label
            ));
        }
        // Crossings with existing roads become junctions.
        let mut crossings: Vec<(i128, i128, EdgeId, PosMm)> = Vec::new();
        for e in &g.edges {
            if e.removed || !joinable(e.kind) || [e.a, e.b].iter().any(|n| *n == na || *n == nb) {
                continue;
            }
            if let Some((pt, t, den)) = segment_crossing(pa, pb, g.node(e.a).pos, g.node(e.b).pos) {
                crossings.push((t, den, e.id, pt));
            }
        }
        // Order along the new road (compare t1/d1 < t2/d2 exactly).
        crossings.sort_by(|x, y| (x.0 * y.1).cmp(&(y.0 * x.1)).then(x.2.cmp(&y.2)));
        let mut chain = vec![na];
        for (_, _, e, pt) in &crossings {
            let n = join_at(g, *e, *pt, "junction")?;
            if n != *chain.last().unwrap() && n != nb {
                chain.push(n);
            }
        }
        chain.push(nb);
        let mut sections = 0;
        for w in chain.windows(2) {
            if !g.connected_directly(w[0], w[1]) {
                g.add_edge(w[0], w[1], kind, &label);
                sections += 1;
            }
        }
        if sections == 0 {
            return Err("that road already exists".into());
        }
        let junctions = chain.len().saturating_sub(2);
        Ok(format!(
            "built {label}: {} m{}",
            len / 1000,
            if junctions > 0 {
                format!(", {junctions} new junction(s)")
            } else {
                String::new()
            }
        ))
    }

    // ------------------------------------------------------------ buildings

    pub fn preview_building(&self, def_id: &str, front: PosMm, rot: u32) -> BuildingPreview {
        match content::find(def_id) {
            None => BuildingPreview {
                min: front,
                max: front,
                ok: false,
                reason: Some(format!("unknown building `{def_id}`")),
                warnings: vec![],
            },
            Some(def) => {
                let (min, max) = footprint_of(&def, front, rot);
                let mut g = self.graph.clone();
                match self.plan_building(&mut g, &def, front, rot) {
                    Ok((_, warnings)) => BuildingPreview {
                        min,
                        max,
                        ok: true,
                        reason: None,
                        warnings,
                    },
                    Err(r) => BuildingPreview {
                        min,
                        max,
                        ok: false,
                        reason: Some(r),
                        warnings: vec![],
                    },
                }
            }
        }
    }

    /// Lays out the footprint and door connections on `g`. Returns the access
    /// nodes in definition order, plus warnings.
    fn plan_building(
        &self,
        g: &mut Graph,
        def: &BuildingDef,
        front: PosMm,
        rot: u32,
    ) -> Result<(Vec<NodeId>, Vec<String>), String> {
        if rot > 3 {
            return Err("rotation must be 0 to 3 quarter turns".into());
        }
        let (min, max) = footprint_of(def, front, rot);
        let fp = Footprint {
            building: BuildingId(self.buildings.len() as u32),
            min,
            max,
        };
        if let Some(o) = g
            .footprints
            .iter()
            .find(|f| f.min.x < max.x && f.max.x > min.x && f.min.y < max.y && f.max.y > min.y)
        {
            return Err(format!(
                "overlaps {}",
                self.buildings[o.building.index()].name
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
        g.footprints.push(fp);
        let mut nodes = Vec::new();
        let mut warnings = Vec::new();
        // Door and landing nodes by (x, y, floor), shared by doors at one spot.
        let mut spots: std::collections::BTreeMap<(i64, i64, u32), NodeId> = Default::default();
        for a in &def.accesses {
            let p = access_pos(a, front, rot);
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
                            g.add_edge(below, n, EdgeKind::Stair, &format!("{} stair", def.name));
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
        Ok((nodes, warnings))
    }

    pub(crate) fn cmd_place_building(
        &mut self,
        def_id: &str,
        front: PosMm,
        rot: u32,
    ) -> Result<String, String> {
        let def = content::find(def_id).ok_or_else(|| format!("unknown building `{def_id}`"))?;
        let mut g = self.graph.clone();
        let (nodes, warnings) = self.plan_building(&mut g, &def, front, rot)?;
        self.graph = g;
        let bid = BuildingId(self.buildings.len() as u32);
        let same = self.building_defs.iter().filter(|d| *d == def.id).count();
        let name = format!("{} {}", def.name, same + 1);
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
                        price_p: 240,
                        opens: 7 * ec_sim_core::TICKS_PER_HOUR + 30 * ec_sim_core::TICKS_PER_MINUTE,
                        closes: 18 * ec_sim_core::TICKS_PER_HOUR,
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
        for j in &def.jobs {
            if let Some(place) = unit_places[j.unit] {
                let id = JobId(self.jobs.len() as u32);
                self.jobs.push(Job {
                    id,
                    place,
                    title: j.title.to_string(),
                    holder: None,
                    start_tod: j.start,
                    end_tod: j.end,
                });
            }
        }
        self.network_changed();
        let mut msg = format!("built {name}");
        for w in warnings {
            msg.push_str("; warning: ");
            msg.push_str(&w);
        }
        Ok(msg)
    }

    /// Household size limit for a dwelling place.
    pub fn dwelling_capacity(&self, place: PlaceId) -> u32 {
        let p = self.place(place);
        let b = &self.buildings[p.building.index()];
        let def = self
            .building_defs
            .get(b.id.index())
            .and_then(|d| content::find(d));
        match def {
            Some(def) => b
                .units
                .iter()
                .position(|u| *u == p.unit)
                .and_then(|i| def.units.get(i))
                .map(|u| u.capacity)
                .unwrap_or(4),
            None => 4,
        }
    }
}
