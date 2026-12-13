//! Section 49: delegates who run a council within limits (SYS-16).

use ec_sim::delegation::*;
use ec_sim::delegation_report::{assignment, meet, propose, school_world};
use ec_sim::model::*;
use ec_sim::shared::Outcome;
use ec_sim::shared_report::brookside_school;
use ec_sim::works::WorksMode;
use ec_sim::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::TICKS_PER_DAY;

const BROOKSIDE: VillageId = VillageId(0);
const NETHERBY: VillageId = VillageId(1);

fn delegate(w: &mut World, v: VillageId, a: Option<Assignment>) -> Result<String, String> {
    w.submit(Command::SetDelegate {
        village: v,
        on: true,
        assignment: a,
    })
}

fn proposed() -> World {
    let mut w = school_world();
    propose(&mut w).expect("propose");
    w
}

fn logged(w: &World, text: &str) -> Option<String> {
    w.delegation
        .log
        .iter()
        .find(|(_, l)| l.contains(text))
        .map(|(_, l)| l.clone())
}

fn place_entries(w: &World, from: usize) -> usize {
    w.ledger[from..]
        .iter()
        .filter(|e| e.reason.contains("more places"))
        .count()
}

#[test]
fn the_report_passes() {
    let rep = ec_sim::delegation_report::run();
    let failed: Vec<String> = rep
        .checks
        .iter()
        .filter(|c| !c.pass)
        .map(|c| format!("{}: {}", c.name, c.detail))
        .collect();
    assert!(rep.all_pass(), "{failed:#?}");
}

#[test]
fn over_its_limit_it_asks_and_nothing_happens_until_you_approve() {
    let mut w = proposed();
    let share = w.shared.expansions[0].shares[1].1;
    assert!(share > ITEM_LIMIT_P, "the share is over the default limit");
    delegate(&mut w, NETHERBY, None).expect("delegate");
    let mark = w.ledger.len();
    meet(&mut w);
    let r = w.delegation.requests.first().cloned().expect("a request");
    assert_eq!(r.state, ReqState::Waiting);
    assert_eq!(r.act, Act::Agree { expansion: 0 });
    assert_eq!(r.cost_p, share);
    assert!(r.why.contains("over its limit"), "{}", r.why);
    assert_eq!(w.shared.expansions[0].outcome, Outcome::Waiting);
    assert_eq!(place_entries(&w, mark), 0);
    assert_eq!(w.waiting_request(), Some(0));
    // Another meeting: it does not ask twice.
    meet(&mut w);
    assert_eq!(w.delegation.requests.len(), 1);
    assert_eq!(w.delegation.book.asked, 1);

    let ok = w.submit(Command::DecideDelegateRequest {
        request: 0,
        approve: true,
    });
    assert!(ok.is_ok(), "{ok:?}");
    assert_eq!(w.shared.expansions[0].outcome, Outcome::Built);
    assert_eq!(w.delegation.requests[0].state, ReqState::Approved);
    assert_eq!(w.waiting_request(), None);
    // Your own authority: it does not count against the delegate's budget.
    assert_eq!(w.delegate_spent(w.council_of(NETHERBY)), 0);
    assert!(w
        .submit(Command::DecideDelegateRequest {
            request: 0,
            approve: true
        })
        .is_err());
    assert!(w.check_invariants().is_empty());
}

#[test]
fn declining_the_request_is_the_councils_no() {
    let mut w = proposed();
    let s = brookside_school(&w);
    delegate(&mut w, NETHERBY, None).expect("delegate");
    meet(&mut w);
    let mark = w.ledger.len();
    let no = w.submit(Command::DecideDelegateRequest {
        request: 0,
        approve: false,
    });
    assert!(no.is_ok(), "{no:?}");
    assert_eq!(w.shared.expansions[0].outcome, Outcome::Declined);
    assert_eq!(w.delegation.requests[0].state, ReqState::Declined);
    assert_eq!(w.school_capacity(s), 120);
    meet(&mut w);
    assert_eq!(w.delegation.requests.len(), 1, "it does not ask again");
    assert_eq!(place_entries(&w, mark), 0);
}

