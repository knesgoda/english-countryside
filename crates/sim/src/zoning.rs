//! Zoning along a street's frontage, plots, house numbers and raised floors
//! (SYS-03 zoning, SYS-04's crescent test, T-02 part 2; Section 51).
//!
//! **Plots.** `ZoneFrontage` lays plots along one side of a street between
//! two points: straight, bent or curved, whatever the street does. Plot
//! fronts stand back from the street's middle by the kind's setback, and
//! each plot's side lines run square to the street at that point. Where the
//! street curves the side lines fan out (behind the outside of a bend: the
//! rear gardens widen, as behind a crescent) or close in (inside a bend).
//! Each boundary between two plots is worked out once and shared, so
//! neighbouring plots, and the houses on them, meet on exactly the same
//! line: party walls with no gap and no overlap. Plots that something
//! already stands on (a building, a road or path, a field, a brook, the
//! railway, a flood wall, another plot) are left out and the player is
//! told why.
//!
//! **Kinds** (`ZoneKind`): terraced houses, a Georgian terrace, semi-
//! detached pairs and detached houses. Widths: the Royal Crescent's 150 m
//! front holds 30 houses (Historic England list entry 1394736 and its
//! description), 5 m each, used for both terraces; semi-detached and
//! detached widths are design calls. Gardens: at least the Essex Design
//! Guide's 50 m² for smaller houses and 100 m² for larger ones. Semi-
//! detached and detached plots vary in width from plot to plot (a design
//! call, seeded, so the same every time); terraces keep an even rhythm.
//!
//! **Addresses.** Each plot has a number on its street: odd on the left
//! of the street's own direction (from the end it was first drawn from),
//! even on the right, continuing from the highest number on that side.
//! A house built on a plot is called by its address. `NameStreet` names a
//! street, and the houses on its plots take the new name.
//!
//! **Building.** `DevelopPlot` builds one plot's house, fitted to the plot
//! (walls on its side lines, door in the middle of its front);
//! `DevelopZone` builds every free plot at once, as a speculative builder
//! did a whole crescent. A zone left to itself (`auto`, the default) is
//! built one plot a day at 07:00 while newcomers are welcome and its
//! village has fewer than two empty homes.
//!
//! **Raised floors.** `SetFloorRaise` lifts a building's ground floor (0
//! to 1.5 m, in 5 cm steps) while nobody lives or works there; a Georgian
//! house stands 0.9 m up over its basement area (a design call). The
//! water must rise that much higher before it is over the floor.
//! The Environment Agency's standing advice for new homes is a floor at
//! least 600 mm above the expected flood level.

use crate::construction::{road_points, Site};
use crate::geo::{EdgeKind, Footprint};
use crate::model::UnitUse;
use crate::world::{Command, Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, PosMm};

/// Unit directions are scaled to this length.
const U: i128 = 1_000_000;
/// How far from a street a frontage's ends may be clicked.
pub const REACH_MM: i64 = 40_000;
/// A zone left to itself builds while its village has fewer empty homes
/// than this.
pub const EMPTY_WANTED: usize = 2;
pub const RAISE_MAX_MM: i64 = 1_500;
pub const RAISE_STEP_MM: i64 = 50;
/// The shortest side a plot or its house may have.
pub const MIN_SIDE_MM: i64 = 2_000;
/// The hour a zone left to itself builds its next plot.
const BUILD_HOUR: u64 = 7;
/// A name's length limit.
const NAME_MAX: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ZoneKind {
    Terrace,
    Georgian,
    Semi,
    Detached,
}
persist_unit_enum!(ZoneKind {
    Terrace = 0,
    Georgian = 1,
    Semi = 2,
    Detached = 3
});

impl ZoneKind {
    pub const ALL: [ZoneKind; 4] = [
        ZoneKind::Terrace,
        ZoneKind::Georgian,
        ZoneKind::Semi,
        ZoneKind::Detached,
    ];
}

/// What a kind of zone lays out (mm).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spec {
    pub name: &'static str,
    /// The house built on each plot.
    pub def: &'static str,
    /// A plot's width along the street (a semi-detached pair: each half).
    pub width_mm: i64,
    /// The house's depth back from the front of the plot.
    pub house_mm: i64,
    /// The plot's depth, house and garden.
    pub plot_mm: i64,
    /// The front of the plot from the middle of the street.
    pub setback_mm: i64,
    /// Open ground beside a house on a side not shared with a neighbour.
    pub gap_mm: i64,
    /// The ground floor's height above the ground.
    pub raise_mm: i64,
    /// Plot widths vary by up to this share either way (per cent).
    pub vary_pct: i64,
    /// Houses go up in pairs sharing one wall.
    pub pairs: bool,
}

