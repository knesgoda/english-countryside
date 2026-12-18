//! Water on ground with height (ADR-0003 phase 2, "water reads the
//! ground"; Section 77).
//!
//! Section 73 gave the land height, made so that the brook's own valley is
//! exactly the valley `water.rs` has always assumed, and so that rain
//! falling anywhere finds a way down to a brook or off the land. Nothing
//! read the heights. This section lets the water read them, in the two
//! places where the ground changes what the water does:
//!
//! - **Rain gathers in hollows.** Dig a hole (`ShapeGround` lower), or
//!   heap up a bank across a slope, and the ground has a hollow with no way
//!   out. Every half hour the water that drains off the land (the
//!   weather's water balance, the same water the brooks get) runs into the
//!   hollow from all the land that drains to it, and soaks away through its
//!   floor at 10 mm a day under the water (a tuning value between a silted
//!   pond floor, about 1 mm a day, and bare clay loam, 25 mm a day or
//!   more). The water stands level: its height comes from how much there
//!   is and the shape of the hollow, grid point by grid point (each stands
//!   for 10 by 10 m). Once full to its lowest rim it spills over and the
//!   rest runs on. The water held in each hollow is saved (chunk "ponds");
//!   the hollows themselves are worked out again from the ground.
//! - **A brook can come over the top of its valley.** Inside the valley
//!   nothing changes: the ground there is the brook's own, so every flood
//!   level, way closure and wet floor is exactly what it was on flat land.
//!   When a brook rises past the top of its valley side (the plain), its
//!   water now spreads over the land beyond wherever that land is lower
//!   than the water and joined to the valley by land that is also under
//!   water (point by point from the valley's edge, so a bank or a rise
//!   keeps it out). Before, the plain was simply never flooded.
//!
//! Water from either is water like any other: `water_at` reports it, a way
//! under it closes to people on foot at 3 cm and to vehicles at 15 cm (with
//! flood harm on), floors in it get wet and crops drown.
//!
//! Limits: a hollow's water and the brooks do not mix (hollows are outside
//! every valley); water beyond a valley's top is only its nearest brook's;
//! flood defences hold back only brook water; the hollows are found again
//! (the whole map) after every earthwork; and nothing evaporates. Worlds
//! whose land is not shaped are untouched.

use crate::terrain::{near_each, CELL_MM, NEIGHBOURS};
use crate::water::{flat, fmt_m};
use crate::world::World;
use ec_sim_core::ids::EdgeId;
use ec_sim_core::time::TICKS_PER_DAY;
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, PosMm, Tick};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Water soaks away through a hollow's floor at this much a day (mm).
pub const SOAK_MM_PER_DAY: i64 = 10;
/// A hollow shallower than this (mm) holds no water worth the name (the
/// ground's whole-number rounding leaves dimples of a few mm).
pub const MIN_HOLLOW_MM: i64 = 50;
/// Millilitres to raise the water a millimetre over one grid point's
/// ground (10 by 10 m).
pub const ML_PER_MM: i64 = (CELL_MM / 1000) * (CELL_MM / 1000) * 1000;
/// `Closure::brook` for water standing in a hollow.
pub const HOLLOW: u32 = u32::MAX;
/// Ways are looked at every this many mm along.
const SAMPLE_MM: i64 = 5_000;

/// Water held in one hollow (keyed by the hollow's lowest grid point).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub key: u32,
    pub ml: i64,
}
persist_struct!(Held { key, ml });

/// Water standing in hollows (saved).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ponds {
    /// Sorted by key; none empty.
    pub held: Vec<Held>,
    /// Rain that ran into hollows, soaked away and spilled over their rims
    /// (ml, since the first).
    pub in_ml: i64,
    pub soaked_ml: i64,
    pub spilled_ml: i64,
    /// Brook water left in hollows it came over the top of its valley into.
    pub flood_ml: i64,
}
persist_struct!(Ponds {
    held,
    in_ml,
    soaked_ml,
    spilled_ml,
    flood_ml
});

pub(crate) fn wanted(w: &World) -> bool {
    w.ponds != Ponds::default()
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.ponds);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Ponds, DecodeError> {
    let p: Ponds = Dec::new(s).get()?;
    if p.held.windows(2).any(|h| h[0].key >= h[1].key) || p.held.iter().any(|h| h.ml <= 0) {
        return Err(DecodeError("ponds out of order or empty".into()));
    }
    Ok(p)
}

