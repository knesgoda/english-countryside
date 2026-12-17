//! The five benchmark places from Rowan's directive, as hydraulic zones.
//! Pure data and integer maths: the renderer and the headless benchmark build
//! exactly the same water.

use crate::{Zone, EAST, SOUTH};

/// How the water looks: optical type, chosen per place (the renderer maps it
/// to absorption and scattering; see `water_lab`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// Gin-clear chalk stream over flint gravel.
    Chalk,
    /// A lowland river carrying a little silt.
    River,
    /// A still woodland pond stained with leaf tannin.
    Peaty,
    /// A deep working river, greener and murkier.
    Navigable,
    /// Flood water: brown, full of soil.
    Flood,
}

/// Something that happens to a zone at a step (the stress test's script).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// Set the ground under a rectangle (inclusive), µm.
    Bed {
        x0: u32,
        z0: u32,
        x1: u32,
        z1: u32,
        bed_um: i64,
    },
    /// Walls on the east faces of cells x, z0..=z1 (on or off).
    WallEast {
        x: u32,
        z0: u32,
        z1: u32,
        on: bool,
    },
    /// Walls on the south faces of cells x0..=x1, z (on or off).
    WallSouth {
        z: u32,
        x0: u32,
        x1: u32,
        on: bool,
    },
    /// Rain on every cell, µm an hour.
    Rain(i64),
    Label(&'static str),
}

pub struct Scene {
    pub key: &'static str,
    pub name: &'static str,
    pub zone: Zone,
    pub look: Look,
    pub script: Vec<(u64, Event)>,
    /// Where the camera looks first (cell coordinates).
    pub focus: (u32, u32),
    /// Rocks, piers and other solid things standing in the water, as cell
    /// rectangles (the renderer draws them; the bed already holds them).
    pub solids: Vec<(u32, u32, u32, u32, i64)>,
}

impl Scene {
    /// Apply any script events for the zone's current step.
    pub fn run_script(&mut self) -> Vec<&'static str> {
        let mut said = Vec::new();
        let now = self.zone.steps;
        for (at, ev) in &self.script {
            if *at != now {
                continue;
            }
            match ev {
                Event::Bed {
                    x0,
                    z0,
                    x1,
                    z1,
                    bed_um,
                } => self.zone.set_bed_rect(*x0, *z0, *x1, *z1, *bed_um),
                Event::WallEast { x, z0, z1, on } => {
                    for z in *z0..=*z1 {
                        self.zone.set_wall(*x, z, EAST, *on);
                    }
                }
                Event::WallSouth { z, x0, x1, on } => {
                    for x in *x0..=*x1 {
                        self.zone.set_wall(x, *z, SOUTH, *on);
                    }
                }
                Event::Rain(r) => self.zone.rain_um_per_h = *r,
                Event::Label(l) => said.push(*l),
            }
        }
        said
    }

    /// Seconds of model time per step.
    pub fn step_s(&self) -> f32 {
        self.zone.dt_ms as f32 / 1000.0
    }
}

pub const KEYS: [&str; 5] = ["a", "b", "c", "d", "e"];

pub fn build(key: &str, scale: u32) -> Option<Scene> {
    Some(match key {
        "a" => chalk_stream(scale),
        "b" => village_river(scale),
        "c" => woodland_pond(scale),
        "d" => navigable_river(scale),
        "e" => stress(scale),
        _ => return None,
    })
}

/// A cheap deterministic integer hash for bed texture (gravel bumps).
pub fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^ (x >> 16)
}

/// Integer sine in thousandths for a phase in thousandths of a turn
/// (Bhaskara's approximation: within 0.2%, exact and the same everywhere).
pub fn isin_milli(turn_milli: i64) -> i64 {
    let t = turn_milli.rem_euclid(1000);
    let (t, sign) = if t < 500 { (t, 1) } else { (t - 500, -1) };
    // x in degrees = t * 360 / 1000; Bhaskara: 4x(180-x) / (40500 - x(180-x))
    let x = t * 360; // millidegrees
    let p = x * (180_000 - x);
    sign * 4000 * p / (40_500_000_000 - p)
}

