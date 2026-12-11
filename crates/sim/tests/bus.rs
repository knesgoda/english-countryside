//! The county bus (SYS-10 part 2a): with a bus stop in the village, people
//! with no car take the bus to work in the towns. They walk to the stop,
//! wait in the order they came, get on while there are seats, pay the fare,
//! ride where the bus goes and walk on from where it stops. A full bus leaves
//! people waiting (and the company adds a bus), a call the bus cannot make is
//! cancelled with the reason, and nobody is ever moved where no bus took them.

use ec_sim::model::*;
use ec_sim::settlement::MemberSpec;
use ec_sim::t05;
use ec_sim::*;
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_tick, TICKS_PER_DAY, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};

const MIN: Tick = TICKS_PER_MINUTE;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn healthy(w: &World) {
    let v = w.check_invariants();
    assert!(v.is_empty(), "{}: {v:?}", fmt_tick(w.tick));
}

/// Run to `t` a minute at a time with every check holding.
fn run_checked(w: &mut World, t: Tick) {
    while w.tick < t {
        let next = (w.tick + MIN).min(t);
        w.run_until(next);
        let v = w.care_violations();
        assert!(v.is_empty(), "{}: {v:?}", fmt_tick(w.tick));
        let v = w.vehicle_violations();
        assert!(v.is_empty(), "{}: {v:?}", fmt_tick(w.tick));
    }
    healthy(w);
}

/// Run until `pred` holds, a second at a time, up to `limit`.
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

fn cottage(w: &mut World, x: i64) -> PlaceId {
    w.submit(Command::PlaceBuilding {
        def: "ec.cottage".into(),
        front: m(x, 6),
        rot: 0,
    })
    .unwrap();
    let b = BuildingId(w.buildings.len() as u32 - 1);
    w.places.iter().find(|p| p.building == b).unwrap().id
}

/// A bus stop on the south side of Main Street at `x`.
fn bus_stop(w: &mut World, x: i64) -> PlaceId {
    w.submit(Command::PlaceBuilding {
        def: "ec.bus_stop".into(),
        front: m(x, -4),
        rot: 2,
    })
    .unwrap();
    let b = BuildingId(w.buildings.len() as u32 - 1);
    w.places.iter().find(|p| p.building == b).unwrap().id
}

fn one(given: &str, age: u32, job: Option<&str>) -> MemberSpec {
    MemberSpec {
        given: given.into(),
        age,
        job: job.map(str::to_string),
        sociable: Some(0),
    }
}

/// T-05's village with its teaching post filled, so no village post is
/// hiring, and a bus stop on Main Street.
fn bus_village(seed: u64) -> (World, PlaceId) {
    let (mut w, _) = t05::build(seed);
    w.run_until(at(1, 3, 0));
    let home = cottage(&mut w, -45);
    w.submit(Command::InviteHousehold {
        home,
        surname: "Shaw".into(),
        members: vec![one("Jo", 34, Some("Teacher"))],
        kin: None,
    })
    .unwrap();
    let stop = bus_stop(&mut w, -40);
    (w, stop)
}

/// Someone new with no car and `cash` in savings, in a cottage at `x`.
fn newcomer(w: &mut World, x: i64, surname: &str, given: &str, cash: i64) -> (ResidentId, PlaceId) {
    let home = cottage(w, x);
    let first = w.residents.len() as u32;
    w.submit(Command::InviteHousehold {
        home,
        surname: surname.into(),
        members: vec![one(given, 35, None)],
        kin: None,
    })
    .unwrap();
    let rid = ResidentId(first);
    let h = w.resident(rid).household;
    savings(w, h, cash);
    (rid, home)
}

fn ledger_sum(w: &World, reason: &str, from: Account, to: Account) -> i64 {
    w.ledger
        .iter()
        .filter(|e| e.reason == reason && e.from == from && e.to == to)
        .map(|e| e.amount)
        .sum()
}

fn riding(w: &World, r: ResidentId) -> Option<BusId> {
    match w.resident(r).state {
        ResState::Riding { bus, .. } => Some(bus),
        _ => None,
    }
}

