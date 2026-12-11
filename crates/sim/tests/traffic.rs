//! Cars and buses at junction controls (SYS-10 part 2b, T-30 G2): every
//! vehicle stops at the stop line of each junction on its way and goes only
//! when the rules let it. Side roads give way to the main road, a Stop sign
//! means a full stop, vehicles queue in order and follow one another through,
//! no two vehicles on crossing paths are ever inside a junction together,
//! and a queue survives a save and a change to the roads.

use ec_sim::geo::{EdgeKind, Sign, Turn};
use ec_sim::lights;
use ec_sim::model::*;
use ec_sim::settlement::MemberSpec;
use ec_sim::t05;
use ec_sim::traffic::*;
use ec_sim::*;
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_tick, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};

const MIN: Tick = TICKS_PER_MINUTE;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn healthy(w: &World) {
    let v = w.check_invariants();
    assert!(v.is_empty(), "{}: {v:?}", fmt_tick(w.tick));
}

/// Run a second at a time to `t`, with the vehicle and junction checks
/// holding every second.
fn run_checked(w: &mut World, t: Tick) {
    while w.tick < t {
        let next = w.tick + 1;
        w.run_until(next);
        let v = w.vehicle_violations();
        assert!(v.is_empty(), "{}: {v:?}", fmt_tick(w.tick));
    }
}

/// Run a second at a time until `pred` holds, up to `limit`.
fn run_until_that(w: &mut World, limit: Tick, pred: impl Fn(&World) -> bool) {
    while !pred(w) {
        assert!(w.tick < limit, "not by {}", fmt_tick(limit));
        let t = w.tick + 1;
        w.run_until(t);
        let v = w.vehicle_violations();
        assert!(v.is_empty(), "{}: {v:?}", fmt_tick(w.tick));
    }
}

fn savings(w: &mut World, h: HouseholdId, p: i64) {
    w.households[h.index()].cash_p += p;
    w.ledger.push(LedgerEntry {
        tick: w.tick,
        ledger: Ledger::Money,
        from: Account::External,
        to: Account::Household(h),
        amount: p,
        reason: "savings brought from the region".into(),
        reference: None,
    });
}

fn building(w: &mut World, front: PosMm, rot: u32) -> PlaceId {
    w.submit(Command::PlaceBuilding {
        def: "ec.cottage".into(),
        front,
        rot,
    })
    .unwrap();
    let b = BuildingId(w.buildings.len() as u32 - 1);
    w.places.iter().find(|p| p.building == b).unwrap().id
}

/// A newcomer with savings and no work, so they take a post in the towns
/// and buy a car.
fn driver(w: &mut World, home: PlaceId, surname: &str, given: &str) -> ResidentId {
    let first = w.residents.len() as u32;
    w.submit(Command::InviteHousehold {
        home,
        surname: surname.into(),
        members: vec![MemberSpec {
            given: given.into(),
            age: 35,
            job: None,
            sociable: Some(0),
        }],
        kin: None,
    })
    .unwrap();
    let rid = ResidentId(first);
    let h = w.resident(rid).household;
    savings(w, h, 400_000);
    rid
}

/// T-05's village with every village post filled, a lane south off Main
/// Street at x = -100 ("Brook Lane", a T-junction where it meets Main
/// Street), and drivers: one on Main Street west of the junction, three on
/// Brook Lane. It is 04:00 on day 2: they all have cars and posts in the
/// towns and are at home.
struct Tee {
    w: World,
    /// The T-junction.
    j: JunctionId,
    /// On Main Street, west of the junction.
    main: ResidentId,
    /// On Brook Lane, nearest the junction first.
    side: Vec<ResidentId>,
    region: PlaceId,
}

