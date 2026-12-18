//! Section 80: props placed one at a time (GP-003). `ec_headless props`.

use crate::acceptance::Check;
use crate::demolition::PICK_PROPS;
use crate::geo::EdgeKind;
use crate::placement::EditHistory;
use crate::props::*;
use crate::replace_report::{lane, m};
use crate::world::{Command, World};
use ec_sim_core::PosMm;
use std::time::Instant;

#[derive(Clone, Debug, Default)]
pub struct PropsReport {
    pub checks: Vec<Check>,
    pub samples: Vec<String>,
}

impl PropsReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn check(rep: &mut PropsReport, name: &str, pass: bool, detail: impl Into<String>) {
    rep.checks.push(Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    });
}

fn place(id: &str, x: i64, y: i64, fx: i64, fy: i64) -> Command {
    Command::PlaceProp {
        kind: kind_named(id).expect("a kind"),
        at: m(x, y),
        face_x: fx,
        face_y: fy,
    }
}

/// The lane dressed: lamps and trees along the far side, benches and bins
/// between them, a fence run behind, a fingerpost at the end, planters
/// and a picnic table.
pub fn dressed() -> World {
    let mut w = lane();
    let mut cmds = Vec::new();
    for x in (120..=280).step_by(40) {
        cmds.push(place("lamp", x, -7, 0, 1));
        cmds.push(place("tree", x + 20, -12, 0, 1));
    }
    for x in [140, 220] {
        cmds.push(place("bench", x, -8, 0, 1));
        cmds.push(place("bin", x + 3, -7, 0, 1));
    }
    for i in 0..20 {
        cmds.push(Command::PlaceProp {
            kind: kind_named("fence").expect("fence"),
            at: PosMm::new(150_000 + i * 1_730, -16_000, 0),
            face_x: 0,
            face_y: 1,
        });
    }
    cmds.push(place("sign", 104, -6, 1, 1));
    for x in [108, 110, 112] {
        cmds.push(place("bollard", x, -6, 0, 1));
    }
    for i in 0..10 {
        cmds.push(Command::PlaceProp {
            kind: kind_named("hedge").expect("hedge"),
            at: PosMm::new(200_000 + i * 1_900, -18_000, 0),
            face_x: 0,
            face_y: 1,
        });
    }
    cmds.push(place("planter", 180, -8, 0, 1));
    cmds.push(place("planter", 184, -8, 0, 1));
    cmds.push(place("picnic", 260, -20, 1, 2));
    for c in cmds {
        w.submit(c).expect("a prop");
    }
    w
}