/// A hollow in the ground with no way out (worked out from the ground;
/// never saved).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hollow {
    /// Its lowest grid point (the lowest index among equals).
    pub key: u32,
    pub at: PosMm,
    pub floor_mm: i64,
    /// Water rising past this spills over its lowest rim.
    pub spill_mm: i64,
    /// Its grid points, lowest first, and their heights.
    pub cells: Vec<u32>,
    pub ground: Vec<i64>,
    /// Land draining into it (itself included), m².
    pub catch_m2: i64,
    /// Corners of the box round its grid points.
    pub lo: PosMm,
    pub hi: PosMm,
}

impl Hollow {
    /// Water it holds when full to its rim, ml.
    pub fn capacity_ml(&self) -> i64 {
        self.ground
            .iter()
            .map(|g| (self.spill_mm - g).max(0) * ML_PER_MM)
            .sum()
    }

    /// The level `ml` of water stands at (None: too little to stand).
    pub fn level_for(&self, ml: i64) -> Option<i64> {
        if ml <= 0 || self.ground.is_empty() {
            return None;
        }
        let mut sum: i128 = 0;
        for (k, g) in self.ground.iter().enumerate() {
            sum += *g as i128;
            let n = k as i128 + 1;
            let l = ((ml as i128 / ML_PER_MM as i128 + sum) / n) as i64;
            let next = self
                .ground
                .get(k + 1)
                .copied()
                .unwrap_or(self.spill_mm)
                .min(self.spill_mm);
            if l <= next {
                return (l > self.floor_mm).then_some(l);
            }
        }
        Some(self.spill_mm)
    }

    /// Water it holds standing at this level, ml.
    pub fn ml_at(&self, level: i64) -> i64 {
        let level = level.min(self.spill_mm);
        self.ground
            .iter()
            .map(|g| (level - g).max(0) * ML_PER_MM)
            .sum()
    }

    /// Grid points under water at this level.
    pub fn wet_points(&self, level: i64) -> usize {
        self.ground.partition_point(|g| *g < level)
    }
}

/// A way that runs through a hollow, and its lowest point there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PondWay {
    pub edge: EdgeId,
    pub hollow: u32,
    pub low_mm: i64,
}

/// How the water sees the land (worked out from the ground and the
/// brooks; never saved).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lie {
    pub hollows: Vec<Hollow>,
    /// Per grid point: its hollow's index + 1 (0: none).
    pub cell: Vec<u32>,
    /// Per grid point: the brook whose valley it is in, + 1 (0: none).
    pub valley: Vec<u32>,
    /// Per grid point outside every valley: the nearest brook + 1 (0: no
    /// brook), and that brook's bed abreast of it (mm above sea level).
    pub nearest: Vec<u32>,
    pub bed: Vec<i32>,
    /// Per hollow: the level its water stands at now.
    pub level: Vec<Option<i64>>,
    pub ways: Vec<PondWay>,
    /// Per grid point: the brook (+ 1) whose water stands on it beyond the
    /// top of the valley (empty while none does).
    pub brim: Vec<u32>,
    /// Brooks over the top of their valley now.
    pub brim_brooks: Vec<u32>,
}

impl World {
    /// The grid point at or below-left of `p`, and the four round it.
    fn four_round(&self, p: PosMm) -> Option<[usize; 4]> {
        let g = &self.terrain.grid;
        if g.nx < 2 || g.ny < 2 {
            return None;
        }
        let ix = (p.x - g.x0).div_euclid(CELL_MM);
        let iy = (p.y - g.y0).div_euclid(CELL_MM);
        if ix < 0 || iy < 0 || ix + 1 >= g.nx as i64 || iy + 1 >= g.ny as i64 {
            return None;
        }
        let (ix, iy) = (ix as usize, iy as usize);
        Some([
            g.idx(ix, iy),
            g.idx(ix + 1, iy),
            g.idx(ix, iy + 1),
            g.idx(ix + 1, iy + 1),
        ])
    }

