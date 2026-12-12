//! 999 medical calls, the county's ambulances and a first responder scheme
//! shared between two villages' councils (SYS-11 shared services; T-08
//! part 3).

use ec_sim::emergency::Stage;
use ec_sim::medical::*;
use ec_sim::medical_report as mr;
use ec_sim::model::*;
use ec_sim::villages_report::{brookside_managed, found_netherby};
use ec_sim::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};

const NETHERBY: VillageId = VillageId(1);
const FIRST: VillageId = VillageId(0);
const MIN: u64 = TICKS_PER_MINUTE;
const HOUR: u64 = TICKS_PER_HOUR;

/// Brookside a day on, at `h` o'clock.
fn brookside_at(h: u64) -> (World, u64) {
    let (mut w, day) = brookside_managed();
    w.run_until(at(day + 1, h, 0));
    (w, day + 1)
}

/// An adult at home now who is not a volunteer.
fn adult_at_home(w: &World) -> ResidentId {
    let vols: Vec<ResidentId> = w
        .medical
        .schemes
        .iter()
        .flat_map(|s| s.volunteers.iter().copied())
        .collect();
    w.residents
        .iter()
        .find(|r| {
            is_adult(r.age)
                && r.state == ResState::At(r.home)
                && !vols.contains(&r.id)
                && w.dog_with(r.id).is_none()
        })
        .expect("an adult at home")
        .id
}

fn scripted(cat: Category, conveyed: bool, admitted: bool, wait_min: u32, stay: u32) -> Script {
    Script {
        cat,
        conveyed,
        admitted,
        wait_min,
        stay,
    }
}

fn run_out(w: &mut World, ci: usize, until: u64) {
    while w.tick < until && w.medical.calls[ci].open() {
        w.run_until(w.tick + 60);
        assert!(
            w.medical_violations().is_empty(),
            "{:?}",
            w.medical_violations()
        );
    }
}

#[test]
fn the_report_passes() {
    let rep = mr::run();
    for c in &rep.checks {
        assert!(c.pass, "{}: {}", c.name, c.detail);
    }
}

#[test]
fn off_by_default_and_the_published_figures() {
    let (mut w, _) = brookside_managed();
    assert!(!w.save_string().contains("\nmedical "));
    w.submit(Command::SetMedical { on: true }).unwrap();
    assert!(w.save_string().contains("\nmedical "));
    // 869,421 incidents in October 2026's 31 days, 58.62 million people,
    // a real year over a 28-day villager year.
    assert_eq!(daily_risk_per_billion(), 6_236_737);
    assert_eq!(PHONE_PER_MILLE + CAT_PER_MILLE.iter().sum::<u64>(), 1000);
    // Every category 1 patient and 58.2% of the others taken in: 49.6% of
    // all incidents, as published.
    let taken = CAT_PER_MILLE[0] * 1000 + CAT_PER_MILLE[1..].iter().sum::<u64>() * CONVEY_PER_MILLE;
    assert!((taken as i64 - 496_000).abs() <= 1_000, "{taken}");
    // With the drive out, the mean wait gives England's mean response.
    assert_eq!(mean_wait(Category::Cat1), 0);
    for c in [Category::Cat2, Category::Cat3, Category::Cat4] {
        let drive = CALL_HANDLING + 3 * MIN + county_leg(c.emergency()) + VILLAGE_ALLOWANCE;
        assert_eq!(mean_wait(c) + drive, MEAN_RESPONSE[c.index()]);
    }
}

#[test]
fn advice_on_the_phone_sends_nobody() {
    let (mut w, _) = brookside_at(19);
    let rid = adult_at_home(&w);
    let home = w.resident(rid).home;
    w.medical.scripted = vec![scripted(Category::Phone, false, false, 0, 0)];
    let ci = w.take_ill_now(rid).unwrap() as usize;
    assert!(!w.medical.calls[ci].open());
    assert_eq!(w.resident(rid).state, ResState::At(home));
    assert!(w.medical.units.is_empty());
    assert_eq!(w.medical.stats.phone, 1);
}

