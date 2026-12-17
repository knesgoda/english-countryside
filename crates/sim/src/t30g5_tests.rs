//! Section 69: T-30 at G5.

use crate::geo::Sign;
use crate::t30;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::at;

fn arm(w: &World, j: JunctionId, f: impl Fn((i64, i64)) -> bool) -> ApproachId {
    *w.junctions.junctions[j.index()]
        .approaches
        .iter()
        .find(|a| f(w.junctions.approach(**a).dir))
        .unwrap()
}

fn turn(w: &World, j: JunctionId, from: ApproachId, to: ApproachId) -> MovementId {
    w.junctions
        .live_movements(j)
        .find(|x| x.from == from && x.to == to)
        .unwrap()
        .id
}

/// The world's hash without the last journal entry (a refused command is
/// still journaled).
fn unjournaled(w: &World) -> u64 {
    let mut c = w.clone();
    c.journal.pop();
    c.state_hash()
}

/// The rural T at 03:30 with nobody on South Lane owning a car.
fn rural_lane_without_cars() -> (t30::Fixture, World) {
    let f = t30::rural(t30::T30_SEED);
    let mut w = f.w.clone();
    w.run_until(at(1, 3, 30));
    let lane = f.arms.iter().find(|a| a.name == "South Lane").unwrap();
    let hh: Vec<HouseholdId> = w
        .households
        .iter()
        .filter(|h| lane.homes.contains(&h.home))
        .map(|h| h.id)
        .collect();
    assert!(!hh.is_empty(), "households on South Lane");
    for h in hh {
        w.sell_cars(h);
    }
    (f, w)
}

// Before this section a ban was checked only against homes with a car and
// bus stops, so banning the turn into a lane where nobody has a car left its
// homes out of reach of an ambulance or fire engine (vehicles do not turn
// round in the road, so from the towns the left turn is the only way in).
#[test]
fn a_ban_that_cuts_off_emergency_vehicles_is_refused() {
    let (f, mut w) = rural_lane_without_cars();
    let j = f.j;
    let s = arm(&w, j, |d| d.1 < -900);
    let e = arm(&w, j, |d| d.0 > 900);
    let wst = arm(&w, j, |d| d.0 < -900);
    let mut p = w.junction_plan(j).unwrap();
    p.set_sign(s, Sign::Stop);
    p.set_banned(turn(&w, j, e, s), true);
    let hash = w.state_hash();
    let err = w
        .submit(Command::EditJunction { plan: p })
        .expect_err("refused: nothing from the towns could get into South Lane");
    assert!(err.contains("cannot be banned"), "{err}");
    assert!(
        err.contains("emergency vehicles from the towns could no longer reach"),
        "{err}"
    );
    let lane = f.arms.iter().find(|a| a.name == "South Lane").unwrap();
    assert!(
        lane.homes.iter().any(|h| err.ends_with(&w.place(*h).name)),
        "names a home on South Lane: {err}"
    );
    assert_eq!(unjournaled(&w), hash, "nothing changed but the journal");
    // The right turn in from the dead-end west arm is no way in from the
    // towns: banning it is fine.
    let mut p = w.junction_plan(j).unwrap();
    p.set_banned(turn(&w, j, wst, s), true);
    let said = w.submit(Command::EditJunction { plan: p });
    assert!(said.is_ok(), "{said:?}");
}

// The single search used for the check finds what routing finds, for every
// place, with and without bans.
#[test]
fn reach_agrees_with_routing_for_every_place() {
    let (f, mut w) = rural_lane_without_cars();
    let j = f.j;
    let s = arm(&w, j, |d| d.1 < -900);
    let wst = arm(&w, j, |d| d.0 < -900);
    for ban in [false, true] {
        if ban {
            let mut p = w.junction_plan(j).unwrap();
            p.set_banned(turn(&w, j, wst, s), true);
            p.set_banned(turn(&w, j, s, wst), true);
            w.submit(Command::EditJunction { plan: p }).expect("banned");
        }
        let reach = w.service_reach();
        let g = &reach[0];
        let gk = crate::transport::kerb_path(&w.graph, w.place(w.gateway_place().unwrap()).node)
            .map(|k| *k.nodes.last().unwrap())
            .unwrap();
        let targets = w.service_targets();
        assert!(targets.len() > 20, "{}", targets.len());
        for (p, k) in targets {
            let to = w
                .graph
                .route_through_closures(gk, k, crate::geo::Mode::Car)
                .is_some();
            let back = w
                .graph
                .route_through_closures(k, gk, crate::geo::Mode::Car)
                .is_some();
            assert_eq!(g.to[k.index()], to, "to {} (bans {ban})", w.place(p).name);
            assert_eq!(
                g.back[k.index()],
                back,
                "back {} (bans {ban})",
                w.place(p).name
            );
        }
    }
}