    /// Work out the hollows, the valleys and the nearest brooks again
    /// (after the land is shaped or reshaped, and after loading), and keep
    /// the water held in hollows that are still there.
    pub(crate) fn lie_rebuild(&mut self) {
        let Some(r) = self.terrain.recipe.clone() else {
            self.lie = Lie::default();
            return;
        };
        let g = &self.terrain.grid;
        let n = g.len();
        let (nx, ny) = (g.nx, g.ny);
        let mut ground = vec![0i64; n];
        let mut valley = vec![0u32; n];
        let mut nearest = vec![0u32; n];
        let mut bed = vec![0i32; n];
        for iy in 0..ny {
            for ix in 0..nx {
                let i = g.idx(ix, iy);
                let p = g.pos(ix, iy);
                let near = near_each(&self.water.brooks, p);
                let mut best: Option<(i64, usize)> = None;
                for nb in &near {
                    let b = &self.water.brooks[nb.brook];
                    if let Some(up) = b.ground_at(nb.off_mm) {
                        let v = crate::terrain::bed_mm(b, r.datum_mm, nb.along_mm) + up;
                        if best.is_none_or(|(l, bi)| (v, nb.brook) < (l, bi)) {
                            best = Some((v, nb.brook));
                        }
                    }
                }
                match best {
                    Some((v, bi)) => {
                        ground[i] = v;
                        valley[i] = bi as u32 + 1;
                    }
                    None => {
                        ground[i] = g.at(ix, iy);
                        if let Some(nb) = near.iter().min_by_key(|n| (n.off_mm, n.brook)) {
                            let b = &self.water.brooks[nb.brook];
                            nearest[i] = nb.brook as u32 + 1;
                            bed[i] = crate::terrain::bed_mm(b, r.datum_mm, nb.along_mm) as i32;
                        }
                    }
                }
            }
        }
        // Priority flood from the valleys and the land's edge: the level
        // water must reach at each point before it can run away.
        let outlet = |i: usize| valley[i] != 0 || g.on_edge(i % nx, i / nx);
        let mut fill = ground.clone();
        let mut done: Vec<bool> = (0..n).map(outlet).collect();
        let mut heap: BinaryHeap<Reverse<(i64, usize)>> = (0..n)
            .filter(|i| done[*i])
            .map(|i| Reverse((ground[i], i)))
            .collect();
        let step = |i: usize, dx: i64, dy: i64| -> Option<usize> {
            let (jx, jy) = ((i % nx) as i64 + dx, (i / nx) as i64 + dy);
            (jx >= 0 && jy >= 0 && jx < nx as i64 && jy < ny as i64)
                .then(|| jy as usize * nx + jx as usize)
        };
        while let Some(Reverse((h, i))) = heap.pop() {
            for (dx, dy) in NEIGHBOURS {
                let Some(j) = step(i, dx, dy) else { continue };
                if done[j] {
                    continue;
                }
                done[j] = true;
                fill[j] = ground[j].max(h);
                heap.push(Reverse((fill[j], j)));
            }
        }
        // Hollows: points under their fill level, joined, at one level.
        let mut comp = vec![u32::MAX; n];
        let mut found: Vec<Hollow> = Vec::new();
        for s in 0..n {
            if fill[s] <= ground[s] || comp[s] != u32::MAX {
                continue;
            }
            let id = found.len() as u32;
            let mut cells = vec![s];
            comp[s] = id;
            let mut k = 0;
            while k < cells.len() {
                let i = cells[k];
                k += 1;
                for (dx, dy) in NEIGHBOURS {
                    let Some(j) = step(i, dx, dy) else { continue };
                    if comp[j] == u32::MAX && fill[j] > ground[j] && fill[j] == fill[s] {
                        comp[j] = id;
                        cells.push(j);
                    }
                }
            }
            cells.sort_by_key(|i| (ground[*i], *i));
            let (mut lo, mut hi) = (
                PosMm::new(i64::MAX, i64::MAX, 0),
                PosMm::new(i64::MIN, i64::MIN, 0),
            );
            for &i in &cells {
                let p = g.pos(i % nx, i / nx);
                lo = PosMm::new(lo.x.min(p.x), lo.y.min(p.y), 0);
                hi = PosMm::new(hi.x.max(p.x), hi.y.max(p.y), 0);
            }
            let key = cells[0];
            found.push(Hollow {
                key: key as u32,
                at: g.pos(key % nx, key / nx),
                floor_mm: ground[key],
                spill_mm: fill[s],
                ground: cells.iter().map(|i| ground[*i]).collect(),
                cells: cells.iter().map(|i| *i as u32).collect(),
                catch_m2: 0,
                lo,
                hi,
            });
        }
        // Keep the ones deep enough to hold water.
        let mut keep: Vec<Option<u32>> = vec![None; found.len()];
        let mut hollows = Vec::new();
        for (k, h) in found.into_iter().enumerate() {
            if h.spill_mm - h.floor_mm >= MIN_HOLLOW_MM {
                keep[k] = Some(hollows.len() as u32);
                hollows.push(h);
            }
        }
        let mut cell = vec![0u32; n];
        for i in 0..n {
            if comp[i] != u32::MAX {
                if let Some(h) = keep[comp[i] as usize] {
                    cell[i] = h + 1;
                }
            }
        }
        // The land draining to each: the steepest way down, point to point,
        // until it reaches a valley, the edge or the bottom of a hollow.
        let mut end: Vec<u32> = vec![u32::MAX; n];
        let mut path = Vec::new();
        for s in 0..n {
            let mut i = s;
            path.clear();
            let found = loop {
                if end[i] != u32::MAX {
                    break end[i];
                }
                path.push(i);
                if outlet(i) {
                    break 0;
                }
                let mut best: Option<usize> = None;
                for (dx, dy) in NEIGHBOURS {
                    let Some(j) = step(i, dx, dy) else { continue };
                    if ground[j] < ground[i] && best.is_none_or(|b| ground[j] < ground[b]) {
                        best = Some(j);
                    }
                }
                match best {
                    Some(j) => i = j,
                    None => break cell[i],
                }
            };
            for &k in &path {
                end[k] = found;
            }
        }
        let cell_m2 = (CELL_MM / 1000) * (CELL_MM / 1000);
        for &e in &end {
            if e != 0 && e != u32::MAX {
                hollows[e as usize - 1].catch_m2 += cell_m2;
            }
        }
        // The water held: into whichever hollow its old lowest point is in
        // now (none: it has drained away), no more than it holds.
        let old = std::mem::take(&mut self.ponds.held);
        let mut held: Vec<Held> = Vec::new();
        for h in old {
            let Some(&c) = cell.get(h.key as usize) else {
                continue;
            };
            if c == 0 {
                continue;
            }
            let hol = &hollows[c as usize - 1];
            match held.iter_mut().find(|x| x.key == hol.key) {
                Some(x) => x.ml += h.ml,
                None => held.push(Held {
                    key: hol.key,
                    ml: h.ml,
                }),
            }
        }
        for x in held.iter_mut() {
            let i = cell[x.key as usize] as usize - 1;
            x.ml = x.ml.min(hollows[i].capacity_ml());
        }
        held.retain(|x| x.ml > 0);
        held.sort_by_key(|x| x.key);
        self.ponds.held = held;
        self.lie = Lie {
            hollows,
            cell,
            valley,
            nearest,
            bed,
            level: Vec::new(),
            ways: Vec::new(),
            brim: Vec::new(),
            brim_brooks: Vec::new(),
        };
        self.pond_levels();
        self.pond_ways();
        self.brim_update();
    }

