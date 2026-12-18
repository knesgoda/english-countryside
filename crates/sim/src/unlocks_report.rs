//! Section 92 evidence: custom unlock settings (GP-092).
//!
//! Checks the two settings on real worlds: progression opens content as
//! the village grows and everything-at-once opens it all; and in relaxed
//! (creative) era mode, what is built before its time is recorded as a
//! fictional choice while historical mode keeps the village authentic.
//! Worlds that never touch the settings save exactly as before.

use crate::acceptance::Check;
use crate::eras::EraMode;
use crate::unlocks::*;
use crate::world::{Command, World};
use ec_sim_core::PosMm;
use ec_sim_geography::junction::CrossingKind;

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

pub struct UnlocksReport {
    pub checks: Vec<Check>,
    pub lines: Vec<String>,
}

impl UnlocksReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

fn place(def: &str, x: i64, y: i64) -> Command {
    Command::PlaceBuilding {
        def: def.into(),
        front: PosMm::new(x * 1000, y * 1000, 0),
        rot: 0,
    }
}

/// A zebra on the village's first crossing (the eras report's village).
fn zebra(w: &World) -> Command {
    let x = w
        .junctions
        .crossings
        .iter()
        .find(|x| !x.removed)
        .map(|x| x.id)
        .expect("a crossing");
    Command::SetCrossing {
        crossing: x,
        kind: CrossingKind::Zebra,
    }
}

