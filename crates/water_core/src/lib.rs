//! Water R&D (Rowan's directive, December 2026): the gameplay side of water.
//!
//! An **active hydraulic zone** (tier 4 in the proposed architecture): a
//! square grid of cells over a bed, moving water between neighbours with the
//! "virtual pipes" shallow-water scheme (O'Brien and Hodgins 1995; Mei, Decaudin
//! and Hu 2007), written entirely in integers so it is bit-for-bit the same on
//! every machine, and so water is never created or lost: every micrometre that
//! leaves one cell arrives in another, enters at a source or leaves at an
//! outlet, and the budget is checked exactly.
//!
//! This crate is isolated research. Nothing in the game or the simulation uses
//! it. It has no dependencies and no floating point in its state or its step.
//!
//! Units: positions in cells, sizes in millimetres, heights and depths in
//! micrometres (µm), time in milliseconds. A flux is the depth (µm) of water
//! that one step moves out of a cell through one face.

pub mod scenes;

/// Faces, in the order the flux arrays use.
pub const EAST: usize = 0; // +x
pub const WEST: usize = 1; // -x
pub const SOUTH: usize = 2; // +z (downstream in the benchmark scenes)
pub const NORTH: usize = 3; // -z

/// g = 9.80665 m/s², as a fraction.
const G_NUM: i64 = 980_665;
const G_DEN: i64 = 100_000;

/// Save format version (`to_bytes`).
pub const SAVE_VERSION: u32 = 1;

/// An outlet: water leaves the zone through a cell face as if the far side
/// stood at `level_um` (a weir crest, a downstream river, the sea).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outlet {
    pub cell: u32,
    pub level_um: i64,
}

/// A source: water enters a cell every step (a spring, an upstream river).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Source {
    pub cell: u32,
    pub um_per_step: i64,
}

/// Where the water went since the zone was made (µm summed over cells; one
/// unit is a µm deep over one cell).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Budget {
    pub initial: i64,
    pub added: i64,
    pub removed: i64,
    pub stored: i64,
}

impl Budget {
    /// Zero when no water was made or lost (always, by construction).
    pub fn residual(&self) -> i64 {
        self.initial + self.added - self.removed - self.stored
    }
}

/// An active hydraulic zone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Zone {
    pub nx: u32,
    pub nz: u32,
    pub dx_mm: i64,
    pub dt_ms: i64,
    /// dt² g / dx as a Q16 fraction: how much a 1 µm surface difference
    /// adds to a face's flux in one step.
    k_q16: i64,
    /// How much of last step's flux a face keeps (Q16): bed friction.
    keep_q16: i64,
    pub bed_um: Vec<i64>,
    pub depth_um: Vec<i64>,
    /// Out-fluxes, one array per face.
    flux: [Vec<i64>; 4],
    /// Walls on each cell's east and south faces (a wall on the east face of
    /// one cell is the west face of the next).
    wall_e: Vec<bool>,
    wall_s: Vec<bool>,
    pub outlets: Vec<Outlet>,
    outlet_flux: Vec<i64>,
    pub sources: Vec<Source>,
    /// Rain on every cell, µm an hour (0: dry). Whole micrometres fall each
    /// step; the remainder is carried to the next, so none is lost.
    pub rain_um_per_h: i64,
    rain_carry: i64,
    /// Soaks into the ground or evaporates, µm a step from wet cells.
    pub loss_um_per_step: i64,
    pub steps: u64,
    budget: Budget,
}

impl Zone {
    /// A dry zone over a flat bed at 0. `keep` is the share of a face's flux
    /// kept from one step to the next, in thousandths (995: a smooth bed).
    pub fn new(nx: u32, nz: u32, dx_mm: i64, dt_ms: i64, keep_permille: i64) -> Zone {
        assert!(nx >= 2 && nz >= 2, "zone too small");
        assert!(dx_mm > 0 && dt_ms > 0 && (0..=1000).contains(&keep_permille));
        let n = (nx * nz) as usize;
        // k = dt² g / dx, with dt and dx in seconds and metres.
        let k_q16 = dt_ms * dt_ms * G_NUM * 65_536 / (dx_mm * 1_000 * G_DEN);
        Zone {
            nx,
            nz,
            dx_mm,
            dt_ms,
            k_q16,
            keep_q16: keep_permille * 65_536 / 1000,
            bed_um: vec![0; n],
            depth_um: vec![0; n],
            flux: [vec![0; n], vec![0; n], vec![0; n], vec![0; n]],
            wall_e: vec![false; n],
            wall_s: vec![false; n],
            outlets: Vec::new(),
            outlet_flux: Vec::new(),
            sources: Vec::new(),
            rain_um_per_h: 0,
            rain_carry: 0,
            loss_um_per_step: 0,
            steps: 0,
            budget: Budget::default(),
        }
    }

