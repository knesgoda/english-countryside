//! Section 64 (T-34 at G4): wild animals at every distance, with their
//! names, in the view.
//!
//! What is drawn comes from `ec_placeholder_view::wildview` for the eye
//! (the aerial camera's distance, or standing in the street): each animal
//! as itself up close, a marker further up, a count by district from far
//! up, journal animals always with their name tag, and a pin where each
//! followed animal was last seen. Tags, pins and counts are written on the
//! screen beside their place. Nothing here changes the world.

use crate::street_view::{Mode, Viewer};
use bevy::prelude::*;
use ec_placeholder_view::wildview::{self, Eye, Tier, WildView};
use ec_placeholder_view::P3;

/// How big the text is: normal, larger, largest (Ctrl+F4).
pub const TEXT_SCALES: [f32; 3] = [1.0, 1.3, 1.6];

/// The view's text size (not saved with the world: a setting of the
/// player's, for the settings menu at G5).
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextSize(pub usize);

impl TextSize {
    pub fn scale(self) -> f32 {
        TEXT_SCALES[self.0 % TEXT_SCALES.len()]
    }
    pub fn next(self) -> TextSize {
        TextSize((self.0 + 1) % TEXT_SCALES.len())
    }
    pub fn label(self) -> &'static str {
        ["normal", "larger", "largest"][self.0 % 3]
    }
}

/// The animals as drawn this frame, for this eye (worked out once).
#[derive(Resource, Default, Debug, Clone)]
pub struct WildNow {
    pub eye: Option<Eye>,
    pub view: WildView,
}

/// The eye: where the walker stands at street level (or from a seat), or
/// where the aerial camera looks and how far out it is.
pub fn eye(view: &Viewer, focus: Vec3, dist: f32) -> Eye {
    let at = |v: Vec3| P3 {
        x: v.x,
        y: -v.z,
        z: 0.0,
    };
    match view.mode {
        Mode::Aerial => Eye {
            at: at(focus),
            dist_m: dist,
            street: false,
        },
        Mode::Street => Eye {
            at: at(view.walker.at),
            dist_m: 0.0,
            street: true,
        },
        // Riding: the camera keeps its focus on the seat.
        Mode::Ride(_) => Eye {
            at: at(focus),
            dist_m: 0.0,
            street: true,
        },
    }
}

/// How many followed animals the street view names where they are.
pub const WHEREABOUTS: usize = 3;

/// At street level, where the followed animals are from here, in words
/// ("Ember (fox): 40 m north-east; out hunting"), the first few in the
/// journal's order. Nothing from the air (the map shows them there).
pub fn whereabouts_lines(w: &ec_sim::World, eye: Option<Eye>) -> Vec<String> {
    let Some(e) = eye.filter(|e| e.street) else {
        return Vec::new();
    };
    w.wild_journal
        .entries
        .iter()
        .filter(|x| x.tracked)
        .take(WHEREABOUTS)
        .map(|x| wildview::whereabouts(w, x.animal, e.at))
        .collect()
}

/// A marker's size (m) for an aerial camera `dist_m` out: about the same
/// size on the screen at any distance.
pub fn marker_m(dist_m: f32) -> f32 {
    (dist_m * 0.012).max(1.0)
}

/// How near a click must be to pick an animal (mm): 4 m up close, the
/// marker's size from further up.
pub fn pick_mm(eye: Option<Eye>) -> i64 {
    let m = match eye {
        Some(e) if !e.street && wildview::tier(e) != Tier::Body => marker_m(e.dist_m) * 1.5,
        _ => 4.0,
    };
    (m.max(4.0) * 1000.0) as i64
}

/// One line written on the screen beside a place on the map.
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    pub at: P3,
    pub text: String,
    /// A journal animal out now (white), or a pin or count (grey).
    pub bright: bool,
}

/// The lines to write: each journal animal's tag, each pin's "last seen",
/// each district's count. Journal animals first (most wanted when there
/// are more than can be written).
pub fn labels(v: &WildView) -> Vec<Label> {
    let mut out = Vec::new();
    for m in v.marks.iter().filter(|m| m.tag.is_some()) {
        out.push(Label {
            at: m.pos,
            text: m.tag.clone().unwrap_or_default(),
            bright: true,
        });
    }
    for p in &v.last_seen {
        out.push(Label {
            at: p.pos,
            text: format!(
                "{}: last seen here {}",
                p.tag,
                ec_sim_core::time::fmt_hm(p.at)
            ),
            bright: false,
        });
    }
    for c in &v.counts {
        out.push(Label {
            at: c.pos,
            text: c.text.clone(),
            bright: false,
        });
    }
    out
}

/// The screen's name tags: a fixed number, reused each frame.
pub const TAGS: usize = 40;
#[derive(Component)]
pub struct WildTag(pub usize);

