//! Section 80: props placed one at a time (GP-003).

use super::*;
use crate::demolition::{PICK_BUILDINGS, PICK_PROPS};
use crate::placement::EditHistory;
use crate::replace_report::{lane, m};

fn place(id: &str, x: i64, y: i64, fx: i64, fy: i64) -> Command {
    Command::PlaceProp {
        kind: kind_named(id).unwrap(),
        at: m(x, y),
        face_x: fx,
        face_y: fy,
    }
}

#[test]
fn every_kind_can_be_placed_beside_the_lane() {
    let mut w = lane();
    for (i, k) in KINDS.iter().enumerate() {
        let x = 110 + 6 * i as i64;
        let msg = w.submit(place(k.id, x, -9, 0, 1)).unwrap();
        assert!(msg.contains(k.name), "{msg}");
    }
    assert_eq!(w.props_standing().len(), KINDS.len());
    assert_eq!(w.prop_counts().len(), KINDS.len());
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
    // Saved, and back.
    let s = w.save_string();
    assert!(s.contains("props"));
    let back = World::load_string(&s).unwrap();
    assert_eq!(back.state_hash(), w.state_hash());
    assert_eq!(back.props, w.props);
}

#[test]
fn a_prop_keeps_out_of_buildings_roads_ways_and_other_props() {
    let mut w = lane();
    let cases = [
        (place("bench", 220, -2, 0, 1), "in the road"),
        (place("planter", 160, 12, 0, 1), "cannot stand in Cottage"),
        (place("bin", 130, 4, 0, 1), "block the footpath"),
        (place("bench", 99_999, 0, 0, 1), "off the map"),
        (place("bench", 220, -9, 0, 0), "face some way"),
    ];
    for (c, why) in cases {
        let e = w.submit(c).unwrap_err();
        assert!(e.contains(why), "{why}: {e}");
    }
    w.submit(place("bench", 220, -9, 0, 1)).unwrap();
    let e = w.submit(place("bin", 220, -9, 0, 1)).unwrap_err();
    assert!(e.contains("Bench 1 is in the way"), "{e}");
}

#[test]
fn fences_and_hedges_meet_end_to_end() {
    let mut w = lane();
    // Fence panels 1.83 m wide, facing the lane, each overlapping the one
    // before by its post (10 cm).
    for i in 0..5 {
        w.submit(Command::PlaceProp {
            kind: kind_named("fence").unwrap(),
            at: PosMm::new(200_000 + i * 1_730, -10_000, 0),
            face_x: 0,
            face_y: 1,
        })
        .unwrap();
    }
    // But not one laid over the middle of another.
    let e = w
        .submit(Command::PlaceProp {
            kind: kind_named("fence").unwrap(),
            at: PosMm::new(200_200, -10_000, 0),
            face_x: 0,
            face_y: 1,
        })
        .unwrap_err();
    assert!(e.contains("in the way"), "{e}");
}

#[test]
fn buildings_and_roads_keep_off_props() {
    let mut w = lane();
    w.submit(place("lamp", 250, 12, 0, 1)).unwrap();
    let e = w
        .submit(Command::PlaceBuildingAt {
            def: "ec.cottage".into(),
            front: m(250, 8),
            face_x: 0,
            face_y: -1,
        })
        .unwrap_err();
    assert!(e.contains("Street lamp 1"), "{e}");
    let e = w
        .submit(Command::BuildRoad {
            a: m(250, 0),
            b: m(250, 40),
            kind: EdgeKind::Footpath,
            bend: None,
            raised: false,
        })
        .unwrap_err();
    assert!(e.contains("would run through Street lamp 1"), "{e}");
}

#[test]
fn a_prop_is_moved_turned_and_taken_away_and_keeps_its_number() {
    let mut w = lane();
    w.submit(place("bench", 220, -9, 0, 1)).unwrap();
    w.submit(place("bin", 224, -9, 0, 1)).unwrap();
    let f0 = w.prop_footprint(0).unwrap();
    // Turned a quarter, a little along.
    w.submit(Command::MoveProp {
        prop: 0,
        at: m(230, -9),
        face_x: 1,
        face_y: 0,
    })
    .unwrap();
    let f1 = w.prop_footprint(0).unwrap();
    assert_ne!(f0, f1);
    // Its long side now runs across the lane.
    assert!(f1.max.y - f1.min.y > f1.max.x - f1.min.x);
    // Any angle: 1 along, 2 up.
    w.submit(Command::MoveProp {
        prop: 0,
        at: m(230, -9),
        face_x: 1,
        face_y: 2,
    })
    .unwrap();
    assert!(w.prop_footprint(0).unwrap().turn.is_some());
    let e = w
        .submit(Command::MoveProp {
            prop: 0,
            at: m(224, -9),
            face_x: 0,
            face_y: 1,
        })
        .unwrap_err();
    assert!(e.contains("Litter bin 2 is in the way"), "{e}");
    w.submit(Command::RemoveProp { prop: 0 }).unwrap();
    assert_eq!(w.prop_name(1), "Litter bin 2");
    let e = w.submit(Command::RemoveProp { prop: 0 }).unwrap_err();
    assert!(e.contains("taken away"), "{e}");
    // A new bench where the first stood.
    w.submit(place("bench", 230, -9, 0, 1)).unwrap();
    assert_eq!(w.prop_name(2), "Bench 3");
}