    pub fn len(&self) -> usize {
        self.depth_um.len()
    }

    pub fn is_empty(&self) -> bool {
        self.depth_um.is_empty()
    }

    pub fn idx(&self, x: u32, z: u32) -> usize {
        (z * self.nx + x) as usize
    }

    /// The deepest water this step and grid can carry without the step
    /// outrunning the waves (Courant number 1), µm.
    pub fn stable_depth_um(&self) -> i64 {
        // c = sqrt(g h) <= dx / dt  =>  h <= (dx/dt)² / g
        let v_mm_ms = self.dx_mm * 1000 / self.dt_ms; // µm per ms = mm/s
        let v = v_mm_ms as i128; // mm/s
        (v * v * G_DEN as i128 / (G_NUM as i128 * 1000) * 1000) as i64
    }

    /// Call after placing the first water: records what the budget starts from.
    pub fn start_budget(&mut self) {
        let s = self.stored();
        self.budget = Budget {
            initial: s,
            added: 0,
            removed: 0,
            stored: s,
        };
    }

    pub fn stored(&self) -> i64 {
        self.depth_um.iter().sum()
    }

    pub fn budget(&self) -> Budget {
        Budget {
            stored: self.stored(),
            ..self.budget
        }
    }

    /// Volume in litres of `um_cells` (µm over one cell).
    pub fn litres(&self, um_cells: i64) -> i64 {
        // µm × mm² = 1e-6 m × 1e-6 m² = 1e-12 m³ = 1e-9 litres
        (um_cells as i128 * self.dx_mm as i128 * self.dx_mm as i128 / 1_000_000_000) as i64
    }

    pub fn add_outlet(&mut self, cell: usize, level_um: i64) {
        self.outlets.push(Outlet {
            cell: cell as u32,
            level_um,
        });
        self.outlet_flux.push(0);
    }

    pub fn add_source(&mut self, cell: usize, um_per_step: i64) {
        self.sources.push(Source {
            cell: cell as u32,
            um_per_step,
        });
    }

    /// Put a wall (a weir, a lock gate, a flood wall) on a cell face.
    pub fn set_wall(&mut self, x: u32, z: u32, face: usize, on: bool) {
        match face {
            EAST if x + 1 < self.nx => {
                let i = self.idx(x, z);
                self.wall_e[i] = on
            }
            WEST if x > 0 => {
                let i = self.idx(x - 1, z);
                self.wall_e[i] = on
            }
            SOUTH if z + 1 < self.nz => {
                let i = self.idx(x, z);
                self.wall_s[i] = on
            }
            NORTH if z > 0 => {
                let i = self.idx(x, z - 1);
                self.wall_s[i] = on
            }
            _ => {}
        }
    }

    /// Change the ground under a rectangle (inclusive). The water standing
    /// there keeps its depth (it is lifted or lowered with the ground, so no
    /// water appears or vanishes) and the faces of the edited cells start
    /// still, so the edit cannot fire a jet from stale momentum.
    pub fn set_bed_rect(&mut self, x0: u32, z0: u32, x1: u32, z1: u32, bed_um: i64) {
        for z in z0..=z1.min(self.nz - 1) {
            for x in x0..=x1.min(self.nx - 1) {
                let i = self.idx(x, z);
                self.bed_um[i] = bed_um;
                for f in &mut self.flux {
                    f[i] = 0;
                }
            }
        }
    }

    /// Is there a wall on this cell's east face?
    pub fn wall_east(&self, i: usize) -> bool {
        self.wall_e[i]
    }

    /// Is there a wall on this cell's south face?
    pub fn wall_south(&self, i: usize) -> bool {
        self.wall_s[i]
    }

    /// The surface height (bed plus water), µm.
    pub fn surface_um(&self, i: usize) -> i64 {
        self.bed_um[i] + self.depth_um[i]
    }

