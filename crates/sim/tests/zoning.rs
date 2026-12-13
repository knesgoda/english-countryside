//! Section 51: zoning along a street's frontage, plots, addresses and
//! raised floors (T-02 part 2; SYS-03 zoning, SYS-04 crescent).

use ec_sim::construction::road_points;
use ec_sim::geo::{EdgeKind, Footprint};
use ec_sim::placement::EditHistory;
use ec_sim::world::{Command, World};
use ec_sim::zoning::{convex, spec, ZoneKind, EMPTY_WANTED};
use ec_sim::zoning_report::{
    crescent_world, on_crescent, village_world, zone_crescent, zone_lane, CRESCENT_A, CRESCENT_B,
    CRESCENT_NAME,
};
use ec_sim_core::ids::*;
use ec_sim_core::time::at;
use ec_sim_core::PosMm;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn zoned() -> World {
    let mut w = crescent_world();
    w.submit(zone_crescent()).expect("zoned");
    w
}

fn built() -> World {
    let mut w = zoned();
    w.submit(Command::DevelopZone { zone: 0 }).expect("built");
    w
}

fn fp(w: &World, b: BuildingId) -> Footprint {
    w.graph
        .footprints
        .iter()
        .find(|f| f.building == b)
        .cloned()
        .expect("footprint")
}

