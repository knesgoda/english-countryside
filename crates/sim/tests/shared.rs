//! A school shared between two villages' councils (SYS-11 shared
//! services; T-08 part 1).

use ec_sim::model::Account;
use ec_sim::shared::{default_charge_p, Outcome};
use ec_sim::shared_report::{self as sr, brookside_school};
use ec_sim::villages_report::{brookside_managed, build_netherby, found_netherby};
use ec_sim::works::{WorksMode, START_GRANT_P};
use ec_sim::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, TICKS_PER_DAY};

const NETHERBY: VillageId = VillageId(1);

fn share(w: &mut World, seats: u32) -> Result<String, String> {
    let s = brookside_school(w);
    w.submit(Command::ShareSchool {
        school: s,
        partner: NETHERBY,
        seats,
        charge_p: None,
    })
}

fn propose(w: &mut World, seats: u32, theirs: u32) -> Result<String, String> {
    let s = brookside_school(w);
    w.submit(Command::ProposeSchoolExpansion {
        school: s,
        seats,
        partner: Some(NETHERBY),
        partner_seats: theirs,
    })
}

#[test]
fn off_by_default_and_nothing_saved() {
    let (w, _) = brookside_managed();
    let s = brookside_school(&w);
    assert_eq!(w.school_capacity(s), 120);
    assert!(!w.save_string().contains("\nshared"));
    assert!(w.school_share_lines(s).is_empty());
    assert_eq!(default_charge_p(), 881);
}

#[test]
fn the_report_passes() {
    let rep = sr::run();
    for c in &rep.checks {
        assert!(c.pass, "{}: {}", c.name, c.detail);
    }
}

#[test]
fn an_agreement_needs_two_councils_and_a_school() {
    let (mut w, _) = brookside_managed();
    let e = share(&mut w, 6).unwrap_err();
    assert!(e.starts_with("there is no village"), "{e}");
    found_netherby(&mut w);
    let home = w
        .places
        .iter()
        .find(|p| p.kind == ec_sim::model::PlaceKind::Home)
        .unwrap()
        .id;
    let e = w
        .submit(Command::ShareSchool {
            school: home,
            partner: NETHERBY,
            seats: 6,
            charge_p: None,
        })
        .unwrap_err();
    assert!(e.ends_with("is not a school"), "{e}");
    assert!(share(&mut w, 0).is_err());
    let ok = share(&mut w, 6).unwrap();
    assert!(ok.contains("£52.86 a week"), "{ok}");
    let e = share(&mut w, 6).unwrap_err();
    assert!(e.contains("already keeps places"), "{e}");
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn a_partner_with_no_money_cannot_agree_and_its_charges_are_owed() {
    let (mut w, _) = brookside_managed();
    found_netherby(&mut w);
    let nb = w.council_of(NETHERBY);
    // A dear agreement: £500,000 a place a week takes all Netherby has.
    let s = brookside_school(&w);
    w.submit(Command::ShareSchool {
        school: s,
        partner: NETHERBY,
        seats: 6,
        charge_p: Some(50_000_000),
    })
    .unwrap();
    let t = w.tick;
    w.run_until(t + 8 * TICKS_PER_DAY);
    let a = w.shared.agreements[0].clone();
    assert_eq!(a.paid_p, START_GRANT_P, "all it had");
    assert_eq!(a.owed_p, 6 * 50_000_000 - START_GRANT_P);
    assert_eq!(w.balance(nb), 0);
    // Brookside can pay its share of an expansion; Netherby cannot.
    propose(&mut w, 30, 6).unwrap();
    let e = w
        .submit(Command::DecideSchoolExpansion {
            expansion: 0,
            approve: true,
        })
        .unwrap_err();
    assert!(
        e.starts_with("Netherby Parish Council cannot afford its share now"),
        "{e}"
    );
    assert_eq!(w.shared.expansions[0].outcome, Outcome::Waiting);
    w.submit(Command::DecideSchoolExpansion {
        expansion: 0,
        approve: false,
    })
    .unwrap();
    assert_eq!(w.shared.expansions[0].outcome, Outcome::Declined);
    assert_eq!(w.school_capacity(s), 120);
    // Another week: what is owed grows by the week's charge.
    w.run_until(w.tick + 7 * TICKS_PER_DAY);
    let b = &w.shared.agreements[0];
    assert_eq!(b.paid_p, START_GRANT_P);
    assert_eq!(b.owed_p, a.owed_p + 6 * 50_000_000);
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn creative_builds_an_expansion_on_the_subsidy_without_a_vote() {
    let (mut w, _) = brookside_managed();
    found_netherby(&mut w);
    share(&mut w, 6).unwrap();
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Creative,
        grant_p: 0,
    })
    .unwrap();
    let (b, n) = (
        w.balance(Account::Parish),
        w.balance(w.council_of(NETHERBY)),
    );
    let m = propose(&mut w, 30, 6).unwrap();
    assert!(m.contains("Creative: paid by the subsidy"), "{m}");
    let x = &w.shared.expansions[0];
    assert_eq!(x.outcome, Outcome::Built);
    assert_eq!(w.school_capacity(x.school), 150);
    assert_eq!(w.shared.agreements[0].seats, 12);
    assert_eq!(w.balance(Account::Parish), b);
    assert_eq!(w.balance(w.council_of(NETHERBY)), n);
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn shared_schools_survive_a_save_and_their_commands_are_journaled() {
    let (mut w, day) = brookside_managed();
    found_netherby(&mut w);
    share(&mut w, 4).unwrap();
    build_netherby(&mut w);
    w.run_until(at(day + 6, 9, 0));
    propose(&mut w, 30, 6).unwrap();
    assert!(!w.waiting_list(brookside_school(&w)).is_empty());
    let mut b = World::load_string(&w.save_string()).unwrap();
    assert_eq!(b.shared, w.shared);
    assert_eq!(b.journal, w.journal, "the commands decode as saved");
    for x in [&mut w, &mut b] {
        x.submit(Command::DecideSchoolExpansion {
            expansion: 0,
            approve: true,
        })
        .unwrap();
        x.run_until(at(day + 12, 0, 0));
    }
    assert_eq!(w.state_hash(), b.state_hash());
    let ours = w
        .journal
        .iter()
        .filter(|j| {
            j.accepted
                && matches!(
                    j.command,
                    Command::ShareSchool { .. }
                        | Command::ProposeSchoolExpansion { .. }
                        | Command::DecideSchoolExpansion { .. }
                )
        })
        .count();
    assert_eq!(ours, 3);
    assert_eq!(START_GRANT_P, 300_000_000);
}