/// A river running down the grid (+z): channel centre wanders as a sine,
/// trapezoid section, banks up to the plain. Returns the bed in µm.
#[allow(clippy::too_many_arguments)]
fn valley(
    z: &mut Zone,
    centre_x_mm: i64,
    wander_mm: i64,
    wavelength_mm: i64,
    half_width_mm: i64,
    depth_um: i64,
    bank_um: i64,
    fall_um_per_m: i64,
    roughness_um: i64,
) {
    let (nx, nz, dx) = (z.nx, z.nz, z.dx_mm);
    for zz in 0..nz {
        let along = zz as i64 * dx + dx / 2;
        let c = centre_x_mm + wander_mm * isin_milli(along * 1000 / wavelength_mm) / 1000;
        let fall = -(along * fall_um_per_m / 1000);
        for x in 0..nx {
            let across = (x as i64 * dx + dx / 2 - c).abs();
            // Bed: flat in the middle, sloping banks one channel-depth wide,
            // then the meadow rising gently.
            let bed = if across <= half_width_mm {
                -depth_um + depth_um * across * across / (half_width_mm * half_width_mm) / 3
            } else {
                let past = across - half_width_mm;
                let bank_w = (depth_um / 1000).max(600); // mm
                if past <= bank_w {
                    -depth_um * 2 / 3 + (depth_um * 2 / 3 + bank_um) * past / bank_w
                } else {
                    bank_um + (past - bank_w) * 20 // 1 in 50, µm per mm
                }
            };
            let bump = (hash((zz << 16) ^ x) % 1000) as i64 * roughness_um / 1000;
            let i = z.idx(x, zz);
            z.bed_um[i] = bed + fall + bump;
        }
    }
}

/// Fill to a sloping still level (the starting state), µm.
fn fill(z: &mut Zone, level_um: i64, fall_um_per_m: i64) {
    for zz in 0..z.nz {
        let lvl = level_um - zz as i64 * z.dx_mm * fall_um_per_m / 1000;
        for x in 0..z.nx {
            let i = z.idx(x, zz);
            z.depth_um[i] = (lvl - z.bed_um[i]).max(0);
        }
    }
}

/// Feed the first row's wet cells with `litres_s` and drain the last row's
/// wet cells to the still level.
fn through_flow(z: &mut Zone, litres_s: i64, level_um: i64, fall_um_per_m: i64) {
    let wet: Vec<usize> = (0..z.nx)
        .map(|x| z.idx(x, 0))
        .filter(|&i| z.depth_um[i] > 0)
        .collect();
    let cell_mm2 = z.dx_mm * z.dx_mm;
    // litres/s * dt  ->  µm over the wet cells: 1 L = 1e9 µm·mm²
    let per = litres_s * 1_000_000_000 * z.dt_ms / 1000 / (cell_mm2 * wet.len().max(1) as i64);
    for i in wet {
        z.add_source(i, per);
    }
    let last = z.nz - 1;
    let lvl = level_um - last as i64 * z.dx_mm * fall_um_per_m / 1000;
    let outs: Vec<usize> = (0..z.nx)
        .map(|x| z.idx(x, last))
        .filter(|&i| z.depth_um[i] > 0)
        .collect();
    for i in outs {
        z.add_outlet(i, lvl);
    }
}

fn rect(z: &mut Zone, x0: u32, z0: u32, x1: u32, z1: u32, bed_um: i64) {
    z.set_bed_rect(x0, z0, x1, z1, bed_um);
}

/// A: an English chalk stream. Half-metre cells, 3 m wide and 40 cm deep at
/// most, winding gently over flint gravel, half a cubic metre a second.
fn chalk_stream(scale: u32) -> Scene {
    let (nx, nz) = (64 * scale, 160 * scale);
    let dx = 500 / scale as i64;
    let mut z = Zone::new(nx, nz, dx, 40 / scale as i64, 990);
    let fall_um = 2_000; // 2 mm a metre (2 m a km, a brisk chalk stream)
    let width = nx as i64 * dx;
    valley(
        &mut z,
        width / 2,
        4_000,
        40_000,
        1_500,
        400_000,
        250_000,
        fall_um,
        30_000,
    );
    fill(&mut z, -50_000, fall_um);
    let mut solids = Vec::new();
    // Flint rocks breaking the surface.
    for (k, (cx, cz)) in [(30, 40), (35, 70), (28, 110), (33, 135), (36, 25)]
        .iter()
        .enumerate()
    {
        let (cx, cz) = (cx * scale, cz * scale);
        let top = 150_000 - k as i64 * 10_000 - (cz as i64 * dx * fall_um / 1000);
        rect(&mut z, cx, cz, cx + scale, cz + scale, top);
        solids.push((cx, cz, cx + scale, cz + scale, top));
    }
    through_flow(&mut z, 500, -50_000, fall_um);
    z.start_budget();
    Scene {
        key: "a",
        name: "A. English chalk stream",
        zone: z,
        look: Look::Chalk,
        script: vec![],
        focus: (nx / 2, nz / 2),
        solids,
    }
}

