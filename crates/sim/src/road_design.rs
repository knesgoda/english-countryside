//! Designing a street's cross-section (register L1: GP-002 custom road
//! designer; Section 79).
//!
//! PRD: "Edit lane and verge cross-sections, sidewalks, cycleways, parking,
//! trees, medians, surfacing and markings; connected graph regenerates
//! safely."
//!
//! Every street has a cross-section: its lanes and their width, a median,
//! and on each side (left and right of the way from its first end to its
//! second) a cycle lane, parking at the kerb, a grass verge and a pavement,
//! in that order outward from the middle. Trees stand in the verges at a
//! chosen spacing. The carriageway has a surface (tarmac, setts, gravel or
//! concrete) and markings (a centre line, none, or double yellow lines).
//! A street nobody has designed has the standard one: two 3.5 m lanes and
//! 2 m pavements, tarmac with a centre line (11 m wall to wall), as every
//! street was drawn before.
//!
//! `DesignRoad` ("roaddesign") sets a street's cross-section. The network
//! does not change (the street keeps its nodes, its edges and their
//! lengths), so routes, junctions, doors and everything joined to the
//! street stay as they were: the graph is safe by construction. What a new
//! cross-section may not do is reach something it did not reach before:
//! widening a side so that it would run into a building, a door or another
//! street is refused, naming what is in the way. Narrowing is always safe.
//!
//! Only streets have a cross-section (footpaths, service lanes and yards
//! are as built), and a bridge's deck is as built too.
//!
//! In Management the council of the street pays for what changes: the
//! carriageway resurfaced (a new surface, lanes or median), pavements laid,
//! verges turfed, cycle lanes and parking bays marked, trees planted, lines
//! painted. Creative pays nothing. Undoable like any build.
//!
//! Saved in the chunk "roaddesign", only for streets that are not standard.
//!
//! People and vehicles still keep to the standard street's lines
//! (`bodies::LANE_MM`, `bodies::PAVE_MM`): lines per street come with lane
//! management (GP-013).

use crate::geo::{EdgeKind, Footprint};
use crate::works::{Quote, WorksMode};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, PosMm};

/// Surfaces, by number.
pub const TARMAC: u32 = 0;
pub const SETTS: u32 = 1;
pub const GRAVEL: u32 = 2;
pub const CONCRETE: u32 = 3;
pub const SURFACES: [&str; 4] = ["tarmac", "setts (cobbles)", "gravel", "concrete"];
/// Markings, by number.
pub const CENTRE_LINE: u32 = 0;
pub const NO_LINES: u32 = 1;
pub const DOUBLE_YELLOW: u32 = 2;
pub const MARKINGS: [&str; 3] = ["a centre line", "no lines", "double yellow lines"];

/// A cycle lane's width (LTN 1/20 asks 2 m; 1.5 m is the least at a
/// pinch: this is the usual painted width).
pub const CYCLE_MM: i64 = 1_500;
/// A parking bay: 2 m wide at the kerb, 6 m long (parallel parking).
pub const PARK_MM: i64 = 2_000;
pub const BAY_MM: i64 = 6_000;
/// Trees stand in a verge at least this wide.
pub const TREE_VERGE_MM: i64 = 1_500;

/// Prices, pence (2026 tuning values inside the ranges UK councils
/// publish for highway works).
/// Carriageway, a square metre, by surface.
pub const SURFACE_P_PER_M2: [i64; 4] = [4_500, 25_000, 3_000, 6_000];
/// A pavement (footway) laid, a square metre.
pub const PAVE_P_PER_M2: i64 = 10_000;
/// A verge turfed, a square metre.
pub const VERGE_P_PER_M2: i64 = 1_000;
/// A cycle lane surfaced and marked, a square metre.
pub const CYCLE_P_PER_M2: i64 = 6_000;
/// A parking bay marked.
pub const BAY_P: i64 = 5_000;
/// A street tree planted (pit, stake, guard and three years' watering).
pub const TREE_P: i64 = 150_000;
/// Lines painted, a metre of street.
pub const LINE_P_PER_M: i64 = 300;

