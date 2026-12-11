//! Brooks, water levels and floods (SYS-13 part 2, T-09 part 2).

use ec_sim::geo::{EdgeKind, Graph, Mode, WATER_WALK, WATER_WHEELS};
use ec_sim::water::{Under, DRIVE_MM, FORD_SILL_MM, WADE_MM};
use ec_sim::world::{Command, Event, World};
use ec_sim_core::time::{at, TICKS_PER_DAY, TICKS_PER_HOUR};
use ec_sim_core::PosMm;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

#[test]
fn t09b_every_check_passes() {
    let rep = ec_sim::t09b::run();
    let failed: Vec<String> = rep
        .checks
        .iter()
        .filter(|c| !c.pass)
        .map(|c| format!("{}: {}", c.name, c.detail))
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
    assert_eq!(rep.checks.len(), 13);
}

/// Water over a way closes it only to the modes it is too deep for.
#[test]
fn routes_keep_off_ways_too_deep_for_them() {
    let mut g = Graph::default();
    let a = g.add_node(m(0, 0), "a");
    let b = g.add_node(m(100, 0), "b");
    let c = g.add_node(m(50, 50), "c");
    let direct = g.add_edge(a, b, EdgeKind::Street, "Ford Lane");
    g.add_edge(a, c, EdgeKind::Street, "Hill Road");
    g.add_edge(c, b, EdgeKind::Street, "Hill Road");
    assert_eq!(g.route(a, b, Mode::Car).unwrap().edges, [direct]);
    // Too deep to walk through, shallow enough to drive.
    g.under_water = vec![(direct, WATER_WALK)];
    assert_eq!(g.route(a, b, Mode::Car).unwrap().edges, [direct]);
    assert!(!g.route(a, b, Mode::Walk).unwrap().edges.contains(&direct));
    // Too deep for anyone; with no other way, the failure names it.
    g.under_water = vec![(direct, WATER_WALK | WATER_WHEELS)];
    assert!(!g.route(a, b, Mode::Car).unwrap().edges.contains(&direct));
    let mut lone = Graph::default();
    let x = lone.add_node(m(0, 0), "x");
    let y = lone.add_node(m(100, 0), "y");
    let only = lone.add_edge(x, y, EdgeKind::Street, "Ford Lane");
    lone.under_water = vec![(only, WATER_WHEELS)];
    match lone.route(x, y, Mode::Car) {
        Err(ec_sim::geo::RouteFail::Closed { closed_edges }) => assert_eq!(closed_edges, [only]),
        other => panic!("{other:?}"),
    }
    assert!(lone.route(x, y, Mode::Walk).is_ok());
}

/// A blank map with a street across the brook at ground level and a
/// footbridge over it.
fn crossing_world() -> World {
    let mut w = World::blank(0xEC00_0019_0002);
    for (a, b, k, raised) in [
        ((300, 0), (150, 0), EdgeKind::Street, false),
        ((150, 0), (0, 0), EdgeKind::Street, false),
        ((75, 0), (80, -10), EdgeKind::Footpath, false),
        ((80, -10), (120, -10), EdgeKind::Footpath, true),
        ((120, -10), (125, 0), EdgeKind::Footpath, false),
    ] {
        w.submit(Command::BuildRoad {
            a: m(a.0, a.1),
            b: m(b.0, b.1),
            kind: k,
            bend: None,
            raised,
        })
        .unwrap();
    }
    w.submit(ec_sim::brookside::brook_command()).unwrap();
    w
}

