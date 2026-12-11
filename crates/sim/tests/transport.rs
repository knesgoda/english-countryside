//! Cars and work in the wider region (SYS-10 part 1): a villager with no
//! work in the village takes a post in the towns, the household buys a car,
//! and the drive there and back is real: on the village roads, paid for in
//! the ledger, saved mid-way, rerouted or turned back when a road goes, and
//! the car passed on or sold, never removed.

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

/// Savings a household brought with it, recorded in the ledger like any
/// other money.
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

struct Commuter {
    w: World,
    mark: ResidentId,
    h: HouseholdId,
    home: PlaceId,
}

/// Place a cottage at `x` along the back lane; returns its home.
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

fn one(given: &str, age: u32, job: Option<&str>) -> MemberSpec {
    MemberSpec {
        given: given.into(),
        age,
        job: job.map(str::to_string),
        sociable: Some(0),
    }
}

/// T-05's village on day 1 with its open teaching post filled by a new
/// teacher, so every village post that is hiring is taken.
fn full_village(seed: u64) -> (World, t05::T05Refs) {
    let (mut w, refs) = t05::build(seed);
    w.run_until(at(1, 3, 0));
    let home = cottage(&mut w, -45);
    w.submit(Command::InviteHousehold {
        home,
        surname: "Shaw".into(),
        members: vec![one("Jo", 34, Some("Teacher"))],
        kin: None,
    })
    .unwrap();
    (w, refs)
}

/// The full village, and Mark Lane (35, no work yet) moved into a new
/// cottage with `cash` in savings. With nothing in the village, he looks to
/// the towns.
fn commuter(seed: u64, cash: i64) -> Commuter {
    let (mut w, _) = full_village(seed);
    let home = cottage(&mut w, -30);
    let first = w.residents.len() as u32;
    w.submit(Command::InviteHousehold {
        home,
        surname: "Lane".into(),
        members: vec![one("Mark", 35, None)],
        kin: None,
    })
    .unwrap();
    let mark = ResidentId(first);
    let h = w.resident(mark).household;
    savings(&mut w, h, cash);
    w.run_until(at(1, 6, 0));
    assert_eq!(w.resident(mark).state, ResState::At(home));
    Commuter { w, mark, h, home }
}

fn ledger_sum(w: &World, reason: &str, from: Account, to: Account) -> i64 {
    w.ledger
        .iter()
        .filter(|e| e.reason == reason && e.from == from && e.to == to)
        .map(|e| e.amount)
        .sum()
}

/// Run until `pred` holds, a second at a time, up to `limit`.
fn run_until_that(w: &mut World, limit: Tick, pred: impl Fn(&World) -> bool) {
    while !pred(w) {
        assert!(w.tick < limit, "not by {}", fmt_tick(limit));
        let t = w.tick + 1;
        w.run_until(t);
    }
}

