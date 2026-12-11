//! Cases found in review.

use crate::model::Actor;
use crate::t31g2::{apply_act, Act};
use crate::world::Command;
use ec_sim_core::time::TICKS_PER_MINUTE;

/// Checking whether there is a road out (for a job in the region) plans a
/// drive but starts none: it must not count a driver going round. The
/// drive that does start is counted once.
#[test]
fn a_route_check_is_not_counted_as_going_round() {
    let (g, lane) = crate::t31g2c::with_lane(0xEC00_0031_0001);
    let mut w = g.f.w.clone();
    w.submit(Command::SetHarm { on: true }).unwrap();
    w.emergency.scripted = vec![crate::emergency::Hurt::Serious];
    w.drive_now(g.f.driver, g.f.dest).unwrap();
    let (_, robin, tc) = g.hit;
    w.run_until(tc - 3);
    apply_act(&mut w, &Act::StepOut(vec![Actor::Resident(robin)]));
    w.run_until(tc + 5 * TICKS_PER_MINUTE);
    assert!(w.emergency.cases.first().is_some_and(|c| c.open()));
    let gw = w.gateway_place().unwrap();
    // The check plans round the scene, by the back lane.
    let route = w.drive_route(g.oncoming_home, gw).unwrap();
    assert!(route.edges.iter().any(|e| lane.contains(e)));
    assert!(w.detours.went_round.iter().all(|n| *n == 0));
    let route = w.drive_route(gw, g.oncoming_home).unwrap();
    assert!(route.edges.iter().any(|e| lane.contains(e)));
    assert!(w.detours.went_round.iter().all(|n| *n == 0));
    // The real drive home is counted, once.
    w.drive_now(g.oncoming, g.oncoming_home).unwrap();
    assert_eq!(w.detours.went_round.first().copied(), Some(1));
}
