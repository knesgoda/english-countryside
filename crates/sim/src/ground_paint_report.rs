//! Section 82: painting the ground (GP-008). `ec_headless paint`.

use crate::acceptance::Check;
use crate::ground_paint::{cell_mid, cell_of, material_named, LIFT_P_PER_M2, MATERIALS};
use crate::placement::EditHistory;
use crate::replace_report::{lane, m};
use crate::terrain::Edit;
use crate::world::{Command, World};
use ec_sim_core::PosMm;
use std::time::Instant;

#[derive(Clone, Debug, Default)]
pub struct PaintReport {
    pub checks: Vec<Check>,
    pub samples: Vec<String>,
}

impl PaintReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn check(rep: &mut PaintReport, name: &str, pass: bool, detail: impl Into<String>) {
    rep.checks.push(Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    });
}

/// A stroke `width_m` wide of material `id`.
pub fn stroke(id: &str, a: PosMm, b: PosMm, width_m: i64) -> Command {
    Command::PaintGround {
        mat: material_named(id).expect("a material"),
        a,
        b,
        width_mm: width_m * 1000,
        boxed: false,
    }
}

/// A box of material `id` with corners `a` and `b`.
pub fn boxed(id: &str, a: PosMm, b: PosMm) -> Command {
    Command::PaintGround {
        mat: material_named(id).expect("a material"),
        a,
        b,
        width_mm: 0,
        boxed: true,
    }
}

/// The lane with its ground painted: a cobbled square across from the
/// cottages, a gravel drive running up to the road, a green with a muddy
/// patch where people cut across, a brick path and paving in front of the
/// cottages.
pub fn painted() -> World {
    let mut w = lane();
    for c in [
        boxed("cobble", m(120, -30), m(160, -6)),
        stroke("gravel", m(175, -40), m(175, -2), 3),
        boxed("grass", m(195, -45), m(250, -6)),
        stroke("mud", m(205, -40), m(240, -10), 3),
        stroke("brick", m(140, -30), m(140, -45), 2),
        stroke("paving", m(122, 5), m(215, 5), 3),
    ] {
        w.submit(c).expect("paint");
    }
    w
}

/// A mound on shaped land, and a square on its flank steeper than gravel
/// may be laid on but not cobbles.
pub fn mound() -> Option<(World, PosMm)> {
    let mut w = World::blank(11);
    w.submit(Command::ShapeLand {
        from: m(-400, -400),
        to: m(400, 400),
        relief_m: 10,
    })
    .ok()?;
    let at = crate::terrain_report::open_ground(&w, 30)?;
    w.submit(Command::ShapeGround {
        kind: Edit::Raise,
        at,
        radius_m: 20,
        amount_mm: 4_000,
    })
    .ok()?;
    for dy in -25..=25 {
        for dx in -25..=25 {
            let c = cell_mid(cell_of(PosMm::new(at.x + dx * 1000, at.y + dy * 1000, 0)));
            let (pm, _) = w.slope_at(c);
            if pm > 140 && pm < 240 {
                return Some((w, c));
            }
        }
    }
    None
}

