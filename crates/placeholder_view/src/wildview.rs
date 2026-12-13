//! Section 64 (T-34 at G4): wild animals at every distance.
//!
//! What the view draws of the wild animals for a camera, read from the
//! world and never written back. Up close (at street level, or with the
//! camera low over the village) each animal out in the open is drawn as
//! itself; further up, as a marker; from far up, those not in the journal
//! are counted by 250 m district, while journal animals keep a marker with
//! their name. A followed animal that cannot be seen has a pin where it was
//! last seen, saying why it cannot be seen. Nothing is drawn where an animal
//! is not.

use crate::{p3, P3};
use ec_sim::wildlife::{Note, Seen, Species};
use ec_sim::World;
use ec_sim_core::ids::AnimalId;
use ec_sim_core::Tick;
use std::collections::BTreeMap;

/// The aerial camera this close (m) or closer: each animal drawn as itself.
pub const BODY_M: f32 = 150.0;
/// Up to this: a marker each. Further: counted by district (journal animals
/// keep their marker).
pub const MARK_M: f32 = 700.0;
/// The districts animals are counted in from far up (m).
pub const DISTRICT_M: f32 = 250.0;

/// Where the view is looking from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    /// What the aerial camera looks at, or where the walker stands.
    pub at: P3,
    /// The aerial camera's distance (m); ignored at street level.
    pub dist_m: f32,
    pub street: bool,
}

/// How an animal is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    /// Itself, life-size.
    Body,
    /// A marker that stays the same size on the screen.
    Marker,
    /// In its district's count.
    Count,
}

/// An animal out in the open, as drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct WildMark {
    pub id: AnimalId,
    pub species: Species,
    pub pos: P3,
    pub tier: Tier,
    /// In the journal (named or followed).
    pub journal: bool,
    /// Followed (tracked) in the journal.
    pub followed: bool,
    /// Its name tag (journal animals only): name and kind in words.
    pub tag: Option<String>,
}

/// Animals not in the journal counted in a district (from far up).
#[derive(Clone, Debug, PartialEq)]
pub struct WildCount {
    /// The district's cell (x, y) and its middle.
    pub cell: (i64, i64),
    pub pos: P3,
    /// How many of each kind are out there (only kinds with some).
    pub counts: Vec<(Species, u32)>,
    /// "3 hedgehogs, 1 fox".
    pub text: String,
}

/// A followed animal that cannot be seen: where it was last seen and why
/// it cannot be seen now.
#[derive(Clone, Debug, PartialEq)]
pub struct LastSeenPin {
    pub id: AnimalId,
    pub pos: P3,
    pub at: Tick,
    pub tag: String,
    /// "in its earth since 05:12 (cannot be seen)..."
    pub status: String,
}

/// Everything drawn of the wild animals for one eye.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WildView {
    pub marks: Vec<WildMark>,
    pub counts: Vec<WildCount>,
    pub last_seen: Vec<LastSeenPin>,
    /// Every journal animal's tag (worked out once for the view).
    pub tags: BTreeMap<AnimalId, String>,
}

/// How everything out is drawn for `eye` (journal animals are never only
/// counted: see [`WildView`]).
pub fn tier(eye: Eye) -> Tier {
    if eye.street || eye.dist_m <= BODY_M {
        Tier::Body
    } else if eye.dist_m <= MARK_M {
        Tier::Marker
    } else {
        Tier::Count
    }
}

/// A journal animal's name tag: its name and kind in words ("Ember (fox)"),
/// "a followed fox" if unnamed; where another journal animal would have the
/// same tag, its number too ("Rusty (fox ANI-0004)").
pub fn tags(w: &World) -> BTreeMap<AnimalId, String> {
    let mut plain: BTreeMap<AnimalId, String> = BTreeMap::new();
    for e in &w.wild_journal.entries {
        let Some(a) = w.animal(e.animal) else {
            continue;
        };
        let kind = a.species.name();
        plain.insert(
            e.animal,
            if e.name.is_empty() {
                format!("a followed {kind}")
            } else {
                format!("{} ({kind})", e.name)
            },
        );
    }
    let mut seen: BTreeMap<&str, u32> = BTreeMap::new();
    for t in plain.values() {
        *seen.entry(t.as_str()).or_default() += 1;
    }
    let shared: Vec<String> = seen
        .into_iter()
        .filter(|(_, n)| *n > 1)
        .map(|(t, _)| t.to_string())
        .collect();
    plain
        .into_iter()
        .map(|(id, t)| {
            if shared.contains(&t) {
                let kind = w.animal(id).map(|a| a.species.name()).unwrap_or("animal");
                let name = w
                    .journal_entry(id)
                    .map(|e| e.name.clone())
                    .unwrap_or_default();
                if name.is_empty() {
                    (id, format!("a followed {kind} ({id})"))
                } else {
                    (id, format!("{name} ({kind} {id})"))
                }
            } else {
                (id, t)
            }
        })
        .collect()
}

