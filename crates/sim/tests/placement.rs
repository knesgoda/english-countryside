//! Section 50: place a building at any angle, nudge it, undo and redo
//! (T-02 part 1; SYS-03).

use ec_sim::construction::{footprint_of, rotate, street_pose, Pose};
use ec_sim::content::{self, BuildingDef};
use ec_sim::geo::{Footprint, Mode, TOUCH_MM};
use ec_sim::placement::{nudged, EditHistory, UNDO_STEPS};
use ec_sim::placement_report::{along_by, at, first_pose, streets, COTTAGE, SETBACK_MM, SIDE_END};
use ec_sim::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::PosMm;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn cottage() -> BuildingDef {
    content::find(COTTAGE).expect("cottage")
}

fn fp(w: &World, b: BuildingId) -> Footprint {
    w.graph
        .footprints
        .iter()
        .find(|f| f.building == b)
        .cloned()
        .expect("footprint")
}

fn last(w: &World) -> BuildingId {
    BuildingId(w.buildings.len() as u32 - 1)
}

/// A square turned 45 degrees: a diamond with its corners `r` mm from `c`.
fn diamond(c: PosMm, r: i64) -> Footprint {
    Footprint::from_corners(
        BuildingId(9),
        [
            PosMm::new(c.x, c.y - r, 0),
            PosMm::new(c.x + r, c.y, 0),
            PosMm::new(c.x, c.y + r, 0),
            PosMm::new(c.x - r, c.y, 0),
        ],
    )
}

#[test]
fn quarter_turns_are_exactly_the_old_rotation() {
    let def = cottage();
    for rot in 0..4 {
        let pose = Pose::quarter(m(10, 20), rot);
        for (x, y) in [(0, 0), (-4_000, 0), (4_000, 9_000), (1_234, -567)] {
            let (rx, ry) = rotate(x, y, rot);
            assert_eq!(pose.at(x, y), PosMm::new(10_000 + rx, 20_000 + ry, 0));
        }
        let f = pose.footprint(&def, BuildingId(0));
        assert_eq!((f.min, f.max), footprint_of(&def, m(10, 20), rot));
        assert!(f.turn.is_none(), "a quarter turn keeps a plain box");
    }
}

#[test]
fn a_facing_only_counts_for_its_direction() {
    let def = cottage();
    let a = Pose {
        front: m(0, 0),
        face: (3, 4),
    };
    let b = Pose {
        front: m(0, 0),
        face: (300_000, 400_000),
    };
    assert_eq!(a.corners(&def), b.corners(&def));
    // Facing (3, 4): the depth runs back along (-0.6, -0.8), 9 m.
    let c = a.corners(&def);
    assert_eq!(c[3].x - c[0].x, -5_400);
    assert_eq!(c[3].y - c[0].y, -7_200);
    // Seen from the street (looking along (-0.6, -0.8)), the front runs
    // left to right along (-0.8, 0.6), 8 m.
    assert_eq!(c[1].x - c[0].x, -6_400);
    assert_eq!(c[1].y - c[0].y, 4_800);
}

#[test]
fn turned_shapes_overlap_only_when_they_really_do() {
    let a = diamond(m(0, 0), 5_000);
    // Side by side along a diagonal, 2 mm apart at the nearest: the boxes
    // overlap, the shapes do not.
    let gap = diamond(m(10, 0), 5_000);
    assert!(!a.overlaps(&gap), "corner to corner is touching");
    let near = diamond(PosMm::new(9_000, 0, 0), 5_000);
    assert!(a.overlaps(&near), "a metre into each other");
    // Along a shared side: up to TOUCH_MM in is a shared wall, more is not.
    let side = |into: i64| {
        // The diamond's north-east side runs from (5, 0) to (0, 5) m: the
        // neighbour centred on (5, 5) m shares it; moved `into` mm (about)
        // across it.
        let k = into * 707 / 1_000;
        diamond(PosMm::new(5_000 - k, 5_000 - k, 0), 5_000)
    };
    assert!(!side(0).overlaps(&a));
    assert!(!side(TOUCH_MM - 1).overlaps(&a));
    assert!(side(TOUCH_MM + 20).overlaps(&a));
    // Plain boxes keep the old rule exactly: touching is fine, a millimetre
    // in is not.
    let b1 = Footprint::square(BuildingId(1), m(0, 0), m(10, 10));
    let b2 = Footprint::square(BuildingId(2), m(10, 0), m(20, 10));
    let b3 = Footprint::square(BuildingId(3), PosMm::new(9_999, 0, 0), m(20, 10));
    assert!(!b1.overlaps(&b2));
    assert!(b1.overlaps(&b3));
    // A box and a diamond whose boxes overlap but shapes do not.
    let corner = Footprint::square(BuildingId(4), m(3, 3), m(13, 13));
    assert!(
        !corner.overlaps(&a),
        "the diamond's edge stops short of (3, 3)"
    );
    let deeper = Footprint::square(BuildingId(4), m(2, 2), m(13, 13));
    assert!(deeper.overlaps(&a));
}

