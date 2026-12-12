//! Cases found in review that need the crate's own hooks.

use super::*;
use crate::villages_report::{brookside_managed, build_netherby, found_netherby};
use ec_sim_core::time::{at, TICKS_PER_DAY};

/// Review finding: arrears owed to one council, carried into a household
/// in another council's village, are still paid to the council they are
/// owed to.
#[test]
fn arrears_carried_to_another_village_go_back_to_their_council() {
    let (mut w, day) = brookside_managed();
    found_netherby(&mut w);
    assert!(build_netherby(&mut w).is_empty());
    w.run_until(at(day + 6, 0, 0));
    let nb = Account::Council(1);
    let in_village = |w: &World, v: u32| {
        w.households
            .iter()
            .filter(|h| !h.members.is_empty() && w.village_of_place(h.home) == VillageId(v))
            .map(|h| h.id)
            .collect::<Vec<_>>()
    };
    let from = in_village(&w, 1)[0];
    let to = *in_village(&w, 0)
        .iter()
        .max_by_key(|h| (w.households[h.index()].cash_p, h.index()))
        .unwrap();
    // The Netherby household has spent its money and is behind with its
    // rent: owed to the council of its own village.
    let cash = w.households[from.index()].cash_p;
    w.move_money(
        Account::Household(from),
        Account::External,
        cash,
        "test",
        None,
    );
    let owed = 12_345;
    w.budget_mut(from).arrears_p += owed;
    // Its last people move in with a Brookside household, debts and all.
    w.wind_up_into(from, to, "moved in");
    assert_eq!(w.budget(to).arrears_p, owed);
    assert_eq!(w.arrears_owed(to), vec![(Account::Parish, 0), (nb, owed)]);
    assert!(
        w.region_violations().is_empty(),
        "{:?}",
        w.region_violations()
    );
    // Saved and loaded, the debt is still Netherby's.
    let w2 = World::load_string(&w.save_string()).expect("load");
    assert_eq!(w2.arrears_owed(to), w.arrears_owed(to));
    let mark = w.ledger.len();
    let t = w.tick;
    w.run_until(t + 8 * TICKS_PER_DAY);
    let back: Vec<_> = w.ledger[mark..]
        .iter()
        .filter(|e| e.from == Account::Household(to) && e.reason == "rent arrears")
        .map(|e| (e.to, e.amount))
        .collect();
    assert_eq!(back, vec![(nb, owed)], "repaid to Netherby's council");
    assert!(w.region.owed.is_empty());
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}
