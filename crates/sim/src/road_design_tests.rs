//! Section 79: designing a street's cross-section (GP-002).

use super::*;
use crate::placement::EditHistory;
use crate::replace_report::{lane, m};

/// The lane the cottages stand on (they are on its right, 8 m from its
/// middle).
fn the_lane(w: &World) -> RoadId {
    let e = w.way_at(m(220, 0), 2_000).expect("the lane");
    w.graph.edge(e).road.expect("a road")
}

fn design(r: RoadId, f: impl Fn(&mut Section)) -> Command {
    let mut s = Section::default();
    f(&mut s);
    Command::DesignRoad {
        road: r,
        section: s,
    }
}

#[test]
fn the_standard_street_is_as_streets_were_drawn() {
    let s = Section::default();
    assert_eq!(s.carriageway_half(), crate::bodies::KERB_EDGE_MM);
    assert_eq!(s.width(), 11_000);
    assert!(s.problem().is_none());
    let w = lane();
    let r = the_lane(&w);
    assert_eq!(w.road_section(r), s);
    let l = w.design_line(r).unwrap();
    assert!(l.contains("2 lanes of 3.5 m"), "{l}");
    assert!(l.contains("11 m wall to wall"), "{l}");
    assert!(l.contains("tarmac, a centre line"), "{l}");
    // Nothing designed, nothing saved.
    assert!(!w.save_string().contains("roaddesign"));
}

#[test]
fn a_street_gets_verges_trees_parking_and_setts() {
    let mut w = lane();
    let r = the_lane(&w);
    let edges_before = w.graph.edges.len();
    let nodes_before = w.graph.nodes.len();
    let msg = w
        .submit(design(r, |s| {
            s.verge_l = 2_000;
            s.tree_m = 10;
            s.park_l = true;
            s.cycle_l = true;
            s.surface = SETTS;
        }))
        .unwrap();
    assert!(msg.contains("setts"), "{msg}");
    let (bays, trees) = w.road_counts(r);
    // About 200 m of lane, less what the junction ends take.
    assert!((25..=34).contains(&bays), "{bays}");
    assert!((15..=20).contains(&trees), "{trees}");
    assert!(
        msg.contains("parking bays") && msg.contains("trees"),
        "{msg}"
    );
    // The network is as it was.
    assert_eq!(w.graph.edges.len(), edges_before);
    assert_eq!(w.graph.nodes.len(), nodes_before);
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
    // Saved, and a save and the journal give the same world.
    let s = w.save_string();
    assert!(s.contains("roaddesign"));
    let back = World::load_string(&s).unwrap();
    assert_eq!(back.state_hash(), w.state_hash());
    assert_eq!(back.road_section(r), w.road_section(r));
    // Back to standard: nothing kept.
    w.submit(design(r, |_| {})).unwrap();
    assert!(w.road_design.list.is_empty());
}

#[test]
fn a_wider_side_may_not_reach_what_it_did_not() {
    let mut w = lane();
    let r = the_lane(&w);
    // The cottages' side: 2 m more pavement still fits (7.5 m < 8 m)...
    w.submit(design(r, |s| s.pave_r = 4_000)).unwrap();
    // ... a verge as well does not.
    let e = w
        .submit(design(r, |s| {
            s.pave_r = 4_000;
            s.verge_r = 1_000;
        }))
        .unwrap_err();
    assert!(e.contains("would run into Cottage"), "{e}");
    // Narrowing is always safe.
    w.submit(design(r, |s| s.pave_r = 0)).unwrap();
    // A street alongside, 12 m away.
    w.submit(Command::BuildRoad {
        a: m(280, -12),
        b: m(140, -12),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    let e = w
        .submit(design(r, |s| {
            s.pave_r = 0;
            s.verge_l = 2_000;
        }))
        .unwrap_err();
    assert!(e.contains("would run into"), "{e}");
    assert!(!e.contains("Cottage"), "{e}");
}

#[test]
fn what_cannot_be_built_anywhere_is_refused() {
    let mut w = lane();
    let r = the_lane(&w);
    type Change = Box<dyn Fn(&mut Section)>;
    let cases: [(&str, Change); 6] = [
        (
            "needs a lane each way",
            Box::new(|s| {
                s.lanes = 1;
                s.median_mm = 2_000
            }),
        ),
        ("need a verge", Box::new(|s| s.tree_m = 10)),
        (
            "no parking",
            Box::new(|s| {
                s.park_l = true;
                s.marks = DOUBLE_YELLOW
            }),
        ),
        ("1.2 m to 4 m", Box::new(|s| s.pave_l = 500)),
        ("2.5 m to 3.65 m", Box::new(|s| s.lane_mm = 5_000)),
        ("like that already", Box::new(|_| {})),
    ];
    for (why, f) in cases {
        let e = w.submit(design(r, f)).unwrap_err();
        assert!(e.contains(why), "{why}: {e}");
    }
    // A footpath has no cross-section to design.
    w.submit(Command::BuildRoad {
        a: m(200, -30),
        b: m(200, -60),
        kind: EdgeKind::Footpath,
        bend: None,
        raised: false,
    })
    .unwrap();
    let path = RoadId(w.roads.len() as u32 - 1);
    let e = w.submit(design(path, |s| s.pave_l = 0)).unwrap_err();
    assert!(e.contains("only streets"), "{e}");
}

#[test]
fn the_designer_steps_round_each_part() {
    let s = Section::default();
    for (part, name) in PARTS.iter().enumerate() {
        let mut x = s;
        let mut seen = vec![x];
        for _ in 0..10 {
            x = step(&x, part, true);
            if x == s {
                break;
            }
            seen.push(x);
        }
        assert_eq!(x, s, "{name} comes round again");
        assert!(seen.len() > 1, "{name} changes");
        assert_eq!(step(&step(&s, part, true), part, false), s);
    }
}

#[test]
fn undo_and_replay_give_the_same_world_and_management_pays() {
    let mut w = lane();
    let r = the_lane(&w);
    let before = w.state_hash();
    let mut h = EditHistory::new();
    let c = design(r, |s| {
        s.verge_l = 3_000;
        s.tree_m = 15;
    });
    h.submit(&mut w, c.clone()).unwrap();
    let after = w.state_hash();
    h.undo(&mut w).unwrap();
    assert_eq!(w.state_hash(), before);
    h.redo(&mut w).unwrap();
    assert_eq!(w.state_hash(), after);
    let mut again = World::blank(78);
    for j in &w.journal {
        again.run_until(j.tick);
        let _ = again.submit(j.command.clone());
    }
    again.run_until(w.tick);
    assert_eq!(again.state_hash(), w.state_hash());
    // In Management the council pays: turf and trees.
    let mut w = lane();
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: 0,
    })
    .unwrap();
    let c = design(r, |s| {
        s.verge_l = 3_000;
        s.tree_m = 15;
    });
    let Command::DesignRoad { section, .. } = &c else {
        unreachable!()
    };
    let p = w.design_price(r, section);
    let (_, trees) = {
        let mut x = w.clone();
        x.submit(c.clone()).unwrap();
        x.road_counts(r)
    };
    assert!(p >= trees as i64 * TREE_P, "{p}");
    let q = w.works_quote(&c).unwrap();
    assert_eq!(q.p, p);
    assert_eq!(q.payer, w.council_of_road(r));
}

