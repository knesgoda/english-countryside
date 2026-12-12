//! The railway and its commuter trains (SYS-10 rail; T-06, Section 35):
//! a branch line built a section at a time from the main line, stations
//! served when the line passes them, an hourly train, passengers who queue,
//! board while there is room and decide again when a train is cancelled or
//! full, and nobody moved anywhere a train did not take them.

use ec_sim::geo::EdgeKind;
use ec_sim::model::*;
use ec_sim::rail::*;
use ec_sim::rail_report as rr;
use ec_sim::villages_report::brookside_managed;
use ec_sim::world::{Command, World};
use ec_sim_core::time::{at, TICKS_PER_MINUTE};
use ec_sim_core::PosMm;

const MIN: u64 = TICKS_PER_MINUTE;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn rail(w: &mut World, x: i64, y: i64, raised: bool) -> Result<String, String> {
    w.submit(Command::BuildRailway {
        to: m(x, y),
        bend: None,
        raised,
    })
}

#[test]
fn the_report_passes() {
    let rep = rr::run();
    for c in &rep.checks {
        assert!(c.pass, "{}: {}", c.name, c.detail);
    }
    assert!(rep.checks.len() >= 15);
}

#[test]
fn the_report_is_the_same_every_run() {
    let a = rr::run();
    let b = rr::run();
    assert_eq!(a.final_hash, b.final_hash);
}

#[test]
fn the_line_leaves_the_main_line_south_of_the_county_road() {
    let (w, _) = brookside_managed();
    let gw = w.gateway_place().expect("the county road");
    let road = w.graph.node(w.place(gw).node).pos;
    let r = w.rail_gateway().expect("the rail gateway");
    assert_eq!((r.x, r.y), (road.x, road.y + RAIL_GATEWAY_DY_MM));
    assert_eq!(w.line_end(), Some(r));
    assert_eq!(w.rail, Rail::default());
}

#[test]
fn sections_have_a_least_and_a_most() {
    let (mut w, _) = brookside_managed();
    let gw = w.rail_gateway().expect("the rail gateway");
    let e = rail(&mut w, gw.x / 1000 - 10, gw.y / 1000, false).unwrap_err();
    assert!(e.contains("too short"), "{e}");
    let e = rail(&mut w, gw.x / 1000 - 1500, gw.y / 1000, false).unwrap_err();
    assert!(e.contains("too long"), "{e}");
    let e = rail(&mut w, gw.x / 1000 - 30, gw.y / 1000, true).unwrap_err();
    assert!(e.contains("ramps"), "{e}");
    rail(&mut w, gw.x / 1000 - 300, gw.y / 1000, false).unwrap();
    assert_eq!(w.rail.sections.len(), 1);
    // No stations: the train company does not run trains yet.
    assert!(!w.rail.running);
}

#[test]
fn a_road_crosses_the_railway_on_a_bridge_and_never_on_the_level() {
    let (mut w, _) = brookside_managed();
    rail(&mut w, -500, -230, false).unwrap();
    let flat = w.submit(Command::BuildRoad {
        a: m(-200, -200),
        b: m(-200, -262),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    });
    assert!(flat.unwrap_err().contains("on the level"));
    // Over it: the bridge's deck clears the line by 4.5 m.
    let over = w.submit(Command::BuildRoad {
        a: m(-200, -200),
        b: m(-200, -262),
        kind: EdgeKind::Street,
        bend: None,
        raised: true,
    });
    assert!(over.is_ok(), "{over:?}");
    // And the railway cannot then be taken across the new road's ends on
    // the level either (the line only grows from its end, westwards here).
    let across = rail(&mut w, -500, -100, false);
    assert!(across.is_ok(), "{across:?}");
}