#[cfg(test)]
mod tests {
    use super::*;
    use ec_placeholder_view::wildview::{LastSeenPin, WildCount, WildMark};
    use ec_sim::wildlife::Species;
    use ec_sim_core::ids::AnimalId;

    #[test]
    fn the_eye_is_the_walker_in_the_street_and_the_camera_above() {
        let mut view = Viewer::default();
        let up = eye(&view, Vec3::new(10.0, 0.0, -20.0), 400.0);
        assert!(!up.street);
        assert_eq!((up.at.x, up.at.y, up.dist_m), (10.0, 20.0, 400.0));
        view.mode = Mode::Street;
        view.walker.at = Vec3::new(-5.0, 0.0, 7.0);
        let st = eye(&view, Vec3::ZERO, 400.0);
        assert!(st.street);
        assert_eq!((st.at.x, st.at.y), (-5.0, -7.0));
        assert_eq!(wildview::tier(st), Tier::Body);
        // Riding: the seat, which the camera keeps as its focus.
        view.mode = Mode::Ride(crate::street_view::Vehicle::Bus(ec_sim_core::ids::BusId(0)));
        let seat = eye(&view, Vec3::new(3.0, 0.0, 4.0), 2.0);
        assert!(seat.street);
        assert_eq!((seat.at.x, seat.at.y), (3.0, -4.0));
    }

    #[test]
    fn markers_stay_the_same_size_on_the_screen_and_are_as_easy_to_click() {
        assert!((marker_m(400.0) / 400.0 - marker_m(1200.0) / 1200.0).abs() < 1e-6);
        let e = |d: f32| {
            Some(Eye {
                at: P3::default(),
                dist_m: d,
                street: false,
            })
        };
        assert_eq!(pick_mm(e(100.0)), 4_000, "itself: 4 m");
        assert!(pick_mm(e(1200.0)) > 20_000, "a marker far up: its size");
        assert_eq!(pick_mm(None), 4_000);
    }

    #[test]
    fn tags_pins_and_counts_are_written_journal_animals_first() {
        let v = WildView {
            marks: vec![
                WildMark {
                    id: AnimalId(1),
                    species: Species::Fox,
                    pos: P3::default(),
                    tier: Tier::Marker,
                    journal: false,
                    followed: false,
                    tag: None,
                },
                WildMark {
                    id: AnimalId(2),
                    species: Species::Fox,
                    pos: P3::default(),
                    tier: Tier::Marker,
                    journal: true,
                    followed: true,
                    tag: Some("Ember (fox)".into()),
                },
            ],
            counts: vec![WildCount {
                cell: (0, 0),
                pos: P3::default(),
                counts: vec![(Species::Hedgehog, 3)],
                text: "3 hedgehogs".into(),
            }],
            last_seen: vec![LastSeenPin {
                id: AnimalId(3),
                pos: P3::default(),
                at: 0,
                tag: "Willow (roe deer)".into(),
                status: "lying up in cover".into(),
            }],
        };
        let ls = labels(&v);
        let texts: Vec<&str> = ls.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(
            texts,
            vec![
                "Ember (fox)",
                "Willow (roe deer): last seen here Day 1 00:00",
                "3 hedgehogs"
            ]
        );
        assert!(ls[0].bright && !ls[1].bright);
    }

    #[test]
    fn followed_animals_are_placed_in_words_only_at_street_level() {
        use ec_placeholder_view::t34g4;
        let rep = t34g4::report(t34g4::SEED);
        let (_, _, save, at) = rep
            .snaps
            .iter()
            .find(|s| s.0 == "street_named")
            .expect("the street picture's save");
        let w = ec_sim::World::load_string(save).expect("opens");
        let street = Some(Eye {
            at: *at,
            dist_m: 0.0,
            street: true,
        });
        let lines = whereabouts_lines(&w, street);
        let followed = w.wild_journal.entries.iter().filter(|e| e.tracked).count();
        assert_eq!(lines.len(), followed.min(WHEREABOUTS));
        assert!(!lines.is_empty());
        for l in &lines {
            assert!(l.contains(" ("), "named with its kind: {l}");
        }
        let above = Some(Eye {
            at: *at,
            dist_m: 400.0,
            street: false,
        });
        assert!(whereabouts_lines(&w, above).is_empty());
        assert!(whereabouts_lines(&w, None).is_empty());
    }

    #[test]
    fn text_comes_in_three_sizes() {
        let mut t = TextSize::default();
        assert_eq!(t.scale(), 1.0);
        t = t.next();
        assert_eq!((t.scale(), t.label()), (1.3, "larger"));
        t = t.next().next();
        assert_eq!(t, TextSize(0));
    }
}
