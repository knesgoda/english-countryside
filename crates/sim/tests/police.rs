//! Who was at fault, arrest and the seized car (SYS-27 COL-04, T-31 G2
//! part 2).

use ec_sim::emergency::Hurt;
use ec_sim::model::*;
use ec_sim::police::{decide, stop_mm, Evidence, Finding, Outcome, Rules, Seized, LIMIT_MM_S};
use ec_sim::t31g2b;
use ec_sim::*;
use ec_sim_core::time::TICKS_PER_HOUR;

#[test]
fn t31_g2b_every_check_passes() {
    let rep = t31g2b::report(ec_sim::t31g2::SEED);
    let failed: Vec<String> = rep
        .checks
        .iter()
        .filter(|c| !c.pass)
        .map(|c| format!("{}: {}", c.name, c.detail))
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
    assert_eq!(rep.checks.len(), 14);
}

/// One second to react, then the hardest braking: about 27 m from 30 mph
/// and 51 m from 45 (the Highway Code gives 23 m at 30 mph, 36 m at 40
/// and 53 m at 50, with a shorter reaction).
#[test]
fn stopping_distances_are_about_right() {
    assert_eq!((stop_mm(LIMIT_MM_S) + 500) / 1000, 27);
    assert_eq!((stop_mm(t31g2b::FAST_MM_S) + 500) / 1000, 51);
}

/// A save from Section 14 (someone killed, the police on their way) loads
/// with no police record and runs on: the police finish without deciding
/// anything (no evidence was taken), and the scene clears.
#[test]
fn a_save_from_before_the_police_decided_anything_runs_on() {
    let s = include_str!("fixtures/v3_s14_killed.ecsave");
    let mut w = World::load_string(s).unwrap();
    assert!(w.police.investigations.is_empty());
    assert!(!w.save_string().lines().any(|l| l.starts_with("police ")));
    let t = w.tick + 3 * TICKS_PER_HOUR;
    w.run_until(t);
    assert!(w.emergency.cases[0].scene.cleared.is_some());
    assert!(w.police.investigations.is_empty());
    let v = w.check_invariants();
    assert!(v.is_empty(), "{v:?}");
}

fn evidence(actor: ec_sim::model::Actor, hurt: Hurt, mm_s: i64, gap_m: i64) -> Evidence {
    Evidence {
        incident: ec_sim_core::ids::IncidentId(0),
        actor,
        hurt,
        speed_mm_s: mm_s,
        impact_mm_s: mm_s,
        braked: true,
        looking: true,
        gap_mm: Some(gap_m * 1000),
        doing: "stepped out".into(),
        place: "Road 1".into(),
    }
}

/// Each impact is judged on its own evidence: a dog hit at 45 mph from
/// far enough away to have stopped at the limit, and a person who stepped
/// out 5 m ahead in the same collision and was killed. The driver caused
/// the dog's death, not the person's: reported for speeding, not
/// arrested for causing death. The other way round it is an arrest.
#[test]
fn a_death_counts_against_the_driver_only_if_that_impact_was_their_fault() {
    use ec_sim::model::Actor;
    use ec_sim_core::ids::{DogId, ResidentId};
    let r = Rules::default();
    let fast = t31g2b::FAST_MM_S;
    let dog_at_fault = evidence(Actor::Dog(DogId(0)), Hurt::Fatal, fast, 45);
    let person_unavoidable = evidence(Actor::Resident(ResidentId(0)), Hurt::Fatal, fast, 5);
    let d = decide(
        &r,
        LIMIT_MM_S,
        &[dog_at_fault.clone(), person_unavoidable.clone()],
        true,
    );
    assert_eq!(d.finding, Finding::Speed);
    assert_eq!(d.lead, 0);
    assert_eq!(d.outcome, Outcome::Reported);
    assert_eq!(d.offence, "speeding (45 mph in a 30 limit)");

    let person_at_fault = evidence(Actor::Resident(ResidentId(0)), Hurt::Fatal, fast, 45);
    let dog_unavoidable = evidence(Actor::Dog(DogId(0)), Hurt::Fatal, fast, 5);
    let d = decide(&r, LIMIT_MM_S, &[dog_unavoidable, person_at_fault], true);
    assert_eq!(d.lead, 1);
    assert_eq!(d.outcome, Outcome::Arrested);
    assert_eq!(d.offence, "causing death by dangerous driving");

    // A serious injury the driver caused outweighs a death they did not.
    let hurt_at_fault = evidence(Actor::Resident(ResidentId(1)), Hurt::Serious, fast, 45);
    let d = decide(&r, LIMIT_MM_S, &[person_unavoidable, hurt_at_fault], true);
    assert_eq!(d.lead, 1);
    assert_eq!(d.outcome, Outcome::Reported);
    assert_eq!(d.offence, "causing serious injury by dangerous driving");
}

/// From the Section 15 custody save: the driver is released and comes
/// home, then dies with nobody to inherit while the car is in the police
/// compound. When the police release the car it is sold with the
/// household's other things; it never comes back to the empty house.
#[test]
fn a_seized_car_is_sold_if_its_household_ends_while_it_is_held() {
    let s = include_str!("fixtures/v4_s15_custody.ecsave");
    let mut w = World::load_string(s).unwrap();
    let inv = w.police.investigations[0].clone();
    let jo = inv.driver.unwrap();
    let car = w.police.seizures[0].vehicle;
    // Released and home.
    for _ in 0..48 {
        if w.police.investigations[0].released.is_some()
            && matches!(w.resident(jo).state, ResState::At(p) if p == w.resident(jo).home)
        {
            break;
        }
        let t = w.tick + TICKS_PER_HOUR;
        w.run_until(t);
    }
    assert!(w.police.investigations[0].released.is_some());
    let h = w.resident(jo).household;
    for m in w.households[h.index()].members.clone() {
        assert!(w.pass_away(m, "old age"));
    }
    assert!(w.households[h.index()].members.is_empty());
    assert!(matches!(
        w.transport.vehicles[car.index()].state,
        VehicleState::Held(_)
    ));
    let v = w.check_invariants();
    assert!(v.is_empty(), "{v:?}");
    // Past the compound release (7 to 14 days) and a while after.
    let t = w.tick + 15 * 24 * TICKS_PER_HOUR;
    w.run_until(t);
    let sz = &w.police.seizures[0];
    assert_eq!(sz.state, Seized::Sold);
    assert_eq!(w.transport.vehicles[car.index()].state, VehicleState::Gone);
    assert_eq!(w.police.stats.returned, 0);
    let v = w.check_invariants();
    assert!(v.is_empty(), "{v:?}");
}