/// A street's cross-section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Section {
    /// Traffic lanes, 1 (single track) to 4.
    pub lanes: u32,
    pub lane_mm: i64,
    /// A raised median between the two directions (0: none).
    pub median_mm: i64,
    pub cycle_l: bool,
    pub cycle_r: bool,
    pub park_l: bool,
    pub park_r: bool,
    pub verge_l: i64,
    pub verge_r: i64,
    /// Pavement widths (0: none; people walk in the road).
    pub pave_l: i64,
    pub pave_r: i64,
    /// Trees in the verges every this many metres (0: none).
    pub tree_m: u32,
    pub surface: u32,
    pub marks: u32,
}
persist_struct!(Section {
    lanes,
    lane_mm,
    median_mm,
    cycle_l,
    cycle_r,
    park_l,
    park_r,
    verge_l,
    verge_r,
    pave_l,
    pave_r,
    tree_m,
    surface,
    marks
});

impl Default for Section {
    /// The standard street: as every street was drawn before.
    fn default() -> Self {
        Section {
            lanes: 2,
            lane_mm: 3_500,
            median_mm: 0,
            cycle_l: false,
            cycle_r: false,
            park_l: false,
            park_r: false,
            verge_l: 0,
            verge_r: 0,
            pave_l: 2_000,
            pave_r: 2_000,
            tree_m: 0,
            surface: TARMAC,
            marks: CENTRE_LINE,
        }
    }
}

/// One edge of the cross-section, measured from the middle (mm), for
/// drawing: what lies between the previous edge and this one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Band {
    Carriageway,
    Cycle,
    Parking,
    Verge,
    Pavement,
}

impl Section {
    /// Half the carriageway (and median).
    pub fn carriageway_half(&self) -> i64 {
        (self.lanes as i64 * self.lane_mm + self.median_mm) / 2
    }

    /// The bands on one side (left: true), each with its outer edge from
    /// the middle, outward.
    pub fn bands(&self, left: bool) -> Vec<(Band, i64)> {
        let (cycle, park, verge, pave) = if left {
            (self.cycle_l, self.park_l, self.verge_l, self.pave_l)
        } else {
            (self.cycle_r, self.park_r, self.verge_r, self.pave_r)
        };
        let mut at = self.carriageway_half();
        let mut v = vec![(Band::Carriageway, at)];
        for (band, w) in [
            (Band::Cycle, if cycle { CYCLE_MM } else { 0 }),
            (Band::Parking, if park { PARK_MM } else { 0 }),
            (Band::Verge, verge),
            (Band::Pavement, pave),
        ] {
            if w > 0 {
                at += w;
                v.push((band, at));
            }
        }
        v
    }

    /// From the middle to the outer edge of one side.
    pub fn half(&self, left: bool) -> i64 {
        self.bands(left).last().map_or(0, |b| b.1)
    }

    /// Wall to wall.
    pub fn width(&self) -> i64 {
        self.half(true) + self.half(false)
    }

