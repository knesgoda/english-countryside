//! T-30 G2 (junction controls under fixed demand): the headless report's
//! checks all pass, and the comparison is the same every time.

use ec_sim::t30;

#[test]
fn junction_controls_under_fixed_demand_pass_every_check() {
    let rep = t30::report(t30::T30_SEED);
    let failed: Vec<String> = rep
        .checks
        .iter()
        .filter(|c| !c.pass)
        .map(|c| format!("{}: {}", c.name, c.detail))
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
    assert!(rep.checks.len() >= 30);
    // The same seed gives the same comparison.
    let again = t30::report(t30::T30_SEED);
    let hashes = |r: &t30::T30Report| -> Vec<u64> {
        r.scenarios
            .iter()
            .flat_map(|s| s.2.iter().map(|o| o.final_hash))
            .collect()
    };
    assert_eq!(hashes(&rep), hashes(&again));
}
