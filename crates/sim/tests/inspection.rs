//! Section 56: the street panel (G3 integrated inspection).

use ec_sim::geo::EdgeKind;
use ec_sim::inspection_report::{run, REGION_SEED};
use ec_sim::redevelop_report::{street_world, TERRACE};
use ec_sim_core::ids::EdgeId;
use ec_sim_core::PosMm;

#[test]
fn the_report_passes() {
    let r = run();
    for c in &r.checks {
        assert!(c.pass, "{}: {}", c.name, c.detail);
    }
    assert!(r.all_pass());
}

/// Review finding: the panel printed the edge's id where a piece's place in
/// the road belongs ("piece E-0057 of 4").
#[test]
fn a_piece_is_named_by_its_id_and_its_road_by_how_many_pieces_it_has() {
    let g = ec_sim::regiongen::generate(REGION_SEED).expect("region");
    let w = &g.w;
    let mut seen = 0;
    for ed in w
        .graph
        .edges
        .iter()
        .filter(|e| !e.removed && e.kind != EdgeKind::Stair)
    {
        let Some(r) = ed.road else { continue };
        let pieces = w
            .graph
            .edges
            .iter()
            .filter(|x| x.road == Some(r) && !x.removed)
            .count();
        let lines = w.way_lines(ed.id);
        let line = lines
            .iter()
            .find(|l| l.contains(" m long"))
            .expect("a length line");
        assert!(!line.contains("piece E-"), "{line}");
        assert!(
            line.contains(&format!("{r} has {pieces} piece")),
            "{line} (road {r} has {pieces})"
        );
        assert!(line.contains(&format!("({})", ed.id)), "{line}");
        seen += 1;
    }
    assert!(seen > 100, "{seen} road pieces");
}

/// Review finding: an unknown way (a QA variable, a stale id) panicked.
#[test]
fn a_way_that_is_not_there_says_so_and_does_not_panic() {
    let mut w = street_world();
    let lines = w.way_lines(EdgeId(99_999));
    assert_eq!(lines, vec!["That way is not there now.".to_string()]);
    // A removed piece says the same.
    let road = w.zoning.zones[TERRACE as usize].road;
    let gone = w
        .graph
        .edges
        .iter()
        .find(|e| e.road == Some(road))
        .expect("a piece")
        .id;
    w.graph.edges[gone.index()].removed = true;
    assert_eq!(
        w.way_lines(gone),
        vec!["That way is not there now.".to_string()]
    );
}

/// Review finding: the report's 30 m check passed when another way was
/// picked. Nothing is within 4 m of a point 30 m off Market Street's side
/// away from the plots.
#[test]
fn far_from_every_way_nothing_is_picked() {
    let w = street_world();
    let ed = w
        .graph
        .edges
        .iter()
        .find(|e| !e.removed && e.kind != EdgeKind::Stair)
        .expect("a way");
    let p = w.graph.node(ed.a).pos;
    // Well away from every node and piece of the village.
    let far = PosMm::new(p.x + 5_000_000, p.y + 5_000_000, 0);
    assert_eq!(w.way_at(far, 4_000), None);
    assert_eq!(w.way_at(p, 4_000).map(|_| ()), Some(()));
}
