//! A seeded region (SYS-01, T-01; Section 52): one number makes a whole
//! region of two settlements, a brook between them, the lane that joins
//! them over a bridge and a branch railway with a station at each, every
//! piece built through the ordinary commands, so the world it makes is
//! saved, reloaded, replayed and edited like any other.
//!
//! **The plan.** `plan(seed)` works out the region before anything is
//! built, from the seed alone, in whole numbers (no floating point, so a
//! seed makes the same region on every machine):
//!
//! - **A brook** running north to south across the land, meandering up to
//!   35 m either way, with its own width, banks, meadow and catchment.
//! - **The first settlement** east of it, its main street leaving the
//!   regional road westwards in two curving sections at an angle up to 25
//!   degrees, with lanes branching off on either side, each curving.
//! - **The second settlement** west of the brook, 300 to 600 m beyond it,
//!   laid out the same way with its own angle, lengths and lanes. It is
//!   founded as a village of its own, with its own parish council.
//! - **The lane between them**, from the end of one main street to the
//!   start of the other, kinked where its sections meet, over the brook on
//!   a 90 m bridge.
//! - **A branch railway** from the main line, south of both settlements,
//!   over the brook on a 140 m viaduct, with a station at each settlement
//!   at the end of a station road.
//! - **Names**: each settlement's from a seeded pair of English place-name
//!   parts (invented combinations), streets from a list of ordinary English
//!   street names, the brook from another.
//! - **What stands there**: a school, a shop with a flat and a pub in the
//!   first settlement, a shop and a pub in the second, a church in each, a
//!   farmyard with a field on the lane between; then every street zoned on
//!   both sides (Section 51) with houses of a kind chosen for each street,
//!   and built.
//!
//! A plan is checked before it is built: every street at least 100 m from
//! the brook's line (no house in its valley), lanes not crossing, the
//! railway below everything. A plan that fails is drawn again from the
//! same seed (attempt 2, 3, ...), so a seed always makes the same region.
//!
//! **Building.** `generate(seed)` builds the plan on a blank map with the
//! systems a new game turns on, newcomers held back until it is all built,
//! then welcome. Commands refused while building are kept: the zoning of a
//! street may leave plots out (or a whole frontage, where nothing fits),
//! which is not a failure; anything else refused is.
//!
//! **The land** (Section 73, `GEN_VERSION` 2): once the brook is laid
//! out, the land around everything planned is shaped (`ShapeLand`), rising
//! 18 to 32 m from the brook's valley (from the seed), before anything is
//! built on it.
//!
//! Limits: nothing reads the land's height yet (ways, houses and people
//! stand as on flat ground); one brook; two settlements; the shops have no
//! carrier's yard, so nothing is delivered to them yet.

use crate::construction::{road_points, street_pose};
use crate::eras::EraMode;
use crate::geo::EdgeKind;
use crate::world::{Command, World};
use crate::zoning::ZoneKind;
use ec_sim_core::ids::*;
use ec_sim_core::PosMm;

/// Bumped when the same seed would make a different region (2: the land
/// has height, Section 73).
pub const GEN_VERSION: u32 = 2;
/// The land rises this high from the brook's valley (m), from the seed.
pub const RELIEF_M: (i64, i64) = (18, 32);
/// The shaped land reaches this far beyond everything planned (m).
pub const LAND_MARGIN_M: i64 = 250;
/// Plans drawn for a seed before giving up.
pub const MAX_ATTEMPTS: u32 = 12;
/// Streets keep at least this far from the brook's line (m).
pub const BROOK_CLEAR_M: i64 = 100;
/// The lane's bridge reaches this far either side of the brook (m).
pub const BRIDGE_HALF_M: i64 = 45;
/// The railway's viaduct reaches this far either side of the brook (m).
pub const VIADUCT_HALF_M: i64 = 70;
/// Where the regional road ends (m).
const ROAD_END: (i64, i64) = (300, 0);

pub type Pt = (i64, i64);

fn mm(p: Pt) -> PosMm {
    PosMm::new(p.0 * 1000, p.1 * 1000, 0)
}

/// splitmix64, from the seed and the attempt.
struct Rng(u64);

impl Rng {
    fn new(seed: u64, attempt: u32) -> Rng {
        Rng(seed ^ 0xEC52_5EED_0000_0000 ^ ((attempt as u64) << 40))
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A whole number in `lo..=hi`.
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        lo + (self.next() % (hi - lo + 1) as u64) as i64
    }

    fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[(self.next() % xs.len() as u64) as usize]
    }

    fn coin(&mut self) -> bool {
        self.next() & 1 == 1
    }
}

/// Turns from -30 to 30 degrees in 5 degree steps: (cos, sin) x 1000.
const TURNS: [(i64, i64); 13] = [
    (866, -500),
    (906, -423),
    (940, -342),
    (966, -259),
    (985, -174),
    (996, -87),
    (1000, 0),
    (996, 87),
    (985, 174),
    (966, 259),
    (940, 342),
    (906, 423),
    (866, 500),
];

/// A turn of up to `most` degrees (a multiple of 5), either way.
fn turn(r: &mut Rng, most: i64) -> (i64, i64) {
    let k = most / 5;
    TURNS[(6 + r.range(-k, k)) as usize]
}

/// `v` turned by `t` (cos, sin x 1000).
fn rotate(v: Pt, t: (i64, i64)) -> Pt {
    (
        (v.0 * t.0 - v.1 * t.1) / 1000,
        (v.0 * t.1 + v.1 * t.0) / 1000,
    )
}

