//! Section 85: hedgehog highways (GP-010A). `ec_headless hogs`.

use crate::acceptance::Check;
use crate::props::{kind_named, KINDS};
use crate::redevelop_report::{street_world, TERRACE};
use crate::wildlife::Species;
use crate::works::WorksMode;
use crate::world::{Command, World};
use ec_sim_core::time::at;
use ec_sim_core::PosMm;

#[derive(Clone, Debug, Default)]
pub struct HogReport {
    pub checks: Vec<Check>,
    pub samples: Vec<String>,
}

impl HogReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn check(rep: &mut HogReport, name: &str, pass: bool, detail: impl Into<String>) {
    rep.checks.push(Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    });
}

/// Market Street with wild animals, its terrace's back gardens fenced
/// (with a hedgehog gap in each boundary if `gaps`).
pub fn fenced(gaps: bool) -> World {
    let mut w = street_world();
    let _ = w.submit(Command::SetWildlife { on: true });
    let _ = w.submit(Command::FenceGardens {
        zone: TERRACE,
        gaps,
    });
    w
}

/// The street with hedgehog highways, at 23:00 on night 3 (hedgehogs
/// out): for pictures.
pub fn night_street() -> World {
    let mut w = fenced(true);
    w.run_until(at(3, 23, 0));
    w
}

/// Hedgehog legs over nights 1 to `days` (at 23:00 each).
fn legs(w: &mut World, days: u64) -> Vec<(PosMm, PosMm)> {
    let mut v = vec![];
    for d in 1..=days {
        w.run_until(at(d, 23, 0));
        for a in &w.wildlife.animals {
            if a.species == Species::Hedgehog {
                v.extend(a.round.windows(2).map(|s| (s[0].pos, s[1].pos)));
            }
        }
    }
    v.sort_by_key(|l| (l.0.x, l.0.y, l.1.x, l.1.y));
    v.dedup();
    v
}

