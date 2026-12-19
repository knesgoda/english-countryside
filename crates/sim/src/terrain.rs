//! Ground with height (SYS-01 terrain height and slope; ADR-0003 phase 1,
//! "terrain first"; Section 73).
//!
//! Until this section the world was flat: every way, house and field stood
//! at height 0, and the only ground with a shape was a brook's own valley,
//! worked out from the brook (`water.rs`: bed, banks, meadow, valley side,
//! then "the plain"). Water that runs downhill needs ground with height, so
//! the water plan (ADR-0003) put a heightfield first. This is the smallest
//! one that serves it:
//!
//! - **Land.** A grid of heights every 10 m over a rectangle of the map
//!   (`ShapeLand`, "land"), in millimetres above sea level. Between grid
//!   points the height is read off the four around it (bilinear), in whole
//!   numbers. Outside the rectangle the land carries on level from its
//!   edge.
//! - **The brook's valley is the brook's.** Inside a brook's valley the
//!   ground is exactly the valley `water.rs` has always assumed: the bed,
//!   falling downstream at the brook's own rate and reaching the sea-level
//!   datum at the last point of its line, then the banks, the meadow and
//!   the valley side. The valley carries on straight beyond both ends of
//!   the line (the brook comes from land upstream and flows on out of the
//!   map), to the edge of the shaped land. So switching the water model
//!   over to read the ground (the next water step) moves no flood level.
//!   Outside the valley the land never starts lower than the top of the
//!   valley side ("the plain"). With more than one brook every brook is
//!   asked, not just the nearest (a farther brook can have the wider
//!   valley): the land is the lowest any of them leaves, and where valleys
//!   meet the ground is the lowest valley's.
//! - **Seeded and the same everywhere.** The land rises from the valley
//!   top over about 600 m (540 to 780 m, varying along the valley so its
//!   sides have spurs and bays) to between 35% and all of its relief
//!   (smoothly), with rolling value noise in four sizes (800, 400, 200 and
//!   100 m) and a gentle 1 in 200 rise away from the brook beyond. Whole
//!   numbers only, from the world's seed: the same seed makes the same
//!   ground on every machine.
//! - **It drains.** Rain falling anywhere runs downhill to a brook or off
//!   the edge of the shaped land: hollows the noise leaves are filled
//!   (priority flood, Barnes, Lehman and Mulla 2014, with a 1 mm rise per
//!   step so every point has a way down). No pond is made by accident;
//!   ponds come with the water step.
//! - **Reshaping.** `ShapeGround` ("ground") raises, lowers, levels or
//!   smooths a circle 10 to 150 m across, fading smoothly to nothing at its
//!   rim. It is public works: priced by the cubic metre of earth moved
//!   (£20, the middle of 2026 UK machine excavation prices, £15 to £25 a
//!   m³) and paid like any other works. Grid points move only inside the
//!   circle, but the ground between grid points is read off the four
//!   around it, so it moves up to a cell's diagonal (14.1 m) past the rim.
//!   Refused where something stands or runs within that reach (a
//!   building, castle, field or flood defence, or a way or the railway
//!   within a further 5 m: they would tilt or sink with it), in or near
//!   any brook's valley (the brook shapes that), and if any point it moves
//!   would end higher than any hill in England or more than 10 m below
//!   the sea. Raising and lowering by the same amount in the same place
//!   undo one another exactly.
//! - **Saved small.** The save keeps the recipe (seed, rectangle, relief,
//!   datum), the edits in order and a hash of every height. Loading makes
//!   the heights again and refuses the save if they do not hash the same.
//! - **Nothing else changes yet.** Ways, houses and people still stand at
//!   heights measured from the ground (`PosMm::z` stays height above the
//!   ground: storeys, bridges, the metro), so the ground can rise under
//!   them without anything moving. Nothing reads the ground's height yet
//!   apart from the panels: gradients for walking and driving, building on
//!   slopes, water on the ground and drawing the hills come in later
//!   sections, each its own step (the water reads the ground from Section
//!   77, `ponds.rs`).
//!
//! Shape the land before building: `ShapeLand` is refused once anything
//! stands on the map, and a brook can no longer be added once the land is
//! shaped (its valley would cut land already shaped). Worlds made before
//! this section stay flat and have no `terrain` chunk.

use crate::geo::{bbox_overlaps, closest_on_segment, Footprint};
use crate::water::{flat, Brook};
use crate::world::World;
use ec_sim_core::ids::BuildingId;
use ec_sim_core::{
    persist_struct, persist_unit_enum, Dec, DecodeError, Enc, PosMm, StateHasher, Tick,
};
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::Arc;

/// Grid spacing (mm).
pub const CELL_MM: i64 = 10_000;
/// Bumped when the same recipe would make different ground. A save made by
/// another generator is refused (its heights would not hash the same).
pub const GEN: u32 = 1;
/// The shaped rectangle's sides: at least this ...
pub const SIDE_MIN_MM: i64 = 200_000;
/// ... and at most this (each way).
pub const SIDE_MAX_MM: i64 = 8_000_000;
/// The relief a map may be given (m).
pub const RELIEF_MIN_M: u32 = 5;
pub const RELIEF_MAX_M: u32 = 80;
/// Sea level of a brook's lower end: from the seed, between these (m).
pub const DATUM_MIN_M: i64 = 60;
pub const DATUM_MAX_M: i64 = 140;
/// The land climbs from the valley top over this far (mm) ...
pub const RAMP_MM: i64 = 600_000;
/// ... to between this share of its relief (thousandths) and all of it ...
pub const LOW_PM: i64 = 350;
/// ... and keeps rising this much per metre beyond (mm: 1 in 200).
pub const TILT_PER_M: i64 = 5;
/// The climb is drawn out or squeezed between these (thousandths).
pub const STRETCH_PM: (i64, i64) = (900, 1300);
/// Rolling noise: wavelength (mm) and weight of each size.
pub const WAVES: [(i64, i64); 4] = [(800_000, 8), (400_000, 4), (200_000, 2), (100_000, 1)];
/// The rise per step the drainage pass leaves in a filled hollow (mm).
pub const EPS_MM: i64 = 1;
/// A ground edit's circle: radius (m) ...
pub const BRUSH_MIN_M: u32 = 10;
pub const BRUSH_MAX_M: u32 = 150;
/// ... and how far it raises or lowers the middle (mm).
pub const AMOUNT_MIN_MM: u32 = 100;
pub const AMOUNT_MAX_MM: u32 = 10_000;
/// Earth moved, pence a cubic metre (£20: the middle of 2026 UK machine
/// excavation prices, £15 to £25 a m³, trade2base.com groundworks guide,
/// June 2026).
pub const EARTH_P_PER_M3: i64 = 2_000;
/// Earthworks keep this far from a way's line (mm).
pub const WAY_CLEAR_MM: i64 = 5_000;
/// How far past the rim of an earthwork the ground can move (mm): the
/// ground between grid points is drawn from the four around it, which can
/// be a cell's diagonal away (10 m x sqrt 2, rounded up).
pub const REACH_MM: i64 = 14_143;
/// Ground falling less than this (thousandths) reads as level (1 in 200).
pub const LEVEL_PM: i64 = 5;
/// Earthworks keep the ground between these heights (mm above sea level):
/// higher than any hill in England (Scafell Pike, 978 m) and a little
/// below the sea (the Fens reach about 2.75 m below).
pub const GROUND_MAX_MM: i64 = 1_000_000;
pub const GROUND_MIN_MM: i64 = -10_000;

