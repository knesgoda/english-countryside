//! Section 81: lines of props (GP-004). `ec_headless proplines`.

use crate::acceptance::Check;
use crate::geo::EdgeKind;
use crate::placement::EditHistory;
use crate::prop_lines::default_spacing;
use crate::props::{kind_named, KINDS};
use crate::replace_report::{lane, m};
use crate::world::{Command, World};
use ec_sim_core::PosMm;
use std::time::Instant;

#[derive(Clone, Debug, Default)]
pub struct LinesReport {
    pub checks: Vec<Check>,
    pub samples: Vec<String>,
}

impl LinesReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn check(rep: &mut LinesReport, name: &str, pass: bool, detail: impl Into<String>) {
    rep.checks.push(Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    });
}

pub fn line(id: &str, a: PosMm, b: PosMm, bend: Option<PosMm>, spacing: Option<i64>) -> Command {
    let kind = kind_named(id).expect("a kind");
    Command::PropLine {
        kind,
        a,
        b,
        bend,
        spacing_mm: spacing.unwrap_or(default_spacing(kind)),
    }
}

/// The lane with a footpath off it, a hedge along the far side (a gap for
/// the path), lamps at 30 m, a curved avenue of trees and a fence.
pub fn lined() -> World {
    let mut w = lane();
    let _ = w.submit(Command::BuildRoad {
        a: m(200, 0),
        b: m(200, -50),
        kind: EdgeKind::Footpath,
        bend: None,
        raised: false,
    });
    for c in [
        line("lamp", m(110, -7), m(290, -7), None, None),
        line("hedge", m(110, -15), m(290, -15), None, None),
        line("tree", m(120, -25), m(280, -25), Some(m(200, -70)), None),
        line("fence", m(230, -45), m(290, -45), None, None),
    ] {
        w.submit(c).expect("a line");
    }
    w
}

pub fn run() -> LinesReport {
    let mut rep = LinesReport::default();
    let w0 = lane();

    let mut w = w0.clone();
    let mut h = EditHistory::new();
    let before = w.state_hash();
    let t = Instant::now();
    let msg = h.submit(&mut w, line("hedge", m(110, -15), m(290, -15), None, None));
    let took = t.elapsed();
    let n = w.props_standing().len();
    let undone = h.undo(&mut w).is_ok() && w.state_hash() == before;
    check(
        &mut rep,
        "A straight hedge, end to end, placed and taken back as one build",
        msg.is_ok() && n == 95 && undone,
        format!(
            "{}; one undo takes all {n} back; {:.1} ms",
            msg.clone().unwrap_or_else(|e| e),
            took.as_secs_f64() * 1000.0
        ),
    );

    let w = lined();
    let gap = w
        .props_standing()
        .iter()
        .filter(|(_, p, _)| p.kind == kind_named("hedge").unwrap_or(0))
        .all(|(_, p, _)| (p.at.x - 200_000).abs() > 1_000);
    let said = w
        .journal
        .iter()
        .filter(|j| j.accepted)
        .map(|j| j.message.clone())
        .find(|r| r.contains("Hedge") && r.contains("left out"))
        .unwrap_or_default();
    check(
        &mut rep,
        "A hedge leaves a gap where a path crosses it, saying so",
        gap && !said.is_empty(),
        said.clone(),
    );
    rep.samples.push(said);

    let trees: Vec<PosMm> = w
        .props_standing()
        .iter()
        .filter(|(_, p, _)| p.kind == kind_named("tree").unwrap_or(0))
        .map(|(_, p, _)| p.at)
        .collect();
    let even = trees
        .windows(2)
        .all(|p| (9_000..=10_000).contains(&p[0].dist_mm(p[1])));
    check(
        &mut rep,
        "A curved avenue of trees keeps its spacing round the bend",
        trees.len() >= 15 && even && trees.iter().any(|p| p.y < -40_000),
        format!(
            "{} trees, each 9 to 10 m from the last along the curve",
            trees.len()
        ),
    );

    let lamps = w
        .props_standing()
        .iter()
        .filter(|(_, p, _)| p.kind == kind_named("lamp").unwrap_or(0))
        .count();
    check(
        &mut rep,
        "Lamps along the lane at the usual 30 m",
        lamps == 6,
        format!("{lamps} lamps along 180 m: 7 spots, the one at 90 m would block the footpath"),
    );

    let mut x = w0.clone();
    let tries = [
        (
            "spacing too close",
            line("lamp", m(110, -9), m(290, -9), None, Some(100)),
        ),
        (
            "too many",
            line("bollard", m(110, -9), m(800, -9), None, Some(1_000)),
        ),
        (
            "all in the road",
            line("bench", m(110, -1), m(290, -1), None, None),
        ),
    ];
    let mut said = Vec::new();
    let mut ok = true;
    for (what, c) in tries {
        match x.submit(c) {
            Err(e) => said.push(format!("{what}: \"{e}\"")),
            Ok(_) => ok = false,
        }
    }
    check(
        &mut rep,
        "What cannot be drawn is refused, saying why",
        ok,
        said.join("; "),
    );

    let w = lined();
    let loaded = World::load_string(&w.save_string())
        .map(|y| y.state_hash() == w.state_hash())
        .unwrap_or(false);
    let mut again = World::blank(78);
    for j in &w.journal {
        again.run_until(j.tick);
        let _ = again.submit(j.command.clone());
    }
    again.run_until(w.tick);
    let replayed = again.state_hash() == w.state_hash();
    check(
        &mut rep,
        "A save and the journal give the same world",
        loaded && replayed,
        format!(
            "{} props from 4 lines; loaded {loaded}, replayed {replayed}",
            w.props_standing().len()
        ),
    );

    let mut x = w0.clone();
    let _ = x.submit(Command::SetPublicWorks {
        mode: crate::works::WorksMode::Management,
        grant_p: 0,
    });
    let q = x.works_quote(&line("lamp", m(110, -7), m(290, -7), None, None));
    check(
        &mut rep,
        "In Management one quote pays for the whole line",
        q.as_ref().is_some_and(|q| q.p == 7 * KINDS[5].price_p),
        q.map(|q| format!("{}: {}", q.what, crate::demolition_report::pounds(q.p)))
            .unwrap_or_default(),
    );
    rep
}

pub fn markdown(r: &LinesReport, build: &str, wall: &str) -> String {
    let pass = r.checks.iter().filter(|c| c.pass).count();
    let mut s = format!(
        "# Section 81: lines of props (GP-004)\n\nBuild {build}, {wall}. {pass}/{} checks pass.\n\n",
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