/// `p` moved `len` m along direction `d` (length 1000).
fn along(p: Pt, d: Pt, len: i64) -> Pt {
    (p.0 + d.0 * len / 1000, p.1 + d.1 * len / 1000)
}

/// A quarter turn to the left.
fn left(d: Pt) -> Pt {
    (-d.1, d.0)
}

/// One road: straight or bent towards `bend`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Street {
    pub a: Pt,
    pub b: Pt,
    pub bend: Option<Pt>,
    pub name: String,
}

impl Street {
    /// Its line, as the road will be built.
    pub fn points(&self) -> Vec<PosMm> {
        road_points(mm(self.a), mm(self.b), self.bend.map(mm), false)
    }

    /// The point of its line `num/den` of the way along (a point the
    /// road will pass through exactly).
    pub fn at(&self, num: usize, den: usize) -> PosMm {
        let pts = self.points();
        pts[(pts.len() - 1) * num / den]
    }
}

/// A curving street from `a`, `len` m along `d`, bent up to `bow` m.
fn curving(r: &mut Rng, a: Pt, d: Pt, len: i64, bow: i64) -> Street {
    let b = along(a, d, len);
    let mid = ((a.0 + b.0) / 2, (a.1 + b.1) / 2);
    let off = r.range(-bow, bow);
    let bend = (off.abs() >= 8).then(|| along(mid, left(d), off));
    Street {
        a,
        b,
        bend,
        name: String::new(),
    }
}

/// One settlement's plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settlement {
    pub name: String,
    /// Its main street, in two sections end to end (from the end nearer
    /// the regional road).
    pub main: [Street; 2],
    pub lanes: Vec<Street>,
    /// The road from the main street down to the station: one section,
    /// or two where it is longer than a road section may be.
    pub station_road: Vec<Street>,
    pub main_kind: ZoneKind,
    pub lane_kind: ZoneKind,
}

impl Settlement {
    pub fn streets(&self) -> Vec<&Street> {
        let mut v: Vec<&Street> = self.main.iter().collect();
        v.extend(self.lanes.iter());
        v.extend(self.station_road.iter());
        v
    }

    /// The middle of its main street (its centre as a village).
    pub fn centre(&self) -> PosMm {
        self.main[0].at(1, 1)
    }

    /// Where its main street ends, away from the regional road.
    pub fn far_end(&self) -> Pt {
        self.main[1].b
    }

    pub fn near_end(&self) -> Pt {
        self.main[0].a
    }

    /// Its station's front, at the foot of the station road.
    pub fn station_front(&self) -> Pt {
        let foot = self.station_foot();
        (foot.0, foot.1 - 5)
    }

    /// The foot of the station road.
    pub fn station_foot(&self) -> Pt {
        self.station_road
            .last()
            .map(|s| s.b)
            .unwrap_or(self.main[0].b)
    }
}

/// The whole region's plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub seed: u64,
    /// The attempt that passed (1 = the first plan drawn).
    pub attempt: u32,
    pub brook_name: String,
    pub brook: Vec<Pt>,
    pub brook_width_mm: u32,
    pub catchment_ha: u32,
    /// The first settlement (east, on the regional road) and the second.
    pub east: Settlement,
    pub west: Settlement,
    /// The lane between them: sections in order, raised over the brook.
    pub link: Vec<(Pt, Pt, bool)>,
    pub link_name: String,
    /// The railway's line (y, m) and where it crosses the brook (x).
    pub line_y: i64,
    pub viaduct_x: i64,
    /// The farmyard's spot beside the lane.
    pub farm_near: Pt,
    /// How high the land rises from the brook's valley (m, Section 73).
    pub relief_m: u32,
}

const FIRST: [&str; 24] = [
    "Ash", "Thorn", "Hazel", "Brack", "Lark", "Stan", "Fern", "Cold", "Wick", "Bram", "Holm",
    "Elm", "Kings", "Sedge", "Whit", "Mere", "Alder", "Sharn", "Wold", "Bly", "Ludd", "Rush",
    "Har", "Ned",
];
const SECOND: [&str; 16] = [
    "ley", "ford", "ton", "bury", "combe", "stead", "worth", "ham", "hurst", "well", "by", "den",
    "field", "cote", "wick", "mere",
];
const MAINS: [&str; 6] = [
    "High Street",
    "Main Street",
    "The Street",
    "Market Street",
    "Fore Street",
    "Town Street",
];
const MAINS_ON: [&str; 6] = [
    "West End",
    "Church Street",
    "Bridge Street",
    "Long Street",
    "Sheep Street",
    "Broad Street",
];
const LANES: [&str; 14] = [
    "Church Lane",
    "Mill Lane",
    "Back Lane",
    "Chapel Row",
    "Well Lane",
    "Pound Lane",
    "School Lane",
    "Orchard Way",
    "Hollow Lane",
    "Green Lane",
    "Pump Lane",
    "Stony Lane",
    "Kiln Lane",
    "Vicarage Lane",
];
const BROOKS: [&str; 8] = [
    "Hazel Brook",
    "Ladle Brook",
    "Withy Brook",
    "Sallow Brook",
    "Linnet Brook",
    "Calder Brook",
    "Ousel Brook",
    "Rye Brook",
];