    /// Is water standing in a hollow, or beyond the top of a valley, now?
    pub fn ground_water_standing(&self) -> bool {
        self.lie.level.iter().any(|l| l.is_some()) || !self.lie.brim_brooks.is_empty()
    }

    /// Water held in the hollow with this key, ml.
    pub fn held_ml(&self, key: u32) -> i64 {
        self.ponds
            .held
            .binary_search_by_key(&key, |h| h.key)
            .map(|i| self.ponds.held[i].ml)
            .unwrap_or(0)
    }

    fn pond_levels(&mut self) {
        self.lie.level = self
            .lie
            .hollows
            .iter()
            .map(|h| h.level_for(self.held_ml(h.key)))
            .collect();
    }

    /// The ways through each hollow (after the map or the ground changes).
    pub(crate) fn pond_ways(&mut self) {
        let mut v = Vec::new();
        if !self.lie.hollows.is_empty() {
            for e in &self.graph.edges {
                if e.removed || e.kind == crate::geo::EdgeKind::Stair {
                    continue;
                }
                let raised = e
                    .road
                    .and_then(|r| self.roads.get(r.index()))
                    .is_some_and(|r| r.raised);
                if raised {
                    continue;
                }
                let (a, c) = (
                    flat(self.graph.node(e.a).pos),
                    flat(self.graph.node(e.b).pos),
                );
                for (hi, h) in self.lie.hollows.iter().enumerate() {
                    if a.x.max(c.x) < h.lo.x - CELL_MM
                        || a.x.min(c.x) > h.hi.x + CELL_MM
                        || a.y.max(c.y) < h.lo.y - CELL_MM
                        || a.y.min(c.y) > h.hi.y + CELL_MM
                    {
                        continue;
                    }
                    let k = (a.dist_mm(c) / SAMPLE_MM).clamp(1, 2_000);
                    let low = (0..=k)
                        .map(|s| a.lerp(c, s, k))
                        .filter(|p| {
                            self.four_round(*p).is_some_and(|f| {
                                f.iter().any(|i| self.lie.cell[*i] == hi as u32 + 1)
                            })
                        })
                        .map(|p| self.terrain.grid.land(p.x, p.y))
                        .min();
                    if let Some(low) = low {
                        v.push(PondWay {
                            edge: e.id,
                            hollow: hi as u32,
                            low_mm: low,
                        });
                    }
                }
            }
        }
        self.lie.ways = v;
    }

