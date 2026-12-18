//! Section 82: painting the ground (GP-008).

use super::*;
use crate::placement::EditHistory;
use crate::replace_report::{lane, m};
use crate::terrain::Edit;

pub(crate) fn stroke(id: &str, a: PosMm, b: PosMm, width_m: i64) -> Command {
    Command::PaintGround {
        mat: material_named(id).unwrap(),
        a,
        b,
        width_mm: width_m * 1000,
        boxed: false,
    }
}

pub(crate) fn boxed(id: &str, a: PosMm, b: PosMm) -> Command {
    Command::PaintGround {
        mat: material_named(id).unwrap(),
        a,
        b,
        width_mm: 0,
        boxed: true,
    }
}

#[test]
fn a_box_of_gravel_is_painted_saved_and_undone_as_one() {
    let mut w = lane();
    let before = w.state_hash();
    let mut h = EditHistory::new();
    let msg = h
        .submit(&mut w, boxed("gravel", m(100, -20), m(110, -10)))
        .unwrap();
    assert_eq!(msg, "painted 100 m² of gravel");
    assert_eq!(w.ground_paint_counts(), vec![("gravel", 100)]);
    assert_eq!(w.ground_paint_at(m(105, -15)).unwrap().id, "gravel");
    assert!(w.ground_paint_at(m(111, -15)).is_none());
    // Saved as rows; loads the same.
    let s = w.save_string();
    let back = World::load_string(&s).unwrap();
    assert_eq!(back.ground_paint, w.ground_paint);
    assert_eq!(back.state_hash(), w.state_hash());
    h.undo(&mut w).unwrap();
    assert_eq!(w.state_hash(), before);
    assert!(w.ground_paint.cells.is_empty());
}

#[test]
fn a_stroke_across_the_lane_leaves_out_the_road_and_the_cottages() {
    let mut w = lane();
    let msg = w
        .submit(stroke("cobble", m(150, -10), m(150, 30), 4))
        .unwrap();
    assert!(msg.starts_with("painted "), "{msg}");
    assert!(
        msg.contains("in the road (Road 1)") || msg.contains("in the road"),
        "{msg}"
    );
    assert!(msg.contains("under Cottage"), "{msg}");
    // Nothing painted in the carriageway or inside a cottage.
    for c in w.ground_paint.cells.keys() {
        let p = cell_mid(*c);
        assert!(p.y.abs() > 2_000, "{c:?} in the road");
        assert!(
            !w.graph.footprints.iter().any(|f| f.contains(p)),
            "{c:?} under a cottage"
        );
    }
    assert!(w.check_invariants().is_empty());
}

#[test]
fn painting_again_counts_what_was_already_so_and_lifting_puts_it_back() {
    let mut w = lane();
    w.submit(boxed("brick", m(100, -20), m(110, -10))).unwrap();
    let msg = w.submit(boxed("brick", m(105, -20), m(115, -10))).unwrap();
    assert_eq!(
        msg,
        "painted 50 m² of brick paviours (50 m² was brick paviours already)"
    );
    let err = w
        .submit(boxed("brick", m(100, -20), m(110, -10)))
        .unwrap_err();
    assert_eq!(err, "it is brick paviours there already");
    let msg = w.submit(boxed("ground", m(100, -20), m(120, -10))).unwrap();
    assert!(
        msg.starts_with("lifted 150 m² back to natural ground"),
        "{msg}"
    );
    assert!(w.ground_paint.cells.is_empty());
    assert_eq!(
        w.submit(boxed("ground", m(100, -20), m(110, -10)))
            .unwrap_err(),
        "it is natural ground there already"
    );
}