/// A name not already used.
fn fresh(r: &mut Rng, list: &[&str], used: &mut Vec<String>) -> String {
    for _ in 0..64 {
        let n = r.pick(list).to_string();
        if !used.contains(&n) {
            used.push(n.clone());
            return n;
        }
    }
    let n = format!("{} {}", r.pick(list), used.len());
    used.push(n.clone());
    n
}

fn place_name(r: &mut Rng, used: &mut Vec<String>) -> String {
    loop {
        let (a, b) = (r.pick(&FIRST), r.pick(&SECOND));
        let n = format!("{a}{b}");
        if !a.eq_ignore_ascii_case(b) && !used.contains(&n) {
            used.push(n.clone());
            return n;
        }
    }
}

/// A settlement whose main street starts at `start` heading along `d`.
fn settlement(r: &mut Rng, start: Pt, d: Pt, names: &mut Vec<String>, east: bool) -> Settlement {
    let name = place_name(r, names);
    let len0 = r.range(130, 190);
    let s0 = curving(r, start, d, len0, 30);
    let d1 = rotate(d, turn(r, 15));
    let len1 = r.range(120, 180);
    let s1 = curving(r, s0.b, d1, len1, 30);
    let main = [
        Street {
            name: fresh(r, &MAINS, names),
            ..s0
        },
        Street {
            name: fresh(r, &MAINS_ON, names),
            ..s1
        },
    ];
    // Lanes: one off each section, on either side; sometimes a third.
    let mut lanes = Vec::new();
    let n = if r.range(0, 2) == 0 { 3 } else { 2 };
    for k in 0..n {
        let sec = &main[k % 2];
        let pts = sec.points();
        let at = pts[(pts.len() - 1) * [1, 2, 3][k] / 4];
        let from = (at.x / 1000, at.y / 1000);
        let dir = (sec.b.0 - sec.a.0, sec.b.1 - sec.a.1);
        let l = ec_sim_core::isqrt((dir.0 * dir.0 + dir.1 * dir.1) as u128) as i64;
        let unit = (dir.0 * 1000 / l.max(1), dir.1 * 1000 / l.max(1));
        let side = if k == 2 { r.coin() } else { k == 0 };
        let out = if side {
            left(unit)
        } else {
            (-left(unit).0, -left(unit).1)
        };
        let ld = rotate(out, turn(r, 20));
        let len = r.range(110, 170);
        let mut lane = curving(r, from, ld, len, 22);
        lane.name = fresh(r, &LANES, names);
        lanes.push(lane);
    }
    // The station road: from the main street's middle, south.
    let mid = main[0].b;
    let station_road = vec![Street {
        a: mid,
        b: mid,
        bend: None,
        name: if east {
            "Station Road".into()
        } else {
            "Station Lane".into()
        },
    }];
    let kinds_main = [ZoneKind::Terrace, ZoneKind::Georgian, ZoneKind::Terrace];
    let kinds_lane = [ZoneKind::Semi, ZoneKind::Detached, ZoneKind::Terrace];
    Settlement {
        name,
        main,
        lanes,
        station_road,
        main_kind: *r.pick(&kinds_main),
        lane_kind: *r.pick(&kinds_lane),
    }
}

/// Distance from `p` to the polyline `line` (m, rounded down).
fn dist_to_line(p: Pt, line: &[Pt]) -> i64 {
    let mut best = i64::MAX;
    for w in line.windows(2) {
        let (a, b) = (mm(w[0]), mm(w[1]));
        let (q, _, _) = crate::geo::closest_on_segment(mm(p), a, b);
        best = best.min(q.dist_mm(mm(p)) / 1000);
    }
    best
}

/// The brook's x where it crosses `y`.
fn brook_x(line: &[Pt], y: i64) -> i64 {
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        if (a.1 >= y && y >= b.1) || (b.1 >= y && y >= a.1) {
            let dy = b.1 - a.1;
            if dy == 0 {
                return a.0;
            }
            return a.0 + (b.0 - a.0) * (y - a.1) / dy;
        }
    }
    line[0].0
}

fn pt(p: PosMm) -> Pt {
    (p.x / 1000, p.y / 1000)
}

/// Lanes keep this far apart beyond their first 40 m (m).
pub const LANE_GAP_M: i64 = 55;

/// The least distance between two lanes, leaving out each one's first
/// 40 m (m).
fn lanes_gap(a: &Street, b: &Street) -> i64 {
    let far = |s: &Street| -> Vec<Pt> {
        let start = mm(s.a);
        s.points()
            .into_iter()
            .filter(|q| q.dist_mm(start) >= 40_000)
            .map(pt)
            .collect()
    };
    let (fa, fb) = (far(a), far(b));
    let line = |s: &Street| s.points().into_iter().map(pt).collect::<Vec<_>>();
    let (la, lb) = (line(a), line(b));
    fa.iter()
        .map(|q| dist_to_line(*q, &lb))
        .chain(fb.iter().map(|q| dist_to_line(*q, &la)))
        .min()
        .unwrap_or(i64::MAX)
}

/// Does a lane meet its main street anywhere but where it leaves it (a
/// straight lane as much as a curved one)?
pub fn lane_crosses_main(lane: &Street, main: &[Street; 2]) -> bool {
    let lp = lane.points();
    main.iter().any(|m| {
        crossings(&lp, &m.points())
            .iter()
            .any(|x| x.dist_mm(mm(lane.a)) > 3_000)
    })
}

/// Every point where two polylines meet.
fn crossings(p: &[PosMm], q: &[PosMm]) -> Vec<PosMm> {
    let mut v = Vec::new();
    for a in p.windows(2) {
        for b in q.windows(2) {
            if let Some(x) = crate::rail::pieces_meet(a[0], a[1], b[0], b[1]) {
                v.push(x);
            }
        }
    }
    v
}