#[test]
fn within_its_limits_it_acts_as_the_preview_said_and_its_own_assignment_wins() {
    let raised = assignment(ALL_POWERS, 250_000, 1_000_000);
    let mut w = proposed();
    let nb = w.council_of(NETHERBY);
    let share = w.shared.expansions[0].shares[1].1;
    w.submit(Command::SetDelegateDefaults { assignment: raised })
        .expect("defaults");
    let preview = w.delegate_preview(NETHERBY, true, None).expect("preview");
    assert!(
        preview
            .iter()
            .any(|l| l.starts_with("At its next meeting it would agree to 30 more places")),
        "{preview:#?}"
    );
    delegate(&mut w, NETHERBY, None).expect("delegate");
    let before = w.balance(nb);
    meet(&mut w);
    assert_eq!(w.shared.expansions[0].outcome, Outcome::Built);
    assert!(w.delegation.requests.is_empty());
    assert_eq!(w.delegate_spent(nb), share);
    assert_eq!(w.delegation.book.spent_p, share);
    assert!(w.balance(nb) < before);
    assert!(logged(&w, "decided").is_some());

    // Its own, lower limit overrides the raised defaults: it asks.
    let mut o = proposed();
    o.submit(Command::SetDelegateDefaults { assignment: raised })
        .expect("defaults");
    let own = assignment(ALL_POWERS, 50_000, 1_000_000);
    let p = o
        .delegate_preview(NETHERBY, true, Some(own))
        .expect("preview");
    assert!(
        p.iter().any(|l| l.contains("would ask you to agree")),
        "{p:#?}"
    );
    delegate(&mut o, NETHERBY, Some(own)).expect("own");
    assert_eq!(o.delegate_of(nb).map(|a| a.item_limit_p), Some(5_000_000));
    meet(&mut o);
    assert_eq!(o.shared.expansions[0].outcome, Outcome::Waiting);
    assert_eq!(o.delegation.requests.len(), 1);
}

#[test]
fn with_places_to_spare_it_declines() {
    use ec_sim::villages_report::{brookside_managed, build_netherby, found_netherby, SETTLE_DAYS};
    let (mut w, day) = brookside_managed();
    found_netherby(&mut w);
    let s = brookside_school(&w);
    w.submit(Command::ShareSchool {
        school: s,
        partner: NETHERBY,
        seats: 40,
        charge_p: None,
    })
    .expect("share");
    assert!(build_netherby(&mut w).is_empty());
    w.run_until(ec_sim_core::time::at(day + SETTLE_DAYS, 0, 0));
    assert!(w.waiting_list(s).is_empty(), "no one waits");
    propose(&mut w).expect("propose");
    delegate(&mut w, NETHERBY, None).expect("delegate");
    let mark = w.ledger.len();
    meet(&mut w);
    assert_eq!(w.shared.expansions[0].outcome, Outcome::Declined);
    assert_eq!(w.school_capacity(s), 120);
    assert_eq!(place_entries(&w, mark), 0);
    assert!(logged(&w, "declines").is_some());
}

#[test]
fn without_the_power_the_world_is_as_if_it_never_met() {
    let mut w = proposed();
    let mut twin = proposed();
    delegate(
        &mut w,
        NETHERBY,
        Some(assignment(HOMES | PREVENTION, 1_000_000, 1_000_000)),
    )
    .expect("delegate");
    meet(&mut w);
    meet(&mut twin);
    assert_eq!(w.ledger, twin.ledger);
    assert_eq!(w.shared, twin.shared);
    assert_eq!(w.households, twin.households);
    let line = logged(&w, "not one of its powers").expect("a reason");
    assert!(
        line.contains("school places is not one of its powers"),
        "{line}"
    );
    assert!(line.contains("Nothing was paid or changed"), "{line}");
    assert_eq!(w.delegation.book.refused, 1);
    // Said once a villager year, not every meeting.
    meet(&mut w);
    assert_eq!(w.delegation.book.refused, 1);
    assert!(w.delegation.requests.is_empty());
}