    /// Why this cross-section cannot be built anywhere (None: it can).
    pub fn problem(&self) -> Option<String> {
        if !(1..=4).contains(&self.lanes) {
            return Some("a street has 1 to 4 lanes".into());
        }
        if !(2_500..=3_650).contains(&self.lane_mm) {
            return Some("a lane is 2.5 m to 3.65 m wide".into());
        }
        if self.median_mm != 0 && !(1_000..=5_000).contains(&self.median_mm) {
            return Some("a median is 1 m to 5 m wide".into());
        }
        if self.median_mm > 0 && self.lanes < 2 {
            return Some("a median needs a lane each way".into());
        }
        for p in [self.pave_l, self.pave_r] {
            if p != 0 && !(1_200..=4_000).contains(&p) {
                return Some("a pavement is 1.2 m to 4 m wide (or none)".into());
            }
        }
        for v in [self.verge_l, self.verge_r] {
            if !(0..=6_000).contains(&v) {
                return Some("a verge is up to 6 m wide".into());
            }
        }
        if self.tree_m != 0 && !(8..=30).contains(&self.tree_m) {
            return Some("trees stand 8 m to 30 m apart".into());
        }
        if self.tree_m != 0 && self.verge_l < TREE_VERGE_MM && self.verge_r < TREE_VERGE_MM {
            return Some(format!(
                "trees need a verge at least {} m wide to stand in",
                TREE_VERGE_MM as f64 / 1000.0
            ));
        }
        if self.surface as usize >= SURFACES.len() {
            return Some("no such surface".into());
        }
        if self.marks as usize >= MARKINGS.len() {
            return Some("no such markings".into());
        }
        if self.marks == DOUBLE_YELLOW && (self.park_l || self.park_r) {
            return Some("double yellow lines mean no parking: take the bays out first".into());
        }
        None
    }

    /// In words, for the panel.
    pub fn describe(&self) -> String {
        let m = |mm: i64| {
            let s = format!("{:.2}", mm as f64 / 1000.0);
            let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
            format!("{s} m")
        };
        let lanes = if self.lanes == 1 {
            format!("single track {}", m(self.lane_mm))
        } else {
            format!("{} lanes of {}", self.lanes, m(self.lane_mm))
        };
        let side = |cycle: bool, park: bool, verge: i64, pave: i64| {
            let mut v = Vec::new();
            if cycle {
                v.push("cycle lane".to_string());
            }
            if park {
                v.push("parking".to_string());
            }
            if verge > 0 {
                v.push(format!("{} verge", m(verge)));
            }
            v.push(if pave > 0 {
                format!("{} pavement", m(pave))
            } else {
                "no pavement".to_string()
            });
            v.join(", ")
        };
        let mut s = format!(
            "{lanes}{}; left: {}; right: {}; {} wall to wall; {}, {}",
            if self.median_mm > 0 {
                format!(", {} median", m(self.median_mm))
            } else {
                String::new()
            },
            side(self.cycle_l, self.park_l, self.verge_l, self.pave_l),
            side(self.cycle_r, self.park_r, self.verge_r, self.pave_r),
            m(self.width()),
            SURFACES[self.surface as usize % SURFACES.len()],
            if self.lanes == 1 && self.marks == CENTRE_LINE {
                "no centre line (single track)"
            } else {
                MARKINGS[self.marks as usize % MARKINGS.len()]
            }
        );
        if self.tree_m > 0 {
            s.push_str(&format!("; trees every {} m", self.tree_m));
        }
        s
    }
}

/// The parts the designer steps through, in order (for the game's panel).
pub const PARTS: [&str; 12] = [
    "lanes",
    "lane width",
    "left pavement",
    "right pavement",
    "left verge",
    "right verge",
    "cycle lanes",
    "parking",
    "trees",
    "median",
    "surface",
    "markings",
];