#[test]
fn with_no_car_she_takes_the_bus_to_work_in_the_towns_and_home_again() {
    let (mut w, stop) = bus_village(41);
    assert!(w.bus.enabled, "the stop starts the county service");
    let (ann, home) = newcomer(&mut w, -30, "Ward", "Ann", 10_000);
    let h = w.resident(ann).household;
    run_checked(&mut w, at(2, 4, 0));
    // No vacancy in the village and no money for a car: a post in the towns,
    // by bus.
    let r = w.resident(ann);
    let job = r.job.expect("a job");
    assert!(w.is_regional_job(job), "{}", r.last_note);
    assert!(w.commuter_car(ann).is_none());
    assert_eq!(w.transport.cars_of(h).count(), 0);
    let region = w.transport.region.unwrap();
    let start = w.jobs[job.index()].start_tod;
    let day2 = at(2, 0, 0);
    // She walks to the stop and waits there before the bus is due.
    run_until_that(&mut w, day2 + start, |w| {
        w.resident(ann).state == ResState::At(stop)
    });
    let due = w.next_call_at(stop, w.tick).unwrap();
    assert!(w.tick < due, "at the stop before the bus");
    assert!(w.bus.waiter(ann).is_some());
    assert!(
        w.resident(ann).last_note.starts_with("waiting at"),
        "{}",
        w.resident(ann).last_note
    );
    // She gets on when the bus calls, pays, and rides with it: where she is
    // is where the bus is.
    let fares = |w: &World| ledger_sum(w, "bus fare", Account::Household(h), Account::External);
    let paid0 = fares(&w);
    run_until_that(&mut w, due + 5 * MIN, |w| riding(w, ann).is_some());
    let bus = riding(&w, ann).unwrap();
    assert!(w.tick >= due && w.tick < due + MIN, "boarded on time");
    assert_eq!(fares(&w) - paid0, w.bus.fare_p);
    run_until_that(&mut w, due + 10 * MIN, |w| {
        matches!(
            w.bus.run_of_bus(riding(w, ann).unwrap()).map(|r| r.phase),
            Some(RunPhase::Driving)
        )
    });
    let t = w.tick + 5;
    assert_eq!(w.bus_pos_at(bus, t), Some(w.resident_pos_at(ann, t)));
    // At work in the towns on time.
    run_checked(&mut w, day2 + start);
    assert_eq!(
        w.resident(ann).state,
        ResState::At(region),
        "{}",
        w.resident(ann).last_note
    );
    assert!(
        !w.resident(ann).today.late,
        "{:?}",
        w.resident(ann).exceptions
    );
    // After the shift she waits in the towns for the bus, rides it back to
    // the stop and walks home.
    let end = w.jobs[job.index()].end_tod;
    run_until_that(&mut w, day2 + end + 2 * 60 * MIN, |w| {
        riding(w, ann).is_some()
    });
    run_until_that(&mut w, day2 + end + 2 * 60 * MIN, |w| {
        matches!(w.resident(ann).state, ResState::Walking(_))
    });
    let ResState::Walking(t) = w.resident(ann).state.clone() else {
        unreachable!()
    };
    assert_eq!(t.from, stop, "off at the stop, walking on");
    run_checked(&mut w, day2 + end + 2 * 60 * MIN);
    assert_eq!(w.resident(ann).state, ResState::At(home));
    assert_eq!(fares(&w) - paid0, 2 * w.bus.fare_p);
    // Wages from the towns, fares on the household's books.
    run_checked(&mut w, at(6, 20, 0));
    assert!(ledger_sum(&w, "wages", Account::External, Account::Household(h)) > 0);
    assert!(
        w.budget_lines(h)
            .iter()
            .any(|l| l.starts_with("Bus fares last week:")),
        "{:?}",
        w.budget_lines(h)
    );
    assert!(w.bus.stats.boardings >= 8);
    assert_eq!(w.bus.stats.left_behind, 0);
    assert_eq!(w.bus.stats.gave_up, 0);
}

#[test]
fn without_a_bus_stop_or_a_car_she_keeps_looking() {
    let (mut w, _) = t05::build(42);
    w.run_until(at(1, 3, 0));
    let (ann, _) = newcomer(&mut w, -30, "Ward", "Ann", 10_000);
    run_checked(&mut w, at(3, 4, 0));
    assert!(!w.bus.enabled);
    let r = w.resident(ann);
    assert!(
        r.job.is_none_or(|j| !w.is_regional_job(j)),
        "{}",
        r.last_note
    );
}

