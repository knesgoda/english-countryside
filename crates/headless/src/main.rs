//! ec-headless: acceptance runs, traces and benchmarks with no window.
//!
//!   ec-headless acceptance [--out DIR]
//!   ec-headless bench [--days N] [--out DIR]

use ec_sim::acceptance;
use ec_sim::fixture::{build, ACCEPTANCE_SEED, FIXTURE_NAME, FIXTURE_VERSION};
use ec_sim_core::time::{at, TICKS_PER_DAY};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn build_id() -> String {
    let git = std::process::Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "nogit".into());
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    format!(
        "ec_headless {} ({git}, {profile}, {} {})",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH
    )
}

fn stamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let out = PathBuf::from(arg(&args, "--out").unwrap_or_else(|| "out".into()));
    fs::create_dir_all(&out).expect("create output dir");
    match args.get(1).map(String::as_str) {
        Some("acceptance") => acceptance_cmd(&out),
        Some("bench") => {
            let days: u64 = arg(&args, "--days")
                .and_then(|d| d.parse().ok())
                .unwrap_or(3);
            bench_cmd(&out, days)
        }
        _ => {
            eprintln!("usage: ec-headless acceptance [--out DIR] | bench [--days N] [--out DIR]");
            ExitCode::from(2)
        }
    }
}

fn acceptance_cmd(out: &Path) -> ExitCode {
    let t0 = Instant::now();
    let rep = acceptance::run();
    let wall = t0.elapsed();
    let mut md = String::new();
    md.push_str("# Acceptance run\n\n");
    md.push_str(&format!("- Fixture: {}\n- Seed: 0x{:X}\n- Build: {}\n- Clock: fixed integer ticks (1 tick = 1 sim second), no wall clock in the sim\n- Motion authority: deterministic stand-in (no authored art mapped)\n- Final state hash: {:016x}\n- Wall time: {:.2?}\n\n", rep.fixture, rep.seed, build_id(), rep.final_hash, wall));
    md.push_str("| Result | Check | Detail |\n|---|---|---|\n");
    for c in &rep.checks {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail.replace('|', "/")
        ));
    }
    md.push_str("\n## Player actions in the scripted journal\n\n");
    for p in &rep.player_actions {
        md.push_str(&format!("- {p}\n"));
    }
    fs::write(out.join("acceptance_report.md"), &md).unwrap();
    let mut trace = format!(
        "# trace {} seed=0x{:X} build={}\n",
        rep.fixture,
        rep.seed,
        build_id()
    );
    trace.push_str(&rep.trace.join("\n"));
    trace.push('\n');
    fs::write(out.join("acceptance_trace.txt"), trace).unwrap();
    for (name, s) in &rep.saves {
        fs::write(out.join(format!("{name}.ecsave")), s).unwrap();
    }
    print!("{md}");
    println!(
        "\nWrote {}/acceptance_report.md, acceptance_trace.txt and {} saves",
        out.display(),
        rep.saves.len()
    );
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn pct(sorted: &[u128], p: f64) -> u128 {
    if sorted.is_empty() {
        return 0;
    }
    let i = ((sorted.len() as f64 - 1.0) * p).round() as usize;
    sorted[i]
}

/// First free path `<stem>.txt`, `<stem>_2.txt`, ... so fast repeat runs never overwrite.
fn unique(dir: &Path, stem: &str) -> PathBuf {
    let mut n = 1;
    loop {
        let name = if n == 1 {
            format!("{stem}.txt")
        } else {
            format!("{stem}_{n}.txt")
        };
        let p = dir.join(name);
        if !p.exists() {
            return p;
        }
        n += 1;
    }
}

fn rss_kb() -> Option<u64> {
    let pid = std::process::id().to_string();
    let o = std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &pid])
        .output()
        .ok()?;
    String::from_utf8_lossy(&o.stdout).trim().parse().ok()
}

fn bench_cmd(out: &Path, days: u64) -> ExitCode {
    let (mut w, r) = build(ACCEPTANCE_SEED);
    w.graph.route_log = Some(Vec::new());
    let rss_start = rss_kb();
    let end = days * TICKS_PER_DAY;
    let good = at(1, 12, 32);
    let mut all = Vec::with_capacity(end as usize);
    let mut busy = Vec::new();
    let t_run = Instant::now();
    while w.tick < end {
        if w.tick == good {
            let _ = w.submit(ec_sim::Command::PlaceTemporaryAccess {
                a: r.side_passage_street,
                b: r.yard_side_gate,
            });
        }
        let has_event = w.events.keys().next().is_some_and(|k| k.0 <= w.tick);
        let t = Instant::now();
        w.step();
        let ns = t.elapsed().as_nanos();
        all.push(ns);
        if has_event {
            busy.push(ns);
        }
    }
    let run_wall = t_run.elapsed();
    let invariants = w.check_invariants();
    // Re-time every captured path request in isolation.
    let log = w.graph.route_log.take().unwrap_or_default();
    let mut g = w.graph.clone();
    let mut path_ns: Vec<u128> = log
        .iter()
        .map(|(a, b, m)| {
            let t = Instant::now();
            let _ = std::hint::black_box(g.route(*a, *b, *m));
            t.elapsed().as_nanos()
        })
        .collect();
    all.sort_unstable();
    busy.sort_unstable();
    path_ns.sort_unstable();
    let save = w.save_string();
    let rss_end = rss_kb();
    let speed = (end as f64) / run_wall.as_secs_f64();
    let txt = format!(
        "# Headless benchmark\n\
fixture: {FIXTURE_NAME} v{FIXTURE_VERSION}\nseed: 0x{ACCEPTANCE_SEED:X}\nbuild: {}\nhost_os: {} {}\nresidents: {}\nsim_days: {days}\nticks: {end}\n\
wall_s: {:.3}\nsim_seconds_per_wall_second: {:.0}\n\
tick_ns_all: p50={} p95={} p99={} max={}\n\
tick_ns_busy({} ticks with events): p50={} p95={} p99={} max={}\n\
path_requests: {} p50_ns={} p95_ns={} p99_ns={} max_ns={}\n\
rss_kb_start: {:?}\nrss_kb_end: {:?}\nsave_bytes: {}\nledger_entries: {}\n\
final_tick: {}\nfinal_state_hash: {:016x}\ninvariant_violations: {}\n",
        build_id(),
        std::env::consts::OS,
        std::env::consts::ARCH,
        w.residents.len(),
        run_wall.as_secs_f64(),
        speed,
        pct(&all, 0.5),
        pct(&all, 0.95),
        pct(&all, 0.99),
        all.last().copied().unwrap_or(0),
        busy.len(),
        pct(&busy, 0.5),
        pct(&busy, 0.95),
        pct(&busy, 0.99),
        busy.last().copied().unwrap_or(0),
        path_ns.len(),
        pct(&path_ns, 0.5),
        pct(&path_ns, 0.95),
        pct(&path_ns, 0.99),
        path_ns.last().copied().unwrap_or(0),
        rss_start,
        rss_end,
        save.len(),
        w.ledger.len(),
        w.tick,
        w.state_hash(),
        invariants.len(),
    );
    let file = unique(out, &format!("bench_headless_{}", stamp()));
    fs::write(&file, &txt).unwrap();
    print!("{txt}");
    println!("Wrote {}", file.display());
    if invariants.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