/// `s` with part `part` (of [`PARTS`]) one step up or down, wrapping
/// round its choices.
pub fn step(s: &Section, part: usize, up: bool) -> Section {
    fn pick<T: Copy + PartialEq>(choices: &[T], now: T, up: bool) -> T {
        let i = choices.iter().position(|c| *c == now).unwrap_or(0);
        let n = choices.len();
        choices[if up { (i + 1) % n } else { (i + n - 1) % n }]
    }
    let sides = |l: bool, r: bool| (l as u32) | ((r as u32) << 1);
    let mut s = *s;
    match part % PARTS.len() {
        0 => s.lanes = pick(&[1, 2, 3, 4], s.lanes, up),
        1 => s.lane_mm = pick(&[2_500, 2_750, 3_000, 3_250, 3_500, 3_650], s.lane_mm, up),
        2 => s.pave_l = pick(&[0, 1_200, 1_500, 2_000, 2_500, 3_000, 4_000], s.pave_l, up),
        3 => s.pave_r = pick(&[0, 1_200, 1_500, 2_000, 2_500, 3_000, 4_000], s.pave_r, up),
        4 => {
            s.verge_l = pick(
                &[0, 1_000, 1_500, 2_000, 3_000, 4_000, 6_000],
                s.verge_l,
                up,
            )
        }
        5 => {
            s.verge_r = pick(
                &[0, 1_000, 1_500, 2_000, 3_000, 4_000, 6_000],
                s.verge_r,
                up,
            )
        }
        6 => {
            let b = pick(&[0, 1, 2, 3], sides(s.cycle_l, s.cycle_r), up);
            s.cycle_l = b & 1 != 0;
            s.cycle_r = b & 2 != 0;
        }
        7 => {
            let b = pick(&[0, 1, 2, 3], sides(s.park_l, s.park_r), up);
            s.park_l = b & 1 != 0;
            s.park_r = b & 2 != 0;
        }
        8 => s.tree_m = pick(&[0, 8, 10, 12, 15, 20, 30], s.tree_m, up),
        9 => s.median_mm = pick(&[0, 1_000, 2_000, 3_000, 4_000, 5_000], s.median_mm, up),
        10 => s.surface = pick(&[TARMAC, SETTS, GRAVEL, CONCRETE], s.surface, up),
        _ => s.marks = pick(&[CENTRE_LINE, NO_LINES, DOUBLE_YELLOW], s.marks, up),
    }
    s
}

/// A street designed (not standard).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Designed {
    pub road: RoadId,
    pub section: Section,
}
persist_struct!(Designed { road, section });

/// Every street that is not standard, in road order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RoadDesign {
    pub list: Vec<Designed>,
}
persist_struct!(RoadDesign { list });

pub(crate) fn wanted(w: &World) -> bool {
    !w.road_design.list.is_empty()
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.road_design);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<RoadDesign, DecodeError> {
    let d: RoadDesign = Dec::new(s).get()?;
    if d.list.windows(2).any(|p| p[0].road >= p[1].road) {
        return Err(DecodeError("designed streets out of order".into()));
    }
    if let Some(x) = d.list.iter().find(|x| x.section.problem().is_some()) {
        return Err(DecodeError(format!(
            "street {} has a cross-section that cannot be built",
            x.road
        )));
    }
    Ok(d)
}

/// Distance between two segments (mm), 0 if they cross.
fn seg_seg(a: PosMm, b: PosMm, c: PosMm, d: PosMm) -> i64 {
    let cr = |o: PosMm, p: PosMm, q: PosMm| -> i128 {
        (p.x - o.x) as i128 * (q.y - o.y) as i128 - (p.y - o.y) as i128 * (q.x - o.x) as i128
    };
    let (d1, d2, d3, d4) = (cr(c, d, a), cr(c, d, b), cr(a, b, c), cr(a, b, d));
    if ((d1 > 0 && d2 < 0) || (d1 < 0 && d2 > 0)) && ((d3 > 0 && d4 < 0) || (d3 < 0 && d4 > 0)) {
        return 0;
    }
    pt_seg(a, c, d)
        .min(pt_seg(b, c, d))
        .min(pt_seg(c, a, b))
        .min(pt_seg(d, a, b))
}

/// Distance from `p` to the segment a-b (mm).
fn pt_seg(p: PosMm, a: PosMm, b: PosMm) -> i64 {
    let (dx, dy) = ((b.x - a.x) as i128, (b.y - a.y) as i128);
    let (px, py) = ((p.x - a.x) as i128, (p.y - a.y) as i128);
    let len2 = dx * dx + dy * dy;
    let (qx, qy) = if len2 == 0 {
        (0, 0)
    } else {
        let t = (px * dx + py * dy).clamp(0, len2);
        (dx * t / len2, dy * t / len2)
    };
    let (ex, ey) = (px - qx, py - qy);
    ((ex * ex + ey * ey) as f64).sqrt().round() as i64
}