/// Do two polylines cross (other than where they share a point)?
fn lines_cross(p: &[PosMm], q: &[PosMm]) -> bool {
    for a in p.windows(2) {
        for b in q.windows(2) {
            if a.iter().any(|x| b.contains(x)) {
                continue;
            }
            if crate::rail::pieces_meet(a[0], a[1], b[0], b[1]).is_some() {
                return true;
            }
        }
    }
    false
}

/// Draw one plan, before its checks.
pub fn draw_unchecked(seed: u64, attempt: u32) -> Plan {
    let mut r = Rng::new(seed, attempt);
    let mut names: Vec<String> = Vec::new();
    // The first settlement, west from the regional road's end.
    let t = turn(&mut r, 25);
    let west_dir = (-t.0, t.1);
    let mut east = settlement(&mut r, ROAD_END, west_dir, &mut names, true);
    let e_end = east.far_end();
    // The brook, 150 to 280 m beyond its main street's end.
    let bx0 = e_end.0 - r.range(170, 280);
    let mut brook = Vec::new();
    let mut off = 0i64;
    for k in 0..=8 {
        let y = 800 - k * 200;
        brook.push((bx0 + off, y));
        off = (off + r.range(-20, 20)).clamp(-35, 35);
    }
    let brook_name = fresh(&mut r, &BROOKS, &mut names);
    // The second settlement, 300 to 600 m beyond the brook.
    let gap = r.range(300, 600);
    let w_start = (brook_x(&brook, e_end.1) - gap, e_end.1 + r.range(-60, 60));
    let t2 = turn(&mut r, 30);
    let mut west = settlement(&mut r, w_start, (-t2.0, t2.1), &mut names, false);
    // The railway, below everything.
    let lowest = east
        .streets()
        .iter()
        .chain(west.streets().iter())
        .flat_map(|s| s.points())
        .map(|p| p.y / 1000)
        .min()
        .unwrap_or(0);
    let line_y = lowest - 120 - r.range(0, 40);
    for s in [&mut east, &mut west] {
        let a = s.station_road[0].a;
        let foot = (a.0, line_y + 15);
        if a.1 - foot.1 > 280 {
            // Two sections: the lower one named on its own.
            let mid = (a.0, (a.1 + foot.1) / 2);
            s.station_road[0].b = mid;
            s.station_road.push(Street {
                a: mid,
                b: foot,
                bend: None,
                name: if s.station_road[0].name == "Station Road" {
                    "Station Approach".into()
                } else {
                    "Railway Lane".into()
                },
            });
        } else {
            s.station_road[0].b = foot;
        }
    }
    let viaduct_x = brook_x(&brook, line_y);
    // The lane between: from the first settlement's far end to the
    // second's near end, over the brook at the height between.
    let w_near = west.near_end();
    let cross_y = (e_end.1 + w_near.1) / 2 + r.range(-25, 25);
    let bx = brook_x(&brook, cross_y);
    let (ea, eb) = ((bx + BRIDGE_HALF_M, cross_y), (bx - BRIDGE_HALF_M, cross_y));
    let mut link = Vec::new();
    for (p, q, raised) in [(e_end, ea, false), (ea, eb, true), (eb, w_near, false)] {
        if raised {
            link.push((p, q, true));
            continue;
        }
        // Sections of at most 180 m, kinked a little where they meet.
        let dx = q.0 - p.0;
        let n = (dx.abs().max((q.1 - p.1).abs()) + 179) / 180;
        let mut last = p;
        for i in 1..=n {
            let mut next = (p.0 + dx * i / n, p.1 + (q.1 - p.1) * i / n);
            if i < n {
                next.1 += r.range(-12, 12);
            }
            link.push((last, next, false));
            last = next;
        }
    }
    let link_name = format!("{} Road", west.name);
    names.push(link_name.clone());
    // The farmyard: beside the lane, between the first settlement and the
    // brook, on the north side.
    let (fa, fb, _) = link[0];
    let flen = ec_sim_core::isqrt(((fb.0 - fa.0).pow(2) + (fb.1 - fa.1).pow(2)) as u128) as i64;
    let f = (
        fa.0 + (fb.0 - fa.0) * 40 / flen.max(1),
        fa.1 + (fb.1 - fa.1) * 40 / flen.max(1),
    );
    let farm_near = (f.0, f.1 + 14);
    Plan {
        seed,
        attempt,
        brook_name,
        brook,
        brook_width_mm: r.range(25, 40) as u32 * 100,
        catchment_ha: r.range(6, 20) as u32 * 100,
        east,
        west,
        link,
        link_name,
        line_y,
        viaduct_x,
        farm_near,
        relief_m: r.range(RELIEF_M.0, RELIEF_M.1) as u32,
    }
}

/// The railway's line in plan: south from the main line's junction, then
/// west past both stations.
pub fn rail_line(p: &Plan) -> Vec<PosMm> {
    let g = rail_junction();
    let mut v = vec![mm(g)];
    if (p.line_y - g.1).abs() >= 20 {
        v.push(mm((g.0, p.line_y)));
    }
    v.push(mm((p.west.station_front().0 - 120, p.line_y)));
    v
}

