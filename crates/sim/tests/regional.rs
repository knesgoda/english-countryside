//! Section 25: the regional economy, part 1 (G1 decisions 5, 7, 9).

use ec_sim::model::*;
use ec_sim::regional::*;
use ec_sim::regional_report::{hamlet, village, REGIONAL_SEED};
use ec_sim::world::{Command, World};
use ec_sim_core::time::{at, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::SimRng;

fn built(seed: u64, cmds: Vec<Command>, on: bool) -> World {
    let mut w = World::blank(seed);
    w.run_until(at(1, 8, 0));
    for c in cmds {
        w.submit(c).unwrap();
    }
    if on {
        w.submit(Command::SetRegionalEconomy { on: true }).unwrap();
    }
    w
}

#[test]
fn off_by_default_and_nobody_comes_uninvited() {
    let mut w = built(REGIONAL_SEED, village(), false);
    assert_eq!(w.regional, Regional::default());
    assert!(!w.settlement.enabled);
    w.run_until(at(1, 14, 0));
    assert_eq!(w.population(), 0);
    assert!(!w.save_string().contains("\nregional"));
    assert!(w.regional_lines().is_empty());
}

#[test]
fn switched_on_households_arrive_on_their_own_at_the_boundary() {
    let mut w = built(REGIONAL_SEED, village(), true);
    assert!(w.settlement.enabled, "switching it on welcomes newcomers");
    let gw = w.gateway_place().unwrap();
    let mut seen = 0;
    let mut drove = 0;
    while w.tick < at(1, 12, 0) {
        w.run_until(w.tick + 1);
        for r in &w.residents[seen..] {
            match &r.state {
                ResState::Walking(t) => assert_eq!(t.from, gw, "{} walks from the boundary", r.id),
                ResState::Driving(t) => {
                    assert!(w.is_region(t.from), "{} drives in from the towns", r.id);
                    drove += 1;
                }
                s => panic!("{} first seen {s:?}", r.id),
            }
        }
        seen = w.residents.len();
    }
    assert!(w.regional.book.households >= 6, "{:?}", w.regional.book);
    assert!(drove > 0);
    assert!(w.check_invariants().is_empty());
}

#[test]
fn an_empty_home_waits_the_gap_between_tenants() {
    let mut w = built(REGIONAL_SEED, village(), true);
    w.run_until(at(1, 16, 0));
    assert!(w.vacant_homes().is_empty(), "every new home taken");
    let (home, members) = w
        .households
        .iter()
        .filter(|h| !h.members.is_empty())
        .min_by_key(|h| (h.members.len(), h.id))
        .map(|h| (h.home, h.members.clone()))
        .unwrap();
    for r in members {
        w.pass_away(r, "test");
    }
    let empty_at = w.tick;
    let lived = |w: &World| {
        w.households
            .iter()
            .any(|h| h.home == home && !h.members.is_empty())
    };
    w.run_until(empty_at + REGIONAL_VOID - TICKS_PER_MINUTE);
    assert!(!lived(&w), "not let before the gap is over");
    assert!(w
        .settlement
        .last_block
        .as_deref()
        .is_some_and(|b| b.contains("between tenants")));
    w.run_until(empty_at + REGIONAL_VOID + 41 * TICKS_PER_MINUTE);
    assert!(lived(&w), "let once it is over");
    assert_eq!(w.regional.book.relets, 1);
}

#[test]
fn with_no_work_in_reach_only_retired_people_come() {
    let mut w = built(REGIONAL_SEED ^ 1, hamlet(), true);
    w.run_until(at(2, 12, 0));
    assert!(!w.households.is_empty());
    for h in &w.households {
        for m in &h.members {
            let a = w.resident(*m).age;
            assert!(!is_adult(a) || is_retired(a), "{} is {a}", m);
        }
    }
    assert_eq!(w.transport.vehicles.len(), 0, "no road for a car");
    assert!(w
        .regional_lines()
        .iter()
        .any(|l| l.starts_with("Only retired people")));
}

#[test]
fn arriving_cars_are_driven_home_and_newcomers_start_work_the_next_day() {
    let mut w = built(REGIONAL_SEED, village(), true);
    w.run_until(at(1, 18, 0));
    let brought: Vec<&Vehicle> = w
        .transport
        .vehicles
        .iter()
        .filter(|v| v.note == "came with the household")
        .collect();
    assert!(!brought.is_empty());
    for v in brought {
        let h = &w.households[v.owner.index()];
        assert_eq!(v.state, VehicleState::Parked(h.home), "{}", v.id);
        let adults = h
            .members
            .iter()
            .filter(|m| is_adult(w.resident(**m).age))
            .count();
        assert!(w.transport.cars_of(h.id).count() <= adults);
    }
    // Moving day: nobody who arrived today has a job yet.
    assert!(
        w.residents.iter().all(|r| r.job.is_none()),
        "work from the next day"
    );
    w.run_until(at(3, 12, 0));
    assert!(w.residents.iter().any(|r| r.job.is_some()));
}

#[test]
fn savings_and_cars_follow_their_bands() {
    let mut rng = SimRng::stream(1, "t", 0);
    for _ in 0..5000 {
        let s = draw_savings(&mut rng, false);
        assert!((0..=5_000_000).contains(&s) && s % 100 == 0, "{s}");
        let s = draw_savings(&mut rng, true);
        assert!((0..=5_000_000).contains(&s) && s % 100 == 0, "{s}");
        assert!(draw_cars(&mut rng) <= 2);
    }
    let sum = |b: &[(u64, i64, i64)]| b.iter().map(|x| x.0).sum::<u64>();
    assert_eq!(sum(&SAVINGS_WORKING), 100);
    assert_eq!(sum(&SAVINGS_RETIRED), 100);
    assert_eq!(CARS.iter().map(|x| x.0).sum::<u64>(), 100);
    // 4.55% a day is 27.8% over a villager quarter.
    let p = JOB_FIND_PER_10K as f64 / 10_000.0;
    let q = 1.0 - (1.0 - p).powi(QUARTER_DAYS as i32);
    assert!((q - 0.278).abs() < 0.002, "{q}");
    assert_eq!(REGIONAL_VOID / TICKS_PER_HOUR, 44);
}

#[test]
fn regional_economy_survives_a_save_and_a_replay() {
    let mut w = built(REGIONAL_SEED, village(), true);
    w.run_until(at(3, 10, 0));
    let back = World::load_string(&w.save_string()).expect("load");
    assert_eq!(back.regional, w.regional);
    assert_eq!(back.state_hash(), w.state_hash());
    let mut again = World::blank(REGIONAL_SEED);
    for j in &w.journal {
        again.run_until(j.tick);
        let _ = again.submit(j.command.clone());
    }
    again.run_until(w.tick);
    assert_eq!(again.state_hash(), w.state_hash());
}

#[test]
fn the_regional_economy_needs_the_village_accounts() {
    let (mut g0, _) = ec_sim::fixture::build(ec_sim::fixture::ACCEPTANCE_SEED);
    let r = g0.submit(Command::SetRegionalEconomy { on: true });
    assert!(r.unwrap_err().contains("keeps no accounts"));
    assert_eq!(g0.regional, Regional::default());
    // The refusal is journaled, nothing else changes.
    assert!(g0.journal.last().is_some_and(|j| !j.accepted));
}

/// Codex review on PR #27: a household that came with a car and has no
/// commuter for it can drive to the towns' practice, so its adults are
/// not told "no car, no bus".
#[test]
fn a_car_that_came_with_the_household_takes_them_to_the_towns_gp() {
    use ec_sim::health::Practice;
    use ec_sim_core::ids::ResidentId;
    let mut w = built(REGIONAL_SEED, village(), false);
    w.submit(Command::SetHealthcare { on: true }).unwrap();
    w.submit(Command::SetRegionalEconomy { on: true }).unwrap();
    assert!(!w.bus.enabled, "no bus in this village");
    w.run_until(at(3, 12, 0));
    let spare = |w: &World, r: &Resident| {
        is_adult(r.age)
            && r.state != ResState::Gone
            && w.commuter_car(r.id).is_none()
            && w.transport
                .cars_of(r.household)
                .any(|v| v.commuter.is_none())
    };
    let with_car: Vec<ResidentId> = w
        .residents
        .iter()
        .filter(|r| spare(&w, r))
        .map(|r| r.id)
        .collect();
    assert!(
        !with_car.is_empty(),
        "some adults have a household car to hand"
    );
    for r in &with_car {
        assert_eq!(w.practice_of(*r), Ok(Practice::Towns), "{r}");
    }
    w.run_until(at(20, 23, 0));
    let drove: Vec<_> = w
        .health
        .done
        .iter()
        .filter(|q| with_car.contains(&q.who))
        .filter(|q| matches!(q.state, ec_sim::health::ReqState::Seen { at, .. } if w.is_region(at)))
        .collect();
    assert!(!drove.is_empty(), "someone drove to the towns' practice");
    for q in w.health.open.iter().chain(w.health.done.iter()) {
        if with_car.contains(&q.who) {
            assert!(
                !q.why.contains("no way to the towns"),
                "{}: {}",
                q.who,
                q.why
            );
        }
    }
    assert!(w.check_invariants().is_empty());
}