/// A ground edit's kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Edit {
    #[default]
    Raise,
    Lower,
    /// To the height at the middle.
    Level,
    /// Towards the average of each point's neighbours.
    Smooth,
}
persist_unit_enum!(Edit {
    Raise = 0,
    Lower = 1,
    Level = 2,
    Smooth = 3
});

impl Edit {
    pub fn verb(self) -> &'static str {
        match self {
            Edit::Raise => "raise",
            Edit::Lower => "lower",
            Edit::Level => "level",
            Edit::Smooth => "smooth",
        }
    }

    pub fn done(self) -> &'static str {
        match self {
            Edit::Raise => "Raised",
            Edit::Lower => "Lowered",
            Edit::Level => "Levelled",
            Edit::Smooth => "Smoothed",
        }
    }

    /// Does it take a height (raise and lower) or not (level, smooth)?
    pub fn takes_amount(self) -> bool {
        matches!(self, Edit::Raise | Edit::Lower)
    }
}

/// How the land was made: enough to make it again, exactly.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Recipe {
    pub gen: u32,
    pub seed: u64,
    /// The shaped rectangle's low and high corners (on the grid).
    pub from: PosMm,
    pub to: PosMm,
    pub relief_mm: i64,
    /// Sea level of a brook's lower end (and of the lowest land on a map
    /// with no brook), mm.
    pub datum_mm: i64,
}
persist_struct!(Recipe {
    gen,
    seed,
    from,
    to,
    relief_mm,
    datum_mm
});

/// One ground edit, as made.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GroundEdit {
    pub at: Tick,
    pub kind: Edit,
    pub centre: PosMm,
    pub radius_mm: i64,
    pub amount_mm: i64,
    /// Earth moved (m³).
    pub moved_m3: i64,
}
persist_struct!(GroundEdit {
    at,
    kind,
    centre,
    radius_mm,
    amount_mm,
    moved_m3
});

/// The heights, every `CELL_MM` (made from the recipe and the edits;
/// never saved).
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Grid {
    pub x0: i64,
    pub y0: i64,
    pub nx: usize,
    pub ny: usize,
    /// Row by row from the low corner (mm above sea level).
    pub h: Arc<Vec<i32>>,
    /// Points the drainage pass raised, and the most it raised one (mm).
    pub filled: u32,
    pub fill_max_mm: i64,
}

impl std::fmt::Debug for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Grid {}x{} from ({}, {})",
            self.nx, self.ny, self.x0, self.y0
        )
    }
}

impl Grid {
    pub fn is_empty(&self) -> bool {
        self.h.is_empty()
    }

    pub fn len(&self) -> usize {
        self.h.len()
    }

    pub fn idx(&self, ix: usize, iy: usize) -> usize {
        iy * self.nx + ix
    }

    /// Where grid point (ix, iy) is.
    pub fn pos(&self, ix: usize, iy: usize) -> PosMm {
        PosMm::new(
            self.x0 + ix as i64 * CELL_MM,
            self.y0 + iy as i64 * CELL_MM,
            0,
        )
    }

    pub fn at(&self, ix: usize, iy: usize) -> i64 {
        self.h[self.idx(ix, iy)] as i64
    }

    /// Is the point on the rectangle's edge?
    pub fn on_edge(&self, ix: usize, iy: usize) -> bool {
        ix == 0 || iy == 0 || ix + 1 == self.nx || iy + 1 == self.ny
    }

    /// The land's height at (x, y): read off the four grid points around
    /// it, in whole numbers (level beyond the edge).
    pub fn land(&self, x: i64, y: i64) -> i64 {
        if self.h.is_empty() {
            return 0;
        }
        let span = |v: i64, v0: i64, n: usize| -> (usize, i64) {
            let r = (v - v0).clamp(0, (n as i64 - 1) * CELL_MM);
            let i = (r / CELL_MM) as usize;
            if i + 1 >= n {
                (n.saturating_sub(2), CELL_MM)
            } else {
                (i, r - i as i64 * CELL_MM)
            }
        };
        if self.nx < 2 || self.ny < 2 {
            return self.h[0] as i64;
        }
        let (ix, fx) = span(x, self.x0, self.nx);
        let (iy, fy) = span(y, self.y0, self.ny);
        let c = CELL_MM as i128;
        let (fx, fy) = (fx as i128, fy as i128);
        let h00 = self.at(ix, iy) as i128;
        let h10 = self.at(ix + 1, iy) as i128;
        let h01 = self.at(ix, iy + 1) as i128;
        let h11 = self.at(ix + 1, iy + 1) as i128;
        let s =
            h00 * (c - fx) * (c - fy) + h10 * fx * (c - fy) + h01 * (c - fx) * fy + h11 * fx * fy;
        s.div_euclid(c * c) as i64
    }

    /// Every height, hashed.
    pub fn hash(&self) -> u64 {
        let mut hs = StateHasher::new();
        hs.write(&(self.nx as u64).to_le_bytes());
        hs.write(&(self.ny as u64).to_le_bytes());
        hs.write(&self.x0.to_le_bytes());
        hs.write(&self.y0.to_le_bytes());
        for v in self.h.iter() {
            hs.write(&v.to_le_bytes());
        }
        hs.finish()
    }

    /// Bytes held.
    pub fn memory_bytes(&self) -> usize {
        self.h.len() * 4
    }
}

