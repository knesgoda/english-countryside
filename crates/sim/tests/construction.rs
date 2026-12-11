//! Building a village from a blank map through ordinary commands.

use ec_sim::geo::{EdgeKind, Mode};
use ec_sim::model::*;
use ec_sim::*;
use ec_sim_core::time::at;
use ec_sim_core::PosMm;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn road(w: &mut World, a: (i64, i64), b: (i64, i64), kind: EdgeKind) -> Result<String, String> {
    w.submit(Command::BuildRoad {
        a: m(a.0, a.1),
        b: m(b.0, b.1),
        kind,
        bend: None,
        raised: false,
    })
}

fn place(w: &mut World, def: &str, x: i64, y: i64, rot: u32) -> Result<String, String> {
    w.submit(Command::PlaceBuilding {
        def: def.into(),
        front: m(x, y),
        rot,
    })
}

/// A small village: a main street to the regional road, a crossing lane,
/// cottages both sides, a shop with a flat and a rear service lane, a pub.
fn small_village(seed: u64) -> World {
    let mut w = World::blank(seed);
    road(&mut w, (300, 0), (100, 0), EdgeKind::Street).unwrap();
    road(&mut w, (200, -60), (200, 60), EdgeKind::Street).unwrap();
    road(&mut w, (200, 26), (265, 26), EdgeKind::ServiceLane).unwrap();
    for x in [120, 135, 150, 165] {
        place(&mut w, "ec.cottage", x, 6, 0).unwrap();
        place(&mut w, "ec.cottage", x, -6, 2).unwrap();
    }
    place(&mut w, "ec.shop_with_flat", 250, 6, 0).unwrap();
    place(&mut w, "ec.pub", 240, -6, 2).unwrap();
    w
}

fn replay(base: World, journal: &[ec_sim::world::JournalEntry], end: u64) -> World {
    let mut w = base;
    for j in journal {
        w.run_until(j.tick);
        let _ = w.submit(j.command.clone());
    }
    w.run_until(end);
    w
}