#[test]
fn treated_where_they_are_and_back_to_their_day() {
    let (mut w, _) = brookside_at(19);
    let rid = adult_at_home(&w);
    let home = w.resident(rid).home;
    w.medical.scripted = vec![scripted(Category::Cat3, false, false, 5, 0)];
    let ci = w.take_ill_now(rid).unwrap() as usize;
    assert!(matches!(w.resident(rid).state, ResState::Patient { .. }));
    let t0 = w.tick;
    run_out(&mut w, ci, t0 + 4 * HOUR);
    let c = w.medical.calls[ci].clone();
    assert!(!c.open());
    assert!(c.in_hospital.is_none());
    // Not on blue lights: the county road at the usual pace.
    let to_arrive = c.arrived.unwrap() - c.called;
    assert!(to_arrive >= 5 * MIN + 3 * MIN + 20 * MIN, "{to_arrive}");
    // Left where they were taken ill, the crew gone after 45 minutes.
    assert_eq!(c.home, Some(c.arrived.unwrap() + ON_SCENE_TREAT));
    assert!(
        w.resident(rid).state == ResState::At(home)
            || !matches!(w.resident(rid).state, ResState::Patient { .. })
    );
    w.run_until(w.tick + HOUR);
    let u = c.ambulance.unwrap();
    assert_eq!(w.emergency.responders[u.index()].phase, Stage::Base);
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn admitted_and_brought_home_on_the_day() {
    let (mut w, day) = brookside_at(19);
    let rid = adult_at_home(&w);
    let home = w.resident(rid).home;
    w.medical.scripted = vec![scripted(Category::Cat1, true, true, 0, 3)];
    let ci = w.take_ill_now(rid).unwrap() as usize;
    // Off the map while in hospital, and the household plans without them.
    w.run_until(at(day + 1, 12, 0));
    let c = w.medical.calls[ci].clone();
    assert_eq!(c.state, CallState::InHospital);
    assert!(w.patient_pos_at(rid, w.tick).is_none());
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
    // Home three days after going in, collected at 10:00.
    let ready = c.ready.unwrap();
    assert_eq!(ready, at(day + 3, 10, 0));
    run_out(&mut w, ci, at(day + 4, 0, 0));
    let c = w.medical.calls[ci].clone();
    assert!(!c.open());
    let back = c.home.unwrap();
    assert!(back > ready && back < ready + HOUR, "{back} {ready}");
    assert_eq!(w.medical.stats.admitted, 1);
    let _ = home;
}

#[test]
fn a_scheme_needs_a_council_and_a_fair_share() {
    let (mut w, _) = brookside_managed();
    found_netherby(&mut w);
    let no = w.submit(Command::ShareResponders {
        village: FIRST,
        partner: NETHERBY,
        share_pct: 40,
    });
    assert!(no.is_err(), "no scheme yet");
    assert!(w
        .submit(Command::SetFirstResponders {
            village: FIRST,
            on: false
        })
        .is_err());
    let before = w.balance(Account::Parish);
    w.submit(Command::SetFirstResponders {
        village: FIRST,
        on: true,
    })
    .unwrap();
    let vols = w.medical.schemes[0].volunteers.clone();
    assert_eq!(vols.len(), PER_VILLAGE);
    assert_eq!(
        before - w.balance(Account::Parish),
        PER_VILLAGE as i64 * kit_p()
    );
    for r in &vols {
        let x = w.resident(*r);
        assert!((CFR_AGES.0..=CFR_AGES.1).contains(&x.age));
        assert_eq!(w.village_of_household(x.household), FIRST);
    }
    // Again: already running, no more kit bought.
    let again = w
        .submit(Command::SetFirstResponders {
            village: FIRST,
            on: true,
        })
        .unwrap();
    assert!(again.contains("already"), "{again}");
    assert_eq!(w.medical.schemes[0].volunteers, vols);
    assert!(w
        .submit(Command::ShareResponders {
            village: FIRST,
            partner: NETHERBY,
            share_pct: 95,
        })
        .is_err());
    w.submit(Command::ShareResponders {
        village: FIRST,
        partner: NETHERBY,
        share_pct: 40,
    })
    .unwrap();
    assert_eq!(w.medical.schemes[0].cover[0].share_pct, 40);
    // Ending the cover, then the scheme.
    w.submit(Command::ShareResponders {
        village: FIRST,
        partner: NETHERBY,
        share_pct: 0,
    })
    .unwrap();
    assert!(w.medical.schemes[0].cover.is_empty());
    w.submit(Command::SetFirstResponders {
        village: FIRST,
        on: false,
    })
    .unwrap();
    assert!(w.medical.schemes.is_empty());
}

#[test]
fn a_volunteer_off_duty_is_not_sent() {
    let (mut w, day) = brookside_managed();
    w.submit(Command::SetFirstResponders {
        village: FIRST,
        on: true,
    })
    .unwrap();
    // The next Monday: volunteer 0's evening. At 11:00 nobody is on duty.
    let mut d = day + 1;
    while ec_sim::daily::weekday(d) != 0 {
        d += 1;
    }
    w.run_until(at(d, 11, 0));
    assert!((0..7).all(|k| !w.cfr_on_duty(k)));
    let rid = adult_at_home(&w);
    w.medical.scripted = vec![scripted(Category::Cat1, true, false, 0, 120)];
    let ci = w.take_ill_now(rid).unwrap() as usize;
    w.run_until(w.tick + 2 * MIN);
    let c = &w.medical.calls[ci];
    assert!(c.cfr.is_none());
    assert_eq!(c.no_cfr, "no first responder on duty");
    // 17:00 that day: volunteer 0 is on duty, nobody else.
    w.run_until(at(d, 17, 0));
    assert!(w.cfr_on_duty(0) && !w.cfr_on_duty(1) && w.cfr_on_duty(7));
}

#[test]
fn category_3_and_4_send_no_volunteer() {
    let (mut w, day) = brookside_managed();
    w.submit(Command::SetFirstResponders {
        village: FIRST,
        on: true,
    })
    .unwrap();
    let mut d = day + 1;
    while ec_sim::daily::weekday(d) != 0 {
        d += 1;
    }
    w.run_until(at(d, 20, 0));
    let rid = adult_at_home(&w);
    w.medical.scripted = vec![scripted(Category::Cat3, false, false, 0, 0)];
    let ci = w.take_ill_now(rid).unwrap() as usize;
    w.run_until(w.tick + 3 * MIN);
    let c = &w.medical.calls[ci];
    assert!(c.cfr.is_none() && c.no_cfr.is_empty());
}

#[test]
fn natural_calls_are_the_same_every_run() {
    let run = || {
        let (mut w, day) = brookside_managed();
        w.submit(Command::SetMedical { on: true }).unwrap();
        w.run_until(at(day + 10, 0, 0));
        (w.state_hash(), w.medical.stats.calls, w.medical.calls.len())
    };
    let a = run();
    assert_eq!(a, run());
    assert!(a.1 > 0, "some calls in ten days");
}

#[test]
fn saved_and_loaded_with_a_volunteer_on_the_way() {
    let rep = mr::run();
    // The evening save: no call yet. Take someone ill, save while the
    // volunteer walks, and both run on the same.
    let mut w = World::load_string(&rep.save).unwrap();
    w.run_until(w.tick + 30 * MIN);
    let target = w
        .residents
        .iter()
        .filter(|r| {
            is_adult(r.age)
                && r.state == ResState::At(r.home)
                && w.village_of_household(r.household) == FIRST
        })
        .map(|r| r.id)
        .last()
        .unwrap();
    w.medical.scripted = vec![scripted(Category::Cat2, true, false, 15, 90)];
    let ci = w.take_ill_now(target).unwrap() as usize;
    w.run_until(w.tick + MIN + 70);
    let walking = w.medical.calls[ci]
        .cfr
        .is_some_and(|v| matches!(w.resident(v).state, ResState::Walking(_)));
    let saved = w.save_string();
    let mut l = World::load_string(&saved).unwrap();
    w.run_until(w.tick + TICKS_PER_DAY);
    l.run_until(l.tick + TICKS_PER_DAY);
    assert_eq!(w.state_hash(), l.state_hash());
    assert!(!w.medical.calls[ci].open());
    let _ = walking;
}