pub fn run() -> PaintReport {
    let mut rep = PaintReport::default();
    let w0 = lane();

    let mut w = w0.clone();
    let mut h = EditHistory::new();
    let before = w.state_hash();
    let t = Instant::now();
    let msg = h.submit(&mut w, boxed("cobble", m(120, -30), m(160, -6)));
    let took = t.elapsed();
    let n = w.ground_paint.cells.len();
    let undone = h.undo(&mut w).is_ok() && w.state_hash() == before;
    check(
        &mut rep,
        "A cobbled square, painted and taken back as one build",
        msg.as_deref() == Ok("painted 960 m² of cobbles") && n == 960 && undone,
        format!(
            "{}; one undo lifts all {n} m²; {:.1} ms",
            msg.clone().unwrap_or_else(|e| e),
            took.as_secs_f64() * 1000.0
        ),
    );

    let mut w = w0.clone();
    let said = w.submit(stroke("cobble", m(150, -10), m(150, 30), 4));
    let clean = w.ground_paint.cells.keys().all(|c| {
        let p = cell_mid(*c);
        p.y.abs() > 2_000 && !w.graph.footprints.iter().any(|f| f.contains(p))
    });
    let said = said.unwrap_or_else(|e| e);
    check(
        &mut rep,
        "Paint keeps out of the road and from under buildings, saying so",
        clean && said.contains("in the road") && said.contains("under Cottage"),
        said.clone(),
    );
    rep.samples.push(said);

    let w = painted();
    let counts = w.ground_paint_counts();
    let all = MATERIALS[1..]
        .iter()
        .all(|x| counts.iter().any(|(n, _)| *n == x.name));
    let gravel_said = w
        .journal
        .iter()
        .filter(|j| j.accepted)
        .map(|j| j.message.clone())
        .find(|r| r.contains("gravel"))
        .unwrap_or_default();
    check(
        &mut rep,
        "Cobbles, gravel, brick, paving, mud and grass, all on one lane",
        all && gravel_said.contains("left out"),
        format!(
            "{}; the gravel drive: {gravel_said}",
            counts
                .iter()
                .map(|(n, c)| format!("{c} m² of {n}"))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    );
    rep.samples.push(gravel_said);

    let steep = match mound() {
        Some((mut w, c)) => {
            let g = w.submit(stroke("gravel", c, c, 1));
            let cob = w.submit(stroke("cobble", c, c, 1));
            let grass = w.submit(stroke("grass", c, c, 1));
            let ok = g
                .as_ref()
                .err()
                .is_some_and(|e| e.contains("too steep for gravel"))
                && cob.is_ok()
                && grass.is_ok();
            let pm = w.slope_at(c).0;
            (
                ok,
                format!(
                    "a mound's flank at 1 in {}: gravel \"{}\"; cobbles and grass laid",
                    1000 / pm.max(1),
                    g.err().unwrap_or_default()
                ),
            )
        }
        None => (false, "no mound".into()),
    };
    check(
        &mut rep,
        "Hard surfaces keep off ground too steep for them",
        steep.0,
        steep.1,
    );

    let mut w = painted();
    let lift = w.submit(boxed("ground", m(190, -50), m(255, -5)));
    let left = w
        .ground_paint
        .cells
        .keys()
        .any(|c| (190..=255).contains(&c.0) && (-50..=-5).contains(&c.1));
    check(
        &mut rep,
        "Natural ground lifts the paint back off",
        lift.is_ok() && !left,
        lift.unwrap_or_else(|e| e),
    );

    let w = painted();
    let loaded = World::load_string(&w.save_string())
        .map(|y| y.state_hash() == w.state_hash() && y.ground_paint == w.ground_paint)
        .unwrap_or(false);
    let mut again = World::blank(78);
    for j in &w.journal {
        again.run_until(j.tick);
        let _ = again.submit(j.command.clone());
    }
    again.run_until(w.tick);
    let replayed = again.state_hash() == w.state_hash();
    let saved_chunk = crate::ground_paint::save_chunk(&w).lines().count();
    check(
        &mut rep,
        "A save and the journal give the same world",
        loaded && replayed,
        format!(
            "{} m² painted, saved in rows ({saved_chunk} lines); loaded {loaded}, replayed {replayed}",
            w.ground_paint.cells.len()
        ),
    );

    let mut x = w0.clone();
    let _ = x.submit(Command::SetPublicWorks {
        mode: crate::works::WorksMode::Management,
        grant_p: 0,
    });
    let q = x.works_quote(&boxed("cobble", m(120, -30), m(160, -6)));
    let ql = x.works_quote(&boxed("ground", m(120, -30), m(160, -6)));
    check(
        &mut rep,
        "In Management the council pays by the square metre that changes",
        q.as_ref()
            .is_some_and(|q| q.p == 960 * MATERIALS[6].price_p)
            && ql.is_none(),
        format!(
            "{}; lifting ground that is not painted costs nothing (£{} a m² where it is)",
            q.map(|q| format!("{}: {}", q.what, crate::demolition_report::pounds(q.p)))
                .unwrap_or_default(),
            LIFT_P_PER_M2 / 100
        ),
    );
    rep
}

pub fn markdown(r: &PaintReport, build: &str, wall: &str) -> String {
    let pass = r.checks.iter().filter(|c| c.pass).count();
    let mut s = format!(
        "# Section 82: painting the ground (GP-008)\n\nBuild {build}, {wall}. {pass}/{} checks pass.\n\n",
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
    s.push_str("\n## Prices (2026, laid, per m²; tuning values in UK installer ranges)\n\n");
    for x in &MATERIALS {
        s.push_str(&format!(
            "- {}: {}{}\n",
            x.name,
            crate::demolition_report::pounds(x.price_p),
            match x.max_slope_pm {
                Some(p) => format!(", on ground up to 1 in {}", 1000 / p),
                None => String::new(),
            }
        ));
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