#[test]
fn crossing_roads_make_a_junction() {
    let w = small_village(7);
    let g = &w.graph;
    let j = g
        .nodes
        .iter()
        .find(|n| n.pos == m(200, 0))
        .expect("junction at the crossing");
    let live = g.adjacency[j.id.index()]
        .iter()
        .filter(|e| !g.edge(**e).removed)
        .count();
    assert_eq!(live, 4, "four road arms meet at the crossroads");
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn households_arrive_from_the_region_and_walk_home() {
    let mut w = small_village(7);
    w.trace_enabled = true;
    let homes = w.vacant_homes().len();
    assert_eq!(homes, 9, "eight cottages and the flat");
    w.submit(Command::SetSettlement {
        enabled: true,
        max_households: 50,
    })
    .unwrap();
    // Check invariants every hour for three days.
    for h in 1..=72 {
        w.run_until(h * 3600);
        let v = w.check_invariants();
        assert!(v.is_empty(), "hour {h}: {v:?}");
    }
    assert_eq!(w.households.len(), homes, "every home filled");
    assert!(w.vacant_homes().is_empty());
    assert_eq!(w.settlement.last_block.as_deref(), Some("no empty homes"));
    assert!(w.residents.len() >= homes);
    let arrivals = w
        .trace
        .iter()
        .filter(|l| l.contains("arrived from the region"))
        .count();
    assert_eq!(arrivals, homes);
    // Everyone started at the gateway: their first trip was logged as moving in,
    // and nobody is left inside the gateway.
    let gw = w.gateway_place().unwrap();
    assert!(w.residents.iter().all(|r| r.state != ResState::At(gw)));
    // The village works: jobs taken, the shop sold something.
    assert!(w.jobs.iter().any(|j| j.holder.is_some()));
    assert!(w.shops[0].sales_units > 0, "shop made sales");
    // Shop goods-in is reachable by cart via the service lane.
    let shop = &w.shops[0];
    let svc = w.access(shop.service_access).node;
    let any_street = w
        .graph
        .nodes
        .iter()
        .find(|n| n.pos == m(200, 0))
        .unwrap()
        .id;
    assert!(w.graph.reachable(any_street, svc, Mode::Cart));
}

#[test]
fn bad_placements_are_rejected_with_reasons() {
    let mut w = small_village(7);
    let before = w.state_hash();
    let e = place(&mut w, "ec.cottage", 121, 6, 0).unwrap_err();
    assert!(e.contains("overlaps Cottage 1"), "{e}");
    let e = road(&mut w, (120, 30), (120, 3), EdgeKind::Footpath).unwrap_err();
    assert!(e.contains("would run through"), "{e}");
    let e = place(&mut w, "ec.cottage", -300, 200, 0).unwrap_err();
    assert!(e.contains("needs a street within 25 m"), "{e}");
    let e = place(&mut w, "ec.cottage", 180, -2, 0).unwrap_err();
    assert!(e.contains("would sit on"), "{e}");
    let e = road(&mut w, (-10, 50), (-9, 50), EdgeKind::Street).unwrap_err();
    assert!(e.contains("too short"), "{e}");
    let e = place(&mut w, "ec.castle", 0, 0, 0).unwrap_err();
    assert!(e.contains("unknown building"), "{e}");
    // Rejections are journaled but change nothing else.
    let mut w2 = w.clone();
    w2.journal.truncate(w2.journal.len() - 6);
    assert_eq!(w2.state_hash(), before);
}

#[test]
fn unreachable_home_explains_itself_until_connected() {
    let mut w = World::blank(3);
    road(&mut w, (-200, 100), (-150, 100), EdgeKind::Street).unwrap();
    place(&mut w, "ec.cottage", -175, 106, 0).unwrap();
    w.submit(Command::SetSettlement {
        enabled: true,
        max_households: 10,
    })
    .unwrap();
    w.run_until(at(1, 1, 0));
    assert!(w.households.is_empty());
    let why = w.settlement.last_block.clone().unwrap();
    assert!(why.contains("none can be reached on foot"), "{why}");
    // Connect the village to the regional road.
    road(&mut w, (-150, 100), (60, 100), EdgeKind::Street).unwrap();
    road(&mut w, (60, 100), (300, 0), EdgeKind::Street).unwrap();
    w.run_until(at(1, 1, 30));
    assert_eq!(w.households.len(), 1);
    assert!(w.settlement.last_block.as_deref() == Some("no empty homes"));
}

#[test]
fn shop_without_cart_access_warns() {
    let mut w = World::blank(5);
    road(&mut w, (300, 0), (150, 0), EdgeKind::Street).unwrap();
    let msg = place(&mut w, "ec.shop_with_flat", 200, 6, 0).unwrap();
    assert!(msg.contains("deliveries cannot reach it yet"), "{msg}");
}

#[test]
fn deterministic_and_replayable_with_saves() {
    let run = || {
        let mut w = small_village(11);
        w.submit(Command::SetSettlement {
            enabled: true,
            max_households: 50,
        })
        .unwrap();
        w.run_until(at(1, 5, 30));
        // A road built mid-run (splitting roads people may be walking on).
        road(&mut w, (142, 0), (142, -40), EdgeKind::Footpath).unwrap();
        w.run_until(at(2, 12, 0));
        w
    };
    let a = run();
    let b = run();
    assert_eq!(a.state_hash(), b.state_hash());
    // Journal replay from a blank map reproduces the state exactly.
    let r = replay(World::blank(11), &a.journal, a.tick);
    assert_eq!(r.save_string(), a.save_string());
    // Save mid-arrival, reload, continue: identical to never stopping.
    let mut x = small_village(11);
    x.submit(Command::SetSettlement {
        enabled: true,
        max_households: 50,
    })
    .unwrap();
    x.run_until(at(1, 0, 42));
    assert!(x
        .residents
        .iter()
        .any(|r| matches!(r.state, ResState::Walking(_))));
    let mut y = World::load_string(&x.save_string()).unwrap();
    assert_eq!(y.save_string(), x.save_string());
    x.run_until(at(2, 0, 0));
    y.run_until(at(2, 0, 0));
    assert_eq!(x.state_hash(), y.state_hash());
}

#[test]
fn dense_district_fixture_builds_by_commands() {
    use ec_sim::town::{build_town, Mix};
    let (w, b) = build_town(21, 120, Mix::Dense, 5);
    assert!(b.rejected.is_empty(), "{:?}", b.rejected);
    assert!(
        w.vacant_homes().is_empty(),
        "filled in {} days",
        b.days_to_fill
    );
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
    // Stacked flats: someone lives on the second floor and their home is
    // reached by stairs.
    let up = w
        .households
        .iter()
        .find(|h| w.graph.node(w.place(h.home).node).pos.z == 6_000)
        .expect("a second-floor household");
    let home = w.place(up.home).node;
    let gw = w.place(w.gateway_place().unwrap()).node;
    let mut g = w.graph.clone();
    let r = g.route(gw, home, Mode::Walk).unwrap();
    assert!(
        r.edges
            .iter()
            .filter(|e| w.graph.edge(**e).kind == EdgeKind::Stair)
            .count()
            == 2
    );
    // A shop with homes above, and its goods-in reachable by cart.
    let shop = &w.shops[0];
    assert!(w
        .places
        .iter()
        .any(|p| p.building == w.place(shop.place).building && p.kind == PlaceKind::Home));
    assert!(w
        .graph
        .reachable(gw, w.access(shop.service_access).node, Mode::Cart));
}

#[test]
fn later_lane_can_reach_an_unconnected_goods_in() {
    let mut w = World::blank(5);
    road(&mut w, (300, 0), (150, 0), EdgeKind::Street).unwrap();
    place(&mut w, "ec.shop_with_flat", 200, 6, 0).unwrap();
    let gw = w.place(w.gateway_place().unwrap()).node;
    let svc = w.access(w.shops[0].service_access).node;
    assert!(!w.graph.reachable(gw, svc, Mode::Cart));
    // A lane that comes within reach joins the stranded goods-in door.
    let msg = road(&mut w, (215, 0), (215, 18), EdgeKind::ServiceLane).unwrap();
    assert!(msg.contains("goods-in can now take deliveries"), "{msg}");
    assert!(
        w.graph.reachable(gw, svc, Mode::Cart),
        "lane joined the goods-in"
    );
}

#[test]
fn road_along_an_existing_road_is_refused() {
    let mut w = World::blank(5);
    let e = road(&mut w, (290, 0), (410, 0), EdgeKind::Street).unwrap_err();
    assert!(e.contains("would run along Regional road"), "{e}");
    // Extending a road straight on from its end is fine.
    road(&mut w, (300, 0), (200, 0), EdgeKind::Street).unwrap();
    road(&mut w, (200, 0), (120, 0), EdgeKind::Street).unwrap();
}
