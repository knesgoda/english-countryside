//! Ice and snow on the roads, and the parish gritter (SYS-13 part 5).

use ec_sim::brookside;
use ec_sim::geo::{EdgeKind, WATER_WALK, WATER_WHEELS};
use ec_sim::model::Account;
use ec_sim::weather::Sky;
use ec_sim::winter::*;
use ec_sim::winter_report::{braking, snow_day, streets, village, watch, winter_start};
use ec_sim::works::{WorksMode, START_GRANT_P};
use ec_sim::world::{Command, World};
use ec_sim_core::time::{at, time_of_day, TICKS_PER_HOUR};

const HOUR: u64 = TICKS_PER_HOUR;

#[test]
fn off_by_default_and_nothing_saved() {
    let p = brookside::village_with(false);
    let mut w = p.w;
    w.submit(Command::SetWeather { on: true }).unwrap();
    w.run_until(at(p.day + 2, 0, 0));
    assert_eq!(w.winter, Winter::default());
    assert!(!w.save_string().contains("\nwinter"));
    // Nothing to grit or hold while it is off.
    let street = streets(&w)[0];
    assert!(w
        .submit(Command::GritRoad {
            road: street,
            on: true
        })
        .is_err());
    assert!(w
        .submit(Command::HoldRoads {
            surface: Some(Surface::Ice)
        })
        .is_err());
    assert!(w.winter_lines().is_empty());
}

/// One working day with the roads held at `surface`, no gritting.
fn held_day(surface: Surface) -> RoadDay {
    let (mut w, d0) = village(WorksMode::Creative, 0, false);
    let day = d0 + 1;
    w.run_until(at(day, 0, 0));
    w.submit(Command::HoldRoads {
        surface: Some(surface),
    })
    .unwrap();
    w.run_until(at(day + 1, 0, 0) - 1);
    assert!(w.check_invariants().is_empty());
    w.winter
        .days
        .iter()
        .find(|d| d.day == day)
        .cloned()
        .unwrap_or_default()
}

#[test]
fn ice_slows_walks_and_drives_a_dry_road_does_not() {
    let dry = held_day(Surface::Dry);
    assert_eq!((dry.walks_slowed, dry.drives_slowed), (0, 0));
    let ice = held_day(Surface::Ice);
    assert!(ice.walks_slowed > 0, "walks on ice: {ice:?}");
    assert!(ice.drives_slowed > 0, "drives on ice: {ice:?}");
    assert!(ice.walk_extra > 0 && ice.drive_extra > 0);
    let snow = held_day(Surface::Snow);
    // On snow people walk a little slower than usual, less so than on ice.
    assert!(snow.walks_slowed > 0);
    assert!(snow.walk_extra < ice.walk_extra);
}

#[test]
fn surfaces_in_order() {
    // Walking: ice is the slowest underfoot; driving: ice and snow alike.
    assert!(Surface::Ice.walk_pace() < Surface::Snow.walk_pace());
    assert!(Surface::Snow.walk_pace() < Surface::Dry.walk_pace());
    assert_eq!(Surface::Ice.drive_pace(), Surface::Snow.drive_pace());
    assert!(Surface::Slush.drive_pace() > Surface::Snow.drive_pace());
    assert_eq!(Surface::Wet.drive_pace(), Surface::Dry.drive_pace());
    // Grip: wet halves it, ice is a tenth.
    assert!(Surface::Ice.grip() < Surface::Snow.grip());
    assert!(Surface::Snow.grip() < Surface::Wet.grip());
    assert!(Surface::Wet.grip() < Surface::Dry.grip());
    // Salt: ice turns wet, falling snow turns to slush.
    assert_eq!(Surface::Ice.treated(false), Surface::Wet);
    assert_eq!(Surface::Snow.treated(true), Surface::Slush);
    assert_eq!(Surface::Deep.treated(false), Surface::Wet);
    // A clear night's road is colder than the air; a windy or cloudy one
    // less so; by day it is the air.
    let night = at(10, 2, 0);
    let clear = road_temp_dc(night, Sky::Clear, 20, 5);
    let windy = road_temp_dc(night, Sky::Clear, 20, WINDY_KPH);
    let cloudy = road_temp_dc(night, Sky::Cloudy, 20, 5);
    assert!(clear < windy && windy < 20);
    assert!(clear < cloudy && cloudy < 20);
    assert_eq!(road_temp_dc(at(10, 13, 0), Sky::Clear, 20, 5), 20);
}

