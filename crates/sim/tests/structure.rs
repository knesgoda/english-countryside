//! T-22 G1: shops with homes above them, timed stairs and the structural
//! audits; T-04 G1: save, reload and replay with real people mid-trip.

use ec_sim::construction::{STAIR_MM_PER_STOREY, STOREY_MM};
use ec_sim::folk::WALK_MM_PER_TICK;
use ec_sim::geo::{EdgeKind, Mode};
use ec_sim::model::*;
use ec_sim::paired;
use ec_sim::*;
use ec_sim_core::ids::*;
use ec_sim_core::PosMm;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

/// A street off the regional road with a corner shop (two flats above it).
fn corner_shop() -> (World, Vec<PlaceId>) {
    let mut w = World::blank(22);
    w.submit(Command::BuildRoad {
        a: m(300, 0),
        b: m(150, 0),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    w.submit(Command::PlaceBuilding {
        def: "ec.shop_with_flats".into(),
        front: m(220, 6),
        rot: 0,
    })
    .unwrap();
    let b = BuildingId(w.buildings.len() as u32 - 1);
    let places = w
        .places
        .iter()
        .filter(|p| p.building == b)
        .map(|p| p.id)
        .collect();
    (w, places)
}

#[test]
fn a_storey_of_stairs_takes_ten_seconds_each_way() {
    let (mut w, places) = corner_shop();
    let (shop, first, second) = (places[0], places[1], places[2]);
    assert_eq!(STAIR_MM_PER_STOREY / WALK_MM_PER_TICK, 10);
    let z = |p: PlaceId| w.graph.node(w.place(p).node).pos.z;
    assert_eq!(
        (z(shop), z(first), z(second)),
        (0, STOREY_MM, 2 * STOREY_MM)
    );
    let from = w.place(second).node;
    let to = w.place(shop).node;
    let up = w.graph.route(to, from, Mode::Walk).unwrap();
    let down = w.graph.route(from, to, Mode::Walk).unwrap();
    let stairs = |r: &ec_sim_core::Route| {
        r.edges
            .iter()
            .filter(|e| w.graph.edge(**e).kind == EdgeKind::Stair)
            .map(|e| w.graph.edge(*e).length_mm)
            .sum::<i64>()
    };
    assert_eq!(stairs(&down), 2 * STAIR_MM_PER_STOREY);
    assert_eq!(stairs(&up), stairs(&down));
    assert_eq!(up.length_mm, down.length_mm);
}

#[test]
fn someone_on_the_stairs_is_part_way_up_them() {
    // Walking down from the second floor: at each landing on the 10 s mark,
    // and 30 cm above the street door a second before the bottom.
    let (mut w, places) = corner_shop();
    w.submit(Command::SetSettlement {
        enabled: false,
        max_households: 0,
    })
    .unwrap();
    let route = w
        .graph
        .route(w.place(places[2]).node, w.place(places[0]).node, Mode::Walk)
        .unwrap();
    let at = |d: i64| w.graph.pos_along_route(&route, d).z;
    assert_eq!(at(0), 2 * STOREY_MM);
    assert_eq!(at(5 * WALK_MM_PER_TICK), 2 * STOREY_MM - STOREY_MM / 2);
    assert_eq!(at(10 * WALK_MM_PER_TICK), STOREY_MM);
    assert_eq!(at(19 * WALK_MM_PER_TICK), STOREY_MM / 10);
    assert_eq!(at(20 * WALK_MM_PER_TICK), 0);
    // Where every edge is as long as it measures, the two agree.
    let flat = w
        .graph
        .route(
            w.place(places[0]).node,
            w.place(w.gateway_place().unwrap()).node,
            Mode::Walk,
        )
        .unwrap();
    for d in [0, 1_000, 17_000, 50_000, flat.length_mm] {
        assert_eq!(
            w.graph.pos_along_route(&flat, d),
            w.graph.pos_along(&flat.nodes, d)
        );
    }
}

#[test]
fn the_village_shop_flat_is_up_its_own_stairs() {
    let mut w = World::blank(5);
    w.submit(Command::BuildRoad {
        a: m(300, 0),
        b: m(150, 0),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    w.submit(Command::PlaceBuilding {
        def: "ec.shop_with_flat".into(),
        front: m(220, 6),
        rot: 0,
    })
    .unwrap();
    let flat = w.places.iter().find(|p| p.kind == PlaceKind::Home).unwrap();
    assert_eq!(w.graph.node(flat.node).pos.z, STOREY_MM);
    let v = w.vertical_audit();
    assert!(v.problems.is_empty(), "{:?}", v.problems);
    assert_eq!((v.upper_units, v.stairs), (1, 1));
    let x = w.mixed_use_audit();
    assert!(x.problems.is_empty(), "{:?}", x.problems);
    assert_eq!(x.mixed_buildings, 1);
}

#[test]
fn the_g0_village_passes_the_audits() {
    // Fixture v2: the flat above the Stores is up a stair, and no house
    // stands on Mill Lane.
    let (w, _) = build_fixture(ACCEPTANCE_SEED);
    let c = w.crossing_audit();
    let v = w.vertical_audit();
    let x = w.mixed_use_audit();
    assert!(c.problems.is_empty(), "{:?}", c.problems);
    assert!(v.problems.is_empty(), "{:?}", v.problems);
    assert!(x.problems.is_empty(), "{:?}", x.problems);
    assert_eq!(v.upper_units, 1);
}

#[test]
fn a_footbridge_passes_over_the_road_and_a_crossing_needs_a_junction() {
    let p = paired::village();
    let c = p.w.crossing_audit();
    assert!(c.problems.is_empty(), "{:?}", c.problems);
    assert_eq!(c.grade_separated, 1);
    // A path laid across the street with no node where they meet.
    let mut w = p.w.clone();
    let a = w.graph.add_node(m(292, -5), "fault");
    let b = w.graph.add_node(m(292, 5), "fault");
    w.graph.add_edge(a, b, EdgeKind::Footpath, "a path across");
    let c = w.crossing_audit();
    assert!(
        c.problems.iter().any(|p| p.contains("a path across")),
        "{:?}",
        c.problems
    );
    // The same path lifted clear of the street is a bridge, not a fault.
    let mut w = p.w.clone();
    let a = w
        .graph
        .add_node(PosMm::new(292_000, -5_000, 5_000), "fault");
    let b = w.graph.add_node(PosMm::new(292_000, 5_000, 5_000), "fault");
    w.graph.add_edge(a, b, EdgeKind::Footpath, "a path over");
    let c = w.crossing_audit();
    assert!(c.problems.is_empty(), "{:?}", c.problems);
    assert!(c.grade_separated >= 2);
}

#[test]
fn t22_passes_in_both_worlds_and_catches_every_fault() {
    let rep = ec_sim::t22::run();
    for c in &rep.checks {
        assert!(c.pass, "{}: {}", c.name, c.detail);
    }
    assert_eq!(rep.controls.len(), 6);
    let dense = &rep.worlds[1];
    assert!(dense.residents > 3_000);
    assert!(dense.day.walks_down > 1_000);
}

#[test]
fn people_caught_mid_trip_save_load_and_replay_the_same() {
    use ec_sim::t04::{cases_in, Kind};
    let (cases, missing) = cases_in(paired::village(), &[Kind::Stairs, Kind::Street, Kind::Bus]);
    assert!(missing.is_empty(), "{missing:?}");
    assert_eq!(cases.len(), 3);
    for c in &cases {
        assert!(c.pass(), "{c:?}");
        assert!(c.seconds_compared > 0 && c.arrived.is_some());
    }
    let stairs = cases.iter().find(|c| c.kind == Kind::Stairs).unwrap();
    assert!(
        stairs
            .doing
            .contains("on the stairs, going down from the first floor to the ground floor"),
        "{}",
        stairs.doing
    );
}

#[test]
fn a_way_round_the_stairs_is_caught_whatever_order_it_was_joined() {
    // The corner shop's first-floor landing, with a footpath straight down
    // to the street beside its stair. The footpath is listed first at the
    // landing, so a check that looked only at the first edge would miss it.
    let p = paired::dense();
    assert!(p.w.vertical_audit().problems.is_empty());
    let mut w = p.w.clone();
    let landing = w
        .graph
        .nodes
        .iter()
        .find(|n| {
            n.pos.z == STOREY_MM
                && w.graph.adjacency[n.id.index()]
                    .iter()
                    .any(|e| w.graph.edge(*e).kind == EdgeKind::Stair)
        })
        .map(|n| n.id)
        .expect("a first-floor landing");
    let at = w.graph.node(landing).pos;
    let ground = w.graph.add_node(PosMm::new(at.x + 3_000, at.y, 0), "fault");
    let e = w.graph.add_edge(
        landing,
        ground,
        EdgeKind::Footpath,
        "a way round the stairs",
    );
    let adj = &mut w.graph.adjacency[landing.index()];
    adj.retain(|x| *x != e);
    adj.insert(0, e);
    let v = w.vertical_audit();
    assert!(
        v.problems
            .iter()
            .any(|p| p.contains("joined to something other than stairs")),
        "{:?}",
        v.problems
    );
}