#[test]
fn a_way_may_run_along_a_turned_wall_but_not_through_it() {
    let a = diamond(m(0, 0), 5_000);
    // Along its north-east side, a millimetre out.
    assert!(!a.blocks_segment(PosMm::new(5_001, 0, 0), PosMm::new(0, 5_001, 0)));
    // Through it.
    assert!(a.blocks_segment(m(-6, 0), m(6, 0)));
    // Past its corner, inside its box.
    assert!(!a.blocks_segment(m(4, 4), m(10, 4)));
    // A path a few millimetres inside a turned wall (corners are rounded to
    // the millimetre) still counts as running along it; well inside, not.
    let shy = |into: i64| {
        let k = into * 707 / 1_000;
        a.blocks_segment(PosMm::new(5_000 - k, -k, 0), PosMm::new(-k, 5_000 - k, 0))
    };
    assert!(!shy(3), "3 mm in is along the wall");
    assert!(shy(TOUCH_MM + 10), "15 mm in is through it");
    assert!(a.contains(m(0, 0)) && a.contains(m(5, 0)) && !a.contains(m(4, 4)));
    assert!(a.inside(m(0, 0)) && !a.inside(m(5, 0)));
}

#[test]
fn grown_and_area_follow_the_true_shape() {
    let a = diamond(m(0, 0), 5_000);
    assert_eq!(a.area_mm2(), 50_000_000, "50 m²");
    let g = a.grown(1_000);
    // Each side moves out a metre: the diamond's corners move out by
    // sqrt(2) m.
    let c = g.corners();
    assert_eq!(c[1], PosMm::new(6_414, 0, 0));
    assert_eq!(c[2], PosMm::new(0, 6_414, 0));
    assert!(g.turn.is_some());
    let b = Footprint::square(BuildingId(1), m(0, 0), m(10, 10)).grown(500);
    assert_eq!(
        (b.min, b.max),
        (PosMm::new(-500, -500, 0), PosMm::new(10_500, 10_500, 0))
    );
}

#[test]
fn placing_the_new_way_facing_an_axis_is_the_old_way() {
    let base = streets();
    for (rot, face, front) in [
        (0, (0, -1), m(200, 8)),
        (2, (0, 1), m(200, -8)),
        (1, (1, 0), m(240, 12)),
        (3, (-1, 0), m(160, 12)),
    ] {
        let mut old = base.clone();
        let mut new = base.clone();
        let a = old.submit(Command::PlaceBuilding {
            def: COTTAGE.into(),
            front,
            rot,
        });
        let b = new.submit(Command::PlaceBuildingAt {
            def: COTTAGE.into(),
            front,
            face_x: face.0,
            face_y: face.1,
        });
        assert_eq!(a, b, "rot {rot}");
        assert_eq!(old.graph, new.graph, "rot {rot}");
        assert_eq!(old.buildings, new.buildings);
        assert_eq!(old.accesses, new.accesses);
        assert!(
            new.check_invariants().is_empty(),
            "{:?}",
            new.check_invariants()
        );
    }
}

#[test]
fn a_turned_cottage_faces_its_street_and_its_door_reaches_it() {
    let mut w = streets();
    let pose = first_pose(&w);
    assert!(pose.turned());
    w.submit(at(pose)).expect("cottage");
    let b = last(&w);
    let f = fp(&w, b);
    assert!(f.turn.is_some());
    let door = w.accesses[w.buildings[b.index()].accesses[0].index()].node;
    let path = w
        .graph
        .edges
        .iter()
        .find(|e| e.a == door || e.b == door)
        .expect("a front path");
    assert!(
        (path.length_mm - SETBACK_MM).abs() <= 1,
        "{}",
        path.length_mm
    );
    assert!(w
        .graph
        .route_open(door, w.accesses[0].node, Mode::Walk)
        .is_some());
}