/// Which side of a-b `p` lies on: true for left.
fn left_of(a: PosMm, b: PosMm, p: PosMm) -> bool {
    (b.x - a.x) as i128 * (p.y - a.y) as i128 - (b.y - a.y) as i128 * (p.x - a.x) as i128 > 0
}

impl World {
    /// A street's cross-section (the standard one if never designed).
    pub fn road_section(&self, r: RoadId) -> Section {
        let l = &self.road_design.list;
        l.binary_search_by_key(&r, |d| d.road)
            .map_or_else(|_| Section::default(), |i| l[i].section)
    }

    /// Every road's pieces at once (indexed by road), in one pass over the
    /// network: for drawing.
    pub fn road_pieces_all(&self) -> Vec<Vec<(PosMm, PosMm)>> {
        let mut by: Vec<Vec<EdgeId>> = vec![Vec::new(); self.roads.len()];
        for e in &self.graph.edges {
            if let Some(r) = e.road.filter(|_| !e.removed) {
                if let Some(v) = by.get_mut(r.index()) {
                    v.push(e.id);
                }
            }
        }
        by.iter()
            .enumerate()
            .map(|(i, es)| self.chain(RoadId(i as u32), es))
            .collect()
    }

    /// The pieces `es` of road `r`, each turned to run from the road's
    /// first end toward its second, by walking the chain of them from
    /// its first end (review: a hairpin's pieces can point away from the
    /// straight line between its ends).
    fn chain(&self, r: RoadId, es: &[EdgeId]) -> Vec<(PosMm, PosMm)> {
        let Some(road) = self.roads.get(r.index()) else {
            return vec![];
        };
        let ends = |e: EdgeId| {
            let ed = self.graph.edge(e);
            (ed.a, ed.b)
        };
        let mut left: Vec<EdgeId> = es.to_vec();
        let mut out = Vec::with_capacity(es.len());
        // Start at the node nearest the road's first end.
        let near = |n: NodeId| {
            let p = self.graph.node(n).pos;
            (p.x - road.a.x).abs() + (p.y - road.a.y).abs()
        };
        let mut at = es
            .iter()
            .flat_map(|e| [ends(*e).0, ends(*e).1])
            .min_by_key(|n| (near(*n), *n));
        while !left.is_empty() {
            let next = at.and_then(|n| {
                left.iter()
                    .position(|e| ends(*e).0 == n || ends(*e).1 == n)
                    .map(|i| (i, n))
            });
            let (i, from) = match next {
                Some(x) => x,
                // A break in the chain (should not happen): carry on from
                // the next piece as it lies.
                None => (0, ends(left[0]).0),
            };
            let e = left.remove(i);
            let (a, b) = ends(e);
            let to = if a == from { b } else { a };
            out.push((self.graph.node(from).pos, self.graph.node(to).pos));
            at = Some(to);
        }
        out
    }

    /// The pieces of road `r` on the map, each as (from, to) in the
    /// direction of the road (its first end toward its second).
    pub fn road_pieces(&self, r: RoadId) -> Vec<(PosMm, PosMm)> {
        let es: Vec<EdgeId> = self
            .graph
            .edges
            .iter()
            .filter(|e| !e.removed && e.road == Some(r))
            .map(|e| e.id)
            .collect();
        self.chain(r, &es)
    }

    /// Its length on the map (mm).
    pub fn road_length_mm(&self, r: RoadId) -> i64 {
        self.road_pieces(r)
            .iter()
            .map(|(p, q)| pt_seg(*q, *p, *p))
            .sum()
    }