    /// Water standing in a hollow at `p` now, mm (0: dry).
    pub fn pond_at(&self, p: PosMm) -> i64 {
        if self.lie.hollows.is_empty() {
            return 0;
        }
        let Some(f) = self.four_round(p) else {
            return 0;
        };
        let land = self.terrain.grid.land(p.x, p.y);
        f.iter()
            .filter_map(|i| {
                let c = self.lie.cell[*i];
                (c != 0).then(|| self.lie.level[c as usize - 1])?
            })
            .map(|l| l - land)
            .max()
            .unwrap_or(0)
            .max(0)
    }

    /// Water from brook `bi` standing on the land beyond the top of its
    /// valley at `p`, mm (0: none, or `p` is in a valley).
    pub(crate) fn brim_from(&self, bi: usize, p: PosMm) -> i64 {
        if self.lie.brim.is_empty() {
            return 0;
        }
        let Some(f) = self.four_round(p) else {
            return 0;
        };
        if !f.iter().any(|i| self.lie.brim[*i] == bi as u32 + 1) {
            return 0;
        }
        let Some(r) = &self.terrain.recipe else {
            return 0;
        };
        let Some(nb) = near_each(&self.water.brooks, p)
            .into_iter()
            .find(|n| n.brook == bi)
        else {
            return 0;
        };
        let b = &self.water.brooks[bi];
        if self.held_back(bi, p, b.depth_mm) {
            return 0;
        }
        let level = crate::terrain::bed_mm(b, r.datum_mm, nb.along_mm) + b.depth_mm;
        (level - self.terrain.grid.land(p.x, p.y)).max(0)
    }