/// The rectangle of land to shape (low and high corners, on the 10 m
/// grid): everything planned, the regional road and the rail junction,
/// with `LAND_MARGIN_M` to spare.
pub fn land_box(p: &Plan) -> (PosMm, PosMm) {
    let mut pts: Vec<Pt> = p.brook.clone();
    for s in p.east.streets().into_iter().chain(p.west.streets()) {
        pts.extend(s.points().iter().map(|q| (q.x / 1000, q.y / 1000)));
    }
    for (a, b, _) in &p.link {
        pts.push(*a);
        pts.push(*b);
    }
    pts.extend(rail_line(p).iter().map(|q| (q.x / 1000, q.y / 1000)));
    let (flo, fhi) = farm_land(p);
    pts.extend([flo, fhi, RAIL_JUNCTION]);
    pts.push((crate::blank::MAP_HALF_X / 1000, 0));
    let cell = crate::terrain::CELL_MM / 1000;
    let lo = |v: i64| (v - LAND_MARGIN_M).div_euclid(cell) * cell;
    let hi = |v: i64| (v + LAND_MARGIN_M + cell - 1).div_euclid(cell) * cell;
    let x0 = pts.iter().map(|q| q.0).min().unwrap_or(0);
    let x1 = pts.iter().map(|q| q.0).max().unwrap_or(0);
    let y0 = pts.iter().map(|q| q.1).min().unwrap_or(0);
    let y1 = pts.iter().map(|q| q.1).max().unwrap_or(0);
    (mm((lo(x0), lo(y0))), mm((hi(x1), hi(y1))))
}

/// Where the branch leaves the main line: a blank map's rail gateway
/// (checked against the built world in the tests).
pub const RAIL_JUNCTION: Pt = (400, -230);

fn rail_junction() -> Pt {
    RAIL_JUNCTION
}

/// The farm's land: the farmyard and its field west of it, as a box
/// (low corner, high corner).
pub fn farm_land(p: &Plan) -> (Pt, Pt) {
    let (lo, hi) = field_box(p);
    (lo, (p.farm_near.0 + 15, hi.1))
}

/// The field: from 10 m west of the farmyard towards the brook (up to
/// 90 m, keeping 12 m off the water), 6 m north of the lane, 70 m deep.
fn field_box(p: &Plan) -> (Pt, Pt) {
    let x1 = p.farm_near.0 - 15 - 10;
    let y0 = link_y_max(p, x1 - 90, x1) + 6;
    let y1 = y0 + 70;
    // Its west side moved in, 2 m at a time, until the brook is clear of
    // it by `FIELD_WATER_M` beyond the bank.
    let need = FIELD_WATER_M + p.brook_width_mm as i64 / 2000;
    let mut x0 = x1 - 90;
    while x0 < x1 && field_water_gap(p, x0, y0, y1) < need {
        x0 += 2;
    }
    ((x0, y0), (x1, y1))
}

/// The field keeps this far from the brook's bank (m).
pub const FIELD_WATER_M: i64 = 12;

/// How far the brook's line keeps from a field whose west side is at
/// `x0`, from `y0` to `y1` (the brook runs west of the farm), in metres:
/// negative where the brook comes east of that side.
pub fn field_water_gap(p: &Plan, x0: i64, y0: i64, y1: i64) -> i64 {
    let corners = [(x0, y0), (x0, y1)]
        .into_iter()
        .map(|c| dist_to_line(c, &p.brook));
    let bends = p
        .brook
        .iter()
        .filter(|b| b.1 >= y0 && b.1 <= y1)
        .map(|b| x0 - b.0);
    let across = [y0, y1].into_iter().map(|y| x0 - brook_x(&p.brook, y));
    corners.chain(bends).chain(across).min().unwrap_or(i64::MAX)
}

/// The lane's highest y between `x0` and `x1` (m).
fn link_y_max(p: &Plan, x0: i64, x1: i64) -> i64 {
    let mut best = i64::MIN;
    for (a, b, _) in &p.link {
        for x in [x0, x1, a.0, b.0] {
            let (lo, hi) = (a.0.min(b.0), a.0.max(b.0));
            if x < x0 || x > x1 || x < lo || x > hi || hi == lo {
                continue;
            }
            let y = a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0);
            best = best.max(y);
        }
    }
    if best == i64::MIN {
        p.link[0].0 .1
    } else {
        best
    }
}

/// Draw one plan; `None` if it fails its checks.
fn draw(seed: u64, attempt: u32) -> Option<Plan> {
    let p = draw_unchecked(seed, attempt);
    plan_check(&p).is_ok().then_some(p)
}