#[test]
fn plots_and_houses_on_a_curve_share_their_lines_exactly() {
    let w = built();
    let plots = &w.zoning.zones[0].plots;
    assert!(plots.len() >= 28, "{}", plots.len());
    for k in 0..plots.len() - 1 {
        let (a, b) = (&plots[k], &plots[k + 1]);
        assert_eq!((a.corners[1], a.corners[2]), (b.corners[0], b.corners[3]));
        assert_eq!((a.house[1], a.house[2]), (b.house[0], b.house[3]));
        let (fa, fb) = (
            fp(&w, a.building.expect("a")),
            fp(&w, b.building.expect("b")),
        );
        assert!(!fa.overlaps(&fb), "{} and {} overlap", a.number, b.number);
        assert_eq!(fa.corners(), a.house_quad());
    }
    // An even rhythm along the front.
    let fronts: Vec<i64> = plots
        .iter()
        .map(|p| p.corners[0].dist_mm(p.corners[1]))
        .collect();
    assert!(
        fronts.iter().max().unwrap() - fronts.iter().min().unwrap() <= 20,
        "{fronts:?}"
    );
    // Behind the outside of the curve the plots widen.
    for p in plots {
        assert!(p.corners[2].dist_mm(p.corners[3]) > p.corners[0].dist_mm(p.corners[1]));
    }
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn numbers_run_odd_on_the_left_even_on_the_right_and_carry_on() {
    let mut w = zoned();
    let z = &w.zoning.zones[0];
    assert!(z.left);
    assert_eq!(z.plots[0].number, 1);
    assert_eq!(z.plots[1].number, 3);
    // The inside of the curve: even numbers.
    let r = w
        .submit(Command::ZoneFrontage {
            a: m(CRESCENT_A.0, CRESCENT_A.1),
            b: m(CRESCENT_B.0, CRESCENT_B.1),
            left: false,
            kind: ZoneKind::Terrace,
        })
        .expect("inside");
    assert!(r.contains("(even)"), "{r}");
    assert_eq!(w.zoning.zones[1].plots[0].number, 2);
    // Drawn the other way round, the left is the other side: the inside
    // again is taken, so drawn backwards on the outside's side nothing fits.
    let again = w.submit(Command::ZoneFrontage {
        a: m(CRESCENT_B.0, CRESCENT_B.1),
        b: m(CRESCENT_A.0, CRESCENT_A.1),
        left: false,
        kind: ZoneKind::Georgian,
    });
    assert!(
        again.as_ref().is_err_and(|e| e.contains("zoned for 1 ")),
        "{again:?}"
    );
    // A second stretch on the same side carries the numbers on.
    let mut w = crescent_world();
    let mid = crescent_middle(&w);
    w.submit(Command::ZoneFrontage {
        a: m(CRESCENT_A.0, CRESCENT_A.1),
        b: mid,
        left: true,
        kind: ZoneKind::Georgian,
    })
    .expect("first half");
    let last = w.zoning.zones[0].plots.last().expect("plots").number;
    let r = w
        .submit(Command::ZoneFrontage {
            a: mid,
            b: m(CRESCENT_B.0, CRESCENT_B.1),
            left: true,
            kind: ZoneKind::Georgian,
        })
        .expect("second half");
    let first = w.zoning.zones[1].plots[0].number;
    assert_eq!(first, last + 2, "{r}");
    assert!(r.contains(&format!("numbers {first} to")), "{r}");
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

/// A point on the middle of the crescent's street.
fn crescent_middle(w: &World) -> PosMm {
    let r = w
        .roads
        .iter()
        .find(|r| !r.removed && r.bend.is_some())
        .expect("the crescent");
    let pts = road_points(r.a, r.b, r.bend, false);
    pts[pts.len() / 2]
}

#[test]
fn the_side_a_frontage_takes_is_the_side_its_first_click_is_on() {
    let w = crescent_world();
    // Beside the start, outside the curve, going along it: the left.
    assert_eq!(
        w.frontage_side(m(8, 0), m(CRESCENT_B.0, CRESCENT_B.1)),
        Some(true)
    );
    // Inside the curve: the right.
    assert_eq!(
        w.frontage_side(m(-8, 0), m(CRESCENT_B.0, CRESCENT_B.1)),
        Some(false)
    );
    // Outside the curve at the far end, going back: the right.
    assert_eq!(
        w.frontage_side(m(CRESCENT_B.0 - 8, 0), m(CRESCENT_A.0, CRESCENT_A.1)),
        Some(false)
    );
    // Nowhere near a street.
    assert_eq!(w.frontage_side(m(500, 500), m(0, 0)), None);
}

#[test]
fn a_plot_and_its_house_are_convex_with_every_side_two_metres_or_more() {
    let sq = [m(0, 0), m(10, 0), m(10, 10), m(0, 10)];
    assert!(convex(&sq));
    let mut back = sq;
    back.reverse();
    assert!(convex(&back), "either way round");
    // A dart: one corner pushed in past the others.
    assert!(!convex(&[m(0, 0), m(10, 0), m(4, 4), m(0, 10)]));
    // Three corners in a line.
    assert!(!convex(&[m(0, 0), m(5, 0), m(10, 0), m(5, 10)]));
    // A side of 1.5 m is too short; 2 m will do.
    assert!(!convex(&[
        m(0, 0),
        m(10, 0),
        m(10, 10),
        PosMm::new(8_500, 10_000, 0)
    ]));
    assert!(convex(&[m(0, 0), m(10, 0), m(10, 10), m(8, 10)]));
}

#[test]
fn a_plot_is_built_on_once() {
    let mut w = zoned();
    w.submit(Command::DevelopPlot { zone: 0, plot: 0 })
        .expect("built");
    let again = w.submit(Command::DevelopPlot { zone: 0, plot: 0 });
    assert!(
        again
            .as_ref()
            .is_err_and(|e| e.ends_with("1 Road 2 is built already")),
        "{again:?}"
    );
}

#[test]
fn homes_are_wanted_while_fewer_than_two_stand_empty() {
    let mut v = village_world();
    v.submit(Command::SetSettlement {
        enabled: true,
        max_households: 500,
    })
    .expect("welcome");
    v.submit(zone_lane(ZoneKind::Detached)).expect("zoned");
    // Nobody moves in while time stands still: each house built is one
    // more home standing empty.
    let mut seen = Vec::new();
    for plot in 0..4 {
        let empty = v.vacant_homes().len();
        seen.push(empty);
        assert_eq!(v.homes_wanted(0), empty < EMPTY_WANTED, "{empty} empty");
        v.submit(Command::DevelopPlot { zone: 0, plot })
            .expect("built");
    }
    assert!(seen.contains(&EMPTY_WANTED), "{seen:?}");
}

#[test]
fn a_frontage_drawn_backwards_zones_the_same_plots() {
    let mut a = crescent_world();
    let mut b = crescent_world();
    a.submit(zone_crescent()).expect("a");
    b.submit(Command::ZoneFrontage {
        a: m(CRESCENT_B.0, CRESCENT_B.1),
        b: m(CRESCENT_A.0, CRESCENT_A.1),
        left: false,
        kind: ZoneKind::Georgian,
    })
    .expect("b");
    assert_eq!(a.zoning, b.zoning);
}

#[test]
fn plots_are_left_out_where_something_stands_and_the_reasons_given() {
    let mut v = village_world();
    let r = v.submit(zone_lane(ZoneKind::Semi)).expect("semis");
    assert!(r.contains("left out"), "{r}");
    assert!(r.contains("Cottage 1 stands there"), "{r}");
    assert!(r.contains("Mill Lane runs through it"), "{r}");
    let cottage = BuildingId(0);
    let c = fp(
        &v,
        v.buildings
            .iter()
            .find(|b| b.name == "Cottage 1")
            .unwrap()
            .id,
    );
    let _ = cottage;
    for p in &v.zoning.zones[0].plots {
        assert!(!p.footprint().overlaps(&c));
    }
}

#[test]
fn semi_detached_pairs_share_one_wall_and_detached_houses_stand_apart() {
    let mut v = village_world();
    v.submit(zone_lane(ZoneKind::Semi)).expect("semis");
    v.submit(zone_lane(ZoneKind::Detached)).expect("detached");
    let gap = spec(ZoneKind::Semi).gap_mm;
    let semi = &v.zoning.zones[0].plots;
    let mut pairs = 0;
    for k in 0..semi.len() - 1 {
        let (a, b) = (&semi[k], &semi[k + 1]);
        if a.house[0] == b.house[1] || a.house[1] == b.house[0] {
            pairs += 1;
        }
    }
    assert!(pairs > 0);
    // Each house is in from one side of its plot (by the gap) and on the
    // other.
    for p in semi {
        let left = p.house[0].dist_mm(p.corners[0]);
        let right = p.house[1].dist_mm(p.corners[1]);
        assert!(
            (left == 0 && (right - gap).abs() <= 1) || (right == 0 && (left - gap).abs() <= 1),
            "{left} {right}"
        );
    }
    let det_gap = spec(ZoneKind::Detached).gap_mm;
    for p in &v.zoning.zones[1].plots {
        assert!((p.house[0].dist_mm(p.corners[0]) - det_gap).abs() <= 1);
        assert!((p.house[1].dist_mm(p.corners[1]) - det_gap).abs() <= 1);
    }
    // Widths vary, the same every time.
    let widths = |w: &World, z: usize| -> Vec<i64> {
        w.zoning.zones[z]
            .plots
            .iter()
            .map(|p| p.corners[0].dist_mm(p.corners[1]))
            .collect()
    };
    let d = widths(&v, 1);
    assert!(d.iter().max() > d.iter().min());
    let mut again = village_world();
    again.submit(zone_lane(ZoneKind::Semi)).expect("semis");
    again
        .submit(zone_lane(ZoneKind::Detached))
        .expect("detached");
    assert_eq!(again.zoning, v.zoning);
}

#[test]
fn a_plot_s_house_is_fitted_to_it_named_by_its_address_with_its_door_in_front() {
    let mut w = zoned();
    let n = w.buildings.len();
    let r = w
        .submit(Command::DevelopPlot { zone: 0, plot: 3 })
        .expect("built");
    assert!(r.contains("7 Road 2"), "{r}");
    let b = BuildingId(n as u32);
    let p = w.zoning.zones[0].plots[3].clone();
    assert_eq!(p.building, Some(b));
    assert_eq!(w.buildings[b.index()].name, "7 Road 2");
    assert_eq!(w.building_address(b).as_deref(), Some("7 Road 2"));
    assert_eq!(fp(&w, b).corners(), p.house_quad());
    let door = w.accesses[w.buildings[b.index()].accesses[0].index()].node;
    let at = w.graph.node(door).pos;
    let mid = PosMm::new(
        (p.house[0].x + p.house[1].x) / 2,
        (p.house[0].y + p.house[1].y) / 2,
        0,
    );
    assert!(at.dist_mm(mid) <= 1, "door {at:?} front middle {mid:?}");
    assert_eq!(w.floor_raise(b), spec(ZoneKind::Georgian).raise_mm);
    // Built twice: no.
    assert!(w.submit(Command::DevelopPlot { zone: 0, plot: 3 }).is_err());
    assert!(w
        .submit(Command::DevelopPlot { zone: 0, plot: 99 })
        .is_err());
    assert!(w.submit(Command::DevelopPlot { zone: 9, plot: 0 }).is_err());
}

#[test]
fn zoned_land_is_kept_and_unzoning_frees_it() {
    let mut w = zoned();
    let p = w.zoning.zones[0].plots[10].clone();
    let face = ec_sim::zoning::outward(&p.house_quad());
    let mid = PosMm::new(
        (p.house[0].x + p.house[1].x) / 2,
        (p.house[0].y + p.house[1].y) / 2,
        0,
    );
    let cottage = Command::PlaceBuildingAt {
        def: "ec.cottage".into(),
        front: mid,
        face_x: face.0,
        face_y: face.1,
    };
    let r = w.submit(cottage.clone());
    assert!(r.as_ref().is_err_and(|e| e.contains("zoned for")), "{r:?}");
    w.submit(Command::Unzone { zone: 0 }).expect("unzoned");
    assert!(
        w.submit(Command::Unzone { zone: 0 }).is_err(),
        "nothing left"
    );
    w.submit(cottage).expect("free now");
    assert!(w.check_invariants().is_empty());
}

#[test]
fn a_field_may_not_cover_zoned_land() {
    let mut w = zoned();
    w.submit(Command::PlaceBuilding {
        def: "ec.farmyard".into(),
        front: m(150, -8),
        rot: 2,
    })
    .expect("farmyard");
    let farm = w
        .places
        .iter()
        .rev()
        .find(|p| p.kind == ec_sim::model::PlaceKind::Farm)
        .map(|p| p.id)
        .expect("farm");
    let over = [m(-100, -110), m(-20, -110), m(-20, -30), m(-100, -30)];
    let r = w.preview_field("Crescent Field", &over, farm);
    assert!(r.as_ref().is_err_and(|e| e.contains("plot of")), "{r:?}");
    w.submit(Command::Unzone { zone: 0 }).expect("unzoned");
    let r = w.preview_field("Crescent Field", &over, farm);
    assert!(!r.as_ref().is_err_and(|e| e.contains("plot of")), "{r:?}");
}

#[test]
fn a_road_may_cross_a_free_plot_but_not_a_built_garden() {
    let mut free = zoned();
    let mut done = built();
    let p = free.zoning.zones[0].plots[5].clone();
    let garden = |i: usize| {
        PosMm::new(
            (p.house[i].x + p.corners[i].x) / 2,
            (p.house[i].y + p.corners[i].y) / 2,
            0,
        )
    };
    let path = Command::BuildRoad {
        a: garden(3),
        b: garden(2),
        kind: EdgeKind::Footpath,
        bend: None,
        raised: false,
    };
    free.submit(path.clone()).expect("across a free plot");
    let dev = free.submit(Command::DevelopPlot { zone: 0, plot: 5 });
    assert!(
        dev.as_ref().is_err_and(|e| e.contains("runs through it")),
        "{dev:?}"
    );
    let r = done.submit(path);
    assert!(r.as_ref().is_err_and(|e| e.contains("garden")), "{r:?}");
}

#[test]
fn naming_a_street_renames_its_houses_places_and_doors() {
    let mut w = built();
    let r = w
        .submit(Command::NameStreet {
            road: w.street_near(on_crescent()).expect("the crescent"),
            name: CRESCENT_NAME.into(),
        })
        .expect("named");
    assert_eq!(r, format!("Road 2 is now {CRESCENT_NAME}"));
    let b = w.zoning.zones[0].plots[0].building.expect("built");
    assert_eq!(w.buildings[b.index()].name, format!("1 {CRESCENT_NAME}"));
    assert!(w
        .places
        .iter()
        .filter(|p| p.building == b)
        .all(|p| p.name.starts_with("1 Royal Crescent")));
    assert!(w
        .accesses
        .iter()
        .filter(|a| a.building == b)
        .all(|a| a.label.starts_with("1 Royal Crescent")));
    assert!(w
        .graph
        .edges
        .iter()
        .filter(|e| e.road == Some(RoadId(1)))
        .all(|e| e.label == CRESCENT_NAME));
    // Names are unique, and have a length.
    let high = w.street_near(m(150, 0)).expect("the high street");
    for (road, name, why) in [
        (high, "royal crescent", "there is already a royal crescent"),
        (high, " ", "1 to 40 letters"),
        (RoadId(99), "Far Lane", "no road"),
    ] {
        let r = w.submit(Command::NameStreet {
            road,
            name: name.into(),
        });
        assert!(r.as_ref().is_err_and(|e| e.contains(why)), "{r:?}");
    }
    // A footpath is not a street.
    let mut path = w.clone();
    path.submit(Command::BuildRoad {
        a: m(150, 60),
        b: m(150, 120),
        kind: EdgeKind::Footpath,
        bend: None,
        raised: false,
    })
    .expect("footpath");
    let fp_road = path.roads.last().expect("a road").id;
    let r = path.submit(Command::NameStreet {
        road: fp_road,
        name: "Lovers' Walk".into(),
    });
    assert!(
        r.as_ref().is_err_and(|e| e.contains("is not a street")),
        "{r:?}"
    );
    // A street that is gone keeps its old name.
    let crescent = w.zoning.zones[0].road;
    let mut gone = w.clone();
    gone.submit(Command::RemoveRoad { road: crescent })
        .expect("removed");
    let r = gone.submit(Command::NameStreet {
        road: crescent,
        name: "Mill Row".into(),
    });
    assert!(r.as_ref().is_err_and(|e| e.contains("is gone")), "{r:?}");
    assert!(w.check_invariants().is_empty());
}

#[test]
fn a_raised_floor_keeps_water_out_and_is_set_before_anyone_moves_in() {
    use ec_sim::t09e::*;
    let mut l = lane_world();
    l.w.submit(Command::PlaceBuilding {
        def: "ec.cottage".into(),
        front: m(LANE_X - 5, 20),
        rot: 1,
    })
    .expect("cottage");
    let b = BuildingId(l.w.buildings.len() as u32 - 1);
    assert!(l.w.at_flood_risk(b));
    for bad in [-50, 1_550, 33] {
        assert!(l
            .w
            .submit(Command::SetFloorRaise {
                building: b,
                mm: bad
            })
            .is_err());
    }
    let r =
        l.w.submit(Command::SetFloorRaise {
            building: b,
            mm: 1_200,
        })
        .expect("raised");
    assert!(r.contains("7 steps"), "{r}");
    assert!(!l.w.at_flood_risk(b));
    assert_eq!(l.w.floor_raise(b), 1_200);
    // Through the storm the water comes over the floor at ground level,
    // and not over the raised one.
    let worst = |mut x: World, b: BuildingId| -> i64 {
        let place = x.ground_places(b)[0];
        x.submit(Command::HoldWeather {
            sky: Some(ec_sim::weather::Sky::HeavyRain),
        })
        .expect("storm");
        let stop = at(STORM_DAY, 0, 0) + STORM_HOURS * ec_sim_core::time::TICKS_PER_HOUR;
        let mut most = i64::MIN;
        let mut held = true;
        while x.tick < at(STORM_DAY + 2, 12, 0) {
            let t = x.tick + ec_sim_core::time::TICKS_PER_HOUR;
            x.run_until(t);
            if held && x.tick >= stop {
                x.submit(Command::HoldWeather { sky: None }).expect("go");
                held = false;
            }
            most = most.max(x.water_over_floor(place));
        }
        most
    };
    let mut low = l.w.clone();
    low.submit(Command::SetFloorRaise { building: b, mm: 0 })
        .expect("ground level");
    assert!(worst(low, b) > 0);
    assert!(worst(l.w.clone(), b) <= 0);
    // Back to the ground: no record kept.
    let mut g = l.w.clone();
    g.submit(Command::SetFloorRaise { building: b, mm: 0 })
        .expect("lowered");
    assert!(g.zoning.raised.is_empty());
    // A lived-in home: no.
    let home = l.buildings[0];
    let r = l.w.submit(Command::SetFloorRaise {
        building: home,
        mm: 600,
    });
    assert!(r.as_ref().is_err_and(|e| e.contains("in use")), "{r:?}");
}

#[test]
fn left_to_itself_a_zone_builds_only_while_homes_are_wanted() {
    let mut v = village_world();
    v.submit(zone_lane(ZoneKind::Detached)).expect("zoned");
    let built = |w: &World| {
        w.zoning.zones[0]
            .plots
            .iter()
            .filter(|p| p.building.is_some())
            .count()
    };
    // No newcomers: nothing built.
    let mut quiet = v.clone();
    quiet
        .submit(Command::SetSettlement {
            enabled: false,
            max_households: 0,
        })
        .expect("no newcomers");
    quiet.run_until(at(4, 0, 0));
    assert_eq!(built(&quiet), 0);
    // Newcomers welcome: a plot a morning while fewer than two homes stand
    // empty.
    v.submit(Command::SetSettlement {
        enabled: true,
        max_households: 500,
    })
    .expect("welcome");
    for d in 1..6 {
        v.run_until(at(d, 6, 59));
        let (empty, b0) = (v.vacant_homes().len(), built(&v));
        v.run_until(at(d, 7, 1));
        let new = built(&v) - b0;
        assert!(new <= 1);
        if empty >= EMPTY_WANTED {
            assert_eq!(new, 0, "day {d}");
        }
    }
    assert!(built(&v) >= 3, "{}", built(&v));
    // Left to the player: none more.
    v.submit(Command::SetZoneAuto { zone: 0, on: false })
        .expect("off");
    let n = built(&v);
    v.run_until(at(8, 0, 0));
    assert_eq!(built(&v), n);
    assert!(
        v.check_invariants().is_empty(),
        "{:?}",
        v.check_invariants()
    );
}

#[test]
fn zoning_survives_a_save_and_a_bad_record_is_refused() {
    let w = built();
    let l = World::load_string(&w.save_string()).expect("loads");
    assert_eq!(l.zoning, w.zoning);
    assert_eq!(l.graph.footprints, w.graph.footprints);
    assert_eq!(l.state_hash(), w.state_hash());
    // A plot with three corners.
    let mut t = w.clone();
    t.zoning.zones[0].plots[0].corners.pop();
    let Err(e) = World::load_string(&t.save_string()) else {
        panic!("a plot with three corners loaded");
    };
    assert!(e.0.contains("plot 1"), "{e:?}");
    // A world never zoned saves no zoning.
    let plain = crescent_world();
    assert!(!plain.save_string().contains("zoning"));
}

#[test]
fn invariants_catch_a_house_off_its_plot_and_numbers_used_twice() {
    let w = built();
    let mut t = w.clone();
    t.zoning.zones[0].plots[2].house[0].x += 500;
    assert!(t
        .check_invariants()
        .iter()
        .any(|v| v.contains("5 Road 2's house is not where its plot says")));
    let mut t = w.clone();
    t.zoning.zones[0].plots[2].number = 1;
    assert!(t
        .check_invariants()
        .iter()
        .any(|v| v.contains("two plots are 1 Road 2")));
    let mut t = w.clone();
    t.zoning.zones[0].plots[2].number = 6;
    assert!(t
        .check_invariants()
        .iter()
        .any(|v| v.contains("wrong side")));
}

#[test]
fn undo_and_redo_take_back_zoning_exactly() {
    let mut w = crescent_world();
    let mut h = EditHistory::new();
    let h0 = w.state_hash();
    h.submit(&mut w, zone_crescent()).expect("zone");
    let h1 = w.state_hash();
    h.submit(&mut w, Command::DevelopZone { zone: 0 })
        .expect("build");
    h.undo(&mut w).expect("undo build");
    assert_eq!(w.state_hash(), h1);
    h.undo(&mut w).expect("undo zone");
    assert_eq!(w.state_hash(), h0);
    h.redo(&mut w).expect("redo");
    assert_eq!(w.state_hash(), h1);
}

#[test]
fn a_zone_s_houses_carry_their_era() {
    use ec_sim::eras::{available_in, command_definition, EraMode};
    assert_eq!(
        command_definition(&zone_crescent()).as_deref(),
        Some("ec.georgian_house")
    );
    let e = available_in("ec.georgian_house", 1700, EraMode::Historical);
    assert!(e.as_ref().is_err_and(|e| e.contains("1714")), "{e:?}");
    assert!(available_in("ec.semi_house", 1800, EraMode::Historical).is_err());
    assert!(available_in("ec.semi_house", 1900, EraMode::Historical).is_ok());
}

fn street(w: &mut World, a: (i64, i64), b: (i64, i64)) {
    w.submit(Command::BuildRoad {
        a: m(a.0, a.1),
        b: m(b.0, b.1),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .expect("street");
}

/// Terraced houses built along a street from `a` to `b`, on its left.
fn terrace(w: &mut World, a: (i64, i64), b: (i64, i64)) {
    street(w, a, b);
    w.submit(Command::ZoneFrontage {
        a: m(a.0, a.1),
        b: m(b.0, b.1),
        left: true,
        kind: ZoneKind::Terrace,
    })
    .expect("zoned");
    w.submit(Command::DevelopZone { zone: 0 }).expect("built");
}

#[test]
fn the_railway_may_not_cut_through_built_gardens() {
    let (mut w, _) = ec_sim::villages_report::brookside_managed();
    // Gardens running back across the line the railway would take west
    // from its end (y -230).
    terrace(&mut w, (0, -210), (-120, -210));
    let before = w.state_hash();
    let r = w.submit(Command::BuildRailway {
        to: m(-500, -230),
        bend: None,
        raised: false,
    });
    assert!(
        r.as_ref().is_err_and(|e| e.contains("Road 13's garden")),
        "{r:?}"
    );
    // Refused, it changed nothing but the journal.
    assert_eq!(w.rail.sections.len(), 0);
    let _ = before;
}

#[test]
fn a_flood_wall_may_not_cut_through_built_gardens() {
    let mut w = ec_sim::brookside::village().w;
    // Gardens running back towards the brook (x 100).
    terrace(&mut w, (140, 200), (140, 300));
    let wall = |x: i64| Command::BuildFloodDefence {
        kind: ec_sim::defences::DefenceKind::Wall,
        points: vec![m(x, 210), m(x, 290)],
        crest_mm: 1_000,
    };
    let r = w.submit(wall(118));
    assert!(
        r.as_ref().is_err_and(|e| e.contains("Road 13's garden")),
        "{r:?}"
    );
    // Along the bottom of the gardens it may stand.
    let ok = w.submit(wall(110));
    assert!(ok.is_ok(), "{ok:?}");
}

#[test]
fn a_zone_whose_street_is_gone_builds_no_more() {
    let mut v = village_world();
    v.submit(Command::SetSettlement {
        enabled: true,
        max_households: 500,
    })
    .expect("welcome");
    v.submit(zone_lane(ZoneKind::Detached)).expect("zoned");
    let lane = v.zoning.zones[0].road;
    // A cross street within a door's reach of some plots' fronts.
    v.submit(Command::BuildRoad {
        a: m(150, 60),
        b: m(190, 60),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .expect("cross street");
    v.submit(Command::RemoveRoad { road: lane })
        .expect("lane removed");
    assert!(!v.homes_wanted(0));
    let r = v.submit(Command::DevelopPlot { zone: 0, plot: 2 });
    assert!(r.as_ref().is_err_and(|e| e.contains("is gone")), "{r:?}");
    v.run_until(at(3, 0, 0));
    assert!(v.zoning.zones[0].plots.iter().all(|p| p.building.is_none()));
    // Nothing is left for the mornings to do.
    assert!(!v.zoning.ticking);
}