pub fn spec(k: ZoneKind) -> Spec {
    match k {
        ZoneKind::Terrace => Spec {
            name: "terraced houses",
            def: "ec.terrace_house",
            width_mm: 5_000,
            house_mm: 10_000,
            plot_mm: 22_000,
            setback_mm: 6_500,
            gap_mm: 0,
            raise_mm: 0,
            vary_pct: 0,
            pairs: false,
        },
        ZoneKind::Georgian => Spec {
            name: "a Georgian terrace",
            def: "ec.georgian_house",
            width_mm: 5_000,
            house_mm: 12_000,
            plot_mm: 32_000,
            setback_mm: 8_500,
            gap_mm: 0,
            raise_mm: 900,
            vary_pct: 0,
            pairs: false,
        },
        ZoneKind::Semi => Spec {
            name: "semi-detached houses",
            def: "ec.semi_house",
            width_mm: 7_500,
            house_mm: 9_000,
            plot_mm: 23_000,
            setback_mm: 10_000,
            gap_mm: 1_250,
            raise_mm: 0,
            vary_pct: 10,
            pairs: true,
        },
        ZoneKind::Detached => Spec {
            name: "detached houses",
            def: "ec.detached_house",
            width_mm: 12_000,
            house_mm: 9_000,
            plot_mm: 21_000,
            setback_mm: 12_000,
            gap_mm: 1_500,
            raise_mm: 0,
            vary_pct: 15,
            pairs: false,
        },
    }
}

/// One plot along a zoned street.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plot {
    /// The whole plot: front left, front right, back right, back left
    /// (left and right as seen from the street).
    pub corners: Vec<PosMm>,
    /// Where its house stands (or will), in the same order.
    pub house: Vec<PosMm>,
    /// Its number on the street.
    pub number: u32,
    pub building: Option<BuildingId>,
    /// Unzoned before it was built on.
    pub removed: bool,
}
persist_struct!(Plot {
    corners,
    house,
    number,
    building,
    removed
});

impl Plot {
    pub fn free(&self) -> bool {
        !self.removed && self.building.is_none()
    }

    pub fn quad(&self) -> [PosMm; 4] {
        quad(&self.corners)
    }

    pub fn house_quad(&self) -> [PosMm; 4] {
        quad(&self.house)
    }

    pub fn footprint(&self) -> Footprint {
        Footprint::from_corners(BuildingId(u32::MAX), self.quad())
    }
}

fn quad(v: &[PosMm]) -> [PosMm; 4] {
    let mut q = [PosMm::default(); 4];
    for (i, p) in v.iter().take(4).enumerate() {
        q[i] = *p;
    }
    q
}

/// Plots along one side of one street.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Zone {
    pub kind: ZoneKind,
    pub road: RoadId,
    /// On the left of the street's own direction (odd numbers).
    pub left: bool,
    /// Built a plot at a time as homes are wanted.
    pub auto: bool,
    pub plots: Vec<Plot>,
}
persist_struct!(Zone {
    kind,
    road,
    left,
    auto,
    plots
});

/// A building's ground floor raised above the ground.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Raise {
    pub building: BuildingId,
    pub mm: i64,
}
persist_struct!(Raise { building, mm });

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Zoning {
    pub zones: Vec<Zone>,
    pub raised: Vec<Raise>,
    /// The daily build is scheduled.
    pub ticking: bool,
}
persist_struct!(Zoning {
    zones,
    raised,
    ticking
});

pub(crate) fn wanted(w: &World) -> bool {
    w.zoning != Zoning::default()
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.zoning);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Zoning, DecodeError> {
    let z: Zoning = Dec::new(s).get()?;
    for (zi, zone) in z.zones.iter().enumerate() {
        if let Some(p) = zone
            .plots
            .iter()
            .find(|p| p.corners.len() != 4 || p.house.len() != 4)
        {
            return Err(DecodeError(format!(
                "zone {zi}: plot {} has {} corners and its house {}, not 4 each",
                p.number,
                p.corners.len(),
                p.house.len()
            )));
        }
    }
    Ok(z)
}

// ---------------------------------------------------------------- geometry

pub(crate) fn cross(ax: i128, ay: i128, bx: i128, by: i128) -> i128 {
    ax * by - ay * bx
}

/// Is the quad a proper convex four-sided shape, every side at least
/// `MIN_SIDE_MM` long?
pub fn convex(c: &[PosMm; 4]) -> bool {
    let mut sign = 0i128;
    for i in 0..4 {
        let (a, b, d) = (c[i], c[(i + 1) % 4], c[(i + 2) % 4]);
        if a.dist_mm(b) < MIN_SIDE_MM {
            return false;
        }
        let k = cross(
            (b.x - a.x) as i128,
            (b.y - a.y) as i128,
            (d.x - b.x) as i128,
            (d.y - b.y) as i128,
        );
        if k == 0 || (sign != 0 && k.signum() != sign) {
            return false;
        }
        sign = k.signum();
    }
    true
}

/// The way a shape's front faces (out of it, square to its front),
/// scaled to a million.
pub fn outward(c: &[PosMm; 4]) -> (i64, i64) {
    let (dx, dy) = ((c[1].x - c[0].x) as i128, (c[1].y - c[0].y) as i128);
    // Front left to front right runs to the viewer's right; the viewer
    // faces the building, so out of it is a quarter turn clockwise.
    let (ox, oy) = unit(dy, -dx);
    (ox as i64, oy as i64)
}

/// `(x, y)` scaled to length `U` (rounded); zero stays zero.
pub(crate) fn unit(x: i128, y: i128) -> (i128, i128) {
    let len = ec_sim_core::isqrt((x * x + y * y) as u128) as i128;
    if len == 0 {
        return (0, 0);
    }
    (div_round(x * U, len), div_round(y * U, len))
}

fn div_round(n: i128, d: i128) -> i128 {
    if n >= 0 {
        (n + d / 2) / d
    } else {
        -((-n + d / 2) / d)
    }
}