#[test]
fn the_bulldozer_clears_props_in_an_area() {
    let mut w = lane();
    w.submit(place("bench", 220, -9, 0, 1)).unwrap();
    w.submit(place("bin", 224, -9, 0, 1)).unwrap();
    w.submit(place("tree", 280, -12, 0, 1)).unwrap();
    let pv = w.preview_clear(m(210, -20), m(230, -5), PICK_PROPS);
    assert_eq!(pv.props, vec![0, 1]);
    assert!(pv.line(&w).contains("take away 2 props"), "{}", pv.line(&w));
    // Buildings only: the props stay.
    let pv = w.preview_clear(m(210, -20), m(230, -5), PICK_BUILDINGS);
    assert!(pv.props.is_empty());
    let msg = w
        .submit(Command::ClearArea {
            a: m(210, -20),
            b: m(230, -5),
            pick: PICK_PROPS,
        })
        .unwrap();
    assert!(msg.contains("props"), "{msg}");
    assert_eq!(w.props_standing().len(), 1);
}

#[test]
fn undo_replay_and_management() {
    let mut w = lane();
    let before = w.state_hash();
    let mut h = EditHistory::new();
    h.submit(&mut w, place("bench", 220, -9, 0, 1)).unwrap();
    h.submit(
        &mut w,
        Command::MoveProp {
            prop: 0,
            at: m(222, -9),
            face_x: 1,
            face_y: 1,
        },
    )
    .unwrap();
    let after = w.state_hash();
    h.undo(&mut w).unwrap();
    h.undo(&mut w).unwrap();
    assert_eq!(w.state_hash(), before);
    h.redo(&mut w).unwrap();
    h.redo(&mut w).unwrap();
    assert_eq!(w.state_hash(), after);
    let mut again = World::blank(78);
    for j in &w.journal {
        again.run_until(j.tick);
        let _ = again.submit(j.command.clone());
    }
    again.run_until(w.tick);
    assert_eq!(again.state_hash(), w.state_hash());
    // Management: the council pays the price; taking away a quarter.
    let mut w = lane();
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: 0,
    })
    .unwrap();
    let c = place("lamp", 220, -9, 0, 1);
    assert_eq!(w.works_quote(&c).unwrap().p, KINDS[5].price_p);
    w.submit(c).unwrap();
    let q = w.works_quote(&Command::RemoveProp { prop: 0 }).unwrap();
    assert_eq!(q.p, KINDS[5].price_p * REMOVE_PER_CENT / 100);
}

/// Review 1: a street widened may not take its carriageway over a prop.
#[test]
fn a_street_widened_may_not_run_over_a_prop() {
    let mut w = lane();
    w.submit(place("bollard", 220, -4, 0, 1)).unwrap();
    let r = w
        .graph
        .edge(w.way_at(m(220, 0), 2_000).unwrap())
        .road
        .unwrap();
    let e = w
        .submit(Command::DesignRoad {
            road: r,
            section: crate::road_design::Section {
                lanes: 3,
                ..Default::default()
            },
        })
        .unwrap_err();
    assert!(e.contains("Bollard 1"), "{e}");
}

/// Review 2: a castle keeps off props as a building does.
#[test]
fn a_castle_keeps_off_props() {
    let mut w = lane();
    w.submit(place("bench", 240, -18, 0, 1)).unwrap();
    let e = w
        .submit(Command::BuildCastle {
            design: crate::castle::Design {
                name: "Lane Tower".into(),
                pieces: vec![crate::castle::Spec::new(
                    crate::castle::Kind::Tower,
                    m(240, -18),
                    m(240, -18),
                    6_000,
                    12_000,
                )],
            },
        })
        .unwrap_err();
    assert!(e.contains("Bench 1"), "{e}");
}

/// Review 3: in Management clearing props in an area costs what taking
/// each away does.
#[test]
fn clearing_props_is_paid_for_in_management() {
    let mut w = lane();
    w.submit(place("lamp", 220, -9, 0, 1)).unwrap();
    w.submit(place("lamp", 226, -9, 0, 1)).unwrap();
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: 0,
    })
    .unwrap();
    let c = Command::ClearArea {
        a: m(210, -20),
        b: m(230, -5),
        pick: PICK_PROPS,
    };
    let q = w.works_quote(&c).expect("a quote");
    assert_eq!(q.p, 2 * KINDS[5].price_p * REMOVE_PER_CENT / 100);
}

/// Review 5: fence panels may meet only at their ends, not lie along
/// each other.
#[test]
fn fence_panels_do_not_lie_along_each_other() {
    let mut w = lane();
    let fence = |x: i64, y: i64| Command::PlaceProp {
        kind: kind_named("fence").unwrap(),
        at: PosMm::new(x, y, 0),
        face_x: 0,
        face_y: 1,
    };
    w.submit(fence(220_000, -12_000)).unwrap();
    let e = w.submit(fence(220_000, -11_940)).unwrap_err();
    assert!(e.contains("in the way"), "{e}");
}

/// Review 6: a huge facing or spot is refused, never overflowed.
#[test]
fn a_huge_facing_is_refused_not_overflowed() {
    let w = lane();
    let big = 4_000_000_000_000_000_000;
    assert!(w
        .prop_refusal(0, m(220, -9), big, 1, None)
        .is_some_and(|e| e.contains("face")));
    assert!(w
        .prop_refusal(0, PosMm::new(big, 0, 0), 0, 1, None)
        .is_some_and(|e| e.contains("off the map")));
    assert!(footprint(0, m(220, -9), big, big).is_none());
}
