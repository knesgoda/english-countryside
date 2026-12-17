//! Headless benchmark for the deterministic hydraulic zone (Water R&D).
//!
//! Usage: water_sim_bench [out_dir]   (default out/water/<os>)
//! Writes one result file per run (never overwritten): scaling ladder, the
//! five benchmark places at two resolutions, long-run stability, and a
//! determinism check (two runs, same hash).

use ec_water_core::{scenes, Zone};
use std::fmt::Write as _;
use std::time::Instant;

fn pct(v: &mut [f64], p: f64) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[((v.len() as f64 - 1.0) * p).round() as usize]
}

fn dam_break(n: u32) -> Zone {
    let mut z = Zone::new(n, n, 1000, 80, 995);
    for zz in 0..n {
        for x in 0..n {
            let i = z.idx(x, zz);
            z.bed_um[i] = (scenes::hash(zz * 65_537 + x) % 1000) as i64 * 50;
            if x < n / 3 {
                z.depth_um[i] = 2_000_000;
            }
        }
    }
    z.start_budget();
    z
}

fn main() {
    let os = format!("{}_{}", std::env::consts::OS, std::env::consts::ARCH);
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| format!("out/water/{os}"));
    std::fs::create_dir_all(&out).expect("out dir");
    let cpu = std::fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("model name"))
                .map(|l| l.split(':').nth(1).unwrap_or("").trim().to_string())
        })
        .unwrap_or_else(|| "see sysctl machdep.cpu.brand_string".into());
    let mut r = String::new();
    let _ = writeln!(r, "# Water zone headless benchmark (ec_water_core)");
    let _ = writeln!(r, "os: {os}");
    let _ = writeln!(r, "cpu: {cpu}");
    let _ = writeln!(r, "threads used: 1 (the step is single-threaded)");
    let _ = writeln!(
        r,
        "build: {}",
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        }
    );
    let _ = writeln!(r);

    // 1. Scaling ladder: dam break, 1 m cells, 0.08 s steps.
    let _ = writeln!(r, "## Scaling ladder (dam break, 1 m cells, 0.08 s step)");
    let _ = writeln!(r, "| cells | area | ms/step mean | p99 | Mcell-steps/s | model s per real s | memory MB | residual |");
    let _ = writeln!(r, "|---|---|---|---|---|---|---|---|");
    for n in [128u32, 256, 512, 1024, 2048] {
        let mut z = dam_break(n);
        let steps = (40_000_000 / (n as usize * n as usize)).clamp(20, 2000);
        let mut t = Vec::with_capacity(steps);
        for _ in 0..steps {
            let a = Instant::now();
            z.step();
            t.push(a.elapsed().as_secs_f64() * 1000.0);
        }
        let mean = t.iter().sum::<f64>() / t.len() as f64;
        let p99 = pct(&mut t, 0.99);
        let cells = n as f64 * n as f64;
        let _ = writeln!(
            r,
            "| {}x{} | {:.2} km² | {:.3} | {:.3} | {:.1} | {:.2} | {:.1} | {} |",
            n,
            n,
            cells / 1e6,
            mean,
            p99,
            cells / mean / 1000.0,
            0.08 / (mean / 1000.0),
            z.memory_bytes() as f64 / 1_048_576.0,
            z.budget().residual()
        );
        eprintln!("ladder {n} done: {mean:.3} ms/step");
    }
    let _ = writeln!(r);

    // 2. The five places, 60 s of model time, at 1x and 2x resolution.
    let _ = writeln!(r, "## Benchmark places (60 s model time each)");
    let _ = writeln!(r, "| place | res | cells | cell | step | ms/step mean | p99 | model s per real s | max depth m | max speed m/s (cells > 5 cm) | Courant ok | residual | hash |");
    let _ = writeln!(r, "|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    for k in scenes::KEYS {
        for scale in [1u32, 2] {
            let mut s = scenes::build(k, scale).unwrap();
            let steps = (60_000 / s.zone.dt_ms) as usize;
            let mut t = Vec::with_capacity(steps);
            let mut max_speed = 0f32;
            let mut max_depth = 0i64;
            let stable = s.zone.stable_depth_um();
            for step in 0..steps {
                s.run_script();
                let a = Instant::now();
                s.zone.step();
                t.push(a.elapsed().as_secs_f64() * 1000.0);
                if step % 50 == 0 {
                    for i in 0..s.zone.len() {
                        max_depth = max_depth.max(s.zone.depth_um[i]);
                        if s.zone.depth_um[i] < 50_000 {
                            continue;
                        }
                        let (u, v) = s.zone.velocity(i);
                        max_speed = max_speed.max((u * u + v * v).sqrt());
                    }
                }
            }
            let mean = t.iter().sum::<f64>() / t.len() as f64;
            let p99 = pct(&mut t, 0.99);
            let _ = writeln!(
                r,
                "| {} | {}x | {} | {} mm | {} ms | {:.3} | {:.3} | {:.1} | {:.2} | {:.2} | {} | {} | {:016x} |",
                s.name,
                scale,
                s.zone.len(),
                s.zone.dx_mm,
                s.zone.dt_ms,
                mean,
                p99,
                s.step_s() as f64 / (mean / 1000.0),
                max_depth as f64 / 1e6,
                max_speed,
                if max_depth <= stable { "yes" } else { "NO" },
                s.zone.budget().residual(),
                s.zone.hash()
            );
            eprintln!("place {k} x{scale} done");
        }
    }
    let _ = writeln!(r);

    // 3. Determinism: scene E (all the edits) twice, compare hashes.
    let run_e = || {
        let mut s = scenes::build("e", 1).unwrap();
        for _ in 0..(90_000 / s.zone.dt_ms) {
            s.run_script();
            s.zone.step();
        }
        (s.zone.hash(), s.zone.budget())
    };
    let (h1, b1) = run_e();
    let (h2, _) = run_e();
    let _ = writeln!(r, "## Determinism");
    let _ = writeln!(
        r,
        "scene E, 90 s with every scripted edit, twice: {:016x} vs {:016x} -> {}",
        h1,
        h2,
        if h1 == h2 { "identical" } else { "DIFFERENT" }
    );
    let _ =
        writeln!(
        r,
        "scene E budget (µm-cells): initial {} + added {} - removed {} - stored {} = residual {}",
        b1.initial, b1.added, b1.removed, b1.stored, b1.residual()
    );
    // Save mid-run, load, continue: same hash as an unbroken run.
    let mut a = scenes::build("e", 1).unwrap();
    let mut whole = scenes::build("e", 1).unwrap();
    let half = 45_000 / a.zone.dt_ms;
    for _ in 0..half {
        a.run_script();
        a.zone.step();
        whole.run_script();
        whole.zone.step();
    }
    let bytes = a.zone.to_bytes();
    a.zone = Zone::from_bytes(&bytes).unwrap();
    for _ in 0..half {
        a.run_script();
        a.zone.step();
        whole.run_script();
        whole.zone.step();
    }
    let _ = writeln!(
        r,
        "save at 45 s ({} KB), load, continue to 90 s: {}",
        bytes.len() / 1024,
        if a.zone.hash() == whole.zone.hash() {
            "same hash as an unbroken run"
        } else {
            "DIFFERENT from an unbroken run"
        }
    );
    let _ = writeln!(r);

    // 4. Long run: scene D for two hours of model time; watch the stored
    // volume settle and stay settled.
    let _ = writeln!(r, "## Long run (D. navigable river, 2 h model time)");
    let mut d = scenes::build("d", 1).unwrap();
    let per_10min = (600_000 / d.zone.dt_ms) as usize;
    let a = Instant::now();
    let _ = writeln!(
        r,
        "| model min | stored m³ | added m³ | removed m³ | residual |"
    );
    let _ = writeln!(r, "|---|---|---|---|---|");
    for m in 1..=12 {
        for _ in 0..per_10min {
            d.zone.step();
        }
        let b = d.zone.budget();
        let _ = writeln!(
            r,
            "| {} | {:.1} | {:.1} | {:.1} | {} |",
            m * 10,
            d.zone.litres(b.stored) as f64 / 1000.0,
            d.zone.litres(b.added) as f64 / 1000.0,
            d.zone.litres(b.removed) as f64 / 1000.0,
            b.residual()
        );
    }
    let _ = writeln!(
        r,
        "wall time: {:.1} s for 7,200 model seconds",
        a.elapsed().as_secs_f64()
    );

    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let path = format!("{out}/water_sim_{stamp}.md");
    std::fs::write(&path, &r).expect("write result");
    println!("{r}");
    eprintln!("wrote {path}");
}
