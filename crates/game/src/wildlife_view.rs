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
use ec_sim_core::ids::AnimalId;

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

/// Reduced motion (Ctrl+Shift+F4): the camera following an animal (or a
/// person or a handcart) holds still and recentres in one cut when what it
/// follows nears the edge of the view, instead of gliding with it. A view
/// setting, like the text size.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReducedMotion(pub bool);

/// How far what is followed may get from the middle of the view (as a
/// share of the camera's distance) before a reduced-motion cut.
pub const CUT_SHARE: f32 = 0.35;

/// The camera's next focus when following `goal`: a glide (`k` of the way
/// there), or with reduced motion no movement until a cut is needed.
pub fn follow_step(focus: Vec3, goal: Vec3, dist: f32, k: f32, reduced: bool) -> Vec3 {
    if !reduced {
        return focus.lerp(goal, k);
    }
    if focus.distance(goal) > dist * CUT_SHARE {
        goal
    } else {
        focus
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
/// journal's order, those still living first. Nothing from the air (the
/// map shows them there).
pub fn whereabouts_lines(w: &ec_sim::World, eye: Option<Eye>, view: &WildView) -> Vec<String> {
    let Some(e) = eye.filter(|e| e.street) else {
        return Vec::new();
    };
    // The living first (those that died or left after), each in journal
    // order.
    let t = w.tick;
    let mut followed: Vec<AnimalId> = w
        .wild_journal
        .entries
        .iter()
        .filter(|x| x.tracked)
        .map(|x| x.animal)
        .collect();
    followed.sort_by_key(|id| !w.animal(*id).is_some_and(|a| a.here_at(t)));
    followed
        .into_iter()
        .take(WHEREABOUTS)
        .map(|id| wildview::whereabouts_tagged(w, id, e.at, &view.tags))
        .collect()
}

/// A marker's size (m) for an aerial camera `dist_m` out: about the same
/// size on the screen at any distance.
pub fn marker_m(dist_m: f32) -> f32 {
    (dist_m * 0.012).max(1.0)
}

/// A marker as a click finds it: the animal, the ground point under the
/// middle of its ring as seen from the camera (map m), the foot of its post
/// (where the animal is) and the ring's radius there.
pub type MarkerHit = (AnimalId, P3, P3, f32);

/// Where each drawn marker can be clicked, for a camera at `cam` (world
/// m) and markers of `size` m. Only markers: an animal counted in its
/// district is not drawn on its own and cannot be clicked. `None` up close,
/// where each animal is drawn as itself and picked within 4 m.
pub fn marker_hits(view: &WildView, eye: Option<Eye>, cam: Vec3) -> Option<Vec<MarkerHit>> {
    let e = eye?;
    if wildview::tier(e) == Tier::Body {
        return None;
    }
    let size = marker_m(e.dist_m);
    let mut out = Vec::new();
    for m in view.marks.iter().filter(|m| m.tier != Tier::Body) {
        // The ring sits on a post 3 sizes tall (as drawn).
        let top = Vec3::new(m.pos.x, m.pos.z + size * 3.0, -m.pos.y);
        if cam.y <= top.y + 0.1 {
            continue;
        }
        let k = cam.y / (cam.y - top.y);
        let g = cam + (top - cam) * k;
        out.push((
            m.id,
            P3 {
                x: g.x,
                y: -g.z,
                z: 0.0,
            },
            m.pos,
            size * k,
        ));
    }
    Some(out)
}

/// The marker a click on the ground at `c` (map m) is on: the nearest
/// whose ring (or the foot of whose post) is within its radius.
pub fn pick_marker(hits: &[MarkerHit], c: P3) -> Option<AnimalId> {
    let d = |a: P3| ((a.x - c.x).powi(2) + (a.y - c.y).powi(2)).sqrt();
    hits.iter()
        .filter_map(|(id, ring, foot, r)| {
            let near = d(*ring).min(d(*foot));
            (near <= *r).then_some((near, *id))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
        .map(|(_, id)| id)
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

/// Whether a point projected onto the screen is on it (a label for
/// something off the screen is not written).
pub fn on_screen(px: Vec2, size: Vec2) -> bool {
    px.x >= 0.0 && px.y >= 0.0 && px.x <= size.x && px.y <= size.y
}

/// Where to write a label of `width` x `height` px whose place is at `px`:
/// beside it (to its right, or its left when `left`), moved down a line at
/// a time past labels already written there (two animals close together
/// keep both names readable).
pub fn place_label(px: Vec2, width: f32, height: f32, taken: &[Rect], left: bool) -> Rect {
    let x0 = if left { px.x - 6.0 - width } else { px.x + 6.0 };
    let mut r = Rect::from_corners(Vec2::new(x0, px.y - height), Vec2::new(x0 + width, px.y));
    for _ in 0..12 {
        if !taken.iter().any(|t| !t.intersect(r).is_empty()) {
            break;
        }
        r.min.y += height;
        r.max.y += height;
    }
    r
}

/// A panel's rectangle on the screen (logical px) from its laid-out
/// centre and size (physical px).
pub fn panel_rect(centre: Vec2, size: Vec2, inverse_scale: f32) -> Rect {
    Rect::from_center_size(centre * inverse_scale, size * inverse_scale)
}

/// Whether a label would be written over a panel (then it is left out:
/// the panel's text stays readable and the label is not half hidden).
pub fn under_panel(label: Rect, panels: &[Rect]) -> bool {
    panels.iter().any(|p| !p.intersect(label).is_empty())
}

/// About how wide a label is (px) in the 12 px font at `scale`.
pub fn label_width(text: &str, scale: f32) -> f32 {
    (text.chars().count() as f32 * 7.3 + 6.0) * scale
}

/// What the view has told of the journal's notes: the world (its number
/// in the session) and the last note told.
pub type NotesTold = Option<(u32, Option<ec_sim::wildlife::Note>)>;

/// The journal notes to show as notices now, and what has then been told.
/// A world just opened (or the first frame) tells nothing old.
pub fn notices_due(w: &ec_sim::World, told: &NotesTold, world_no: u32) -> (Vec<String>, NotesTold) {
    let fresh = match told {
        Some((no, last)) if *no == world_no => wildview::new_notes(w, last.as_ref())
            .into_iter()
            .map(wildview::notice)
            .collect(),
        _ => Vec::new(),
    };
    (
        fresh,
        Some((world_no, w.wild_journal.notes.last().cloned())),
    )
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
    fn markers_stay_the_same_size_on_the_screen_and_a_click_on_one_picks_it() {
        assert!((marker_m(400.0) / 400.0 - marker_m(1200.0) / 1200.0).abs() < 1e-6);
        let e = |d: f32| {
            Some(Eye {
                at: P3::default(),
                dist_m: d,
                street: false,
            })
        };
        let at = |x: f32, y: f32| P3 { x, y, z: 0.0 };
        let mark = |id: u32, pos: P3| WildMark {
            id: AnimalId(id),
            species: Species::Hedgehog,
            pos,
            tier: Tier::Marker,
            journal: false,
            followed: false,
            tag: None,
        };
        let v = WildView {
            marks: vec![mark(1, at(100.0, 50.0)), mark(2, at(300.0, 50.0))],
            counts: vec![WildCount {
                cell: (0, 0),
                pos: at(125.0, 125.0),
                counts: vec![(Species::Fox, 1)],
                text: "1 fox".into(),
            }],
            last_seen: vec![],
            ..Default::default()
        };
        // Up close each is itself (picked within 4 m elsewhere).
        assert_eq!(marker_hits(&v, e(100.0), Vec3::new(100.0, 80.0, 0.0)), None);
        // 400 m out, south of them, looking north.
        let cam = Vec3::new(100.0, 400.0, 250.0);
        let hits = marker_hits(&v, e(400.0), cam).expect("markers");
        assert_eq!(hits.len(), 2);
        let (_, ring, _, r) = hits[0];
        // The ring is up its post, so it is seen further north on the ground.
        assert!(ring.y > 55.0 && (ring.x - 100.0).abs() < 1e-3, "{ring:?}");
        assert!(r > marker_m(400.0));
        assert_eq!(pick_marker(&hits, ring), Some(AnimalId(1)));
        assert_eq!(
            pick_marker(&hits, at(100.0, 50.0)),
            Some(AnimalId(1)),
            "the post's foot"
        );
        assert_eq!(pick_marker(&hits, at(200.0, 50.0)), None, "between them");
        // The district's count is not a marker: nothing to pick there.
        assert_eq!(pick_marker(&hits, at(125.0, 125.0)), None);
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
            ..Default::default()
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
        let seen = |w: &ec_sim::World, e: Option<Eye>| match e {
            Some(e) => wildview::wild_view(w, e),
            None => WildView::default(),
        };
        let lines = whereabouts_lines(&w, street, &seen(&w, street));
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
        assert!(whereabouts_lines(&w, above, &seen(&w, above)).is_empty());
        assert!(whereabouts_lines(&w, None, &WildView::default()).is_empty());
        // Review: animals that died or left come after the living. Three
        // followed first in the journal die; the living are still named.
        let mut w = w;
        let t = w.tick;
        let dead: Vec<AnimalId> = (0..w.wildlife.animals.len() as u32)
            .map(AnimalId)
            .filter(|id| {
                w.journal_entry(*id).is_none() && w.animal(*id).is_some_and(|a| a.here_at(t))
            })
            .take(WHEREABOUTS)
            .collect();
        for (k, id) in dead.iter().enumerate() {
            let a = &mut w.wildlife.animals[id.index()];
            a.fate = ec_sim::wildlife::Fate::Died;
            a.fate_at = t - 60;
            let mut e = w.wild_journal.entries[0].clone();
            e.animal = *id;
            e.name = format!("Gone{k}");
            e.tracked = true;
            w.wild_journal.entries.insert(0, e);
        }
        let lines = whereabouts_lines(&w, street, &seen(&w, street));
        assert_eq!(lines.len(), WHEREABOUTS);
        for l in &lines {
            assert!(!l.starts_with("Gone"), "the living first: {lines:?}");
        }
    }

    #[test]
    fn labels_close_together_are_written_one_under_another() {
        let size = Vec2::new(1600.0, 900.0);
        assert!(on_screen(Vec2::new(10.0, 10.0), size));
        assert!(!on_screen(Vec2::new(-1.0, 10.0), size));
        assert!(!on_screen(Vec2::new(10.0, 901.0), size));
        let w = label_width("Bramble (hedgehog ANI-0018)", 1.0);
        let a = place_label(Vec2::new(100.0, 200.0), w, 16.0, &[], false);
        let b = place_label(Vec2::new(104.0, 203.0), w, 16.0, &[a], false);
        assert!(a.intersect(b).is_empty(), "{a:?} {b:?}");
        assert!(b.min.y >= a.max.y);
        // Far apart: each beside its own place.
        let c = place_label(Vec2::new(600.0, 200.0), w, 16.0, &[a, b], false);
        assert_eq!(c.min, Vec2::new(606.0, 184.0));
        // Or to its left (when the right is under a panel).
        let d = place_label(Vec2::new(600.0, 200.0), 100.0, 16.0, &[], true);
        assert_eq!((d.min.x, d.max.x), (494.0, 594.0));
        // A label over a panel is left out.
        let panel = panel_rect(Vec2::new(400.0, 100.0), Vec2::new(800.0, 200.0), 0.5);
        assert_eq!(panel, Rect::new(0.0, 0.0, 400.0, 100.0));
        assert!(under_panel(a, &[Rect::new(0.0, 150.0, 200.0, 250.0)]));
        assert!(!under_panel(c, &[panel]));
    }

    #[test]
    fn each_note_is_told_once_and_a_save_opened_tells_nothing_old() {
        use ec_sim::wildlife::Note;
        let mut w = ec_sim::World::blank(7);
        let note = |at, text: &str| Note {
            at,
            animal: AnimalId(1),
            text: text.into(),
        };
        w.wild_journal.notes.push(note(10, "old"));
        // The first frame: nothing old.
        let (now, told) = notices_due(&w, &None, 1);
        assert!(now.is_empty());
        w.wild_journal.notes.push(note(20, "Bramble was born"));
        w.wild_journal.notes.push(note(20, "Ember died"));
        let (now, told) = notices_due(&w, &told, 1);
        assert_eq!(
            now,
            vec![
                "Wildlife journal: Bramble was born",
                "Wildlife journal: Ember died"
            ]
        );
        let (now, told) = notices_due(&w, &told, 1);
        assert!(now.is_empty(), "told once");
        // Another world opened (F9): its notes are old news.
        w.wild_journal.notes.push(note(30, "Willow seen again"));
        let (now, _) = notices_due(&w, &told, 2);
        assert!(now.is_empty());
    }

    #[test]
    fn reduced_motion_holds_the_camera_still_then_cuts() {
        let at = Vec3::ZERO;
        let near = Vec3::new(10.0, 0.0, 0.0);
        let far = Vec3::new(50.0, 0.0, 0.0);
        // Gliding: a step of the way every frame.
        assert_eq!(
            follow_step(at, near, 100.0, 0.1, false),
            Vec3::new(1.0, 0.0, 0.0)
        );
        // Reduced: still while it is near the middle of the view...
        assert_eq!(follow_step(at, near, 100.0, 0.1, true), at);
        // ...then straight there in one cut, never in between.
        assert_eq!(follow_step(at, far, 100.0, 0.1, true), far);
        // Up close the view is small, so the cut comes sooner.
        assert_eq!(follow_step(at, near, 20.0, 0.1, true), near);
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