/// B: a village river under a two-arched stone bridge beside a watermill.
/// One-metre cells, 10 m wide, 1.4 m deep, 6 m³/s; a weir sends part of it
/// down a millrace on the east bank that rejoins below the mill.
fn village_river(scale: u32) -> Scene {
    let (nx, nz) = (96 * scale, 160 * scale);
    let dx = 1000 / scale as i64;
    let s = scale;
    let mut z = Zone::new(nx, nz, dx, 80 / scale as i64, 992);
    let fall_um = 500; // 0.5 mm a metre
    valley(
        &mut z, 40_000, 0, 1_000_000, 5_000, 1_400_000, 600_000, fall_um, 60_000,
    );
    // The millrace: a straight 3 m cut on the east side, z 40..120.
    for zz in 40 * s..120 * s {
        for x in 52 * s..55 * s {
            let i = z.idx(x, zz);
            z.bed_um[i] = -900_000 - zz as i64 * dx * fall_um / 1000;
        }
    }
    // Leat in and tail race out.
    for x in 45 * s..52 * s {
        for zz in 40 * s..43 * s {
            let i = z.idx(x, zz);
            z.bed_um[i] = -700_000 - zz as i64 * dx * fall_um / 1000;
        }
        for zz in 117 * s..120 * s {
            let i = z.idx(x, zz);
            z.bed_um[i] = -900_000 - zz as i64 * dx * fall_um / 1000;
        }
    }
    fill(&mut z, 0, fall_um);
    let mut solids = Vec::new();
    // Bridge piers (two arches, three piers incl. abutments) at z = 70.
    for px in [35, 40, 45] {
        let (x0, z0) = (px * s, 69 * s);
        rect(&mut z, x0, z0, x0 + s - 1, z0 + 3 * s - 1, 1_000_000);
        solids.push((x0, z0, x0 + s - 1, z0 + 3 * s - 1, 1_000_000));
    }
    // A low weir across the main river at z = 44 (holds the upstream level).
    let weir = -500_000 - 44 * dx * fall_um / 1000;
    rect(&mut z, 34 * s, 44 * s, 46 * s, 44 * s, weir);
    through_flow(&mut z, 6_000, 0, fall_um);
    z.start_budget();
    Scene {
        key: "b",
        name: "B. Medieval village river",
        zone: z,
        look: Look::River,
        script: vec![],
        focus: (44 * s, 70 * s),
        solids,
    }
}

/// C: a woodland pond, 40 m across and 1.8 m deep, fed by a trickle and
/// spilling over a stone lip. Almost still.
fn woodland_pond(scale: u32) -> Scene {
    let n = 96 * scale;
    let dx = 1000 / scale as i64;
    let mut z = Zone::new(n, n, dx, 80 / scale as i64, 995);
    let c = n as i64 * dx / 2;
    for zz in 0..n {
        for x in 0..n {
            let px = x as i64 * dx + dx / 2 - c;
            let pz = zz as i64 * dx + dx / 2 - c;
            // Slightly oval bowl.
            let r2 = px * px + pz * pz * 13 / 10; // mm²
            let rim = 20_000i64 * 20_000;
            let bed = if r2 < rim {
                -1_800_000 + 1_800_000 * r2 / rim
            } else {
                (r2 - rim) / 2_000_000 // gently up
            };
            let bump = (hash(zz * 7919 + x) % 1000) as i64 * 15;
            let i = z.idx(x, zz);
            z.bed_um[i] = bed + bump;
        }
    }
    for i in 0..z.len() {
        z.depth_um[i] = (-50_000 - z.bed_um[i]).max(0);
    }
    let spring = z.idx(n / 2, n / 2 - 18 * scale);
    let lip = z.idx(n / 2 + 15 * scale, n / 2 + 8 * scale);
    let per = 20 * 1_000_000_000 * z.dt_ms / 1000 / (dx * dx); // 20 L/s
    z.add_source(spring, per);
    z.add_outlet(lip, -50_000);
    z.start_budget();
    Scene {
        key: "c",
        name: "C. Woodland pond",
        zone: z,
        look: Look::Peaty,
        script: vec![],
        focus: (n / 2, n / 2),
        solids: vec![],
    }
}