/// "3 hedgehogs, 1 fox".
fn count_text(counts: &[(Species, u32)]) -> String {
    counts
        .iter()
        .map(|(s, n)| {
            if *n == 1 {
                format!("1 {}", s.name())
            } else {
                format!("{n} {}", s.plural())
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// What is drawn of the wild animals for `eye`, now.
pub fn wild_view(w: &World, eye: Eye) -> WildView {
    let t = w.tick;
    let all = tier(eye);
    let tags = tags(w);
    let mut v = WildView::default();
    let mut districts: BTreeMap<(i64, i64), BTreeMap<Species, u32>> = BTreeMap::new();
    for (id, species, at) in w.wild_visible(t) {
        let entry = w.journal_entry(id);
        let journal = entry.is_some();
        let pos = p3(at);
        let tier = if journal && all == Tier::Count {
            Tier::Marker
        } else {
            all
        };
        if tier == Tier::Count {
            let cell = (
                (pos.x / DISTRICT_M).floor() as i64,
                (pos.y / DISTRICT_M).floor() as i64,
            );
            *districts
                .entry(cell)
                .or_default()
                .entry(species)
                .or_default() += 1;
            continue;
        }
        v.marks.push(WildMark {
            id,
            species,
            pos,
            tier,
            journal,
            followed: entry.is_some_and(|e| e.tracked),
            tag: tags.get(&id).cloned(),
        });
    }
    for (cell, kinds) in districts {
        let counts: Vec<(Species, u32)> = kinds.into_iter().collect();
        v.counts.push(WildCount {
            cell,
            pos: P3 {
                x: (cell.0 as f32 + 0.5) * DISTRICT_M,
                y: (cell.1 as f32 + 0.5) * DISTRICT_M,
                z: 0.0,
            },
            text: count_text(&counts),
            counts,
        });
    }
    // Followed animals that cannot be seen: where they were last seen.
    for e in w.wild_journal.entries.iter().filter(|e| e.tracked) {
        if w.animal_visible(e.animal, t) {
            continue;
        }
        let Some((at, p)) = w.animal_last_seen(e.animal, t) else {
            continue;
        };
        let status = w.animal_status(e.animal, t);
        v.last_seen.push(LastSeenPin {
            id: e.animal,
            pos: p3(p),
            at,
            tag: tags.get(&e.animal).cloned().unwrap_or_default(),
            status,
        });
    }
    v.tags = tags;
    v
}

/// The compass point (of 8) for a move of (dx east, dy north).
pub fn compass(dx: f32, dy: f32) -> &'static str {
    const POINTS: [&str; 8] = [
        "north",
        "north-east",
        "east",
        "south-east",
        "south",
        "south-west",
        "west",
        "north-west",
    ];
    // Degrees clockwise from north.
    let deg = dx.atan2(dy).to_degrees().rem_euclid(360.0);
    POINTS[(((deg + 22.5) / 45.0) as usize) % 8]
}

/// Where a followed animal is from `from`, in words: "Ember (fox): 140 m
/// north-east, out in a garden at ...", or why it cannot be seen and where
/// it was last seen.
pub fn whereabouts(w: &World, id: AnimalId, from: P3) -> String {
    whereabouts_tagged(w, id, from, &tags(w))
}

/// [`whereabouts`] with the tags already worked out (a view's `tags`), so
/// a frame that names several animals works them out once.
pub fn whereabouts_tagged(
    w: &World,
    id: AnimalId,
    from: P3,
    tags: &BTreeMap<AnimalId, String>,
) -> String {
    let t = w.tick;
    let tag = tags.get(&id).cloned().unwrap_or_else(|| w.animal_label(id));
    let status = w.animal_status(id, t);
    let at = match w.animal_seen(id, t) {
        Seen::Out { pos, .. } => Some(pos),
        _ => w.animal_last_seen(id, t).map(|(_, p)| p),
    };
    match at {
        Some(p) => {
            let q = p3(p);
            let (dx, dy) = (q.x - from.x, q.y - from.y);
            let d = (dx * dx + dy * dy).sqrt();
            let way = if d < 5.0 {
                "here".to_string()
            } else {
                format!("{:.0} m {}", d, compass(dx, dy))
            };
            if w.animal_visible(id, t) {
                format!("{tag}: {way}; {status}")
            } else {
                format!("{tag}: {status} (that is {way} from here)")
            }
        }
        None => format!("{tag}: {status}"),
    }
}

/// Journal notes made since `after` (the last one already told: when,
/// which animal, what), oldest first. Notes are kept to a limited number,
/// so the last one told is looked for from the end; if it has been trimmed
/// away, every note still kept came after it and is new.
pub fn new_notes<'a>(w: &'a World, after: Option<&Note>) -> Vec<&'a Note> {
    let notes = &w.wild_journal.notes;
    let from = match after {
        None => 0,
        Some(last) => match notes.iter().rposition(|n| n == last) {
            Some(i) => i + 1,
            // Trimmed away (only the newest are kept): every note still
            // kept came after it (notes are only ever added at the end).
            None => 0,
        },
    };
    notes[from..].iter().collect()
}

/// A note as shown on the screen.
pub fn notice(n: &Note) -> String {
    format!("Wildlife journal: {}", n.text)
}