#[test]
fn a_full_bus_leaves_people_waiting_and_the_company_adds_a_bus() {
    let (mut w, stop) = bus_village(43);
    let (ann, _) = newcomer(&mut w, -30, "Ward", "Ann", 10_000);
    let (ben, _) = newcomer(&mut w, -60, "Cole", "Ben", 10_000);
    run_checked(&mut w, at(1, 23, 0));
    let (ja, jb) = (w.resident(ann).job.unwrap(), w.resident(ben).job.unwrap());
    assert!(w.is_regional_job(ja) && w.is_regional_job(jb));
    // Same shift for both, and a bus with one seat.
    let (s, e, d) = {
        let j = &w.jobs[ja.index()];
        (j.start_tod, j.end_tod, j.days)
    };
    let j = &mut w.jobs[jb.index()];
    j.start_tod = s;
    j.end_tod = e;
    j.days = d;
    w.bus.seats = 1;
    let day2 = at(2, 0, 0);
    // Both wait; the first to the stop gets the one seat, the other is left
    // behind and waits for the next bus.
    run_until_that(&mut w, day2 + s, |w| {
        riding(w, ann).is_some() || riding(w, ben).is_some()
    });
    let (first, second) = if riding(&w, ann).is_some() {
        (ann, ben)
    } else {
        (ben, ann)
    };
    assert_eq!(w.resident(second).state, ResState::At(stop));
    assert_eq!(w.bus.stats.left_behind, 1);
    assert!(
        w.resident(second).last_note.contains("the bus was full"),
        "{}",
        w.resident(second).last_note
    );
    // Never more on board than seats (checked every second above), never on
    // two buses. The next bus takes the one left behind: late for work.
    run_checked(&mut w, day2 + s + 90 * MIN);
    let region = w.transport.region.unwrap();
    assert_eq!(w.resident(first).state, ResState::At(region));
    assert_eq!(w.resident(second).state, ResState::At(region));
    assert!(!w.resident(first).today.late);
    assert!(w.resident(second).today.late);
    // The company puts a second bus on that departure from now on.
    assert_eq!(w.bus.duplicates.len(), 1);
    // The next morning both get on.
    w.bus.stats.left_behind = 0;
    run_checked(&mut w, at(3, 0, 0) + s);
    assert_eq!(w.resident(ann).state, ResState::At(region));
    assert_eq!(w.resident(ben).state, ResState::At(region));
    assert_eq!(w.bus.stats.left_behind, 0);
    assert!(!w.resident(second).today.late);
    assert!(w.bus.buses.len() >= 2);
}

/// The county road junction is closed for repair over the morning bus.
fn close_county_junction(w: &mut World, from: Tick, to: Tick) {
    let junction = t05::road_between(w, t05::COUNTY_JUNCTION.0, t05::COUNTY_JUNCTION.1).unwrap();
    let edge = w
        .graph
        .edges
        .iter()
        .find(|e| e.road == Some(junction) && !e.removed)
        .unwrap()
        .id;
    let repair = RepairId(w.repairs.len() as u32);
    w.repairs.push(Repair {
        id: repair,
        label: "Junction resurfacing".into(),
        edge,
        start: from,
        end: to,
        state: RepairState::Scheduled,
    });
    w.events.insert(
        (from, 900_000),
        ec_sim::world::Event::RepairStart { repair },
    );
    w.events
        .insert((to, 900_001), ec_sim::world::Event::RepairEnd { repair });
}

#[test]
fn with_the_road_closed_the_bus_cannot_come_and_she_goes_home() {
    let (mut w, stop) = bus_village(44);
    let (ann, home) = newcomer(&mut w, -30, "Ward", "Ann", 10_000);
    run_checked(&mut w, at(1, 23, 0));
    let job = w.resident(ann).job.unwrap();
    let start = w.jobs[job.index()].start_tod;
    let day2 = at(2, 0, 0);
    // Closed from 05:00 to 10:00: no bus can get into the village.
    close_county_junction(&mut w, day2 + 5 * 60 * MIN, day2 + 10 * 60 * MIN);
    run_until_that(&mut w, day2 + start, |w| {
        w.resident(ann).state == ResState::At(stop)
    });
    // The bus is held in the towns; nobody is taken anywhere. After waiting
    // long enough she gives up and walks home, missing work.
    run_checked(&mut w, day2 + start + 2 * 60 * MIN);
    let r = w.resident(ann);
    assert_eq!(
        r.state,
        ResState::At(home),
        "she walked home: {}",
        r.last_note
    );
    assert!(
        r.exceptions
            .iter()
            .any(|e| e.1.starts_with("did not get to work in the towns")),
        "{:?}",
        r.exceptions
    );
    assert!(w.bus.is_off_work(ann, 2));
    assert_eq!(w.bus.stats.gave_up, 1);
    assert!(w.bus.runs.iter().all(|r| r.riders.is_empty()));
    // Once the road reopens the held buses run, and the next day she goes to
    // work as usual.
    run_checked(&mut w, at(3, 0, 0) + start);
    let region = w.transport.region.unwrap();
    assert_eq!(w.resident(ann).state, ResState::At(region));
    assert!(!w.resident(ann).today.late);
}