/// `p` moved `mm` along unit direction `n`.
pub(crate) fn step(p: PosMm, n: (i128, i128), mm: i64) -> PosMm {
    PosMm::new(
        p.x + div_round(n.0 * mm as i128, U) as i64,
        p.y + div_round(n.1 * mm as i128, U) as i64,
        0,
    )
}

/// `p` to `q`, `num / den` of the way.
pub(crate) fn lerp(p: PosMm, q: PosMm, num: i128, den: i128) -> PosMm {
    PosMm::new(
        p.x + div_round((q.x - p.x) as i128 * num, den) as i64,
        p.y + div_round((q.y - p.y) as i128 * num, den) as i64,
        0,
    )
}

/// The nearest point on a polyline: (distance, distance along it, segment,
/// share of that segment as `(num, den)`).
pub(crate) fn project(pts: &[PosMm], p: PosMm) -> (i64, i64, usize, (i128, i128)) {
    let mut best = (i64::MAX, 0, 0, (0, 1));
    let mut along = 0i64;
    for (i, w) in pts.windows(2).enumerate() {
        let (a, b) = (w[0], w[1]);
        let (dx, dy) = ((b.x - a.x) as i128, (b.y - a.y) as i128);
        let len2 = (dx * dx + dy * dy).max(1);
        let t = (
            ((p.x - a.x) as i128 * dx + (p.y - a.y) as i128 * dy).clamp(0, len2),
            len2,
        );
        let q = lerp(a, b, t.0, t.1);
        let d = q.dist_mm(p);
        let seg = a.dist_mm(b);
        if d < best.0 {
            best = (d, along + div_round(seg as i128 * t.0, t.1) as i64, i, t);
        }
        along += seg;
    }
    best
}

/// Is `at` on the left of the street through `pts`, going along it
/// towards `toward`?
pub(crate) fn side_along(pts: &[PosMm], at: PosMm, toward: PosMm) -> bool {
    let (pa, pb) = (project(pts, at), project(pts, toward));
    let (i, (num, den)) = (pa.2, pa.3);
    let foot = lerp(pts[i], pts[i + 1], num, den);
    let k = cross(
        (pts[i + 1].x - pts[i].x) as i128,
        (pts[i + 1].y - pts[i].y) as i128,
        (at.x - foot.x) as i128,
        (at.y - foot.y) as i128,
    );
    let forward = pb.1 >= pa.1;
    (k >= 0) == forward
}

/// A point along the street with the way into the plots there.
#[derive(Clone, Copy, Debug)]
struct Station {
    front: PosMm,
    into: (i128, i128),
}

/// Plots laid out along a frontage, before they are zoned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub road: RoadId,
    pub left: bool,
    /// Each plot's corners and its house's, in order along the street.
    pub plots: Vec<([PosMm; 4], [PosMm; 4])>,
    /// Plots left out, and why.
    pub left_out: Vec<String>,
}