    /// Where each brook over the top of its valley stands on the land
    /// beyond now (after the water moves or the ground changes).
    pub(crate) fn brim_update(&mut self) {
        let over: Vec<usize> = self
            .water
            .brooks
            .iter()
            .enumerate()
            .filter(|(_, b)| b.depth_mm > b.plain_mm())
            .map(|(i, _)| i)
            .collect();
        let was = std::mem::take(&mut self.lie.brim_brooks);
        self.lie.brim.clear();
        if over.is_empty() || self.lie.valley.is_empty() {
            for bi in was {
                let name = self.water.brooks[bi as usize].name.clone();
                self.log(format!(
                    "{name} is back inside its valley (the water is going down)"
                ));
            }
            return;
        }
        let g = &self.terrain.grid;
        let (nx, ny) = (g.nx, g.ny);
        let n = g.len();
        let mut brim = vec![0u32; n];
        let mut now = Vec::new();
        for &bi in &over {
            let tag = bi as u32 + 1;
            let depth = self.water.brooks[bi].depth_mm;
            // Below the brook's water here, and not behind a flood defence
            // that holds it.
            let under = |i: usize| {
                self.lie.nearest[i] == tag
                    && (g.h[i] as i64) < self.lie.bed[i] as i64 + depth
                    && !self.held_back(bi, g.pos(i % nx, i / nx), depth)
            };
            let mut queue: Vec<usize> = Vec::new();
            for (i, &b) in brim.iter().enumerate() {
                if b != 0 || !under(i) {
                    continue;
                }
                let (ix, iy) = ((i % nx) as i64, (i / nx) as i64);
                let by_valley = NEIGHBOURS.iter().any(|(dx, dy)| {
                    let (jx, jy) = (ix + dx, iy + dy);
                    jx >= 0
                        && jy >= 0
                        && jx < nx as i64
                        && jy < ny as i64
                        && self.lie.valley[jy as usize * nx + jx as usize] == tag
                });
                if by_valley {
                    queue.push(i);
                }
            }
            for &i in &queue {
                brim[i] = tag;
            }
            let mut k = 0;
            while k < queue.len() {
                let i = queue[k];
                k += 1;
                let (ix, iy) = ((i % nx) as i64, (i / nx) as i64);
                for (dx, dy) in NEIGHBOURS {
                    let (jx, jy) = (ix + dx, iy + dy);
                    if jx < 0 || jy < 0 || jx >= nx as i64 || jy >= ny as i64 {
                        continue;
                    }
                    let j = jy as usize * nx + jx as usize;
                    if brim[j] == 0 && under(j) {
                        brim[j] = tag;
                        queue.push(j);
                    }
                }
            }
            if !queue.is_empty() {
                now.push(bi as u32);
            }
        }
        for &bi in &now {
            if !was.contains(&bi) {
                let b = &self.water.brooks[bi as usize];
                let msg = format!(
                    "{} has come over the top of its valley: {} deep, its water spreading onto the land beyond",
                    b.name,
                    fmt_m(b.depth_mm)
                );
                self.log(msg);
            }
        }
        for &bi in &was {
            if !now.contains(&bi) {
                let name = self.water.brooks[bi as usize].name.clone();
                self.log(format!(
                    "{name} is back inside its valley (the water is going down)"
                ));
            }
        }
        if !now.is_empty() {
            // Hollows the brook has come into fill to its level (and keep
            // that water when it goes down).
            for hi in 0..self.lie.hollows.len() {
                let h = &self.lie.hollows[hi];
                let Some(&c) = h.cells.iter().find(|c| brim[**c as usize] != 0) else {
                    continue;
                };
                // The brook's level abreast of the point it came in at (that
                // point's bed is this brook's: it is the nearest there).
                let bi = brim[c as usize] as usize - 1;
                let level = self.lie.bed[c as usize] as i64 + self.water.brooks[bi].depth_mm;
                let want = h.ml_at(level);
                let key = h.key;
                let had = self.held_ml(key);
                if want > had {
                    self.ponds.flood_ml += want - had;
                    match self.ponds.held.binary_search_by_key(&key, |x| x.key) {
                        Ok(i) => self.ponds.held[i].ml = want,
                        Err(i) => self.ponds.held.insert(i, Held { key, ml: want }),
                    }
                    self.lie.level[hi] = self.lie.hollows[hi].level_for(want);
                }
            }
            self.lie.brim = brim;
        }
        self.lie.brim_brooks = now;
    }

    /// Half an hour (`dt` ticks) of water into and out of the hollows,
    /// with `um` drained off the land.
    pub(crate) fn ponds_step(&mut self, um: i64, dt: Tick) {
        if self.lie.hollows.is_empty() {
            return;
        }
        let um = um.max(0);
        let mut notes = Vec::new();
        for hi in 0..self.lie.hollows.len() {
            let h = &self.lie.hollows[hi];
            let was = self.lie.level[hi];
            let had = self.held_ml(h.key);
            let came = um * h.catch_m2;
            let mut ml = had + came;
            let wet = h.level_for(ml).map_or(0, |l| h.wet_points(l)) as i64;
            let soak =
                (SOAK_MM_PER_DAY * ML_PER_MM * wet * dt as i64 / TICKS_PER_DAY as i64).min(ml);
            ml -= soak;
            let cap = h.capacity_ml();
            let spilled = (ml - cap).max(0);
            ml -= spilled;
            let level = h.level_for(ml);
            let (key, at) = (h.key, h.at);
            match (was.is_some(), level.is_some()) {
                (false, true) => notes.push(format!(
                    "Rain water is gathering in the hollow at ({}, {})",
                    at.x / 1000,
                    at.y / 1000
                )),
                (true, false) => notes.push(format!(
                    "The hollow at ({}, {}) has dried out",
                    at.x / 1000,
                    at.y / 1000
                )),
                _ => {}
            }
            if spilled > 0 && had < cap {
                notes.push(format!(
                    "The hollow at ({}, {}) is full and spilling over",
                    at.x / 1000,
                    at.y / 1000
                ));
            }
            self.ponds.in_ml += came;
            self.ponds.soaked_ml += soak;
            self.ponds.spilled_ml += spilled;
            match self.ponds.held.binary_search_by_key(&key, |x| x.key) {
                Ok(i) if ml > 0 => self.ponds.held[i].ml = ml,
                Ok(i) => {
                    self.ponds.held.remove(i);
                }
                Err(i) if ml > 0 => self.ponds.held.insert(i, Held { key, ml }),
                Err(_) => {}
            }
            self.lie.level[hi] = level;
        }
        for n in notes {
            self.log(n);
        }
    }