/// Review 1: a bridge narrowed can be put back as built (never wider).
#[test]
fn a_bridge_narrowed_can_be_put_back() {
    let mut w = lane();
    let r = the_lane(&w);
    w.roads[r.index()].raised = true;
    w.submit(design(r, |s| s.pave_l = 1_200)).unwrap();
    w.submit(design(r, |_| {})).unwrap();
    let e = w.submit(design(r, |s| s.pave_l = 3_000)).unwrap_err();
    assert!(e.contains("bridge deck"), "{e}");
}

/// Review 2: a building the street already reaches still blocks it
/// growing further toward it.
#[test]
fn a_building_already_reached_blocks_any_widening_toward_it() {
    let mut w = World::blank(79);
    w.submit(Command::BuildRoad {
        a: m(300, 0),
        b: m(100, 0),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    // A cottage 4 m from the middle: inside the standard 5.5 m side.
    w.submit(Command::PlaceBuildingAt {
        def: "ec.cottage".into(),
        front: m(200, 4),
        face_x: 0,
        face_y: -1,
    })
    .unwrap();
    let r = RoadId(0);
    let e = w
        .submit(design(r, |s| {
            s.verge_r = 6_000;
            s.pave_r = 4_000;
        }))
        .unwrap_err();
    assert!(e.contains("would run into Cottage"), "{e}");
    // Narrowing that side is still allowed.
    w.submit(design(r, |s| s.pave_r = 0)).unwrap();
}

/// Review 3: a strongly curved street's pieces all run one way, so its
/// left stays its left.
#[test]
fn a_hairpin_keeps_its_left_on_the_left() {
    let mut w = World::blank(79);
    w.submit(Command::BuildRoad {
        a: m(100, 0),
        b: m(140, 0),
        kind: EdgeKind::Street,
        bend: Some(m(80, -60)),
        raised: false,
    })
    .unwrap();
    let r = RoadId(0);
    let pieces = w.road_pieces(r);
    assert!(pieces.len() > 2, "{}", pieces.len());
    let joined = pieces
        .iter()
        .filter(|(_, q)| pieces.iter().any(|(p, _)| p == q))
        .count();
    assert_eq!(joined, pieces.len() - 1, "{pieces:?}");
    assert_eq!(pieces[0].0, w.roads[0].a);
}

/// Review 5: a building may not be placed in a designed street's verge
/// or pavement.
#[test]
fn a_building_may_not_stand_in_a_designed_street() {
    let mut w = lane();
    let r = the_lane(&w);
    let at = Command::PlaceBuildingAt {
        def: "ec.cottage".into(),
        front: m(220, -12),
        face_x: 0,
        face_y: 1,
    };
    // Standard: it fits.
    let mut x = w.clone();
    x.submit(at.clone()).unwrap();
    w.submit(design(r, |s| {
        s.verge_l = 6_000;
        s.pave_l = 4_000;
    }))
    .unwrap();
    let e = w.submit(at).unwrap_err();
    assert!(e.contains("Road 1"), "{e}");
}

/// Review 4: every street's pieces in one pass (for drawing) are the same
/// as asked for one street at a time.
#[test]
fn all_pieces_at_once_are_each_streets_pieces() {
    let w = crate::redevelop_report::street_world();
    let all = w.road_pieces_all();
    assert_eq!(all.len(), w.roads.len());
    for r in &w.roads {
        assert_eq!(all[r.id.index()], w.road_pieces(r.id), "{}", r.name);
    }
}