fn tee(seed: u64) -> Tee {
    let (mut w, _) = t05::build(seed);
    w.run_until(at(1, 3, 0));
    let shaw = building(&mut w, m(-45, 6), 0);
    w.submit(Command::InviteHousehold {
        home: shaw,
        surname: "Shaw".into(),
        members: vec![MemberSpec {
            given: "Jo".into(),
            age: 34,
            job: Some("Teacher".into()),
            sociable: Some(0),
        }],
        kin: None,
    })
    .unwrap();
    w.submit(Command::BuildRoad {
        a: m(-100, 0),
        b: m(-100, -150),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .expect("Brook Lane");
    // Empty cottages across the lane: the towns offer a post for every four
    // homes in the village.
    for y in [-50, -80, -110] {
        building(&mut w, m(-94, y), 3);
    }
    let main_home = building(&mut w, m(-125, 6), 0);
    let main = driver(&mut w, main_home, "Lane", "Mark");
    let mut side = Vec::new();
    for (i, (y, name)) in [(-50, "Ann"), (-80, "Bea"), (-110, "Cal")]
        .into_iter()
        .enumerate()
    {
        let home = building(&mut w, m(-106, y), 1);
        side.push(driver(&mut w, home, &format!("Reed{i}"), name));
    }
    w.run_until(at(2, 4, 0));
    healthy(&w);
    let node = w
        .graph
        .nodes
        .iter()
        .find(|n| n.pos == m(-100, 0))
        .expect("a node where Brook Lane meets Main Street")
        .id;
    let j = w.junctions.junction_at(node).expect("a T-junction").id;
    let region = w.transport.region.expect("the towns");
    for r in std::iter::once(&main).chain(&side) {
        assert!(w.commuter_car(*r).is_some(), "{}", w.resident(*r).last_note);
        assert!(matches!(w.resident(*r).state, ResState::At(_)));
    }
    Tee {
        w,
        j,
        main,
        side,
        region,
    }
}

fn car_of(w: &World, r: ResidentId) -> MoverId {
    MoverId::Car(w.commuter_car(r).expect("a car"))
}

fn approach_of(w: &World, r: ResidentId, j: JunctionId) -> ApproachId {
    let m = w.traffic.mover(car_of(w, r)).expect("on the road");
    m.controls
        .iter()
        .find(|c| c.junction == j)
        .expect("the junction is on the way")
        .approach
}

/// When `r`'s car, on its way, reaches its stop line at `j`.
fn line_tick(w: &World, r: ResidentId, j: JunctionId) -> Tick {
    let mv = w.traffic.mover(car_of(w, r)).expect("on the road");
    let c = mv.controls.iter().find(|c| c.junction == j).unwrap();
    mv.time_to(c.stop_mm)
}

/// Ticks from setting off for the towns until reaching the stop line at
/// `j`, worked out on a copy of the world.
fn to_line(w: &World, r: ResidentId, j: JunctionId, region: PlaceId) -> Tick {
    let mut c = w.clone();
    c.drive_now(r, region).unwrap();
    let mv = c.traffic.mover(car_of(&c, r)).unwrap();
    let ctl = mv.controls.iter().find(|x| x.junction == j).unwrap();
    mv.time_to(ctl.stop_mm) - c.tick
}

/// When `r` arrives in the towns if they set off now with nobody else about.
fn alone_arrival(w: &World, r: ResidentId, region: PlaceId) -> Tick {
    let mut c = w.clone();
    c.drive_now(r, region).unwrap();
    let limit = c.tick + 30 * MIN;
    run_until_that(&mut c, limit, |c| {
        c.resident(r).state == ResState::At(region)
    });
    c.tick
}

/// Brook Lane's approach to the T-junction (the one without priority).
fn lane_approach(w: &World, j: JunctionId) -> ApproachId {
    let jn = &w.junctions.junctions[j.index()];
    let side: Vec<ApproachId> = jn
        .approaches
        .iter()
        .copied()
        .filter(|a| !w.junctions.approach(*a).priority)
        .collect();
    assert_eq!(side.len(), 1, "one side road");
    side[0]
}

/// Set the drivers off so that each reaches its stop line at `j` at
/// `line + offset` (offsets in ticks, all >= 0), the latest starter last.
/// Returns the tick each one set off.
fn converge(
    w: &mut World,
    j: JunctionId,
    region: PlaceId,
    who: &[(ResidentId, Tick)],
) -> Vec<Tick> {
    let lead: Vec<Tick> = who.iter().map(|(r, _)| to_line(w, *r, j, region)).collect();
    let line = w.tick
        + who
            .iter()
            .zip(&lead)
            .map(|((_, o), l)| l.saturating_sub(*o))
            .max()
            .unwrap();
    let mut starts: Vec<(Tick, usize)> = who
        .iter()
        .zip(&lead)
        .enumerate()
        .map(|(i, ((_, o), l))| (line + o - l, i))
        .collect();
    starts.sort();
    for (t, i) in &starts {
        run_checked(w, *t);
        w.drive_now(who[*i].0, region).unwrap();
    }
    let mut out = vec![0; who.len()];
    for (t, i) in starts {
        out[i] = t;
    }
    out
}

/// How long each would take to the towns with the roads to themselves.
fn alone_times(w: &World, who: &[ResidentId], region: PlaceId) -> Vec<Tick> {
    who.iter()
        .map(|r| alone_arrival(w, *r, region) - w.tick)
        .collect()
}

fn run_home_free(w: &mut World, who: &[ResidentId], region: PlaceId) -> Vec<Tick> {
    let mut arrived = vec![None; who.len()];
    let limit = w.tick + 30 * MIN;
    while arrived.iter().any(Option::is_none) {
        assert!(
            w.tick < limit,
            "not all in the towns by {}",
            fmt_tick(limit)
        );
        let t = w.tick + 1;
        run_checked(w, t);
        for (i, r) in who.iter().enumerate() {
            if arrived[i].is_none() && w.resident(*r).state == ResState::At(region) {
                arrived[i] = Some(w.tick);
            }
        }
    }
    arrived.into_iter().map(Option::unwrap).collect()
}

#[test]
fn the_lane_meets_main_street_at_a_give_way_junction() {
    let Tee {
        mut w,
        j,
        main,
        side,
        region,
    } = tee(41);
    w.drive_now(main, region).unwrap();
    w.drive_now(side[0], region).unwrap();
    let am = approach_of(&w, main, j);
    let ab = approach_of(&w, side[0], j);
    assert!(w.junctions.approach(am).priority);
    assert_eq!(w.junctions.approach(am).sign, Sign::None);
    assert_eq!(ab, lane_approach(&w, j));
    assert_eq!(w.junctions.approach(ab).sign, Sign::GiveWay);
    let lines = w.junction_traffic_lines(j);
    assert!(lines.iter().any(|l| l.contains("Give Way")), "{lines:?}");
}

#[test]
fn a_car_from_the_lane_gives_way_to_a_car_on_main_street() {
    let Tee {
        mut w,
        j,
        main,
        side,
        region,
    } = tee(41);
    let ann = side[0];
    let s0 = w.traffic.stats(lane_approach(&w, j));
    let alone = alone_times(&w, &[main, ann], region);
    // Both reach the junction at the same second.
    let set_off = converge(&mut w, j, region, &[(main, 0), (ann, 0)]);
    let t_line = line_tick(&w, ann, j);
    run_checked(&mut w, t_line + 1);
    // Mark has gone on; Ann waits at the line, saying why.
    let mv = w.traffic.mover(car_of(&w, ann)).unwrap();
    assert!(mv.queued, "Ann waits at the Give Way line");
    assert!(
        mv.why.contains("giving way to traffic on") || mv.why.contains("to clear the junction"),
        "{}",
        mv.why
    );
    assert_eq!(w.traffic.mover(car_of(&w, main)).unwrap().waited, 0);
    let got = run_home_free(&mut w, &[main, ann], region);
    // Main Street traffic is not held up at all; Ann loses the time Mark
    // takes to clear the junction.
    assert_eq!(got[0], set_off[0] + alone[0], "Mark is not held up");
    assert_eq!(
        got[1],
        set_off[1] + alone[1] + cross_ticks(Turn::Straight),
        "Ann waits for Mark to clear the junction"
    );
    let s = w.traffic.stats(lane_approach(&w, j));
    assert_eq!(
        (s.through - s0.through, s.waited - s0.waited),
        (1, cross_ticks(Turn::Straight))
    );
    healthy(&w);
}

#[test]
fn a_stop_sign_means_a_full_stop_with_the_road_clear() {
    let Tee {
        mut w,
        j,
        side,
        region,
        ..
    } = tee(41);
    let ann = side[0];
    let give_way = alone_times(&w, &[ann], region)[0];
    let a = lane_approach(&w, j);
    let s0 = w.traffic.stats(a);
    w.submit(Command::SetApproachSign {
        approach: a,
        sign: Sign::Stop,
    })
    .unwrap();
    let t0 = w.tick;
    w.drive_now(ann, region).unwrap();
    let t_line = line_tick(&w, ann, j);
    run_checked(&mut w, t_line + 1);
    let mv = w.traffic.mover(car_of(&w, ann)).unwrap();
    assert!(mv.queued);
    assert_eq!(mv.why, "stopped at the Stop line");
    let got = run_home_free(&mut w, &[ann], region);
    assert_eq!(got[0], t0 + give_way + STOP_DWELL);
    let s = w.traffic.stats(a);
    assert_eq!(
        (s.through - s0.through, s.waited - s0.waited, s.longest),
        (1, STOP_DWELL, STOP_DWELL)
    );
}

#[test]
fn a_queue_at_a_stop_sign_goes_one_at_a_time_in_order() {
    let Tee {
        mut w,
        j,
        side,
        region,
        ..
    } = tee(41);
    let a = lane_approach(&w, j);
    let s0 = w.traffic.stats(a);
    w.submit(Command::SetApproachSign {
        approach: a,
        sign: Sign::Stop,
    })
    .unwrap();
    // Ann, Bea and Cal reach the line a second apart.
    let who: Vec<(ResidentId, Tick)> = side.iter().zip([0, 1, 2]).map(|(r, o)| (*r, o)).collect();
    converge(&mut w, j, region, &who);
    let line = line_tick(&w, side[0], j);
    run_checked(&mut w, line + 3);
    // All three wait, one behind another, in the order they came.
    let ids: Vec<MoverId> = side.iter().map(|r| car_of(&w, *r)).collect();
    assert_eq!(w.traffic.at(j).unwrap().queue(a), &ids[..]);
    let pos: Vec<PosMm> = side.iter().map(|r| w.resident_pos_at(*r, w.tick)).collect();
    for k in 0..2 {
        let d = (pos[k].y - pos[k + 1].y).abs();
        assert_eq!(d, CAR_SPACE_MM, "{pos:?}");
    }
    assert!(w
        .junction_traffic_lines(j)
        .iter()
        .any(|l| l.contains("3 waiting now")));
    // Each stops, then goes: the next moves up and stops in turn.
    let mut entered = vec![None; 3];
    while entered.iter().any(Option::is_none) {
        assert!(w.tick < line + 60);
        let t = w.tick + 1;
        run_checked(&mut w, t);
        for (k, id) in ids.iter().enumerate() {
            let m = w.traffic.mover(*id).unwrap();
            if entered[k].is_none()
                && m.controls[..m.next as usize]
                    .iter()
                    .any(|c| c.junction == j)
            {
                entered[k] = Some(w.tick - 1);
            }
        }
    }
    let entered: Vec<Tick> = entered.into_iter().map(Option::unwrap).collect();
    assert_eq!(
        entered,
        vec![
            line + STOP_DWELL,
            line + 2 * STOP_DWELL,
            line + 3 * STOP_DWELL
        ],
        "a stop each, one after another"
    );
    let s = w.traffic.stats(a);
    assert_eq!((s.through - s0.through, s.most_queued), (3, 3));
    assert_eq!(s.waited - s0.waited, 3 + 5 + 7);
    assert_eq!(s.longest, 7);
    let got = run_home_free(&mut w, &side, region);
    assert!(got[0] < got[1] && got[1] < got[2], "{got:?}");
    healthy(&w);
}

#[test]
fn main_street_is_never_held_up_by_a_queue_on_the_lane() {
    let Tee {
        mut w,
        j,
        main,
        side,
        region,
    } = tee(43);
    let alone = alone_times(&w, &[main], region)[0];
    let (am, al) = (approach_main(&w, j), lane_approach(&w, j));
    let (m0, l0) = (w.traffic.stats(am), w.traffic.stats(al));
    // The lane queue reaches the line just before Mark does.
    let mut who: Vec<(ResidentId, Tick)> =
        side.iter().zip([0, 1, 2]).map(|(r, o)| (*r, o)).collect();
    who.push((main, 1));
    let set_off = converge(&mut w, j, region, &who);
    let mut all = side.clone();
    all.push(main);
    let got = run_home_free(&mut w, &all, region);
    assert_eq!(got[3], set_off[3] + alone, "Mark goes straight through");
    assert_eq!(w.traffic.stats(am).waited, m0.waited);
    // The lane waits for him, then empties in order.
    let s = w.traffic.stats(al);
    assert_eq!(s.through - l0.through, 3);
    assert!(s.waited > l0.waited);
    assert!(got[0] < got[1] && got[1] < got[2], "{got:?}");
    healthy(&w);
}

/// The Main Street approach from the west.
fn approach_main(w: &World, j: JunctionId) -> ApproachId {
    let jn = &w.junctions.junctions[j.index()];
    *jn.approaches
        .iter()
        .find(|a| w.junctions.approach(**a).dir.0 < -900)
        .unwrap()
}

#[test]
fn a_queue_saved_and_loaded_goes_on_the_same() {
    let Tee {
        mut w,
        j,
        main,
        side,
        region,
    } = tee(47);
    let a = lane_approach(&w, j);
    w.submit(Command::SetApproachSign {
        approach: a,
        sign: Sign::Stop,
    })
    .unwrap();
    let mut who: Vec<(ResidentId, Tick)> =
        side.iter().zip([0, 1, 2]).map(|(r, o)| (*r, o)).collect();
    who.push((main, 4));
    converge(&mut w, j, region, &who);
    let line = line_tick(&w, side[0], j);
    run_checked(&mut w, line + 4);
    assert!(w.traffic.at(j).unwrap().queue(a).len() >= 2);
    let save = w.save_string();
    let mut back = World::load_string(&save).expect("load");
    assert_eq!(back.state_hash(), w.state_hash());
    let end = w.tick + 30 * MIN;
    run_checked(&mut w, end);
    run_checked(&mut back, end);
    assert_eq!(back.state_hash(), w.state_hash());
    for r in side.iter().chain([&main]) {
        assert_eq!(w.resident(*r).state, ResState::At(region));
    }
}

#[test]
fn a_junction_built_ahead_of_a_car_is_on_its_way() {
    let Tee {
        mut w,
        j,
        main,
        region,
        ..
    } = tee(53);
    let alone = alone_times(&w, &[main], region)[0];
    let t0 = w.tick;
    w.drive_now(main, region).unwrap();
    let before = w.traffic.mover(car_of(&w, main)).unwrap().controls.len();
    run_checked(&mut w, t0 + 5);
    // A new lane north off Main Street, ahead of Mark.
    w.submit(Command::BuildRoad {
        a: m(-60, 0),
        b: m(-60, 60),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .expect("a new lane");
    let node = w
        .graph
        .nodes
        .iter()
        .find(|n| n.pos == m(-60, 0))
        .unwrap()
        .id;
    let k = w.junctions.junction_at(node).expect("a new T-junction").id;
    let mv = w.traffic.mover(car_of(&w, main)).unwrap();
    assert_eq!(mv.controls.len(), before + 1);
    assert!(mv.controls.iter().any(|c| c.junction == k));
    assert!(mv.controls.iter().any(|c| c.junction == j));
    // On the main road it has priority: no time lost.
    let got = run_home_free(&mut w, &[main], region);
    assert_eq!(got[0], t0 + alone);
    assert_eq!(w.traffic.stats(approach_main(&w, k)).through, 1);
    healthy(&w);
}

#[test]
fn the_county_bus_stops_at_a_stop_sign_too() {
    let Tee { mut w, .. } = tee(59);
    // A stop on Main Street starts the county bus.
    w.submit(Command::PlaceBuilding {
        def: "ec.bus_stop".into(),
        front: m(-40, -4),
        rot: 2,
    })
    .unwrap();
    assert!(w.bus.enabled);
    // A Stop sign where the service lane meets Main Street, facing traffic
    // coming in from the county road.
    let node = w
        .graph
        .nodes
        .iter()
        .find(|n| n.pos == m(102, 0))
        .unwrap()
        .id;
    let k = w
        .junctions
        .junction_at(node)
        .expect("the service lane junction")
        .id;
    let a = *w.junctions.junctions[k.index()]
        .approaches
        .iter()
        .find(|a| w.junctions.approach(**a).dir.0 > 900)
        .unwrap();
    w.submit(Command::SetApproachSign {
        approach: a,
        sign: Sign::Stop,
    })
    .unwrap();
    let s0 = w.traffic.stats(a);
    let waiting_bus = |w: &World| {
        w.traffic
            .movers
            .iter()
            .find(|m| {
                matches!(m.id, MoverId::Bus(_))
                    && m.queued
                    && m.control().is_some_and(|c| c.approach == a)
            })
            .map(|m| m.id)
    };
    let limit = w.tick + 4 * 60 * MIN;
    run_until_that(&mut w, limit, |w| waiting_bus(w).is_some());
    let bus = waiting_bus(&w).unwrap();
    assert_eq!(
        w.traffic.mover(bus).unwrap().why,
        "stopped at the Stop line"
    );
    let MoverId::Bus(b) = bus else { unreachable!() };
    // Where the bus is drawn is where it waits: at the stop line.
    let route = w
        .bus
        .run_of_bus(b)
        .unwrap()
        .leg
        .as_ref()
        .unwrap()
        .route
        .clone();
    let at = w.mover_pos_at(bus, &route, w.tick).unwrap();
    assert_eq!(Some(at), w.bus_pos_at(b, w.tick));
    assert_eq!((at.x - 102_000).abs(), STOP_BACK_MM, "{at:?}");
    let t = w.tick + 10;
    run_checked(&mut w, t);
    let s = w.traffic.stats(a);
    assert_eq!(s.through - s0.through, 1);
    assert!(s.waited - s0.waited >= STOP_DWELL);
    assert!(w.traffic.mover(bus).unwrap().waited >= STOP_DWELL);
    healthy(&w);
}

fn lights_on(w: &mut World, j: JunctionId) {
    w.submit(Command::SetJunctionLights {
        junction: j,
        on: true,
    })
    .unwrap();
}

/// Only one approach at a time ever has anything but red.
fn one_at_a_time(w: &World, j: JunctionId) {
    let jn = &w.junctions.junctions[j.index()];
    let not_red = jn
        .approaches
        .iter()
        .filter(|a| w.aspect(j, **a) != Some(Aspect::Red))
        .count();
    assert_eq!(not_red, 1, "{}", fmt_tick(w.tick));
}

#[test]
fn traffic_lights_change_for_each_approach_in_turn() {
    let Tee {
        mut w,
        j,
        main,
        side,
        region,
    } = tee(61);
    let ann = side[0];
    lights_on(&mut w, j);
    // The lights settle on green for the first approach (Main Street from
    // the east, where nobody is coming).
    let t = w.tick + 60;
    run_checked(&mut w, t);
    let east = w.traffic.lights(j).unwrap().order[0];
    assert_eq!(w.aspect(j, east), Some(Aspect::Green));
    assert!(!w.traffic.lights(j).unwrap().pending, "resting on green");
    // Mark (from the west) and Ann (from the lane) reach the lights at the
    // same second.
    converge(&mut w, j, region, &[(main, 0), (ann, 0)]);
    let line = line_tick(&w, ann, j);
    run_checked(&mut w, line + 1);
    for r in [main, ann] {
        let mv = w.traffic.mover(car_of(&w, r)).unwrap();
        assert!(mv.queued);
        assert!(mv.why.starts_with("waiting at the lights"), "{}", mv.why);
    }
    // East goes to amber at once (nobody is using it), then red and amber
    // for Mark's side, which comes first in turn.
    assert_eq!(w.aspect(j, east), Some(Aspect::Amber));
    let save = w.save_string();
    let mut entered = [None; 2];
    let ids = [car_of(&w, main), car_of(&w, ann)];
    while entered.iter().any(Option::is_none) {
        assert!(w.tick < line + 120);
        let t = w.tick + 1;
        run_checked(&mut w, t);
        one_at_a_time(&w, j);
        for (k, id) in ids.iter().enumerate() {
            let m = w.traffic.mover(*id).unwrap();
            if entered[k].is_none()
                && m.controls[..m.next as usize]
                    .iter()
                    .any(|c| c.junction == j)
            {
                entered[k] = Some(w.tick - 1);
            }
        }
    }
    let mark_in = line + lights::AMBER + lights::RED_AMBER;
    assert_eq!(entered[0], Some(mark_in), "Mark goes on his green");
    assert_eq!(
        entered[1],
        Some(mark_in + lights::MIN_GREEN + lights::AMBER + lights::RED_AMBER),
        "Ann waits for Mark's green to end, then has hers"
    );
    let got = run_home_free(&mut w, &[main, ann], region);
    // Saved with the lights on amber, loaded: the same from there on.
    let mut back = World::load_string(&save).unwrap();
    run_checked(&mut back, w.tick);
    assert_eq!(back.state_hash(), w.state_hash());
    assert!(got.iter().all(|t| *t > line));
    assert!(w
        .junction_traffic_lines(j)
        .iter()
        .any(|l| l.starts_with("  Traffic lights: green")));
    healthy(&w);
}

#[test]
fn on_green_a_queue_follows_through_one_after_another() {
    let Tee {
        mut w,
        j,
        side,
        region,
        ..
    } = tee(67);
    lights_on(&mut w, j);
    let t = w.tick + 60;
    run_checked(&mut w, t);
    let who: Vec<(ResidentId, Tick)> = side.iter().zip([0, 1, 2]).map(|(r, o)| (*r, o)).collect();
    converge(&mut w, j, region, &who);
    let line = line_tick(&w, side[0], j);
    let ids: Vec<MoverId> = side.iter().map(|r| car_of(&w, *r)).collect();
    let mut entered = vec![None; 3];
    while entered.iter().any(Option::is_none) {
        assert!(w.tick < line + 120);
        let t = w.tick + 1;
        run_checked(&mut w, t);
        one_at_a_time(&w, j);
        for (k, id) in ids.iter().enumerate() {
            let m = w.traffic.mover(*id).unwrap();
            if entered[k].is_none()
                && m.controls[..m.next as usize]
                    .iter()
                    .any(|c| c.junction == j)
            {
                entered[k] = Some(w.tick - 1);
            }
        }
    }
    let green = line + lights::AMBER + lights::RED_AMBER;
    assert_eq!(
        entered,
        vec![
            Some(green),
            Some(green + HEADWAY),
            Some(green + 2 * HEADWAY)
        ]
    );
    run_home_free(&mut w, &side, region);
    healthy(&w);
}

#[test]
fn lights_switched_off_hand_back_to_the_signs() {
    let Tee {
        mut w,
        j,
        side,
        region,
        ..
    } = tee(71);
    let ann = side[0];
    lights_on(&mut w, j);
    let t = w.tick + 60;
    run_checked(&mut w, t);
    // A road north from the junction makes it a crossroads: the lights
    // take in the new arm.
    w.submit(Command::BuildRoad {
        a: m(-100, 0),
        b: m(-100, 60),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    assert_eq!(w.traffic.lights(j).unwrap().order.len(), 4);
    let t = w.tick + 60;
    run_checked(&mut w, t);
    w.drive_now(ann, region).unwrap();
    let line = line_tick(&w, ann, j);
    run_checked(&mut w, line + 1);
    assert!(w.traffic.mover(car_of(&w, ann)).unwrap().queued);
    // Lights off while Ann waits at red: the Give Way sign applies and the
    // road is clear, so she goes.
    w.submit(Command::SetJunctionLights {
        junction: j,
        on: false,
    })
    .unwrap();
    assert!(w.traffic.lights(j).is_none());
    let t = w.tick + 3;
    run_checked(&mut w, t);
    let mv = w.traffic.mover(car_of(&w, ann)).unwrap();
    assert!(
        !mv.queued
            && mv.controls[..mv.next as usize]
                .iter()
                .any(|c| c.junction == j)
    );
    // Reset puts the junction back to signs and takes lights away.
    lights_on(&mut w, j);
    w.submit(Command::ResetJunction { junction: j }).unwrap();
    assert!(w.traffic.lights(j).is_none());
    run_home_free(&mut w, &[ann], region);
    healthy(&w);
}

#[test]
fn a_new_signal_plan_while_traffic_waits_takes_effect_safely() {
    let Tee {
        mut w,
        j,
        main,
        side,
        region,
    } = tee(73);
    lights_on(&mut w, j);
    let t = w.tick + 60;
    run_checked(&mut w, t);
    // Mark first, from the west; the lane queue just behind him.
    let mut who = vec![(main, 0)];
    who.extend(side.iter().zip([1, 2, 3]).map(|(r, o)| (*r, o)));
    converge(&mut w, j, region, &who);
    let line = line_tick(&w, main, j);
    let mark_in = line + lights::AMBER + lights::RED_AMBER;
    // Mark is crossing on his green and the lane is waiting at red when the
    // plan changes to longer greens.
    run_checked(&mut w, mark_in + 1);
    assert_eq!(w.traffic.at(j).unwrap().inside.len(), 1);
    assert_eq!(
        w.traffic.at(j).unwrap().queue(lane_approach(&w, j)).len(),
        3
    );
    w.submit(Command::SetSignalPlan {
        junction: j,
        min_green: 10,
        max_green: 20,
    })
    .unwrap();
    assert!(w
        .submit(Command::SetSignalPlan {
            junction: j,
            min_green: 20,
            max_green: 10,
        })
        .is_err());
    let ids: Vec<MoverId> = side.iter().map(|r| car_of(&w, *r)).collect();
    let mut entered = vec![None; 3];
    while entered.iter().any(Option::is_none) {
        assert!(w.tick < line + 120);
        let t = w.tick + 1;
        run_checked(&mut w, t);
        one_at_a_time(&w, j);
        for (k, id) in ids.iter().enumerate() {
            let m = w.traffic.mover(*id).unwrap();
            if entered[k].is_none()
                && m.controls[..m.next as usize]
                    .iter()
                    .any(|c| c.junction == j)
            {
                entered[k] = Some(w.tick - 1);
            }
        }
    }
    // Mark's green now lasts the new shortest green before the lane's turn.
    let lane_green = mark_in + 10 + lights::AMBER + lights::RED_AMBER;
    assert_eq!(
        entered,
        vec![
            Some(lane_green),
            Some(lane_green + HEADWAY),
            Some(lane_green + 2 * HEADWAY)
        ]
    );
    let mut all = side.clone();
    all.push(main);
    run_home_free(&mut w, &all, region);
    healthy(&w);
}

/// The movement at `j` from approach `from` to approach `to`.
fn movement(w: &World, j: JunctionId, from: ApproachId, to: ApproachId) -> MovementId {
    w.junctions
        .live_movements(j)
        .find(|m| m.from == from && m.to == to)
        .unwrap()
        .id
}

/// Main Street towards the towns (the east arm) at `j`.
fn approach_east(w: &World, j: JunctionId) -> ApproachId {
    *w.junctions.junctions[j.index()]
        .approaches
        .iter()
        .find(|a| w.junctions.approach(**a).dir.0 > 900)
        .unwrap()
}

/// A lane from the far end of Brook Lane round to Main Street at x = -60,
/// so the lane has a second way out. Returns the junction it makes.
fn loop_lane(w: &mut World) -> JunctionId {
    for (a, b) in [((-100, -150), (-60, -150)), ((-60, -150), (-60, 0))] {
        w.submit(Command::BuildRoad {
            a: m(a.0, a.1),
            b: m(b.0, b.1),
            kind: EdgeKind::Street,
            bend: None,
            raised: false,
        })
        .expect("the loop lane");
    }
    let node = w
        .graph
        .nodes
        .iter()
        .find(|n| n.pos == m(-60, 0))
        .unwrap()
        .id;
    w.junctions
        .junction_at(node)
        .expect("a T-junction at -60")
        .id
}

fn passes(w: &World, r: ResidentId, j: JunctionId) -> bool {
    let ResState::Driving(t) = &w.resident(r).state else {
        panic!("not driving")
    };
    let node = w.junctions.junctions[j.index()].node;
    t.route.nodes.contains(&node)
}

fn makes_turn(w: &World, r: ResidentId, mv: MovementId) -> bool {
    let ResState::Driving(t) = &w.resident(r).state else {
        panic!("not driving")
    };
    let m = &w.junctions.movements[mv.index()];
    let node = w.junctions.junctions[m.junction.index()].node;
    let (ein, eout) = (
        w.junctions.approach(m.from).edge,
        w.junctions.approach(m.to).edge,
    );
    (1..t.route.nodes.len() - 1).any(|k| {
        t.route.nodes[k] == node && t.route.edges[k - 1] == ein && t.route.edges[k] == eout
    })
}

#[test]
fn a_banned_turn_is_driven_around() {
    let Tee {
        mut w,
        j,
        side,
        region,
        ..
    } = tee(79);
    let k = loop_lane(&mut w);
    let ann = side[0];
    let right = movement(&w, j, lane_approach(&w, j), approach_east(&w, j));
    assert_eq!(w.junctions.movements[right.index()].turn, Turn::Right);
    // Before the ban she turns right out of the lane.
    let mut c = w.clone();
    c.drive_now(ann, region).unwrap();
    assert!(makes_turn(&c, ann, right));
    let direct = alone_arrival(&w, ann, region) - w.tick;
    // No right turn out of Brook Lane: she goes round by the new lane.
    w.submit(Command::SetTurnAllowed {
        movement: right,
        allowed: false,
    })
    .unwrap();
    let t0 = w.tick;
    w.drive_now(ann, region).unwrap();
    assert!(!makes_turn(&w, ann, right));
    assert!(passes(&w, ann, k));
    let got = run_home_free(&mut w, &[ann], region);
    assert!(got[0] > t0 + direct, "the way round is longer");
    // The ban is kept in the save, and routing still honours it after loading.
    let mut back = World::load_string(&w.save_string()).unwrap();
    assert_eq!(back.graph.turn_bans, w.graph.turn_bans);
    assert!(!back.graph.turn_bans.is_empty());
    let home = back.resident(ann).home;
    back.drive_now(ann, home).unwrap();
    // Reset lifts it.
    w.submit(Command::ResetJunction { junction: j }).unwrap();
    assert!(w.graph.turn_bans.is_empty());
    assert!(w.junctions.movements[right.index()].allowed);
    healthy(&w);
}

#[test]
fn a_driver_on_the_way_takes_another_way_when_their_turn_is_banned() {
    let Tee {
        mut w,
        j,
        side,
        region,
        ..
    } = tee(83);
    let k = loop_lane(&mut w);
    let (ann, bea) = (side[0], side[1]);
    let right = movement(&w, j, lane_approach(&w, j), approach_east(&w, j));
    // Bea is already driving up the lane; Ann is walking out to her car.
    w.drive_now(bea, region).unwrap();
    let line = line_tick(&w, bea, j);
    run_checked(&mut w, line - 10);
    w.drive_now(ann, region).unwrap();
    run_checked(&mut w, line - 2);
    assert!(makes_turn(&w, ann, right) && makes_turn(&w, bea, right));
    // Bea is nearly at the junction: with no turning back on the road, the
    // ban would leave her no way on, so it is refused, with the reason.
    let e = w
        .submit(Command::SetTurnAllowed {
            movement: right,
            allowed: false,
        })
        .unwrap_err();
    assert!(e.contains("Bea Reed1's car would have no way on"), "{e}");
    assert!(w.graph.turn_bans.is_empty());
    // Once she has turned, the ban goes in; Ann, not yet in her car, sets
    // off the other way round.
    let t = w.tick + 5;
    run_checked(&mut w, t);
    let before = w.resident_pos_at(ann, w.tick);
    w.submit(Command::SetTurnAllowed {
        movement: right,
        allowed: false,
    })
    .unwrap();
    assert!(!makes_turn(&w, ann, right));
    assert!(passes(&w, ann, k));
    assert!(makes_turn(&w, bea, right), "Bea had passed the stop line");
    // Same place: the way so far is unchanged.
    assert_eq!(w.resident_pos_at(ann, w.tick), before);
    assert!(w.resident(ann).last_note.contains("banned"));
    run_home_free(&mut w, &[ann, bea], region);
    healthy(&w);
}

#[test]
fn a_ban_that_would_cut_a_home_off_is_refused() {
    let Tee {
        mut w, j, region, ..
    } = tee(89);
    let lane = lane_approach(&w, j);
    let right = movement(&w, j, lane, approach_east(&w, j));
    let left = movement(&w, j, lane, approach_main(&w, j));
    // With no other way out of Brook Lane, its homes would be cut off.
    let e = w
        .submit(Command::SetTurnAllowed {
            movement: right,
            allowed: false,
        })
        .unwrap_err();
    assert!(e.contains("no way to the towns by car"), "{e}");
    assert!(w.junctions.movements[right.index()].allowed);
    assert!(w.graph.turn_bans.is_empty());
    // Banning the left turn is fine (they never need it).
    w.submit(Command::SetTurnAllowed {
        movement: left,
        allowed: false,
    })
    .unwrap();
    let _ = region;
    // With the loop lane, the right turn could go, but not both: a vehicle
    // cannot turn back at the stop line.
    loop_lane(&mut w);
    let e = w
        .submit(Command::SetTurnAllowed {
            movement: right,
            allowed: false,
        })
        .unwrap_err();
    assert!(e.contains("last way out"), "{e}");
    healthy(&w);
}

/// The arm of `j` pointing west (Main Street from the west).
fn approach_west(w: &World, j: JunctionId) -> ApproachId {
    *w.junctions.junctions[j.index()]
        .approaches
        .iter()
        .find(|a| w.junctions.approach(**a).dir.0 < -900)
        .unwrap()
}

/// Ticks from setting off for `dest` now until reaching the stop line at
/// `j`, worked out on a copy of the world.
fn to_line_for(w: &World, r: ResidentId, j: JunctionId, dest: PlaceId) -> Tick {
    let mut c = w.clone();
    c.drive_now(r, dest).unwrap();
    let mv = c.traffic.mover(car_of(&c, r)).unwrap();
    let ctl = mv.controls.iter().find(|x| x.junction == j).unwrap();
    mv.time_to(ctl.stop_mm) - c.tick
}

/// Review finding: when a turn ban sends the car at the head of a queue
/// another way from the same stop line, it keeps its place, and the car
/// behind it still gets its turn (it used to wait for ever).
#[test]
fn a_ban_on_the_car_at_the_head_of_a_queue_keeps_the_queue_moving() {
    let Tee {
        mut w,
        side,
        region,
        ..
    } = tee(101);
    // A lane cutting across from Main Street at x = -60 to Brook Lane
    // between Ann's and Bea's houses: Cal's way home from the towns turns
    // into it, Ann's still goes on to Brook Lane.
    for (a, b) in [((-60, 0), (-70, -60)), ((-70, -60), (-100, -60))] {
        w.submit(Command::BuildRoad {
            a: m(a.0, a.1),
            b: m(b.0, b.1),
            kind: EdgeKind::Street,
            bend: None,
            raised: false,
        })
        .expect("the cut-through");
    }
    let node = w
        .graph
        .nodes
        .iter()
        .find(|n| n.pos == m(-60, 0))
        .unwrap()
        .id;
    let k = w
        .junctions
        .junction_at(node)
        .expect("a T-junction at -60")
        .id;
    let (ann, cal) = (side[0], side[2]);
    w.drive_now(ann, region).unwrap();
    w.drive_now(cal, region).unwrap();
    run_home_free(&mut w, &[ann, cal], region);
    // Main Street from the east has to stop at the cut-through.
    let east = approach_east(&w, k);
    w.submit(Command::SetApproachSign {
        approach: east,
        sign: Sign::Stop,
    })
    .unwrap();
    let straight = movement(&w, k, east, approach_west(&w, k));
    let left = w
        .junctions
        .live_movements(k)
        .find(|m| m.from == east && m.turn == Turn::Left)
        .unwrap()
        .id;
    // Both come home, Ann first (straight on, then down Brook Lane), Cal a
    // second behind (left into the cut-through).
    let (ha, hc) = (w.resident(ann).home, w.resident(cal).home);
    let (la, lc) = (to_line_for(&w, ann, k, ha), to_line_for(&w, cal, k, hc));
    let t = w.tick;
    let (sa, sc) = (t + lc.saturating_sub(la), t + 1 + la.saturating_sub(lc));
    for (s, r, d) in [(sa, ann, ha), (sc, cal, hc)] {
        let s = s.max(w.tick);
        run_checked(&mut w, s);
        w.drive_now(r, d).unwrap();
    }
    assert!(makes_turn(&w, ann, straight) && makes_turn(&w, cal, left));
    // Cal is a second or two behind (he follows Ann through the junction by
    // the shop); Ann's full stop lasts until line + 3.
    let line = line_tick(&w, ann, k);
    run_checked(&mut w, line + STOP_DWELL);
    let (ca, cc) = (car_of(&w, ann), car_of(&w, cal));
    assert_eq!(w.traffic.at(k).unwrap().queue(east), &[ca, cc][..]);
    // No straight on from the east: Ann takes the cut-through too.
    w.submit(Command::SetTurnAllowed {
        movement: straight,
        allowed: false,
    })
    .unwrap();
    assert!(makes_turn(&w, ann, left), "Ann goes by the cut-through");
    assert_eq!(
        w.traffic.at(k).unwrap().queue(east),
        &[ca, cc][..],
        "she keeps her place at the head of the queue"
    );
    // Both go through in turn and get home.
    let limit = w.tick + 10 * MIN;
    run_until_that(&mut w, limit, |w| {
        w.resident(ann).state == ResState::At(ha) && w.resident(cal).state == ResState::At(hc)
    });
    healthy(&w);
}

/// Review finding: a Stop sign at a junction built ahead of a car that has
/// passed its last junction holds it up, and it arrives that much later
/// (it used to arrive on its old time).
#[test]
fn a_stop_built_after_the_last_junction_on_the_way_holds_the_car_up() {
    let Tee {
        mut w,
        main,
        region,
        ..
    } = tee(97);
    let alone = alone_times(&w, &[main], region)[0];
    let t0 = w.tick;
    w.drive_now(main, region).unwrap();
    let car = car_of(&w, main);
    // Past the last junction on Main Street (the service lane at x = 102).
    run_until_that(&mut w, t0 + 10 * MIN, |w| {
        w.traffic.mover(car).is_some_and(|m| m.control().is_none())
    });
    let x = w.resident_pos_at(main, w.tick).x;
    assert!(x < 180_000, "Mark is at x = {x} mm");
    w.submit(Command::BuildRoad {
        a: m(200, 0),
        b: m(200, 60),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .expect("a new lane");
    let node = w
        .graph
        .nodes
        .iter()
        .find(|n| n.pos == m(200, 0))
        .unwrap()
        .id;
    let k = w.junctions.junction_at(node).expect("a new T-junction").id;
    w.submit(Command::SetApproachSign {
        approach: approach_west(&w, k),
        sign: Sign::Stop,
    })
    .unwrap();
    assert!(w
        .traffic
        .mover(car)
        .unwrap()
        .controls
        .iter()
        .any(|c| c.junction == k));
    let got = run_home_free(&mut w, &[main], region);
    assert_eq!(got[0], t0 + alone + STOP_DWELL, "a full stop on the way");
    healthy(&w);
}