#[test]
fn with_no_work_in_the_village_he_buys_a_car_and_drives_to_the_towns() {
    let Commuter {
        mut w,
        mark,
        h,
        home,
    } = commuter(31, 400_000);
    // On arrival the household plans its day: no vacancy in the village, so
    // a post in the towns, and a car to get there.
    run_checked(&mut w, at(2, 4, 0));
    let r = w.resident(mark);
    let job = r.job.expect("a job");
    assert!(w.is_regional_job(job), "{}", r.last_note);
    let region = w.transport.region.expect("the towns exist now");
    assert_eq!(w.jobs[job.index()].place, region);
    assert!(w.is_region(region));
    assert!(!r.seeking_work);
    let car = w.commuter_car(mark).expect("his car");
    let v = w.transport.vehicle(car);
    assert_eq!((v.owner, v.state), (h, VehicleState::Parked(home)));
    assert_eq!(
        ledger_sum(
            &w,
            "bought a used car",
            Account::Household(h),
            Account::External
        ),
        ec_sim::transport::CAR_PRICE_P
    );
    // He drives: out of the door, along the village street, off the map.
    let start = w.jobs[job.index()].start_tod;
    let km0 = w.transport.vehicle(car).driven_m;
    let fuel0 = ledger_sum(&w, "fuel", Account::Household(h), Account::External);
    let day2 = at(2, 0, 0);
    run_until_that(&mut w, day2 + start, |w| {
        matches!(w.resident(mark).state, ResState::Driving(_))
    });
    assert_eq!(w.transport.vehicle(car).state, VehicleState::Driven(mark));
    let ResState::Driving(t) = w.resident(mark).state.clone() else {
        unreachable!()
    };
    assert_eq!((t.from, t.to, t.purpose), (home, region, Purpose::Work));
    // The car is on the village roads: on the map until the boundary,
    // following the route.
    let mid = t.depart + 60;
    let (p, on_map) = w.drive_pos(mark, mid);
    assert!(on_map);
    assert_eq!(p, w.resident_pos_at(mark, mid));
    run_checked(&mut w, t.arrive - 60);
    let (_, on_map) = w.drive_pos(mark, w.tick);
    assert!(!on_map, "the last stretch is beyond the county boundary");
    // He is at work on time, and the car is parked in the towns.
    run_checked(&mut w, day2 + start);
    assert_eq!(w.resident(mark).state, ResState::At(region));
    assert!(
        !w.resident(mark).today.late,
        "{:?}",
        w.resident(mark).exceptions
    );
    assert_eq!(w.transport.vehicle(car).state, VehicleState::Parked(region));
    // After the shift he drives home, by the evening.
    let end = w.jobs[job.index()].end_tod;
    run_checked(&mut w, day2 + end + 60 * MIN);
    assert_eq!(
        w.resident(mark).state,
        ResState::At(home),
        "{}",
        w.resident(mark).last_note
    );
    assert_eq!(w.transport.vehicle(car).state, VehicleState::Parked(home));
    // Two drives of the regional leg plus the village roads, in fuel.
    let km = w.transport.vehicle(car).driven_m - km0;
    assert!(km > 30_000 && km < 32_000, "{km} m");
    let fuel = ledger_sum(&w, "fuel", Account::Household(h), Account::External) - fuel0;
    let per_km = ec_sim::transport::FUEL_P_PER_KM;
    assert!((fuel - km * per_km / 1000).abs() <= 1, "{fuel}p for {km} m");
}

#[test]
fn wages_come_from_the_towns_and_the_car_costs_are_on_the_books() {
    let Commuter { mut w, mark, h, .. } = commuter(32, 400_000);
    // Through the first payday (Friday 18:00) and into the next week.
    run_checked(&mut w, at(9, 20, 0));
    let job = w.resident(mark).job.unwrap();
    assert!(w.is_regional_job(job));
    assert_eq!(w.employer_account(job), Account::External);
    let wages = ledger_sum(&w, "wages", Account::External, Account::Household(h));
    assert!(wages > 0, "paid for the days he worked");
    let fuel = ledger_sum(&w, "fuel", Account::Household(h), Account::External);
    let tax = ledger_sum(
        &w,
        "car tax and insurance",
        Account::Household(h),
        Account::External,
    );
    assert!(fuel > 0);
    assert_eq!(tax % ec_sim::transport::CAR_WEEKLY_P, 0);
    assert!(tax >= ec_sim::transport::CAR_WEEKLY_P);
    // Everything spent on the car is in the household's car book.
    let book = w.transport.books.iter().find(|b| b.household == h).unwrap();
    assert_eq!(book.week_p + book.last_week_p, fuel + tax);
    assert!(w
        .budget_lines(h)
        .iter()
        .any(|l| l.starts_with("Car last week:")));
    let lines = w.car_lines(h);
    assert_eq!(lines.len(), 1);
    assert!(
        lines[0].contains("Mark Lane drives it to work"),
        "{lines:?}"
    );
}

