//! Who was at fault, arrest and the seized car (SYS-27 COL-04, T-31 G2
//! part 2).

use ec_sim::police::{stop_mm, LIMIT_MM_S};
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