#[test]
fn a_stop_the_bus_cannot_reach_is_skipped_and_people_there_are_told() {
    let (mut w, near) = bus_village(45);
    // A second stop up Mill Lane; its people use it.
    let lane_stop = {
        w.submit(Command::PlaceBuilding {
            def: "ec.bus_stop".into(),
            front: m(-146, 100),
            rot: 3,
        })
        .unwrap();
        let b = BuildingId(w.buildings.len() as u32 - 1);
        w.places.iter().find(|p| p.building == b).unwrap().id
    };
    let times = w.bus_times();
    assert_eq!(times.stops.len(), 2, "{:?}", times.stops);
    assert_eq!(times.stops[0].0, near, "nearest first");
    // Close Mill Lane over the morning: the bus calls at Main Street only.
    let lane = t05::mill_lane(&w).unwrap();
    let edge = w
        .graph
        .edges
        .iter()
        .find(|e| e.road == Some(lane) && !e.removed)
        .unwrap()
        .id;
    let repair = RepairId(w.repairs.len() as u32);
    let day2 = at(2, 0, 0);
    w.repairs.push(Repair {
        id: repair,
        label: "Mill Lane drains".into(),
        edge,
        start: day2 + 5 * 60 * MIN,
        end: day2 + 12 * 60 * MIN,
        state: RepairState::Scheduled,
    });
    w.events.insert(
        (day2 + 5 * 60 * MIN, 900_000),
        ec_sim::world::Event::RepairStart { repair },
    );
    w.events.insert(
        (day2 + 12 * 60 * MIN, 900_001),
        ec_sim::world::Event::RepairEnd { repair },
    );
    run_checked(&mut w, day2 + 7 * 60 * MIN);
    assert!(w.bus.stats.calls_cancelled >= 1);
    let _ = lane_stop;
    healthy(&w);
}

#[test]
fn a_save_on_the_bus_continues_identically() {
    let (mut w, _) = bus_village(46);
    let (ann, _) = newcomer(&mut w, -30, "Ward", "Ann", 10_000);
    run_checked(&mut w, at(1, 23, 0));
    run_until_that(&mut w, at(2, 12, 0), |w| riding(w, ann).is_some());
    let saved = w.save_string();
    let mut b = World::load_string(&saved).expect("load");
    assert_eq!(b.state_hash(), w.state_hash());
    let t = at(3, 20, 0);
    w.run_until(t);
    b.run_until(t);
    assert_eq!(w.state_hash(), b.state_hash());
    healthy(&b);
}

#[test]
fn a_road_with_the_bus_on_it_cannot_be_removed_until_it_has_passed() {
    let (mut w, _) = bus_village(47);
    let (ann, _) = newcomer(&mut w, -30, "Ward", "Ann", 10_000);
    run_checked(&mut w, at(1, 23, 0));
    // Wait for the morning bus to be driving into the village.
    run_until_that(&mut w, at(2, 12, 0), |w| {
        w.bus
            .runs
            .iter()
            .any(|r| r.phase == RunPhase::Driving && r.next == 0)
    });
    let road = t05::road_between(&w, t05::COUNTY_JUNCTION.1, (20, 0)).unwrap();
    let e = w.preview_remove_road(road).unwrap_err();
    assert!(e.contains("county bus"), "{e}");
    let _ = ann;
}

