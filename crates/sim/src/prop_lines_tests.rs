//! Section 81: lines of props (GP-004).

use super::*;
use crate::geo::EdgeKind;
use crate::placement::EditHistory;
use crate::props::kind_named;
use crate::replace_report::{lane, m};

fn line(id: &str, a: PosMm, b: PosMm, bend: Option<PosMm>, spacing: Option<i64>) -> Command {
    let kind = kind_named(id).unwrap();
    Command::PropLine {
        kind,
        a,
        b,
        bend,
        spacing_mm: spacing.unwrap_or(default_spacing(kind)),
    }
}

#[test]
fn a_hedge_runs_end_to_end_and_undoes_as_one() {
    let mut w = lane();
    let before = w.state_hash();
    let mut h = EditHistory::new();
    let msg = h
        .submit(&mut w, line("hedge", m(110, -15), m(290, -15), None, None))
        .unwrap();
    // 180 m at 1.9 m: a hedge every 1.9 m from the start, 95 in all.
    let n = w.props_standing().len();
    assert_eq!(n, 95, "{msg}");
    assert!(msg.contains("95 × Hedge"), "{msg}");
    // Each faces out of the line to its left (north, toward the lane).
    assert!(w
        .props
        .list
        .iter()
        .all(|p| (p.face_x, p.face_y) == (0, 1000)));
    h.undo(&mut w).unwrap();
    assert_eq!(w.state_hash(), before);
    assert!(w.props_standing().is_empty());
}

#[test]
fn a_hedge_leaves_a_gap_where_a_path_crosses() {
    let mut w = lane();
    w.submit(Command::BuildRoad {
        a: m(200, 0),
        b: m(200, -40),
        kind: EdgeKind::Footpath,
        bend: None,
        raised: false,
    })
    .unwrap();
    let msg = w
        .submit(line("hedge", m(110, -15), m(290, -15), None, None))
        .unwrap();
    assert!(
        msg.contains("left out") && msg.contains("footpath"),
        "{msg}"
    );
    assert!(w.props_standing().len() < 95);
    // Nothing stands across the path.
    assert!(w
        .props_standing()
        .iter()
        .all(|(_, p, _)| (p.at.x - 200_000).abs() > 1_000));
}

#[test]
fn a_curved_line_of_trees_keeps_its_spacing() {
    let mut w = lane();
    w.submit(line(
        "tree",
        m(120, -20),
        m(280, -20),
        Some(m(200, -60)),
        Some(10_000),
    ))
    .unwrap();
    let pts: Vec<PosMm> = w.props_standing().iter().map(|(_, p, _)| p.at).collect();
    assert!(pts.len() >= 17, "{}", pts.len());
    for p in pts.windows(2) {
        let d = p[0].dist_mm(p[1]);
        // The straight line between two is a little shorter than the arc.
        assert!((9_000..=10_000).contains(&d), "{d}");
    }
    // It bends: the middle ones are well south of the ends.
    assert!(pts.iter().any(|p| p.y < -35_000));
}

#[test]
fn what_cannot_be_drawn_is_refused() {
    let mut w = lane();
    let cases = [
        (
            line("lamp", m(110, -9), m(290, -9), None, Some(100)),
            "spacing",
        ),
        (
            line("bollard", m(110, -9), m(800, -9), None, Some(1_000)),
            "more than 500",
        ),
        (
            line("bench", m(110, -1), m(290, -1), None, None),
            "not one bench",
        ),
        (line("bench", m(110, -9), m(110, -9), None, None), "longer"),
    ];
    for (c, why) in cases {
        let e = w.submit(c).unwrap_err();
        assert!(e.contains(why), "{why}: {e}");
    }
}

#[test]
fn lamps_along_the_lane_journal_and_management() {
    let mut w = lane();
    let c = line("lamp", m(110, -7), m(290, -7), None, None);
    w.submit(c.clone()).unwrap();
    // 180 m at 30 m: 7 lamps.
    assert_eq!(w.props_standing().len(), 7);
    let back = World::load_string(&w.save_string()).unwrap();
    assert_eq!(back.state_hash(), w.state_hash());
    let mut again = World::blank(78);
    for j in &w.journal {
        again.run_until(j.tick);
        let _ = again.submit(j.command.clone());
    }
    again.run_until(w.tick);
    assert_eq!(again.state_hash(), w.state_hash());
    // Management: seven lamps' price.
    let mut w = lane();
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: 0,
    })
    .unwrap();
    let q = w.works_quote(&c).unwrap();
    assert_eq!(q.p, 7 * KINDS[5].price_p);
}

/// Spacing closer than a prop's own size: every other one is too close.
#[test]
fn spacing_closer_than_a_bench_leaves_some_out() {
    let mut w = lane();
    let msg = w
        .submit(line("bench", m(110, -9), m(130, -9), None, Some(1_000)))
        .unwrap();
    assert!(msg.contains("too close to the one before"), "{msg}");
}

#[test]
fn a_fence_runs_from_the_first_click_to_the_second() {
    // Review: the first panel's middle sat on `a` (half a panel past the
    // start) and the last stopped short of `b`. A run now starts and ends
    // flush, its panels evenly spaced and never further apart than asked.
    let mut w = lane();
    let kind = kind_named("fence").unwrap();
    let k = crate::props::KINDS[kind as usize];
    let (a, b) = (m(120, -15), m(130, -15));
    w.submit(line("fence", a, b, None, None)).unwrap();
    let mut xs: Vec<i64> = w.props_standing().iter().map(|(_, p, _)| p.at.x).collect();
    xs.sort();
    assert_eq!(*xs.first().unwrap() - k.w_mm / 2, a.x, "{xs:?}");
    assert_eq!(*xs.last().unwrap() + k.w_mm / 2, b.x, "{xs:?}");
    for d in xs.windows(2) {
        let gap = d[1] - d[0];
        assert!(gap <= default_spacing(kind) && gap > 0, "{xs:?}");
    }
    // A run shorter than a panel takes one panel in the middle.
    let mut w = lane();
    w.submit(line("fence", m(150, -15), m(151, -15), None, None))
        .unwrap();
    let xs: Vec<i64> = w.props_standing().iter().map(|(_, p, _)| p.at.x).collect();
    assert_eq!(xs, vec![150_500]);
}

#[test]
fn trees_still_start_on_the_first_click() {
    let mut w = lane();
    w.submit(line("tree", m(120, -15), m(150, -15), None, None))
        .unwrap();
    let mut xs: Vec<i64> = w.props_standing().iter().map(|(_, p, _)| p.at.x).collect();
    xs.sort();
    assert_eq!(xs, vec![120_000, 130_000, 140_000, 150_000]);
}
