//! Section 75: construction freedom mode (GP-001). `ec_headless freedom`.

use crate::acceptance::Check;
use crate::construction::{Pose, FREE_OVERLAP_MM};
use crate::geo::EdgeKind;
use crate::placement::{nudged, EditHistory};
use crate::world::{Command, World};
use ec_sim_core::ids::BuildingId;
use ec_sim_core::time::TICKS_PER_DAY;
use ec_sim_core::PosMm;

#[derive(Clone, Debug, Default)]
pub struct FreedomReport {
    pub checks: Vec<Check>,
    /// What the panels and refusals say, for the record.
    pub samples: Vec<String>,
}

impl FreedomReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn check(rep: &mut FreedomReport, name: &str, pass: bool, detail: impl Into<String>) {
    rep.checks.push(Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    });
}

/// A point `x`, `y` metres out.
pub fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

/// A point in millimetres.
pub fn mm(x: i64, y: i64) -> PosMm {
    PosMm::new(x, y, 0)
}

/// A cottage (8 m wide, 9 m deep) with its front centre at `front`,
/// facing `face`, placed freely or as usual.
pub fn cottage(front: PosMm, face: (i64, i64), free: bool) -> Command {
    let def = "ec.cottage".to_string();
    if free {
        Command::PlaceBuildingFree {
            def,
            front,
            face_x: face.0,
            face_y: face.1,
        }
    } else {
        Command::PlaceBuildingAt {
            def,
            front,
            face_x: face.0,
            face_y: face.1,
        }
    }
}

pub const SOUTH: (i64, i64) = (0, -1);