#[test]
fn without_the_savings_for_a_car_he_keeps_looking() {
    let Commuter { mut w, mark, h, .. } = commuter(33, 0);
    run_checked(&mut w, at(3, 4, 0));
    let r = w.resident(mark);
    assert!(r.job.is_none());
    assert!(r.seeking_work);
    assert_eq!(w.transport.cars_of(h).count(), 0);
}

#[test]
fn a_drive_saved_half_way_continues_identically() {
    let Commuter { mut w, mark, .. } = commuter(34, 400_000);
    run_until_that(
        &mut w,
        at(2, 12, 0),
        |w| matches!(&w.resident(mark).state, ResState::Driving(t) if w.tick > t.depart + 40),
    );
    let saved = w.save_string();
    assert!(saved.contains("\ntransport "), "transport is saved");
    let mut b = World::load_string(&saved).unwrap();
    assert_eq!(b.state_hash(), w.state_hash());
    assert!(matches!(b.resident(mark).state, ResState::Driving(_)));
    w.run_until(at(4, 12, 0));
    b.run_until(at(4, 12, 0));
    assert_eq!(b.state_hash(), w.state_hash());
}

#[test]
fn removing_the_road_out_turns_a_driver_back_and_ends_the_commute() {
    let Commuter {
        mut w,
        mark,
        h,
        home,
    } = commuter(35, 400_000);
    run_until_that(&mut w, at(2, 12, 0), |w| {
        matches!(w.resident(mark).state, ResState::Driving(_))
    });
    let car = w.transport.driven_by(mark).unwrap();
    let junction = t05::road_between(&w, t05::COUNTY_JUNCTION.0, t05::COUNTY_JUNCTION.1)
        .expect("county junction road");
    let rep = w.preview_remove_road(junction).unwrap();
    assert_eq!(rep.turned_back, vec![mark]);
    assert_eq!(rep.commutes_lost, vec![mark]);
    let msg = w.submit(Command::RemoveRoad { road: junction }).unwrap();
    assert!(msg.contains("turned back"), "{msg}");
    assert!(msg.contains("gave up work in the towns"), "{msg}");
    healthy(&w);
    // He is still in the car, heading home; nowhere on the route is gone.
    let ResState::Driving(t) = w.resident(mark).state.clone() else {
        panic!("{:?}", w.resident(mark).state)
    };
    assert_eq!((t.to, t.purpose), (home, Purpose::Home));
    assert!(
        t.route
            .edges
            .iter()
            .all(|e| !w.graph.edge(*e).removed
                || t.route.edges.iter().position(|x| x == e) == Some(0))
    );
    run_checked(&mut w, at(2, 14, 0));
    let r = w.resident(mark);
    assert_eq!(r.state, ResState::At(home));
    assert!(r.job.is_none() && r.seeking_work);
    assert!(r.exceptions.iter().any(|e| e.1.contains("gave up work")));
    assert_eq!(w.transport.vehicle(car).state, VehicleState::Parked(home));
    assert_eq!(w.transport.vehicle(car).commuter, None);
    assert_eq!(w.transport.cars_of(h).count(), 1, "the car is kept");
    // With no road out, the towns do not take him on again.
    run_checked(&mut w, at(4, 4, 0));
    assert!(w.resident(mark).job.is_none());
}

#[test]
fn nobody_is_left_in_the_towns_without_a_road_home() {
    let Commuter { mut w, mark, .. } = commuter(36, 400_000);
    let job_start = at(2, 0, 0) + 10 * 60 * MIN;
    run_checked(&mut w, job_start.max(at(2, 11, 0)));
    let region = w.transport.region.unwrap();
    assert_eq!(w.resident(mark).state, ResState::At(region));
    let junction = t05::road_between(&w, t05::COUNTY_JUNCTION.0, t05::COUNTY_JUNCTION.1).unwrap();
    let e = w.preview_remove_road(junction).unwrap_err();
    assert!(e.contains("no road home"), "{e}");
    assert!(w.submit(Command::RemoveRoad { road: junction }).is_err());
    healthy(&w);
}