#[test]
fn the_railway_goes_over_a_road_on_a_bridge() {
    let (mut w, _) = brookside_managed();
    // A lane south from Bridge Lane, then the line westwards across it.
    w.submit(Command::BuildRoad {
        a: m(-100, -80),
        b: m(-100, -300),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    rail(&mut w, -40, -230, false).unwrap();
    let e = rail(&mut w, -160, -230, false).unwrap_err();
    assert!(e.contains("on the level"), "{e}");
    let ok = rail(&mut w, -160, -230, true);
    assert!(
        ok.as_ref().is_ok_and(|s| s.contains("on a bridge")),
        "{ok:?}"
    );
    // A building may not stand on the line.
    let e = w
        .submit(Command::PlaceBuilding {
            def: "ec.cottage".into(),
            front: m(-94, -228),
            rot: 3,
        })
        .unwrap_err();
    assert!(e.contains("railway") || e.contains("would sit on"), "{e}");
}

fn street(w: &mut World, a: (i64, i64), b: (i64, i64)) -> Result<String, String> {
    w.submit(Command::BuildRoad {
        a: m(a.0, a.1),
        b: m(b.0, b.1),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
}

#[test]
fn a_section_ending_where_a_road_bends_does_not_cross_it_on_the_level() {
    // Review finding: a lane in two pieces meeting at y = -230, and the
    // line built to exactly that point and on: neither section touched
    // the lane anywhere but at the ends of its pieces, so both were let
    // through on the level.
    let (mut w, _) = brookside_managed();
    street(&mut w, (-100, -80), (-100, -230)).unwrap();
    street(&mut w, (-100, -230), (-100, -300)).unwrap();
    let e = rail(&mut w, -100, -230, false).unwrap_err();
    assert!(e.contains("on the level"), "{e}");
    // Stopping short and going over it on a bridge is still fine.
    rail(&mut w, -40, -230, false).unwrap();
    let ok = rail(&mut w, -160, -230, true);
    assert!(ok.is_ok(), "{ok:?}");
}

#[test]
fn a_road_ending_on_a_bend_in_the_line_is_a_level_crossing() {
    let (mut w, _) = brookside_managed();
    rail(&mut w, -100, -230, false).unwrap();
    rail(&mut w, -300, -230, false).unwrap();
    // A street down to exactly the point where the two sections meet.
    let e = street(&mut w, (-100, -100), (-100, -230)).unwrap_err();
    assert!(e.contains("on the level"), "{e}");
    // And one running along the line on the level.
    let e = street(&mut w, (-150, -230), (-250, -230)).unwrap_err();
    assert!(e.contains("on the level"), "{e}");
}

#[test]
fn trains_start_once_the_line_passes_a_platform() {
    let (mut w, _) = brookside_managed();
    w.submit(Command::BuildRoad {
        a: m(20, -80),
        b: m(20, -215),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    w.submit(Command::PlaceBuilding {
        def: "ec.station".into(),
        front: m(40, -220),
        rot: 2,
    })
    .unwrap();
    // A line 20 m south of the platform does not serve it.
    rail(&mut w, -300, -245, false).unwrap();
    assert!(!w.rail.running);
    assert!(w.rail_times().stations.is_empty());
    let station = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::Station)
        .unwrap()
        .id;
    assert!(w.rail_station_lines(station)[0].contains("No trains run yet"));
    // A fresh world with the line beside it: served, and running.
    let f = rr::build();
    assert!(f.w.rail.running);
    assert_eq!(f.w.rail_times().stations.len(), 2);
    assert!(f.w.place(f.brookside_station).name == "Brookside station");
    assert!(f.w.place(f.thornley_station).name == "Thornley station");
}

#[test]
fn disruptions_are_for_trains_still_to_come() {
    let f = rr::build();
    let mut w = f.w;
    let past = w.tick - MIN;
    assert!(w
        .submit(Command::DisruptTrain {
            leaves: past,
            cancel: true
        })
        .unwrap_err()
        .contains("already left"));
    let odd = at(f.day, 7, 11);
    assert!(w
        .submit(Command::DisruptTrain {
            leaves: odd,
            cancel: true
        })
        .unwrap_err()
        .contains("no train leaves"));
    let ok = at(f.day, 7, 10);
    assert!(w
        .submit(Command::DisruptTrain {
            leaves: ok,
            cancel: true
        })
        .is_ok());
    // Not known until it is due to leave the towns: the planner still
    // offers it before then, and the next one after.
    let (home, dest) = (w.resident(f.joiners[1]).home, f.workshop);
    let before = w.rail_trip(home, dest, at(f.day, 7, 0)).unwrap();
    w.run_until(ok + 1);
    let after = w.rail_trip(home, dest, at(f.day, 7, 0)).unwrap();
    assert!(after.1 >= before.1 + 60 * MIN);
}

#[test]
fn the_planner_takes_the_train_only_when_it_is_quicker_than_walking() {
    let f = rr::build();
    let w = &f.w;
    let home = w.resident(f.joiners[1]).home;
    // Due at 07:55: the 07:10 gets there at 07:36, 16 minutes door to door
    // against a 35 minute walk.
    let by = at(f.day, 7, 55);
    let (set, arr) = w.village_train_by(home, f.workshop, by).unwrap();
    assert!(arr <= by && arr + RAIL_EARLY_MAX >= by);
    assert!(arr - set + RAIL_MARGIN <= w.walk_est(home, f.workshop));
    // Due at 08:25: the 07:10 would be 49 minutes early, the 08:10 late.
    assert!(w
        .village_train_by(home, f.workshop, at(f.day, 8, 25))
        .is_none());
    // Between two places in Brookside: walking always wins.
    let shop = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::Shop && w.village_of_place(p.id) == ec_sim::region::FIRST)
        .unwrap()
        .id;
    assert!(w
        .village_train(f.workshop, shop, at(f.day, 10, 0))
        .is_none());
}

#[test]
fn fares_children_half_and_under_fives_free() {
    assert_eq!(FARE_P, 509);
    assert_eq!(CHILD_FARE_P, 254);
    assert_eq!(CARS * (SEATS_PER_CAR + STANDING_PER_CAR), 166);
}

#[test]
fn a_full_day_by_train_keeps_every_check() {
    let f = rr::build();
    let mut w = f.w;
    let end = at(f.day + 1, 0, 0);
    while w.tick < end {
        let t = w.tick + MIN;
        w.run_until(t);
        let v = w.rail_violations();
        assert!(v.is_empty(), "{v:?}");
    }
    assert!(w.rail.stats.boardings > 0);
    assert!(w.rail.runs.is_empty(), "every train back in the towns");
}