/// A blank village with one street along y = 0 from x = 0 to 200 m and
/// Cottage 1 facing it, its front 20 m back: its walls run from x = 46 to
/// 54 m and y = 20 to 29 m, its door at (50, 20).
pub fn street() -> World {
    let mut w = World::blank(75);
    w.submit(Command::BuildRoad {
        a: m(0, 0),
        b: m(200, 0),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .expect("the street");
    w.submit(cottage(m(50, 20), SOUTH, false))
        .expect("Cottage 1");
    w
}

fn refused(w: &mut World, c: Command) -> String {
    let before = w.state_hash();
    let n = w.buildings.len();
    match w.submit(c) {
        Ok(m) => format!("BUILT: {m}"),
        Err(e) => {
            // A refusal builds nothing (the journal notes it).
            if w.buildings.len() != n {
                return format!("CHANGED: {e}");
            }
            let _ = before;
            e
        }
    }
}

/// The building called `name`.
pub fn named(w: &World, name: &str) -> BuildingId {
    w.buildings
        .iter()
        .find(|b| b.name == name)
        .unwrap_or_else(|| panic!("no {name}"))
        .id
}

fn last(w: &World) -> BuildingId {
    w.buildings[w.buildings.len() - 1].id
}

pub fn run() -> FreedomReport {
    let mut rep = FreedomReport::default();

    // 1. Half a metre into the neighbour: refused as usual, built freely.
    let mut w = street();
    let strict = refused(&mut w, cottage(mm(57_500, 20_000), SOUTH, false));
    let free = w.submit(cottage(mm(57_500, 20_000), SOUTH, true));
    let b2 = last(&w);
    let line = w.overlaps_line(b2).unwrap_or_default();
    let line1 = w.overlaps_line(named(&w, "Cottage 1")).unwrap_or_default();
    check(
        &mut rep,
        "Half a metre into a neighbour: refused as usual, built in freedom mode",
        strict == "overlaps Cottage 1"
            && free
                .as_ref()
                .is_ok_and(|m| m.contains("walls run 0.5 m into Cottage 1 (freedom mode)"))
            && line == "Walls run 0.5 m into Cottage 1 (freedom mode)"
            && line1 == "Walls run 0.5 m into Cottage 2 (freedom mode)",
        format!(
            "as usual: \"{strict}\"; freely: \"{}\"; panels: \"{line}\", \"{line1}\"",
            free.clone().unwrap_or_else(|e| e)
        ),
    );
    rep.samples.push(format!("Refused as usual: {strict}"));
    rep.samples
        .push(format!("Built freely: {}", free.unwrap_or_else(|e| e)));
    rep.samples.push(format!("Cottage 2's panel: {line}"));

    // 2. The limit: exactly 1.0 m is built, 1.5 m is refused.
    let mut w = street();
    let at_limit = w.submit(cottage(mm(57_000, 20_000), SOUTH, true));
    let mut w2 = street();
    let past = refused(&mut w2, cottage(mm(56_500, 20_000), SOUTH, true));
    check(
        &mut rep,
        "Up to 1.0 m (eaves, a porch, a bay) and no further",
        at_limit.is_ok()
            && past
                == format!(
                    "runs 1.5 m into Cottage 1: even in freedom mode walls may run into a neighbour's by {:.1} m at most",
                    FREE_OVERLAP_MM as f64 / 1000.0
                ),
        format!("1.0 m: {}; 1.5 m: \"{past}\"", if at_limit.is_ok() { "built" } else { "refused" }),
    );
    rep.samples.push(format!("Refused: {past}"));

    // 3. Ways in: no door covered, no door opening into a neighbour.
    let mut w = street();
    // In front of Cottage 1, 1.0 m over its front wall and door.
    let covers = refused(&mut w, cottage(m(50, 12), SOUTH, true));
    // Behind it, its own door 0.5 m inside Cottage 1's back wall.
    let opens = refused(&mut w, cottage(mm(50_000, 28_500), SOUTH, true));
    check(
        &mut rep,
        "Ways in still checked: a covered door and a door opening into a neighbour are refused",
        covers == "would block Cottage 1's front door"
            && opens == "its front door would open into Cottage 1",
        format!("\"{covers}\"; \"{opens}\""),
    );
    rep.samples.push(format!("Refused: {covers}"));
    rep.samples.push(format!("Refused: {opens}"));

    // 4. Structure and land still checked.
    let mut w = street();
    let on_road = refused(&mut w, cottage(m(100, -3), SOUTH, true));
    let far = refused(&mut w, cottage(m(100, 60), SOUTH, true));
    check(
        &mut rep,
        "Structure and land still checked: not on the street, and a door needs a street",
        on_road.starts_with("would sit on") && far == "front door needs a street within 25 m",
        format!("\"{on_road}\"; \"{far}\""),
    );

    // 5. Turned 15 degrees, its corner tucked into the neighbour.
    let mut w = street();
    let face = (268, -1000);
    let pose = Pose {
        front: mm(59_600, 20_000),
        face,
    };
    let p_strict = w.preview_building_at("ec.cottage", pose);
    let p_free = w.preview_building_free("ec.cottage", pose);
    let built = w.submit(cottage(pose.front, face, true));
    let depth = w.overlaps_of(last(&w)).first().map_or(0, |x| x.1);
    check(
        &mut rep,
        "At any angle: a cottage turned 15 degrees tucks its corner in",
        !p_strict.ok && p_free.ok && built.is_ok() && depth > 0 && depth <= FREE_OVERLAP_MM,
        format!(
            "as usual: {}; freely: \"{}\", {depth} mm in",
            p_strict.reason.clone().unwrap_or_default(),
            built.clone().unwrap_or_else(|e| e)
        ),
    );

    // 6. The preview says what the build will do.
    let mut w = street();
    let pose = Pose {
        front: mm(57_400, 20_000),
        face: SOUTH,
    };
    let p = w.preview_building_free("ec.cottage", pose);
    let r = w
        .submit(cottage(pose.front, SOUTH, true))
        .unwrap_or_default();
    let said = p.warnings.iter().all(|x| r.contains(x.as_str()));
    let bad = w.preview_building_free(
        "ec.cottage",
        Pose {
            front: m(50, 12),
            face: SOUTH,
        },
    );
    check(
        &mut rep,
        "The preview says what the build will do",
        p.ok && said
            && p.warnings.len() == 1
            && !bad.ok
            && bad.reason.as_deref() == Some("would block Cottage 1's front door"),
        format!("preview: {:?}; build: \"{r}\"", p.warnings),
    );

    // 7. Undo and redo restore exactly.
    let mut w = street();
    let mut h = EditHistory::new();
    let h0 = w.state_hash();
    let c = cottage(mm(57_500, 20_000), SOUTH, true);
    let built = h.submit(&mut w, c);
    let h1 = w.state_hash();
    let u = h.undo(&mut w);
    let after_undo = w.state_hash();
    let r = h.redo(&mut w);
    let after_redo = w.state_hash();
    check(
        &mut rep,
        "Undo restores the street exactly; redo builds it again",
        built.is_ok() && u.is_ok() && r.is_ok() && after_undo == h0 && after_redo == h1 && h0 != h1,
        format!(
            "before {h0:016x}, built {h1:016x}, undone {after_undo:016x}, redone {after_redo:016x}"
        ),
    );

    // 8. Nudging keeps it free, and keeps the limit.
    let mut w = street();
    let mut h = EditHistory::new();
    h.submit(&mut w, cottage(mm(57_500, 20_000), SOUTH, true))
        .expect("Cottage 2");
    let in_more = h.amend(&mut w, |c| nudged(c, -300, 0));
    let d1 = w.overlaps_of(last(&w)).first().map_or(0, |x| x.1);
    let still_free = h.last().is_some_and(|c| c.placed_free());
    let before = w.state_hash();
    let too_far = h.amend(&mut w, |c| nudged(c, -300, 0));
    let unchanged = w.state_hash() == before;
    check(
        &mut rep,
        "Nudging keeps freedom mode and its limit",
        in_more.is_ok() && d1 == 800 && still_free && too_far.is_err() && unchanged,
        format!(
            "nudged 0.3 m in: {d1} mm; again: \"{}\", the street untouched",
            too_far.err().unwrap_or_default()
        ),
    );

    // 9. Saved, loaded and replayed the same; people live there.
    let mut w = street();
    w.submit(cottage(mm(57_500, 20_000), SOUTH, true))
        .expect("Cottage 2");
    w.submit(cottage(mm(42_500, 20_000), SOUTH, true))
        .expect("Cottage 3");
    let saved = w.save_string();
    let loaded = World::load_string(&saved);
    let same = loaded
        .as_ref()
        .is_ok_and(|l| l.state_hash() == w.state_hash());
    let end = w.tick + 2 * TICKS_PER_DAY;
    let replayed = crate::paired::replay(75, &w.journal, end);
    w.run_until(end);
    let mut l = loaded.unwrap_or_else(|_| World::blank(1));
    l.run_until(end);
    let v = w.check_invariants();
    check(
        &mut rep,
        "Saved, loaded and replayed from the journal the same, two days on",
        same && l.state_hash() == w.state_hash()
            && replayed.state_hash() == w.state_hash()
            && v.is_empty(),
        format!(
            "hash {:016x} (loaded {:016x}, replayed {:016x}); {} problems",
            w.state_hash(),
            l.state_hash(),
            replayed.state_hash(),
            v.len()
        ),
    );

    // 10. The usual rules are untouched outside freedom mode.
    let mut w = street();
    w.submit(cottage(mm(57_500, 20_000), SOUTH, true))
        .expect("Cottage 2");
    let next = refused(&mut w, cottage(mm(65_400, 20_000), SOUTH, false));
    let wall = w.submit(cottage(mm(65_500, 20_000), SOUTH, false));
    check(
        &mut rep,
        "Outside freedom mode the usual rules stand, next to a free pair too",
        next == "overlaps Cottage 2" && wall.is_ok(),
        format!("0.1 m in: \"{next}\"; wall to wall: built"),
    );

    rep
}

pub fn markdown(r: &FreedomReport, build: &str, wall: &str) -> String {
    let pass = r.checks.iter().filter(|c| c.pass).count();
    let mut s = format!(
        "# Section 75: construction freedom mode (GP-001)\n\nBuild {build}, {wall}. {pass}/{} checks pass.\n\n",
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

/// The street for the game's pictures (EC_LOAD): Cottage 1, a cottage
/// tucked 0.5 m into it in freedom mode, another turned 15 degrees with its
/// corner in, and one built wall to wall as usual for comparison.
pub fn show_street() -> World {
    let mut w = street();
    w.submit(cottage(mm(57_500, 20_000), SOUTH, true))
        .expect("tucked in");
    w.submit(cottage(mm(40_400, 20_000), (-268, -1000), true))
        .expect("turned");
    w.submit(cottage(mm(69_500, 20_000), SOUTH, false))
        .expect("wall to wall");
    w
}