    /// Water standing on each way through a hollow, and on ways beyond the
    /// top of a valley: (way, brook or [`HOLLOW`], mm).
    pub(crate) fn ground_water_ways(&self) -> Vec<(EdgeId, u32, i64)> {
        let mut v: Vec<(EdgeId, u32, i64)> = Vec::new();
        for w in &self.lie.ways {
            if let Some(l) = self.lie.level[w.hollow as usize] {
                if l > w.low_mm {
                    v.push((w.edge, HOLLOW, l - w.low_mm));
                }
            }
        }
        if !self.lie.brim_brooks.is_empty() {
            for e in &self.graph.edges {
                if e.removed || e.kind == crate::geo::EdgeKind::Stair {
                    continue;
                }
                let raised = e
                    .road
                    .and_then(|r| self.roads.get(r.index()))
                    .is_some_and(|r| r.raised);
                if raised {
                    continue;
                }
                let (a, c) = (
                    flat(self.graph.node(e.a).pos),
                    flat(self.graph.node(e.b).pos),
                );
                let k = (a.dist_mm(c) / SAMPLE_MM).clamp(1, 2_000);
                for &bi in &self.lie.brim_brooks {
                    let over = (0..=k)
                        .map(|s| a.lerp(c, s, k))
                        .map(|p| self.brim_from(bi as usize, p))
                        .max()
                        .unwrap_or(0);
                    if over > 0 {
                        v.push((e.id, bi, over));
                    }
                }
            }
        }
        v
    }

    /// Ponds standing now, for the panel.
    pub fn pond_lines(&self) -> Vec<String> {
        let mut v = Vec::new();
        for (i, h) in self.lie.hollows.iter().enumerate() {
            if let Some(l) = self.lie.level[i] {
                v.push(format!(
                    "Hollow at ({}, {}): water {} deep over {} m², {} m³ ({}% full)",
                    h.at.x / 1000,
                    h.at.y / 1000,
                    fmt_m(l - h.floor_mm),
                    h.wet_points(l) as i64 * (CELL_MM / 1000) * (CELL_MM / 1000),
                    self.held_ml(h.key) / 1_000_000,
                    self.held_ml(h.key) * 100 / h.capacity_ml().max(1)
                ));
            }
        }
        let dry = self.lie.level.iter().filter(|l| l.is_none()).count();
        if dry > 0 {
            v.push(format!(
                "{dry} dry hollow{} with no way out: rain will gather there",
                if dry == 1 { "" } else { "s" }
            ));
        }
        v
    }

    pub(crate) fn pond_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        let p = &self.ponds;
        let held: i64 = p.held.iter().map(|h| h.ml).sum();
        if p.held.iter().any(|h| h.ml <= 0) {
            v.push("a hollow holds no water but is listed".into());
        }
        if self.shaped() && p.in_ml + p.flood_ml - p.soaked_ml - p.spilled_ml < held {
            v.push("more water in the hollows than ever ran in".into());
        }
        for h in &p.held {
            match self.lie.cell.get(h.key as usize) {
                Some(&c) if c != 0 => {
                    let hol = &self.lie.hollows[c as usize - 1];
                    if hol.key != h.key || h.ml > hol.capacity_ml() {
                        v.push(format!(
                            "water held at point {} does not fit its hollow",
                            h.key
                        ));
                    }
                }
                _ => v.push(format!("water held at point {} with no hollow", h.key)),
            }
        }
        v
    }
}

#[cfg(test)]
#[path = "ponds_tests.rs"]
mod ponds_tests;