#[test]
fn neighbours_at_an_angle_can_stand_close_or_share_a_wall() {
    let mut w = streets();
    let pose = first_pose(&w);
    w.submit(at(pose)).expect("first");
    let a = fp(&w, last(&w));
    let next = Pose {
        front: along_by(pose.front, 8_300),
        face: pose.face,
    };
    w.submit(at(next)).expect("30 cm apart");
    let b = fp(&w, last(&w));
    assert!(
        a.min.x < b.max.x && a.max.x > b.min.x && a.min.y < b.max.y && a.max.y > b.min.y,
        "their boxes overlap"
    );
    let wall = Pose {
        front: along_by(pose.front, -8_000),
        face: pose.face,
    };
    w.submit(at(wall)).expect("wall to wall");
    let into = Pose {
        front: along_by(pose.front, 7_900),
        face: pose.face,
    };
    let r = w.submit(at(into));
    assert!(
        r.as_ref().is_err_and(|e| e.starts_with("overlaps ")),
        "{r:?}"
    );
    assert!(w.check_invariants().is_empty());
}

#[test]
fn a_turned_building_is_checked_against_fields_by_its_true_shape() {
    let fw = ec_sim::t09c::farm_world();
    let w = fw.w;
    // Top Field's north-east corner is (-100, -92) m; a cottage turned 45
    // degrees north-east of it, its box 1.5 m into the field.
    let def = cottage();
    let face = (1, 1);
    let probe = Pose {
        front: m(0, 0),
        face,
    }
    .footprint(&def, BuildingId(0));
    let place_at = |into: i64| {
        let dx = -100_000 + into - probe.min.x;
        let dy = -92_000 + into - probe.min.y;
        Pose {
            front: PosMm::new(dx, dy, 0),
            face,
        }
    };
    let clear = w.preview_building_at(COTTAGE, place_at(-1_500));
    assert!(
        !clear
            .reason
            .as_deref()
            .is_some_and(|r| r.contains("Top Field")),
        "{:?}",
        clear.reason
    );
    let f = place_at(-1_500).footprint(&def, BuildingId(0));
    assert!(
        f.min.x < -100_000 && f.min.y < -92_000,
        "its box reaches the field"
    );
    let into = w.preview_building_at(COTTAGE, place_at(-4_500));
    assert_eq!(into.reason.as_deref(), Some("would stand in Top Field"));
}

#[test]
fn turned_shapes_come_back_from_a_save_and_a_bad_record_is_refused() {
    let mut w = streets();
    w.submit(at(first_pose(&w))).expect("cottage");
    let s = w.save_string();
    let l = World::load_string(&s).expect("loads");
    assert_eq!(l.graph.footprints, w.graph.footprints);
    assert_eq!(l.state_hash(), w.state_hash());
    // A record whose corners do not match the footprint is refused.
    let mut t = w.clone();
    t.placement.placed[0].corners[0].x -= 3_000;
    let bad = t.save_string();
    let Err(err) = World::load_string(&bad) else {
        panic!("a record that does not match is refused")
    };
    assert!(err.0.contains("does not match its footprint"), "{}", err.0);
}

#[test]
fn invariants_catch_a_turned_footprint_without_its_record() {
    let mut w = streets();
    w.submit(at(first_pose(&w))).expect("cottage");
    assert!(w.check_invariants().is_empty());
    let mut lost = w.clone();
    lost.placement.placed.clear();
    assert!(lost
        .check_invariants()
        .iter()
        .any(|v| v.contains("turned but has no placement")));
    let mut moved = w.clone();
    moved.placement.placed[0].corners[2].x += 10;
    assert!(moved
        .check_invariants()
        .iter()
        .any(|v| v.contains("not where it was placed")));
}

#[test]
fn street_pose_faces_the_street_from_the_side_asked() {
    let w = streets();
    let p = first_pose(&w);
    // North-east of the side street: the facing points south-west.
    assert!(p.face.0 < 0 && p.face.1 < 0, "{:?}", p.face);
    // The other side faces the other way.
    let q = street_pose(&w.graph, m(0, 40), SETBACK_MM, 30_000).expect("near");
    assert!(q.face.0 > 0 && q.face.1 > 0, "{:?}", q.face);
    assert!(street_pose(&w.graph, m(-150, -150), SETBACK_MM, 30_000).is_none());
}