pub fn run() -> HogReport {
    let mut rep = HogReport::default();
    let fence = kind_named("fence").expect("fence");

    // 1. The garden-layout tool.
    let w = fenced(true);
    let (all, open) = w.hog_links();
    let panels = w
        .props
        .list
        .iter()
        .filter(|p| p.kind == fence && !p.removed)
        .count();
    check(
        &mut rep,
        "Fence gardens fences each back garden once, a gap in each boundary",
        all == panels && open >= 1 && w.check_invariants().is_empty(),
        format!("{panels} fence panels, {open} with a hedgehog gap, one to each garden boundary"),
    );

    // 2. Shut fences are kept to.
    let mut shut = fenced(false);
    let bar = shut.hog_barriers();
    let l = legs(&mut shut, 6);
    let through = l.iter().filter(|(p, q)| !bar.clear(*p, *q)).count();
    check(
        &mut rep,
        "No hedgehog goes through a fence without a gap",
        !l.is_empty() && through == 0,
        format!(
            "{} hedgehog legs over 6 nights, {through} through a shut fence",
            l.len()
        ),
    );

    // 3. Gaps are used.
    let mut open_w = fenced(true);
    let bar = open_w.hog_barriers();
    let gaps: Vec<PosMm> = bar.gaps.iter().map(|g| g.at).collect();
    let l = legs(&mut open_w, 6);
    let by_gap = l
        .iter()
        .filter(|(p, q)| gaps.contains(p) || gaps.contains(q))
        .count();
    let stray = l
        .iter()
        .filter(|(p, q)| !bar.via(*p, *q).is_empty() && !gaps.contains(p) && !gaps.contains(q))
        .count();
    check(
        &mut rep,
        "Hedgehogs go from garden to garden through the gaps",
        by_gap > 0 && stray == 0,
        format!(
            "{} hedgehog legs over 6 nights, {by_gap} through a gap, {stray} over a fence elsewhere",
            l.len()
        ),
    );
    rep.samples.push(format!(
        "Shut: {} legs; with highways: {} legs, {by_gap} by the gaps",
        legs(&mut fenced(false), 6).len(),
        l.len()
    ));

    // 4. One gap at a time, only in a fence.
    let mut w = fenced(false);
    let p = w
        .props
        .list
        .iter()
        .position(|x| x.kind == fence)
        .unwrap_or(0) as u32;
    let cut = w.submit(Command::HedgehogGap { prop: p, on: true });
    let lines = w.hog_lines(p);
    let filled = w.submit(Command::HedgehogGap { prop: p, on: false });
    let bench = kind_named("bench").expect("bench");
    let _ = w.submit(Command::PlaceProp {
        kind: bench,
        at: PosMm::new(150_000, -10_000, 0),
        face_x: 0,
        face_y: 1,
    });
    let b = w.props.list.len() as u32 - 1;
    let not_bench = w.submit(Command::HedgehogGap { prop: b, on: true });
    check(
        &mut rep,
        "A gap is cut in one panel, filled in again, and only in a fence",
        cut.is_ok() && filled.is_ok() && not_bench.is_err(),
        format!(
            "{}; {}; a bench: {}",
            cut.clone().unwrap_or_else(|e| e),
            lines.join(" / "),
            not_bench.err().unwrap_or_default()
        ),
    );
    if let Ok(m) = cut {
        rep.samples.push(m);
    }

    // 5. Hedges are no barrier.
    let mut h = street_world();
    let hedge = kind_named("hedge").expect("hedge");
    let hedged = h.submit(Command::PropLine {
        kind: hedge,
        a: PosMm::new(140_000, -30_000, 0),
        b: PosMm::new(180_000, -30_000, 0),
        bend: None,
        spacing_mm: crate::prop_lines::default_spacing(hedge),
    });
    check(
        &mut rep,
        "A hedge is no barrier to a hedgehog",
        hedged.is_ok() && h.hog_barriers().is_empty(),
        hedged.unwrap_or_else(|e| e),
    );

    // 6. Saved, replayed, priced.
    let w = night_street();
    let back = World::load_string(&w.save_string());
    let same = back
        .as_ref()
        .is_ok_and(|b| b.state_hash() == w.state_hash() && b.hog_gaps == w.hog_gaps);
    let mut again = World::blank(w.seed);
    for j in &w.journal {
        again.run_until(j.tick);
        let _ = again.submit(j.command.clone());
    }
    again.run_until(w.tick);
    check(
        &mut rep,
        "Saved and loaded, and made again from the journal, the same",
        same && again.state_hash() == w.state_hash(),
        format!(
            "{} gaps saved; hash {:016x}",
            w.hog_gaps.panels.len(),
            w.state_hash()
        ),
    );
    let mut mgmt = street_world();
    let _ = mgmt.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: 0,
    });
    let q = mgmt.works_quote(&Command::FenceGardens {
        zone: TERRACE,
        gaps: true,
    });
    let want = q.as_ref().map(|q| q.p);
    let fenced_p = panels as i64 * KINDS[fence as usize].price_p
        + w.hog_gaps.panels.len() as i64 * crate::hog_ways::GAP_P;
    check(
        &mut rep,
        "In Management the fences and gaps are paid for",
        want == Some(fenced_p),
        match q {
            Some(q) => format!("{}: {}", q.what, crate::works::pounds(q.p)),
            None => "no quote".into(),
        },
    );
    rep
}

pub fn markdown(r: &HogReport, build: &str, wall: &str) -> String {
    let pass = r.checks.iter().filter(|c| c.pass).count();
    let mut s = format!(
        "# Section 85: hedgehog highways (GP-010A)\n\nBuild {build}, {wall}. {pass}/{} checks pass.\n\n",
        r.checks.len()
    );
    for c in &r.checks {
        s.push_str(&format!(
            "- [{}] {}: {}\n",
            if c.pass { "x" } else { " " },
            c.name,
            c.detail
        ));
    }
    s.push_str("\n## What the game says\n\n");
    for l in &r.samples {
        s.push_str(&format!("- {l}\n"));
    }
    s
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_check_passes() {
        let r = super::run();
        for c in &r.checks {
            assert!(c.pass, "{}: {}", c.name, c.detail);
        }
    }
}