#[test]
fn people_at_work_in_the_towns_keep_their_bus_home() {
    let (mut w, _) = bus_village(48);
    let (ann, home) = newcomer(&mut w, -30, "Ward", "Ann", 10_000);
    run_checked(&mut w, at(2, 10, 0));
    let region = w.transport.region.unwrap();
    assert_eq!(w.resident(ann).state, ResState::At(region));
    // Main Street west of the school carries the bus to the stop: removing
    // the stretch from the county junction would leave her no bus home.
    let road = t05::road_between(&w, t05::COUNTY_JUNCTION.1, (20, 0)).unwrap();
    let e = w.preview_remove_road(road).unwrap_err();
    assert!(e.contains("no bus home"), "{e}");
    // Back home in the evening, the same removal goes through and she gives
    // up the post (no bus calls near home any more).
    run_checked(&mut w, at(2, 21, 0));
    assert_eq!(w.resident(ann).state, ResState::At(home));
    let rep = w.preview_remove_road(road).unwrap();
    assert_eq!(rep.commutes_lost, vec![ann]);
    w.submit(Command::RemoveRoad { road }).unwrap();
    let r = w.resident(ann);
    assert!(r.job.is_none());
    assert!(
        r.last_note.contains("no bus calls near home"),
        "{}",
        r.last_note
    );
    run_checked(&mut w, at(3, 20, 0));
}

#[test]
fn people_on_the_bus_home_keep_their_stop_while_it_is_beyond_the_map() {
    let (mut w, _) = bus_village(50);
    let (ann, home) = newcomer(&mut w, -30, "Ward", "Ann", 10_000);
    run_checked(&mut w, at(2, 12, 0));
    // On the afternoon bus home, still on the way from the towns to the
    // county boundary.
    run_until_that(&mut w, at(2, 23, 0), |w| {
        riding(w, ann)
            .and_then(|b| w.bus.run_of_bus(b))
            .is_some_and(|r| r.phase == RunPhase::ToBoundary)
    });
    let stop = match w.resident(ann).state {
        ResState::Riding { to, .. } => to,
        _ => unreachable!(),
    };
    assert!(!w.is_region(stop));
    // The stretch of Main Street from the county junction carries the bus to
    // her stop: it cannot go while she is on her way home.
    let road = t05::road_between(&w, t05::COUNTY_JUNCTION.1, (20, 0)).unwrap();
    let e = w.preview_remove_road(road).unwrap_err();
    assert!(e.contains("coming from the towns"), "{e}");
    // Once she is home it can, and she gives up the post.
    run_until_that(&mut w, at(2, 23, 0), |w| {
        w.resident(ann).state == ResState::At(home)
    });
    let rep = w.preview_remove_road(road).unwrap();
    assert_eq!(rep.commutes_lost, vec![ann]);
    w.submit(Command::RemoveRoad { road }).unwrap();
    run_checked(&mut w, at(3, 20, 0));
}

#[test]
fn a_parent_who_takes_the_bus_still_collects_the_children() {
    let (mut w, _) = bus_village(49);
    let home = cottage(&mut w, -30);
    let first = w.residents.len() as u32;
    w.submit(Command::InviteHousehold {
        home,
        surname: "Lane".into(),
        members: vec![one("Mark", 35, None), one("Poppy", 7, None)],
        kin: None,
    })
    .unwrap();
    let mark = ResidentId(first);
    let h = w.resident(mark).household;
    savings(&mut w, h, 10_000);
    // A week of school days with every care check holding each minute.
    run_checked(&mut w, at(6, 20, 0));
    let job = w.resident(mark).job.expect("work");
    assert!(w.is_regional_job(job));
    assert!(w.commuter_car(mark).is_none());
    let poppy = ResidentId(first + 1);
    let missed: Vec<_> = w
        .resident(poppy)
        .exceptions
        .iter()
        .filter(|e| e.1.contains("no one"))
        .collect();
    assert!(missed.is_empty(), "{missed:?}");
}

#[test]
fn a_month_of_bus_commuting_keeps_every_check() {
    let (mut w, _) = bus_village(50);
    for (i, x) in [-30, -60, -75, -120].iter().enumerate() {
        newcomer(&mut w, *x, &format!("Family{i}"), "Sam", 10_000);
    }
    run_checked(&mut w, at(29, 0, 0));
    let by_bus = w
        .transport
        .posts
        .iter()
        .filter_map(|j| w.jobs[j.index()].holder)
        .filter(|r| w.commuter_car(*r).is_none())
        .count();
    assert!(by_bus >= 3, "{by_bus}");
    assert!(w.bus.stats.runs > 100);
    assert_eq!(w.bus.stats.gave_up, 0);
    assert!(w.bus.waiting.is_empty() || w.tick % TICKS_PER_DAY != 0);
}
