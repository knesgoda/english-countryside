//! Section 38: government grants (GP-040).

use ec_sim::grants::*;
use ec_sim::grants_report::*;
use ec_sim::model::*;
use ec_sim::shared::place_price_p;
use ec_sim::works::{WorksMode, START_GRANT_P};
use ec_sim::world::{Command, World};
use ec_sim_core::time::{at, TICKS_PER_DAY};

/// The chunks a save holds, from its manifest.
fn chunks(save: &str) -> Vec<String> {
    let mut lines = save.lines();
    let n: usize = lines
        .next()
        .and_then(|l| l.split(' ').nth(2))
        .and_then(|n| n.parse().ok())
        .expect("manifest");
    lines
        .take(n)
        .map(|l| l.split(' ').next().unwrap_or("").to_string())
        .collect()
}

fn capital(w: &World, mark: usize, c: Account) -> i64 {
    moved(w, mark, c, true, "capital grant")
}

#[test]
fn a_council_short_of_places_gets_the_basic_need_grant_and_pays_the_rest() {
    let mut w = two_villages(true);
    let nb = w.council_of(NETHERBY);
    let n = w.places_need(nb);
    // The places kept for it at Brookside's school count as its own.
    assert_eq!(n.have, ec_sim::shared_report::KEPT, "{n:?}");
    assert_eq!(n.need(), n.children.max(n.forecast));
    assert_eq!(n.forecast, (n.homes * 38).div_ceil(100));
    assert!(n.short() > 0, "{n:?}");
    let (mark, cash) = (w.ledger.len(), w.balance(nb));
    w.submit(school(SCHOOL_AT)).expect("school");
    let g = n.short() as i64 * place_price_p();
    assert_eq!(capital(&w, mark, nb), g);
    assert_eq!(cash - w.balance(nb), school_price() - g);
    let a = w.grants.awards.last().unwrap();
    assert_eq!(
        (a.scheme, a.state, a.council),
        (Scheme::SchoolPlaces, AwardState::Held, nb)
    );
    // Now it has places for all: a second school gets nothing.
    assert_eq!(w.places_need(nb).short(), 0);
    let q = w.works_quote(&school((60, 406))).expect("priced");
    assert!(q.grant.is_none());
    assert!(w.check_invariants().is_empty());
}

#[test]
fn no_grants_when_off_or_in_creative() {
    let mut off = two_villages(false);
    let nb = off.council_of(NETHERBY);
    let q = off.works_quote(&school(SCHOOL_AT)).expect("priced");
    assert!(q.grant.is_none());
    let mark = off.ledger.len();
    off.submit(school(SCHOOL_AT)).expect("school");
    assert_eq!(capital(&off, mark, nb), 0);
    assert!(!chunks(&off.save_string()).contains(&"grants".to_string()));
    let mut cr = two_villages(true);
    cr.submit(Command::SetPublicWorks {
        mode: WorksMode::Creative,
        grant_p: 0,
    })
    .expect("creative");
    let q = cr.works_quote(&school(SCHOOL_AT)).expect("priced");
    assert!(q.grant.is_none(), "the subsidy pays in Creative");
}

#[test]
fn grants_switched_on_and_off_with_none_paid_leave_no_trace() {
    let mut w = World::blank(BLANK_SEED);
    w.run_until(at(1, 8, 0));
    let before = w.save_string();
    w.submit(Command::SetGrants { on: true }).expect("on");
    assert!(chunks(&w.save_string()).contains(&"grants".to_string()));
    w.submit(Command::SetGrants { on: false }).expect("off");
    assert!(!chunks(&w.save_string()).contains(&"grants".to_string()));
    assert!(!chunks(&before).contains(&"grants".to_string()));
    // The journal holds the two commands; the state is as before.
    let strip = |s: &str| -> String {
        let w = World::load_string(s).unwrap();
        format!("{:?}", w.grants)
    };
    assert_eq!(strip(&before), strip(&w.save_string()));
    assert_eq!(w.grants, Grants::default());
}

#[test]
fn the_refusal_counts_the_grant() {
    let g = blank_village(START_GRANT_P, true)
        .works_quote(&school(BLANK_SCHOOL_AT))
        .and_then(|q| q.grant)
        .expect("a grant")
        .p;
    let start = blank_start_for(g / 2);
    let mut off = blank_village(start, false);
    let e = off.submit(school(BLANK_SCHOOL_AT)).expect_err("too dear");
    assert!(e.contains("cannot afford"), "{e}");
    let mut on = blank_village(start, true);
    let pv = on.preview_building(
        "ec.school",
        ec_sim_core::PosMm::new(BLANK_SCHOOL_AT.0 * 1000, BLANK_SCHOOL_AT.1 * 1000, 0),
        0,
    );
    assert!(pv.ok, "{:?}", pv.reason);
    on.submit(school(BLANK_SCHOOL_AT)).expect("with the grant");
    assert_eq!(on.balance(Account::Parish), g - g / 2);
    // A replay of the journal gives the same world.
    let mut r = World::blank(BLANK_SEED);
    for j in &on.journal {
        r.run_until(j.tick);
        let _ = r.submit(j.command.clone());
    }
    r.run_until(on.tick);
    assert_eq!(r.state_hash(), on.state_hash());
}

