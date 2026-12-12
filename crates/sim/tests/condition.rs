//! Heritage, SYS-14 part 1: building history and condition.

use ec_sim::condition::*;
use ec_sim::condition_report::{condition_world, condition_world_in, Start};
use ec_sim::eras_report::village_world;
use ec_sim::model::*;
use ec_sim::works::WorksMode;
use ec_sim::world::{Command, Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, day_of, TICKS_PER_DAY};
use ec_sim_folk::life::{day_of_year, YEAR_DAYS};

fn upkeep_paid(w: &World) -> i64 {
    w.ledger
        .iter()
        .filter(|e| e.ledger == Ledger::Money && e.reason.starts_with("upkeep: "))
        .map(|e| e.amount)
        .sum()
}

/// The part that comes due first among buildings `keep` picks, as
/// (record index, part index, due tick).
fn first_due(
    w: &World,
    keep: impl Fn(&Record) -> bool,
    part: impl Fn(Part) -> bool,
) -> (usize, usize, i64) {
    let mut best = None;
    for (i, r) in w.condition.records.iter().enumerate() {
        if !keep(r) {
            continue;
        }
        for (j, f) in r.parts.iter().enumerate() {
            if part(f.part) && best.is_none_or(|(_, _, d)| f.due_at() < d) {
                best = Some((i, j, f.due_at()));
            }
        }
    }
    best.expect("a part")
}

/// The first survey at or after tick `t`, and a little after it.
fn after_survey(t: i64) -> u64 {
    let t = t.max(0) as u64;
    let day = day_of(t);
    let survey = (day - 1) * TICKS_PER_DAY + SURVEY_AT;
    if t < survey {
        survey + 60
    } else {
        survey + TICKS_PER_DAY + 60
    }
}

#[test]
fn off_by_default_and_nothing_saved() {
    let w = village_world(None);
    assert!(!w.condition.on);
    assert!(w.condition.records.is_empty());
    assert!(!w.save_string().contains("\ncondition"));
    assert!(w.record_lines(BuildingId(1)).is_empty());
    assert!(w.condition_lines().is_empty());
}

#[test]
fn every_building_is_on_record_from_the_day_it_goes_up() {
    let mut w = condition_world(Start::New, WorksMode::Management, true);
    // The gateway at the edge of the map is not a building anyone keeps.
    assert_eq!(w.condition.records.len(), w.buildings.len() - 1);
    assert!(w.condition_record(BuildingId(0)).is_none());
    for r in &w.condition.records {
        assert!(r.built.is_some());
        assert!(r
            .parts
            .iter()
            .all(|f| f.age(w.tick) <= 0 || f.installed == r.began as i64));
        assert_eq!(r.original_pm(), 1000);
    }
    let school = w
        .buildings
        .iter()
        .find(|b| b.name.starts_with("Village school"))
        .unwrap()
        .id;
    assert_eq!(w.condition_record(school).unwrap().builder, Builder::Parish);
    assert_eq!(
        w.condition_record(BuildingId(1)).unwrap().builder,
        Builder::Others
    );
    // A bus stop is on record too, with nothing to keep up.
    w.submit(Command::PlaceBuilding {
        def: "ec.bus_stop".into(),
        front: ec_sim_core::PosMm::new(285_000, 6_000, 0),
        rot: 0,
    })
    .unwrap();
    let stop = BuildingId(w.buildings.len() as u32 - 1);
    let r = w.condition_record(stop).expect("bus stop record");
    assert!(r.parts.is_empty());
    assert_eq!(r.built, Some(w.tick));
    assert!(w.record_lines(stop)[0].starts_with("Built Spring 2026 by the parish"));
}

#[test]
fn a_part_is_replaced_the_night_it_comes_due_and_the_owner_pays() {
    let mut w = condition_world(Start::Found, WorksMode::Management, true);
    let (i, j, due) = first_due(&w, |r| r.parts.len() == 7 && r.building.0 <= 20, |_| true);
    let b = w.condition.records[i].building;
    assert_eq!(w.keeper_of(b), Keeper::Parish);
    let f = w.condition.records[i].parts[j].clone();
    let bill = (f.price_p + YEAR_SHARE / 2) / YEAR_SHARE;
    // Just before the survey that finds it due: not yet done.
    let t = after_survey(due);
    w.run_until(t - 120);
    assert_eq!(w.condition.records[i].parts[j].replaced, 0);
    let paid0 = upkeep_paid(&w);
    let parish0 = w.finance.parish.cash_p;
    w.run_until(t);
    let x = &w.condition.records[i].parts[j];
    assert_eq!(x.replaced, 1, "{:?} replaced", f.part);
    assert!(!x.original);
    assert_eq!(x.age(w.tick), 60);
    assert_eq!(upkeep_paid(&w) - paid0, bill);
    assert!(parish0 - w.finance.parish.cash_p >= bill);
    let last = w.condition.records[i].history.last().unwrap();
    assert_eq!(last.text, f.part.job());
    assert_eq!(
        (last.job_p, last.paid_p, last.by.as_str()),
        (f.price_p, bill, "the parish")
    );
    assert!(w.check_invariants().is_empty());
}

