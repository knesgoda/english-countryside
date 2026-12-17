//! Engine research spike (ADR-0002): one synthetic town drawn four ways.
//!
//! The town is the T-15 "town" scale: about 30,000 people, 3,000 vehicles and
//! roughly 11,700 buildings on a 1.3 km grid. Nothing here touches the
//! simulation; motion is a deterministic function of time so every renderer
//! draws exactly the same thing on the same frame.

pub mod scene {
    /// Lot pitch in metres; every sixth row and column is a street.
    pub const LOT: f32 = 10.0;
    pub const GRID: i32 = 130;
    pub const STREET_EVERY: i32 = 6;
    pub const PEOPLE: usize = 30_000;
    pub const VEHICLES: usize = 3_000;
    pub const HALF: f32 = GRID as f32 * LOT / 2.0;

    #[derive(Clone, Copy, Debug)]
    pub struct Building {
        /// Centre on the ground (x east, z south, y up), metres.
        pub centre: [f32; 3],
        /// Full size (x, y, z), metres.
        pub size: [f32; 3],
        /// Index into `PALETTE`.
        pub palette: u8,
    }

    /// Eight placeholder wall colours (linear-ish sRGB values).
    pub const PALETTE: [[f32; 3]; 8] = [
        [0.80, 0.74, 0.62],
        [0.86, 0.72, 0.45],
        [0.72, 0.52, 0.40],
        [0.78, 0.70, 0.58],
        [0.66, 0.62, 0.56],
        [0.84, 0.80, 0.70],
        [0.62, 0.44, 0.34],
        [0.90, 0.86, 0.76],
    ];

    fn hash(mut x: u32) -> u32 {
        x ^= x >> 16;
        x = x.wrapping_mul(0x7feb_352d);
        x ^= x >> 15;
        x = x.wrapping_mul(0x846c_a68b);
        x ^ (x >> 16)
    }

    fn unit(seed: u32) -> f32 {
        (hash(seed) & 0xffff) as f32 / 65535.0
    }

    pub fn buildings() -> Vec<Building> {
        let mut out = Vec::new();
        for gz in 0..GRID {
            for gx in 0..GRID {
                if gx % STREET_EVERY == 0 || gz % STREET_EVERY == 0 {
                    continue;
                }
                let s = (gz * GRID + gx) as u32;
                let storeys = 1 + (hash(s) % 3) as i32;
                let h = 3.2 * storeys as f32 + 1.5;
                let w = 6.0 + 2.0 * unit(s ^ 0xa5a5);
                let d = 6.0 + 2.5 * unit(s ^ 0x5a5a);
                out.push(Building {
                    centre: [
                        gx as f32 * LOT - HALF + LOT / 2.0,
                        h / 2.0,
                        gz as f32 * LOT - HALF + LOT / 2.0,
                    ],
                    size: [w, h, d],
                    palette: (hash(s ^ 0x1234) % PALETTE.len() as u32) as u8,
                });
            }
        }
        out
    }

    /// Position of mover `i` at time `t` seconds: walks (or drives) up and
    /// down one street, ping-pong, offset to one side.
    pub fn mover(i: usize, t: f32, speed: f32, side: f32) -> [f32; 3] {
        let s = i as u32;
        let streets = (GRID / STREET_EVERY + 1) as u32;
        let street =
            (hash(s ^ 0x9e37) % streets) as f32 * STREET_EVERY as f32 * LOT - HALF + LOT / 2.0;
        let along_len = GRID as f32 * LOT;
        let phase = unit(s ^ 0x7f4a) * along_len * 2.0;
        let sp = speed * (0.7 + 0.6 * unit(s ^ 0x3c3c));
        let mut d = (phase + t * sp) % (2.0 * along_len);
        if d > along_len {
            d = 2.0 * along_len - d;
        }
        let a = d - HALF;
        let off = side * if hash(s ^ 0x55) & 1 == 0 { 1.0 } else { -1.0 };
        if hash(s ^ 0xbeef) & 1 == 0 {
            [street + off - LOT / 2.0, 0.0, a]
        } else {
            [a, 0.0, street + off - LOT / 2.0]
        }
    }

    pub fn person(i: usize, t: f32) -> [f32; 3] {
        let mut p = mover(i, t, 1.4, 4.0);
        p[1] = 0.9;
        p
    }

    pub fn vehicle(i: usize, t: f32) -> [f32; 3] {
        let mut p = mover(i + 1_000_000, t, 9.0, 1.6);
        p[1] = 0.75;
        p
    }