    /// Parking bays and trees along street `r` as designed.
    pub fn road_counts(&self, r: RoadId) -> (u32, u32) {
        let s = self.road_section(r);
        let len = self.road_length_mm(r);
        let bays = (s.park_l as i64 + s.park_r as i64) * (len / BAY_MM);
        let tree_sides = (s.verge_l >= TREE_VERGE_MM) as i64 + (s.verge_r >= TREE_VERGE_MM) as i64;
        let trees = if s.tree_m == 0 {
            0
        } else {
            tree_sides * (len / (s.tree_m as i64 * 1000))
        };
        (bays as u32, trees as u32)
    }

    /// What the cross-section `s` of street `r` would reach that `now`
    /// does not: the first thing in the way, in words.
    fn newly_reached(&self, r: RoadId, now: &Section, s: &Section) -> Option<String> {
        let pieces = self.road_pieces(r);
        // In the way: within the new side, and either not reached before
        // or the side grows toward it (review: a building already inside
        // a side still stops it growing further).
        let blocked = |left: bool, d: i64, they: i64| {
            d < s.half(left) + they && (d >= now.half(left) + they || s.half(left) > now.half(left))
        };
        // Buildings standing beside it.
        for f in &self.graph.footprints {
            if self.demolished(f.building) {
                continue;
            }
            let c = f.corners();
            for (a, b) in &pieces {
                let d = fp_dist(f, &c, *a, *b);
                let mid = PosMm::new((c[0].x + c[2].x) / 2, (c[0].y + c[2].y) / 2, 0);
                let left = left_of(*a, *b, mid);
                if blocked(left, d, 0) {
                    return Some(format!(
                        "it would run into {} ({} m from the middle of the street)",
                        self.buildings[f.building.index()].name,
                        d as f64 / 1000.0
                    ));
                }
            }
        }
        // Modules behind public buildings (Section 83, review): as for a
        // building, no side may grow into one.
        for m in &self.modules.list {
            let f = m.footprint();
            let c = f.corners();
            for (a, b) in &pieces {
                let d = fp_dist(&f, &c, *a, *b);
                let mid = PosMm::new((c[0].x + c[2].x) / 2, (c[0].y + c[2].y) / 2, 0);
                let left = left_of(*a, *b, mid);
                if blocked(left, d, 0) {
                    return Some(format!(
                        "it would run into {}'s {}: take it off first",
                        self.buildings[m.building.index()].name,
                        crate::modules::KINDS[m.kind as usize].name
                    ));
                }
            }
        }
        // Props beside it may not end up in the carriageway (review).
        let (ch_new, ch_now) = (s.carriageway_half(), now.carriageway_half());
        for (i, _, f) in self.props_standing() {
            let c = f.corners();
            for (a, b) in &pieces {
                let d = fp_dist(&f, &c, *a, *b);
                if d < ch_new && (d >= ch_now || ch_new > ch_now) {
                    return Some(format!(
                        "it would run into {}: move or remove it first",
                        self.prop_name(i)
                    ));
                }
            }
        }
        // Other streets alongside (not those it meets at a junction).
        let ends: Vec<NodeId> = self
            .graph
            .edges
            .iter()
            .filter(|e| !e.removed && e.road == Some(r))
            .flat_map(|e| [e.a, e.b])
            .collect();
        for e in &self.graph.edges {
            let Some(o) = e.road else { continue };
            if e.removed || o == r || e.kind != EdgeKind::Street {
                continue;
            }
            if ends.contains(&e.a) || ends.contains(&e.b) {
                continue;
            }
            let (p, q) = (self.graph.node(e.a).pos, self.graph.node(e.b).pos);
            let theirs = self.road_section(o);
            for (a, b) in &pieces {
                let d = seg_seg(*a, *b, p, q);
                let left = left_of(*a, *b, PosMm::new((p.x + q.x) / 2, (p.y + q.y) / 2, 0));
                let they = theirs.half(true).max(theirs.half(false));
                if blocked(left, d, they) {
                    return Some(format!("it would run into {}", self.roads[o.index()].name));
                }
            }
        }
        None
    }

