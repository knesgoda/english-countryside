//! Section 64: wild animals at every distance, with their names (T-34 at G4).

use ec_placeholder_view::t34g4;
use ec_placeholder_view::wildview::{compass, tier, Eye, Tier, BODY_M, MARK_M};
use ec_placeholder_view::P3;

#[test]
fn the_compass_points() {
    // Checked against the points of the compass, not the view's own sums.
    assert_eq!(compass(0.0, 10.0), "north");
    assert_eq!(compass(10.0, 10.0), "north-east");
    assert_eq!(compass(10.0, 0.0), "east");
    assert_eq!(compass(10.0, -10.0), "south-east");
    assert_eq!(compass(0.0, -10.0), "south");
    assert_eq!(compass(-10.0, -10.0), "south-west");
    assert_eq!(compass(-10.0, 0.0), "west");
    assert_eq!(compass(-10.0, 10.0), "north-west");
    // Either side of 22.5 degrees east of north.
    let (a, b) = (22.4f32.to_radians(), 22.6f32.to_radians());
    assert_eq!(compass(a.sin(), a.cos()), "north");
    assert_eq!(compass(b.sin(), b.cos()), "north-east");
}

#[test]
fn how_far_up_decides_how_animals_are_drawn() {
    let eye = |dist_m: f32, street: bool| Eye {
        at: P3::default(),
        dist_m,
        street,
    };
    assert_eq!(tier(eye(0.0, true)), Tier::Body);
    // At street level always themselves, whatever the aerial distance was.
    assert_eq!(tier(eye(5000.0, true)), Tier::Body);
    assert_eq!(tier(eye(BODY_M, false)), Tier::Body);
    assert_eq!(tier(eye(BODY_M + 1.0, false)), Tier::Marker);
    assert_eq!(tier(eye(MARK_M, false)), Tier::Marker);
    assert_eq!(tier(eye(MARK_M + 1.0, false)), Tier::Count);
}

#[test]
fn a_night_watched_from_four_eyes_every_minute() {
    let rep = t34g4::report(t34g4::SEED);
    let bad: Vec<String> = rep
        .checks
        .iter()
        .filter(|c| !c.pass)
        .map(|c| format!("{}: {}", c.name, c.detail))
        .collect();
    assert!(bad.is_empty(), "{bad:#?}");
    assert_eq!(rep.checks.len(), 14);
    assert!(rep.minutes >= 14 * 60);
    // Saves for the pictures.
    for n in ["street_named", "markers", "counts"] {
        assert!(rep.snaps.iter().any(|s| s.0 == n), "no {n} save");
    }
}

/// Review: when the last note told has been trimmed from the journal
/// (only the newest are kept), every note still there came after it, even
/// one made in the same minute.
#[test]
fn notes_after_one_trimmed_away_are_all_new() {
    use ec_placeholder_view::wildview::new_notes;
    use ec_sim::wildlife::Note;
    use ec_sim_core::ids::AnimalId;
    let mut w = ec_sim::World::blank(7);
    let note = |at, text: &str| Note {
        at,
        animal: AnimalId(1),
        text: text.into(),
    };
    let told = note(100, "told");
    w.wild_journal.notes = vec![note(100, "born the same minute"), note(90, "seen again")];
    let fresh: Vec<&str> = new_notes(&w, Some(&told))
        .into_iter()
        .map(|n| n.text.as_str())
        .collect();
    assert_eq!(fresh, vec!["born the same minute", "seen again"]);
}
