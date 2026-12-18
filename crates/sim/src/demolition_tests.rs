//! Section 76: demolition and selective clearing (GP-094).

use crate::demolition::{pick_label, PICK_BUILDINGS, PICK_ROADS};
use crate::demolition_report::{creative_street, m, plots_box, run};
use crate::redevelop_report::{house, TERRACE};
use crate::world::Command;

#[test]
fn every_demolition_check_passes() {
    let r = run();
    for c in &r.checks {
        assert!(c.pass, "{}: {}", c.name, c.detail);
    }
    assert_eq!(r.checks.len(), 10);
}

#[test]
fn a_demolished_building_is_refused_again_and_journalled() {
    let mut w = creative_street();
    let b = house(&w, TERRACE, 9);
    let c = Command::Demolish { building: b };
    w.submit(c.clone()).unwrap();
    assert_eq!(
        w.submit(c.clone()),
        Err("20 Market Street is already demolished".into())
    );
    let back = crate::world::World::load_string(&w.save_string()).unwrap();
    assert!(back.journal.iter().any(|j| j.command == c));
    assert!(back.demolished(b));
}

#[test]
fn clearing_nothing_says_so() {
    let mut w = creative_street();
    assert_eq!(
        w.submit(Command::ClearArea {
            a: m(0, 500),
            b: m(10, 510),
            pick: PICK_BUILDINGS,
        }),
        Err("no buildings wholly inside the area".into())
    );
    assert!(w
        .submit(Command::ClearArea {
            a: m(0, 500),
            b: m(10, 510),
            pick: 0,
        })
        .is_err());
    assert_eq!(
        pick_label(PICK_BUILDINGS | PICK_ROADS),
        "buildings and roads"
    );
}

#[test]
fn a_box_only_half_over_a_house_leaves_it() {
    let w = creative_street();
    let (a, b) = plots_box(&w, TERRACE, 9, 9);
    // Cut the box short of the house's back wall.
    let short = ec_sim_core::PosMm::new(b.x, b.y - 3_000, 0);
    assert!(w
        .preview_clear(a, short, PICK_BUILDINGS)
        .buildings
        .is_empty());
    assert_eq!(w.preview_clear(a, b, PICK_BUILDINGS).buildings.len(), 1);
}