/// D: a deep navigable river, 30 m wide and 3.5 m deep, 40 m³/s. Boats are
/// the renderer's (they float on this water but never push it).
fn navigable_river(scale: u32) -> Scene {
    let (nx, nz) = (96 * scale, 256 * scale);
    let dx = 1000 / scale as i64;
    let mut z = Zone::new(nx, nz, dx, 80 / scale as i64, 996);
    let fall_um = 150;
    valley(
        &mut z, 48_000, 12_000, 300_000, 15_000, 3_500_000, 900_000, fall_um, 80_000,
    );
    fill(&mut z, 0, fall_um);
    through_flow(&mut z, 40_000, 0, fall_um);
    z.start_budget();
    Scene {
        key: "d",
        name: "D. Navigable river",
        zone: z,
        look: Look::Navigable,
        script: vec![],
        focus: (nx / 2, nz / 2),
        solids: vec![],
    }
}

/// E: hydraulic stress test. A valley with a river, a mill pond held by a
/// dam, a flood wall along the town bank. Script (at 1 m / 0.08 s):
/// heavy rain; the dam gate opens; the player raises a bund across the
/// floodplain, cuts a relief channel, then knocks a hole in the flood wall;
/// the rain stops and the valley drains.
fn stress(scale: u32) -> Scene {
    let n = 128 * scale;
    let s = scale;
    let dx = 1000 / scale as i64;
    let mut z = Zone::new(n, n, dx, 80 / scale as i64, 993);
    let fall_um = 1_000;
    valley(
        &mut z, 64_000, 6_000, 200_000, 6_000, 1_500_000, 500_000, fall_um, 40_000,
    );
    // Mill pond: a basin dug at the top, held by a dam wall at z = 30.
    for zz in 4 * s..30 * s {
        for x in 40 * s..88 * s {
            let i = z.idx(x, zz);
            z.bed_um[i] = z.bed_um[i].min(-2_500_000);
        }
    }
    fill(&mut z, 0, fall_um);
    // Pond full to +400 mm above the river level.
    for zz in 4 * s..30 * s {
        for x in 40 * s..88 * s {
            let i = z.idx(x, zz);
            z.depth_um[i] = (400_000 - z.bed_um[i]).max(0);
        }
    }
    for x in 0..n {
        z.set_wall(x, 30 * s - 1, SOUTH, true);
    }
    // Flood wall along the west (town) bank.
    for zz in 30 * s..n {
        z.set_wall(50 * s, zz, EAST, true);
    }
    through_flow(&mut z, 8_000, 0, fall_um);
    z.start_budget();
    let at = |secs: u64| secs * 1000 / z.dt_ms as u64;
    let script = vec![
        (at(2), Event::Label("heavy rain starts (40 mm/h)")),
        (at(2), Event::Rain(40_000)), // 40 mm/h: a cloudburst
        (at(10), Event::Label("dam gate opens")),
        (
            at(10),
            Event::WallSouth {
                z: 30 * s - 1,
                x0: 58 * s,
                x1: 70 * s,
                on: false,
            },
        ),
        (
            at(25),
            Event::Label("player raises a bund across the floodplain"),
        ),
        (
            at(25),
            Event::Bed {
                x0: 70 * s,
                z0: 80 * s,
                x1: 120 * s,
                z1: 82 * s,
                bed_um: 2_500_000,
            },
        ),
        (at(40), Event::Label("player cuts a relief channel")),
        (
            at(40),
            Event::Bed {
                x0: 90 * s,
                z0: 40 * s,
                x1: 92 * s,
                z1: 127 * s,
                bed_um: -1_200_000,
            },
        ),
        (at(55), Event::Label("flood wall breached")),
        (
            at(55),
            Event::WallEast {
                x: 50 * s,
                z0: 60 * s,
                z1: 70 * s,
                on: false,
            },
        ),
        (at(70), Event::Label("rain stops")),
        (at(70), Event::Rain(0)),
    ];
    Scene {
        key: "e",
        name: "E. Hydraulic stress test",
        zone: z,
        look: Look::Flood,
        script,
        focus: (64 * s, 64 * s),
        solids: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isin_is_close() {
        for t in (0..1000).step_by(37) {
            let exact = (t as f64 / 1000.0 * std::f64::consts::TAU).sin() * 1000.0;
            assert!((isin_milli(t) as f64 - exact).abs() < 3.0, "{t}");
        }
    }

    #[test]
    fn every_scene_runs_without_losing_water() {
        for k in KEYS {
            let mut s = build(k, 1).unwrap();
            for _ in 0..400 {
                s.run_script();
                s.zone.step();
            }
            assert_eq!(s.zone.budget().residual(), 0, "{k}");
            assert!(s.zone.depth_um.iter().all(|&d| d >= 0));
        }
    }
}
