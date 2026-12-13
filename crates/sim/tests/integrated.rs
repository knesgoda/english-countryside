//! Section 65 (T-33 at G4): defects found by running the built features
//! together in one world, each kept here as a test.

use ec_sim::review;
use ec_sim_core::time::fmt_hm;

/// The seed-52 region (the G4 review scene) lived in for ten days: no
/// child is ever without a responsible adult. Found by the integrated run:
/// on day 9 a mother at home with her three-year-old (who has no school
/// place) could not leave him to collect his brother and sister, so she
/// waited, gave up, and they were fetched only when the other mother came
/// home from work at 18:42, after the school's late care had closed.
#[test]
fn every_child_is_looked_after_for_ten_days_in_the_region() {
    let mut w = review::scene().w;
    let end = 10 * 86_400;
    while w.tick < end {
        let t = w.tick;
        w.run_until(t + 600);
        let bad = w.care_violations();
        assert!(bad.is_empty(), "{}: {bad:?}", fmt_hm(w.tick));
    }
}