/// The checks a plan must pass before it is built: `Err` names the first
/// it fails.
pub fn plan_check(p: &Plan) -> Result<(), &'static str> {
    let streets: Vec<&Street> = p
        .east
        .streets()
        .into_iter()
        .chain(p.west.streets())
        .collect();
    // Clear of the brook's valley.
    for s in &streets {
        if s.points()
            .iter()
            .any(|q| dist_to_line(pt(*q), &p.brook) < BROOK_CLEAR_M)
        {
            return Err("a street in the brook's valley");
        }
    }
    // Each settlement on its own side.
    let bx = |y: i64| brook_x(&p.brook, y);
    let east_ok = p
        .east
        .streets()
        .iter()
        .flat_map(|s| s.points())
        .all(|q| q.x / 1000 > bx(q.y / 1000));
    let west_ok = p
        .west
        .streets()
        .iter()
        .flat_map(|s| s.points())
        .all(|q| q.x / 1000 < bx(q.y / 1000));
    if !east_ok || !west_ok {
        return Err("a settlement across the brook");
    }
    // Lanes and station roads cross nothing but the street they leave.
    for set in [&p.east, &p.west] {
        let mut own: Vec<&Street> = set.lanes.iter().collect();
        own.extend(set.station_road.iter());
        // Those that leave the main street: the lanes and the station
        // road's first section.
        let leaving = set.lanes.len() + 1;
        for (i, a) in own.iter().enumerate() {
            for b in own.iter().skip(i + 1) {
                if lines_cross(&a.points(), &b.points()) {
                    return Err("two lanes cross");
                }
            }
            // Its start within a metre or two of a point of the main
            // street, where the road joins it.
            if i < leaving
                && !set
                    .main
                    .iter()
                    .any(|m| m.points().iter().any(|q| q.dist_mm(mm(a.a)) < 2_000))
            {
                return Err("a lane does not leave the main street");
            }
            if lane_crosses_main(a, &set.main) {
                return Err("a lane crosses the main street");
            }
        }
    }
    // Lanes far enough apart for houses back to back between them, away
    // from where they leave the main street.
    for set in [&p.east, &p.west] {
        for (i, a) in set.lanes.iter().enumerate() {
            for b in set.lanes.iter().skip(i + 1) {
                if lanes_gap(a, b) < LANE_GAP_M {
                    return Err("two lanes too close");
                }
            }
        }
    }
    // The lane between them and the railway cross no street.
    let link: Vec<PosMm> = std::iter::once(p.link[0].0)
        .chain(p.link.iter().map(|s| s.1))
        .map(mm)
        .collect();
    let rail = rail_line(p);
    for s in &streets {
        let sp = s.points();
        if lines_cross(&link, &sp) {
            return Err("the lane between crosses a street");
        }
        if !p.east.station_road.contains(s)
            && !p.west.station_road.contains(s)
            && lines_cross(&rail, &sp)
        {
            return Err("the railway crosses a street");
        }
    }
    // The farm and its field clear of every street but the lane, and the
    // field wide enough.
    let (lo, hi) = farm_land(p);
    if hi.0 - lo.0 < 30 + 12 + 40 {
        return Err("no room for the farm's field");
    }
    let inside = |q: PosMm| {
        let (x, y) = (q.x / 1000, q.y / 1000);
        x >= lo.0 - 8 && x <= hi.0 + 8 && y >= lo.1 - 8 && y <= hi.1 + 8
    };
    let edges = [
        (lo.0, lo.1),
        (hi.0, lo.1),
        (hi.0, hi.1),
        (lo.0, hi.1),
        (lo.0, lo.1),
    ]
    .map(mm);
    for s in &streets {
        let sp = s.points();
        if sp.iter().any(|q| inside(*q)) || lines_cross(&edges, &sp) {
            return Err("a street on the farm");
        }
    }
    // (The field keeps clear of the brook by how it is drawn, and the
    // settlements' centres and stations are at least 400 m apart because
    // every street keeps 100 m from the brook on its own side: the tests
    // check both over many seeds.)
    // The station roads long enough, and no station on the viaduct.
    for set in [&p.east, &p.west] {
        if set.station_road[0].a.1 - set.station_foot().1 < 40 {
            return Err("a station road too short");
        }
    }
    if p.west.station_front().0 >= p.viaduct_x - VIADUCT_HALF_M - 30
        || p.east.station_front().0 <= p.viaduct_x + VIADUCT_HALF_M + 30
    {
        return Err("a station on the viaduct");
    }
    Ok(())
}

/// The region a seed makes: the first plan drawn from it that passes its
/// checks.
pub fn plan(seed: u64) -> Option<Plan> {
    (1..=MAX_ATTEMPTS).find_map(|a| draw(seed, a))
}

/// A region built from its plan.
pub struct Generated {
    pub w: World,
    pub plan: Plan,
    /// Commands refused that should not have been.
    pub refused: Vec<String>,
    /// Frontages that fitted no plot (not a failure).
    pub frontages_skipped: Vec<String>,
    pub commands: usize,
    /// The journal's length when it was finished (edits come after).
    pub built_journal: usize,
    pub east_v: VillageId,
    pub west_v: VillageId,
    pub stations: Vec<PlaceId>,
}

struct Builder {
    w: World,
    refused: Vec<String>,
    skipped: Vec<String>,
    n: usize,
}

impl Builder {
    fn go(&mut self, c: Command) -> Option<String> {
        self.n += 1;
        let label = crate::world::command_label(&c);
        match self.w.submit(c) {
            Ok(s) => Some(s),
            Err(e) => {
                self.refused.push(format!("{label}: {e}"));
                None
            }
        }
    }

    fn street(&mut self, s: &Street) -> Option<RoadId> {
        self.go(Command::BuildRoad {
            a: mm(s.a),
            b: mm(s.b),
            kind: EdgeKind::Street,
            bend: s.bend.map(mm),
            raised: false,
        })?;
        let road = self.w.roads.last()?.id;
        self.go(Command::NameStreet {
            road,
            name: s.name.clone(),
        });
        Some(road)
    }