#[test]
fn outside_its_councils_area_it_is_barred_whatever_its_powers() {
    let mut w = school_world();
    delegate(
        &mut w,
        NETHERBY,
        Some(assignment(ALL_POWERS, 1_000_000, 1_000_000)),
    )
    .expect("delegate");
    meet(&mut w);
    let line = logged(&w, "only that council can propose").expect("barred");
    assert!(line.contains("did not propose more places at"), "{line}");
    assert!(w.shared.expansions.is_empty());
    assert!(w.delegation.requests.is_empty());
    assert_eq!(w.delegation.book.refused, 1);
}

#[test]
fn over_its_budget_for_the_year_it_does_not_act() {
    let mut w = proposed();
    delegate(
        &mut w,
        NETHERBY,
        Some(assignment(ALL_POWERS, 250_000, 100_000)),
    )
    .expect("delegate");
    meet(&mut w);
    assert!(logged(&w, "left of its").is_some());
    assert_eq!(w.shared.expansions[0].outcome, Outcome::Waiting);
    assert!(w.delegation.requests.is_empty());
    assert_eq!(w.delegate_spent(w.council_of(NETHERBY)), 0);
}

#[test]
fn the_verdict_checks_in_order() {
    let w = school_world();
    let c = Account::Parish;
    let has = w.balance(c);
    assert!(has > 1_000);
    let intent = |cost_p: i64, barred: Option<&str>| Intent {
        act: Act::Prevention { village: BROOKSIDE },
        cost_p,
        what: "start the prevention service".into(),
        why: "test".into(),
        barred: barred.map(String::from),
    };
    let all = assignment(ALL_POWERS, 1_000, 2_000);
    let refused = |v: Verdict, text: &str| match v {
        Verdict::Refuse(why) => assert!(why.contains(text), "{why}"),
        other => panic!("expected a refusal with {text:?}, got {other:?}"),
    };
    refused(w.verdict(c, &all, &intent(0, Some("barred"))), "barred");
    refused(
        w.verdict(
            c,
            &assignment(SCHOOL | HOMES, 1_000, 2_000),
            &intent(0, None),
        ),
        "the prevention service is not one of its powers (it has school places and council homes)",
    );
    refused(w.verdict(c, &all, &intent(has + 1, None)), "has only");
    assert!(matches!(
        w.verdict(c, &all, &intent(100_001, None)),
        Verdict::Ask(_)
    ));
    assert_eq!(w.verdict(c, &all, &intent(100_000, None)), Verdict::Act);
    assert_eq!(w.verdict(c, &all, &intent(0, None)), Verdict::Act);
    let tight = assignment(ALL_POWERS, 1_000, 500);
    refused(w.verdict(c, &tight, &intent(50_001, None)), "left of its");
    assert_eq!(w.verdict(c, &tight, &intent(50_000, None)), Verdict::Act);
}

#[test]
fn your_own_decision_on_prevention_holds_the_delegate_off_for_a_year() {
    let mut w = ec_sim::housing_report::village();
    let c = Account::Parish;
    let intent = Intent {
        act: Act::Prevention { village: BROOKSIDE },
        cost_p: 0,
        what: "start the prevention service".into(),
        why: "test".into(),
        barred: None,
    };
    let all = assignment(ALL_POWERS, 1_000, 2_000);
    assert_eq!(w.verdict(c, &all, &intent), Verdict::Act);
    w.submit(Command::SetPrevention {
        village: BROOKSIDE,
        on: false,
    })
    .expect("prevention");
    match w.verdict(c, &all, &intent) {
        Verdict::Refuse(why) => assert!(why.contains("you made that decision"), "{why}"),
        other => panic!("not held: {other:?}"),
    }
    // Other powers are not held.
    let mut school = intent.clone();
    school.act = Act::Agree { expansion: 0 };
    assert_eq!(w.verdict(c, &all, &school), Verdict::Act);
    let t = w.tick;
    w.run_until(t + ec_sim::condition::YEAR as u64 - TICKS_PER_DAY);
    assert!(matches!(w.verdict(c, &all, &intent), Verdict::Refuse(_)));
    w.run_until(t + ec_sim::condition::YEAR as u64 + TICKS_PER_DAY);
    assert_eq!(w.verdict(c, &all, &intent), Verdict::Act);
    // A rejected command holds nothing.
    let mut plain = ec_sim::tenure_report::blank(true);
    assert!(plain
        .submit(Command::SetPrevention {
            village: BROOKSIDE,
            on: true
        })
        .is_err());
    assert_eq!(plain.verdict(c, &all, &intent), Verdict::Act);
}

