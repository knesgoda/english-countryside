//! Roads as objects, curves, bridges and the junction contract (T-30 G0).

use ec_sim::geo::{ConflictKind, CrossingKind, EdgeKind, Mode, Sign, Turn};
use ec_sim::*;
use ec_sim_core::PosMm;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn road(w: &mut World, a: (i64, i64), b: (i64, i64)) -> Result<String, String> {
    w.submit(Command::BuildRoad {
        a: m(a.0, a.1),
        b: m(b.0, b.1),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
}

fn node_at(w: &World, x: i64, y: i64) -> ec_sim_core::ids::NodeId {
    w.graph
        .nodes
        .iter()
        .find(|n| n.pos == m(x, y))
        .map(|n| n.id)
        .expect("node")
}

fn replay(base: World, journal: &[ec_sim::world::JournalEntry]) -> World {
    let mut w = base;
    for j in journal {
        w.run_until(j.tick);
        let _ = w.submit(j.command.clone());
    }
    w
}

/// Rural T-junction: a main street with a lane off it to the south.
fn rural_t() -> World {
    let mut w = World::blank(9);
    road(&mut w, (300, 0), (100, 0)).unwrap();
    road(&mut w, (200, 0), (200, -60)).unwrap();
    w
}

/// Dense crossroads: two streets crossing.
fn crossroads() -> World {
    let mut w = World::blank(9);
    road(&mut w, (300, 0), (100, 0)).unwrap();
    road(&mut w, (200, 60), (200, -60)).unwrap();
    w
}

#[test]
fn curved_road_follows_its_bend() {
    let mut w = World::blank(9);
    let msg = w
        .submit(Command::BuildRoad {
            a: m(300, 0),
            b: m(100, 0),
            kind: EdgeKind::Street,
            bend: Some(m(200, 80)),
            raised: false,
        })
        .unwrap();
    assert!(msg.contains("curved"), "{msg}");
    let r = &w.roads[0];
    let edges: Vec<_> = w
        .graph
        .edges
        .iter()
        .filter(|e| !e.removed && e.road == Some(r.id))
        .collect();
    assert!(edges.len() >= 10, "{} pieces", edges.len());
    let len: i64 = edges.iter().map(|e| e.length_mm).sum();
    assert!(len > 215_000, "curve is longer than the chord: {len}");
    // The middle of the curve is pulled towards the bend.
    assert!(w.graph.nodes.iter().any(|n| n.pos.y > 35_000));
    let gw = w.place(w.gateway_place().unwrap()).node;
    assert!(w.graph.reachable(gw, node_at(&w, 100, 0), Mode::Walk));
}

#[test]
fn bridge_crosses_without_a_junction() {
    let mut w = World::blank(9);
    road(&mut w, (300, 0), (100, 0)).unwrap();
    let msg = w
        .submit(Command::BuildRoad {
            a: m(200, 60),
            b: m(200, -60),
            kind: EdgeKind::Street,
            bend: None,
            raised: true,
        })
        .unwrap();
    assert!(msg.contains("on a bridge over Road 1"), "{msg}");
    assert!(w.junctions.junctions.iter().all(|j| j.removed));
    let gw = w.place(w.gateway_place().unwrap()).node;
    assert!(
        !w.graph.reachable(gw, node_at(&w, 200, 60), Mode::Walk),
        "no hidden link"
    );
    assert!(
        w.graph.nodes.iter().any(|n| n.pos.z == 5_000),
        "deck height reached"
    );
    // A ground road through the same spot does make a junction.
    road(&mut w, (210, 60), (210, -60)).unwrap();
    assert_eq!(
        w.junctions.junctions.iter().filter(|j| !j.removed).count(),
        1
    );
    // Too short for ramps.
    let e = w
        .submit(Command::BuildRoad {
            a: m(150, 30),
            b: m(150, 0),
            kind: EdgeKind::Street,
            bend: None,
            raised: true,
        })
        .unwrap_err();
    assert!(e.contains("ramps"), "{e}");
}

#[test]
fn rural_t_junction_contract() {
    let w = rural_t();
    let js: Vec<_> = w
        .junctions
        .junctions
        .iter()
        .filter(|j| !j.removed)
        .collect();
    assert_eq!(js.len(), 1);
    let j = js[0];
    assert_eq!(w.graph.node(j.node).pos, m(200, 0));
    assert_eq!(j.approaches.len(), 3);
    let ms: Vec<_> = w.junctions.live_movements(j.id).collect();
    assert_eq!(ms.len(), 6);
    let xs = w.junctions.crossings.iter().filter(|c| !c.removed).count();
    assert_eq!(xs, 3);
    assert!(w
        .junctions
        .crossings
        .iter()
        .all(|c| c.kind == CrossingKind::Unmarked));
    // The main road has priority; the lane gives way.
    for a in &j.approaches {
        let ap = w.junctions.approach(*a);
        let minor = ap.dir.1 < -900;
        assert_eq!(ap.priority, !minor);
        assert_eq!(ap.sign, if minor { Sign::GiveWay } else { Sign::None });
    }
    // Left-hand traffic: from the lane, west is a left turn, east a right turn.
    let ap = |dx: i64, dy: i64| {
        j.approaches
            .iter()
            .copied()
            .find(|a| {
                let d = w.junctions.approach(*a).dir;
                d.0 * dx + d.1 * dy > 900_000
            })
            .unwrap()
    };
    let (south, west, east) = (ap(0, -1000), ap(-1000, 0), ap(1000, 0));
    let mv = |f, t| ms.iter().find(|m| m.from == f && m.to == t).unwrap();
    assert_eq!(mv(south, west).turn, Turn::Left);
    assert_eq!(mv(south, east).turn, Turn::Right);
    assert_eq!(mv(west, east).turn, Turn::Straight);
    // Conflicts: 3 crossing, 3 merging (the classic T-junction count).
    let c = &w.junctions.conflicts;
    let crossing = c
        .iter()
        .filter(|c| c.kind == ConflictKind::Crossing)
        .count();
    let merging = c.iter().filter(|c| c.kind == ConflictKind::Merging).count();
    assert_eq!((crossing, merging), (3, 3), "{c:?}");
    // The right turn out of the lane crosses both main-road flows.
    let right_out = mv(south, east).id;
    assert_eq!(
        w.junctions
            .conflicts_of(right_out)
            .filter(|c| c.kind == ConflictKind::Crossing)
            .count(),
        2
    );
}

#[test]
fn dense_crossroads_contract() {
    let w = crossroads();
    let j = w.junctions.junctions.iter().find(|j| !j.removed).unwrap();
    assert_eq!(j.approaches.len(), 4);
    assert_eq!(w.junctions.live_movements(j.id).count(), 12);
    let c = &w.junctions.conflicts;
    let crossing = c
        .iter()
        .filter(|c| c.kind == ConflictKind::Crossing)
        .count();
    let merging = c.iter().filter(|c| c.kind == ConflictKind::Merging).count();
    // 16 crossing pairs (the classic count); merging is counted per pair of
    // movements sharing an exit: 4 exits x 3 pairs.
    assert_eq!((crossing, merging), (16, 12));
    // Roads crossing make one road the main road (lower IDs win a tie).
    let main: Vec<_> = j
        .approaches
        .iter()
        .filter(|a| w.junctions.approach(**a).priority)
        .map(|a| w.junctions.approach(*a).road)
        .collect();
    assert_eq!(main.len(), 2);
    assert_eq!(main[0], main[1]);
}

#[test]
fn junction_ids_survive_edits_and_replay() {
    let mut w = rural_t();
    let before = w.junctions.clone();
    // Split the lane arm with a footpath joining it, and build elsewhere.
    w.submit(Command::BuildRoad {
        a: m(200, -30),
        b: m(230, -30),
        kind: EdgeKind::Footpath,
        bend: None,
        raised: false,
    })
    .unwrap();
    road(&mut w, (150, 0), (150, 50)).unwrap();
    let j0 = &w.junctions.junctions[0];
    assert!(!j0.removed);
    assert_eq!(
        j0.approaches, before.junctions[0].approaches,
        "approach IDs kept"
    );
    for (old, new) in before.movements.iter().zip(&w.junctions.movements) {
        assert_eq!(
            (old.id, old.from, old.to, old.turn),
            (new.id, new.from, new.to, new.turn)
        );
    }
    let lane = j0
        .approaches
        .iter()
        .map(|a| w.junctions.approach(*a))
        .find(|a| a.dir.1 < -900)
        .unwrap();
    let old_lane = before.approach(lane.id);
    assert_ne!(
        lane.edge, old_lane.edge,
        "arm was split: new edge, same approach"
    );
    assert_eq!(
        w.junctions.junctions.iter().filter(|j| !j.removed).count(),
        2
    );
    // Deterministic: replay from a blank map and a save round trip agree.
    let r = replay(World::blank(9), &w.journal);
    assert_eq!(r.save_string(), w.save_string());
    let l = World::load_string(&w.save_string()).unwrap();
    assert_eq!(l.save_string(), w.save_string());
}