#[test]
fn what_cannot_be_painted_is_refused() {
    let mut w = lane();
    let bad = |w: &mut World, c: Command| w.submit(c).unwrap_err();
    assert_eq!(
        bad(&mut w, stroke("mud", m(100, -20), m(110, -20), 0)),
        "a stroke is 1 m to 30 m wide"
    );
    assert!(bad(&mut w, boxed("mud", m(0, 0), m(400, 400))).contains("paint it in parts"));
    assert_eq!(
        bad(&mut w, boxed("mud", m(9_000_000, 0), m(9_000_001, 1))),
        "that is off the map"
    );
    let mut c = boxed("mud", m(100, -20), m(110, -10));
    if let Command::PaintGround { mat, .. } = &mut c {
        *mat = 99;
    }
    assert_eq!(bad(&mut w, c), "no such material");
    // All in the road.
    let e = bad(&mut w, stroke("paving", m(120, 0), m(140, 0), 2));
    assert!(
        e.starts_with("nowhere there can take paving slabs: "),
        "{e}"
    );
    assert!(w.ground_paint.cells.is_empty());
}

#[test]
fn hard_surfaces_keep_off_steep_ground_and_grass_does_not_mind() {
    let mut w = World::blank(11);
    w.submit(Command::ShapeLand {
        from: m(-400, -400),
        to: m(400, 400),
        relief_m: 10,
    })
    .unwrap();
    let at = crate::terrain_report::open_ground(&w, 30).expect("open ground");
    w.submit(Command::ShapeGround {
        kind: Edit::Raise,
        at,
        radius_m: 20,
        amount_mm: 4_000,
    })
    .unwrap();
    // A square on the mound's flank: steeper than gravel takes, not
    // steeper than cobbles.
    let mut found = None;
    'f: for dy in -25..=25 {
        for dx in -25..=25 {
            let p = PosMm::new(at.x + dx * 1000, at.y + dy * 1000, 0);
            let c = cell_mid(cell_of(p));
            let (pm, _) = w.slope_at(c);
            if pm > 140 && pm < 240 {
                found = Some(c);
                break 'f;
            }
        }
    }
    let c = found.expect("a flank between 1 in 7 and 1 in 4");
    let e = w.submit(stroke("gravel", c, c, 1)).unwrap_err();
    assert!(e.contains("too steep for gravel (1 in 8)"), "{e}");
    assert!(w.submit(stroke("cobble", c, c, 1)).is_ok());
    assert!(w.submit(stroke("grass", c, c, 1)).is_ok());
    assert_eq!(w.ground_paint_at(c).unwrap().id, "grass");
}

#[test]
fn management_pays_per_square_metre_that_changes_and_the_journal_replays() {
    let mut w = lane();
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: 0,
    })
    .unwrap();
    let c = boxed("cobble", m(100, -20), m(110, -10));
    let q = w.works_quote(&c).unwrap();
    assert_eq!(q.p, 100 * 18_000);
    assert_eq!(q.what, "100 m² of cobbles laid");
    w.submit(c.clone()).unwrap();
    // Nothing changes the second time: no bill.
    assert!(w.works_quote(&c).is_none());
    let lift = boxed("ground", m(100, -20), m(105, -10));
    assert_eq!(w.works_quote(&lift).unwrap().p, 50 * LIFT_P_PER_M2);
    w.submit(lift).unwrap();
    let again = replayed(&w);
    assert_eq!(again.state_hash(), w.state_hash());
}

/// The world made again from its journal alone.
pub(crate) fn replayed(w: &World) -> World {
    let mut again = World::blank(w.seed);
    for j in &w.journal {
        again.run_until(j.tick);
        let _ = again.submit(j.command.clone());
    }
    again.run_until(w.tick);
    again
}

#[test]
fn no_painted_square_reaches_into_the_carriageway() {
    // Review: only a square's middle was tested, so a square could reach
    // half a metre over the kerb.
    let mut w = lane();
    let road = w.graph.edges.iter().find_map(|e| e.road).unwrap();
    let half = w.road_section(road).carriageway_half();
    w.submit(boxed("gravel", m(120, -12), m(140, 12))).unwrap();
    assert!(!w.ground_paint.cells.is_empty());
    for c in w.ground_paint.cells.keys() {
        let near_edge = (c.1 * CELL_MM).abs().min(((c.1 + 1) * CELL_MM).abs());
        let crosses = c.1 * CELL_MM < 0 && (c.1 + 1) * CELL_MM > 0;
        assert!(
            !crosses && near_edge >= half,
            "{c:?} reaches the road (half {half})"
        );
    }
}