/// The land on the map: how it was made, what has been done to it, and
/// its heights.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Terrain {
    pub recipe: Option<Recipe>,
    pub edits: Vec<GroundEdit>,
    /// The heights' hash as saved (checked on loading).
    pub heights_hash: u64,
    pub grid: Grid,
}

pub(crate) fn save_chunk(w: &World) -> String {
    let t = &w.terrain;
    let mut e = Enc::new();
    e.put(&t.recipe);
    e.nl();
    e.vec(&t.edits);
    e.nl();
    e.u64(t.heights_hash);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Terrain, DecodeError> {
    let mut d = Dec::new(s);
    Ok(Terrain {
        recipe: d.get()?,
        edits: d.vec()?,
        heights_hash: d.u64()?,
        grid: Grid::default(),
    })
}

pub(crate) fn wanted(w: &World) -> bool {
    w.terrain.recipe.is_some()
}

/// The nearest point of the nearest brook: which brook, how far along it
/// from its upstream end and how far from its line (mm).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Near {
    pub brook: usize,
    pub along_mm: i64,
    pub off_mm: i64,
}

///
/// A brook runs on beyond both ends of its line (it comes from land
/// upstream and flows on out of the map), so its first and last pieces
/// carry on straight: `along_mm` is below 0 above its first point and past
/// its length below its last.
pub fn near_brook(brooks: &[Brook], p: PosMm) -> Option<Near> {
    near_each(brooks, p)
        .into_iter()
        .min_by_key(|n| (n.off_mm, n.brook))
}

/// The nearest point of each brook (in brook order; none for a brook with
/// fewer than two points). A farther brook can still have the wider
/// valley, so anything that asks "is this in a valley?" asks every brook.
pub fn near_each(brooks: &[Brook], p: PosMm) -> Vec<Near> {
    let p = flat(p);
    let mut out = Vec::with_capacity(brooks.len());
    for (bi, b) in brooks.iter().enumerate() {
        let n = b.points.len();
        let mut best: Option<Near> = None;
        let mut s0 = 0i64;
        for (k, seg) in b.points.windows(2).enumerate() {
            let (a, c) = (flat(seg[0]), flat(seg[1]));
            let len = a.dist_mm(c);
            let (q, along) = beyond(p, a, c, len, k == 0, k + 2 == n);
            let d = q.dist_mm(p);
            if best.is_none_or(|n| d < n.off_mm) {
                best = Some(Near {
                    brook: bi,
                    along_mm: s0 + along,
                    off_mm: d,
                });
            }
            s0 += len;
        }
        out.extend(best);
    }
    out
}

/// The nearest point to `p` on the piece a-c (carried on before `a` if
/// `first`, after `c` if `last`) and how far along from `a` it is (mm).
fn beyond(p: PosMm, a: PosMm, c: PosMm, len: i64, first: bool, last: bool) -> (PosMm, i64) {
    let (dx, dy) = ((c.x - a.x) as i128, (c.y - a.y) as i128);
    let den = dx * dx + dy * dy;
    if den == 0 {
        return (a, 0);
    }
    let mut num = (p.x - a.x) as i128 * dx + (p.y - a.y) as i128 * dy;
    if !first {
        num = num.max(0);
    }
    if !last {
        num = num.min(den);
    }
    let q = PosMm::new(
        a.x + (dx * num / den) as i64,
        a.y + (dy * num / den) as i64,
        0,
    );
    (q, (len as i128 * num / den) as i64)
}

/// A brook's bed this far along it (mm above sea level): it reaches the
/// datum at the last point of its line, rises upstream at its own fall and
/// carries on falling beyond, off the land.
pub fn bed_mm(b: &Brook, datum_mm: i64, along_mm: i64) -> i64 {
    let below = (b.length_mm() - along_mm) as i128;
    datum_mm + (b.fall_mm_per_km as i128 * below).div_euclid(1_000_000) as i64
}

/// The ground inside a brook's valley, if `p` is in one: where valleys
/// meet, the lowest of them (the brook that cut deepest).
fn in_valley(brooks: &[Brook], datum_mm: i64, p: PosMm) -> Option<(usize, i64)> {
    near_each(brooks, p)
        .into_iter()
        .filter_map(|n| {
            let b = &brooks[n.brook];
            let up = b.ground_at(n.off_mm)?;
            Some((n.brook, bed_mm(b, datum_mm, n.along_mm) + up))
        })
        .min_by_key(|(bi, g)| (*g, *bi))
}