    /// Advance one step.
    pub fn step(&mut self) {
        let (nx, nz) = (self.nx as usize, self.nz as usize);
        let (k, keep) = (self.k_q16, self.keep_q16);
        // 1. Sources and rain arrive.
        let mut added = 0;
        for s in &self.sources {
            self.depth_um[s.cell as usize] += s.um_per_step;
            added += s.um_per_step;
        }
        if self.rain_um_per_h > 0 {
            self.rain_carry += self.rain_um_per_h * self.dt_ms;
            let fall = self.rain_carry / 3_600_000;
            self.rain_carry -= fall * 3_600_000;
            if fall > 0 {
                for d in &mut self.depth_um {
                    *d += fall;
                }
                added += fall * self.depth_um.len() as i64;
            }
        }
        // 2. Each face's flux: last step's (less friction) plus the push
        // of the surface difference, never negative. Out-of-zone faces and
        // walls carry nothing.
        for z in 0..nz {
            for x in 0..nx {
                let i = z * nx + x;
                let h = self.depth_um[i];
                if h == 0 {
                    for f in &mut self.flux {
                        f[i] = 0;
                    }
                    continue;
                }
                let s = self.bed_um[i] + h;
                let face = |open: bool, j: usize, old: i64| -> i64 {
                    if !open {
                        return 0;
                    }
                    let dh = s - (self.bed_um[j] + self.depth_um[j]);
                    (((old * keep) >> 16) + ((k * dh) >> 16)).max(0)
                };
                let e = face(x + 1 < nx && !self.wall_e[i], i + 1, self.flux[EAST][i]);
                let w = face(
                    x > 0 && !self.wall_e[i.wrapping_sub(1)],
                    i.wrapping_sub(1),
                    self.flux[WEST][i],
                );
                let so = face(z + 1 < nz && !self.wall_s[i], i + nx, self.flux[SOUTH][i]);
                let no = face(
                    z > 0 && !self.wall_s[i.wrapping_sub(nx)],
                    i.wrapping_sub(nx),
                    self.flux[NORTH][i],
                );
                let mut f = [e, w, so, no];
                let sum: i64 = f.iter().sum();
                // A cell cannot send more than it holds (outlets are scaled
                // with the rest below, after their own flux is known).
                if sum > h {
                    for v in &mut f {
                        *v = (*v as i128 * h as i128 / sum as i128) as i64;
                    }
                }
                for d in 0..4 {
                    self.flux[d][i] = f[d];
                }
            }
        }
        // 3. Outlets: water leaves as if the far side stood at their level.
        let mut removed = 0;
        for (o, out) in self.outlets.iter().zip(self.outlet_flux.iter_mut()) {
            let i = o.cell as usize;
            let h = self.depth_um[i];
            let dh = self.bed_um[i] + h - o.level_um;
            let mut f = (((*out * keep) >> 16) + ((k * dh) >> 16)).max(0);
            let sent: i64 = (0..4).map(|d| self.flux[d][i]).sum();
            if sent + f > h {
                // Share what there is: the outlet gets the remainder.
                f = (h - sent).max(0);
            }
            *out = f;
        }
        // 4. Move the water. Every flux leaves one cell and enters another.
        let mut next = self.depth_um.clone();
        for z in 0..nz {
            for x in 0..nx {
                let i = z * nx + x;
                let mut d = next[i];
                d -= self.flux[EAST][i]
                    + self.flux[WEST][i]
                    + self.flux[SOUTH][i]
                    + self.flux[NORTH][i];
                if x > 0 {
                    d += self.flux[EAST][i - 1];
                }
                if x + 1 < nx {
                    d += self.flux[WEST][i + 1];
                }
                if z > 0 {
                    d += self.flux[SOUTH][i - nx];
                }
                if z + 1 < nz {
                    d += self.flux[NORTH][i + nx];
                }
                next[i] = d;
            }
        }
        for (o, f) in self.outlets.iter().zip(&self.outlet_flux) {
            next[o.cell as usize] -= *f;
            removed += *f;
        }
        // 5. Losses to the ground.
        if self.loss_um_per_step > 0 {
            for d in &mut next {
                let l = (*d).min(self.loss_um_per_step);
                *d -= l;
                removed += l;
            }
        }
        debug_assert!(next.iter().all(|&d| d >= 0), "negative depth");
        self.depth_um = next;
        self.budget.added += added;
        self.budget.removed += removed;
        self.steps += 1;
    }