    /// A building facing the nearest street from `near`, `setback` from
    /// its middle; tries a few spots along it.
    fn beside(&mut self, def: &str, tries: &[PosMm], setback: i64) -> Option<BuildingId> {
        let mut why = String::new();
        for near in tries {
            let Some(pose) = street_pose(&self.w.graph, *near, setback, 30_000) else {
                continue;
            };
            let n = self.w.buildings.len();
            let c = Command::PlaceBuildingAt {
                def: def.into(),
                front: pose.front,
                face_x: pose.face.0,
                face_y: pose.face.1,
            };
            match self.w.submit(c) {
                Ok(_) => {
                    self.n += 1;
                    return Some(BuildingId(n as u32));
                }
                Err(e) => why = e,
            }
        }
        self.refused.push(format!("{def}: no spot fitted ({why})"));
        None
    }

    /// Spots beside a street: points along it, offset to one side.
    fn spots(s: &Street, side: i64) -> Vec<PosMm> {
        let pts = s.points();
        (1..8)
            .map(|k| {
                let i = (pts.len() - 1) * k / 8;
                let (p, q) = (pts[i.saturating_sub(1)], pts[(i + 1).min(pts.len() - 1)]);
                let (dx, dy) = (q.x - p.x, q.y - p.y);
                let l =
                    ec_sim_core::isqrt((dx as i128 * dx as i128 + dy as i128 * dy as i128) as u128)
                        as i64;
                let l = l.max(1);
                PosMm::new(
                    pts[i].x - dy * 14_000 / l * side,
                    pts[i].y + dx * 14_000 / l * side,
                    0,
                )
            })
            .collect()
    }

    /// Spots on one side of one section of the main street first, then
    /// the other side, then the other section.
    fn around(s: &Settlement, sec: usize, side: i64) -> Vec<PosMm> {
        let mut v = Builder::spots(&s.main[sec], side);
        v.extend(Builder::spots(&s.main[sec], -side));
        v.extend(Builder::spots(&s.main[1 - sec], side));
        v.extend(Builder::spots(&s.main[1 - sec], -side));
        v
    }

    fn zone(&mut self, s: &Street, kind: ZoneKind) {
        let pts = s.points();
        let n = pts.len() - 1;
        let (a, b) = (pts[n / 12], pts[n - n / 12]);
        for left in [true, false] {
            let c = Command::ZoneFrontage { a, b, left, kind };
            self.n += 1;
            if let Err(e) = self.w.submit(c) {
                self.skipped.push(format!(
                    "{} ({}): {e}",
                    s.name,
                    if left { "left" } else { "right" }
                ));
            }
        }
    }
}

/// Build the region a seed makes. `None` if no plan passed its checks.
pub fn generate(seed: u64) -> Option<Generated> {
    let plan = plan(seed)?;
    Some(build(plan))
}

/// The same, with the village's first year and era rules chosen (as
/// `--year` and `--relaxed` choose them for a new game).
pub fn generate_in(seed: u64, start_year: u32, mode: EraMode) -> Option<Generated> {
    let plan = plan(seed)?;
    Some(build_in(plan, start_year, mode))
}

/// Build a plan on a blank map.
pub fn build(plan: Plan) -> Generated {
    build_in(plan, crate::eras::BASE_YEAR, EraMode::Historical)
}

/// Build a plan on a blank map, the calendar starting in `start_year`
/// under `mode`.
pub fn build_in(plan: Plan, start_year: u32, mode: EraMode) -> Generated {
    build_with(plan, start_year, mode, true)
}

/// The same region on flat land: its `ShapeLand` asks for no hills and is
/// refused, so the journal keeps its length (for showing that the land's
/// height changes nothing else yet, Section 73).
pub fn build_flat(plan: Plan) -> Generated {
    build_with(plan, crate::eras::BASE_YEAR, EraMode::Historical, false)
}