pub fn run() -> PropsReport {
    let mut rep = PropsReport::default();
    let t = Instant::now();
    let w = dressed();
    let took = t.elapsed();
    let counts: Vec<String> = w
        .prop_counts()
        .iter()
        .map(|(n, c)| format!("{c} × {n}"))
        .collect();
    check(
        &mut rep,
        "A lane dressed with every kind of prop",
        w.prop_counts().len() == KINDS.len() && w.check_invariants().is_empty(),
        format!(
            "{}; {:.1} ms for all",
            counts.join(", "),
            took.as_secs_f64() * 1000.0
        ),
    );

    let w0 = lane();
    let mut x = w0.clone();
    let tries = [
        ("in the road", place("bench", 220, -2, 0, 1)),
        ("in a cottage", place("planter", 160, 12, 0, 1)),
        ("across a front path", place("bin", 130, 4, 0, 1)),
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
        "A prop keeps out of the road, buildings and front paths",
        ok,
        said.join("; "),
    );
    rep.samples.extend(said);

    let mut x = w0.clone();
    let _ = x.submit(place("bench", 220, -9, 0, 1));
    let on = x.submit(place("bin", 220, -9, 0, 1));
    let mut fence_ok = true;
    for i in 0..5 {
        fence_ok &= x
            .submit(Command::PlaceProp {
                kind: kind_named("fence").expect("fence"),
                at: PosMm::new(240_000 + i * 1_730, -12_000, 0),
                face_x: 0,
                face_y: 1,
            })
            .is_ok();
    }
    check(
        &mut rep,
        "Props keep out of each other; fence panels meet end to end",
        on.as_ref().is_err_and(|e| e.contains("in the way")) && fence_ok,
        format!(
            "a bin on the bench: \"{}\"; five fence panels in a run, each over the last one's post",
            on.err().unwrap_or_default()
        ),
    );

    let mut x = w0.clone();
    let _ = x.submit(place("lamp", 250, 12, 0, 1));
    let house = x.submit(Command::PlaceBuildingAt {
        def: "ec.cottage".into(),
        front: m(250, 8),
        face_x: 0,
        face_y: -1,
    });
    let path = x.submit(Command::BuildRoad {
        a: m(250, 0),
        b: m(250, 40),
        kind: EdgeKind::Footpath,
        bend: None,
        raised: false,
    });
    check(
        &mut rep,
        "Buildings and roads keep off props, naming the one in the way",
        house.as_ref().is_err_and(|e| e.contains("Street lamp 1"))
            && path.as_ref().is_err_and(|e| e.contains("Street lamp 1")),
        format!(
            "a cottage: \"{}\"; a footpath: \"{}\"",
            house.err().unwrap_or_default(),
            path.err().unwrap_or_default()
        ),
    );

    let mut x = w0.clone();
    let _ = x.submit(place("bench", 220, -9, 0, 1));
    let moved = x.submit(Command::MoveProp {
        prop: 0,
        at: m(230, -10),
        face_x: 1,
        face_y: 2,
    });
    let turned = x.prop_footprint(0).is_some_and(|f| f.turn.is_some());
    let gone = x.submit(Command::RemoveProp { prop: 0 });
    let _ = x.submit(place("bin", 230, -10, 0, 1));
    check(
        &mut rep,
        "Moved, turned to any angle and taken away, each keeping its number",
        moved.is_ok() && turned && gone.is_ok() && x.prop_name(1) == "Litter bin 2",
        format!(
            "{}; {}; then {}",
            moved.unwrap_or_else(|e| e),
            gone.unwrap_or_else(|e| e),
            x.prop_name(1)
        ),
    );

    let mut x = dressed();
    let before = x.props_standing().len();
    let pv = x.preview_clear(m(130, -30), m(200, -4), PICK_PROPS);
    let line = pv.line(&x);
    let cleared = x
        .submit(Command::ClearArea {
            a: m(130, -30),
            b: m(200, -4),
            pick: PICK_PROPS,
        })
        .is_ok();
    check(
        &mut rep,
        "The bulldozer clears the props in an area, and nothing else",
        cleared
            && x.props_standing().len() == before - pv.props.len()
            && !pv.props.is_empty()
            && x.buildings.len() == dressed().buildings.len(),
        line.clone(),
    );
    rep.samples.push(line);

    let mut x = w0.clone();
    let mut h = EditHistory::new();
    let before = x.state_hash();
    let _ = h.submit(&mut x, place("bench", 220, -9, 0, 1));
    let _ = h.submit(
        &mut x,
        Command::MoveProp {
            prop: 0,
            at: m(222, -9),
            face_x: 1,
            face_y: 1,
        },
    );
    let after = x.state_hash();
    let loaded = World::load_string(&x.save_string())
        .map(|y| y.state_hash() == after)
        .unwrap_or(false);
    let undone = h.undo(&mut x).is_ok() && h.undo(&mut x).is_ok() && x.state_hash() == before;
    let redone = h.redo(&mut x).is_ok() && h.redo(&mut x).is_ok() && x.state_hash() == after;
    let mut again = World::blank(78);
    for j in &x.journal {
        again.run_until(j.tick);
        let _ = again.submit(j.command.clone());
    }
    again.run_until(x.tick);
    let replayed = again.state_hash() == x.state_hash();
    check(
        &mut rep,
        "Undo, redo, a save and the journal all give the same world",
        loaded && undone && redone && replayed,
        format!("loaded {loaded}, replayed {replayed}, undone {undone}, redone {redone}"),
    );

    let mut x = w0.clone();
    let _ = x.submit(Command::SetPublicWorks {
        mode: crate::works::WorksMode::Management,
        grant_p: 0,
    });
    let q = x.works_quote(&place("lamp", 220, -9, 0, 1));
    check(
        &mut rep,
        "In Management the council pays for each prop",
        q.as_ref().is_some_and(|q| q.p == KINDS[5].price_p),
        q.map(|q| format!("{}: {}", q.what, crate::demolition_report::pounds(q.p)))
            .unwrap_or_default(),
    );
    rep
}

pub fn markdown(r: &PropsReport, build: &str, wall: &str) -> String {
    let pass = r.checks.iter().filter(|c| c.pass).count();
    let mut s = format!(
        "# Section 80: props placed one at a time (GP-003)\n\nBuild {build}, {wall}. {pass}/{} checks pass.\n\n",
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
