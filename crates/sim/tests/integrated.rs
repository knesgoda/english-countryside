//! Section 65 (T-33 at G4): defects found by running the built features
//! together in one world, each kept here as a test.

use ec_sim::review;
use ec_sim_core::time::fmt_hm;

/// The seed-52 region (the G4 review scene) lived in for ten days: no
/// child is ever without a responsible adult. Found by the integrated run:
/// on day 9 a mother at home with her three-year-old (who has no school
/// place) could not leave him to collect his brother and sister, so she
/// waited, gave up, and they were fetched only when the other mother came
/// home from work at 18:42, after the school's late care had closed.
#[test]
fn every_child_is_looked_after_for_ten_days_in_the_region() {
    let mut w = review::scene().w;
    let end = 10 * 86_400;
    while w.tick < end {
        let t = w.tick;
        w.run_until(t + 600);
        let bad = w.care_violations();
        assert!(bad.is_empty(), "{}: {bad:?}", fmt_hm(w.tick));
    }
}

/// A water main dug up in a lane on a school afternoon, cutting homes off
/// from the school for five hours (the integrated run, day 11: Pump Lane,
/// 14:20 to 19:15). The parents who cannot get through wait for the way to
/// open and then fetch their children; the school keeps the children while
/// they wait; nobody is left anywhere overnight; and those who work in the
/// towns still count as having a train home, the line cut only for now.
#[test]
fn a_lane_dug_up_on_a_school_afternoon_leaves_no_child_behind() {
    use ec_sim::Command;
    use ec_sim_core::ids::EdgeId;
    let mut w = review::scene().w;
    // The first weekday from day 2, at 14:20.
    let day = (2..9).find(|d| ec_sim::daily::weekday(*d) < 5).unwrap();
    w.run_until((day - 1) * 86_400 + 14 * 3_600 + 20 * 60);
    let lane = EdgeId(37);
    assert_eq!(w.graph.edge(lane).label, "Pump Lane");
    let school = w
        .residents
        .iter()
        .find_map(|r| r.school)
        .expect("a child with a school place");
    let homes_before = w
        .residents
        .iter()
        .filter(|r| r.school == Some(school))
        .filter(|r| w.walk_reach(w.place(r.home).node)[w.place(school).node.index()])
        .count();
    w.submit(Command::ScheduleWorks {
        edge: lane,
        minutes: 300,
        label: "Water main repair".into(),
    })
    .unwrap();
    let cut = w
        .residents
        .iter()
        .filter(|r| r.school == Some(school))
        .filter(|r| !w.walk_reach(w.place(r.home).node)[w.place(school).node.index()])
        .count();
    assert!(
        cut > 0 && homes_before > cut,
        "the lane cuts {cut} of {homes_before} children off"
    );
    // To the next morning: nobody without a grown-up, nothing else wrong,
    // and by nine in the evening no child still at school.
    let nine = (day - 1) * 86_400 + 21 * 3_600;
    let end = day * 86_400 + 7 * 3_600;
    while w.tick < end {
        let t = w.tick;
        w.run_until(t + 600);
        let bad = w.check_invariants();
        assert!(bad.is_empty(), "{}: {bad:?}", fmt_hm(w.tick));
        if w.tick == nine {
            let left: Vec<String> = w
                .residents
                .iter()
                .filter(|r| r.state == ec_sim::model::ResState::At(school))
                .map(|r| format!("{} {}", r.id, r.name))
                .collect();
            assert!(left.is_empty(), "still at school at 21:00: {left:?}");
        }
    }
}