#[test]
fn undo_returns_exactly_and_redo_repeats_exactly() {
    let mut w = streets();
    let mut h = EditHistory::new();
    let h0 = w.state_hash();
    h.submit(&mut w, at(first_pose(&streets())))
        .expect("cottage");
    let h1 = w.state_hash();
    h.undo(&mut w).expect("undo");
    assert_eq!(w.state_hash(), h0);
    assert_eq!(h.redo_len(), 1);
    h.redo(&mut w).expect("redo");
    assert_eq!(w.state_hash(), h1);
    // A new build after an undo forgets what could be redone.
    h.undo(&mut w).expect("undo");
    h.submit(
        &mut w,
        Command::PlaceBuilding {
            def: COTTAGE.into(),
            front: m(200, 8),
            rot: 0,
        },
    )
    .expect("another");
    assert_eq!(h.redo_len(), 0);
    assert!(h.redo(&mut w).is_err());
}

#[test]
fn a_refused_build_does_not_end_the_history() {
    let mut w = streets();
    let mut h = EditHistory::new();
    let h0 = w.state_hash();
    h.submit(&mut w, at(first_pose(&streets())))
        .expect("cottage");
    assert!(h.submit(&mut w, at(first_pose(&streets()))).is_err());
    h.undo(&mut w).expect("undo after a refusal");
    assert_eq!(w.state_hash(), h0);
}

#[test]
fn undo_stops_when_time_moves_or_anything_else_changes() {
    let base = streets();
    let mut w = base.clone();
    let mut h = EditHistory::new();
    h.submit(&mut w, at(first_pose(&streets())))
        .expect("cottage");
    w.run_until(w.tick + 1);
    let before = w.state_hash();
    assert!(h.undo(&mut w).is_err());
    assert_eq!(w.state_hash(), before);
    assert_eq!(h.undo_len(), 0);
    // Another change made around the history.
    let mut w = base.clone();
    let mut h = EditHistory::new();
    h.submit(&mut w, at(first_pose(&streets())))
        .expect("cottage");
    w.submit(Command::SetSettlement {
        enabled: true,
        max_households: 1,
    })
    .expect("settlement");
    assert!(h.undo(&mut w).is_err());
    // A change that is not a build, made through the history, ends it.
    let mut w = base.clone();
    let mut h = EditHistory::new();
    h.submit(&mut w, at(first_pose(&streets())))
        .expect("cottage");
    h.submit(
        &mut w,
        Command::SetSettlement {
            enabled: true,
            max_households: 1,
        },
    )
    .expect("settlement");
    assert_eq!(h.undo_len(), 0);
    assert!(h.undo(&mut w).is_err());
}

#[test]
fn undo_never_reaches_back_across_a_moment_of_time() {
    let mut w = streets();
    let mut h = EditHistory::new();
    h.submit(&mut w, at(first_pose(&streets())))
        .expect("cottage");
    w.run_until(w.tick + 1);
    let after_tick = w.state_hash();
    h.submit(
        &mut w,
        Command::PlaceBuilding {
            def: COTTAGE.into(),
            front: m(200, 8),
            rot: 0,
        },
    )
    .expect("second cottage");
    h.undo(&mut w)
        .expect("the second cottage was built just now");
    assert_eq!(w.state_hash(), after_tick);
    assert!(
        h.undo(&mut w).is_err(),
        "the first was built before the clock moved"
    );
    assert_eq!(w.state_hash(), after_tick);
    assert_eq!(
        w.buildings.len(),
        2,
        "the county road's and the first cottage"
    );
}

#[test]
fn undo_remembers_only_so_many_steps() {
    let mut w = streets();
    let mut h = EditHistory::new();
    for i in 0..(UNDO_STEPS as i64 + 3) {
        h.submit(
            &mut w,
            Command::PlaceBuilding {
                def: COTTAGE.into(),
                front: m(110 + i * 8, -6),
                rot: 2,
            },
        )
        .unwrap_or_else(|e| panic!("cottage {i}: {e}"));
    }
    assert_eq!(h.undo_len(), UNDO_STEPS);
    for _ in 0..UNDO_STEPS {
        h.undo(&mut w).expect("undo");
    }
    assert_eq!(w.buildings.len(), 1 + 3, "the three oldest stand");
    assert!(h.undo(&mut w).is_err());
}