#[test]
fn the_gritter_goes_out_on_a_frosty_forecast_and_the_parish_pays() {
    let (mut plain, d0) = village(WorksMode::Management, START_GRANT_P, false);
    let (mut grit, _) = village(WorksMode::Management, START_GRANT_P, true);
    let end = at(winter_start(d0) + 9, 0, 0);
    plain.run_until(end);
    let steps = watch(&mut grit, end);
    let runs = &grit.winter.runs;
    let frost: Vec<&GritRun> = runs.iter().filter(|r| !r.snow).collect();
    assert!(!frost.is_empty(), "a frosty forecast in the first winter");
    for r in &frost {
        assert_eq!(time_of_day(r.at), RUN_AT);
        assert!(r.forecast_dc <= FORECAST_DC);
        assert!(r.went && r.paid_p == r.price_p && r.price_p == run_price_p(r.metres));
    }
    // Every evening with a frosty forecast had its run, and no other.
    for s in steps.iter().filter(|s| s.forecast_dc.is_some()) {
        let ran = runs.iter().any(|r| r.at == s.t && !r.snow && r.went);
        assert_eq!(ran, s.forecast_dc.unwrap() <= FORECAST_DC, "{s:?}");
    }
    // Salt down keeps the gritted streets off the ice.
    assert!(steps
        .iter()
        .filter(|s| s.salted)
        .all(|s| s.street != Some(Surface::Ice)));
    // The parish paid exactly the runs.
    let paid: i64 = runs.iter().map(|r| r.paid_p).sum();
    assert!(paid > 0);
    assert_eq!(
        plain.balance(Account::Parish) - grit.balance(Account::Parish),
        paid
    );
    assert!(grit.check_invariants().is_empty());
}

#[test]
fn deep_snow_closes_untreated_roads_and_gritted_streets_stay_open() {
    let (plain, d0) = village(WorksMode::Management, START_GRANT_P, false);
    let (grit, _) = village(WorksMode::Management, START_GRANT_P, true);
    let day = winter_start(d0 + 28) + 1;
    let a = snow_day(plain, day);
    let b = snow_day(grit, day);
    assert!(a.closed_at.is_some() && a.closed_edges > 0);
    assert!(!a.open_streets);
    assert!(b.open_streets, "the gritted streets stayed open");
    assert!(b.runs > 0, "the gritter went out in the snow");
    assert!(a.violations.is_empty() && b.violations.is_empty());
    // Closed to wheels, open on foot, with the reason given.
    let w = World::load_string(&a.save).unwrap();
    let e = w.winter.closed[0];
    let bits = w
        .graph
        .under_water
        .iter()
        .find(|(x, _)| *x == e)
        .map(|(_, b)| *b)
        .unwrap();
    assert_eq!(bits & WATER_WHEELS, WATER_WHEELS);
    assert_eq!(bits & WATER_WALK, 0);
    let why = w.snowed_reason(e).unwrap();
    assert!(
        why.contains("closed by") && why.contains("of snow"),
        "{why}"
    );
    // Only roads close: never a footpath.
    assert!(w
        .winter
        .closed
        .iter()
        .all(|e| wheeled(w.graph.edges[e.index()].kind)));
}

#[test]
fn braking_on_ice_takes_far_longer_than_on_a_dry_road() {
    let dry = braking(Surface::Dry);
    let wet = braking(Surface::Wet);
    let ice = braking(Surface::Ice);
    assert!(dry.stopped_short && dry.contact_mm_s.is_none());
    assert!(dry.stop_mm < wet.stop_mm && wet.stop_mm < ice.stop_mm);
    assert!(ice.contact_mm_s.is_some(), "on ice the car cannot stop");
}