    /// Why street `r` cannot be given cross-section `s` (None: it can).
    pub fn design_refusal(&self, r: RoadId, s: &Section) -> Option<String> {
        let Some(road) = self.roads.get(r.index()) else {
            return Some("that road is not there".into());
        };
        if road.removed {
            return Some(format!("{} has been taken up", road.name));
        }
        if road.kind != EdgeKind::Street {
            return Some(format!(
                "{} is a {}: only streets have a cross-section to design",
                road.name,
                road.kind.label()
            ));
        }
        if let Some(why) = s.problem() {
            return Some(why);
        }
        let now = self.road_section(r);
        if now == *s {
            return Some(format!("{} is like that already", road.name));
        }
        // As built, not as now (review: narrowed, it can be put back).
        let built = Section::default();
        if road.raised && (s.half(true) > built.half(true) || s.half(false) > built.half(false)) {
            return Some(format!(
                "{}'s bridge deck is as wide as it was built",
                road.name
            ));
        }
        self.newly_reached(r, &now, s)
    }

    /// `DesignRoad`.
    pub(crate) fn cmd_design_road(&mut self, r: RoadId, s: Section) -> Result<String, String> {
        if let Some(why) = self.design_refusal(r, &s) {
            return Err(why);
        }
        let list = &mut self.road_design.list;
        match list.binary_search_by_key(&r, |d| d.road) {
            Ok(i) if s == Section::default() => {
                list.remove(i);
            }
            Ok(i) => list[i].section = s,
            Err(_) if s == Section::default() => {}
            Err(i) => list.insert(
                i,
                Designed {
                    road: r,
                    section: s,
                },
            ),
        }
        let (bays, trees) = self.road_counts(r);
        let mut msg = format!("{}: {}", self.roads[r.index()].name, s.describe());
        if bays > 0 {
            msg.push_str(&format!("; {bays} parking bays"));
        }
        if trees > 0 {
            msg.push_str(&format!("; {trees} trees"));
        }
        Ok(msg)
    }

    /// What changing street `r` to `s` costs (pence).
    pub fn design_price(&self, r: RoadId, s: &Section) -> i64 {
        let now = self.road_section(r);
        let len = self.road_length_mm(r) as i128;
        let area = |w: i64, p: i64| (len * w as i128 / 1000 * p as i128 / 1000) as i64;
        let mut p = 0;
        if now.lanes != s.lanes
            || now.lane_mm != s.lane_mm
            || now.median_mm != s.median_mm
            || now.surface != s.surface
        {
            p += area(
                s.lanes as i64 * s.lane_mm,
                SURFACE_P_PER_M2[s.surface as usize % SURFACES.len()],
            );
        }
        for (a, b) in [(now.pave_l, s.pave_l), (now.pave_r, s.pave_r)] {
            if a != b && b > 0 {
                p += area(b, PAVE_P_PER_M2);
            }
        }
        for (a, b) in [(now.verge_l, s.verge_l), (now.verge_r, s.verge_r)] {
            if a != b && b > 0 {
                p += area(b, VERGE_P_PER_M2);
            }
        }
        for (a, b) in [(now.cycle_l, s.cycle_l), (now.cycle_r, s.cycle_r)] {
            if !a && b {
                p += area(CYCLE_MM, CYCLE_P_PER_M2);
            }
        }
        for (a, b) in [(now.park_l, s.park_l), (now.park_r, s.park_r)] {
            if !a && b {
                p += (len / BAY_MM as i128) as i64 * BAY_P;
            }
        }
        if now.marks != s.marks && s.marks != NO_LINES {
            p += (len / 1000) as i64 * LINE_P_PER_M;
        }
        let trees = |x: &Section| {
            if x.tree_m == 0 {
                0
            } else {
                let sides =
                    (x.verge_l >= TREE_VERGE_MM) as i64 + (x.verge_r >= TREE_VERGE_MM) as i64;
                sides * (len as i64 / (x.tree_m as i64 * 1000))
            }
        };
        p += (trees(s) - trees(&now)).max(0) * TREE_P;
        p
    }

