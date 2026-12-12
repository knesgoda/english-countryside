//! T-19 simulation QA: the report's checks, and the problems the long runs
//! found, each pinned where it was found.

use ec_sim::brookside::BROOKSIDE_SEED;
use ec_sim::model::*;
use ec_sim::t19::{self, SEEDS, WATCH_YEAR};
use ec_sim_core::time::at;

#[test]
fn the_t19_report_passes() {
    let rep = t19::run();
    let failed: Vec<String> = rep
        .checks
        .iter()
        .filter(|c| !c.pass)
        .map(|c| format!("{}: {}", c.name, c.detail))
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
    let md = t19::markdown(&rep, "test", "0s");
    assert!(md.contains(&format!(
        "Checks: {} of {}",
        rep.checks.len(),
        rep.checks.len()
    )));
    assert!(!rep.year.save.is_empty());
}

/// Seed 0xEC19_1001: a lone mother is the village's only carter (06:30
/// shift) and her daughter's grandfather takes the girl to school. He used
/// to come at 08:15, so she stayed home every working day and no crate
/// reached the shops for the whole first year.
#[test]
fn a_relative_comes_before_a_lone_parent_leaves_for_work() {
    let mut w = t19::hamlet(SEEDS[0]).w;
    w.run_until(at(3, 20, 0));
    let carter = w
        .residents
        .iter()
        .find(|r| r.name == "Winifred Vowles")
        .expect("the carter");
    let stayed: Vec<&(u64, String)> = carter
        .exceptions
        .iter()
        .filter(|e| e.0 >= at(3, 0, 0) && e.1.contains("stayed with"))
        .collect();
    assert!(stayed.is_empty(), "{stayed:?}");
    let crates = w
        .ledger
        .iter()
        .filter(|e| e.ledger == Ledger::Stock && e.reason == "delivery" && e.tick >= at(3, 0, 0))
        .count();
    assert!(crates > 0, "no crate reached a shop on day 3");
}

/// Seed 0xEC19_1002: a man living alone spent a week in hospital in the
/// towns and was counted hungry at home every day.
#[test]
fn nobody_in_hospital_goes_hungry_at_home() {
    let mut w = t19::hamlet(SEEDS[1]).w;
    let mut patient_days = 0;
    for d in 60..=75 {
        w.run_until(at(d, 23, 0));
        for r in w
            .residents
            .iter()
            .filter(|r| matches!(r.state, ResState::Patient { .. } | ResState::Care { .. }))
        {
            patient_days += 1;
            assert!(
                !r.today.went_hungry,
                "day {d}: {} in hospital, hungry",
                r.name
            );
        }
    }
    assert!(patient_days >= 5, "only {patient_days} patient-days seen");
}

/// Seed 0xEC19_1004: a mother would not leave her three-year-old brother
/// with her own partner at home to fetch her son, who was left at school
/// overnight.
#[test]
fn an_adult_who_lives_in_the_home_can_mind_a_visiting_child() {
    let mut w = t19::hamlet(SEEDS[3]).w;
    for d in 290..=306 {
        w.run_until(at(d, 0, 0));
        let v = w.check_invariants();
        assert!(v.is_empty(), "day {d}: {v:?}");
    }
}

/// The base hamlet: a parent on the pub's late shift never shopped, and
/// commuters by bus home after the village shop shut had no way to buy
/// food on a working day. Its watched year, before the burst main, is all
/// but free of hunger, and households with no car buy food in the towns.
#[test]
fn the_hamlet_is_fed_and_bus_commuters_shop_in_the_towns() {
    let mut w = t19::hamlet(BROOKSIDE_SEED).w;
    let y0 = (WATCH_YEAR - 1) * 28 + 1;
    w.run_until(at(y0, 0, 0));
    let from = w.ledger.len();
    let mut hungry = 0;
    for d in y0..t19::BURST_DAY {
        w.run_until(at(d, 23, 0));
        hungry += t19::sample(&w).hungry;
    }
    assert!(hungry <= 5, "{hungry} hungry person-days");
    let carless_in_towns = w.ledger[from..]
        .iter()
        .filter(|e| e.ledger == Ledger::Stock && e.reason == "bought in the towns")
        .filter_map(|e| match e.to {
            Account::Pantry(h) => Some(h),
            _ => None,
        })
        .filter(|h| w.transport.cars_of(*h).next().is_none())
        .count();
    assert!(
        carless_in_towns > 0,
        "no household without a car shopped in the towns"
    );
}

/// The same seed gives the same ten years.
#[test]
fn a_long_run_is_deterministic() {
    let a = t19::long_run(SEEDS[2], 2);
    let b = t19::long_run(SEEDS[2], 2);
    assert_eq!(a.hash, b.hash);
    assert_eq!(a.years.len(), 2);
}
