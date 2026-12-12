//! Heritage part 2: calendar years, eras and money of the day (SYS-15
//! schema, G1 decision 1).

use ec_sim::content;
use ec_sim::eras::*;
use ec_sim::eras_report::{books_hash, village_world};
use ec_sim::world::{Command, World};
use ec_sim_core::time::at;
use ec_sim_folk::life::YEAR_DAYS;
use ec_sim_geography::junction::CrossingKind;

#[test]
fn every_definition_has_an_era_and_all_exist_today() {
    let defs = definitions();
    assert_eq!(
        defs.len(),
        content::catalogue().len() + OTHER_DEFINITIONS.len()
    );
    for d in &defs {
        assert!((1066..=BASE_YEAR).contains(&d.from), "{d:?}");
        assert!(!d.note.is_empty(), "{d:?}");
        assert!(available_in(d.id, BASE_YEAR, EraMode::Historical).is_ok());
    }
    let (year, newest) = earliest_start();
    assert_eq!(year, 2016);
    assert!(newest.iter().any(|t| t.id == "inst.flood_re"));
    assert_eq!(era_of(1066).name, "Norman");
    assert_eq!(era_of(1914).name, "First World War");
    assert_eq!(era_of(1979).name, "contemporary");
}

#[test]
fn money_of_the_year_rounds_both_ways_and_keeps_2026_prices() {
    assert_eq!(of_year(0, 1995), 0);
    assert_eq!(of_year(300, 1995), 142);
    assert_eq!(of_year(-300, 1995), -142);
    assert_eq!(of_year(1_000_000, 2026), 1_000_000);
    assert_eq!(of_year(1_000_000, 2050), 1_000_000);
    // No index before 1988: the amount stands.
    assert_eq!(of_year(500, 1950), 500);
    assert_eq!(buys_in_base(100, 1988), 287);
}

#[test]
fn no_calendar_by_default_and_none_saved() {
    let w = World::blank(7);
    assert!(!w.calendar.on);
    assert_eq!(w.date_label(1), "Spring, year 1");
    assert_eq!(w.year_label(0), "year 1");
    assert!(!w.save_string().contains("calendar"));
}

#[test]
fn a_calendar_survives_a_save_and_cannot_be_redated() {
    let mut w = village_world(Some((2019, EraMode::Historical)));
    w.run_until(at(YEAR_DAYS + 3, 9, 0));
    assert_eq!(w.calendar_year(), Some(2020));
    let back = World::load_string(&w.save_string()).unwrap();
    assert_eq!(back.calendar, w.calendar);
    assert_eq!(back.state_hash(), w.state_hash());
    assert!(w
        .submit(Command::SetCalendar {
            start_year: 2018,
            mode: EraMode::Historical
        })
        .is_err());
    // Locking holds the year; time goes on.
    w.submit(Command::SetCalendar {
        start_year: 2019,
        mode: EraMode::Locked,
    })
    .unwrap();
    w.run_until(at(2 * YEAR_DAYS + 3, 9, 0));
    assert_eq!(w.calendar_year(), Some(2021));
    assert_eq!(w.calendar.lock_year, 2020);
}

#[test]
fn nothing_before_its_time_unless_relaxed() {
    let mut w = village_world(Some((2026, EraMode::Historical)));
    // A test year: the calendar itself cannot start this early yet.
    w.calendar.start_year = 1950;
    let x = w
        .junctions
        .crossings
        .iter()
        .find(|x| !x.removed)
        .map(|x| x.id)
        .unwrap();
    let zebra = Command::SetCrossing {
        crossing: x,
        kind: CrossingKind::Zebra,
    };
    let e = w.submit(zebra.clone()).unwrap_err();
    assert!(e.contains("1951"), "{e}");
    assert!(w.journal.last().is_some_and(|j| !j.accepted));
    // A year on, zebra crossings have come in.
    w.calendar.start_year = 1951;
    assert!(w.submit(zebra.clone()).is_ok());
    w.calendar.start_year = 1950;
    w.calendar.mode = EraMode::Relaxed;
    assert!(w.available_now("crossing.signal").is_ok());
}

#[test]
fn the_books_do_not_depend_on_the_year() {
    let mut a = village_world(None);
    let mut b = village_world(Some((2001, EraMode::Relaxed)));
    a.run_until(at(10, 12, 0));
    b.run_until(at(10, 12, 0));
    assert_eq!(books_hash(&a), books_hash(&b));
    // The words differ: a price in 2001 money.
    let p = b.shops[0].price_p;
    assert_eq!(b.money_of_day(p), ec_sim::economy::money(of_year(p, 2001)));
    assert_ne!(b.money_of_day(p), a.money_of_day(p));
}