#[test]
fn closed_for_repair_he_waits_in_the_towns_then_drives_home() {
    let Commuter {
        mut w, mark, home, ..
    } = commuter(37, 400_000);
    run_checked(&mut w, at(2, 12, 0));
    let region = w.transport.region.unwrap();
    assert_eq!(w.resident(mark).state, ResState::At(region));
    // The county junction is closed from noon until 20:00.
    let junction = t05::road_between(&w, t05::COUNTY_JUNCTION.0, t05::COUNTY_JUNCTION.1).unwrap();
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
        start: at(2, 12, 30),
        end: at(2, 20, 0),
        state: RepairState::Scheduled,
    });
    w.events.insert(
        (at(2, 12, 30), 900_000),
        ec_sim::world::Event::RepairStart { repair },
    );
    w.events.insert(
        (at(2, 20, 0), 900_001),
        ec_sim::world::Event::RepairEnd { repair },
    );
    run_checked(&mut w, at(2, 19, 0));
    let r = w.resident(mark);
    assert_eq!(r.state, ResState::At(region), "{}", r.last_note);
    assert!(
        r.last_note.starts_with("waiting in the towns"),
        "{}",
        r.last_note
    );
    run_checked(&mut w, at(2, 21, 0));
    assert_eq!(w.resident(mark).state, ResState::At(home));
    // One wait, counted once however often he tried the road (the life
    // report counts these).
    assert_eq!(w.transport.failed_drives, 1);
}

#[test]
fn when_he_dies_with_no_family_the_car_is_sold_not_removed() {
    let Commuter { mut w, mark, h, .. } = commuter(38, 400_000);
    run_checked(&mut w, at(3, 2, 30));
    let car = w.commuter_car(mark).unwrap();
    let n = w.transport.vehicles.len();
    assert!(w.pass_away(mark, "a short illness"));
    healthy(&w);
    assert_eq!(w.transport.vehicles.len(), n, "the record stays");
    let v = w.transport.vehicle(car);
    assert_eq!(v.state, VehicleState::Gone);
    assert!(v.note.starts_with("sold"), "{}", v.note);
    assert_eq!(w.transport.cars_of(h).count(), 0);
    // His post in the towns is open again.
    let job = w.transport.posts[0];
    assert!(w.jobs[job.index()].holder.is_none());
    run_checked(&mut w, at(4, 4, 0));
}

#[test]
fn a_car_left_to_family_in_the_village_is_theirs() {
    let (mut w, refs) = full_village(39);
    let home = cottage(&mut w, -30);
    let first = w.residents.len() as u32;
    // Tom's brother moves in on his own.
    w.submit(Command::InviteHousehold {
        home,
        surname: "Hartwell".into(),
        members: vec![one("Rob", 30, None)],
        kin: Some(ec_sim::settlement::KinSpec {
            member: 0,
            of: refs.parent,
            rel: Rel::Sibling,
        }),
    })
    .unwrap();
    let rob = ResidentId(first);
    let h = w.resident(rob).household;
    savings(&mut w, h, 400_000);
    run_checked(&mut w, at(3, 2, 30));
    let car = w.commuter_car(rob).expect("Rob drives to the towns");
    assert!(w.pass_away(rob, "an accident"));
    healthy(&w);
    let tom_home = w.resident(refs.parent).household;
    let v = w.transport.vehicle(car);
    assert_eq!(v.owner, tom_home);
    assert_eq!(
        v.state,
        VehicleState::Parked(w.households[tom_home.index()].home)
    );
    assert_eq!(v.commuter, None);
    run_checked(&mut w, at(4, 4, 0));
}