#[test]
fn spending_counts_for_one_villager_year() {
    let mut w = proposed();
    let nb = w.council_of(NETHERBY);
    let share = w.shared.expansions[0].shares[1].1;
    delegate(
        &mut w,
        NETHERBY,
        Some(assignment(ALL_POWERS, 250_000, 1_000_000)),
    )
    .expect("delegate");
    meet(&mut w);
    assert_eq!(w.delegate_spent(nb), share);
    let lines = w.delegation_lines();
    assert!(
        lines
            .iter()
            .any(|l| l.contains("Netherby") && l.contains("spent this villager year")),
        "{lines:#?}"
    );
    let year = ec_sim::condition::YEAR as u64;
    let next = (w.tick / year + 1) * year;
    w.run_until(next + TICKS_PER_DAY);
    assert_eq!(w.delegate_spent(nb), 0, "a new villager year");
    assert_eq!(w.delegation.book.spent_p, share, "the book keeps the total");
}

#[test]
fn both_councils_delegated_place_the_waiting_children() {
    let mut w = school_world();
    let s = brookside_school(&w);
    let nb = w.council_of(NETHERBY);
    w.submit(Command::SetDelegateDefaults {
        assignment: assignment(ALL_POWERS, 250_000, 1_000_000),
    })
    .expect("defaults");
    delegate(
        &mut w,
        BROOKSIDE,
        Some(assignment(ALL_POWERS, 1_000_000, 2_000_000)),
    )
    .expect("Brookside");
    delegate(&mut w, NETHERBY, None).expect("Netherby");
    let waiting: Vec<ResidentId> = w.waiting_list(s).iter().map(|(r, _)| *r).collect();
    assert!(!waiting.is_empty() && waiting.len() <= 30);
    meet(&mut w);
    let x = w.shared.expansions.first().cloned().expect("proposed");
    assert_eq!(x.seats, 30);
    assert_eq!(x.partner_seats as usize, waiting.len());
    assert_eq!(x.outcome, Outcome::Built);
    assert!(w.delegate_spent(Account::Parish) > 0 && w.delegate_spent(nb) > 0);
    let t = w.tick;
    w.run_until(t + 7 * TICKS_PER_DAY);
    assert!(waiting.iter().all(|r| w.resident(*r).school == Some(s)));
    // With places now spare it proposes no more.
    let n = w.shared.expansions.len();
    meet(&mut w);
    assert_eq!(w.shared.expansions.len(), n);
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn in_creative_the_delegates_do_not_meet() {
    let mut w = proposed();
    delegate(
        &mut w,
        NETHERBY,
        Some(assignment(ALL_POWERS, 1_000_000, 1_000_000)),
    )
    .expect("delegate");
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Creative,
        grant_p: 0,
    })
    .expect("creative");
    meet(&mut w);
    assert_eq!(w.delegation.book.meetings, 0);
    assert_eq!(w.shared.expansions[0].outcome, Outcome::Waiting);
}