/// splitmix64.
fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// 0..=1000 at a lattice point.
fn lattice(seed: u64, ix: i64, iy: i64, size: usize) -> i64 {
    let k = seed
        ^ (ix as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (iy as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ (size as u64).wrapping_mul(0x1656_67B1_9E37_79F9);
    (mix(k) % 1001) as i64
}

/// Smoothstep on 0..=1024.
fn smooth(t: i64) -> i64 {
    t * t * (3 * 1024 - 2 * t) / (1024 * 1024)
}

/// Value noise of one size at (x, y): 0..=1000.
fn value_noise(seed: u64, x: i64, y: i64, wave: i64, size: usize) -> i64 {
    let (gx, gy) = (x.div_euclid(wave), y.div_euclid(wave));
    let sx = smooth(x.rem_euclid(wave) * 1024 / wave);
    let sy = smooth(y.rem_euclid(wave) * 1024 / wave);
    let a = lattice(seed, gx, gy, size);
    let b = lattice(seed, gx + 1, gy, size);
    let c = lattice(seed, gx, gy + 1, size);
    let d = lattice(seed, gx + 1, gy + 1, size);
    let top = a * (1024 - sx) + b * sx;
    let bot = c * (1024 - sx) + d * sx;
    (top * (1024 - sy) + bot * sy) / (1024 * 1024)
}

/// Rolling noise of all four sizes: 0..=1000.
pub fn rolling(seed: u64, x: i64, y: i64) -> i64 {
    let total: i64 = WAVES.iter().map(|w| w.1).sum();
    WAVES
        .iter()
        .enumerate()
        .map(|(i, (wave, weight))| value_noise(seed, x, y, *wave, i) * weight)
        .sum::<i64>()
        / total
}

/// How far up its climb the land is this far beyond the valley top
/// (thousandths, smooth at both ends).
fn ramp_pm(away: i64) -> i64 {
    smooth(away.clamp(0, RAMP_MM) * 1024 / RAMP_MM) * 1000 / 1024
}

/// The land's height above the plain this far beyond a valley top, at
/// (x, y): the climb is drawn out or squeezed (0.9 to 1.3 times, by a
/// 400 m noise of its own) so the valley side has spurs and bays rather
/// than running straight.
fn hills_mm(r: &Recipe, away: i64, noise: i64, x: i64, y: i64) -> i64 {
    let share = LOW_PM + (1000 - LOW_PM) * noise / 1000;
    let stretch = STRETCH_PM.0
        + (STRETCH_PM.1 - STRETCH_PM.0) * value_noise(r.seed ^ 0x5EED_5EED, x, y, 400_000, 7)
            / 1000;
    let climb = away * 1000 / stretch;
    (r.relief_mm as i128 * ramp_pm(climb) as i128 * share as i128 / 1_000_000) as i64
        + away * TILT_PER_M / 1000
}

/// Make the land from its recipe, with these brooks' valleys cut into it,
/// drained (before any edits).
pub fn generate(r: &Recipe, brooks: &[Brook]) -> Grid {
    let nx = ((r.to.x - r.from.x) / CELL_MM) as usize + 1;
    let ny = ((r.to.y - r.from.y) / CELL_MM) as usize + 1;
    let n = nx * ny;
    let mut g = Grid {
        x0: r.from.x,
        y0: r.from.y,
        nx,
        ny,
        h: Arc::new(Vec::new()),
        filled: 0,
        fill_max_mm: 0,
    };
    // The land, and the ground the water sees (the valley inside one).
    let mut land = vec![0i64; n];
    let mut water = vec![0i64; n];
    let mut outlet = vec![false; n];
    let (cx, cy) = ((r.from.x + r.to.x) / 2, (r.from.y + r.to.y) / 2);
    let reach = flat(r.from).dist_mm(PosMm::new(cx, cy, 0));
    for iy in 0..ny {
        for ix in 0..nx {
            let i = g.idx(ix, iy);
            let p = g.pos(ix, iy);
            let noise = rolling(r.seed, p.x, p.y);
            let near = near_each(brooks, p);
            if near.is_empty() {
                // No brook: rolling land on a gentle dome, draining
                // outwards.
                let dome = (reach - p.dist_mm(PosMm::new(cx, cy, 0))).max(0);
                land[i] = r.datum_mm + r.relief_mm * noise / 1000 + dome * TILT_PER_M / 1000;
                water[i] = land[i];
            } else {
                // Each brook cuts its valley into the land; the land is
                // the lowest any of them leaves, and inside a valley (or
                // where valleys meet) the water sees the lowest valley.
                let mut lowest_land = i64::MAX;
                let mut lowest_valley: Option<i64> = None;
                for nb in near {
                    let b = &brooks[nb.brook];
                    let bed = bed_mm(b, r.datum_mm, nb.along_mm);
                    let top = bed + b.plain_mm();
                    let away = (nb.off_mm - b.valley_half_mm()).max(0);
                    lowest_land = lowest_land.min(top + hills_mm(r, away, noise, p.x, p.y));
                    if let Some(up) = b.ground_at(nb.off_mm) {
                        let v = bed + up;
                        lowest_valley = Some(lowest_valley.map_or(v, |l: i64| l.min(v)));
                    }
                }
                land[i] = lowest_land;
                match lowest_valley {
                    Some(v) => {
                        water[i] = v;
                        outlet[i] = true;
                    }
                    None => water[i] = lowest_land,
                }
            }
            if g.on_edge(ix, iy) {
                outlet[i] = true;
            }
        }
    }
    // Priority flood from the outlets: every point ends with a neighbour
    // lower than itself, so rain always finds a way down.
    let mut done = outlet.clone();
    let mut heap: BinaryHeap<Reverse<(i64, usize)>> = (0..n)
        .filter(|i| outlet[*i])
        .map(|i| Reverse((water[i], i)))
        .collect();
    while let Some(Reverse((h, i))) = heap.pop() {
        let (ix, iy) = (i % nx, i / nx);
        for (dx, dy) in NEIGHBOURS {
            let (jx, jy) = (ix as i64 + dx, iy as i64 + dy);
            if jx < 0 || jy < 0 || jx >= nx as i64 || jy >= ny as i64 {
                continue;
            }
            let j = g.idx(jx as usize, jy as usize);
            if done[j] {
                continue;
            }
            done[j] = true;
            if water[j] <= h {
                let raised = h + EPS_MM;
                g.filled += 1;
                g.fill_max_mm = g.fill_max_mm.max(raised - water[j]);
                water[j] = raised;
                land[j] = raised;
            }
            heap.push(Reverse((water[j], j)));
        }
    }
    g.h = Arc::new(land.into_iter().map(|v| v as i32).collect());
    g
}

/// The eight neighbours, in a fixed order.
pub const NEIGHBOURS: [(i64, i64); 8] = [
    (1, 0),
    (0, 1),
    (-1, 0),
    (0, -1),
    (1, 1),
    (-1, 1),
    (-1, -1),
    (1, -1),
];

/// How much of an edit reaches a point `d` from its middle (thousandths:
/// all of it at the middle, fading smoothly to none at the rim).
fn falloff_pm(d: i64, radius: i64) -> i64 {
    if d >= radius {
        return 0;
    }
    let r2 = radius as i128 * radius as i128;
    let q = ((r2 - d as i128 * d as i128) * 1000 / r2) as i64;
    q * q / 1000
}

/// The changes an edit makes: (grid point, change in mm), and the earth
/// moved (m³).
fn edit_changes(g: &Grid, e: &GroundEdit) -> (Vec<(usize, i64)>, i64) {
    let mut out = Vec::new();
    if g.is_empty() {
        return (out, 0);
    }
    let c = flat(e.centre);
    let lo = |v: i64, v0: i64, n: usize| -> usize {
        ((v - e.radius_mm - v0).max(0) / CELL_MM).min(n as i64 - 1) as usize
    };
    let hi = |v: i64, v0: i64, n: usize| -> usize {
        ((v + e.radius_mm - v0 + CELL_MM - 1).max(0) / CELL_MM).min(n as i64 - 1) as usize
    };
    let target = g.land(c.x, c.y);
    let mut moved: i128 = 0;
    for iy in lo(c.y, g.y0, g.ny)..=hi(c.y, g.y0, g.ny) {
        for ix in lo(c.x, g.x0, g.nx)..=hi(c.x, g.x0, g.nx) {
            let w = falloff_pm(g.pos(ix, iy).dist_mm(c), e.radius_mm);
            if w == 0 {
                continue;
            }
            let h = g.at(ix, iy);
            let delta = match e.kind {
                Edit::Raise => e.amount_mm * w / 1000,
                Edit::Lower => -(e.amount_mm * w / 1000),
                Edit::Level => (target - h) * w / 1000,
                Edit::Smooth => {
                    let mut sum = h;
                    let mut k = 1;
                    for (dx, dy) in NEIGHBOURS {
                        let (jx, jy) = (ix as i64 + dx, iy as i64 + dy);
                        if jx >= 0 && jy >= 0 && jx < g.nx as i64 && jy < g.ny as i64 {
                            sum += g.at(jx as usize, jy as usize);
                            k += 1;
                        }
                    }
                    (sum.div_euclid(k) - h) * w / 1000
                }
            };
            if delta != 0 {
                moved += delta.unsigned_abs() as i128;
                out.push((g.idx(ix, iy), delta));
            }
        }
    }
    let m3 = moved * CELL_MM as i128 * CELL_MM as i128 / 1_000_000_000;
    (out, m3 as i64)
}

/// Make an edit on the grid (already checked). The earth moved (m³).
fn apply_edit(g: &mut Grid, e: &GroundEdit) -> i64 {
    let (changes, m3) = edit_changes(g, e);
    let h = Arc::make_mut(&mut g.h);
    for (i, d) in changes {
        h[i] = (h[i] as i64 + d) as i32;
    }
    m3
}

/// Where rain falling somewhere ends up.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Drain {
    /// Down into a brook's valley (which brook, metres run).
    Brook(usize, i64),
    /// Off the edge of the shaped land (which way, metres run).
    Edge(&'static str, i64),
    /// Into a hollow with no way out (where, metres run).
    Hollow(PosMm, i64),
}

/// "1 in 25", "level".
pub fn gradient_words(pm: i64) -> String {
    let pm = pm.abs();
    if pm < LEVEL_PM {
        "level".into()
    } else {
        format!("1 in {}", (1000 + pm / 2) / pm)
    }
}

/// "112.4 m".
fn metres_1(mm: i64) -> String {
    format!("{}.{} m", mm.div_euclid(1000), mm.rem_euclid(1000) / 100)
}

/// A footprint's corners.
pub fn corners(f: &Footprint) -> [PosMm; 4] {
    f.turn.unwrap_or([
        PosMm::new(f.min.x, f.min.y, 0),
        PosMm::new(f.max.x, f.min.y, 0),
        PosMm::new(f.max.x, f.max.y, 0),
        PosMm::new(f.min.x, f.max.y, 0),
    ])
}

/// How far a footprint is from a point (0 inside it).
fn footprint_off(f: &Footprint, p: PosMm) -> i64 {
    if f.contains(p) {
        return 0;
    }
    let c = corners(f);
    (0..4)
        .map(|i| {
            let (q, _, _) = closest_on_segment(p, flat(c[i]), flat(c[(i + 1) % 4]));
            q.dist_mm(p)
        })
        .min()
        .unwrap_or(i64::MAX)
}

impl World {
    /// Is the land shaped (has it height)?
    pub fn shaped(&self) -> bool {
        self.terrain.recipe.is_some()
    }

    /// The ground's height at `p`, mm above sea level (0 everywhere on a
    /// map whose land is not shaped). Inside a brook's valley it is the
    /// valley's, exactly.
    pub fn ground_mm(&self, p: PosMm) -> i64 {
        let Some(r) = &self.terrain.recipe else {
            return 0;
        };
        if let Some((_, g)) = in_valley(&self.water.brooks, r.datum_mm, p) {
            return g;
        }
        self.terrain.grid.land(p.x, p.y)
    }

    /// Which brook's valley `p` is in, if any.
    pub fn valley_at(&self, p: PosMm) -> Option<usize> {
        let r = self.terrain.recipe.as_ref()?;
        in_valley(&self.water.brooks, r.datum_mm, p).map(|v| v.0)
    }

    /// How steeply the ground falls at `p` (thousandths) and which way.
    pub fn slope_at(&self, p: PosMm) -> (i64, &'static str) {
        let h = 5_000;
        let g = |dx: i64, dy: i64| self.ground_mm(PosMm::new(p.x + dx, p.y + dy, 0));
        let gx = (g(h, 0) - g(-h, 0)) * 1000 / (2 * h);
        let gy = (g(0, h) - g(0, -h)) * 1000 / (2 * h);
        let pm = ec_sim_core::isqrt((gx * gx + gy * gy) as u128) as i64;
        (pm, crate::castle::compass(-gx, -gy))
    }

    /// Ground heights at every grid point, as the water sees them (the
    /// valley inside a brook's).
    pub fn ground_at_points(&self) -> Vec<i64> {
        let g = &self.terrain.grid;
        let mut v = Vec::with_capacity(g.len());
        for iy in 0..g.ny {
            for ix in 0..g.nx {
                v.push(self.ground_mm(g.pos(ix, iy)));
            }
        }
        v
    }

    /// Where rain falling at every grid point ends up (steepest way down,
    /// point to point).
    pub fn drains(&self) -> Vec<Drain> {
        let g = &self.terrain.grid;
        let n = g.len();
        let ground = self.ground_at_points();
        let r = self.terrain.recipe.as_ref();
        let valley: Vec<Option<usize>> = (0..n)
            .map(|i| {
                r.and_then(|r| {
                    in_valley(&self.water.brooks, r.datum_mm, g.pos(i % g.nx, i / g.nx))
                        .map(|v| v.0)
                })
            })
            .collect();
        // Each point's next step down (None: it ends there).
        let next: Vec<Option<(usize, i64)>> = (0..n)
            .map(|i| {
                let (ix, iy) = (i % g.nx, i / g.nx);
                if valley[i].is_some() || g.on_edge(ix, iy) {
                    return None;
                }
                let mut best: Option<(usize, i64)> = None;
                for (dx, dy) in NEIGHBOURS {
                    let (jx, jy) = (ix as i64 + dx, iy as i64 + dy);
                    let j = g.idx(jx as usize, jy as usize);
                    if ground[j] < ground[i] && best.is_none_or(|b| ground[j] < ground[b.0]) {
                        let step = if dx != 0 && dy != 0 { 14_142 } else { 10_000 };
                        best = Some((j, step * CELL_MM / 10_000));
                    }
                }
                best
            })
            .collect();
        let (cx, cy) = (
            g.x0 + (g.nx as i64 - 1) * CELL_MM / 2,
            g.y0 + (g.ny as i64 - 1) * CELL_MM / 2,
        );
        let mut out: Vec<Option<Drain>> = vec![None; n];
        for start in 0..n {
            let mut path = Vec::new();
            let mut i = start;
            let end = loop {
                if let Some(d) = &out[i] {
                    break d.clone();
                }
                match next[i] {
                    Some((j, _)) => {
                        path.push(i);
                        i = j;
                    }
                    None => {
                        let p = g.pos(i % g.nx, i / g.nx);
                        let d = match valley[i] {
                            Some(b) => Drain::Brook(b, 0),
                            None if g.on_edge(i % g.nx, i / g.nx) => {
                                Drain::Edge(crate::castle::compass(p.x - cx, p.y - cy), 0)
                            }
                            None => Drain::Hollow(p, 0),
                        };
                        out[i] = Some(d.clone());
                        break d;
                    }
                }
            };
            // Back along the path, adding up the run.
            let mut acc = match &end {
                Drain::Brook(_, m) | Drain::Edge(_, m) | Drain::Hollow(_, m) => *m,
            };
            for &k in path.iter().rev() {
                acc += next[k].map_or(0, |s| s.1) / 1000;
                out[k] = Some(match &end {
                    Drain::Brook(b, _) => Drain::Brook(*b, acc),
                    Drain::Edge(w, _) => Drain::Edge(w, acc),
                    Drain::Hollow(p, _) => Drain::Hollow(*p, acc),
                });
            }
        }
        out.into_iter()
            .map(|d| d.expect("every point resolved"))
            .collect()
    }

    /// Where rain falling at `p` ends up.
    pub fn drain_from(&self, p: PosMm) -> Option<Drain> {
        let g = &self.terrain.grid;
        if g.is_empty() {
            return None;
        }
        let ix =
            ((p.x - g.x0 + CELL_MM / 2).div_euclid(CELL_MM)).clamp(0, g.nx as i64 - 1) as usize;
        let iy =
            ((p.y - g.y0 + CELL_MM / 2).div_euclid(CELL_MM)).clamp(0, g.ny as i64 - 1) as usize;
        // Walk down from the nearest point (one path, not the whole map).
        let ground = |i: usize| self.ground_mm(g.pos(i % g.nx, i / g.nx));
        let mut i = g.idx(ix, iy);
        let mut run = 0i64;
        let (cx, cy) = (
            g.x0 + (g.nx as i64 - 1) * CELL_MM / 2,
            g.y0 + (g.ny as i64 - 1) * CELL_MM / 2,
        );
        for _ in 0..g.len() {
            let (ix, iy) = (i % g.nx, i / g.nx);
            let at = g.pos(ix, iy);
            if let Some(b) = self.valley_at(at) {
                return Some(Drain::Brook(b, run / 1000));
            }
            if g.on_edge(ix, iy) {
                return Some(Drain::Edge(
                    crate::castle::compass(at.x - cx, at.y - cy),
                    run / 1000,
                ));
            }
            let here = ground(i);
            let mut best: Option<(usize, i64, i64)> = None;
            for (dx, dy) in NEIGHBOURS {
                let j = g.idx((ix as i64 + dx) as usize, (iy as i64 + dy) as usize);
                let gj = ground(j);
                if gj < here && best.is_none_or(|b| gj < b.1) {
                    let step = if dx != 0 && dy != 0 { 14_142 } else { 10_000 };
                    best = Some((j, gj, step * CELL_MM / 10_000));
                }
            }
            match best {
                Some((j, _, step)) => {
                    run += step;
                    i = j;
                }
                None => return Some(Drain::Hollow(at, run / 1000)),
            }
        }
        None
    }

    /// The ground at `p`, in words: height, slope and where rain runs.
    pub fn ground_lines(&self, p: PosMm) -> Vec<String> {
        if !self.shaped() {
            return vec![];
        }
        let mut v = vec![format!(
            "Ground {} above sea level",
            metres_1(self.ground_mm(p))
        )];
        let (pm, way) = self.slope_at(p);
        v.push(if pm < LEVEL_PM {
            "Level ground".into()
        } else {
            format!("Falls {} to the {way}", gradient_words(pm))
        });
        if let Some(d) = self.drain_from(p) {
            v.push(self.drain_words(&d));
        }
        let pond = self.pond_at(p);
        if pond > 0 {
            v.push(format!(
                "Rain water stands here {} deep, in a hollow with no way out",
                crate::water::fmt_m(pond)
            ));
        }
        v
    }

    pub fn drain_words(&self, d: &Drain) -> String {
        match d {
            Drain::Brook(b, 0) => format!("Rain here runs into {}", self.water.brooks[*b].name),
            Drain::Brook(b, m) => format!(
                "Rain here runs {m} m downhill into {}",
                self.water.brooks[*b].name
            ),
            Drain::Edge(w, m) => format!("Rain here runs {m} m off the land to the {w}"),
            Drain::Hollow(p, m) => format!(
                "Rain here gathers in a hollow {m} m away at ({}, {}), with no way out",
                p.x / 1000,
                p.y / 1000
            ),
        }
    }

    /// The ground under a building: (lowest, highest) at its corners and
    /// middle (mm above sea level).
    pub fn ground_under(&self, f: &Footprint) -> (i64, i64) {
        let mut c: Vec<PosMm> = corners(f).to_vec();
        c.push(PosMm::new(
            (f.min.x + f.max.x) / 2,
            (f.min.y + f.max.y) / 2,
            0,
        ));
        let hs: Vec<i64> = c.iter().map(|p| self.ground_mm(*p)).collect();
        (
            *hs.iter().min().unwrap_or(&0),
            *hs.iter().max().unwrap_or(&0),
        )
    }

    /// A building's ground, in words (nothing on a flat map).
    pub fn building_ground_lines(&self, b: BuildingId) -> Vec<String> {
        if !self.shaped() {
            return vec![];
        }
        let Some(f) = self.graph.footprints.iter().find(|f| f.building == b) else {
            return vec![];
        };
        let (lo, hi) = self.ground_under(f);
        let mid = PosMm::new((f.min.x + f.max.x) / 2, (f.min.y + f.max.y) / 2, 0);
        let mut v = vec![if hi - lo < 50 {
            format!("Stands {} above sea level, on level ground", metres_1(lo))
        } else {
            format!(
                "Stands {} above sea level; the ground falls {:.2} m across it",
                metres_1(lo),
                (hi - lo) as f64 / 1000.0
            )
        }];
        if let Some(d) = self.drain_from(mid) {
            v.push(self.drain_words(&d));
        }
        v
    }

    /// A way on the ground: its steepest stretch (thousandths, over 5 m
    /// steps) and its rise from one end to the other (mm). None for ways
    /// off the ground (bridges, storeys, the metro) or on a flat map.
    pub fn way_gradient(&self, e: ec_sim_core::ids::EdgeId) -> Option<(i64, i64)> {
        if !self.shaped() {
            return None;
        }
        let ed = self.graph.edges.get(e.index()).filter(|x| !x.removed)?;
        let (a, b) = (self.graph.node(ed.a).pos, self.graph.node(ed.b).pos);
        if a.z != 0 || b.z != 0 {
            return None;
        }
        let len = flat(a).dist_mm(flat(b));
        let steps = (len / 5_000).max(1);
        let mut steepest = 0i64;
        let mut prev = self.ground_mm(a);
        for k in 1..=steps {
            let p = flat(a).lerp(flat(b), k, steps);
            let g = self.ground_mm(p);
            let run = (len / steps).max(1);
            steepest = steepest.max((g - prev).abs() * 1000 / run);
            prev = g;
        }
        Some((steepest, self.ground_mm(b) - self.ground_mm(a)))
    }

    /// `ShapeLand`: give the map's land its height (once, before building).
    pub(crate) fn cmd_shape_land(
        &mut self,
        from: PosMm,
        to: PosMm,
        relief_m: u32,
    ) -> Result<String, String> {
        if self.shaped() {
            return Err("The land is already shaped: reshape it a piece at a time".into());
        }
        if !(RELIEF_MIN_M..=RELIEF_MAX_M).contains(&relief_m) {
            return Err(format!(
                "Hills of {RELIEF_MIN_M} to {RELIEF_MAX_M} m, not {relief_m} m"
            ));
        }
        let (w, h) = (to.x - from.x, to.y - from.y);
        if !(SIDE_MIN_MM..=SIDE_MAX_MM).contains(&w) || !(SIDE_MIN_MM..=SIDE_MAX_MM).contains(&h) {
            return Err(format!(
                "The land shaped is {} to {} km each way, not {} by {} m",
                SIDE_MIN_MM / 1000,
                SIDE_MAX_MM / 1_000_000,
                w / 1000,
                h / 1000
            ));
        }
        if w % CELL_MM != 0 || h % CELL_MM != 0 {
            return Err(format!(
                "The land shaped is a whole number of {} m squares each way",
                CELL_MM / 1000
            ));
        }
        if let Some(f) = self.graph.footprints.first() {
            return Err(format!(
                "Shape the land before building: {} already stands",
                self.buildings[f.building.index()].name
            ));
        }
        if !self.castles.list.is_empty() {
            return Err("Shape the land before building: a castle already stands".into());
        }
        if self.standing_fields().next().is_some() {
            return Err("Shape the land before building: a field is already laid out".into());
        }
        let seed = mix(self.seed ^ 0x7E44_A1D0_5EED_0001);
        let datum_mm =
            (DATUM_MIN_M + (mix(seed) % (DATUM_MAX_M - DATUM_MIN_M + 1) as u64) as i64) * 1000;
        let r = Recipe {
            gen: GEN,
            seed,
            from: flat(from),
            to: flat(to),
            relief_mm: relief_m as i64 * 1000,
            datum_mm,
        };
        let grid = generate(&r, &self.water.brooks);
        let (lo, hi) = grid.h.iter().fold((i64::MAX, i64::MIN), |(l, h), v| {
            (l.min(*v as i64), h.max(*v as i64))
        });
        self.terrain = Terrain {
            recipe: Some(r),
            edits: Vec::new(),
            heights_hash: grid.hash(),
            grid,
        };
        // Rain gathers in hollows from now on, brooks or none (Section 77).
        self.lie_rebuild();
        if self.water.brooks.is_empty() {
            self.water_start_steps();
        }
        Ok(format!(
            "The land is shaped: {} by {} km, from {} to {} above sea level{}",
            w as f64 / 1_000_000.0,
            h as f64 / 1_000_000.0,
            metres_1(lo),
            metres_1(hi),
            match self.water.brooks.len() {
                0 => String::new(),
                1 => format!(", draining to {}", self.water.brooks[0].name),
                k => format!(", draining to {k} brooks"),
            }
        ))
    }

    /// A ground edit as it would be made (checked), and the earth it
    /// would move (m³).
    pub(crate) fn ground_edit(
        &self,
        kind: Edit,
        at: PosMm,
        radius_m: u32,
        amount_mm: u32,
    ) -> Result<(GroundEdit, i64), String> {
        let Some(r) = &self.terrain.recipe else {
            return Err(
                "The land here is flat and not shaped: only shaped land can be reshaped".into(),
            );
        };
        if !(BRUSH_MIN_M..=BRUSH_MAX_M).contains(&radius_m) {
            return Err(format!(
                "Earthworks reach {BRUSH_MIN_M} to {BRUSH_MAX_M} m from the middle, not {radius_m} m"
            ));
        }
        if kind.takes_amount() {
            if !(AMOUNT_MIN_MM..=AMOUNT_MAX_MM).contains(&amount_mm) {
                return Err(format!(
                    "Ground is raised or lowered {:.1} to {} m at a time, not {:.2} m",
                    AMOUNT_MIN_MM as f64 / 1000.0,
                    AMOUNT_MAX_MM / 1000,
                    amount_mm as f64 / 1000.0
                ));
            }
        } else if amount_mm != 0 {
            return Err(format!(
                "To {} the ground takes no height (it is {})",
                kind.verb(),
                if kind == Edit::Level {
                    "levelled to the height at the middle"
                } else {
                    "smoothed towards its neighbours"
                }
            ));
        }
        let c = flat(at);
        let rad = radius_m as i64 * 1000;
        if c.x - rad < r.from.x || c.y - rad < r.from.y || c.x + rad > r.to.x || c.y + rad > r.to.y
        {
            return Err("The earthworks would reach past the edge of the shaped land".into());
        }
        // Grid points change only inside the circle, but the ground between
        // grid points is drawn from the four around it, so it moves up to a
        // cell's diagonal beyond the rim.
        let moves = rad + REACH_MM;
        for nb in near_each(&self.water.brooks, c) {
            let b = &self.water.brooks[nb.brook];
            let keep = b.valley_half_mm() + CELL_MM;
            if nb.off_mm < keep + rad {
                return Err(format!(
                    "{} shapes its own valley: keep earthworks {} m from its line",
                    b.name,
                    (keep + rad + 999) / 1000
                ));
            }
        }
        for m in &self.modules.list {
            if footprint_off(&m.footprint(), c) < moves {
                return Err(format!(
                    "{}'s {} stands there: the earthworks would tilt it",
                    self.buildings[m.building.index()].name,
                    crate::modules::KINDS[m.kind as usize].name
                ));
            }
        }
        for f in &self.graph.footprints {
            if footprint_off(f, c) < moves {
                return Err(format!(
                    "{} stands there: the earthworks would tilt it",
                    self.buildings[f.building.index()].name
                ));
            }
        }
        for castle in &self.castles.list {
            for piece in &castle.pieces {
                if piece
                    .spec
                    .footprint()
                    .is_some_and(|f| footprint_off(&f, c) < moves)
                {
                    return Err(format!(
                        "{} of {} stands there: the earthworks would undermine it",
                        piece.spec.name, castle.name
                    ));
                }
            }
        }
        let clear = moves + WAY_CLEAR_MM;
        let reach = Footprint::square(
            BuildingId(u32::MAX),
            PosMm::new(c.x - clear, c.y - clear, 0),
            PosMm::new(c.x + clear, c.y + clear, 0),
        );
        for e in self.graph.edges.iter().filter(|e| !e.removed) {
            let (p, q) = (self.graph.node(e.a).pos, self.graph.node(e.b).pos);
            if !bbox_overlaps(p, q, &reach) {
                continue;
            }
            let (k, _, _) = closest_on_segment(c, flat(p), flat(q));
            if k.dist_mm(c) < clear {
                return Err(format!(
                    "{} runs there: the ground under a way stays as it is",
                    e.label
                ));
            }
        }
        let square = Footprint::square(
            BuildingId(u32::MAX),
            PosMm::new(c.x - moves, c.y - moves, 0),
            PosMm::new(c.x + moves, c.y + moves, 0),
        );
        if let Some(f) = self.field_under(&square) {
            return Err(format!("{f} is there: earthworks would spoil it"));
        }
        if let Some(d) = self.defence_under(&square) {
            return Err(format!("{d} stands there: earthworks would breach it"));
        }
        if !self.rail.sections.is_empty() {
            let pts = self.line_points();
            let near = pts.windows(2).any(|s| {
                let (k, _, _) = closest_on_segment(c, flat(s[0]), flat(s[1]));
                k.dist_mm(c) < clear
            });
            if near {
                return Err("The railway runs there: the ground under a way stays as it is".into());
            }
        }
        let e = GroundEdit {
            at: self.tick,
            kind,
            centre: c,
            radius_mm: rad,
            amount_mm: amount_mm as i64,
            moved_m3: 0,
        };
        let g = &self.terrain.grid;
        let (changes, m3) = edit_changes(g, &e);
        // Every grid point the edit moves stays within bounds, not just
        // the middle (a ring of low ground can sit below the middle).
        let after = || changes.iter().map(|(i, d)| g.h[*i] as i64 + d);
        if let Some(top) = after().max().filter(|t| *t > GROUND_MAX_MM) {
            return Err(format!(
                "That would raise the ground to {}: higher than any hill in England",
                metres_1(top)
            ));
        }
        if let Some(low) = after().min().filter(|l| *l < GROUND_MIN_MM) {
            return Err(format!(
                "That would dig the ground down to {} below the sea",
                metres_1(-low)
            ));
        }
        if m3 == 0 {
            return Err(format!(
                "Nothing to {} there: the ground is already as it would be",
                kind.verb()
            ));
        }
        Ok((GroundEdit { moved_m3: m3, ..e }, m3))
    }

    /// `ShapeGround`: raise, lower, level or smooth a circle of ground.
    pub(crate) fn cmd_shape_ground(
        &mut self,
        kind: Edit,
        at: PosMm,
        radius_m: u32,
        amount_mm: u32,
    ) -> Result<String, String> {
        let (e, m3) = self.ground_edit(kind, at, radius_m, amount_mm)?;
        let before = self.ground_mm(e.centre);
        let moved = apply_edit(&mut self.terrain.grid, &e);
        debug_assert_eq!(moved, m3);
        self.terrain.heights_hash = self.terrain.grid.hash();
        let after = self.ground_mm(e.centre);
        self.terrain.edits.push(e.clone());
        self.lie_rebuild();
        self.water_closures();
        Ok(format!(
            "{} the ground {} m around ({}, {}): {} m³ of earth moved; the middle now stands {} above sea level ({}{:.2} m)",
            kind.done(),
            radius_m,
            e.centre.x / 1000,
            e.centre.y / 1000,
            m3,
            metres_1(after),
            if after >= before { "+" } else { "" },
            (after - before) as f64 / 1000.0
        ))
    }

    /// After loading: make the heights again and check them against the
    /// save.
    pub(crate) fn terrain_after_load(&mut self) -> Result<(), DecodeError> {
        let Some(r) = self.terrain.recipe.clone() else {
            return Ok(());
        };
        if r.gen != GEN {
            return Err(DecodeError(format!(
                "the land was shaped by ground generator {} and this build has {GEN}",
                r.gen
            )));
        }
        let mut grid = generate(&r, &self.water.brooks);
        for e in &self.terrain.edits {
            let m3 = apply_edit(&mut grid, e);
            if m3 != e.moved_m3 {
                return Err(DecodeError(format!(
                    "a ground edit at ({}, {}) moved {m3} m³, not the {} m³ saved",
                    e.centre.x / 1000,
                    e.centre.y / 1000,
                    e.moved_m3
                )));
            }
        }
        if grid.hash() != self.terrain.heights_hash {
            return Err(DecodeError(
                "the land's heights could not be made again the same (damaged save?)".into(),
            ));
        }
        self.terrain.grid = grid;
        Ok(())
    }

    /// Earth an edit would move, priced (public works).
    pub(crate) fn ground_quote(&self, c: &crate::world::Command) -> Option<crate::works::Quote> {
        let crate::world::Command::ShapeGround {
            kind,
            at,
            radius_m,
            amount_mm,
        } = c
        else {
            return None;
        };
        let (e, m3) = self.ground_edit(*kind, *at, *radius_m, *amount_mm).ok()?;
        Some(crate::works::Quote {
            what: format!("earthworks ({m3} m³)"),
            p: m3 * EARTH_P_PER_M3,
            lights: None,
            crossings: vec![],
            payer: self.council_at(e.centre),
            grant: None,
        })
    }
}

#[cfg(test)]
#[path = "terrain_tests.rs"]
mod tests;