    /// Person mesh detail (longitudes, latitudes) from EC_SPIKE_PERSON:
    /// "high" is Bevy's default capsule (32x16, about 1,000 triangles, what
    /// the game uses today); "low" (default) is 8x4, about 80 triangles,
    /// the level of detail a town-scale camera needs.
    pub fn person_detail() -> (&'static str, u32, u32) {
        match std::env::var("EC_SPIKE_PERSON").as_deref() {
            Ok("high") => ("high", 32, 16),
            _ => ("low", 8, 4),
        }
    }

    /// Fixed bench camera route: one orbit of the town with a zoom pulse.
    /// Returns (eye, target). `f` runs 0..1 over the measured frames.
    pub fn camera(f: f32) -> ([f32; 3], [f32; 3]) {
        let tau = std::f32::consts::TAU;
        let yaw = f * tau;
        let dist = 520.0 + 300.0 * (f * tau * 2.0).cos();
        let pitch: f32 = 0.85; // about 49 degrees down
        let eye = [
            yaw.sin() * dist * pitch.cos(),
            dist * pitch.sin(),
            yaw.cos() * dist * pitch.cos(),
        ];
        (eye, [0.0, 0.0, 0.0])
    }
}

pub mod report {
    use std::path::PathBuf;

    pub struct Bench {
        pub done: bool,
        pub warmup: u32,
        pub frames: u32,
        pub frame: u32,
        pub ms: Vec<f32>,
    }

    impl Bench {
        pub fn from_env() -> Self {
            let get = |k: &str, d: u32| {
                std::env::var(k)
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(d)
            };
            Bench {
                done: false,
                warmup: get("EC_SPIKE_WARMUP", 120),
                frames: get("EC_SPIKE_FRAMES", 1200),
                frame: 0,
                ms: Vec::new(),
            }
        }

        /// Fraction of the measured route reached (0 during warm-up).
        pub fn route(&self) -> f32 {
            self.frame.saturating_sub(self.warmup) as f32 / self.frames as f32
        }

        /// Record one frame; true when done.
        pub fn tick(&mut self, dt_s: f32) -> bool {
            if self.done {
                return false; // the app may draw a frame or two while exiting
            }
            self.frame += 1;
            if self.frame > self.warmup {
                self.ms.push(dt_s * 1000.0);
            }
            self.done = self.frame >= self.warmup + self.frames;
            self.done
        }

        /// EC_SPIKE_FULLSCREEN=1: borderless fullscreen at the display's own
        /// resolution, so macOS does not hold a background window to 60 Hz.
        pub fn fullscreen() -> bool {
            std::env::var("EC_SPIKE_FULLSCREEN").is_ok_and(|v| v == "1")
        }

        pub fn write(
            &self,
            renderer: &str,
            mode: &str,
            adapter: &str,
            res: (u32, u32),
            notes: &str,
        ) {
            let mut ms = self.ms.clone();
            ms.sort_by(|a, b| a.total_cmp(b));
            let pct = |p: f32| {
                ms.get(((ms.len() as f32 - 1.0) * p).round() as usize)
                    .copied()
                    .unwrap_or(0.0)
            };
            let mean = ms.iter().sum::<f32>() / ms.len().max(1) as f32;
            let s = format!(
                "# Engine spike frame benchmark\nrenderer: {renderer}\nmode: {mode}\nadapter: {adapter}\n\
os: {} {}\nresolution: {}x{} physical\npresent_mode: no vsync\n\
scene: {} people ({} person mesh), {} vehicles, {} buildings (synthetic 30k town)\n\
window: {}\nroute: fixed orbit, {} frames after {} warmup\n\
frame_ms: mean={mean:.3} p50={:.3} p95={:.3} p99={:.3} max={:.3}\nfps_mean: {:.1}\nnotes: {notes}\n",
                std::env::consts::OS,
                std::env::consts::ARCH,
                res.0,
                res.1,
                crate::scene::PEOPLE,
                crate::scene::person_detail().0,
                crate::scene::VEHICLES,
                crate::scene::buildings().len(),
                if Self::fullscreen() { "borderless fullscreen" } else { "windowed" },
                self.frames,
                self.warmup,
                pct(0.5),
                pct(0.95),
                pct(0.99),
                ms.last().copied().unwrap_or(0.0),
                1000.0 / mean.max(1e-6),
            );
            let dir = PathBuf::from(
                std::env::var("EC_SPIKE_OUT").unwrap_or_else(|_| "out/engine_spike".into()),
            );
            let _ = std::fs::create_dir_all(&dir);
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let det = crate::scene::person_detail().0;
            let mut path = dir.join(format!("{renderer}_{mode}_{det}_{stamp}.txt"));
            let mut n = 2;
            while path.exists() {
                path = dir.join(format!("{renderer}_{mode}_{det}_{stamp}_{n}.txt"));
                n += 1;
            }
            let _ = std::fs::write(&path, &s);
            println!("{s}Wrote {}", path.display());
        }
    }
}