/// A seeded share in `-pct..=pct` per cent for plot `i` of zone `z`, as a
/// weight around 1,000.
fn weight(z: usize, i: usize, pct: i64) -> i128 {
    if pct == 0 {
        return 1_000;
    }
    let mut x = 0xEC51_0000_0000_0000u64 ^ ((z as u64) << 32) ^ i as u64;
    // splitmix64
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut y = x;
    y = (y ^ (y >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    y = (y ^ (y >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    y ^= y >> 31;
    let span = (2 * pct * 10 + 1) as u64;
    1_000 + (y % span) as i128 - (pct * 10) as i128
}

impl World {
    /// The street (not raised over a bridge) nearest `p`, within reach,
    /// and the line it follows.
    fn frontage_road(&self, p: PosMm) -> Option<(RoadId, Vec<PosMm>)> {
        let mut best: Option<(i64, RoadId, Vec<PosMm>)> = None;
        for r in &self.roads {
            if r.removed || r.raised || r.kind != EdgeKind::Street {
                continue;
            }
            let pts = road_points(r.a, r.b, r.bend, false);
            let (d, ..) = project(&pts, p);
            if d <= REACH_MM && best.as_ref().is_none_or(|b| d < b.0) {
                best = Some((d, r.id, pts));
            }
        }
        best.map(|(_, r, pts)| (r, pts))
    }

    /// The street (not raised over a bridge) nearest `at`, within 40 m of
    /// its middle.
    pub fn street_near(&self, at: PosMm) -> Option<RoadId> {
        self.frontage_road(at).map(|(r, _)| r)
    }

    /// Is zone `zi`'s street still there?
    pub fn zone_street_open(&self, zi: usize) -> bool {
        self.zoning
            .zones
            .get(zi)
            .and_then(|z| self.roads.get(z.road.index()))
            .is_some_and(|r| !r.removed)
    }

    /// The street a frontage from `a` to `b` follows: the one both ends
    /// are nearest (at a corner, either street is near the start), else
    /// the one nearest `a`.
    pub(crate) fn frontage_street(&self, a: PosMm, b: PosMm) -> Option<(RoadId, Vec<PosMm>)> {
        let (road, pts) = self.frontage_road(a)?;
        Some(
            self.roads
                .iter()
                .filter(|r| !r.removed && !r.raised && r.kind == EdgeKind::Street)
                .map(|r| {
                    let pts = road_points(r.a, r.b, r.bend, false);
                    let d = project(&pts, a).0.max(project(&pts, b).0);
                    (d, r.id, pts)
                })
                .filter(|(d, ..)| *d <= REACH_MM)
                .min_by_key(|(d, r, _)| (*d, *r))
                .map_or((road, pts), |(_, r, pts)| (r, pts)),
        )
    }

    /// Is `at` on the left of the street, going along it towards
    /// `toward`? (A point on the street's middle line counts as the left.)
    /// The zoning tool's first click is beside the street where the plots
    /// go.
    pub fn frontage_side(&self, at: PosMm, toward: PosMm) -> Option<bool> {
        let (_, pts) = self.frontage_street(at, toward)?;
        Some(side_along(&pts, at, toward))
    }

    /// What zoning a layout gives: how many plots, for what, along which
    /// street, their numbers and any left out (and why).
    pub fn frontage_note(&self, lay: &Layout, kind: ZoneKind) -> String {
        let first = self.next_number(lay.road, lay.left);
        let n = lay.plots.len();
        let last = first + 2 * n.saturating_sub(1) as u32;
        let name = &self.roads[lay.road.index()].name;
        let side = if lay.left { "odd" } else { "even" };
        let mut msg = format!(
            "{n} plot{} for {} along {name}: numbers {first} to {last} ({side})",
            if n == 1 { "" } else { "s" },
            spec(kind).name
        );
        if !lay.left_out.is_empty() {
            // Each reason once, with how many plots it kept out.
            let mut why: Vec<(String, usize)> = Vec::new();
            for r in &lay.left_out {
                match why.iter_mut().find(|(w, _)| w == r) {
                    Some((_, n)) => *n += 1,
                    None => why.push((r.clone(), 1)),
                }
            }
            let list: Vec<String> = why.iter().map(|(w, n)| format!("{w}: {n}")).collect();
            msg.push_str(&format!(
                "; {} left out ({})",
                lay.left_out.len(),
                list.join(", ")
            ));
        }
        msg
    }

    /// Plots of `kind` along the street from `a` to `b`, on the left of
    /// that way (`left`) or its right.
    pub fn layout_frontage(
        &self,
        a: PosMm,
        b: PosMm,
        left: bool,
        kind: ZoneKind,
    ) -> Result<Layout, String> {
        let sp = spec(kind);
        let Some((road, pts)) = self.frontage_street(a, b) else {
            return Err(format!(
                "start the frontage on a street (within {} m of its middle)",
                REACH_MM / 1000
            ));
        };
        let name = self.roads[road.index()].name.clone();
        let (pa, pb) = (project(&pts, a), project(&pts, b));
        if pb.0 > REACH_MM {
            return Err(format!(
                "both ends of a frontage must be on the same street: the end is not on {name}"
            ));
        }
        // Along the street's own direction.
        let (lo, hi, left) = if pa.1 <= pb.1 {
            (pa, pb, left)
        } else {
            (pb, pa, !left)
        };
        let sign: i128 = if left { 1 } else { -1 };
        // Into the plots at each point of the street's line.
        let seg_n: Vec<(i128, i128)> = pts
            .windows(2)
            .map(|w| unit(-(w[1].y - w[0].y) as i128, (w[1].x - w[0].x) as i128))
            .collect();
        let vert_n = |i: usize| -> (i128, i128) {
            let (p, q) = (
                seg_n[i.saturating_sub(1).min(seg_n.len() - 1)],
                seg_n[i.min(seg_n.len() - 1)],
            );
            let (x, y) = unit(p.0 + q.0, p.1 + q.1);
            (sign * x, sign * y)
        };
        let station = |i: usize, (num, den): (i128, i128)| -> Station {
            let (n0, n1) = (vert_n(i), vert_n(i + 1));
            let into = unit(
                n0.0 * (den - num) + n1.0 * num,
                n0.1 * (den - num) + n1.1 * num,
            );
            let mid = lerp(pts[i], pts[i + 1], num, den);
            Station {
                front: step(mid, into, sp.setback_mm),
                into,
            }
        };
        // The front line: the frontage's ends and the street's bends
        // between.
        let mut line = vec![station(lo.2, lo.3)];
        for i in lo.2 + 1..=hi.2 {
            line.push(station(i, (0, 1)));
        }
        line.push(station(hi.2, hi.3));
        line.dedup_by(|x, y| x.front == y.front);
        let mut cum = vec![0i64];
        for w in line.windows(2) {
            cum.push(cum.last().copied().unwrap_or(0) + w[0].front.dist_mm(w[1].front));
        }
        let total = cum.last().copied().unwrap_or(0);
        let unit_w = if sp.pairs {
            2 * sp.width_mm
        } else {
            sp.width_mm
        };
        let units = (total / unit_w) as usize;
        if units == 0 {
            return Err(format!(
                "too short: {:.1} m of frontage, and {} need {:.1} m",
                total as f64 / 1000.0,
                sp.name,
                unit_w as f64 / 1000.0
            ));
        }
        // Where each plot begins, along the front line.
        let zi = self.zoning.zones.len();
        let weights: Vec<i128> = (0..units).map(|i| weight(zi, i, sp.vary_pct)).collect();
        let sum: i128 = weights.iter().sum();
        let mut marks = vec![0i64];
        let mut acc = 0i128;
        for w in &weights {
            let start = div_round(acc * total as i128, sum) as i64;
            acc += w;
            let end = div_round(acc * total as i128, sum) as i64;
            if sp.pairs {
                marks.push((start + end) / 2);
            }
            marks.push(end);
        }
        let at = |s: i64| -> Station {
            let j = (cum.partition_point(|c| *c <= s).max(1) - 1).min(line.len() - 2);
            let seg = (cum[j + 1] - cum[j]).max(1) as i128;
            let num = (s - cum[j]) as i128;
            let (p, q) = (line[j], line[j + 1]);
            let into = unit(
                p.into.0 * (seg - num) + q.into.0 * num,
                p.into.1 * (seg - num) + q.into.1 * num,
            );
            Station {
                front: lerp(p.front, q.front, num, seg),
                into,
            }
        };
        let st: Vec<Station> = marks.iter().map(|m| at(*m)).collect();
        let mut plots = Vec::new();
        let mut left_out = Vec::new();
        for k in 0..st.len() - 1 {
            let (s0, s1) = (st[k], st[k + 1]);
            let (gap0, gap1) = match (sp.pairs, sp.gap_mm) {
                (_, 0) => (0, 0),
                (true, g) if k % 2 == 0 => (g, 0),
                (true, g) => (0, g),
                (false, g) => (g, g),
            };
            // The house's corner on one side: on the plot's line where it
            // is shared, else in from it.
            let side = |s: Station, other: Station, gap: i64| -> (PosMm, PosMm) {
                let f = if gap == 0 {
                    s.front
                } else {
                    let len = s.front.dist_mm(other.front).max(1) as i128;
                    lerp(s.front, other.front, gap as i128, len)
                };
                (f, step(f, s.into, sp.house_mm))
            };
            let (h0f, h0b) = side(s0, s1, gap0);
            let (h1f, h1b) = side(s1, s0, gap1);
            let (b0, b1) = (
                step(s0.front, s0.into, sp.plot_mm),
                step(s1.front, s1.into, sp.plot_mm),
            );
            // Seen from the street, the left of the street's own way runs
            // to the right.
            let (plot, house) = if left {
                ([s0.front, s1.front, b1, b0], [h0f, h1f, h1b, h0b])
            } else {
                ([s1.front, s0.front, b0, b1], [h1f, h0f, h0b, h1b])
            };
            if !convex(&plot) || !convex(&house) {
                left_out.push("the street bends too sharply there".to_string());
                continue;
            }
            let fp = Footprint::from_corners(BuildingId(u32::MAX), plot);
            if let Some(why) = self.ground_taken(&fp, None) {
                left_out.push(why);
                continue;
            }
            plots.push((plot, house));
        }
        if plots.is_empty() {
            return Err(format!(
                "no plot fits along {name}: {}",
                left_out.first().cloned().unwrap_or_default()
            ));
        }
        Ok(Layout {
            road,
            left,
            plots,
            left_out,
        })
    }

    /// What already stands on the ground a plot (`fp`) would take, if
    /// anything: a building, a road or path, a field, a brook, the railway,
    /// a flood defence or another plot (but not `own`).
    pub(crate) fn ground_taken(&self, fp: &Footprint, own: Option<(u32, u32)>) -> Option<String> {
        if let Some(f) = self.graph.footprints.iter().find(|f| f.overlaps(fp)) {
            let mine =
                own.and_then(|(z, i)| self.zoning.zones[z as usize].plots[i as usize].building);
            if mine != Some(f.building) {
                return Some(format!(
                    "{} stands there",
                    self.buildings[f.building.index()].name
                ));
            }
        }
        for e in &self.graph.edges {
            if e.removed {
                continue;
            }
            let (p, q) = (self.graph.node(e.a).pos, self.graph.node(e.b).pos);
            if crate::geo::bbox_overlaps(p, q, fp) && fp.blocks_segment(p, q) {
                return Some(format!("{} runs through it", e.label));
            }
        }
        if let Some(why) = self.annexe_under(fp) {
            return Some(format!("it {why}"));
        }
        if let Some(b) = self.brook_under(fp) {
            return Some(format!("{b} runs through it"));
        }
        if let Some(c) = self.castle_under(fp) {
            return Some(format!("it {c}"));
        }
        if let Some(f) = self.field_under(fp) {
            return Some(format!("{f} is there"));
        }
        if let Some(d) = self.defence_under(fp) {
            return Some(format!("{d} runs through it"));
        }
        if let Some(why) = self.rail_under(fp) {
            return Some(why);
        }
        self.plot_under(fp, own)
    }

    /// The plot (built on or not) that `fp` would stand on, apart from
    /// `own`.
    pub(crate) fn plot_under(&self, fp: &Footprint, own: Option<(u32, u32)>) -> Option<String> {
        for (zi, z) in self.zoning.zones.iter().enumerate() {
            for (pi, p) in z.plots.iter().enumerate() {
                if p.removed || own == Some((zi as u32, pi as u32)) {
                    continue;
                }
                if p.footprint().overlaps(fp) {
                    let at = self.address(zi, pi);
                    return Some(match p.building {
                        Some(_) => format!("it is {at}'s garden"),
                        None => format!("it is zoned for {at}"),
                    });
                }
            }
        }
        None
    }

    /// Does the line p-q run through a plot that has its house?
    pub(crate) fn garden_in_way(&self, p: PosMm, q: PosMm) -> Option<String> {
        for (zi, z) in self.zoning.zones.iter().enumerate() {
            for (pi, plot) in z.plots.iter().enumerate() {
                if plot.removed || plot.building.is_none() {
                    continue;
                }
                let fp = plot.footprint();
                if crate::geo::bbox_overlaps(p, q, &fp) && fp.blocks_segment(p, q) {
                    return Some(format!(
                        "would run through {}'s garden",
                        self.address(zi, pi)
                    ));
                }
            }
        }
        None
    }

    /// A plot's address: its number and street.
    pub fn address(&self, zone: usize, plot: usize) -> String {
        let z = &self.zoning.zones[zone];
        let letter = self
            .plot_letter(zone, plot)
            .map(String::from)
            .unwrap_or_default();
        format!(
            "{}{letter} {}",
            z.plots[plot].number,
            self.roads[z.road.index()].name
        )
    }

    /// The address of a building on a plot.
    pub fn building_address(&self, b: BuildingId) -> Option<String> {
        for (zi, z) in self.zoning.zones.iter().enumerate() {
            if let Some(pi) = z.plots.iter().position(|p| p.building == Some(b)) {
                return Some(self.address(zi, pi));
            }
        }
        None
    }

    /// How high a building's ground floor stands above the ground (mm).
    pub fn floor_raise(&self, b: BuildingId) -> i64 {
        self.zoning
            .raised
            .iter()
            .find(|r| r.building == b)
            .map_or(0, |r| r.mm)
    }

    /// The next number on one side of a street.
    fn next_number(&self, road: RoadId, left: bool) -> u32 {
        let top = self
            .zoning
            .zones
            .iter()
            .filter(|z| z.road == road && z.left == left)
            .flat_map(|z| z.plots.iter().filter(|p| !p.removed).map(|p| p.number))
            .max();
        match top {
            Some(n) => n + 2,
            None if left => 1,
            None => 2,
        }
    }

    // ------------------------------------------------------------ commands

    pub(crate) fn cmd_zone_frontage(
        &mut self,
        a: PosMm,
        b: PosMm,
        left: bool,
        kind: ZoneKind,
    ) -> Result<String, String> {
        let lay = self.layout_frontage(a, b, left, kind)?;
        let note = self.frontage_note(&lay, kind);
        let first = self.next_number(lay.road, lay.left);
        let plots: Vec<Plot> = lay
            .plots
            .iter()
            .enumerate()
            .map(|(i, (c, h))| Plot {
                corners: c.to_vec(),
                house: h.to_vec(),
                number: first + 2 * i as u32,
                building: None,
                removed: false,
            })
            .collect();
        self.zoning.zones.push(Zone {
            kind,
            road: lay.road,
            left: lay.left,
            auto: true,
            plots,
        });
        self.zoning_ensure_ticking();
        Ok(format!("Zoned {note}"))
    }

    pub(crate) fn cmd_develop_plot(&mut self, zone: u32, plot: u32) -> Result<String, String> {
        let (zi, pi) = (zone as usize, plot as usize);
        let Some(z) = self.zoning.zones.get(zi) else {
            return Err(format!("no zone {zone}"));
        };
        let Some(p) = z.plots.get(pi) else {
            return Err(format!("zone {zone} has no plot {plot}"));
        };
        if p.removed {
            return Err(format!("plot {plot} of zone {zone} is no longer zoned"));
        }
        let at = self.address(zi, pi);
        if !self.zone_street_open(zi) {
            let street = &self.roads[z.road.index()].name;
            return Err(format!("{at}: its street, {street}, is gone"));
        }
        if p.building.is_some() {
            return Err(format!("{at} is built already"));
        }
        let sp = spec(z.kind);
        let (house, fp) = (p.house_quad(), p.footprint());
        // Anything put there since it was zoned.
        if let Some(why) = self.ground_taken(&fp, Some((zone, plot))) {
            return Err(format!("{at}: {why}"));
        }
        let def = self
            .find_def(sp.def)
            .ok_or_else(|| format!("unknown building `{}`", sp.def))?;
        let (bid, _) = self.build_on(
            &def,
            Site::Shape(house),
            Some((at.clone(), (zone, plot))),
            true,
        )?;
        self.zoning.zones[zi].plots[pi].building = Some(bid);
        if sp.raise_mm > 0 {
            self.zoning.raised.push(Raise {
                building: bid,
                mm: sp.raise_mm,
            });
        }
        Ok(format!("built {at} ({})", def.name))
    }

    pub(crate) fn cmd_develop_zone(&mut self, zone: u32) -> Result<String, String> {
        let Some(z) = self.zoning.zones.get(zone as usize) else {
            return Err(format!("no zone {zone}"));
        };
        let free: Vec<u32> = (0..z.plots.len())
            .filter(|i| z.plots[*i].free())
            .map(|i| i as u32)
            .collect();
        if free.is_empty() {
            return Err("every plot in this zone is built or unzoned".into());
        }
        let (mut built, mut failed) = (Vec::new(), Vec::new());
        for i in free {
            match self.act(&Command::DevelopPlot { zone, plot: i }) {
                Ok(_) => built.push(i),
                Err(e) => failed.push(e),
            }
        }
        if built.is_empty() {
            return Err(failed.first().cloned().unwrap_or_default());
        }
        let first = self.address(zone as usize, built[0] as usize);
        let mut msg = format!(
            "Built {} house{} from {first}",
            built.len(),
            if built.len() == 1 { "" } else { "s" }
        );
        if !failed.is_empty() {
            msg.push_str(&format!("; {} not built ({})", failed.len(), failed[0]));
        }
        Ok(msg)
    }

    pub(crate) fn cmd_unzone(&mut self, zone: u32) -> Result<String, String> {
        let Some(z) = self.zoning.zones.get_mut(zone as usize) else {
            return Err(format!("no zone {zone}"));
        };
        let mut n = 0;
        for p in z.plots.iter_mut().filter(|p| p.free()) {
            p.removed = true;
            n += 1;
        }
        if n == 0 {
            return Err("no free plots to unzone".into());
        }
        let kept = z.plots.iter().filter(|p| p.building.is_some()).count();
        Ok(format!(
            "Unzoned {n} free plot{}; {kept} built stay",
            if n == 1 { "" } else { "s" }
        ))
    }

    pub(crate) fn cmd_zone_auto(&mut self, zone: u32, on: bool) -> Result<String, String> {
        let Some(z) = self.zoning.zones.get_mut(zone as usize) else {
            return Err(format!("no zone {zone}"));
        };
        z.auto = on;
        if on {
            self.zoning_ensure_ticking();
            Ok("Built a plot at a time as homes are wanted".into())
        } else {
            Ok("Left for you to build".into())
        }
    }

    pub(crate) fn cmd_name_street(&mut self, road: RoadId, name: &str) -> Result<String, String> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > NAME_MAX {
            return Err(format!("a street's name is 1 to {NAME_MAX} letters"));
        }
        match self.roads.get(road.index()) {
            None => return Err(format!("no road {road}")),
            Some(r) if r.removed => return Err(format!("{} is gone", r.name)),
            Some(r) if r.kind != EdgeKind::Street => {
                return Err(format!("{} is not a street", r.name))
            }
            Some(_) => {}
        }
        if self
            .roads
            .iter()
            .any(|r| !r.removed && r.id != road && r.name.eq_ignore_ascii_case(name))
        {
            return Err(format!("there is already a {name}"));
        }
        let old = std::mem::replace(&mut self.roads[road.index()].name, name.to_string());
        for e in self.graph.edges.iter_mut() {
            if e.road == Some(road) {
                e.label = name.to_string();
            }
        }
        // Houses on its plots go by their new addresses.
        let mut moved = Vec::new();
        for (zi, z) in self.zoning.zones.iter().enumerate() {
            if z.road != road {
                continue;
            }
            for (pi, p) in z.plots.iter().enumerate() {
                if let Some(b) = p.building {
                    moved.push((b, self.address(zi, pi)));
                }
            }
        }
        for (b, new) in moved {
            self.rename_building(b, &new);
        }
        self.network_changed();
        Ok(format!("{old} is now {name}"))
    }

    /// Gives a building, its places and its doors a new name.
    fn rename_building(&mut self, b: BuildingId, new: &str) {
        let old = std::mem::replace(&mut self.buildings[b.index()].name, new.to_string());
        let swap = |s: &mut String| {
            if let Some(rest) = s.strip_prefix(old.as_str()) {
                *s = format!("{new}{rest}");
            }
        };
        for p in self.places.iter_mut().filter(|p| p.building == b) {
            swap(&mut p.name);
        }
        for a in self.accesses.iter_mut().filter(|a| a.building == b) {
            swap(&mut a.label);
        }
        for s in self.shops.iter_mut() {
            if self.places[s.place.index()].building == b {
                swap(&mut s.name);
            }
        }
    }

    pub(crate) fn cmd_floor_raise(&mut self, b: BuildingId, mm: i64) -> Result<String, String> {
        let Some(bld) = self.buildings.get(b.index()) else {
            return Err(format!("no building {b}"));
        };
        let name = bld.name.clone();
        if !(0..=RAISE_MAX_MM).contains(&mm) || mm % RAISE_STEP_MM != 0 {
            return Err(format!(
                "a ground floor is raised 0 to {:.1} m, in {} cm steps",
                RAISE_MAX_MM as f64 / 1000.0,
                RAISE_STEP_MM / 10
            ));
        }
        let lived = self
            .households
            .iter()
            .any(|h| !h.members.is_empty() && self.places[h.home.index()].building == b);
        let worked = self
            .jobs
            .iter()
            .any(|j| j.holder.is_some() && self.places[j.place.index()].building == b);
        if lived || worked {
            return Err(format!(
                "{name} is in use: its floor can be raised only before anyone moves in"
            ));
        }
        if !self.units.iter().any(|u| u.building == b && u.floor == 0) {
            return Err(format!("{name} has no ground floor to raise"));
        }
        self.zoning.raised.retain(|r| r.building != b);
        if mm > 0 {
            self.zoning.raised.push(Raise { building: b, mm });
            self.zoning.raised.sort_by_key(|r| r.building);
        }
        let steps = (mm + 179) / 180;
        Ok(if mm == 0 {
            format!("{name}'s ground floor is at ground level")
        } else {
            format!(
                "{name}'s ground floor is {:.2} m up ({steps} step{} to the door)",
                mm as f64 / 1000.0,
                if steps == 1 { "" } else { "s" }
            )
        })
    }

    // -------------------------------------------------------------- daily

    pub(crate) fn zoning_ensure_ticking(&mut self) {
        if self.zoning.ticking || !self.zoning.zones.iter().any(|z| z.auto) {
            return;
        }
        self.zoning.ticking = true;
        let day = ec_sim_core::time::day_of(self.tick);
        let at = ec_sim_core::time::at(day, BUILD_HOUR, 0);
        let (day, at) = if at <= self.tick {
            (day + 1, ec_sim_core::time::at(day + 1, BUILD_HOUR, 0))
        } else {
            (day, at)
        };
        self.schedule(at, Event::ZoneDay { day });
    }

    /// 07:00: each zone left to itself builds its next plot, if homes are
    /// wanted in its village.
    pub(crate) fn on_zone_day(&mut self, day: u64) {
        // Plots on kept land, conservation areas too, are left alone
        // (Section 67).
        let open: Vec<usize> = (0..self.zoning.zones.len())
            .filter(|zi| {
                let z = &self.zoning.zones[*zi];
                z.auto
                    && (0..z.plots.len()).any(|p| z.plots[p].free() && !self.plot_held_auto(*zi, p))
            })
            .filter(|z| self.zone_street_open(*z))
            .collect();
        if open.is_empty() {
            self.zoning.ticking = false;
            return;
        }
        self.schedule(
            ec_sim_core::time::at(day + 1, BUILD_HOUR, 0),
            Event::ZoneDay { day: day + 1 },
        );
        for zi in open {
            if !self.homes_wanted(zi) {
                continue;
            }
            let free: Vec<u32> = (0..self.zoning.zones[zi].plots.len())
                .filter(|i| self.zoning.zones[zi].plots[*i].free() && !self.plot_held_auto(zi, *i))
                .map(|i| i as u32)
                .collect();
            for i in free {
                let c = Command::DevelopPlot {
                    zone: zi as u32,
                    plot: i,
                };
                if self.act(&c).is_ok() {
                    break;
                }
            }
        }
    }

    /// Are homes wanted where zone `zi` is: newcomers welcome and room for
    /// them, and fewer than `EMPTY_WANTED` empty homes in its village?
    pub fn homes_wanted(&self, zi: usize) -> bool {
        if !self.settlement.enabled
            || self.live_households() as u32 >= self.settlement.max_households
            || !self.zone_street_open(zi)
        {
            return false;
        }
        let z = &self.zoning.zones[zi];
        let Some(p) = z.plots.iter().find(|p| p.free()) else {
            return false;
        };
        let council = self.council_at(p.corners[0]);
        let empty = self
            .vacant_homes()
            .into_iter()
            .filter(|h| {
                self.council_at(self.graph.node(self.places[h.index()].node).pos) == council
            })
            .count();
        empty < EMPTY_WANTED
    }

    /// Zoning's invariants: houses on their plots, plots apart, numbers
    /// unique on each side of a street, raised floors in range.
    pub(crate) fn zoning_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        let mut numbers = std::collections::BTreeSet::new();
        let mut all: Vec<(usize, usize, Footprint)> = Vec::new();
        for (zi, z) in self.zoning.zones.iter().enumerate() {
            if z.road.index() >= self.roads.len() {
                v.push(format!("zone {zi} is on a road that does not exist"));
                continue;
            }
            for (pi, p) in z.plots.iter().enumerate() {
                if p.removed {
                    continue;
                }
                if !numbers.insert((z.road, z.left, p.number, self.plot_letter(zi, pi))) {
                    v.push(format!("two plots are {}", self.address(zi, pi)));
                }
                if p.number % 2 != if z.left { 1 } else { 0 } {
                    v.push(format!("{} is on the wrong side", self.address(zi, pi)));
                }
                if let Some(b) = p.building {
                    match self.graph.footprints.iter().find(|f| f.building == b) {
                        Some(f) if f.corners() == p.house_quad() => {}
                        Some(f)
                            if Footprint::from_corners(b, p.house_quad()).min == f.min
                                && Footprint::from_corners(b, p.house_quad()).max == f.max
                                && f.turn.is_none() => {}
                        _ => v.push(format!(
                            "{}'s house is not where its plot says",
                            self.address(zi, pi)
                        )),
                    }
                }
                let fp = p.footprint();
                for (zj, pj, o) in &all {
                    if o.overlaps(&fp) {
                        v.push(format!(
                            "{} and {} overlap",
                            self.address(*zj, *pj),
                            self.address(zi, pi)
                        ));
                    }
                }
                all.push((zi, pi, fp));
            }
        }
        for r in &self.zoning.raised {
            if r.building.index() >= self.buildings.len() || !(1..=RAISE_MAX_MM).contains(&r.mm) {
                v.push(format!("{} has a raised floor of {} mm", r.building, r.mm));
            }
        }
        v
    }

    /// The house a definition makes on plots of each kind, for the game's
    /// tool list.
    pub fn zone_kinds(&self) -> Vec<(ZoneKind, &'static str)> {
        ZoneKind::ALL.iter().map(|k| (*k, spec(*k).name)).collect()
    }

    /// Is `b` a dwelling building nobody lives in? (For tests and reports.)
    pub fn building_empty(&self, b: BuildingId) -> bool {
        self.places
            .iter()
            .filter(|p| p.building == b && self.units[p.unit.index()].usage == UnitUse::Dwelling)
            .all(|p| {
                !self
                    .households
                    .iter()
                    .any(|h| !h.members.is_empty() && h.home == p.id)
            })
    }
}
