//! Section 65 (T-33 at G4): the built features together in one region.

use ec_placeholder_view::t33g4;

/// The whole play-through, two weeks lived: every check passes.
#[test]
fn the_g4_region_play_through_passes_every_check() {
    let r = t33g4::run(t33g4::DAYS);
    let failed: Vec<String> = t33g4::checks(&r)
        .iter()
        .filter(|c| !c.pass)
        .map(|c| format!("{}: {}", c.name, c.detail))
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
    assert_eq!(t33g4::checks(&r).len(), 13);
    // The report names every step and what the run exercised.
    let md = t33g4::markdown(&r, "test", "now");
    assert!(md.contains("13 of 13 checks pass"), "{md}");
    for st in &r.steps {
        assert!(md.contains(&st.what), "{}", st.what);
    }
    assert!(md.contains("GP-096"));
}