#[test]
fn with_no_parish_repairs_a_home_waits_then_goes_damp_and_people_feel_it() {
    let mut w = condition_world(Start::Found, WorksMode::Management, false);
    // A cottage whose roof, walls or windows come due first.
    let (i, j, due) = first_due(
        &w,
        |r| r.parts.len() == 7 && r.building.0 <= 20,
        Part::keeps_dry,
    );
    let b = w.condition.records[i].building;
    let home = w.places.iter().find(|p| p.building == b).unwrap().id;
    w.run_until(after_survey(due));
    let f = &w.condition.records[i].parts[j];
    assert!(f.waiting.is_some(), "waiting");
    assert!(w.condition.records[i]
        .history
        .last()
        .unwrap()
        .text
        .contains("the parish is paying for no repairs"));
    assert!(!w.home_trouble(home).0, "not damp yet");
    // A year past its life: damp, and those who live there feel it at
    // their next morning's planning.
    w.run_until((due + FAIL_AFTER) as u64 + TICKS_PER_DAY + 12 * 3600);
    assert!(w.home_trouble(home).0, "damp");
    let hh = w
        .households
        .iter()
        .find(|h| h.home == home && !h.members.is_empty());
    if let Some(hh) = hh {
        let r = &w.residents[hh.members[0].index()];
        assert!(
            r.factors
                .iter()
                .any(|x| x.kind == FactorKind::Housing && x.score <= DAMP_SCORE),
            "{:?}",
            r.factors
        );
    }
    // The parish pays again: done at the next survey.
    w.submit(Command::SetBuildingCondition {
        on: true,
        parish_repairs: true,
    })
    .unwrap();
    w.run_until(after_survey(w.tick as i64));
    assert!(w.condition.records[i].parts[j].waiting.is_none());
    assert!(!w.home_trouble(home).0, "dry again");
    assert!(w.condition.records[i]
        .history
        .iter()
        .any(|e| e.text.contains("after waiting a year") || e.text.contains("after waiting 1")));
}

#[test]
fn a_failing_boiler_makes_a_home_cold_only_on_days_that_need_heating() {
    let warm: Vec<u64> = (1..=YEAR_DAYS).filter(|d| !heating_day(*d)).collect();
    assert!(!warm.is_empty() && warm.len() < 10, "{warm:?}");
    assert!(heating_day(1) && heating_day(YEAR_DAYS));
    let mut w = condition_world(Start::Found, WorksMode::Management, false);
    let (i, j, due) = first_due(
        &w,
        |r| r.parts.len() == 7 && r.building.0 <= 20,
        |p| p == Part::Boiler,
    );
    let b = w.condition.records[i].building;
    let home = w.places.iter().find(|p| p.building == b).unwrap().id;
    let failing = (due + FAIL_AFTER) as u64 + 60;
    // The first warm day and the first cold day after it fails.
    let mut day = day_of(failing) + 1;
    while heating_day(day) {
        day += 1;
    }
    w.run_until(at(day, 12, 0));
    assert!(w.condition.records[i].parts[j].failing(w.tick));
    assert!(!w.home_trouble(home).1, "warm day {}", day_of_year(day));
    while !heating_day(day) {
        day += 1;
    }
    w.run_until(at(day, 12, 0));
    assert!(w.home_trouble(home).1, "cold day {}", day_of_year(day));
}

#[test]
fn the_night_survey_is_not_doubled_by_turning_records_off_and_on() {
    let mut w = condition_world(Start::Found, WorksMode::Management, true);
    let pending = |w: &World| {
        w.events
            .values()
            .filter(|e| matches!(e, Event::Upkeep { .. }))
            .count()
    };
    assert_eq!(pending(&w), 1);
    w.submit(Command::SetBuildingCondition {
        on: false,
        parish_repairs: true,
    })
    .unwrap();
    w.submit(Command::SetBuildingCondition {
        on: true,
        parish_repairs: true,
    })
    .unwrap();
    assert_eq!(pending(&w), 1);
    w.run_until(w.tick + 3 * TICKS_PER_DAY);
    assert_eq!(pending(&w), 1);
    // Off: the survey stops at its next night.
    w.submit(Command::SetBuildingCondition {
        on: false,
        parish_repairs: true,
    })
    .unwrap();
    w.run_until(w.tick + 2 * TICKS_PER_DAY);
    assert_eq!(pending(&w), 0);
    assert!(w.condition.next.is_none());
}

