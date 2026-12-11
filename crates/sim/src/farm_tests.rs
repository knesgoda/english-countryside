//! Cases found in review: run on the T-09 part 3 farm with the farm's
//! own money moved about through its ledger.

use super::*;
use crate::t09c::{farm_world, SOW_DAY};
use ec_sim_core::time::at;

/// A farm that cannot pay for its seed and fertiliser does not sow: the
/// field waits, saying why, and nothing is bought on credit it does not
/// have. Once it has the money it buys them, all at once, and sows.
#[test]
fn no_sowing_without_the_money_for_it() {
    let fw = farm_world();
    let mut w = fw.w.clone();
    w.run_until(at(SOW_DAY, 0, 0));
    let b = w.business_at(fw.farm).expect("the farm's business");
    let acct = w.business_account(b);
    // Spend all but £1,000 of what it can (the rest of its overdraft).
    let spare = w.balance(acct) - 100_000;
    let spent = w.move_money(
        acct,
        Account::External,
        spare,
        "test: spent elsewhere",
        None,
    );
    assert_eq!(spent, spare);
    let bought = |w: &World| {
        w.ledger
            .iter()
            .filter(|e| e.reason.starts_with("seed, fertiliser and sprays"))
            .count()
    };
    let before = bought(&w);
    // Mid-morning, dry: in the usual year both fields were being sown.
    w.run_until(at(SOW_DAY, 9, 15));
    for f in &w.farm.fields {
        assert_eq!(f.stage, Stage::Stubble, "{}", f.name);
        assert_eq!(f.done_m2, 0, "{}", f.name);
        assert!(!f.inputs_paid);
        assert!(
            f.waiting
                .starts_with("the farm cannot pay for the seed and fertiliser"),
            "{}: {}",
            f.name,
            f.waiting
        );
    }
    assert!(w.farm.crew.is_empty(), "nobody sent out");
    w.run_until(at(SOW_DAY, 12, 0));
    assert!(w.farm.fields.iter().all(|f| f.stage == Stage::Stubble));
    assert_eq!(bought(&w), before);
    assert!(w.check_invariants().is_empty());
    // The money comes back: the inputs are bought in full, and it sows.
    w.move_money(Account::External, acct, spare, "test: paid back", None);
    w.run_until(at(SOW_DAY + 1, 12, 0));
    assert_eq!(bought(&w), before + 2);
    let bill: i64 = w.sowing_bill_p(fw.farm);
    let paid: i64 = w
        .ledger
        .iter()
        .filter(|e| e.reason.starts_with("seed, fertiliser and sprays"))
        .map(|e| e.amount)
        .sum();
    assert_eq!(paid, bill);
    for f in &w.farm.fields {
        assert!(f.stage >= Stage::Sown, "{}: {}", f.name, f.waiting);
    }
    assert!(w.check_invariants().is_empty());
}