#[test]
fn each_council_s_share_of_an_expansion_gets_its_own_grant() {
    let mut w = two_villages(true);
    let (nb, bk) = (w.council_of(NETHERBY), Account::Parish);
    assert!(w.places_need(nb).short() >= 6 && w.places_need(bk).short() == 0);
    let s = ec_sim::shared_report::brookside_school(&w);
    let mark = w.ledger.len();
    w.submit(Command::ProposeSchoolExpansion {
        school: s,
        seats: 30,
        partner: Some(NETHERBY),
        partner_seats: 6,
    })
    .expect("proposed");
    w.submit(Command::DecideSchoolExpansion {
        expansion: 0,
        approve: true,
    })
    .expect("agreed");
    assert_eq!(capital(&w, mark, nb), 6 * place_price_p());
    assert_eq!(capital(&w, mark, bk), 0);
    assert!(w.check_invariants().is_empty());
}

#[test]
fn defra_pays_for_properties_better_protected_and_guards_at_risk() {
    let mut l = lane(0);
    let home = l.buildings[0];
    let w = &mut l.w;
    assert!(w.at_flood_risk(home));
    let dry = dry_building(w);
    assert!(!w.at_flood_risk(dry));
    let short = w.works_quote(&short_wall()).expect("priced");
    assert!(short.grant.is_none(), "water goes round it: none protected");
    let q = w.works_quote(&tied_wall()).expect("priced");
    let g = q.grant.clone().expect("a grant");
    assert_eq!(g.scheme, Scheme::FloodDefence);
    assert_eq!(
        g.p % DEFRA_PER_PROPERTY_P,
        0,
        "a whole number of properties"
    );
    assert!(g.p < q.p);
    w.submit(tied_wall()).expect("wall");
    // Behind the wall the home is safe to its floor: no guards grant.
    assert!(!w.at_flood_risk(home));
    let gq = w
        .works_quote(&Command::FitFloodGuards { building: home })
        .expect("priced");
    assert!(gq.grant.is_none());
    assert_eq!(defra_share_p(400_000_000), 300_000_000 + 90_000_000);
}

#[test]
fn a_wall_taken_down_early_repays_the_rest_and_a_poor_parish_cannot() {
    let mut l = lane(0);
    let w = &mut l.w;
    w.submit(tied_wall()).expect("wall");
    let a = w.grants.awards[0].clone();
    w.run_until(w.tick + 7 * TICKS_PER_DAY);
    let left = a.until - w.tick;
    let due = (a.p as i128 * left as i128 / (a.until - a.at) as i128) as i64;
    let (mark, cash) = (w.ledger.len(), w.balance(Account::Parish));
    let m = w
        .submit(Command::RemoveFloodDefence { defence: 0 })
        .expect("down");
    assert!(m.contains("repaid"), "{m}");
    assert_eq!(
        moved(w, mark, Account::Parish, false, "capital grant repaid"),
        due
    );
    assert_eq!(cash - w.balance(Account::Parish), due);
    let a = &w.grants.awards[0];
    assert_eq!((a.state, a.repaid_p), (AwardState::Repaid, due));
    assert!(w.check_invariants().is_empty());
    let (_, poor) = poor_lane();
    assert!(poor.expect_err("stays up").contains("cannot take"));
}

#[test]
fn conditions_are_met_when_the_term_is_up_and_then_nothing_is_repaid() {
    let mut l = lane(0);
    let w = &mut l.w;
    w.submit(tied_wall()).expect("wall");
    // Bring the end of its term forward to tomorrow (bookkeeping only).
    let t = w.tick;
    w.grants.awards[0].until = t + TICKS_PER_DAY;
    w.run_until(t + 8 * TICKS_PER_DAY);
    let a = w.grants.awards[0].clone();
    assert_eq!(a.state, AwardState::Met);
    assert!(a.ended >= t + TICKS_PER_DAY);
    let mark = w.ledger.len();
    let m = w
        .submit(Command::RemoveFloodDefence { defence: 0 })
        .expect("down");
    assert!(!m.contains("repaid"), "{m}");
    assert_eq!(moved(w, mark, Account::Parish, false, "capital grant"), 0);
    assert_eq!(w.grants.awards[0].state, AwardState::Met);
}

#[test]
fn grants_survive_a_save() {
    let mut w = two_villages(true);
    w.submit(school(SCHOOL_AT)).expect("school");
    w.submit(bus_stop(STOP_AT)).expect("stop");
    let s = w.save_string();
    let mut b = World::load_string(&s).expect("load");
    assert_eq!(b.grants, w.grants);
    assert_eq!(b.grants.awards.len(), 2);
    let end = w.tick + 2 * TICKS_PER_DAY;
    w.run_until(end);
    b.run_until(end);
    assert_eq!(w.state_hash(), b.state_hash());
}