    pub(crate) fn design_quote(&self, c: &Command) -> Option<Quote> {
        let Command::DesignRoad { road, section } = c else {
            return None;
        };
        if self.works.mode != WorksMode::Management || self.design_refusal(*road, section).is_some()
        {
            return None;
        }
        let p = self.design_price(*road, section);
        if p == 0 {
            return None;
        }
        Some(Quote {
            what: format!("{} redesigned", self.roads[road.index()].name),
            p,
            lights: None,
            crossings: vec![],
            payer: self.council_of_road(*road),
            grant: None,
        })
    }

    /// Why a footprint cannot stand where it is: inside a designed
    /// street's width (None: it can). Standard streets are checked by
    /// their middle line only, as always.
    pub(crate) fn designed_street_under(&self, f: &Footprint) -> Option<String> {
        let c = f.corners();
        let mid = PosMm::new((c[0].x + c[2].x) / 2, (c[0].y + c[2].y) / 2, 0);
        for d in &self.road_design.list {
            let road = self.roads.get(d.road.index())?;
            if road.removed {
                continue;
            }
            for (a, b) in self.road_pieces(d.road) {
                let dist = fp_dist(f, &c, a, b);
                if dist < d.section.half(left_of(a, b, mid)) {
                    return Some(format!(
                        "would stand in {} as it is designed ({} m from its middle)",
                        road.name,
                        dist as f64 / 1000.0
                    ));
                }
            }
        }
        None
    }

    /// The panel's line for a street.
    pub fn design_line(&self, r: RoadId) -> Option<String> {
        let road = self.roads.get(r.index())?;
        if road.kind != EdgeKind::Street {
            return None;
        }
        let s = self.road_section(r);
        let (bays, trees) = self.road_counts(r);
        let mut l = format!("Cross-section: {}", s.describe());
        if bays > 0 {
            l.push_str(&format!("; {bays} parking bays"));
        }
        if trees > 0 {
            l.push_str(&format!("; {trees} trees"));
        }
        if s.pave_l == 0 && s.pave_r == 0 {
            l.push_str("; people walk in the road");
        }
        Some(l)
    }

    pub(crate) fn road_design_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        for w in self.road_design.list.windows(2) {
            if w[0].road >= w[1].road {
                v.push(format!("designed streets out of order at {}", w[1].road));
            }
        }
        for d in &self.road_design.list {
            match self.roads.get(d.road.index()) {
                None => v.push(format!(
                    "a cross-section for {}, which is not there",
                    d.road
                )),
                Some(r) if r.kind != EdgeKind::Street => v.push(format!(
                    "{} is not a street but has a cross-section",
                    r.name
                )),
                _ => {}
            }
            if d.section == Section::default() {
                v.push(format!("{} is kept as designed but is standard", d.road));
            }
            if let Some(p) = d.section.problem() {
                v.push(format!("{}: {p}", d.road));
            }
        }
        v
    }
}

/// Distance from a footprint to the segment a-b (0 if it crosses it).
fn fp_dist(f: &Footprint, c: &[PosMm; 4], a: PosMm, b: PosMm) -> i64 {
    if f.contains(a) || f.contains(b) {
        return 0;
    }
    (0..4)
        .map(|i| seg_seg(c[i], c[(i + 1) % 4], a, b))
        .min()
        .unwrap_or(i64::MAX)
}

#[cfg(test)]
#[path = "road_design_tests.rs"]
mod tests;
