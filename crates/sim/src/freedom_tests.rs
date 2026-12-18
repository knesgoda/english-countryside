//! Section 75: construction freedom mode (GP-001).

use crate::freedom_report::{cottage, m, mm, named, run, street, SOUTH};
use crate::world::{Command, World};

#[test]
fn every_freedom_check_passes() {
    let r = run();
    for c in &r.checks {
        assert!(c.pass, "{}: {}", c.name, c.detail);
    }
    assert_eq!(r.checks.len(), 10);
}

#[test]
fn overlap_depth_is_exact_for_boxes_and_zero_when_touching() {
    let mut w = street();
    // Wall to wall: touching, no overlap, nothing on the panel.
    w.submit(cottage(m(58, 20), SOUTH, false)).unwrap();
    let (c1, c2) = (named(&w, "Cottage 1"), named(&w, "Cottage 2"));
    assert!(w.overlaps_of(c2).is_empty());
    assert_eq!(w.overlaps_line(c2), None);
    // 0.25 m in, the other side.
    w.submit(cottage(mm(42_250, 20_000), SOUTH, true)).unwrap();
    let c3 = named(&w, "Cottage 3");
    assert_eq!(w.overlaps_of(c3), vec![(c1, 250)]);
    assert_eq!(w.overlaps_of(c1), vec![(c3, 250)]);
}

#[test]
fn a_free_build_is_journalled_as_such_and_text_round_trips() {
    let mut w = street();
    let c = cottage(mm(57_500, 20_000), SOUTH, true);
    w.submit(c.clone()).unwrap();
    let j = &w.journal[w.journal.len() - 1];
    assert!(j.command.placed_free());
    assert_eq!(j.command, c);
    let back = World::load_string(&w.save_string()).unwrap();
    assert_eq!(back.journal[back.journal.len() - 1].command, c);
    assert!(crate::world::command_label(&c).contains("freely"));
}

#[test]
fn turning_a_draft_in_the_masterplan_keeps_it_free() {
    let c = cottage(m(10, 20), SOUTH, true);
    let t = crate::masterplan::remap(&c, &|p| p, 1);
    assert!(t.placed_free(), "{t:?}");
}

#[test]
fn a_free_build_overlapping_two_neighbours_names_both() {
    let mut w = street();
    w.submit(cottage(m(66, 20), SOUTH, false)).unwrap();
    // 8 m wide between walls at 54 and 62: 0.5 m into each.
    let r = w.submit(Command::PlaceBuildingFree {
        def: "ec.cottage".into(),
        front: m(58, 20),
        face_x: 0,
        face_y: -1,
    });
    // Cottage between them is 8 m wide, the gap is 8 m: touching only.
    assert!(r.is_ok(), "{r:?}");
    assert!(w.overlaps_of(named(&w, "Cottage 3")).is_empty());
    let mut w = street();
    w.submit(cottage(m(65, 20), SOUTH, false)).unwrap();
    w.submit(cottage(mm(57_500, 20_000), SOUTH, true)).unwrap();
    assert_eq!(
        w.overlaps_line(named(&w, "Cottage 3")).as_deref(),
        Some("Walls run 0.5 m into Cottage 1, 0.5 m into Cottage 2 (freedom mode)")
    );
}

/// Review: a neighbour's door exactly on the new building's wall line is
/// blocked too (not only one strictly inside it).
#[test]
fn a_door_on_the_new_wall_line_is_blocked() {
    let mut w = street();
    // Walls x 42 to 50 m, y 11.5 to 20.5 m: 0.5 m over Cottage 1's front
    // corner, its side wall through Cottage 1's door at (50, 20).
    let r = w.submit(cottage(mm(46_000, 11_500), SOUTH, true));
    assert_eq!(r, Err("would block Cottage 1's front door".into()));
}
