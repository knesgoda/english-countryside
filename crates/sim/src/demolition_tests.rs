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

/// Review 1: a footpath road joined to a house's door is not broken by
/// demolishing the house: refused until the road is removed.
#[test]
fn a_road_joined_to_its_door_stops_the_demolition() {
    use crate::freedom_report::{named, street};
    let mut w = street();
    let c1 = named(&w, "Cottage 1");
    let door = w
        .graph
        .node(w.accesses[w.buildings[c1.index()].accesses[0].index()].node)
        .pos;
    w.submit(Command::BuildRoad {
        a: door,
        b: m(80, 20),
        kind: crate::geo::EdgeKind::Footpath,
        bend: None,
        raised: false,
    })
    .unwrap();
    let r = w.submit(Command::Demolish { building: c1 });
    assert!(
        r.as_ref().is_err_and(|e| e.contains("joins its door")),
        "{r:?}"
    );
    assert!(w.check_invariants().is_empty());
}

/// Review 2: a clear whose road removal fails changes nothing.
#[test]
fn a_clear_is_all_or_nothing() {
    let w0 = creative_street();
    let (a, b) = plots_box(&w0, TERRACE, 7, 11);
    let mut w = w0.clone();
    let h = w.state_hash();
    let n = w.buildings.len();
    // Ask for a road that cannot go mid-clear: done through the helper
    // that applies a preview with a road that is already removed.
    let mut pv = w.preview_clear(a, b, PICK_BUILDINGS);
    pv.roads.push(ec_sim_core::ids::RoadId(999));
    assert!(w.apply_clear(&pv, PICK_BUILDINGS).is_err());
    assert_eq!(w.state_hash(), h);
    assert_eq!(w.buildings.len(), n);
}

/// Review 4: in Management a box over two councils' villages keeps the
/// other council's homes.
#[test]
fn a_clear_is_paid_by_one_council_only() {
    let mut w = crate::redevelop_report::street_world();
    // A second village with its own council, west along the street, and
    // a cottage there its council buys.
    w.submit(Command::FoundVillage {
        name: "Westcote".into(),
        centre: m(-60, 30),
        own_council: true,
    })
    .unwrap();
    w.submit(Command::BuildRoad {
        a: m(100, 0),
        b: m(-60, 0),
        kind: crate::geo::EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    w.submit(Command::PlaceBuilding {
        def: "ec.cottage".into(),
        front: m(-50, 6),
        rot: 0,
    })
    .unwrap();
    let cottage = w.buildings[w.buildings.len() - 1].id;
    w.submit(Command::BuyCouncilHomes { building: cottage })
        .unwrap();
    let ours = house(&w, TERRACE, 9);
    assert_ne!(w.council_of_building(ours), w.council_of_building(cottage));
    assert!(w.demolish_refusal(cottage).is_none());
    let pv = w.preview_clear(m(-70, -2), m(300, 40), PICK_BUILDINGS);
    let payer = w.council_of_building(pv.buildings[0]);
    assert!(pv
        .buildings
        .iter()
        .all(|x| w.council_of_building(*x) == payer));
    assert!(pv.buildings.contains(&ours));
    assert!(
        pv.kept
            .iter()
            .any(|(_, why)| why.contains("another council")),
        "{:?}",
        pv.kept
    );
}

/// Review 5: a demolished building cannot be painted, protected or
/// otherwise worked on.
#[test]
fn a_demolished_building_takes_no_more_work() {
    let mut w = creative_street();
    let b = house(&w, TERRACE, 9);
    w.submit(Command::Demolish { building: b }).unwrap();
    for c in [
        Command::ProtectBuilding {
            building: b,
            on: true,
        },
        Command::PaintBuilding {
            building: b,
            part: crate::looks::Part::Door,
            colour: 0,
            force: true,
        },
        Command::FitFloodGuards { building: b },
    ] {
        assert_eq!(
            w.submit(c.clone()),
            Err("20 Market Street was demolished".into()),
            "{c:?}"
        );
    }
}