#[test]
fn a_job_reads_in_the_money_of_its_year() {
    let mut w = condition_world_in(2016, Start::Found, WorksMode::Management, true);
    let (i, j, due) = first_due(&w, |r| r.parts.len() == 7 && r.building.0 <= 20, |_| true);
    w.run_until(after_survey(due));
    let e = w.condition.records[i].history.last().unwrap().clone();
    assert!(e.paid_p > 0 && e.at == w.condition.records[i].parts[j].installed as u64);
    let b = w.condition.records[i].building;
    let line = w
        .record_lines(b)
        .into_iter()
        .find(|l| l.contains(&e.text) && l.contains(" job;"))
        .unwrap();
    let then = w.money_at(e.paid_p, e.at);
    assert!(line.contains(&then), "{line} / {then}");
    // In 2016 money, less than the 2026 pence on the books.
    assert_ne!(then, ec_sim::economy::money(e.paid_p));
}

#[test]
fn flood_repairs_leave_a_new_kitchen_and_new_wiring() {
    let p = ec_sim::brookside::village();
    let mut w = p.w;
    w.submit(Command::SetBuildingCondition {
        on: true,
        parish_repairs: true,
    })
    .unwrap();
    let home = w
        .places
        .iter()
        .find(|x| x.kind == PlaceKind::Home)
        .unwrap()
        .id;
    let b = w.place(home).building;
    w.run_until(at(p.day, 11, 0));
    let before = w.condition_record(b).unwrap().clone();
    w.flood_place_now(home, 450);
    assert!(w
        .condition_record(b)
        .unwrap()
        .history
        .iter()
        .any(|e| e.text.contains("flooded, 45 cm over the floor")));
    while !w.damage.wet.iter().all(|x| x.done) {
        w.run_until(w.tick + TICKS_PER_DAY / 4);
    }
    let r = w.condition_record(b).unwrap();
    for part in [Part::Kitchen, Part::Wiring] {
        let f = r.part(part).unwrap();
        assert_eq!(f.replaced, 1, "{part:?}");
        assert!(f.installed > before.part(part).unwrap().installed);
    }
    assert_eq!(r.part(Part::Roof), before.part(Part::Roof));
    assert!(r
        .history
        .last()
        .unwrap()
        .text
        .contains("flood repairs finished: new kitchen and wiring"));
}

#[test]
fn records_survive_a_save_and_the_run_goes_on_the_same() {
    let mut a = condition_world(Start::Found, WorksMode::Management, true);
    a.run_until(at(2 * YEAR_DAYS + 3, 12, 0));
    let mut b = World::load_string(&a.save_string()).unwrap();
    assert_eq!(a.condition, b.condition);
    let end = at(4 * YEAR_DAYS, 12, 0);
    a.run_until(end);
    b.run_until(end);
    assert_eq!(a.state_hash(), b.state_hash());
    assert_eq!(a.condition, b.condition);
    assert!(a.condition.total.jobs > 0);
}

#[test]
fn a_flood_in_both_homes_of_a_pair_renews_the_shared_parts_once() {
    let lane = ec_sim::t09e::lane_world();
    let mut w = lane.w;
    let pair = lane.buildings[1];
    w.submit(Command::SetBuildingCondition {
        on: true,
        parish_repairs: true,
    })
    .unwrap();
    let homes: Vec<PlaceId> = ec_sim::t09e::places_of(&w, pair)
        .into_iter()
        .filter(|&p| w.place(p).kind == PlaceKind::Home)
        .collect();
    assert_eq!(homes.len(), 2, "a pair of terraced houses");
    w.run_until(w.tick + TICKS_PER_DAY / 2);
    let before = w.condition_record(pair).unwrap().clone();
    for &h in &homes {
        w.flood_place_now(h, 450);
    }
    while !w.damage.wet.iter().all(|x| x.done) {
        w.run_until(w.tick + TICKS_PER_DAY / 4);
    }
    let r = w.condition_record(pair).unwrap();
    for part in [Part::Kitchen, Part::Wiring] {
        assert_eq!(
            r.part(part).unwrap().replaced,
            before.part(part).unwrap().replaced + 1,
            "{part:?} renewed once for one flood"
        );
    }
    let jobs = r
        .history
        .iter()
        .filter(|e| e.text.starts_with("flood repairs finished"))
        .count();
    assert_eq!(jobs, 1, "one repair job for the building");
    // Each home's flooding is still on the record.
    let floods = r
        .history
        .iter()
        .filter(|e| e.text.contains("flooded, 45 cm over the floor"))
        .count();
    assert_eq!(floods, 2);
}
