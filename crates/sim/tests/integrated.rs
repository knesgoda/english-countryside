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

/// Section 65 review: a young child at home with no school place goes out
/// with one grown-up at a time. When two grown-ups of the household each
/// have an outing from home at about the same time, the child is not on
/// both plans (one would set off expecting to lead a child who is with the
/// other). Raised by the review; no such case has turned up yet, so this
/// watches for one.
#[test]
fn a_child_at_home_is_led_by_one_grown_up_at_a_time() {
    use ec_sim::model::{is_adult, needs_escort, ResState};
    let mut w = review::scene().w;
    let end = 8 * 86_400;
    let mut checked = 0;
    while w.tick < end {
        let t = w.tick;
        w.run_until(t + 3_600);
        for k in &w.residents {
            if !needs_escort(k.age) || k.school.is_some() || k.state == ResState::Gone {
                continue;
            }
            let hh = &w.households[k.household.index()];
            let leaders: Vec<_> = hh
                .members
                .iter()
                .filter(|m| is_adult(w.resident(**m).age))
                // In hospital or gone: their plan waits (and is made again).
                .filter(|m| {
                    !matches!(
                        w.resident(**m).state,
                        ResState::Gone | ResState::Patient { .. } | ResState::Care { .. }
                    )
                })
                .filter(|m| {
                    let r = w.resident(**m);
                    r.plan
                        .iter()
                        .skip(r.plan_idx as usize)
                        .any(|a| a.carry.contains(&k.id))
                })
                .collect();
            checked += 1;
            // Two of them leading the child out within the same hour.
            let times = |m: &ec_sim_core::ids::ResidentId| -> Vec<u64> {
                let r = w.resident(*m);
                r.plan
                    .iter()
                    .skip(r.plan_idx as usize)
                    .filter(|a| a.carry.contains(&k.id))
                    .map(|a| a.depart_at)
                    .collect()
            };
            let clash = leaders.iter().enumerate().any(|(i, a)| {
                leaders[i + 1..].iter().any(|b| {
                    times(a)
                        .iter()
                        .any(|x| times(b).iter().any(|y| x.abs_diff(*y) < 3_600))
                })
            });
            assert!(
                !clash,
                "{} at {}: {} is on the plans of {:?}",
                w.tick,
                fmt_hm(w.tick),
                k.name,
                leaders
                    .iter()
                    .map(|m| w.resident(**m).name.clone())
                    .collect::<Vec<_>>()
            );
        }
    }
    assert!(checked > 0);
}