/// Built across at ground level, a way is a ford; raised, a bridge whose
/// lowest points are its ends on the meadow. Building over it later keeps
/// it so (the network's ways are looked at again).
#[test]
fn a_way_across_is_a_ford_or_a_bridge() {
    let mut w = crossing_world();
    let ford = w
        .water_ways
        .iter()
        .find(|x| x.under == Under::Ford)
        .expect("a ford");
    assert_eq!(ford.low_mm, FORD_SILL_MM);
    assert_eq!(w.graph.edge(ford.edge).kind, EdgeKind::Street);
    let bridge_low = w
        .water_ways
        .iter()
        .filter(|x| x.under == Under::Bridge)
        .map(|x| x.low_mm)
        .min()
        .expect("a bridge");
    assert!(bridge_low > w.water.brooks[0].bank_mm);
    // A second street over the brook downstream, built now: another ford.
    let before = w
        .water_ways
        .iter()
        .filter(|x| x.under == Under::Ford)
        .count();
    w.submit(Command::BuildRoad {
        a: m(150, 0),
        b: m(150, -60),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    w.submit(Command::BuildRoad {
        a: m(150, -60),
        b: m(50, -60),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    let after = w
        .water_ways
        .iter()
        .filter(|x| x.under == Under::Ford)
        .count();
    assert_eq!(after, before + 1);
    // Nothing is built in the brook.
    let err = w
        .submit(Command::PlaceBuilding {
            def: "ec.cottage".into(),
            front: m(101, 6),
            rot: 0,
        })
        .unwrap_err();
    assert!(err.contains("would stand in Hazel Brook"), "{err}");
}

/// Flood harm switched off opens every way at once; on again, the water
/// closes them again. The water itself is not touched.
#[test]
fn flood_harm_off_and_on() {
    let s = include_str!("fixtures/v7_s19_water.ecsave");
    let mut w = World::load_string(s).unwrap();
    assert!(!w.water.closed.is_empty());
    let brooks = w.water.brooks.clone();
    w.submit(Command::SetFloodHarm { on: false }).unwrap();
    assert!(w.water.closed.is_empty());
    assert!(w.graph.under_water.is_empty());
    assert_eq!(w.water.brooks, brooks);
    assert!(w
        .water_lines()
        .iter()
        .any(|l| l.contains("Flood harm is off")));
    w.submit(Command::SetFloodHarm { on: true }).unwrap();
    assert_eq!(w.graph.under_water, w.water.closed);
    assert!(!w.water.closed.is_empty());
    // Every closure that ended says when.
    assert!(w
        .water
        .closures
        .iter()
        .filter(|c| c.to.is_some())
        .all(|c| c.to.unwrap() >= c.from));
    let v = w.check_invariants();
    assert!(v.is_empty(), "{v:?}");
}

/// The Section 19 fixture: a blank map with a street over Hazel Brook at a
/// ford and a footbridge, the weather on from midnight, heavy rain held to
/// 06:00 and saved at 08:10 with the ford closed to everyone. It loads,
/// saves the same, puts the closures back on the network, and runs on the
/// same however it is split.
#[test]
fn a_save_with_water_loads_and_runs_on() {
    let s = include_str!("fixtures/v7_s19_water.ecsave");
    let w = World::load_string(s).unwrap();
    assert_eq!(w.save_string(), s);
    assert_eq!(w.water.brooks.len(), 1);
    assert!(w.water.harm);
    assert_eq!(w.graph.under_water, w.water.closed);
    let (e, bits) = w.water.closed[0];
    assert_eq!(bits, WATER_WALK | WATER_WHEELS);
    assert!(w.water_over(e) >= DRIVE_MM);
    assert!(!w.water_ways.is_empty());
    let mut a = w.clone();
    a.run_until(w.tick + 3 * TICKS_PER_DAY);
    let mut b = w.clone();
    while b.tick < w.tick + 3 * TICKS_PER_DAY {
        let to = (b.tick + 4_321).min(w.tick + 3 * TICKS_PER_DAY);
        b.run_until(to);
        b = World::load_string(&b.save_string()).unwrap();
    }
    assert_eq!(a.state_hash(), b.state_hash());
    let v = a.check_invariants();
    assert!(v.is_empty(), "{v:?}");
}

/// A save from before the brooks (Section 18's) has none: no water chunk,
/// no water steps, nothing closed.
#[test]
fn a_save_without_water_runs_on_without_it() {
    let s = include_str!("fixtures/v6_s18_weather.ecsave");
    let mut w = World::load_string(s).unwrap();
    w.run_until(w.tick + 6 * TICKS_PER_HOUR);
    assert_eq!(w.water, Default::default());
    assert!(w.water_ways.is_empty());
    assert!(!w.save_string().lines().any(|l| l.starts_with("water ")));
    assert!(!w
        .events
        .values()
        .any(|e| matches!(e, Event::WaterStep { .. })));
    assert!(w.water_lines().is_empty());
    let v = w.check_invariants();
    assert!(v.is_empty(), "{v:?}");
}

/// With the weather off, a brook still runs down to its springs: nothing
/// stays flooded.
#[test]
fn with_no_rain_the_brook_runs_down() {
    let s = include_str!("fixtures/v7_s19_water.ecsave");
    let mut w = World::load_string(s).unwrap();
    w.submit(Command::SetWeather { on: false }).unwrap();
    let start = w.water.brooks[0].depth_mm;
    let mut last = start;
    for d in 1..=12 {
        w.run_until(w.tick + TICKS_PER_DAY);
        let now = w.water.brooks[0].depth_mm;
        assert!(now <= last, "day {d}: {now} after {last}");
        last = now;
    }
    assert!(last < FORD_SILL_MM + WADE_MM, "{last}");
    assert!(w.water.closed.is_empty());
    assert!(w.water.brooks[0].flow_lps > 0, "the springs still run");
    let v = w.check_invariants();
    assert!(v.is_empty(), "{v:?}");
    // And it adds up.
    let b = &w.water.brooks[0];
    assert_eq!(b.start_ml + b.in_ml - b.out_ml, b.held_ml());
}

/// Commands that make no sense are refused and change nothing.
#[test]
fn bad_brooks_are_refused() {
    let mut w = World::blank(1);
    let base = w.save_string();
    for (points, width, why) in [
        (vec![m(0, 0)], 2_000, "two different points"),
        (vec![m(0, 0), m(0, 0)], 2_000, "two different points"),
        (vec![m(0, 0), m(0, 100)], 100, "wide"),
    ] {
        let err = w
            .submit(Command::AddBrook {
                name: "Bad Brook".into(),
                points,
                width_mm: width,
                bank_mm: 500,
                meadow_mm: 10_000,
                catchment_ha: 100,
                fall_mm_per_km: 2_000,
            })
            .unwrap_err();
        assert!(err.contains(why), "{err}");
    }
    // (Refused commands are journaled; nothing else changed.)
    assert_eq!(w.water, Default::default());
    assert_ne!(w.save_string(), base);
    let _ = at(1, 0, 0);
}

/// Who can reach where agrees with the routes: a way the water has closed
/// to cars cuts the street for them, while on foot the footbridge is still
/// open (Codex review on PR #20).
#[test]
fn flood_closures_cut_connectivity_too() {
    use ec_sim_core::ids::NodeId;
    let s = include_str!("fixtures/v7_s19_water.ecsave");
    let w = World::load_string(s).unwrap();
    let node = |x: i64| {
        NodeId(
            w.graph
                .nodes
                .iter()
                .position(|n| n.pos.x == x * 1000 && n.pos.y == 0)
                .unwrap() as u32,
        )
    };
    let (east, west) = (node(300), node(0));
    let mut g = w.graph.clone();
    assert!(g.route(east, west, Mode::Car).is_err());
    assert!(!w.graph.reachable_from(east, Mode::Car)[west.index()]);
    let comp = w.graph.components(Mode::Car);
    assert_ne!(comp[east.index()], comp[west.index()]);
    assert!(g.route(east, west, Mode::Walk).is_ok());
    assert!(w.graph.reachable_from(east, Mode::Walk)[west.index()]);
    let comp = w.graph.components(Mode::Walk);
    assert_eq!(comp[east.index()], comp[west.index()]);
}

/// How far along their route someone on foot or at the wheel is now, mm.
fn along(w: &World, r: &ec_sim::model::Resident) -> Option<(i64, Mode, ec_sim_core::Route)> {
    use ec_sim::model::ResState;
    match &r.state {
        ResState::Walking(t) => Some((
            w.walk_mm_at(r.id, w.tick)
                .unwrap_or((w.tick - t.depart) as i64 * ec_sim::folk::WALK_MM_PER_TICK),
            Mode::Walk,
            t.route.clone(),
        )),
        ResState::Driving(t) => {
            let car = w.transport.driven_by(r.id)?;
            let m = w
                .traffic
                .mover(ec_sim_logistics::traffic::MoverId::Car(car))?;
            Some((m.mm_at(w.tick), Mode::Car, t.route.clone()))
        }
        _ => None,
    }
}

/// The ways after the piece of road someone is on now.
fn ahead(w: &World, done: i64, route: &ec_sim_core::Route) -> Vec<ec_sim_core::ids::EdgeId> {
    let mut cum = 0;
    let mut i = 0;
    while i + 1 < route.edges.len() && cum + w.graph.edge(route.edges[i]).length_mm <= done {
        cum += w.graph.edge(route.edges[i]).length_mm;
        i += 1;
    }
    route.edges[i + 1..].to_vec()
}

/// Brookside on the first day of winter after six hours of heavy rain from
/// midnight, with flood harm off (people still use the ford), and Bridge
/// Lane's bridge shut for works from `works_at` for a day, if given.
fn wet_brookside(works_at: Option<(u64, u64)>) -> (ec_sim::brookside::Brookside, World) {
    use ec_sim::weather::Sky;
    let b = ec_sim::brookside::village();
    let mut w = b.w.clone();
    w.run_until(at(b.day, 0, 0));
    w.submit(Command::SetWeather { on: true }).unwrap();
    let day = ec_sim::t09b::WINTER_DAY;
    w.run_until(at(day, 0, 0));
    w.submit(Command::SetFloodHarm { on: false }).unwrap();
    w.submit(Command::HoldWeather {
        sky: Some(Sky::HeavyRain),
    })
    .unwrap();
    w.run_until(at(day, 6, 0));
    w.submit(Command::HoldWeather { sky: None }).unwrap();
    if let Some((h, m)) = works_at {
        w.run_until(at(day, h, m));
        w.submit(Command::ScheduleWorks {
            edge: b.bridge,
            minutes: 24 * 60,
            label: "Bridge repairs".into(),
        })
        .unwrap();
    }
    (b, w)
}

/// Step a minute at a time until someone (on foot, or driving if `drive`)
/// has the ford ahead of the piece of road they are on.
fn until_on_way_to_ford(
    w: &mut World,
    ford: ec_sim_core::ids::EdgeId,
    drive: bool,
) -> Vec<ec_sim_core::ids::ResidentId> {
    let end = w.tick + 12 * TICKS_PER_HOUR;
    while w.tick < end {
        w.run_until(w.tick + 60);
        let caught: Vec<_> = w
            .residents
            .iter()
            .filter(|r| {
                along(w, r).is_some_and(|(done, mode, route)| {
                    (mode == Mode::Car) == drive && ahead(w, done, &route).contains(&ford)
                })
            })
            .map(|r| r.id)
            .collect();
        if !caught.is_empty() {
            return caught;
        }
    }
    panic!("nobody was on their way to the ford");
}

/// Nobody has a way closed to them ahead of the piece of road they are on.
fn nobody_heads_into_the_water(w: &World) {
    for r in &w.residents {
        if let Some((done, mode, route)) = along(w, r) {
            for e in ahead(w, done, &route) {
                assert!(
                    !w.graph.flooded_for(e, mode),
                    "{} would go on over {} ({:?})",
                    r.name,
                    w.graph.edge(e).label,
                    mode
                );
            }
        }
    }
}

/// The water closing a way ahead of someone already on their way: they take
/// another way (Codex review on PR #20).
#[test]
fn people_on_their_way_go_round() {
    let (b, mut w) = wet_brookside(None);
    let caught = until_on_way_to_ford(&mut w, b.ford, false);
    w.submit(Command::SetFloodHarm { on: true }).unwrap();
    assert!(w.water.closed.iter().any(|c| c.0 == b.ford));
    nobody_heads_into_the_water(&w);
    for rid in &caught {
        let r = w.resident(*rid);
        assert!(
            r.last_note.starts_with("took another way: Road 3 is under"),
            "{}: {}",
            r.name,
            r.last_note
        );
    }
    w.run_until(w.tick + 3 * TICKS_PER_HOUR);
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

/// With no other way, a driver on the way out turns back home, then tries
/// again and is told why; one coming home turns back to the towns and waits
/// there for the road home. Nobody goes on over the water.
#[test]
fn drivers_with_no_other_way_turn_back() {
    use ec_sim::model::{Purpose, ResState};
    // Setting off for the towns in the morning.
    let (b, mut w) = wet_brookside(Some((6, 0)));
    let caught = until_on_way_to_ford(&mut w, b.ford, true);
    w.submit(Command::SetFloodHarm { on: true }).unwrap();
    nobody_heads_into_the_water(&w);
    let rid = caught[0];
    let home = w.resident(rid).home;
    match &w.resident(rid).state {
        ResState::Driving(t) => {
            assert_eq!(t.purpose, Purpose::TurnedBack);
            assert_eq!(t.to, home);
        }
        s => panic!("{s:?}"),
    }
    assert!(w
        .resident(rid)
        .last_note
        .starts_with("turned back: Road 3 is under"));
    w.run_until(w.tick + TICKS_PER_HOUR);
    assert_eq!(w.resident(rid).state, ResState::At(home));
    assert!(w
        .resident(rid)
        .exceptions
        .iter()
        .any(|(_, n)| n.starts_with("could not go to the towns: Road 3 is under")));
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );

    // Coming home from the towns in the afternoon.
    let (b, mut w) = wet_brookside(Some((14, 0)));
    let caught = until_on_way_to_ford(&mut w, b.ford, true);
    w.submit(Command::SetFloodHarm { on: true }).unwrap();
    nobody_heads_into_the_water(&w);
    let rid = caught[0];
    let towns = w.transport.region.unwrap();
    match &w.resident(rid).state {
        ResState::Driving(t) => {
            assert_eq!(t.purpose, Purpose::TurnedBack);
            assert_eq!(t.to, towns);
        }
        s => panic!("{s:?}"),
    }
    w.run_until(w.tick + TICKS_PER_HOUR);
    assert_eq!(w.resident(rid).state, ResState::At(towns));
    assert!(w
        .resident(rid)
        .last_note
        .starts_with("waiting in the towns: Road 3 is under"));
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}