    /// Mean flow through a cell this step (m/s, x then z), for drawing and
    /// for floating things only (never fed back).
    pub fn velocity(&self, i: usize) -> (f32, f32) {
        let h = self.depth_um[i];
        if h < 1000 {
            return (0.0, 0.0);
        }
        let (nx, n) = (self.nx as usize, self.len());
        let x = i % nx;
        let inn = |j: Option<usize>, d: usize| j.map(|j| self.flux[d][j]).unwrap_or(0);
        let west = if x > 0 { Some(i - 1) } else { None };
        let east = if x + 1 < nx { Some(i + 1) } else { None };
        let north = if i >= nx { Some(i - nx) } else { None };
        let south = if i + nx < n { Some(i + nx) } else { None };
        let fx = (inn(west, EAST) - self.flux[WEST][i] + self.flux[EAST][i] - inn(east, WEST))
            as f32
            * 0.5;
        let fz = (inn(north, SOUTH) - self.flux[NORTH][i] + self.flux[SOUTH][i] - inn(south, NORTH))
            as f32
            * 0.5;
        let scale = self.dx_mm as f32 / (h as f32 * self.dt_ms as f32);
        (fx * scale, fz * scale)
    }

    /// A 64-bit FNV-1a hash of the whole state, for replay checks.
    pub fn hash(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut eat = |v: i64| {
            for b in v.to_le_bytes() {
                h ^= b as u64;
                h = h.wrapping_mul(0x0100_0000_01b3);
            }
        };
        for i in 0..self.len() {
            eat(self.bed_um[i]);
            eat(self.depth_um[i]);
            for f in &self.flux {
                eat(f[i]);
            }
            eat(self.wall_e[i] as i64 | (self.wall_s[i] as i64) << 1);
        }
        for f in &self.outlet_flux {
            eat(*f);
        }
        eat(self.steps as i64);
        eat(self.rain_um_per_h);
        eat(self.rain_carry);
        let b = self.budget;
        eat(b.initial);
        eat(b.added);
        eat(b.removed);
        h
    }