pub fn run() -> UnlocksReport {
    let mut checks = Vec::new();
    let mut lines = Vec::new();

    // ---- 1. nothing changes unless asked
    let region = crate::soak::region(0xEC37_0001, false).w;
    let text = region.save_string();
    checks.push(check(
        "A world that never changes the setting saves as before",
        region.unlocks == Unlocks::default() && !text.contains("\nunlocks"),
        format!(
            "{} residents, unlocks: {}",
            region.population(),
            region.unlocks.mode.label()
        ),
    ));

    // ---- 2. progression in an empty village
    let mut street = crate::redevelop_report::street_world();
    let r = street.submit(Command::SetUnlocks {
        mode: UnlockMode::Progression,
    });
    let school = street.unlocked("ec.school");
    let cottage = street.unlocked("ec.cottage");
    let pack_free = street.unlocked("custom.anything").is_ok();
    let pv = street.preview_building("ec.school", PosMm::new(150_000, 30_000, 0), 0);
    lines.push(format!(
        "Empty village, progression: {}; school: {}; cottage: {}",
        r.clone().unwrap_or_else(|e| e),
        school.clone().err().unwrap_or("open".into()),
        if cottage.is_ok() { "open" } else { "closed" }
    ));
    checks.push(check(
        "As the village grows: a hamlet has homes and shops, not yet a school",
        r.is_ok()
            && school.as_ref().is_err_and(|e| e.contains("50 residents"))
            && cottage.is_ok()
            && pack_free
            && !pv.ok
            && pv
                .reason
                .as_deref()
                .is_some_and(|x| x.contains("50 residents")),
        format!(
            "school refused ({}); the placing preview says the same",
            school.err().unwrap_or_default()
        ),
    ));

    // ---- 3. a grown village: tiers reached are open, the next is not
    // (A few days on, the region has grown past 150.)
    let mut grown = region.clone();
    grown.run_until(ec_sim_core::time::at(
        ec_sim_core::time::day_of(grown.tick) + 4,
        8,
        0,
    ));
    grown
        .submit(Command::SetUnlocks {
            mode: UnlockMode::Progression,
        })
        .expect("progression");
    let station = grown.submit(place("ec.station", 150, 30));
    let open: Vec<&str> = TIERS
        .iter()
        .filter(|t| t.opens.iter().all(|id| grown.unlocked(id).is_ok()))
        .map(|t| t.name)
        .collect();
    lines.extend(grown.unlock_lines());
    checks.push(check(
        "A grown village has the steps it reached; the next stays shut",
        open == vec!["village", "large village"]
            && station.as_ref().is_err_and(|e| e.contains("400 residents")),
        format!(
            "{} residents: open {open:?}; station: {}",
            grown.population(),
            station.err().unwrap_or("built".into())
        ),
    ));

    // ---- 4. a step once reached stays open
    let mut shrunk = crate::redevelop_report::street_world();
    shrunk.unlocks.mode = UnlockMode::Progression;
    shrunk.unlocks.peak = 160;
    checks.push(check(
        "A step once reached stays open when the village shrinks",
        shrunk.unlocked("ec.fire_station").is_ok()
            && shrunk.unlocked("ec.station").is_err()
            && shrunk.population() < 150,
        format!(
            "160 residents at most, {} now: fire station open, station shut",
            shrunk.population()
        ),
    ));

    // ---- 5. everything at once is always the player's to choose
    let back = street.submit(Command::SetUnlocks {
        mode: UnlockMode::Immediate,
    });
    checks.push(check(
        "Everything at once can always be chosen, and says it is a choice",
        back.as_ref().is_ok_and(|m| m.contains("your choice"))
            && street.unlocked("ec.school").is_ok()
            && street.unlocked("ec.metro_station").is_ok(),
        back.unwrap_or_else(|e| e),
    ));

    // ---- 6. a save keeps the setting, the peak and the fictions; the
    // journal replays them
    let saved = grown.save_string();
    let back = World::load_string(&saved);
    checks.push(check(
        "A save keeps the setting and what was reached",
        back.as_ref()
            .is_ok_and(|b| b.unlocks == grown.unlocks && b.state_hash() == grown.state_hash()),
        format!(
            "mode {}, peak {}",
            grown.unlocks.mode.label(),
            grown.unlocks.peak
        ),
    ));

    // ---- 7. fiction and authenticity
    let mut hist = crate::eras_report::village_world(Some((2026, EraMode::Historical)));
    hist.calendar.start_year = 1940;
    let z_hist = hist.submit(zebra(&hist));
    let mut relaxed = crate::eras_report::village_world(Some((2026, EraMode::Relaxed)));
    relaxed.calendar.start_year = 1940;
    let z_rel = relaxed.submit(zebra(&relaxed));
    let fictions = relaxed
        .fictional_choices()
        .map(|f| f.to_vec())
        .unwrap_or_default();
    let auth_rel = relaxed.unlock_lines();
    let auth_hist = hist.unlock_lines();
    lines.extend(auth_rel.iter().cloned());
    lines.extend(auth_hist.iter().cloned());
    checks.push(check(
        "In relaxed mode a thing built before its time is a fictional choice; historical mode stays authentic",
        z_hist.is_err()
            && z_rel.is_ok()
            && fictions.len() == 1
            && fictions[0].def == "crossing.zebra"
            && fictions[0].from_year > fictions[0].year
            && auth_rel.iter().any(|l| l.contains("1 fictional choice"))
            && auth_hist.iter().any(|l| l.contains("Authenticity: historical")),
        format!(
            "1940, zebra crossing: historical {}; relaxed built, recorded {:?}",
            z_hist.err().unwrap_or("built".into()),
            fictions
                .iter()
                .map(|f| format!("{} in {} (from {})", f.def, f.year, f.from_year))
                .collect::<Vec<_>>()
        ),
    ));
    let replayed = World::load_string(&relaxed.save_string());
    checks.push(check(
        "Fictional choices are kept in the save",
        replayed.is_ok_and(|r| r.unlocks.fictions == relaxed.unlocks.fictions),
        "loaded back the same",
    ));

    UnlocksReport { checks, lines }
}

pub fn markdown(rep: &UnlocksReport, build: &str, wall: &str) -> String {
    let mut s = format!(
        "# Section 92: custom unlock settings\n\nBuild: {build}. Wall time: {wall}.\n\n\
         GP-092 \"Custom unlock settings\": choose immediate content unlock or progression; distinguish fictional creative override from historical authenticity. \
         Run it: `cargo run --release -p ec_headless -- unlocks`.\n\n## Checks: {} of {}\n\n",
        rep.checks.iter().filter(|c| c.pass).count(),
        rep.checks.len()
    );
    for c in &rep.checks {
        s.push_str(&format!(
            "- **{}** {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    s.push_str("\n## What the panel says\n\n");
    for l in &rep.lines {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str("\n## The steps\n\n| Step | Residents (most ever) | Opens |\n| --- | --- | --- |\n| hamlet | 0 | everything else (homes, shops, pub, workshop, farm, streets, paths, signs, flood works, content packs' own) |\n");
    for t in TIERS.iter() {
        s.push_str(&format!(
            "| {} | {} | {} |\n",
            t.name,
            t.residents,
            t.opens.join(", ")
        ));
    }
    s
}