fn build_with(plan: Plan, start_year: u32, mode: EraMode, shape: bool) -> Generated {
    let mut b = Builder {
        w: World::blank(plan.seed),
        refused: Vec::new(),
        skipped: Vec::new(),
        n: 0,
    };
    for c in crate::scale::new_game_systems() {
        let c = match c {
            Command::SetCalendar { .. } => Command::SetCalendar { start_year, mode },
            c => c,
        };
        b.go(c);
    }
    b.go(Command::SetSettlement {
        enabled: false,
        max_households: 0,
    });
    // The brook first: nothing is put in its way.
    b.go(Command::AddBrook {
        name: plan.brook_name.clone(),
        points: plan.brook.iter().map(|p| mm(*p)).collect(),
        width_mm: plan.brook_width_mm,
        bank_mm: 700,
        meadow_mm: 20_000,
        catchment_ha: plan.catchment_ha,
        fall_mm_per_km: 2_000,
    });
    // Then the land around it, before anything stands on it (Section 73).
    let (from, to) = land_box(&plan);
    let shaped = b.go(Command::ShapeLand {
        from,
        to,
        relief_m: if shape { plan.relief_m } else { 0 },
    });
    if !shape && shaped.is_none() {
        b.refused.pop();
    }
    b.go(Command::SetFloodHarm { on: true });
    // The first settlement's streets and what stands at its heart.
    for s in plan.east.streets() {
        b.street(s);
    }
    let e = &plan.east;
    b.beside("ec.school", &Builder::around(e, 0, 1), 8_000);
    b.beside("ec.shop_with_flat", &Builder::around(e, 0, -1), 6_000);
    b.beside("ec.pub", &Builder::around(e, 1, 1), 6_000);
    b.beside("ec.church", &Builder::around(e, 1, -1), 9_000);
    // The second settlement, founded with its own council.
    b.go(Command::FoundVillage {
        name: plan.west.name.clone(),
        centre: plan.west.centre(),
        own_council: true,
    });
    let west_v = VillageId(b.w.region.villages.len().saturating_sub(1) as u32);
    b.go(Command::RenameVillage {
        village: crate::region::FIRST,
        name: plan.east.name.clone(),
    });
    for s in plan.west.streets() {
        b.street(s);
    }
    let wst = &plan.west;
    b.beside("ec.shop_with_flat", &Builder::around(wst, 0, 1), 6_000);
    b.beside("ec.pub", &Builder::around(wst, 1, -1), 6_000);
    b.beside("ec.church", &Builder::around(wst, 1, 1), 9_000);
    // The lane between them, over the brook on a bridge.
    let mut first_link = None;
    for (p, q, raised) in &plan.link {
        let before = b.w.roads.len();
        b.go(Command::BuildRoad {
            a: mm(*p),
            b: mm(*q),
            kind: EdgeKind::Street,
            bend: None,
            raised: *raised,
        });
        if first_link.is_none() && b.w.roads.len() > before {
            first_link = b.w.roads.last().map(|r| r.id);
        }
    }
    if let Some(road) = first_link {
        b.go(Command::NameStreet {
            road,
            name: plan.link_name.clone(),
        });
    }
    // The farm on the lane, its field behind.
    if let Some(yard) = b.beside("ec.farmyard", &[mm(plan.farm_near)], 8_000) {
        let farm =
            b.w.places
                .iter()
                .find(|p| p.building == yard && p.kind == crate::model::PlaceKind::Farm)
                .map(|p| p.id);
        if let Some(farm) = farm {
            let ((x0, y0), (x1, y1)) = field_box(&plan);
            let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
            b.go(Command::AddField {
                name: "Long Field".into(),
                corners: corners.iter().map(|c| mm(*c)).collect(),
                farm,
            });
        }
    }
    // The railway: a station at the foot of each station road, the line
    // from the main line west past both, over the brook on a viaduct.
    let mut stations = Vec::new();
    for s in [&plan.east, &plan.west] {
        let before = b.w.places.len();
        b.go(Command::PlaceBuilding {
            def: "ec.station".into(),
            front: mm(s.station_front()),
            rot: 2,
        });
        stations.extend(
            b.w.places[before..]
                .iter()
                .filter(|p| p.kind == crate::model::PlaceKind::Station)
                .map(|p| p.id),
        );
    }
    match b.w.rail_gateway() {
        Some(g) => {
            let (gx, gy) = (g.x / 1000, g.y / 1000);
            let y = plan.line_y;
            let mut legs: Vec<(Pt, bool)> = Vec::new();
            if (y - gy).abs() >= 20 {
                legs.push(((gx, y), false));
            }
            let east_of = plan.viaduct_x + VIADUCT_HALF_M;
            let mut x = gx;
            while x - east_of > 900 {
                x -= 900;
                legs.push(((x, y), false));
            }
            legs.push(((east_of, y), false));
            legs.push(((plan.viaduct_x - VIADUCT_HALF_M, y), true));
            legs.push(((plan.west.station_front().0 - 120, y), false));
            for (to, raised) in legs {
                b.go(Command::BuildRailway {
                    to: mm(to),
                    bend: None,
                    raised,
                });
            }
        }
        None => b.refused.push("railway: no main line".into()),
    }
    // Houses along every street but the station roads.
    for s in [&plan.east, &plan.west] {
        for m in &s.main {
            b.zone(m, s.main_kind);
        }
        for l in &s.lanes {
            b.zone(l, s.lane_kind);
        }
    }
    for z in 0..b.w.zoning.zones.len() {
        b.go(Command::DevelopZone { zone: z as u32 });
    }
    // The rest of what a new game turns on (as `ec_game` does): wild
    // animals where the ground built has room for them, and help with
    // housing costs.
    b.go(Command::SetWildlife { on: true });
    b.go(Command::SetHousingSupport { on: true });
    b.go(Command::SetSettlement {
        enabled: true,
        max_households: u32::MAX,
    });
    let built_journal = b.w.journal.len();
    Generated {
        built_journal,
        commands: b.n,
        refused: b.refused,
        frontages_skipped: b.skipped,
        east_v: crate::region::FIRST,
        west_v,
        stations,
        plan,
        w: b.w,
    }
}

/// A few lines about a plan, before anything is built (the preview).
pub fn preview(p: &Plan) -> Vec<String> {
    let (a, b) = (p.east.centre(), p.west.centre());
    vec![
        format!(
            "Seed {} (plan {} of {}): {} and {}, {:.1} km apart",
            p.seed,
            p.attempt,
            MAX_ATTEMPTS,
            p.east.name,
            p.west.name,
            a.dist_mm(b) as f64 / 1_000_000.0
        ),
        format!(
            "{}: {} and {}, {} lane(s); houses: {} on the main street, {} on the lanes",
            p.east.name,
            p.east.main[0].name,
            p.east.main[1].name,
            p.east.lanes.len(),
            crate::zoning::spec(p.east.main_kind).name,
            crate::zoning::spec(p.east.lane_kind).name
        ),
        format!(
            "{}: {} and {}, {} lane(s); houses: {} on the main street, {} on the lanes",
            p.west.name,
            p.west.main[0].name,
            p.west.main[1].name,
            p.west.lanes.len(),
            crate::zoning::spec(p.west.main_kind).name,
            crate::zoning::spec(p.west.lane_kind).name
        ),
        format!(
            "{} between them, crossed by {} on a bridge and by the railway on a viaduct",
            p.brook_name, p.link_name
        ),
    ]
}