#[test]
fn a_request_lapses_when_you_decide_it_yourself_or_take_the_council_back() {
    let mut w = proposed();
    delegate(&mut w, NETHERBY, None).expect("delegate");
    meet(&mut w);
    let mut back = w.clone();
    // You agree directly: the request is no longer needed.
    w.submit(Command::DecideSchoolExpansion {
        expansion: 0,
        approve: true,
    })
    .expect("agree");
    meet(&mut w);
    assert_eq!(w.delegation.requests[0].state, ReqState::Lapsed);
    assert!(logged(&w, "lapsed").is_some());
    assert!(w
        .submit(Command::DecideDelegateRequest {
            request: 0,
            approve: true
        })
        .is_err());
    // Taking the council back lapses it at once.
    let off = back.submit(Command::SetDelegate {
        village: NETHERBY,
        on: false,
        assignment: None,
    });
    assert!(off.as_ref().is_ok_and(|m| m.contains("lapse")), "{off:?}");
    assert_eq!(back.delegation.requests[0].state, ReqState::Lapsed);
    assert_eq!(back.delegate_of(back.council_of(NETHERBY)), None);
    meet(&mut back);
    assert_eq!(back.delegation.requests.len(), 1);
    assert_eq!(back.shared.expansions[0].outcome, Outcome::Waiting);
}

#[test]
fn saves_reload_exactly_with_a_request_waiting() {
    let mut w = proposed();
    delegate(&mut w, NETHERBY, Some(assignment(SCHOOL, 50_000, 300_000))).expect("delegate");
    meet(&mut w);
    assert_eq!(w.waiting_request(), Some(0));
    let saved = w.save_string();
    assert!(saved.contains("delegation"));
    let mut back = World::load_string(&saved).expect("load");
    assert_eq!(back.delegation, w.delegation);
    assert_eq!(back.state_hash(), w.state_hash());
    let t = w.tick + 9 * TICKS_PER_DAY;
    w.run_until(t);
    back.run_until(t);
    assert_eq!(back.state_hash(), w.state_hash());
    // Older worlds save nothing for it.
    assert!(!school_world().save_string().contains("delegation"));
}

#[test]
fn the_commands_refuse_what_makes_no_sense() {
    let mut w = school_world();
    assert!(delegate(&mut w, VillageId(9), None).is_err());
    assert!(delegate(&mut w, NETHERBY, Some(assignment(16, 1, 1))).is_err());
    assert!(delegate(&mut w, NETHERBY, Some(assignment(SCHOOL, -1, 1))).is_err());
    assert!(delegate(&mut w, NETHERBY, Some(assignment(SCHOOL, 1, -1))).is_err());
    assert!(w
        .submit(Command::SetDelegateDefaults {
            assignment: assignment(16, 1, 1)
        })
        .is_err());
    assert!(w
        .submit(Command::DecideDelegateRequest {
            request: 0,
            approve: false
        })
        .is_err());
    assert_eq!(w.delegation, Delegation::default());
    let (mut off, _) = ec_sim::fixture::build(1);
    assert!(delegate(&mut off, VillageId(0), None).is_err());
    // Taking back a council you already run is harmless.
    let m = w.submit(Command::SetDelegate {
        village: NETHERBY,
        on: false,
        assignment: None,
    });
    assert!(m.is_ok_and(|m| m.contains("already run by you")));
}

#[test]
fn the_invariants_catch_bad_records() {
    let mut w = proposed();
    delegate(&mut w, NETHERBY, None).expect("delegate");
    meet(&mut w);
    assert!(w.check_invariants().is_empty());
    let nb = w.council_of(NETHERBY);
    let mut a = w.clone();
    a.delegation.councils.clear();
    assert!(a
        .check_invariants()
        .iter()
        .any(|v| v.contains("delegation: request 0 waits for a council with no delegate")));
    let mut b = w.clone();
    b.delegation.spent = vec![(nb, (0, -1))];
    assert!(b
        .check_invariants()
        .iter()
        .any(|v| v.contains("spent less than nothing")));
    let mut c = w.clone();
    c.delegation.councils.push((Account::Parish, None));
    assert!(c
        .check_invariants()
        .iter()
        .any(|v| v.contains("out of order")));
}

