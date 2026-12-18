//! ec-headless: acceptance runs, traces and benchmarks with no window.
//!
//!   ec-headless acceptance [--out DIR]
//!   ec-headless bench [--days N] [--out DIR]
//!   ec-headless ladder [--sizes 100,1000,10000] [--out DIR]
//!   ec-headless t04 [--out DIR]
//!   ec-headless t05 [--out DIR]
//!   ec-headless t07 [--out DIR]
//!   ec-headless t22 [--out DIR]
//!   ec-headless t11 [--out DIR]     T-11 G1 first-session playtest rehearsal
//!   ec-headless t11g3 [--out DIR]   T-11 G3 high-street session rehearsal (integrated tools)
//!   ec-headless t28 [--out DIR]     T-28 G1 travel between districts
//!   ec-headless gp [--out DIR]      SYS-11 a doctors' surgery, four weeks
//!   ec-headless life [--years N] [--out DIR]

mod register;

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
        Some("t05") => t05_cmd(&out),
        Some("t07") => t07_cmd(&out),
        Some("t30") => t30_cmd(&out),
        Some("t31") => t31_cmd(&out),
        Some("t31g2") => t31g2_cmd(&out),
        Some("t31g4") => t31g4_cmd(&out),
        Some("t33g4") => t33g4_cmd(&out),
        Some("t34g4") => t34g4_cmd(&out),
        Some("t31g2b") => t31g2b_cmd(&out),
        Some("t31g2c") => t31g2c_cmd(&out),
        Some("t31g2d") => t31g2d_cmd(&out),
        Some("t09") => t09_cmd(&out),
        Some("t09b") => t09b_cmd(&out),
        Some("t09c") => t09c_cmd(&out),
        Some("t09d") => t09d_cmd(&out),
        Some("t09e") => t09e_cmd(&out),
        Some("works") => works_cmd(&out),
        Some("regional") => regional_cmd(&out),
        Some("funerals") => funerals_cmd(&out),
        Some("grants") => grants_cmd(&out),
        Some("tenure") => tenure_cmd(&out),
        Some("gateway") => gateway_cmd(&out),
        Some("visitors") => visitors_cmd(&out),
        Some("watch") => watch_cmd(&out),
        Some("packs") => packs_cmd(&out),
        Some("checkpack") => checkpack_cmd(&args[2..]),
        Some("scale") => {
            let sizes: Vec<usize> = arg(&args, "--sizes")
                .map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect())
                .unwrap_or_else(|| ec_sim::scale::SIZES.to_vec());
            // --report-only: write the report from rungs already in
            // OUT/scale_rungs (run on a quiet machine, perhaps at
            // different times) without running any.
            let run = !args.iter().any(|a| a == "--report-only");
            scale_cmd(&out, &sizes, run)
        }
        Some("scale-rung") => scale_rung_cmd(&args[2..]),
        Some("utilities") => utilities_cmd(&out),
        Some("wildlife") => wildlife_cmd(&out),
        Some("housing") => housing_cmd(&out),
        Some("stats") => stats_cmd(&out),
        Some("unlocks") => unlocks_cmd(&out),
        Some("buildspeed") => buildspeed_cmd(&out),
        Some("closing") => closing_cmd(&out),
        Some("delegation") => delegation_cmd(&out),
        Some("placement") => placement_cmd(&out),
        Some("junctions") => junctions_cmd(&out),
        Some("redevelop") => redevelop_cmd(&out),
        Some("recovery") => recovery_cmd(&out),
        Some("register") => register_cmd(&out),
        Some("inspection") => inspection_cmd(&out),
        Some("castles") => castles_cmd(&out),
        Some("landmarks") => landmarks_cmd(&out),
        Some("conurbation") => conurbation_cmd(&out),
        Some("masterplan") => masterplan_cmd(&out),
        Some("t30g5") => t30g5_cmd(&out),
        Some("t31g5") => t31g5_cmd(&out),
        Some("t20g5") => {
            let sizes: Vec<usize> = arg(&args, "--sizes")
                .map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect())
                .unwrap_or_else(|| ec_sim::t20g5::SIZES.to_vec());
            t20g5_cmd(&out, &sizes)
        }
        Some("market") => market_cmd(&out),
        Some("wet") => wet_cmd(&out),
        Some("terrain") => terrain_cmd(&out),
        Some("looks") => looks_cmd(&out),
        Some("freedom") => freedom_cmd(&out),
        Some("demolition") => demolition_cmd(&out),
        Some("ponds") => ponds_cmd(&out),
        Some("replace") => replace_cmd(&out),
        Some("roads") => roads_cmd(&out),
        Some("props") => props_cmd(&out),
        Some("proplines") => proplines_cmd(&out),
        Some("paint") => paint_cmd(&out),
        Some("modules") => modules_cmd(&out),
        Some("site") => site_cmd(&out),
        Some("hogs") => hogs_cmd(&out),
        Some("review") => review_cmd(&out),
        Some("saveinfo") => saveinfo_cmd(&args[2..]),
        Some("migrate") => migrate_cmd(&args[2..]),
        Some("recover") => recover_cmd(&args[2..]),
        Some("zoning") => zoning_cmd(&out),
        Some("region") => region_cmd(&out),
        Some("transit") => transit_cmd(&out),
        Some("eras") => eras_cmd(&out),
        Some("condition") => condition_cmd(&out),
        Some("defences") => defences_cmd(&out),
        Some("winter") => winter_cmd(&out),
        Some("villages") => villages_cmd(&out),
        Some("shared") => shared_cmd(&out),
        Some("fire") => fire_cmd(&out),
        Some("medical") => medical_cmd(&out),
        Some("rail") => rail_cmd(&out),
        Some("t19") => t19_cmd(&out),
        Some("soak") => soak_cmd(&out),
        Some("t22") => t22_cmd(&out),
        Some("t11") => t11_cmd(&out),
        Some("t11g3") => t11g3_cmd(&out),
        Some("t28") => t28_cmd(&out),
        Some("gp") => gp_cmd(&out),
        Some("t04") => t04_cmd(&out),
        Some("life") => {
            let years: u64 = arg(&args, "--years")
                .and_then(|d| d.parse().ok())
                .unwrap_or(10);
            life_cmd(&out, years)
        }
        Some("bench") => {
            let days: u64 = arg(&args, "--days")
                .and_then(|d| d.parse().ok())
                .unwrap_or(3);
            bench_cmd(&out, days)
        }
        Some("ladder") => {
            let sizes: Vec<usize> = arg(&args, "--sizes")
                .unwrap_or_else(|| "100,1000,10000".into())
                .split(',')
                .filter_map(|x| x.trim().parse().ok())
                .collect();
            ladder_cmd(&out, &sizes)
        }
        _ => {
            eprintln!("usage: ec-headless acceptance | t04 | t05 | t07 | t11 | t11g3 | t22 | t28 | gp | t30 | t31 | t31g2 | t31g2b | t31g2c | t31g2d | t31g4 | t33g4 | t34g4 | t09 | t09b | t09c | t09d | t09e | works | regional | funerals | eras | condition | defences | winter | villages | shared | fire | medical | rail | t19 | soak | grants | tenure | gateway | visitors | watch | packs | utilities | transit | wildlife | housing | delegation | placement | zoning | region | junctions | redevelop | recovery | register | inspection | castles | landmarks | conurbation | masterplan | market | t30g5 | t31g5 | t20g5 [--sizes A,B] | wet | terrain | looks | freedom | demolition | ponds | replace | roads | props | proplines | paint | modules | site | hogs | stats | unlocks | buildspeed | closing | review | saveinfo FILE... | migrate FILE... [--dry-run] | recover FILE | checkpack FILE... | life [--years N] | bench [--days N] | ladder [--sizes A,B] [--out DIR] | scale [--sizes A,B] [--report-only]");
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

fn t05_cmd(out: &Path) -> ExitCode {
    use ec_sim::daily::weekday_name;
    use ec_sim::t05;
    let t0 = Instant::now();
    let rep = t05::run();
    let wall = t0.elapsed();
    let mut md = String::new();
    md.push_str("# T-05 daily routine\n\n");
    md.push_str(&format!(
        "- Fixture: {} v{}\n- Seed: 0x{:X}\n- Build: {}\n- Village built from a blank map with player commands; households invited, not scripted\n- Final state hash: {:016x}\n- Wall time: {:.2?}\n\n",
        t05::T05_NAME,
        t05::T05_VERSION,
        rep.seed,
        build_id(),
        rep.final_hash,
        wall
    ));
    md.push_str("| Result | Check | Detail |\n|---|---|---|\n");
    for c in &rep.checks {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail.replace('|', "/")
        ));
    }
    md.push_str("\n## Player actions\n\n");
    for p in &rep.player_actions {
        md.push_str(&format!("- {p}\n"));
    }
    for (day, lines) in &rep.days {
        md.push_str(&format!("\n## Day {day}, {}\n\n```\n", weekday_name(*day)));
        for l in lines {
            md.push_str(l);
            md.push('\n');
        }
        md.push_str("```\n");
    }
    fs::write(out.join("t05_report.md"), &md).unwrap();
    print!("{md}");
    println!("\nWrote {}/t05_report.md", out.display());
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn t04_cmd(out: &Path) -> ExitCode {
    use ec_sim::t04;
    let t0 = Instant::now();
    let rep = t04::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = t04::markdown(&rep, &build_id(), &wall);
    let path = out.join("t04_report.md");
    fs::write(&path, &md).expect("write T-04 report");
    println!("Wrote {}", path.display());
    // The saves made at each moment caught (to load and look at).
    for c in &rep.cases {
        let slug: String = format!("{} {}", c.world, c.kind.label())
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect();
        let p = out.join(format!("t04_{slug}.ecsave"));
        fs::write(&p, &c.save).expect("write T-04 save");
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.checks.iter().all(|c| c.pass) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn t22_cmd(out: &Path) -> ExitCode {
    use ec_sim::t22;
    let t0 = Instant::now();
    let rep = t22::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = t22::markdown(&rep, &build_id(), &wall);
    let path = out.join("t22_report.md");
    fs::write(&path, &md).expect("write T-22 report");
    println!("Wrote {}", path.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.checks.iter().all(|c| c.pass) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn t11g3_cmd(out: &Path) -> ExitCode {
    use ec_sim::t11g3;
    let t0 = Instant::now();
    let rep = t11g3::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = t11g3::markdown(&rep, &build_id(), &wall);
    let path = out.join("t11g3_report.md");
    fs::write(&path, &md).expect("write T-11 G3 report");
    println!("Wrote {}", path.display());
    for r in &rep.runs {
        let slug = r.preset.label().to_lowercase();
        if let Some(text) = &r.saved_text {
            let _ = fs::write(out.join(format!("t11g3_{slug}.ecsave")), text);
        }
        let rec = ec_sim::playtest::record_markdown(&r.session, &r.w, &build_id(), r.wall);
        let _ = fs::write(out.join(format!("t11g3_{slug}_record.md")), rec);
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn t11_cmd(out: &Path) -> ExitCode {
    use ec_sim::t11;
    let t0 = Instant::now();
    let rep = t11::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = t11::markdown(&rep, &build_id(), &wall);
    let path = out.join("t11_report.md");
    fs::write(&path, &md).expect("write T-11 report");
    println!("Wrote {}", path.display());
    // The Management session at the moment the delivery is held, and both
    // sessions as they ended, for screenshots and the facilitator.
    for r in &rep.runs {
        let slug = r.preset.label().to_lowercase();
        let _ =
            r.w.save_to_path(&out.join(format!("t11_{slug}_end.ecsave")));
        if let Some(save) = &r.mid_save {
            let what = if r.preset == ec_sim::playtest::Preset::Management {
                "held"
            } else {
                "cart_out"
            };
            let _ = fs::write(out.join(format!("t11_{slug}_{what}.ecsave")), save);
        }
        let rec = ec_sim::playtest::record_markdown(&r.session, &r.w, &build_id(), r.wall);
        let _ = fs::write(out.join(format!("t11_{slug}_record.md")), rec);
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.checks.iter().all(|c| c.pass) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn t28_cmd(out: &Path) -> ExitCode {
    use ec_sim::t28;
    let t0 = Instant::now();
    let rep = t28::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = t28::markdown(&rep, &build_id(), &wall);
    let path = out.join("t28_report.md");
    fs::write(&path, &md).expect("write T-28 report");
    println!("Wrote {}", path.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn gp_cmd(out: &Path) -> ExitCode {
    use ec_sim::gp;
    let t0 = Instant::now();
    let rep = gp::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = gp::markdown(&rep, &build_id(), &wall);
    let path = out.join("gp_report.md");
    fs::write(&path, &md).expect("write the surgery report");
    println!("Wrote {}", path.display());
    if let Some(save) = &rep.village.save {
        // The village with a patient in the waiting room, for the game.
        let p = out.join("gp_village_waiting_room.ecsave");
        fs::write(&p, save).expect("write the waiting-room save");
        println!("Wrote {}", p.display());
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn t31_cmd(out: &Path) -> ExitCode {
    use ec_sim::t31;
    let t0 = Instant::now();
    let rep = t31::report(t31::T31_SEED);
    let wall = format!("{:.2?}", t0.elapsed());
    let md = t31::markdown(&rep, &build_id(), &wall);
    let path = out.join("t31_report.md");
    fs::write(&path, &md).expect("write T-31 report");
    println!("Wrote {}", path.display());
    // Saves for screenshots: each scenario at the moment that shows it.
    for o in &rep.outcomes {
        if let Some((_, save)) = &o.snap {
            let slug: String = o
                .name
                .to_lowercase()
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
                .collect();
            let p = out.join(format!("t31_{slug}.ecsave"));
            fs::write(&p, save).expect("write T-31 save");
        }
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.checks.iter().all(|c| c.pass) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn t31g2_cmd(out: &Path) -> ExitCode {
    use ec_sim::t31g2;
    let t0 = Instant::now();
    let rep = t31g2::report(t31g2::SEED);
    let wall = format!("{:.2?}", t0.elapsed());
    let md = t31g2::markdown(&rep, &build_id(), &wall);
    let path = out.join("t31g2_report.md");
    fs::write(&path, &md).expect("write T-31 G2 report");
    println!("Wrote {}", path.display());
    // Saves for screenshots: each scenario when the first crew get to work.
    for (slug, _, save) in &rep.snaps {
        let p = out.join(format!("t31g2_{slug}.ecsave"));
        fs::write(&p, save).expect("write T-31 G2 save");
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.checks.iter().all(|c| c.pass) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn t31g4_cmd(out: &Path) -> ExitCode {
    use ec_placeholder_view::t31g4;
    let t0 = Instant::now();
    let rep = t31g4::report(t31g4::SEED);
    let wall = format!("{:.2?}", t0.elapsed());
    let md = t31g4::markdown(&rep, &build_id(), &wall);
    let path = out.join("t31g4_report.md");
    fs::write(&path, &md).expect("write T-31 G4 report");
    println!("Wrote {}", path.display());
    // Saves for pictures: each scene as each new look first shows.
    for (name, _, save) in &rep.snaps {
        let p = out.join(format!("t31g4_{name}.ecsave"));
        fs::write(&p, save).expect("write T-31 G4 save");
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.checks.iter().all(|c| c.pass) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn t33g4_cmd(out: &Path) -> ExitCode {
    use ec_placeholder_view::t33g4;
    let t0 = Instant::now();
    let rep = t33g4::run(t33g4::DAYS);
    let wall = format!("{:.2?}", t0.elapsed());
    let md = t33g4::markdown(&rep, &build_id(), &wall);
    let path = out.join("t33g4_report.md");
    fs::write(&path, &md).expect("write T-33 G4 report");
    println!("Wrote {}", path.display());
    for (name, _, save, _) in &rep.snaps {
        let p = out.join(format!("t33g4_{name}.ecsave"));
        fs::write(&p, save).expect("write T-33 G4 save");
    }
    let checks = t33g4::checks(&rep);
    for c in &checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if checks.iter().all(|c| c.pass) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn t34g4_cmd(out: &Path) -> ExitCode {
    use ec_placeholder_view::t34g4;
    let t0 = Instant::now();
    let rep = t34g4::report(t34g4::SEED);
    let wall = format!("{:.2?}", t0.elapsed());
    let md = t34g4::markdown(&rep, &build_id(), &wall);
    let path = out.join("t34g4_report.md");
    fs::write(&path, &md).expect("write T-34 G4 report");
    println!("Wrote {}", path.display());
    for (name, _, save, _) in &rep.snaps {
        let p = out.join(format!("t34g4_{name}.ecsave"));
        fs::write(&p, save).expect("write T-34 G4 save");
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.checks.iter().all(|c| c.pass) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn t31g2b_cmd(out: &Path) -> ExitCode {
    use ec_sim::{t31g2, t31g2b};
    let t0 = Instant::now();
    let rep = t31g2b::report(t31g2::SEED);
    let wall = format!("{:.2?}", t0.elapsed());
    let md = t31g2b::markdown(&rep, &build_id(), &wall);
    let path = out.join("t31g2b_report.md");
    fs::write(&path, &md).expect("write T-31 G2 part 2 report");
    println!("Wrote {}", path.display());
    for (slug, _, save) in &rep.snaps {
        let p = out.join(format!("t31g2b_{slug}.ecsave"));
        fs::write(&p, save).expect("write T-31 G2 part 2 save");
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.checks.iter().all(|c| c.pass) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn t31g2c_cmd(out: &Path) -> ExitCode {
    use ec_sim::{t31g2, t31g2c};
    let t0 = Instant::now();
    let rep = t31g2c::report(t31g2::SEED);
    let wall = format!("{:.2?}", t0.elapsed());
    let md = t31g2c::markdown(&rep, &build_id(), &wall);
    let path = out.join("t31g2c_report.md");
    fs::write(&path, &md).expect("write T-31 G2 part 3 report");
    println!("Wrote {}", path.display());
    for (slug, _, save) in &rep.snaps {
        let p = out.join(format!("t31g2c_{slug}.ecsave"));
        fs::write(&p, save).expect("write T-31 G2 part 3 save");
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.checks.iter().all(|c| c.pass) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn t31g2d_cmd(out: &Path) -> ExitCode {
    use ec_sim::t31g2d;
    let t0 = Instant::now();
    let rep = t31g2d::report(t31g2d::SEED);
    let wall = format!("{:.2?}", t0.elapsed());
    let md = t31g2d::markdown(&rep, &build_id(), &wall);
    let path = out.join("t31g2d_report.md");
    fs::write(&path, &md).expect("write T-31 G2 part 4 report");
    println!("Wrote {}", path.display());
    for (slug, _, save) in &rep.snaps {
        let p = out.join(format!("t31g2d_{slug}.ecsave"));
        fs::write(&p, save).expect("write T-31 G2 part 4 save");
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.checks.iter().all(|c| c.pass) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn t09_cmd(out: &Path) -> ExitCode {
    use ec_sim::t09;
    let t0 = Instant::now();
    let rep = t09::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = t09::markdown(&rep, &build_id(), &wall);
    let path = out.join("t09_report.md");
    fs::write(&path, &md).expect("write T-09 report");
    println!("Wrote {}", path.display());
    for (slug, _, save) in &rep.snaps {
        let p = out.join(format!("t09_{slug}.ecsave"));
        fs::write(&p, save).expect("write T-09 save");
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn t09b_cmd(out: &Path) -> ExitCode {
    use ec_sim::t09b;
    let t0 = Instant::now();
    let rep = t09b::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = t09b::markdown(&rep, &build_id(), &wall);
    let path = out.join("t09b_report.md");
    fs::write(&path, &md).expect("write T-09 part 2 report");
    println!("Wrote {}", path.display());
    for (slug, _, save) in &rep.snaps {
        let p = out.join(format!("t09b_{slug}.ecsave"));
        fs::write(&p, save).expect("write T-09 part 2 save");
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn t09c_cmd(out: &Path) -> ExitCode {
    use ec_sim::t09c;
    let t0 = Instant::now();
    let rep = t09c::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = t09c::markdown(&rep, &build_id(), &wall);
    let path = out.join("t09c_report.md");
    fs::write(&path, &md).expect("write T-09 part 3 report");
    println!("Wrote {}", path.display());
    for (slug, _, save) in &rep.snaps {
        let p = out.join(format!("t09c_{slug}.ecsave"));
        fs::write(&p, save).expect("write T-09 part 3 save");
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn t09d_cmd(out: &Path) -> ExitCode {
    use ec_sim::t09d;
    let t0 = Instant::now();
    let rep = t09d::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = t09d::markdown(&rep, &build_id(), &wall);
    let path = out.join("t09d_report.md");
    fs::write(&path, &md).expect("write T-09 part 4 report");
    println!("Wrote {}", path.display());
    for (slug, _, save) in &rep.snaps {
        let p = out.join(format!("t09d_{slug}.ecsave"));
        fs::write(&p, save).expect("write T-09 part 4 save");
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn t09e_cmd(out: &Path) -> ExitCode {
    use ec_sim::t09e;
    let t0 = Instant::now();
    let rep = t09e::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = t09e::markdown(&rep, &build_id(), &wall);
    let path = out.join("t09e_report.md");
    fs::write(&path, &md).expect("write T-09 part 5 report");
    println!("Wrote {}", path.display());
    for (slug, _, save) in &rep.snaps {
        let p = out.join(format!("t09e_{slug}.ecsave"));
        fs::write(&p, save).expect("write T-09 part 5 save");
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn works_cmd(out: &Path) -> ExitCode {
    use ec_sim::works_report as wr;
    let t0 = Instant::now();
    let rep = wr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = wr::markdown(&rep, &build_id(), &wall);
    let path = out.join("works_report.md");
    fs::write(&path, &md).expect("write Section 24 report");
    println!("Wrote {}", path.display());
    for (slug, _, save) in &rep.snaps {
        let p = out.join(format!("works_{slug}.ecsave"));
        fs::write(&p, save).expect("write Section 24 save");
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn tenure_cmd(out: &Path) -> ExitCode {
    use ec_sim::tenure_report as tr;
    let t0 = Instant::now();
    let rep = tr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = tr::markdown(&rep, &build_id(), &wall);
    let path = out.join("tenure_report.md");
    fs::write(&path, &md).expect("write Section 39 report");
    println!("Wrote {}", path.display());
    let p = out.join("tenure_village.ecsave");
    fs::write(&p, &rep.save).expect("write Section 39 save");
    println!("Wrote {}", p.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn visitors_cmd(out: &Path) -> ExitCode {
    use ec_sim::visitors_report as vr;
    let t0 = Instant::now();
    let rep = vr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = vr::markdown(&rep, &build_id(), &wall);
    let path = out.join("visitors_report.md");
    fs::write(&path, &md).expect("write Section 41 report");
    println!("Wrote {}", path.display());
    let p = out.join("visitors_weekend.ecsave");
    fs::write(&p, &rep.save).expect("write Section 41 save");
    println!("Wrote {}", p.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Check content packs the way the game will read them (T-13): each
/// against the ones named before it. Prints every problem by line, record
/// and field; fails if any pack would be refused.
fn checkpack_cmd(files: &[String]) -> ExitCode {
    use ec_sim::packs;
    let files: Vec<&String> = files.iter().filter(|f| !f.starts_with("--")).collect();
    if files.is_empty() {
        eprintln!("usage: ec-headless checkpack FILE.ecpack [MORE.ecpack ...]");
        return ExitCode::from(2);
    }
    let mut before: Vec<packs::Pack> = vec![];
    let mut ok = true;
    for f in files {
        let text = match fs::read_to_string(f) {
            Ok(t) => t,
            Err(e) => {
                println!("{f}: cannot read: {e}");
                ok = false;
                continue;
            }
        };
        match packs::check(&text, &before) {
            Ok(p) => {
                println!(
                    "{f}: OK {} version {} ({}): {} building(s)",
                    p.id,
                    p.version,
                    p.title,
                    p.defs.len()
                );
                for d in &p.defs {
                    println!(
                        "  {}  {}  {} m x {} m, {} unit(s), {} door(s), {} job(s), from {}",
                        d.def.id,
                        d.def.name,
                        d.def.width_mm as f64 / 1000.0,
                        d.def.depth_mm as f64 / 1000.0,
                        d.def.units.len(),
                        d.def.accesses.len(),
                        d.def.jobs.len(),
                        d.def.from_year
                    );
                }
                before.push(p);
            }
            Err(diags) => {
                ok = false;
                println!("{f}: REFUSED, {} problem(s):", diags.len());
                for d in diags {
                    println!("  {d}");
                }
            }
        }
    }
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn packs_cmd(out: &Path) -> ExitCode {
    use ec_sim::packs_report as pr;
    let t0 = Instant::now();
    let dir = out.join("packs_saves");
    fs::create_dir_all(&dir).expect("create packs_saves");
    let rep = pr::run_in(&dir);
    let wall = format!("{:.2?}", t0.elapsed());
    let md = pr::markdown(&rep, &build_id(), &wall);
    let path = out.join("packs_report.md");
    fs::write(&path, &md).expect("write Section 43 report");
    println!("Wrote {}", path.display());
    let p = out.join("packs_village.ecsave");
    fs::write(&p, &rep.save).expect("write Section 43 save");
    println!("Wrote {}", p.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn watch_cmd(out: &Path) -> ExitCode {
    use ec_sim::fidelity_report as fr;
    let t0 = Instant::now();
    let rep = fr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = fr::markdown(&rep, &build_id(), &wall);
    let path = out.join("watch_report.md");
    fs::write(&path, &md).expect("write Section 42 report");
    println!("Wrote {}", path.display());
    let p = out.join("watch_mid.ecsave");
    fs::write(&p, &rep.save).expect("write Section 42 save");
    println!("Wrote {}", p.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn buildspeed_cmd(out: &Path) -> ExitCode {
    use ec_sim::build_speed_report as br;
    let t0 = Instant::now();
    let rep = br::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = br::markdown(&rep, &build_id(), &wall);
    let path = out.join("buildspeed_report.md");
    fs::write(&path, &md).expect("write Section 93 report");
    println!("Wrote {}", path.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn closing_cmd(out: &Path) -> ExitCode {
    use ec_sim::closing_report as cr;
    let t0 = Instant::now();
    let rep = cr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = cr::markdown(&rep, &build_id(), &wall);
    let path = out.join("closing_report.md");
    fs::write(&path, &md).expect("write Section 94 report");
    println!("Wrote {}", path.display());
    for c in &rep.checks {
        println!(
            "{} {}: {}",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        );
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn unlocks_cmd(out: &Path) -> ExitCode {
    use ec_sim::unlocks_report as ur;
    let t0 = Instant::now();
    let rep = ur::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = ur::markdown(&rep, &build_id(), &wall);
    let path = out.join("unlocks_report.md");
    fs::write(&path, &md).expect("write Section 92 report");
    println!("Wrote {}", path.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn stats_cmd(out: &Path) -> ExitCode {
    use ec_sim::stats_export_report as sr;
    let t0 = Instant::now();
    let rep = sr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = sr::markdown(&rep, &build_id(), &wall);
    let dir = out.join("stats");
    fs::create_dir_all(&dir).expect("make the stats folder");
    let path = dir.join("stats_report.md");
    fs::write(&path, &md).expect("write Section 91 report");
    println!("Wrote {}", path.display());
    let csv = dir.join("region_stats.csv");
    fs::write(&csv, &rep.csv).expect("write Section 91 CSV");
    println!("Wrote {}", csv.display());
    fs::write(dir.join("METRICS.md"), &rep.doc).expect("write Section 91 metrics");
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn housing_cmd(out: &Path) -> ExitCode {
    use ec_sim::housing_report as hr;
    let t0 = Instant::now();
    let rep = hr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = hr::markdown(&rep, &build_id(), &wall);
    let path = out.join("housing_report.md");
    fs::write(&path, &md).expect("write Section 48 report");
    println!("Wrote {}", path.display());
    let save = out.join("housing_family.ecsave");
    fs::write(&save, &rep.save).expect("write Section 48 save");
    println!("Wrote {}", save.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn delegation_cmd(out: &Path) -> ExitCode {
    use ec_sim::delegation_report as dr;
    let t0 = Instant::now();
    let rep = dr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = dr::markdown(&rep, &build_id(), &wall);
    let path = out.join("delegation_report.md");
    fs::write(&path, &md).expect("write Section 49 report");
    println!("Wrote {}", path.display());
    let save = out.join("delegation_panel.ecsave");
    fs::write(&save, &rep.panel_save).expect("write Section 49 save");
    println!("Wrote {}", save.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn placement_cmd(out: &Path) -> ExitCode {
    use ec_sim::placement_report as pr;
    let t0 = Instant::now();
    let rep = pr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = pr::markdown(&rep, &build_id(), &wall);
    let path = out.join("placement_report.md");
    fs::write(&path, &md).expect("write Section 50 report");
    println!("Wrote {}", path.display());
    let save = out.join("placement_panel.ecsave");
    fs::write(&save, &rep.panel_save).expect("write Section 50 save");
    println!("Wrote {}", save.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn zoning_cmd(out: &Path) -> ExitCode {
    use ec_sim::zoning_report as zr;
    let t0 = Instant::now();
    let rep = zr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = zr::markdown(&rep, &build_id(), &wall);
    let path = out.join("zoning_report.md");
    fs::write(&path, &md).expect("write Section 51 report");
    println!("Wrote {}", path.display());
    for (name, save) in [
        ("zoning_crescent.ecsave", &rep.crescent_save),
        ("zoning_village.ecsave", &rep.village_save),
    ] {
        let p = out.join(name);
        fs::write(&p, save).expect("write Section 51 save");
        println!("Wrote {}", p.display());
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn junctions_cmd(out: &Path) -> ExitCode {
    use ec_sim::jedit_report as jr;
    let t0 = Instant::now();
    let rep = jr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = jr::markdown(&rep, &build_id(), &wall);
    let path = out.join("junctions_report.md");
    fs::write(&path, &md).expect("write Section 53 report");
    println!("Wrote {}", path.display());
    let p = out.join("junctions_edited.ecsave");
    fs::write(&p, &rep.edited_save).expect("write Section 53 save");
    println!("Wrote {}", p.display());
    let p = out.join("junctions_region.ecsave");
    fs::write(&p, &rep.region_save).expect("write Section 53 region save");
    println!("Wrote {}", p.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// `register`: check the launch register (Section 56, T-33) and write
/// `register_report.md`. Run from the repository's top folder.
fn register_cmd(out: &Path) -> ExitCode {
    let file = Path::new("docs/register/launch_register.tsv");
    let Ok(text) = fs::read_to_string(file) else {
        eprintln!(
            "register: run from the repository's top folder ({} not found)",
            file.display()
        );
        return ExitCode::FAILURE;
    };
    let c = register::check(&text, &|p| Path::new(p).exists());
    let path = out.join("register_report.md");
    fs::write(&path, register::markdown(&c, &build_id())).expect("write register report");
    println!("Wrote {}", path.display());
    for st in register::STATUSES {
        println!("{st}: {}", c.count(st));
    }
    for p in &c.problems {
        println!("PROBLEM {p}");
    }
    if c.problems.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn inspection_cmd(out: &Path) -> ExitCode {
    use ec_sim::inspection_report as ir;
    let t0 = Instant::now();
    let rep = ir::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let path = out.join("inspection_report.md");
    fs::write(&path, ir::markdown(&rep, &build_id(), &wall)).expect("write Section 56 report");
    println!("Wrote {}", path.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn castles_cmd(out: &Path) -> ExitCode {
    use ec_sim::castle_report as cr;
    let t0 = Instant::now();
    let rep = cr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let path = out.join("castle_report.md");
    fs::write(&path, cr::markdown(&rep, &build_id(), &wall)).expect("write Section 58 report");
    println!("Wrote {}", path.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn landmarks_cmd(out: &Path) -> ExitCode {
    use ec_sim::landmark_report as lr;
    let t0 = Instant::now();
    let rep = lr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let path = out.join("landmark_report.md");
    fs::write(&path, lr::markdown(&rep, &build_id(), &wall)).expect("write Section 59 report");
    println!("Wrote {}", path.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn conurbation_cmd(out: &Path) -> ExitCode {
    use ec_sim::conurbation_report as cr;
    let t0 = Instant::now();
    let rep = cr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let path = out.join("conurbation_report.md");
    fs::write(&path, cr::markdown(&rep, &build_id(), &wall)).expect("write Section 66 report");
    println!("Wrote {}", path.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn masterplan_cmd(out: &Path) -> ExitCode {
    use ec_sim::masterplan_report as mr;
    let t0 = Instant::now();
    let rep = mr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let path = out.join("masterplan_report.md");
    fs::write(&path, mr::markdown(&rep, &build_id(), &wall)).expect("write Section 67 report");
    println!("Wrote {}", path.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn t30g5_cmd(out: &Path) -> ExitCode {
    use ec_sim::t30g5;
    let t0 = Instant::now();
    let rep = t30g5::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let path = out.join("t30g5_report.md");
    fs::write(&path, t30g5::markdown(&rep, &build_id(), &wall)).expect("write Section 69 report");
    println!("Wrote {}", path.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn t31g5_cmd(out: &Path) -> ExitCode {
    use ec_sim::t31g5;
    let t0 = Instant::now();
    let rep = t31g5::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let path = out.join("t31g5_report.md");
    fs::write(&path, t31g5::markdown(&rep, &build_id(), &wall)).expect("write Section 70 report");
    println!("Wrote {}", path.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Section 72 (T-20 at G5): the stress day at each size, in turn in this
/// process (smallest first, so each size's memory is read after the ones
/// before it were dropped).
fn t20g5_cmd(out: &Path, sizes: &[usize]) -> ExitCode {
    use ec_sim::{scale, t20g5};
    let t0 = Instant::now();
    let dir = out.join("t20g5");
    fs::create_dir_all(&dir).expect("t20g5 dir");
    let mut runs = Vec::new();
    for &n in sizes {
        let t = Instant::now();
        let reg = scale::region(n, scale::SEED);
        let r = t20g5::stress(reg, &rss_kb);
        eprintln!(
            "{n}: {} residents, day {:.2} s stressed, {:.2} s unstressed ({:.0} s in all)",
            r.residents,
            r.day_s,
            r.plain_s,
            t.elapsed().as_secs_f64()
        );
        fs::write(dir.join(format!("minutes_{n}.csv")), &r.minutes_csv).expect("write minutes");
        fs::write(dir.join(format!("hourly_{n}.csv")), &r.hourly_csv).expect("write hours");
        runs.push(r);
    }
    let host = format!(
        "{} {}, {} cores",
        std::env::consts::OS,
        std::env::consts::ARCH,
        std::thread::available_parallelism().map_or(0, |n| n.get())
    );
    let wall = format!("{:.0} s", t0.elapsed().as_secs_f64());
    let md = t20g5::markdown(&runs, &host, &build_id(), &wall);
    let path = dir.join("report.md");
    fs::write(&path, &md).expect("write Section 72 report");
    println!("Wrote {}", path.display());
    let cks = t20g5::checks(&runs);
    for c in &cks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if cks.iter().all(|c| c.pass) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn market_cmd(out: &Path) -> ExitCode {
    use ec_sim::calendar_report as cr;
    let t0 = Instant::now();
    let rep = cr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let path = out.join("market_report.md");
    fs::write(&path, cr::markdown(&rep, &build_id(), &wall)).expect("write Section 68 report");
    println!("Wrote {}", path.display());
    for (stem, save) in &rep.saves {
        let p = out.join(format!("{stem}.ecsave"));
        fs::write(&p, save).expect("write a Section 68 save");
        println!("Wrote {}", p.display());
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn wet_cmd(out: &Path) -> ExitCode {
    use ec_sim::wet_report as wr;
    let t0 = Instant::now();
    let rep = wr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let path = out.join("wet_report.md");
    fs::write(&path, wr::markdown(&rep, &build_id(), &wall)).expect("write Section 60 report");
    println!("Wrote {}", path.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn terrain_cmd(out: &Path) -> ExitCode {
    use ec_sim::terrain_report as tr;
    let t0 = Instant::now();
    let rep = tr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let dir = out.join("terrain");
    fs::create_dir_all(&dir).expect("make out/terrain");
    let pic = format!("ground_{}.png", tr::SEED);
    write_png(&dir.join(&pic), &rep.picture);
    fs::write(
        dir.join("report.md"),
        tr::markdown(&rep, &build_id(), &wall, &pic),
    )
    .expect("write Section 73 report");
    fs::write(dir.join("seeds.csv"), tr::csv(&rep)).expect("write Section 73 table");
    println!("Wrote {}", dir.join("report.md").display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn looks_cmd(out: &Path) -> ExitCode {
    use ec_sim::looks_report as lr;
    let t0 = Instant::now();
    let rep = lr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let dir = out.join("looks");
    fs::create_dir_all(&dir).expect("make out/looks");
    fs::write(
        dir.join("report.md"),
        lr::markdown(&rep, &build_id(), &wall),
    )
    .expect("write Section 74 report");
    println!("Wrote {}", dir.join("report.md").display());
    // The street for the game's pictures (EC_LOAD).
    let street = dir.join("looks_street.ecsave");
    lr::show_street()
        .save_to_path(&street)
        .expect("write the looks street");
    println!("Wrote {}", street.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn freedom_cmd(out: &Path) -> ExitCode {
    use ec_sim::freedom_report as fr;
    let t0 = Instant::now();
    let rep = fr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let dir = out.join("freedom");
    fs::create_dir_all(&dir).expect("make out/freedom");
    fs::write(
        dir.join("report.md"),
        fr::markdown(&rep, &build_id(), &wall),
    )
    .expect("write Section 75 report");
    println!("Wrote {}", dir.join("report.md").display());
    let street = dir.join("freedom_street.ecsave");
    fr::show_street()
        .save_to_path(&street)
        .expect("write the freedom street");
    println!("Wrote {}", street.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn demolition_cmd(out: &Path) -> ExitCode {
    use ec_sim::demolition_report as dr;
    let t0 = Instant::now();
    let rep = dr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let dir = out.join("demolition");
    fs::create_dir_all(&dir).expect("make out/demolition");
    fs::write(
        dir.join("report.md"),
        dr::markdown(&rep, &build_id(), &wall),
    )
    .expect("write Section 76 report");
    println!("Wrote {}", dir.join("report.md").display());
    let street = dir.join("demolition_street.ecsave");
    dr::show_street()
        .save_to_path(&street)
        .expect("write the demolition street");
    println!("Wrote {}", street.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn replace_cmd(out: &Path) -> ExitCode {
    use ec_sim::replace_report as rr;
    let t0 = Instant::now();
    let rep = rr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let dir = out.join("replace");
    fs::create_dir_all(&dir).expect("make out/replace");
    fs::write(
        dir.join("report.md"),
        rr::markdown(&rep, &build_id(), &wall),
    )
    .expect("write Section 78 report");
    println!("Wrote {}", dir.join("report.md").display());
    let save = dir.join("replace_lane.ecsave");
    rr::show_lane().save_to_path(&save).expect("write the lane");
    println!("Wrote {}", save.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn proplines_cmd(out: &Path) -> ExitCode {
    use ec_sim::prop_lines_report as pr;
    let t0 = Instant::now();
    let rep = pr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let dir = out.join("proplines");
    fs::create_dir_all(&dir).expect("make out/proplines");
    fs::write(
        dir.join("report.md"),
        pr::markdown(&rep, &build_id(), &wall),
    )
    .expect("write Section 81 report");
    println!("Wrote {}", dir.join("report.md").display());
    let save = dir.join("proplines_lane.ecsave");
    pr::lined().save_to_path(&save).expect("write the lane");
    println!("Wrote {}", save.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn paint_cmd(out: &Path) -> ExitCode {
    use ec_sim::ground_paint_report as pr;
    let t0 = Instant::now();
    let rep = pr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let dir = out.join("paint");
    fs::create_dir_all(&dir).expect("make out/paint");
    fs::write(
        dir.join("report.md"),
        pr::markdown(&rep, &build_id(), &wall),
    )
    .expect("write Section 82 report");
    println!("Wrote {}", dir.join("report.md").display());
    let save = dir.join("paint_lane.ecsave");
    pr::painted().save_to_path(&save).expect("write the lane");
    println!("Wrote {}", save.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn modules_cmd(out: &Path) -> ExitCode {
    use ec_sim::modules_report as pr;
    let t0 = Instant::now();
    let rep = pr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let dir = out.join("modules");
    fs::create_dir_all(&dir).expect("make out/modules");
    fs::write(
        dir.join("report.md"),
        pr::markdown(&rep, &build_id(), &wall),
    )
    .expect("write Section 83 report");
    println!("Wrote {}", dir.join("report.md").display());
    let save = dir.join("modules_lane.ecsave");
    pr::extended().save_to_path(&save).expect("write the lane");
    println!("Wrote {}", save.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn hogs_cmd(out: &Path) -> ExitCode {
    use ec_sim::hog_ways_report as pr;
    let t0 = Instant::now();
    let rep = pr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let dir = out.join("hogs");
    fs::create_dir_all(&dir).expect("make out/hogs");
    fs::write(
        dir.join("report.md"),
        pr::markdown(&rep, &build_id(), &wall),
    )
    .expect("write Section 85 report");
    println!("Wrote {}", dir.join("report.md").display());
    let save = dir.join("hog_street.ecsave");
    pr::night_street()
        .save_to_path(&save)
        .expect("write the street");
    println!("Wrote {}", save.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn site_cmd(out: &Path) -> ExitCode {
    use ec_sim::site_report as pr;
    let t0 = Instant::now();
    let rep = pr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let dir = out.join("site");
    fs::create_dir_all(&dir).expect("make out/site");
    fs::write(
        dir.join("report.md"),
        pr::markdown(&rep, &build_id(), &wall),
    )
    .expect("write Section 84 report");
    println!("Wrote {}", dir.join("report.md").display());
    let save = dir.join("site_street.ecsave");
    pr::mid_works().save_to_path(&save).expect("write the lane");
    println!("Wrote {}", save.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn props_cmd(out: &Path) -> ExitCode {
    use ec_sim::props_report as pr;
    let t0 = Instant::now();
    let rep = pr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let dir = out.join("props");
    fs::create_dir_all(&dir).expect("make out/props");
    fs::write(
        dir.join("report.md"),
        pr::markdown(&rep, &build_id(), &wall),
    )
    .expect("write Section 80 report");
    println!("Wrote {}", dir.join("report.md").display());
    let save = dir.join("props_lane.ecsave");
    pr::dressed().save_to_path(&save).expect("write the lane");
    println!("Wrote {}", save.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn roads_cmd(out: &Path) -> ExitCode {
    use ec_sim::road_design_report as rr;
    let t0 = Instant::now();
    let rep = rr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let dir = out.join("roads");
    fs::create_dir_all(&dir).expect("make out/roads");
    fs::write(
        dir.join("report.md"),
        rr::markdown(&rep, &build_id(), &wall),
    )
    .expect("write Section 79 report");
    println!("Wrote {}", dir.join("report.md").display());
    let save = dir.join("roads_street.ecsave");
    rr::show_street()
        .save_to_path(&save)
        .expect("write the street");
    println!("Wrote {}", save.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn ponds_cmd(out: &Path) -> ExitCode {
    use ec_sim::ponds_report as pr;
    let t0 = Instant::now();
    let rep = pr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let dir = out.join("ponds");
    fs::create_dir_all(&dir).expect("make out/ponds");
    write_png(&dir.join("pit.png"), &rep.picture);
    fs::write(
        dir.join("report.md"),
        pr::markdown(&rep, &build_id(), &wall, "pit.png"),
    )
    .expect("write Section 77 report");
    println!("Wrote {}", dir.join("report.md").display());
    let save = dir.join("ponds_pit.ecsave");
    pr::show_pit()
        .save_to_path(&save)
        .expect("write the pit street");
    println!("Wrote {}", save.display());
    let save = dir.join("ponds_brim.ecsave");
    pr::show_brim()
        .save_to_path(&save)
        .expect("write the brook over its valley");
    println!("Wrote {}", save.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn write_png(path: &Path, p: &ec_sim::terrain_report::Picture) {
    let file = fs::File::create(path).expect("make the picture");
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), p.width, p.height);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut wr = enc.write_header().expect("picture header");
    wr.write_image_data(&p.rgb).expect("picture data");
}

fn review_cmd(out: &Path) -> ExitCode {
    use ec_sim::review_report as rr;
    let t0 = Instant::now();
    let rep = rr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let path = out.join("review_report.md");
    fs::write(&path, rr::markdown(&rep, &build_id(), &wall)).expect("write Section 62 report");
    println!("Wrote {}", path.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn recovery_cmd(out: &Path) -> ExitCode {
    use ec_sim::recovery_report as rr;
    let t0 = Instant::now();
    let rep = rr::run(&out.join("recovery_scratch"));
    let wall = format!("{:.2?}", t0.elapsed());
    let md = rr::markdown(&rep, &build_id(), &wall);
    let path = out.join("recovery_report.md");
    fs::write(&path, &md).expect("write Section 55 report");
    println!("Wrote {}", path.display());
    let p = out.join("recovery_diagnostics.md");
    fs::write(&p, &rep.diagnostics).expect("write Section 55 diagnostics");
    println!("Wrote {}", p.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// `saveinfo FILE...`: a read-only look at each save (never loads or
/// changes it).
fn saveinfo_cmd(files: &[String]) -> ExitCode {
    let mut ok = true;
    for f in files.iter().filter(|a| !a.starts_with("--")) {
        let p = Path::new(f);
        let name = ec_sim::savefile::file_name(p);
        match fs::read(p) {
            Ok(b) => {
                let t = String::from_utf8_lossy(&b);
                let l = ec_sim::savefile::look(&t);
                ok &= l.sound();
                for line in l.lines(&name) {
                    println!("{line}");
                }
            }
            Err(e) => {
                ok = false;
                println!("{name}: {e}");
            }
        }
    }
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// `migrate FILE... [--dry-run]`: each save in this build's layout, the
/// original kept as FILE.pre-migration; a dry run only says what would
/// change.
fn migrate_cmd(args: &[String]) -> ExitCode {
    let dry = args.iter().any(|a| a == "--dry-run");
    let mut ok = true;
    for f in args.iter().filter(|a| !a.starts_with("--")) {
        let p = Path::new(f);
        let name = ec_sim::savefile::file_name(p);
        match ec_sim::savefile::migrate(p, dry, &build_id(), stamp()) {
            Ok(m) => {
                println!(
                    "{name}: {}",
                    match (m.converted, dry) {
                        (false, _) => "already in this build's layout",
                        (true, true) => "would be converted (dry run: nothing written)",
                        (true, false) => "converted",
                    }
                );
                for n in m.notes.iter().chain(&m.wrote) {
                    println!("  {n}");
                }
            }
            Err(e) => {
                ok = false;
                println!("{e}");
            }
        }
    }
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// `recover FILE`: open a save the way the game does (recovering if it
/// will not load) and, if it needed recovering, write what was recovered
/// to FILE.recovered with a diagnostics report beside it.
fn recover_cmd(args: &[String]) -> ExitCode {
    let Some(f) = args.iter().find(|a| !a.starts_with("--")) else {
        eprintln!("usage: ec_headless recover FILE");
        return ExitCode::FAILURE;
    };
    match ec_sim::savefile::recover_file(Path::new(f), &build_id(), stamp()) {
        Ok(m) => {
            println!("{m}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            println!("{e}");
            if Path::new(&format!("{f}.diagnostics.md")).exists() {
                println!(
                    "Wrote {}.diagnostics.md",
                    ec_sim::savefile::file_name(Path::new(f))
                );
            }
            ExitCode::FAILURE
        }
    }
}

fn redevelop_cmd(out: &Path) -> ExitCode {
    use ec_sim::redevelop_report as rr;
    let t0 = Instant::now();
    let rep = rr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = rr::markdown(&rep, &build_id(), &wall);
    let path = out.join("redevelop_report.md");
    fs::write(&path, &md).expect("write Section 54 report");
    println!("Wrote {}", path.display());
    for (name, body) in [
        ("redevelop_halfway.ecsave", &rep.mid_save),
        ("redevelop_street.ecsave", &rep.end_save),
    ] {
        let p = out.join(name);
        fs::write(&p, body).expect("write Section 54 save");
        println!("Wrote {}", p.display());
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn region_cmd(out: &Path) -> ExitCode {
    use ec_sim::regiongen_report as rr;
    let t0 = Instant::now();
    let rep = rr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = rr::markdown(&rep, &build_id(), &wall);
    let path = out.join("region_report.md");
    fs::write(&path, &md).expect("write Section 52 report");
    println!("Wrote {}", path.display());
    for (name, save) in [
        ("region_made.ecsave", &rep.made_save),
        ("region_lived.ecsave", &rep.lived_save),
    ] {
        let p = out.join(name);
        fs::write(&p, save).expect("write Section 52 save");
        println!("Wrote {}", p.display());
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn wildlife_cmd(out: &Path) -> ExitCode {
    use ec_sim::wildlife_report as wr;
    let t0 = Instant::now();
    let rep = wr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = wr::markdown(&rep, &build_id(), &wall);
    let path = out.join("wildlife_report.md");
    fs::write(&path, &md).expect("write Section 47 report");
    println!("Wrote {}", path.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn transit_cmd(out: &Path) -> ExitCode {
    use ec_sim::lines_report as lr;
    let t0 = Instant::now();
    let rep = lr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = lr::markdown(&rep, &build_id(), &wall);
    let path = out.join("transit_report.md");
    fs::write(&path, &md).expect("write Section 46 report");
    println!("Wrote {}", path.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn utilities_cmd(out: &Path) -> ExitCode {
    use ec_sim::utilities_report as ur;
    let t0 = Instant::now();
    let rep = ur::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = ur::markdown(&rep, &build_id(), &wall);
    let path = out.join("utilities_report.md");
    fs::write(&path, &md).expect("write Section 45 report");
    println!("Wrote {}", path.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn gateway_cmd(out: &Path) -> ExitCode {
    use ec_sim::gateway_report as gr;
    let t0 = Instant::now();
    let rep = gr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = gr::markdown(&rep, &build_id(), &wall);
    let path = out.join("gateway_report.md");
    fs::write(&path, &md).expect("write Section 40 report");
    println!("Wrote {}", path.display());
    let p = out.join("gateway_shut.ecsave");
    fs::write(&p, &rep.save).expect("write Section 40 save");
    println!("Wrote {}", p.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn grants_cmd(out: &Path) -> ExitCode {
    use ec_sim::grants_report as gr;
    let t0 = Instant::now();
    let rep = gr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = gr::markdown(&rep, &build_id(), &wall);
    let path = out.join("grants_report.md");
    fs::write(&path, &md).expect("write Section 38 report");
    println!("Wrote {}", path.display());
    let p = out.join("grants_two_villages.ecsave");
    fs::write(&p, &rep.save).expect("write Section 38 save");
    println!("Wrote {}", p.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn funerals_cmd(out: &Path) -> ExitCode {
    use ec_sim::funerals_report as fr;
    let t0 = Instant::now();
    let rep = fr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = fr::markdown(&rep, &build_id(), &wall);
    let path = out.join("funerals_report.md");
    fs::write(&path, &md).expect("write Section 26 report");
    println!("Wrote {}", path.display());
    for (slug, _, save) in &rep.snaps {
        let p = out.join(format!("funerals_{slug}.ecsave"));
        fs::write(&p, save).expect("write Section 26 save");
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn condition_cmd(out: &Path) -> ExitCode {
    use ec_sim::condition_report as cr;
    let t0 = Instant::now();
    let rep = cr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = cr::markdown(&rep, &build_id(), &wall);
    let path = out.join("condition_report.md");
    fs::write(&path, &md).expect("write Section 28 report");
    println!("Wrote {}", path.display());
    let p = out.join("condition_no_repairs_year4.ecsave");
    fs::write(&p, &rep.neglected_save).expect("write Section 28 save");
    println!(
        "Wrote {} (building {} is the worst kept home)",
        p.display(),
        rep.neglected_building.0
    );
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn villages_cmd(out: &Path) -> ExitCode {
    use ec_sim::villages_report as vr;
    let t0 = Instant::now();
    let rep = vr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = vr::markdown(&rep, &build_id(), &wall);
    let path = out.join("villages_report.md");
    fs::write(&path, &md).expect("write Section 31 report");
    println!("Wrote {}", path.display());
    let p = out.join("villages_three.ecsave");
    fs::write(&p, &rep.save).expect("write Section 31 save");
    println!("Wrote {}", p.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.checks.iter().all(|c| c.pass) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn fire_cmd(out: &Path) -> ExitCode {
    use ec_sim::fire_report as fr;
    let t0 = Instant::now();
    let rep = fr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = fr::markdown(&rep, &build_id(), &wall);
    let path = out.join("fire_report.md");
    fs::write(&path, &md).expect("write Section 33 report");
    println!("Wrote {}", path.display());
    let p = out.join("fire_evening.ecsave");
    fs::write(&p, &rep.save).expect("write Section 33 save");
    println!("Wrote {}", p.display());
    let p = out.join("fire_on_the_way.ecsave");
    fs::write(&p, &rep.save_mid).expect("write Section 33 save");
    println!("Wrote {}", p.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.checks.iter().all(|c| c.pass) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn medical_cmd(out: &Path) -> ExitCode {
    use ec_sim::medical_report as mr;
    let t0 = Instant::now();
    let rep = mr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = mr::markdown(&rep, &build_id(), &wall);
    let path = out.join("medical_report.md");
    fs::write(&path, &md).expect("write Section 34 report");
    println!("Wrote {}", path.display());
    let p = out.join("medical_evening.ecsave");
    fs::write(&p, &rep.save).expect("write Section 34 save");
    println!("Wrote {}", p.display());
    let p = out.join("medical_on_the_way.ecsave");
    fs::write(&p, &rep.save_mid).expect("write Section 34 save");
    println!("Wrote {}", p.display());
    let p = out.join("medical_cut_off.ecsave");
    fs::write(&p, &rep.save_cut).expect("write Section 34 save");
    println!(
        "Wrote {} (the patient is RES-{:04})",
        p.display(),
        rep.cut_patient
    );
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.checks.iter().all(|c| c.pass) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn t19_cmd(out: &Path) -> ExitCode {
    use ec_sim::t19;
    let t0 = Instant::now();
    let rep = t19::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = t19::markdown(&rep, &build_id(), &wall);
    let path = out.join("t19_report.md");
    fs::write(&path, &md).expect("write T-19 report");
    println!("Wrote {}", path.display());
    let p = out.join("t19_burst_main.ecsave");
    fs::write(&p, &rep.year.save).expect("write T-19 save");
    println!("Wrote {}", p.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.checks.iter().all(|c| c.pass) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn soak_cmd(out: &Path) -> ExitCode {
    use ec_sim::soak;
    let t0 = Instant::now();
    let rep = soak::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = soak::markdown(&rep, &build_id(), &wall);
    let path = out.join("soak_report.md");
    fs::write(&path, &md).expect("write soak report");
    println!("Wrote {}", path.display());
    let p = out.join("soak_halfway.ecsave");
    fs::write(&p, &rep.runs[0].half_save).expect("write soak save");
    println!("Wrote {}", p.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.checks.iter().all(|c| c.pass) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn rail_cmd(out: &Path) -> ExitCode {
    use ec_sim::rail_report as rr;
    let t0 = Instant::now();
    let rep = rr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = rr::markdown(&rep, &build_id(), &wall);
    let path = out.join("rail_report.md");
    fs::write(&path, &md).expect("write Section 35 report");
    println!("Wrote {}", path.display());
    let p = out.join("rail_platform.ecsave");
    fs::write(&p, &rep.save_platform).expect("write Section 35 save");
    println!("Wrote {}", p.display());
    let p = out.join("rail_on_board.ecsave");
    fs::write(&p, &rep.save_on_board).expect("write Section 35 save");
    println!("Wrote {}", p.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.checks.iter().all(|c| c.pass) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn shared_cmd(out: &Path) -> ExitCode {
    use ec_sim::shared_report as sr;
    let t0 = Instant::now();
    let rep = sr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = sr::markdown(&rep, &build_id(), &wall);
    let path = out.join("shared_report.md");
    fs::write(&path, &md).expect("write Section 32 report");
    println!("Wrote {}", path.display());
    let p = out.join("shared_waiting.ecsave");
    fs::write(&p, &rep.save).expect("write Section 32 save");
    println!("Wrote {}", p.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.checks.iter().all(|c| c.pass) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn winter_cmd(out: &Path) -> ExitCode {
    use ec_sim::winter_report as wr;
    let t0 = Instant::now();
    let rep = wr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = wr::markdown(&rep, &build_id(), &wall);
    let path = out.join("winter_report.md");
    fs::write(&path, &md).expect("write Section 30 report");
    println!("Wrote {}", path.display());
    for (name, save) in [
        ("winter_icy_morning", &rep.ice_save),
        ("winter_snow_day", &rep.snow_save),
    ] {
        if save.is_empty() {
            continue;
        }
        let p = out.join(format!("{name}.ecsave"));
        fs::write(&p, save).expect("write Section 30 save");
        println!("Wrote {}", p.display());
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.checks.iter().all(|c| c.pass) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn defences_cmd(out: &Path) -> ExitCode {
    use ec_sim::defences_report as dr;
    let t0 = Instant::now();
    let rep = dr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = dr::markdown(&rep, &build_id(), &wall);
    let path = out.join("defences_report.md");
    fs::write(&path, &md).expect("write Section 29 report");
    println!("Wrote {}", path.display());
    let p = out.join("defences_storm.ecsave");
    fs::write(&p, &rep.storm_save).expect("write Section 29 save");
    println!("Wrote {}", p.display());
    let p = out.join("defences_wall_peak.ecsave");
    fs::write(&p, &rep.peak_save).expect("write Section 29 save");
    println!("Wrote {}", p.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn eras_cmd(out: &Path) -> ExitCode {
    use ec_sim::eras_report as er;
    let t0 = Instant::now();
    let rep = er::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = er::markdown(&rep, &build_id(), &wall);
    let path = out.join("eras_report.md");
    fs::write(&path, &md).expect("write Section 27 report");
    println!("Wrote {}", path.display());
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn regional_cmd(out: &Path) -> ExitCode {
    use ec_sim::regional_report as rr;
    let t0 = Instant::now();
    let rep = rr::run();
    let wall = format!("{:.2?}", t0.elapsed());
    let md = rr::markdown(&rep, &build_id(), &wall);
    let path = out.join("regional_report.md");
    fs::write(&path, &md).expect("write Section 25 report");
    println!("Wrote {}", path.display());
    for (slug, _, save) in &rep.snaps {
        let p = out.join(format!("regional_{slug}.ecsave"));
        fs::write(&p, save).expect("write Section 25 save");
    }
    for c in &rep.checks {
        println!("{} {}", if c.pass { "PASS" } else { "FAIL" }, c.name);
    }
    if rep.all_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn t30_cmd(out: &Path) -> ExitCode {
    use ec_sim::t30;
    let t0 = Instant::now();
    let rep = t30::report(t30::T30_SEED);
    let wall = format!("{:.2?}", t0.elapsed());
    let md = t30::markdown(&rep, &build_id(), &wall);
    let path = out.join("t30_report.md");
    fs::write(&path, &md).expect("write T-30 report");
    // Saves for screenshots: the crossroads at its busiest under lights, and
    // with the banned turn, each with a driver who is waiting.
    let f = t30::crossroads(t30::T30_SEED);
    for (c, name) in [
        (t30::Control::Lights, "t30_crossroads_lights"),
        (t30::Control::NoRightTurn, "t30_crossroads_ban"),
    ] {
        let o = t30::run(&f, c, None);
        let (_, w) = t30::run_world(&f, c, None, Some(o.busiest.0));
        let waiting: Vec<String> = w
            .traffic
            .movers
            .iter()
            .filter(|m| m.queued)
            .filter_map(|m| match (m.id, w.mover_wait_line(m.id)) {
                (ec_sim::model::MoverId::Car(v), Some(l)) => match w.transport.vehicle(v).state {
                    ec_sim::model::VehicleState::Driven(r) => Some(format!("{} {l}", r.0)),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        fs::write(out.join(format!("{name}.ecsave")), w.save_string()).expect("write save");
        fs::write(
            out.join(format!("{name}.txt")),
            format!(
                "junction {} at {}; {} queued\n{}\n",
                f.j.0,
                ec_sim_core::time::fmt_tick(w.tick),
                o.busiest.1,
                waiting.join("\n")
            ),
        )
        .expect("write note");
    }
    // People on foot: waiting for the green man, and a driver giving way
    // at a zebra.
    let f = t30::crossroads_on_foot(t30::T30_SEED);
    for (c, name) in [
        (t30::Control::OnFootSignals, "t30_on_foot_signals"),
        (t30::Control::OnFootZebras, "t30_on_foot_zebras"),
    ] {
        let o = t30::run(&f, c, None);
        let at = if c == t30::Control::OnFootSignals {
            o.kerb_busiest.0
        } else {
            o.yield_busiest.0
        };
        let (_, w) = t30::run_world(&f, c, None, Some(at));
        let mut lines: Vec<String> = w
            .walkers
            .walkers
            .iter()
            .filter_map(|x| {
                w.walker_wait_line(x.who)
                    .map(|l| format!("{} {l}", x.who.0))
            })
            .collect();
        lines.extend(w.traffic.movers.iter().filter_map(|m| {
            let l = w.mover_wait_line(m.id)?;
            match m.id {
                ec_sim::model::MoverId::Car(v) => match w.transport.vehicle(v).state {
                    ec_sim::model::VehicleState::Driven(r) => Some(format!("{} {l}", r.0)),
                    _ => None,
                },
                _ => None,
            }
        }));
        fs::write(out.join(format!("{name}.ecsave")), w.save_string()).expect("write save");
        fs::write(
            out.join(format!("{name}.txt")),
            format!(
                "junction {} at {}\n{}\n",
                f.j.0,
                ec_sim_core::time::fmt_tick(w.tick),
                lines.join("\n")
            ),
        )
        .expect("write note");
    }
    // Someone who gave up waiting behind the queue at the lights, a few
    // seconds into walking round to cross at the junction (G1 decision 8).
    let c = t30::Control::OnFootLights;
    let o = t30::run(&f, c, None);
    if let Some((rid, seen)) = o.round_at.first().copied() {
        let (_, w) = t30::run_world(&f, c, None, Some(seen + 8));
        fs::write(out.join("t30_walk_round.ecsave"), w.save_string()).expect("write save");
        fs::write(
            out.join("t30_walk_round.txt"),
            format!(
                "junction {} at {}\nresident {}: {}\n  {}\n",
                f.j.0,
                ec_sim_core::time::fmt_tick(w.tick),
                rid.0,
                w.resident(rid).last_note,
                w.walker_replan_line(rid).unwrap_or_default()
            ),
        )
        .expect("write note");
    }
    let pass = rep.checks.iter().filter(|c| c.pass).count();
    println!(
        "T-30 G2: {pass} of {} checks pass\nWrote {}",
        rep.checks.len(),
        path.display()
    );
    if pass == rep.checks.len() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn t07_cmd(out: &Path) -> ExitCode {
    use ec_sim::t07;
    let t0 = Instant::now();
    let rep = t07::run();
    let wall = t0.elapsed();
    let money = |p: i64| format!("£{}.{:02}", p / 100, (p % 100).abs());
    let mut md = String::new();
    md.push_str("# T-07 village economy\n\n");
    md.push_str(&format!(
        "- Fixture: {} v{}\n- Seed: 0x{:X}\n- Build: {}\n- {} days; the county road is closed at {:02}:{:02} on the first day from {} with a crate due, and reopened at {:02}:{:02}\n- Final state hash: {:016x}\n- Hourly invariant checks: {}\n- Wall time: {:.2?}\n\n",
        t07::T07_NAME,
        t07::T07_VERSION,
        rep.seed,
        build_id(),
        t07::T07_DAYS,
        t07::CLOSED_AT.0,
        t07::CLOSED_AT.1,
        t07::CLOSURE_DAY,
        t07::REOPENED_AT.0,
        t07::REOPENED_AT.1,
        rep.final_hash,
        rep.hourly_checks,
        wall
    ));
    md.push_str("| Result | Check | Detail |\n|---|---|---|\n");
    for c in &rep.checks {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail.replace('|', "/")
        ));
    }
    md.push_str("\n## Player actions\n\n");
    for p in &rep.player_actions {
        md.push_str(&format!("- {p}\n"));
    }
    md.push_str("\n## The held crate\n\n```\n");
    for l in &rep.held_crate {
        md.push_str(l);
        md.push('\n');
    }
    md.push_str("```\n\n## Wages for time worked\n\n");
    md.push_str("| Payday | Employee | Minutes at work in shift | Paid | Expected |\n|---|---|---|---|---|\n");
    for (day, who, mins, paid, want) in &rep.wage_rows {
        md.push_str(&format!(
            "| day {day} | {who} | {mins} | {} | {} |\n",
            money(*paid),
            money(*want)
        ));
    }
    md.push_str("\n## Books at the end\n\n```\n");
    for l in &rep.books {
        md.push_str(l);
        md.push('\n');
    }
    md.push_str("```\n");
    fs::write(out.join("t07_report.md"), &md).unwrap();
    print!("{md}");
    println!("\nWrote {}/t07_report.md", out.display());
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

/// Peak resident memory of this process (Linux), in kB.
fn peak_rss_kb() -> Option<u64> {
    let s = fs::read_to_string("/proc/self/status").ok()?;
    s.lines()
        .find_map(|l| l.strip_prefix("VmHWM:"))
        .and_then(|v| v.trim().trim_end_matches("kB").trim().parse().ok())
}

/// T-15 G2: the scaling curves. Each rung runs in its own process (this
/// program, `scale-rung`), one after another, so each has its own memory.
fn scale_cmd(out: &Path, sizes: &[usize], run: bool) -> ExitCode {
    use ec_sim::scale;
    let exe = std::env::current_exe().expect("own path");
    let dir = out.join("scale_rungs");
    fs::create_dir_all(&dir).expect("rung dir");
    let mut rungs = Vec::new();
    for &n in sizes {
        let file = dir.join(format!("rung_{n}.txt"));
        let t = Instant::now();
        if run {
            let _ = fs::remove_file(&file);
            let st = std::process::Command::new(&exe)
                .arg("scale-rung")
                .arg(n.to_string())
                .arg(&file)
                .status();
            match st {
                Ok(s) if s.success() => {}
                other => {
                    eprintln!("rung {n}: {other:?}");
                    return ExitCode::FAILURE;
                }
            }
        }
        let Ok(text) = fs::read_to_string(&file) else {
            eprintln!("rung {n}: no {}", file.display());
            return ExitCode::FAILURE;
        };
        match scale::Rung::from_text(&text) {
            Ok(r) => {
                eprintln!(
                    "rung {n}: {} residents, day {:.2} s ({:.0} s in all)",
                    r.residents,
                    r.day_s,
                    t.elapsed().as_secs_f64()
                );
                rungs.push(r)
            }
            Err(e) => {
                eprintln!("rung {n}: {e}");
                return ExitCode::FAILURE;
            }
        }
    }
    let host = format!(
        "{} {}, {} cores",
        std::env::consts::OS,
        std::env::consts::ARCH,
        std::thread::available_parallelism().map_or(0, |n| n.get())
    );
    let md = scale::markdown(&rungs, &host, &build_id());
    fs::write(out.join("scale_report.md"), &md).expect("write report");
    print!("{md}");
    println!("Wrote {}", out.join("scale_report.md").display());
    if scale::checks(&rungs).iter().all(|c| c.pass) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// One rung of `scale`, written to FILE.
fn scale_rung_cmd(args: &[String]) -> ExitCode {
    use ec_sim::scale;
    let (Some(n), Some(file)) = (args.first().and_then(|a| a.parse().ok()), args.get(1)) else {
        eprintln!("usage: ec_headless scale-rung N FILE");
        return ExitCode::FAILURE;
    };
    let reg = scale::region(n, scale::SEED);
    let world = rss_kb();
    let (mut r, reg) = scale::rung_in(reg);
    let now = rss_kb();
    drop(reg);
    r.rss_world_mb = world.map(|k| k as f64 / 1024.0);
    r.rss_peak_mb = peak_rss_kb()
        .or_else(|| world.max(now))
        .map(|k| k as f64 / 1024.0);
    fs::write(file, r.to_text()).expect("write rung");
    ExitCode::SUCCESS
}

/// Benchmark ladder: towns of increasing size, each laid out from a blank map
/// through ordinary build commands and filled by arriving households.
fn ladder_cmd(out: &Path, sizes: &[usize]) -> ExitCode {
    use ec_sim::town::{build_town, Mix};
    let mut txt = format!(
        "# Benchmark ladder\nbuild: {}\nhost_os: {} {}\n\
Each rung: blank map -> town_commands (BuildRoad/PlaceBuilding) -> newcomers until every home is taken -> 1 simulated day timed.\n\
RSS is the whole process after the rung (rungs run in order in one process).\n\n\
| target | mix | residents | households | buildings | edges | build+fill s | fill days | day wall s | sim s per wall s | busy tick p50/p95/p99 ns | max tick ms (at) | save KB | save+load ms | RSS MB | invariants | hash |\n\
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n",
        build_id(),
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    let mut ok = true;
    for &n in sizes {
        let (mix, avg) = if n <= 300 {
            (Mix::Village, 2.7)
        } else {
            (Mix::Dense, 2.0)
        };
        let homes = ((n as f64) / avg).ceil() as usize;
        let t = Instant::now();
        let (mut w, b) = build_town(0x00EC_1ADD, homes, mix, 10);
        let build_s = t.elapsed().as_secs_f64();
        if !b.rejected.is_empty() {
            eprintln!(
                "rung {n}: {} rejected commands, first: {}",
                b.rejected.len(),
                b.rejected[0]
            );
        }
        let start = w.tick;
        let end = start + TICKS_PER_DAY;
        let mut busy = Vec::new();
        let mut max_ns = 0u128;
        let mut max_at = start;
        let t_day = Instant::now();
        while w.tick < end {
            let has_event = w.events.keys().next().is_some_and(|k| k.0 <= w.tick);
            if !has_event {
                // Same result as stepping; only busy ticks are timed.
                let next = w.events.keys().next().map(|k| k.0).unwrap_or(end).min(end);
                w.run_until(next);
                continue;
            }
            let at = w.tick;
            let t = Instant::now();
            w.step();
            let ns = t.elapsed().as_nanos();
            if ns > max_ns {
                max_ns = ns;
                max_at = at;
            }
            busy.push(ns);
        }
        let day_s = t_day.elapsed().as_secs_f64();
        busy.sort_unstable();
        let t_save = Instant::now();
        let save = w.save_string();
        let back = ec_sim::World::load_string(&save).expect("reload");
        let save_ms = t_save.elapsed().as_secs_f64() * 1000.0;
        let same = back.save_string() == save;
        let inv = w.check_invariants();
        ok &= inv.is_empty() && same && b.rejected.is_empty();
        txt.push_str(&format!(
            "| {n} | {mix:?} | {} | {} | {} | {} | {build_s:.2} | {} | {day_s:.2} | {:.0} | {}/{}/{} | {:.2} ({}) | {} | {save_ms:.0}{} | {:.0} | {} | {:016x} |\n",
            w.residents.len(),
            w.households.len(),
            w.buildings.len() - 1,
            w.graph.edges.iter().filter(|e| !e.removed).count(),
            b.days_to_fill,
            TICKS_PER_DAY as f64 / day_s,
            pct(&busy, 0.5),
            pct(&busy, 0.95),
            pct(&busy, 0.99),
            max_ns as f64 / 1e6,
            ec_sim_core::time::fmt_tick(max_at),
            save.len() / 1024,
            if same { "" } else { " MISMATCH" },
            rss_kb().unwrap_or(0) as f64 / 1024.0,
            inv.len(),
            w.state_hash(),
        ));
        eprintln!("rung {n} done");
    }
    let file = unique(out, &format!("bench_ladder_{}", stamp()));
    fs::write(&file, &txt).unwrap();
    print!("{txt}");
    println!("Wrote {}", file.display());
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Villagers' lifecycle evidence: a filled village run for `years` villager
/// years (28 game days each), year by year, with the books, the care rule
/// and determinism checked along the way.
fn life_cmd(out: &Path, years: u64) -> ExitCode {
    use ec_sim::life::{year_of, Departure, YEAR_DAYS};
    use ec_sim::model::ResState;
    use ec_sim::town::{build_town, Mix};
    const SEED: u64 = 0x00EC_11FE;
    const HOMES: usize = 150;
    let t0 = Instant::now();
    let run = |years: u64,
               rows: &mut Vec<String>,
               notes: &mut Vec<String>,
               cars: &mut Vec<String>,
               buses: &mut Vec<String>| {
        let (mut w, b) = build_town(SEED, HOMES, Mix::Village, 10);
        // A bus stop beside the spine street, near the county road.
        w.submit(ec_sim::world::Command::PlaceBuilding {
            def: "ec.bus_stop".into(),
            front: ec_sim_core::PosMm::new(284_000, 12_000, 0),
            rot: 3,
        })
        .expect("bus stop");
        let mut bus_before = ec_sim::model::BusStats::default();
        let start_day = w.tick / TICKS_PER_DAY + 1;
        notes.push(format!(
            "Village of {HOMES} homes filled in {} days: {} people in {} households",
            b.days_to_fill,
            w.population(),
            w.live_households()
        ));
        let mut care_checks = 0u64;
        let mut care_bad = 0u64;
        let mut mid_hash = None;
        let first_year = year_of(start_day);
        let mut km_before = 0i64;
        let mut drives_failed = 0u64;
        let mut spent_before = 0i64;
        for y in 0..years {
            let end = (first_year + y) * YEAR_DAYS + 1;
            while w.tick < at(end, 0, 0) {
                let next = w.tick + 3600;
                w.run_until(next);
                care_checks += 1;
                care_bad += w.care_violations().len() as u64;
            }
            if y == years / 2 {
                // Save, load and carry on: both copies must agree a year on.
                let saved = w.save_string();
                let mut b = ec_sim::World::load_string(&saved).expect("load");
                let t = at(end + YEAR_DAYS, 0, 0);
                let mut a = w.clone();
                a.run_until(t);
                b.run_until(t);
                mid_hash = Some((a.state_hash() == b.state_hash(), a.state_hash()));
            }
            let year = first_year + y;
            let yb = w
                .life
                .years
                .iter()
                .find(|x| x.year == year)
                .cloned()
                .unwrap_or_default();
            let live = || w.residents.iter().filter(|r| r.state != ResState::Gone);
            let band = |lo: u32, hi: u32| live().filter(|r| (lo..=hi).contains(&r.age)).count();
            let inv = w.check_invariants();
            // Cars and work in the towns this year.
            let km: i64 = w.transport.vehicles.iter().map(|v| v.driven_m).sum::<i64>() / 1000;
            let spent: i64 = w
                .ledger
                .iter()
                .filter(|e| {
                    matches!(
                        e.reason.as_str(),
                        "fuel" | "car tax and insurance" | "bought a used car"
                    )
                })
                .map(|e| e.amount)
                .sum();
            let failed = w.transport.failed_drives;
            let held = w
                .transport
                .posts
                .iter()
                .filter(|j| w.jobs[j.index()].holder.is_some())
                .count();
            let live_cars = w
                .transport
                .vehicles
                .iter()
                .filter(|v| v.state != ec_sim::model::VehicleState::Gone)
                .count();
            cars.push(format!(
                "| {year} | {held} | {live_cars} | {} | {} | {} | {} |",
                w.transport.vehicles.len() - live_cars,
                km - km_before,
                money_text(spent - spent_before),
                failed.saturating_sub(drives_failed)
            ));
            km_before = km;
            spent_before = spent;
            drives_failed = failed;
            let st = w.bus.stats.clone();
            let by_bus = w
                .transport
                .posts
                .iter()
                .filter_map(|j| w.jobs[j.index()].holder)
                .filter(|r| w.commuter_car(*r).is_none())
                .count();
            buses.push(format!(
                "| {year} | {by_bus} | {} | {} | {} | {} | {} | {} | {} |",
                st.runs - bus_before.runs,
                st.boardings - bus_before.boardings,
                money_text(st.fares_p - bus_before.fares_p),
                st.left_behind - bus_before.left_behind,
                st.calls_cancelled - bus_before.calls_cancelled,
                st.gave_up - bus_before.gave_up,
                w.bus.buses.len()
            ));
            bus_before = st;
            rows.push(format!(
                "| {year} | {} | {} | {} / {} / {} / {} | {} | {} | {} | {} | {} | {} | {} | {} |",
                w.population(),
                w.live_households(),
                band(0, 2),
                band(3, 16),
                band(17, 66),
                band(67, 200),
                yb.births,
                yb.deaths,
                yb.couples,
                yb.new_households,
                yb.moved_away,
                yb.came_of_age,
                yb.retirements,
                if inv.is_empty() {
                    "pass".to_string()
                } else {
                    inv.join("; ")
                }
            ));
        }
        notes.push(format!(
            "Hourly care checks: {care_checks}, children found without an adult: {care_bad}"
        ));
        let cs = &w.contact.stats;
        notes.push(format!(
                "People, dogs and vehicles (SYS-27): {} dogs came with their households; someone stepped into a road {} times; {} close vehicle-body pairs swept; drivers braked for someone {} times; crossings of a street away from a junction: {} (waited {} s in all, longest {} s); contacts: {}",
                w.dogs.len(),
                cs.exposures,
                cs.pair_ticks,
                cs.brakes,
                cs.street_crossings,
                cs.street_waited,
                cs.street_longest,
                w.contact.incidents.len()
            ));
        for l in w.incident_lines().into_iter().take(10) {
            notes.push(format!("Contact: {l}"));
        }
        (w, mid_hash)
    };
    let mut rows = Vec::new();
    let mut notes = Vec::new();
    let mut cars = Vec::new();
    let mut buses = Vec::new();
    let (w, mid) = run(years, &mut rows, &mut notes, &mut cars, &mut buses);
    let wall = t0.elapsed();
    let (w2, _) = run(
        years,
        &mut Vec::new(),
        &mut Vec::new(),
        &mut Vec::new(),
        &mut Vec::new(),
    );
    let same = w.state_hash() == w2.state_hash();
    let mut md = String::new();
    md.push_str("# Villagers' lifecycle (SYS-08): ten villager years\n\n");
    md.push_str(&format!(
        "- Seed: 0x{SEED:X}\n- Build: {}\n- A villager year is {YEAR_DAYS} game days (founder decision 2026-12-11)\n- {years} villager years after the village fills; final state hash {:016x}\n- Run twice from scratch: {}\n- Saved mid-run, loaded and run on a year: {}\n- Wall time (one run): {:.2?}\n",
        build_id(),
        w.state_hash(),
        if same { "identical hashes" } else { "HASHES DIFFER" },
        match mid {
            Some((true, h)) => format!("identical ({h:016x})"),
            Some((false, _)) => "DIFFERENT".into(),
            None => "not run".into(),
        },
        wall
    ));
    for n in &notes {
        md.push_str(&format!("- {n}\n"));
    }
    md.push_str("\n## Year by year\n\nPeople by age: babies (0-2) / children (3-16) / adults (17-66) / retired (67+).\n\n");
    md.push_str("| Year | People | Households | By age | Born | Died | Couples | New homes | Moved away | Left school | Retired | Invariants |\n|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for r in &rows {
        md.push_str(r);
        md.push('\n');
    }
    md.push_str("\n## Cars and work in the towns (SYS-10 part 1)\n\nVillagers with no work in the village drive to posts in the towns (one post for every four homes). Cars are never removed: sold ones stay on the books.\n\n");
    md.push_str("| Year | Posts held | Cars | Sold | Km driven | Spent on cars | Drives that could not set off |\n|---|---|---|---|---|---|---|\n");
    for r in &cars {
        md.push_str(r);
        md.push('\n');
    }
    md.push_str("\n## The county bus (SYS-10 part 2a)\n\nOne bus stop beside the spine street. Villagers with no car who find no work in the village take the hourly bus to posts in the towns. Runs and boardings count every bus and every person getting on; duplicates are second buses put on after people were left behind.\n\n");
    md.push_str("| Year | Go to work by bus | Runs | Boardings | Fares | Left behind (bus full) | Calls missed | Gave up and missed work | Buses |\n|---|---|---|---|---|---|---|---|---|\n");
    for r in &buses {
        md.push_str(r);
        md.push('\n');
    }
    md.push_str("\n## Remembered (first twelve who died or moved away)\n\n");
    for a in w.life.archive.iter().take(12) {
        let day = a.at / TICKS_PER_DAY + 1;
        md.push_str(&format!(
            "- {}, aged {}: {} ({}), {}\n",
            a.name,
            a.age,
            match a.how {
                Departure::Died => "died",
                Departure::MovedAway => "moved away",
            },
            a.reason,
            ec_sim::life::season_label(day)
        ));
    }
    if let Some((baby, _)) = w.life.born.first() {
        let r = w.resident(*baby);
        md.push_str(&format!(
            "\n## The first baby born in the village: {}\n\n",
            r.name
        ));
        for l in w.life_story(*baby) {
            md.push_str(&format!("- {l}\n"));
        }
        let fam: Vec<String> = r
            .kin
            .iter()
            .map(|k| format!("{} ({})", w.resident(k.who).name, k.rel.inverse().label()))
            .collect();
        md.push_str(&format!("- Family: {}\n", fam.join(", ")));
    }
    md.push_str("\n## Village panel at the end\n\n```\n");
    for l in w.life_lines() {
        md.push_str(&l);
        md.push('\n');
    }
    md.push_str("```\n");
    let path = out.join("life_report.md");
    fs::write(&path, md).expect("write report");
    // The town as it ends, for a look in the builder (EC_LOAD).
    w.save_to_path(&out.join("life_town.ecsave"))
        .expect("save the town");
    println!("Wrote {}", path.display());
    let ok = same
        && matches!(mid, Some((true, _)))
        && rows.iter().all(|r| r.ends_with("| pass |"))
        && notes.iter().any(|n| n.ends_with("without an adult: 0"))
        && w.contact.incidents.is_empty();
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Pence as pounds, for reports.
fn money_text(p: i64) -> String {
    format!("\u{a3}{}.{:02}", p / 100, p % 100)
}