    /// Bytes for a save (little-endian, versioned). Sources, outlets and
    /// rain are part of the state.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut o = Vec::with_capacity(16 + self.len() * 57);
        o.extend_from_slice(b"ECWZ");
        o.extend_from_slice(&SAVE_VERSION.to_le_bytes());
        let mut put = |v: i64| o.extend_from_slice(&v.to_le_bytes());
        for v in [
            self.nx as i64,
            self.nz as i64,
            self.dx_mm,
            self.dt_ms,
            self.k_q16,
            self.keep_q16,
            self.rain_um_per_h,
            self.rain_carry,
            self.loss_um_per_step,
            self.steps as i64,
            self.budget.initial,
            self.budget.added,
            self.budget.removed,
            self.outlets.len() as i64,
            self.sources.len() as i64,
        ] {
            put(v);
        }
        for (o_, f) in self.outlets.iter().zip(&self.outlet_flux) {
            put(o_.cell as i64);
            put(o_.level_um);
            put(*f);
        }
        for s in &self.sources {
            put(s.cell as i64);
            put(s.um_per_step);
        }
        for i in 0..self.len() {
            put(self.bed_um[i]);
            put(self.depth_um[i]);
            for f in &self.flux {
                put(f[i]);
            }
        }
        for i in 0..self.len() {
            o.push(self.wall_e[i] as u8 | (self.wall_s[i] as u8) << 1);
        }
        o
    }

    pub fn from_bytes(b: &[u8]) -> Result<Zone, String> {
        if b.len() < 8 || &b[0..4] != b"ECWZ" {
            return Err("not a water zone".into());
        }
        let ver = u32::from_le_bytes(b[4..8].try_into().unwrap());
        if ver != SAVE_VERSION {
            return Err(format!(
                "water zone save version {ver}, expected {SAVE_VERSION}"
            ));
        }
        let mut at = 8;
        let mut get = || -> Result<i64, String> {
            let s = b.get(at..at + 8).ok_or("water zone save cut short")?;
            at += 8;
            Ok(i64::from_le_bytes(s.try_into().unwrap()))
        };
        let (nx, nz, dx_mm, dt_ms) = (get()? as u32, get()? as u32, get()?, get()?);
        let mut z = Zone::new(nx, nz, dx_mm, dt_ms, 0);
        z.k_q16 = get()?;
        z.keep_q16 = get()?;
        z.rain_um_per_h = get()?;
        z.rain_carry = get()?;
        z.loss_um_per_step = get()?;
        z.steps = get()? as u64;
        z.budget.initial = get()?;
        z.budget.added = get()?;
        z.budget.removed = get()?;
        let (no, ns) = (get()? as usize, get()? as usize);
        for _ in 0..no {
            let (cell, level_um, f) = (get()? as u32, get()?, get()?);
            z.outlets.push(Outlet { cell, level_um });
            z.outlet_flux.push(f);
        }
        for _ in 0..ns {
            let (cell, um_per_step) = (get()? as u32, get()?);
            z.sources.push(Source { cell, um_per_step });
        }
        for i in 0..z.len() {
            z.bed_um[i] = get()?;
            z.depth_um[i] = get()?;
            for face in z.flux.iter_mut() {
                face[i] = get()?;
            }
        }
        let walls = b.get(at..at + z.len()).ok_or("water zone save cut short")?;
        for (i, w) in walls.iter().enumerate() {
            z.wall_e[i] = w & 1 != 0;
            z.wall_s[i] = w & 2 != 0;
        }
        if at + z.len() != b.len() {
            return Err("water zone save has trailing bytes".into());
        }
        Ok(z)
    }

    /// Bytes of memory the state takes (for the benchmark report).
    pub fn memory_bytes(&self) -> usize {
        self.len() * (8 * 6 + 2) + self.outlets.len() * 24 + self.sources.len() * 16
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn basin(n: u32) -> Zone {
        let mut z = Zone::new(n, n, 1000, 100, 995);
        // A bowl: bed rises towards the edges.
        for zz in 0..n {
            for x in 0..n {
                let dx = x as i64 - n as i64 / 2;
                let dz = zz as i64 - n as i64 / 2;
                let i = z.idx(x, zz);
                z.bed_um[i] = (dx * dx + dz * dz) * 20_000;
            }
        }
        z
    }

    #[test]
    fn lake_at_rest_stays_at_rest() {
        let mut z = basin(32);
        for i in 0..z.len() {
            z.depth_um[i] = (2_000_000 - z.bed_um[i]).max(0);
        }
        z.start_budget();
        let before = z.depth_um.clone();
        for _ in 0..500 {
            z.step();
        }
        assert_eq!(z.depth_um, before, "a still lake must not move");
    }

    #[test]
    fn dam_break_conserves_water_exactly_and_never_goes_negative() {
        let mut z = Zone::new(64, 64, 1000, 100, 995);
        for zz in 0..64 {
            for x in 0..20 {
                let i = z.idx(x, zz);
                z.depth_um[i] = 2_000_000;
            }
        }
        z.start_budget();
        for _ in 0..3000 {
            z.step();
            assert_eq!(z.budget().residual(), 0);
        }
        assert!(z.depth_um.iter().all(|&d| d >= 0));
        // It spread out.
        let far = z.idx(60, 32);
        assert!(z.depth_um[far] > 0);
    }

    #[test]
    fn same_inputs_same_hash() {
        let run = || {
            let mut z = basin(48);
            let c = z.idx(24, 24);
            z.add_source(c, 5_000);
            let o = z.idx(47, 24);
            z.add_outlet(o, 0);
            z.rain_um_per_h = 50_000;
            z.loss_um_per_step = 1;
            z.start_budget();
            for s in 0..2000 {
                if s == 700 {
                    z.set_bed_rect(10, 10, 14, 30, 4_000_000);
                }
                if s == 1200 {
                    for zz in 0..48 {
                        z.set_wall(30, zz, EAST, true);
                    }
                }
                z.step();
            }
            assert_eq!(z.budget().residual(), 0);
            z.hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn save_round_trip_continues_identically() {
        let mut a = basin(24);
        let c = a.idx(12, 12);
        a.add_source(c, 20_000);
        a.add_outlet(a.idx(23, 12), 100_000);
        a.set_wall(5, 5, SOUTH, true);
        a.start_budget();
        for _ in 0..300 {
            a.step();
        }
        let mut b = Zone::from_bytes(&a.to_bytes()).unwrap();
        assert_eq!(a.hash(), b.hash());
        for _ in 0..300 {
            a.step();
            b.step();
        }
        assert_eq!(a.hash(), b.hash());
        assert!(Zone::from_bytes(&a.to_bytes()[..50]).is_err());
    }

    #[test]
    fn a_wall_holds_water_back() {
        let mut z = Zone::new(20, 4, 1000, 100, 995);
        for zz in 0..4 {
            z.set_wall(9, zz, EAST, true);
            for x in 0..10 {
                let i = z.idx(x, zz);
                z.depth_um[i] = 1_000_000;
            }
        }
        z.start_budget();
        for _ in 0..2000 {
            z.step();
        }
        for zz in 0..4 {
            for x in 10..20 {
                assert_eq!(z.depth_um[z.idx(x, zz)], 0);
            }
        }
    }

    #[test]
    fn stable_depth_matches_courant() {
        // 1 m cells, 0.1 s steps: c <= 10 m/s, h <= 100/9.80665 = 10.19 m.
        let z = Zone::new(4, 4, 1000, 100, 995);
        let h = z.stable_depth_um();
        assert!((10_150_000..10_250_000).contains(&h), "{h}");
    }
}