#[test]
fn winter_roads_survive_a_save_and_their_commands_are_journaled() {
    let (mut w, d0) = village(WorksMode::Management, START_GRANT_P, true);
    let day = winter_start(d0 + 28) + 1;
    w.run_until(at(day, 7, 0));
    w.submit(Command::HoldWeather {
        sky: Some(Sky::Snow),
    })
    .unwrap();
    w.run_until(at(day, 20, 0));
    assert!(w.winter.surface >= Surface::Snow);
    let mut b = World::load_string(&w.save_string()).unwrap();
    assert_eq!(b.winter, w.winter);
    assert_eq!(b.journal, w.journal, "the commands decode as saved");
    let release = at(day + 1, 7, 0);
    for x in [&mut w, &mut b] {
        x.run_until(release);
        x.submit(Command::HoldWeather { sky: None }).unwrap();
        x.run_until(at(day + 2, 12, 0));
    }
    assert_eq!(w.state_hash(), b.state_hash());
    let ours = w
        .journal
        .iter()
        .filter(|j| {
            j.accepted
                && matches!(
                    j.command,
                    Command::SetWinterRoads { .. } | Command::GritRoad { .. }
                )
        })
        .count();
    assert_eq!(ours, 1 + streets(&w).len());
}

#[test]
fn the_gritting_route_takes_roads_only_once() {
    let (mut w, _) = village(WorksMode::Management, START_GRANT_P, false);
    let street = streets(&w)[0];
    let ok = w
        .submit(Command::GritRoad {
            road: street,
            on: true,
        })
        .unwrap();
    assert!(ok.contains("on the parish gritting route"), "{ok}");
    assert!(w.on_grit_route(street));
    // Twice is refused, and so is taking off a road that is not on it.
    assert!(w
        .submit(Command::GritRoad {
            road: street,
            on: true
        })
        .is_err());
    let other = streets(&w)[1];
    assert!(w
        .submit(Command::GritRoad {
            road: other,
            on: false
        })
        .is_err());
    // A path is not gritted.
    let path = w
        .roads
        .iter()
        .find(|r| !r.removed && r.kind == EdgeKind::Footpath)
        .map(|r| r.id)
        .expect("Brookside's footpath");
    let e = w
        .submit(Command::GritRoad {
            road: path,
            on: true,
        })
        .unwrap_err();
    assert!(e.contains("path"), "{e}");
    // Off again: the route is empty and costs nothing.
    w.submit(Command::GritRoad {
        road: street,
        on: false,
    })
    .unwrap();
    assert!(w.winter.gritted.is_empty() && w.grit_metres() == 0);
}

#[test]
fn turning_winter_roads_off_clears_the_closures() {
    let (mut w, d0) = village(WorksMode::Management, START_GRANT_P, false);
    let day = winter_start(d0 + 28) + 1;
    w.run_until(at(day, 7, 0));
    w.submit(Command::HoldWeather {
        sky: Some(Sky::Snow),
    })
    .unwrap();
    w.run_until(at(day + 1, 6, 0));
    assert!(!w.winter.closed.is_empty(), "deep snow by morning");
    w.submit(Command::SetWinterRoads { on: false }).unwrap();
    w.run_until(w.tick + HOUR);
    assert!(w.winter.closed.is_empty());
    assert!(
        w.graph.under_water.is_empty(),
        "no brook, so nothing closed"
    );
    assert_eq!(w.winter.surface, Surface::Dry);
    assert!(w.check_invariants().is_empty());
}

#[test]
fn a_road_built_in_deep_snow_is_closed_with_the_rest() {
    let mut w = World::blank(7);
    w.submit(Command::SetWinterRoads { on: true }).unwrap();
    w.submit(Command::HoldRoads {
        surface: Some(Surface::Deep),
    })
    .unwrap();
    w.submit(Command::BuildRoad {
        a: ec_sim_core::PosMm::new(0, 0, 0),
        b: ec_sim_core::PosMm::new(100_000, 0, 0),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    let street = w
        .graph
        .edges
        .iter()
        .find(|e| !e.removed && e.kind == EdgeKind::Street && e.road.is_some())
        .map(|e| e.id)
        .unwrap();
    assert_eq!(w.edge_surface(street), Surface::Deep);
    assert!(
        w.graph.flooded_for(street, ec_sim::geo::Mode::Car),
        "closed to traffic as soon as it is built"
    );
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
    // Splitting it with a side road keeps both halves closed.
    w.submit(Command::BuildRoad {
        a: ec_sim_core::PosMm::new(50_000, 0, 0),
        b: ec_sim_core::PosMm::new(50_000, 60_000, 0),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    for e in w
        .graph
        .edges
        .iter()
        .filter(|e| !e.removed && e.road.is_some())
    {
        assert!(
            w.graph.flooded_for(e.id, ec_sim::geo::Mode::Car),
            "{}",
            e.label
        );
    }
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}