#[test]
fn the_towns_take_one_villager_for_every_four_homes() {
    let (mut w, _) = full_village(40);
    let mut people = Vec::new();
    for (i, x) in [-30, -60, -75, -120].iter().enumerate() {
        let home = cottage(&mut w, *x);
        let first = w.residents.len() as u32;
        w.submit(Command::InviteHousehold {
            home,
            surname: format!("Lane{i}"),
            members: vec![one("Pat", 30, None)],
            kin: None,
        })
        .unwrap();
        let rid = ResidentId(first);
        let h = w.resident(rid).household;
        savings(&mut w, h, 400_000);
        people.push(rid);
    }
    let homes = w
        .places
        .iter()
        .filter(|p| p.kind == PlaceKind::Home)
        .count();
    run_checked(&mut w, at(2, 4, 0));
    let held = people
        .iter()
        .filter(|r| w.resident(**r).job.is_some_and(|j| w.is_regional_job(j)))
        .count();
    assert!(homes.div_ceil(4) < 4, "{homes} homes");
    assert_eq!(held, homes.div_ceil(4), "{homes} homes");
    let waiting = people
        .iter()
        .filter(|r| w.resident(**r).seeking_work)
        .count();
    assert_eq!(held + waiting, 4);
}

#[test]
fn the_frozen_fixture_has_no_transport() {
    let (w, _) = build_fixture(ACCEPTANCE_SEED);
    assert!(!w.transport.enabled);
    assert!(
        !w.save_string().contains("\ntransport "),
        "no transport chunk"
    );
}

#[test]
fn a_month_of_commuting_keeps_cars_people_and_books_real() {
    let Commuter { mut w, mark, h, .. } = commuter(41, 400_000);
    let mut drives = 0;
    let mut was_driving = false;
    while w.tick < at(29, 0, 0) {
        let t = w.tick + 5 * MIN;
        w.run_until(t);
        let d = matches!(w.resident(mark).state, ResState::Driving(_));
        if d && !was_driving {
            drives += 1;
        }
        was_driving = d;
        if w.tick % (6 * 60 * MIN) == 0 {
            healthy(&w);
        }
    }
    healthy(&w);
    // Four weeks of five working days, there and back.
    assert!(drives >= 36, "{drives} drives");
    let car = w.commuter_car(mark).unwrap();
    let km = w.transport.vehicle(car).driven_m / 1000;
    assert!(km >= 36 * 15, "{km} km");
    assert!(w.households[h.index()].cash_p > 0);
    let _ = TICKS_PER_DAY;
}

/// Review finding: a commuting single parent on a 10:00-18:00 shift leaves
/// work early to collect from the after-school club, and the plan allows for
/// driving home first and walking to the school from there.
#[test]
fn a_commuting_parent_who_leaves_early_reaches_the_club_in_time() {
    let (mut w, _) = full_village(42);
    let home = cottage(&mut w, -30);
    let first = w.residents.len() as u32;
    w.submit(Command::InviteHousehold {
        home,
        surname: "Lane".into(),
        members: vec![one("Mark", 35, None), one("Poppy", 7, None)],
        kin: None,
    })
    .unwrap();
    let (mark, poppy) = (ResidentId(first), ResidentId(first + 1));
    let h = w.resident(mark).household;
    savings(&mut w, h, 400_000);
    run_checked(&mut w, at(1, 12, 0));
    let job = w.resident(mark).job.expect("a post in the towns");
    assert!(w.is_regional_job(job));
    // A late shift, every weekday, from tomorrow's plans on.
    let j = &mut w.jobs[job.index()];
    j.start_tod = 10 * 60 * MIN;
    j.end_tod = 18 * 60 * MIN;
    j.days = 0b001_1111;
    let day = (2..9).find(|d| ec_sim::daily::weekday(*d) < 5).unwrap();
    run_checked(&mut w, at(day, 15, 0));
    let school = w.resident(poppy).school.expect("at school");
    let mut reached = None;
    while w.tick < at(day, 19, 0) {
        let t = w.tick + 1;
        w.run_until(t);
        if reached.is_none() && w.resident(mark).state == ResState::At(school) {
            reached = Some(w.tick);
        }
    }
    let reached = reached.expect("he collects her");
    assert!(
        reached <= at(day, 17, 30),
        "reached the club at {}",
        fmt_tick(reached)
    );
    assert_eq!(w.resident(poppy).state, ResState::At(home));
    healthy(&w);
}