#[test]
fn the_prevention_service_starts_when_a_household_faces_losing_its_home() {
    use ec_sim::housing_report::{fall_behind, pick, village, Pick, Story};
    let mut w = village();
    delegate(
        &mut w,
        BROOKSIDE,
        Some(assignment(PREVENTION, 10_000, 10_000)),
    )
    .expect("delegate");
    let h = pick(&w, Pick::Family);
    let mut s = Story::new("prevention", &w, h);
    fall_behind(&mut w, h);
    s.days(&mut w, 8, 13, |_, _, _| {});
    assert!(w.housing_policy(Account::Parish).prevention);
    assert!(logged(&w, "prevention service").is_some());
    assert_eq!(w.delegation.book.acted, 1);
    // The officer to the end of the villager year counts against its budget.
    let spent = w.delegate_spent(Account::Parish);
    assert!(spent >= ec_sim::housing::OFFICER_WEEK_P, "{spent}");
    assert_eq!(spent % ec_sim::housing::OFFICER_WEEK_P, 0);
    assert!(spent <= 4 * ec_sim::housing::OFFICER_WEEK_P);
}

// ---------------------------------------------------------------- review

/// Review: a host delegate's proposal waiting for its partner has paid
/// nothing, so it counts against the delegate's budget only once built.
#[test]
fn a_proposal_counts_against_the_budget_only_once_built() {
    let mut w = school_world();
    delegate(
        &mut w,
        BROOKSIDE,
        Some(assignment(ALL_POWERS, 1_000_000, 2_000_000)),
    )
    .expect("Brookside");
    meet(&mut w);
    let x = w.shared.expansions.first().cloned().expect("proposed");
    assert_eq!(x.outcome, Outcome::Waiting);
    assert_eq!(w.delegate_spent(Account::Parish), 0, "nothing paid yet");
    let mut declined = w.clone();
    declined
        .submit(Command::DecideSchoolExpansion {
            expansion: 0,
            approve: false,
        })
        .expect("decline");
    meet(&mut declined);
    assert_eq!(declined.delegate_spent(Account::Parish), 0);
    w.submit(Command::DecideSchoolExpansion {
        expansion: 0,
        approve: true,
    })
    .expect("agree");
    meet(&mut w);
    assert_eq!(w.delegate_spent(Account::Parish), x.shares[0].1);
}

/// Review: your prevention decision made before the council was handed
/// over, or before it was taken back and handed over again, still holds.
#[test]
fn your_prevention_decision_holds_across_handing_over() {
    use ec_sim::housing_report::{fall_behind, pick, village, Pick, Story};
    let mut w = village();
    w.submit(Command::SetPrevention {
        village: BROOKSIDE,
        on: false,
    })
    .expect("closed");
    delegate(&mut w, BROOKSIDE, None).expect("delegate");
    w.submit(Command::SetDelegate {
        village: BROOKSIDE,
        on: false,
        assignment: None,
    })
    .expect("back");
    delegate(&mut w, BROOKSIDE, None).expect("again");
    let h = pick(&w, Pick::Family);
    let mut s = Story::new("held", &w, h);
    fall_behind(&mut w, h);
    s.days(&mut w, 8, 13, |_, _, _| {});
    assert!(
        !w.housing_policy(Account::Parish).prevention,
        "still closed"
    );
    assert!(logged(&w, "you made that decision").is_some());
}

/// Review: the prevention service costs an officer every week, so it goes
/// through the spending limits like anything else.
#[test]
fn the_prevention_service_counts_its_officer_against_the_limits() {
    use ec_sim::housing_report::{fall_behind, pick, village, Pick, Story};
    let mut w = village();
    delegate(&mut w, BROOKSIDE, Some(assignment(PREVENTION, 0, 0))).expect("delegate");
    let h = pick(&w, Pick::Family);
    let mut s = Story::new("asks", &w, h);
    fall_behind(&mut w, h);
    s.days(&mut w, 8, 13, |_, _, _| {});
    assert!(!w.housing_policy(Account::Parish).prevention);
    let r = w.delegation.requests.first().cloned().expect("asks you");
    assert_eq!(r.act, Act::Prevention { village: BROOKSIDE });
    assert!(r.cost_p >= ec_sim::housing::OFFICER_WEEK_P);
}