#[test]
fn nudging_moves_the_building_just_placed_and_a_refused_nudge_changes_nothing() {
    let mut w = streets();
    let mut h = EditHistory::new();
    let pose = first_pose(&w);
    h.submit(&mut w, at(pose)).expect("first");
    h.submit(
        &mut w,
        at(Pose {
            front: along_by(pose.front, 8_100),
            face: pose.face,
        }),
    )
    .expect("second, 10 cm from the first");
    let b = last(&w);
    let f0 = fp(&w, b);
    h.amend(&mut w, |c| nudged(c, 0, 100))
        .expect("nudged north");
    let f1 = fp(&w, b);
    for i in 0..4 {
        assert_eq!(f1.corners()[i].y - f0.corners()[i].y, 100);
        assert_eq!(f1.corners()[i].x, f0.corners()[i].x);
    }
    assert_eq!(last(&w), b, "still the same building");
    // Into the first cottage: refused, and nothing changes.
    let before = w.state_hash();
    let (dx, dy) = (
        pose.front.x - f1.corners()[0].x,
        pose.front.y - f1.corners()[0].y,
    );
    let r = h.amend(&mut w, |c| {
        nudged(c, dx.signum() * 1_000, dy.signum() * 1_000)
    });
    assert!(
        r.as_ref().is_err_and(|e| e.starts_with("overlaps ")),
        "{r:?}"
    );
    assert_eq!(w.state_hash(), before);
    // And it can still be undone.
    assert_eq!(h.undo_len(), 2);
    h.undo(&mut w).expect("undo");
    assert_eq!(w.buildings.len() as u32, b.0);
}

#[test]
fn a_field_may_reach_into_the_empty_corner_of_a_turned_building_s_box() {
    let fw = ec_sim::t09c::farm_world();
    let mut w = fw.w;
    // A cottage turned 45 degrees, its box's south-west corner at (0, -75) m
    // just north of the road.
    let def = cottage();
    let face = (1, -1);
    let probe = Pose {
        front: m(0, 0),
        face,
    }
    .footprint(&def, BuildingId(0));
    let front = PosMm::new(-probe.min.x, -75_000 - probe.min.y, 0);
    w.submit(Command::PlaceBuildingAt {
        def: COTTAGE.into(),
        front,
        face_x: face.0,
        face_y: face.1,
    })
    .expect("cottage");
    let f = fp(&w, last(&w));
    assert!(f.turn.is_some());
    // A field to its north-west, its south-east corner 1 m into the box's
    // empty north-west corner (and `into` further, into the cottage).
    let field = |into: i64| {
        let (ex, sy) = (f.min.x + into, f.max.y - into);
        vec![
            PosMm::new(ex - 160_000, sy, 0),
            PosMm::new(ex, sy, 0),
            PosMm::new(ex, -32_500, 0),
            PosMm::new(ex - 160_000, -32_500, 0),
        ]
    };
    let clear = w.preview_field("Corner Piece", &field(1_000), fw.farm);
    assert!(clear.is_ok(), "{clear:?}");
    let into = w.preview_field("Corner Piece", &field(4_000), fw.farm);
    assert!(
        into.as_ref().is_err_and(|e| e.ends_with("stands there")),
        "{into:?}"
    );
}

#[test]
fn street_pose_does_not_face_a_street_shut_for_works() {
    let mut w = streets();
    assert!(street_pose(&w.graph, first_pose(&w).front, SETBACK_MM, 30_000).is_some());
    let side = w
        .graph
        .edges
        .iter()
        .find(|e| {
            !e.removed
                && [e.a, e.b]
                    .iter()
                    .any(|n| w.graph.node(*n).pos == PosMm::new(SIDE_END.0, SIDE_END.1, 0))
        })
        .map(|e| e.id)
        .expect("the side street");
    w.submit(Command::ScheduleWorks {
        edge: side,
        minutes: 600,
        label: "Resurfacing".into(),
    })
    .expect("works");
    assert!(w.graph.edge(side).closed_by.is_some());
    let near = first_pose(&streets()).front;
    let p = street_pose(&w.graph, near, SETBACK_MM, 30_000);
    assert!(p.is_none(), "{p:?}");
}
