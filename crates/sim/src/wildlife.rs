//! Wild animals you can name and find again (T-34 G2; SYS-12, GP-096).
//!
//! **Who lives here.** Foxes, badgers, hedgehogs and roe deer live on the
//! map's ground (the village and the 300 m of country the game draws round
//! it). Each is an individual with its own number ([`AnimalId`], never used
//! twice), sex, age, mother (when born here), home and fate. Nobody owns
//! them, feeds them or keeps them: naming one changes nothing it does.
//!
//! **Their homes and numbers** come from the ground, looked at in 20 m
//! squares: built on, a street, a field, a garden (within 30 m of a house),
//! cover (80 m or more from any building and 40 m from any street: the
//! hedges, banks and copses of the countryside round the village; a design
//! call, as the map has no woods of its own) or open ground (the rest:
//! greens, verges, rough grass).
//! - Foxes: a pair to an earth, one earth to every 100 ha of ground (at
//!   least one). Macdonald (1987, via Wildlife Online): 10 to 70 ha
//!   (average 40) where gardens meet farmland at Boar Hill, 100 to 250 ha
//!   on Oxford's mixed farmland. An earth is 40 m or more from buildings.
//! - Badgers: a clan to a sett, one sett to every 70 ha of quiet ground
//!   (100 m or more from buildings; "roughly 70 ha was more typical for
//!   southwest England", Gloucestershire clans about 40 ha), 4 to 8 adults
//!   (Mammal Society; mean group 6.74 in England and Wales, Judge et al.
//!   2017).
//! - Hedgehogs: about one to every hectare of garden and one to every 4 ha
//!   of other ground (Wildlife Online: rural Oxford one per 4 ha, a London
//!   golf course almost one per hectare), less the declines since (down at
//!   least 30% in towns and 50% in the countryside since 2000, BHPS/PTES
//!   State of Britain's Hedgehogs 2022): one to 1.4 ha of garden and one
//!   to 8 ha of the rest. Each has its own nest.
//! - Roe deer: one to every 20 ha of ground 120 m or more from buildings
//!   (a design call inside their published home ranges of 5 to 100 ha).
//!   Each lies up in its own place in cover.
//!
//! **Nights out.** Every day at noon each animal's next 24 hours is worked
//! out and kept: where it goes, when, and when it is back. It goes out
//! from its home and back again in straight legs that never pass through
//! a building, stopping to forage, at its own pace, preferring the ground
//! its kind likes (hedgehogs gardens, badgers fields, deer fields and
//! cover, foxes everything). Foxes are out from about sunset to about
//! sunrise and cover 6 to 10 km ("an average of eight kilometres per
//! night", Bristol, Wildlife Online); badgers 2 to 5 km (a design call);
//! hedgehogs 1 to 2 km (PTES); roe deer feed at dawn and at dusk
//! (Wildlife Online: "activity peaking at dawn and dusk"). Where a range
//! runs past the edge of the map, the animal goes beyond it for a while:
//! then it cannot be seen, and says so.
//!
//! **The year** (the villager year's 28 days stand for 365 from 1 March):
//! - Fox cubs are born in the earth in mid-March (day 1), 3 to 6 to a
//!   litter ("litters 4-5", PTES), first come out in late April (day 4),
//!   play near the earth, then range with the family; in October to
//!   January (days 17 to 24) the young dog foxes and half the vixens leave
//!   to find territories of their own. 75% die in their first year, then
//!   50% a year (Macdonald and Reynolds 2004, via Wildlife Online).
//! - Badger cubs are born in the sett in early February (day 26), 1 to 3
//!   to a litter, and come out at about ten weeks (day 3). A third of the
//!   young boars leave in autumn, and the youngest leave a sett with more
//!   than 8 adults. Half the cubs die in their first year, a quarter of
//!   adults a year after (design calls; no British rates found).
//! - Hedgehogs hibernate from mid-November to late March (days 19 to 21,
//!   waking on days 1 to 3; PTES: "November to end of March"); hoglets are
//!   born from late May to July (days 7 to 11), 3 to 6, stay in the nest
//!   for about four weeks (two days), forage with their mother and are on
//!   their own at about eight weeks (day 4 of their lives). 70% die in
//!   their first year, 35% a year after (design calls near PTES's average
//!   of about two years).
//! - Roe deer kids are born from mid-May to mid-June (days 5 to 7), usually
//!   twins (Mammal Society: "usually to twins, but sometimes to single kids
//!   or triplets"), lie hidden in the grass for their first days, then
//!   follow their mother until the next spring (day 5) when the young
//!   bucks go and the young does settle near her. 40% of kids die in
//!   their first year, 15% of adults a year (design calls: "most live
//!   until 7 in the wild", Mammal Society).
//! - The oldest: foxes 9 years, hedgehogs 7, badgers 14, roe deer 16.
//!
//! Deaths are natural and come at noon, at home. Young that cannot fend
//! for themselves die if their mother dies (a fox's cubs live on if their
//! father does, a badger's if anyone in the sett does). Young with no room
//! left on the map leave it, walking to the nearest edge. When a territory
//! is empty, a newcomer may come in from beyond the map at night.
//!
//! **Building.** A building put up where an animal's way or home was is
//! never walked through: anyone whose night crosses it goes home another
//! way, and a home built over is moved, its animals walking to the new
//! one.
//!
//! **The journal** (its own `wildjournal` save chunk, read by nothing the
//! animals do) keeps the animals the player has named or tracked:
//! `NameAnimal` (journal tag "nameanimal") names or renames one, keeping
//! its number; names need not be different. An animal can be added only
//! while it can be seen (out in the open on the map), so young still in the
//! earth cannot be. `TrackAnimal` ("trackanimal") follows or stops
//! following it; `ForgetAnimal` ("forgetanimal") takes it out of the
//! journal (the animal lives on); `SetWildNotes` ("wildnotes") asks for
//! notes on births, deaths, leavings, hibernation and animals seen again
//! (off unless asked for). Each entry keeps its first and last sighting:
//! the last moment it was out in the open on the map, wherever the camera
//! was. An animal that cannot be seen says why (in its earth, hibernating,
//! beyond the map edge, dead, gone) and when and where it was last seen,
//! and never gives a made-up position.

use crate::geo::EdgeKind;
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::rng::SimRng;
use ec_sim_core::time::{
    at, day_of, fmt_clock, fmt_hm, time_of_day, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE,
};
use ec_sim_core::{isqrt, persist_struct, persist_unit_enum, Dec, DecodeError, Enc, PosMm, Tick};
use ec_sim_folk::life::{day_of_year, YEAR_DAYS};
use ec_sim_geography::graph::{bbox_overlaps, closest_on_segment, Footprint};
use std::collections::BTreeMap;
use std::sync::Arc;

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;
const DAY: Tick = TICKS_PER_DAY;
const YEAR: i64 = YEAR_DAYS as i64;

/// The side of a habitat square, mm.
pub const CELL_MM: i64 = 20_000;
/// Ground the game draws beyond the farthest road (as `fit_ground`).
pub const MARGIN_MM: i64 = 300_000;
/// A garden: within this of a house.
pub const GARDEN_MM: i64 = 30_000;
/// Cover: this far from buildings and [`COVER_ROAD_MM`] from streets.
pub const COVER_MM: i64 = 80_000;
pub const COVER_ROAD_MM: i64 = 40_000;
/// A street's width either side of its line, for the ground on it.
pub const ROAD_HALF_MM: i64 = 6_000;
/// Hectares of ground a fox pair, badger clan, roe deer needs; square
/// metres a hedgehog needs in gardens and elsewhere.
pub const FOX_HA: i64 = 100;
pub const BADGER_HA: i64 = 70;
pub const DEER_HA: i64 = 20;
pub const HOG_GARDEN_M2: i64 = 14_000;
pub const HOG_OTHER_M2: i64 = 80_000;
/// Most adults in a sett.
pub const SETT_MAX: usize = 8;
/// Notes and lifecycle happenings kept.
pub const NOTES_KEPT: usize = 200;
pub const LOG_KEPT: usize = 400;
/// Longest name.
pub const NAME_MAX: usize = 40;
/// Unseen this long, then seen: "seen again".
pub const REDISCOVER_DAYS: u64 = 3;

// ------------------------------------------------------------------ kinds

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Species {
    Fox,
    Badger,
    Hedgehog,
    RoeDeer,
}
persist_unit_enum!(Species { Fox = 0, Badger = 1, Hedgehog = 2, RoeDeer = 3 });

/// The ground in one place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Habitat {
    Built,
    Road,
    Field,
    Garden,
    Cover,
    Open,
    /// Beyond the map's edge.
    Beyond,
}

impl Habitat {
    pub fn label(self) -> &'static str {
        match self {
            Habitat::Built => "among buildings",
            Habitat::Road => "on a street",
            Habitat::Field => "in a field",
            Habitat::Garden => "in a garden",
            Habitat::Cover => "in cover",
            Habitat::Open => "on open ground",
            Habitat::Beyond => "beyond the map",
        }
    }
}

/// How a kind of animal lives.
pub struct Ways {
    /// Pace when going somewhere, mm a second.
    pub speed: i64,
    /// How far from home it ranges.
    pub range_mm: i64,
    /// A night's going about, mm (least, most).
    pub night_mm: (i64, i64),
    /// One leg, mm (least, most).
    pub leg_mm: (i64, i64),
    /// Liking for each habitat (Built, Road, Field, Garden, Cover, Open,
    /// Beyond).
    pub likes: [i64; 7],
    /// Chance of dying each day, in millionths: in its first year, after.
    pub die_young_ppm: u64,
    pub die_adult_ppm: u64,
    /// Oldest, days.
    pub oldest: i64,
    /// Lives before it can leave its mother's home: days.
    pub weaned: i64,
    /// Stays in the home after birth: days.
    pub in_home: i64,
}

// Daily chances from yearly ones over the 28-day year: 1 - (1 - p)^(1/28).
// 75% a year: 48,300; 50%: 24,450; 25%: 10,220; 70%: 42,090; 35%:
// 15,270; 40%: 18,080; 15%: 5,787 (worked out once, kept as integers).
const FOX: Ways = Ways {
    speed: 2_000,
    range_mm: 560_000,
    night_mm: (6_000_000, 10_000_000),
    leg_mm: (80_000, 300_000),
    likes: [0, 1, 3, 3, 3, 2, 1],
    die_young_ppm: 48_300,
    die_adult_ppm: 24_450,
    oldest: 9 * YEAR,
    weaned: 8,
    in_home: 3,
};
const BADGER: Ways = Ways {
    speed: 1_000,
    range_mm: 470_000,
    night_mm: (2_000_000, 5_000_000),
    leg_mm: (40_000, 200_000),
    likes: [0, 0, 4, 1, 3, 2, 1],
    die_young_ppm: 24_450,
    die_adult_ppm: 10_220,
    oldest: 14 * YEAR,
    weaned: 9,
    in_home: 5,
};
const HEDGEHOG: Ways = Ways {
    speed: 400,
    range_mm: 300_000,
    night_mm: (1_000_000, 2_000_000),
    leg_mm: (20_000, 120_000),
    likes: [0, 0, 1, 5, 2, 2, 1],
    die_young_ppm: 42_090,
    die_adult_ppm: 15_270,
    oldest: 7 * YEAR,
    weaned: 4,
    in_home: 2,
};
const DEER: Ways = Ways {
    speed: 1_200,
    range_mm: 250_000,
    night_mm: (500_000, 1_500_000),
    leg_mm: (30_000, 200_000),
    likes: [0, 0, 4, 0, 3, 2, 1],
    die_young_ppm: 18_080,
    die_adult_ppm: 5_787,
    oldest: 16 * YEAR,
    weaned: 6,
    in_home: 1,
};

impl Species {
    pub const ALL: [Species; 4] = [
        Species::Fox,
        Species::Badger,
        Species::Hedgehog,
        Species::RoeDeer,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Species::Fox => "fox",
            Species::Badger => "badger",
            Species::Hedgehog => "hedgehog",
            Species::RoeDeer => "roe deer",
        }
    }
    pub fn plural(self) -> &'static str {
        match self {
            Species::Fox => "foxes",
            Species::Badger => "badgers",
            Species::Hedgehog => "hedgehogs",
            Species::RoeDeer => "roe deer",
        }
    }
    pub fn young(self) -> &'static str {
        match self {
            Species::Fox | Species::Badger => "cub",
            Species::Hedgehog => "hoglet",
            Species::RoeDeer => "kid",
        }
    }
    pub fn sex(self, female: bool) -> &'static str {
        match (self, female) {
            (Species::Fox, false) => "dog fox",
            (Species::Fox, true) => "vixen",
            (Species::Badger | Species::Hedgehog, false) => "boar",
            (Species::Badger | Species::Hedgehog, true) => "sow",
            (Species::RoeDeer, false) => "buck",
            (Species::RoeDeer, true) => "doe",
        }
    }
    pub fn home(self) -> &'static str {
        match self {
            Species::Fox => "earth",
            Species::Badger => "sett",
            Species::Hedgehog => "nest",
            Species::RoeDeer => "lying-up place",
        }
    }
    pub fn ways(self) -> &'static Ways {
        match self {
            Species::Fox => &FOX,
            Species::Badger => &BADGER,
            Species::Hedgehog => &HEDGEHOG,
            Species::RoeDeer => &DEER,
        }
    }
    pub fn ix(self) -> usize {
        self as usize
    }
}

// ---------------------------------------------------------------- records

/// One place an animal is at or goes through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopKind {
    /// In its home (unseen).
    Home,
    /// Out in the open.
    Out,
    /// Where it comes onto, or leaves, the map.
    Edge,
}
persist_unit_enum!(StopKind { Home = 0, Out = 1, Edge = 2 });

/// The animal is at `pos` from `arrive` to `leave`, then goes in a
/// straight line to the next stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stop {
    pub kind: StopKind,
    pub pos: PosMm,
    pub arrive: Tick,
    pub leave: Tick,
}
persist_struct!(Stop {
    kind,
    pos,
    arrive,
    leave
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    Alive,
    Died,
    Left,
}
persist_unit_enum!(Fate { Alive = 0, Died = 1, Left = 2 });

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Came {
    /// Here when wildlife was first looked at.
    Settled,
    Born,
    /// Came in from beyond the map.
    Arrived,
}
persist_unit_enum!(Came { Settled = 0, Born = 1, Arrived = 2 });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Animal {
    pub id: AnimalId,
    pub species: Species,
    pub female: bool,
    /// Game day of its birth (0 or before for animals settled at the start).
    pub born_day: i64,
    pub came: Came,
    pub mother: Option<AnimalId>,
    /// Its home ([`Wildlife::homes`]).
    pub home: u32,
    /// When it came onto the map (born, settled or arrived).
    pub since: Tick,
    pub fate: Fate,
    /// When it died or left (left: may be later tonight).
    pub fate_at: Tick,
    pub fate_pos: PosMm,
    pub why: String,
    /// When it last went into its home.
    pub in_since: Tick,
    /// The next 24 hours (from noon): where it is and goes.
    pub round: Vec<Stop>,
}
persist_struct!(Animal {
    id,
    species,
    female,
    born_day,
    came,
    mother,
    home,
    since,
    fate,
    fate_at,
    fate_pos,
    why,
    in_since,
    round
});

/// An earth, sett, nest or lying-up place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Den {
    pub id: u32,
    pub species: Species,
    pub pos: PosMm,
    pub made: Tick,
    /// Times it has had to move (built over).
    pub moved: u32,
}
persist_struct!(Den {
    id,
    species,
    pos,
    made,
    moved
});

/// Something that happened to an animal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Happening {
    pub at: Tick,
    pub animal: AnimalId,
    pub what: String,
}
persist_struct!(Happening { at, animal, what });

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wildlife {
    pub on: bool,
    pub animals: Vec<Animal>,
    pub homes: Vec<Den>,
    /// The last day whose 24 hours were planned at noon.
    pub day: u64,
    /// Buildings looked at (footprints) for ways and homes.
    pub fp_seen: u32,
    pub settled: u32,
    pub born: u32,
    pub arrived: u32,
    pub died: u32,
    pub left: u32,
    pub log: Vec<Happening>,
}
persist_struct!(Wildlife {
    on,
    animals,
    homes,
    day,
    fp_seen,
    settled,
    born,
    arrived,
    died,
    left,
    log
});

/// A rename, for the record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rename {
    pub at: Tick,
    pub from: String,
    pub to: String,
}
persist_struct!(Rename { at, from, to });

/// One animal in the journal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub animal: AnimalId,
    /// The player's name for it ("" if only tracked).
    pub name: String,
    pub tracked: bool,
    pub added: Tick,
    pub first_seen: Tick,
    pub first_pos: PosMm,
    pub last_seen: Tick,
    pub last_pos: PosMm,
    pub renames: Vec<Rename>,
}
persist_struct!(Entry {
    animal,
    name,
    tracked,
    added,
    first_seen,
    first_pos,
    last_seen,
    last_pos,
    renames
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub at: Tick,
    pub animal: AnimalId,
    pub text: String,
}
persist_struct!(Note { at, animal, text });

/// The player's wildlife journal.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WildJournal {
    pub entries: Vec<Entry>,
    /// Notes asked for (never forced).
    pub notify: bool,
    pub notes: Vec<Note>,
    /// Entries taken out.
    pub forgotten: u32,
}

impl WildJournal {
    /// Adds a note, keeping only the newest [`NOTES_KEPT`] (every note,
    /// "seen again" ones too).
    pub(crate) fn note(&mut self, n: Note) {
        self.notes.push(n);
        if self.notes.len() > NOTES_KEPT {
            let cut = self.notes.len() - NOTES_KEPT;
            self.notes.drain(..cut);
        }
    }
}

#[cfg(test)]
mod journal_notes_tests {
    use super::*;

    /// Review (Section 64): "seen again" notes were added without the
    /// limit the other notes keep.
    #[test]
    fn only_the_newest_notes_are_kept() {
        let mut j = WildJournal::default();
        for k in 0..(NOTES_KEPT as u64 + 50) {
            j.note(Note {
                at: k,
                animal: AnimalId(0),
                text: format!("{k}"),
            });
        }
        assert_eq!(j.notes.len(), NOTES_KEPT);
        assert_eq!(j.notes[0].at, 50);
        assert_eq!(j.notes.last().map(|n| n.at), Some(NOTES_KEPT as u64 + 49));
    }
}
persist_struct!(WildJournal {
    entries,
    notify,
    notes,
    forgotten
});

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.wildlife);
    e.nl();
    e.finish()
}
pub(crate) fn load_chunk(s: &str) -> Result<Wildlife, DecodeError> {
    Dec::new(s).get()
}
pub(crate) fn wanted(w: &World) -> bool {
    w.wildlife != Wildlife::default()
}
pub(crate) fn save_journal(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.wild_journal);
    e.nl();
    e.finish()
}
pub(crate) fn load_journal(s: &str) -> Result<WildJournal, DecodeError> {
    Dec::new(s).get()
}
pub(crate) fn journal_wanted(w: &World) -> bool {
    w.wild_journal != WildJournal::default()
}

// ------------------------------------------------------------------ ground

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub hab: Habitat,
    /// To the nearest building and street, metres (capped at 1,000).
    pub to_building_m: u32,
    pub to_road_m: u32,
}

/// The ground in 20 m squares, from the map as it stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ground {
    pub sig: (usize, usize, usize, usize),
    pub min: PosMm,
    pub max: PosMm,
    pub w: usize,
    pub h: usize,
    pub cells: Vec<Cell>,
}

impl Ground {
    pub fn inside(&self, p: PosMm) -> bool {
        p.x >= self.min.x && p.x <= self.max.x && p.y >= self.min.y && p.y <= self.max.y
    }
    pub fn cell_at(&self, p: PosMm) -> Option<&Cell> {
        if !self.inside(p) {
            return None;
        }
        let cx = (((p.x - self.min.x) / CELL_MM) as usize).min(self.w - 1);
        let cy = (((p.y - self.min.y) / CELL_MM) as usize).min(self.h - 1);
        self.cells.get(cy * self.w + cx)
    }
    pub fn hab(&self, p: PosMm) -> Habitat {
        self.cell_at(p).map_or(Habitat::Beyond, |c| c.hab)
    }
    pub fn centre(&self, i: usize) -> PosMm {
        let (cx, cy) = ((i % self.w) as i64, (i / self.w) as i64);
        PosMm::new(
            self.min.x + cx * CELL_MM + CELL_MM / 2,
            self.min.y + cy * CELL_MM + CELL_MM / 2,
            0,
        )
    }
    /// Hectares of ground (inside the map) meeting `f`.
    pub fn ha(&self, f: impl Fn(&Cell) -> bool) -> i64 {
        self.cells.iter().filter(|c| f(c)).count() as i64 * (CELL_MM / 1000) * (CELL_MM / 1000)
            / 10_000
    }
    pub fn m2(&self, f: impl Fn(&Cell) -> bool) -> i64 {
        self.cells.iter().filter(|c| f(c)).count() as i64 * (CELL_MM / 1000) * (CELL_MM / 1000)
    }
}

fn rect_gap(p: PosMm, f: &Footprint) -> i64 {
    let dx = (f.min.x - p.x).max(p.x - f.max.x).max(0);
    let dy = (f.min.y - p.y).max(p.y - f.max.y).max(0);
    isqrt(sq(dx) + sq(dy)) as i64
}

fn inside_fp(p: PosMm, f: &Footprint) -> bool {
    f.inside(p)
}

/// Whether nothing built stands between p and q.
pub fn clear_of(fps: &[Footprint], p: PosMm, q: PosMm) -> bool {
    !fps.iter()
        .any(|f| bbox_overlaps(p, q, f) && f.blocks_segment(p, q))
}

pub fn in_building(fps: &[Footprint], p: PosMm) -> bool {
    fps.iter().any(|f| inside_fp(p, f))
}

/// A signed length squared (its size first, so a negative one cannot
/// overflow when widened).
fn sq(d: i64) -> u128 {
    let m = d.unsigned_abs() as u128;
    m * m
}

fn dist(a: PosMm, b: PosMm) -> i64 {
    PosMm::new(a.x, a.y, 0).dist_mm(PosMm::new(b.x, b.y, 0))
}

fn flat(p: PosMm) -> PosMm {
    PosMm::new(p.x, p.y, 0)
}

/// Where an animal is at `t` on its round (None outside it).
pub fn pos_on(round: &[Stop], t: Tick) -> Option<(PosMm, Option<StopKind>)> {
    let first = round.first()?;
    if t < first.arrive {
        return None;
    }
    let i = match round.binary_search_by(|s| s.arrive.cmp(&t)) {
        Ok(i) => {
            // The last stop arrived at by t.
            let mut j = i;
            while j + 1 < round.len() && round[j + 1].arrive == t {
                j += 1;
            }
            j
        }
        Err(i) => i - 1,
    };
    let s = &round[i];
    if t <= s.leave {
        return Some((s.pos, Some(s.kind)));
    }
    let n = round.get(i + 1)?;
    let span = (n.arrive - s.leave) as i64;
    Some((s.pos.lerp(n.pos, (t - s.leave) as i64, span.max(1)), None))
}

/// The last moment up to `upto` the round had the animal out in the open
/// on the ground (coming out of its home and going in count), and where.
pub fn last_out(g: &Ground, round: &[Stop], upto: Tick) -> Option<(Tick, PosMm)> {
    for i in (0..round.len()).rev() {
        let s = round[i];
        if s.arrive > upto {
            continue;
        }
        // The leg after this stop, if under way by `upto`.
        if let Some(n) = round.get(i + 1) {
            if s.leave <= upto {
                let (a0, a1) = (s.leave, n.arrive.min(upto));
                let span = (n.arrive - s.leave).max(1) as i64;
                let at = |t: Tick| s.pos.lerp(n.pos, (t - s.leave) as i64, span);
                if g.inside(at(a1)) {
                    return Some((a1, at(a1)));
                }
                if g.inside(at(a0)) {
                    let (mut lo, mut hi) = (a0, a1);
                    while hi - lo > 1 {
                        let mid = lo + (hi - lo) / 2;
                        if g.inside(at(mid)) {
                            lo = mid;
                        } else {
                            hi = mid;
                        }
                    }
                    return Some((lo, at(lo)));
                }
            }
        }
        if s.kind != StopKind::Home && g.inside(s.pos) {
            return Some((s.leave.min(upto), s.pos));
        }
    }
    None
}

impl World {
    /// The ground the animals live on: the map and the 300 m round it.
    pub fn wild_bounds(&self) -> (PosMm, PosMm) {
        let (mut x0, mut x1) = (-crate::blank::MAP_HALF_X, crate::blank::MAP_HALF_X);
        let (mut y0, mut y1) = (-crate::blank::MAP_HALF_Y, crate::blank::MAP_HALF_Y);
        for n in &self.graph.nodes {
            x0 = x0.min(n.pos.x - MARGIN_MM);
            x1 = x1.max(n.pos.x + MARGIN_MM);
            y0 = y0.min(n.pos.y - MARGIN_MM);
            y1 = y1.max(n.pos.y + MARGIN_MM);
        }
        (PosMm::new(x0, y0, 0), PosMm::new(x1, y1, 0))
    }

    fn ground_sig(&self) -> (usize, usize, usize, usize) {
        let removed = self.graph.edges.iter().filter(|e| e.removed).count();
        (
            self.graph.footprints.len(),
            self.graph.edges.len() * 1_000_003 + removed,
            self.farm.fields.len(),
            self.graph.nodes.len(),
        )
    }

    /// The ground as it stands (worked out again when the map changes).
    pub fn wild_ground(&self) -> Arc<Ground> {
        let sig = self.ground_sig();
        if let Some(g) = self.wild_ground.get() {
            if g.sig == sig {
                return g.clone();
            }
            return Arc::new(self.compute_ground());
        }
        self.wild_ground
            .get_or_init(|| Arc::new(self.compute_ground()))
            .clone()
    }

    pub(crate) fn wild_refresh_ground(&mut self) {
        if self
            .wild_ground
            .get()
            .is_some_and(|g| g.sig != self.ground_sig())
        {
            self.wild_ground = Default::default();
        }
    }

    fn compute_ground(&self) -> Ground {
        let (min, max) = self.wild_bounds();
        let w = ((max.x - min.x) / CELL_MM).max(1) as usize;
        let h = ((max.y - min.y) / CELL_MM).max(1) as usize;
        let homes: std::collections::BTreeSet<BuildingId> = self
            .places
            .iter()
            .filter(|p| p.kind == crate::model::PlaceKind::Home)
            .map(|p| p.building)
            .collect();
        let roads: Vec<(PosMm, PosMm)> = self
            .graph
            .edges
            .iter()
            .filter(|e| !e.removed && matches!(e.kind, EdgeKind::Street | EdgeKind::ServiceLane))
            .map(|e| {
                (
                    flat(self.graph.node(e.a).pos),
                    flat(self.graph.node(e.b).pos),
                )
            })
            .collect();
        let fps = &self.graph.footprints;
        let mut cells = Vec::with_capacity(w * h);
        for cy in 0..h {
            for cx in 0..w {
                let p = PosMm::new(
                    min.x + cx as i64 * CELL_MM + CELL_MM / 2,
                    min.y + cy as i64 * CELL_MM + CELL_MM / 2,
                    0,
                );
                let mut to_b = i64::MAX;
                let mut to_home = i64::MAX;
                for f in fps {
                    let d = rect_gap(p, f);
                    to_b = to_b.min(d);
                    if homes.contains(&f.building) {
                        to_home = to_home.min(d);
                    }
                }
                let mut to_r = i64::MAX;
                for (a, b) in &roads {
                    let (q, _, _) = closest_on_segment(p, *a, *b);
                    to_r = to_r.min(dist(p, q));
                }
                let in_field = self
                    .farm
                    .fields
                    .iter()
                    .any(|f| crate::farm::inside(&f.corners, p));
                let hab = if to_b == 0 {
                    Habitat::Built
                } else if to_r < ROAD_HALF_MM {
                    Habitat::Road
                } else if in_field {
                    Habitat::Field
                } else if to_home <= GARDEN_MM {
                    Habitat::Garden
                } else if to_b >= COVER_MM && to_r >= COVER_ROAD_MM {
                    Habitat::Cover
                } else {
                    Habitat::Open
                };
                cells.push(Cell {
                    hab,
                    to_building_m: (to_b / 1000).min(1000) as u32,
                    to_road_m: (to_r / 1000).min(1000) as u32,
                });
            }
        }
        Ground {
            sig: self.ground_sig(),
            min,
            max,
            w,
            h,
            cells,
        }
    }
}

/// Where each kind may make its home.
pub fn home_ok(s: Species, c: &Cell) -> bool {
    match s {
        Species::Fox => {
            c.to_building_m >= 40 && c.to_road_m >= 20 && !matches!(c.hab, Habitat::Field)
        }
        Species::Badger => {
            c.to_building_m >= 100 && c.to_road_m >= 30 && !matches!(c.hab, Habitat::Field)
        }
        Species::Hedgehog => {
            c.to_building_m >= 3
                && c.to_road_m >= 10
                && matches!(c.hab, Habitat::Garden | Habitat::Cover | Habitat::Open)
        }
        Species::RoeDeer => c.to_building_m >= 120 && c.to_road_m >= 40,
    }
}

/// How many the ground has room for: fox earths, badger setts, hedgehogs,
/// roe deer.
pub fn room(g: &Ground) -> [i64; 4] {
    let any = |s: Species| g.cells.iter().any(|c| home_ok(s, c));
    let ground = g.ha(|c| c.hab != Habitat::Built);
    let quiet = g.ha(|c| c.to_building_m >= 100);
    let still = g.ha(|c| c.to_building_m >= 120);
    let gardens = g.m2(|c| c.hab == Habitat::Garden);
    let other = g.m2(|c| !matches!(c.hab, Habitat::Garden | Habitat::Built | Habitat::Road));
    [
        if any(Species::Fox) {
            ((ground + FOX_HA / 2) / FOX_HA).max(1)
        } else {
            0
        },
        if any(Species::Badger) {
            ((quiet + BADGER_HA / 2) / BADGER_HA).max(1)
        } else {
            0
        },
        if any(Species::Hedgehog) {
            gardens / HOG_GARDEN_M2 + other / HOG_OTHER_M2
        } else {
            0
        },
        if any(Species::RoeDeer) {
            still / DEER_HA
        } else {
            0
        },
    ]
}

// --------------------------------------------------------------- planning

/// Where a day's going about leads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    /// Leaves the map here tonight.
    Leave(PosMm),
}

/// Plans ways over the ground as it stands.
struct Planner<'a> {
    g: &'a Ground,
    fps: &'a [Footprint],
    /// A hedgehog's garden fences (Section 85).
    hog: Option<&'a crate::hog_ways::Barriers>,
}

fn move_ticks(a: PosMm, b: PosMm, speed: i64) -> Tick {
    ((dist(a, b) + speed - 1) / speed).max(1) as Tick
}

fn hash_draw(seed: u64, what: &str, key: u64, n: u64) -> u64 {
    SimRng::stream(seed, what, key).below(n.max(1))
}

impl Planner<'_> {
    fn clear(&self, p: PosMm, q: PosMm) -> bool {
        if !clear_of(self.fps, p, q) {
            return false;
        }
        let Some(b) = self.hog else { return true };
        if !b.clear(p, q) {
            return false;
        }
        // Bent through its gaps, the way must still be clear.
        let via = b.via(p, q);
        if via.is_empty() {
            return true;
        }
        let mut pts = vec![p];
        pts.extend(via);
        pts.push(q);
        pts.windows(2)
            .all(|x| clear_of(self.fps, x[0], x[1]) && b.clear(x[0], x[1]))
    }

    /// A next place from `cur`: within `range` of `home`, or (with a
    /// target) as much nearer it as the ground allows.
    #[allow(clippy::too_many_arguments)]
    fn next(
        &self,
        rng: &mut SimRng,
        cur: PosMm,
        home: PosMm,
        range: i64,
        leg: (i64, i64),
        likes: &[i64; 7],
        target: Option<PosMm>,
    ) -> Option<PosMm> {
        let mut best: Option<(i64, PosMm)> = None;
        let mut found = 0;
        // A hedgehog knows the gaps in the garden fences near it (Section
        // 85): either side of each is a place to make for.
        if let Some(b) = self.hog {
            for p in b.gap_sides(cur, leg.1) {
                if p == cur || (target.is_none() && dist(p, home) > range) {
                    continue;
                }
                if in_building(self.fps, p) || !self.clear(cur, p) {
                    continue;
                }
                let like = likes[self.g.hab(p) as usize];
                let score = match target {
                    None => like * 1_000 + rng.below(1_000) as i64,
                    Some(t) => (dist(cur, t) - dist(p, t)) / 250 + like * 10 + rng.below(10) as i64,
                };
                if best.is_none_or(|(s, _)| score > s) {
                    best = Some((score, p));
                }
            }
        }
        for _ in 0..48 {
            let dx = rng.range(-leg.1, leg.1);
            let dy = rng.range(-leg.1, leg.1);
            let len = isqrt(sq(dx) + sq(dy)) as i64;
            if len < leg.0 || len > leg.1 {
                continue;
            }
            let p = PosMm::new(cur.x + dx, cur.y + dy, 0);
            if target.is_none() && dist(p, home) > range {
                continue;
            }
            if in_building(self.fps, p) || !self.clear(cur, p) {
                continue;
            }
            let like = likes[self.g.hab(p) as usize];
            let score = match target {
                None => like * 1_000 + rng.below(1_000) as i64,
                Some(t) => (dist(cur, t) - dist(p, t)) / 250 + like * 10 + rng.below(10) as i64,
            };
            if best.is_none_or(|(s, _)| score > s) {
                best = Some((score, p));
            }
            found += 1;
            if found >= 6 {
                break;
            }
        }
        best.map(|(_, p)| p)
    }

    /// Out from home at `out`, about and back by `back`: the stops after
    /// home, the last being home again (its leave set by the caller).
    #[allow(clippy::too_many_arguments)]
    fn outing(
        &self,
        rng: &mut SimRng,
        w: &Ways,
        home: PosMm,
        out: Tick,
        back: Tick,
        range: i64,
        goal_mm: i64,
    ) -> Vec<Stop> {
        if back <= out + 10 * MIN {
            return Vec::new();
        }
        let window = back - out;
        let goal = goal_mm.min(window as i64 * w.speed * 6 / 10);
        // Young playing near home take short steps: no leg longer than the
        // range allows.
        let leg = (w.leg_mm.0.min(range / 2), w.leg_mm.1.min(range));
        let mut pts = vec![home];
        let mut moved = 0;
        while pts.len() < 80 {
            let cur = *pts.last().expect("home");
            let Some(p) = self.next(rng, cur, home, range, leg, &w.likes, None) else {
                break;
            };
            let d = dist(cur, p);
            if moved + d + dist(p, home) > goal && pts.len() > 2 {
                break;
            }
            pts.push(p);
            moved += d;
        }
        loop {
            if pts.len() < 2 {
                return Vec::new();
            }
            let n = pts.len() - 1;
            let last = pts[n];
            let j = (0..n).find(|&j| self.clear(last, pts[j])).unwrap_or(n - 1);
            let mut path: Vec<PosMm> = pts[1..].to_vec();
            let back_from = path.len();
            for k in (0..=j).rev() {
                path.push(pts[k]);
            }
            let mut prev = home;
            let mut moving: Tick = 0;
            for p in &path {
                moving += move_ticks(prev, *p, w.speed);
                prev = *p;
            }
            if moving + MIN > window {
                pts.pop();
                continue;
            }
            // Spread the time left over the foraging stops.
            let slack = window - moving;
            let weights: Vec<Tick> = (0..back_from).map(|_| rng.below(10) + 1).collect();
            let total: Tick = weights.iter().sum();
            let mut stops = Vec::with_capacity(path.len());
            let mut t = out;
            let mut prev = home;
            let mut given = 0;
            for (i, p) in path.iter().enumerate() {
                t += move_ticks(prev, *p, w.speed);
                prev = *p;
                if i + 1 == path.len() {
                    stops.push(Stop {
                        kind: StopKind::Home,
                        pos: *p,
                        arrive: t,
                        leave: t,
                    });
                } else {
                    let pause = if i < back_from {
                        let mut s = slack * weights[i] / total;
                        if i + 1 == back_from {
                            s = slack - given;
                        }
                        given += s;
                        s
                    } else {
                        0
                    };
                    stops.push(Stop {
                        kind: StopKind::Out,
                        pos: *p,
                        arrive: t,
                        leave: t + pause,
                    });
                    t += pause;
                }
            }
            return stops;
        }
    }

    /// From `from` to `to`, setting off at `t0`, never through a building:
    /// the stops on the way, the last at `to` (its kind and leave set by
    /// the caller), or None at the end if it could find no way.
    fn travel(
        &self,
        rng: &mut SimRng,
        w: &Ways,
        from: PosMm,
        to: PosMm,
        t0: Tick,
    ) -> (Vec<Stop>, bool) {
        let mut stops = Vec::new();
        let mut cur = from;
        let mut t = t0;
        // Out of a building put up round it first.
        if let Some(f) = self.fps.iter().find(|f| inside_fp(cur, f)) {
            let exits = [
                PosMm::new(f.min.x - 1_000, cur.y, 0),
                PosMm::new(f.max.x + 1_000, cur.y, 0),
                PosMm::new(cur.x, f.min.y - 1_000, 0),
                PosMm::new(cur.x, f.max.y + 1_000, 0),
            ];
            let others: Vec<Footprint> = self.fps.iter().filter(|o| *o != f).cloned().collect();
            let mut best: Option<PosMm> = None;
            for e in exits {
                if !in_building(self.fps, e)
                    && clear_of(&others, cur, e)
                    && self.hog.is_none_or(|b| b.clear(cur, e))
                    && best.is_none_or(|b| dist(cur, e) < dist(cur, b))
                {
                    best = Some(e);
                }
            }
            if let Some(e) = best {
                t += move_ticks(cur, e, w.speed);
                stops.push(Stop {
                    kind: StopKind::Out,
                    pos: e,
                    arrive: t,
                    leave: t,
                });
                cur = e;
            }
        }
        let wide = (w.leg_mm.0, w.leg_mm.1.max(150_000));
        for _ in 0..400 {
            if dist(cur, to) <= wide.1 * 2 && self.clear(cur, to) {
                t += move_ticks(cur, to, w.speed);
                stops.push(Stop {
                    kind: StopKind::Out,
                    pos: to,
                    arrive: t,
                    leave: t,
                });
                return (stops, true);
            }
            let p = self
                .next(rng, cur, cur, i64::MAX, wide, &w.likes, Some(to))
                .or_else(|| self.next(rng, cur, cur, i64::MAX, (5_000, wide.1), &w.likes, None));
            let Some(p) = p else {
                break;
            };
            t += move_ticks(cur, p, w.speed);
            let pause = rng.below(3) * MIN;
            stops.push(Stop {
                kind: StopKind::Out,
                pos: p,
                arrive: t,
                leave: t + pause,
            });
            t += pause;
            cur = p;
        }
        (stops, false)
    }
}

/// The nearest point on the ground's edge.
pub fn exit_point(g: &Ground, p: PosMm) -> PosMm {
    let d = [p.x - g.min.x, g.max.x - p.x, p.y - g.min.y, g.max.y - p.y];
    let k = (0..4).min_by_key(|&i| d[i]).expect("four sides");
    match k {
        0 => PosMm::new(g.min.x, p.y, 0),
        1 => PosMm::new(g.max.x, p.y, 0),
        2 => PosMm::new(p.x, g.min.y, 0),
        _ => PosMm::new(p.x, g.max.y, 0),
    }
}

/// Which edge a point on it is ("the north edge").
pub fn edge_name(g: &Ground, p: PosMm) -> &'static str {
    if p.x <= g.min.x {
        "west"
    } else if p.x >= g.max.x {
        "east"
    } else if p.y <= g.min.y {
        "south"
    } else {
        "north"
    }
}

fn day_start(a: u64) -> i64 {
    (a as i64 - 1) * DAY as i64
}

fn sun(a: u64) -> (i64, i64) {
    let ds = day_start(a);
    let set = ds + (crate::weather::SUNSET[day_of_year(a.max(1)) as usize] * MIN) as i64;
    let a1 = a + 1;
    let rise = day_start(a1) + (crate::weather::SUNRISE[day_of_year(a1) as usize] * MIN) as i64;
    (set, rise)
}

fn mins(rng: &mut SimRng, lo: i64, hi: i64) -> i64 {
    rng.range(lo, hi) * MIN as i64
}

/// The activity day a moment falls in (noon to noon).
pub fn activity_day(t: Tick) -> u64 {
    let d = day_of(t);
    if time_of_day(t) >= 12 * HOUR {
        d
    } else {
        d - 1
    }
}

/// Noon that ends activity day `a`.
fn day_end(a: u64) -> Tick {
    at(a + 1, 12, 0)
}

impl Animal {
    /// On the map (and alive) at `t`.
    pub fn here_at(&self, t: Tick) -> bool {
        self.since <= t
            && match self.fate {
                Fate::Alive => true,
                Fate::Died | Fate::Left => t < self.fate_at,
            }
    }
    pub fn age_days(&self, day: u64) -> i64 {
        day as i64 - self.born_day
    }
    pub fn young(&self, day: u64) -> bool {
        self.age_days(day) < YEAR
    }
    /// Old enough to breed (about eleven months).
    pub fn adult(&self, day: u64) -> bool {
        self.age_days(day) >= YEAR - 4
    }
}

/// Whether a hedgehog is asleep for the winter on day `day`.
pub fn hibernating(a: &Animal, day: u64) -> bool {
    if a.species != Species::Hedgehog {
        return false;
    }
    let doy = day_of_year(day);
    let start = 19 + u64::from(a.id.0) % 3;
    let wake = 1 + (u64::from(a.id.0) / 3) % 3;
    doy >= start || doy < wake
}

impl World {
    fn den_pos(&self, a: &Animal) -> PosMm {
        self.wildlife.homes[a.home as usize].pos
    }

    /// Plans activity day `ad` (noon to noon) for animal `i`, from `from`.
    /// Returns its stops and, if it leaves the map, when and where.
    fn plan_wild_day(
        &self,
        i: usize,
        ad: u64,
        from: Tick,
        goal: Option<Goal>,
        salt: u64,
    ) -> Vec<Stop> {
        let stops = self.plan_wild_day_raw(i, ad, from, goal, salt);
        if self.wildlife.animals[i].species != Species::Hedgehog {
            return stops;
        }
        let bar = self.hog_barriers();
        if bar.is_empty() {
            return stops;
        }
        // Through the gaps in garden fences (Section 85): each leg that
        // crosses a hedgehog highway bends through its gap.
        let mut out: Vec<Stop> = Vec::with_capacity(stops.len());
        for (k, s) in stops.iter().enumerate() {
            out.push(*s);
            let Some(n) = stops.get(k + 1) else { continue };
            let via = bar.via(s.pos, n.pos);
            let span = n.arrive.saturating_sub(s.leave);
            let parts = via.len() as u64 + 1;
            for (j, g) in via.into_iter().enumerate() {
                let t = s.leave + span * (j as u64 + 1) / parts;
                out.push(Stop {
                    kind: StopKind::Out,
                    pos: g,
                    arrive: t,
                    leave: t,
                });
            }
        }
        out
    }

    fn plan_wild_day_raw(
        &self,
        i: usize,
        ad: u64,
        from: Tick,
        goal: Option<Goal>,
        salt: u64,
    ) -> Vec<Stop> {
        let a = &self.wildlife.animals[i];
        let s = a.species;
        let w = s.ways();
        let end = day_end(ad);
        let today = ad.max(1);
        let age = a.age_days(today);
        let den = self.den_pos(a);
        let g = self.wild_ground();
        let fps = &self.graph.footprints;
        let bar = if s == Species::Hedgehog {
            self.hog_barriers()
        } else {
            Default::default()
        };
        let p = Planner {
            g: &g,
            fps,
            hog: (!bar.is_empty()).then_some(&bar),
        };
        let mut rng = SimRng::stream(
            self.seed,
            "wild_round",
            (ad << 24) ^ u64::from(a.id.0) ^ (salt << 48),
        );
        // Where it is now.
        let (start, start_kind) = if a.since > from {
            (a.round.first().map_or(den, |s| s.pos), StopKind::Edge)
        } else {
            match pos_on(&a.round, from) {
                Some((q, Some(StopKind::Home))) => (q, StopKind::Home),
                Some((q, _)) => (q, StopKind::Out),
                None => (den, StopKind::Home),
            }
        };
        let begin = from.max(a.since);
        let (set, rise) = sun(ad);
        let clip = |t: i64| -> Tick { (t.max(begin as i64 + 1) as Tick).min(end - 1) };
        // Followers: a roe kid with its mother copies her day.
        if goal.is_none() && s == Species::RoeDeer && age >= w.in_home && age < YEAR {
            if let Some(m) = a.mother.map(|m| &self.wildlife.animals[m.index()]) {
                if m.here_at(from) && m.home == a.home && !m.round.is_empty() {
                    return m.round.clone();
                }
            }
        }
        let mut stops = vec![Stop {
            kind: start_kind,
            pos: start,
            arrive: begin,
            leave: begin,
        }];
        // Somewhere to go other than home tonight: away, or to a new home.
        let away = match goal {
            Some(Goal::Leave(e)) => Some((e, StopKind::Edge)),
            None if dist(start, den) > 1_000 => Some((den, StopKind::Home)),
            None => None,
        };
        if let Some((to, kind)) = away {
            let out = match s {
                Species::RoeDeer => set - mins(&mut rng, 60, 90),
                _ => set + mins(&mut rng, 0, 60),
            };
            let out = if start_kind == StopKind::Out || a.since > from {
                begin
            } else {
                clip(out)
            };
            stops[0].leave = out;
            let (way, got) = p.travel(&mut rng, w, start, to, out);
            stops.extend(way);
            let last = stops.len() - 1;
            if got {
                stops[last].kind = kind;
            }
            if kind == StopKind::Edge && got {
                return stops;
            }
            stops[last].leave = end;
            if !got {
                stops[last].kind = StopKind::Out;
            }
            return stops;
        }
        // An ordinary day.
        let doy = day_of_year(today);
        let mut outings: Vec<(i64, i64, i64, i64)> = Vec::new();
        let night = |rng: &mut SimRng| rng.range(w.night_mm.0, w.night_mm.1);
        if age < w.in_home || hibernating(a, today) {
            // Indoors all day.
        } else {
            match s {
                Species::Fox if age < 6 => {
                    let out = set + mins(&mut rng, 0, 30);
                    let back = out + mins(&mut rng, 60, 150);
                    outings.push((out, back, 40_000, 400_000));
                }
                Species::Fox => {
                    let out = set + mins(&mut rng, 0, 60);
                    let back = rise + mins(&mut rng, -45, 15);
                    let goal = if age < YEAR / 2 {
                        night(&mut rng) / 2
                    } else {
                        night(&mut rng)
                    };
                    outings.push((out, back, w.range_mm, goal));
                }
                Species::Badger if age < 9 => {
                    let out = set + mins(&mut rng, 30, 60);
                    outings.push((out, out + 120 * MIN as i64, 50_000, 300_000));
                }
                Species::Badger => {
                    let out = set + mins(&mut rng, 15, 75);
                    let back = if (21..=25).contains(&doy) {
                        if rng.below(10) < 4 {
                            out
                        } else {
                            out + mins(&mut rng, 120, 240)
                        }
                    } else {
                        rise - mins(&mut rng, 30, 90)
                    };
                    outings.push((out, back, w.range_mm, night(&mut rng)));
                }
                Species::Hedgehog if age < w.weaned => {
                    let out = set + 60 * MIN as i64;
                    let back = out + mins(&mut rng, 120, 180);
                    outings.push((out, back, 60_000, 300_000));
                }
                Species::Hedgehog => {
                    let out = set + mins(&mut rng, 20, 60);
                    let back = rise - mins(&mut rng, 20, 60);
                    outings.push((out, back, w.range_mm, night(&mut rng)));
                }
                Species::RoeDeer => {
                    let dusk = set - mins(&mut rng, 60, 90);
                    let dusk_back = set + mins(&mut rng, 60, 120);
                    let dawn = rise - mins(&mut rng, 60, 90);
                    let dawn_back = rise + mins(&mut rng, 60, 120);
                    outings.push((dusk, dusk_back, w.range_mm, night(&mut rng)));
                    outings.push((dawn, dawn_back, w.range_mm, night(&mut rng)));
                }
            }
        }
        // Back at its home's door at the start: in.
        stops[0].kind = StopKind::Home;
        for (out, back, range, goal) in outings {
            // Over already.
            if back <= begin as i64 {
                continue;
            }
            let (out, back) = (clip(out), clip(back));
            let last = stops.len() - 1;
            if out < stops[last].leave || back <= out {
                continue;
            }
            let trip = p.outing(&mut rng, w, den, out, back, range, goal);
            if trip.is_empty() {
                continue;
            }
            stops[last].leave = out;
            stops.extend(trip);
        }
        let last = stops.len() - 1;
        stops[last].leave = end;
        stops
    }

    /// Where an animal goes into its home, the moment it last did so by
    /// `t` on its round (or before the round).
    fn in_since_at(a: &Animal, t: Tick) -> Tick {
        for (i, s) in a.round.iter().enumerate().rev() {
            if s.arrive <= t && s.kind == StopKind::Home {
                return if i == 0 { a.in_since } else { s.arrive };
            }
        }
        a.in_since
    }

    /// Plans everyone's next 24 hours from `from` (noon, or when wildlife
    /// is first looked at).
    fn wild_plan_all(&mut self, ad: u64, from: Tick, goals: &BTreeMap<AnimalId, Goal>) {
        for i in 0..self.wildlife.animals.len() {
            let a = &self.wildlife.animals[i];
            let arriving = a.fate == Fate::Alive && a.since > from;
            if !a.here_at(from) && !arriving {
                if !a.round.is_empty() && a.fate_at <= from {
                    self.wildlife.animals[i].round.clear();
                }
                continue;
            }
            let in_since = Self::in_since_at(a, from);
            let goal = goals.get(&a.id).copied();
            let stops = self.plan_wild_day(i, ad, from, goal, 0);
            let a = &mut self.wildlife.animals[i];
            a.in_since = in_since;
            a.round = stops;
            if goal.is_some() {
                let last = *a.round.last().expect("stops");
                if last.kind == StopKind::Edge {
                    a.fate = Fate::Left;
                    a.fate_at = last.arrive;
                    a.fate_pos = last.pos;
                    a.why = "left to find a territory of its own".into();
                    self.wildlife.left += 1;
                }
            }
        }
    }
}

// -------------------------------------------------------------- lifecycle

impl World {
    /// Animals on the map at `t` with home `den`.
    pub fn den_folk(&self, den: u32, t: Tick) -> Vec<AnimalId> {
        self.wildlife
            .animals
            .iter()
            .filter(|a| a.home == den && a.here_at(t))
            .map(|a| a.id)
            .collect()
    }

    fn den_adults(&self, den: u32, t: Tick, day: u64) -> Vec<&Animal> {
        self.wildlife
            .animals
            .iter()
            .filter(|a| a.home == den && a.here_at(t) && a.adult(day))
            .collect()
    }

    /// Homes of a kind with anyone in them at `t`.
    fn dens_in_use(&self, s: Species, t: Tick) -> Vec<u32> {
        let mut v: Vec<u32> = self
            .wildlife
            .animals
            .iter()
            .filter(|a| a.species == s && a.here_at(t))
            .map(|a| a.home)
            .collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// Animals of a kind on the map at `t` that look after themselves.
    fn independent(&self, s: Species, t: Tick, day: u64) -> usize {
        self.wildlife
            .animals
            .iter()
            .filter(|a| a.species == s && a.here_at(t) && a.age_days(day) >= s.ways().weaned)
            .count()
    }

    /// A place for a new home of kind `s` (optionally within `near`).
    fn pick_site(
        &self,
        g: &Ground,
        s: Species,
        near: Option<(PosMm, i64)>,
        rng: &mut SimRng,
        t: Tick,
    ) -> Option<PosMm> {
        let spacing: i64 = match s {
            Species::Fox => 600_000,
            Species::Badger => 500_000,
            Species::Hedgehog => 30_000,
            Species::RoeDeer => 100_000,
        };
        let cand: Vec<usize> = (0..g.cells.len())
            .filter(|&i| home_ok(s, &g.cells[i]))
            .filter(|&i| near.is_none_or(|(p, r)| dist(g.centre(i), p) <= r))
            .collect();
        if cand.is_empty() {
            return None;
        }
        let taken: Vec<PosMm> = self
            .dens_in_use(s, t)
            .into_iter()
            .map(|d| self.wildlife.homes[d as usize].pos)
            .collect();
        let mut best: Option<(i64, PosMm)> = None;
        for _ in 0..60 {
            let c = g.centre(*rng.pick(&cand));
            let p = PosMm::new(
                c.x + rng.range(-6_000, 6_000),
                c.y + rng.range(-6_000, 6_000),
                0,
            );
            let p = if in_building(&self.graph.footprints, p) {
                c
            } else {
                p
            };
            if in_building(&self.graph.footprints, p) {
                continue;
            }
            // Spread out, away from the map's edge (where the range would
            // run past it), on ground its kind likes.
            let gap = taken
                .iter()
                .map(|q| dist(p, *q))
                .min()
                .unwrap_or(spacing)
                .min(spacing);
            let range = s.ways().range_mm;
            let edge = (p.x - g.min.x)
                .min(g.max.x - p.x)
                .min(p.y - g.min.y)
                .min(g.max.y - p.y)
                .clamp(0, range);
            let like = s.ways().likes[g.hab(p) as usize];
            let score =
                gap * 1_000 / spacing + edge * 1_000 / range + like * 300 + rng.below(100) as i64;
            if best.is_none_or(|(b, _)| score > b) {
                best = Some((score, p));
            }
        }
        best.map(|(_, p)| p)
    }

    fn new_den(&mut self, s: Species, pos: PosMm) -> u32 {
        let id = self.wildlife.homes.len() as u32;
        self.wildlife.homes.push(Den {
            id,
            species: s,
            pos,
            made: self.tick,
            moved: 0,
        });
        id
    }

    #[allow(clippy::too_many_arguments)]
    fn new_animal(
        &mut self,
        s: Species,
        female: bool,
        born_day: i64,
        came: Came,
        mother: Option<AnimalId>,
        home: u32,
        since: Tick,
    ) -> AnimalId {
        let id = AnimalId(self.wildlife.animals.len() as u32);
        self.wildlife.animals.push(Animal {
            id,
            species: s,
            female,
            born_day,
            came,
            mother,
            home,
            since,
            fate: Fate::Alive,
            fate_at: 0,
            fate_pos: PosMm::default(),
            why: String::new(),
            in_since: since,
            round: Vec::new(),
        });
        match came {
            Came::Settled => self.wildlife.settled += 1,
            Came::Born => self.wildlife.born += 1,
            Came::Arrived => self.wildlife.arrived += 1,
        }
        id
    }

    /// Records a happening, and notes it in the journal if the animal (or
    /// `also`) is in it.
    fn wild_happened(&mut self, id: AnimalId, also: Option<AnimalId>, what: String) {
        let at = self.tick;
        self.wildlife.log.push(Happening {
            at,
            animal: id,
            what: what.clone(),
        });
        if self.wildlife.log.len() > LOG_KEPT {
            let cut = self.wildlife.log.len() - LOG_KEPT;
            self.wildlife.log.drain(..cut);
        }
        let named = |x: AnimalId| self.wild_journal.entries.iter().any(|e| e.animal == x);
        // Notes only while the player has asked for them.
        if self.wild_journal.notify && (named(id) || also.is_some_and(named)) {
            let text = format!("{}: {what}", self.animal_label(id));
            self.wild_journal.note(Note {
                at,
                animal: id,
                text,
            });
        }
    }

    /// Wildlife first looked at: the animals the ground has room for.
    fn wild_settle(&mut self) -> [usize; 4] {
        let now = self.tick;
        let today = day_of(now);
        let doy = day_of_year(today) as i64;
        let g = self.wild_ground();
        let room = room(&g);
        let mut rng = SimRng::stream(self.seed, "wild_settle", today);
        let mut made = [0usize; 4];
        let age = |rng: &mut SimRng, lo: i64, hi: i64| rng.range(lo * YEAR, hi * YEAR - 1);
        // Foxes: a pair to an earth, with this year's cubs in season.
        for _ in 0..room[0] {
            let Some(p) = self.pick_site(&g, Species::Fox, None, &mut rng, now) else {
                break;
            };
            let den = self.new_den(Species::Fox, p);
            let dog = age(&mut rng, 1, 4);
            self.new_animal(
                Species::Fox,
                false,
                today as i64 - dog,
                Came::Settled,
                None,
                den,
                now,
            );
            let vix = age(&mut rng, 1, 4);
            let mum = self.new_animal(
                Species::Fox,
                true,
                today as i64 - vix,
                Came::Settled,
                None,
                den,
                now,
            );
            made[0] += 2;
            if (1..=16).contains(&doy) {
                for _ in 0..rng.range(2, 4) {
                    let f = rng.below(2) == 0;
                    self.new_animal(
                        Species::Fox,
                        f,
                        today as i64 - (doy - 1),
                        Came::Settled,
                        Some(mum),
                        den,
                        now,
                    );
                    made[0] += 1;
                }
            }
        }
        // Badgers: a clan to a sett.
        for _ in 0..room[1] {
            let Some(p) = self.pick_site(&g, Species::Badger, None, &mut rng, now) else {
                break;
            };
            let den = self.new_den(Species::Badger, p);
            let n = rng.range(4, 6);
            let mut sow = None;
            let mut oldest = 0;
            for k in 0..n {
                let a = age(&mut rng, 1, 6);
                let female = k % 2 == 0;
                let id = self.new_animal(
                    Species::Badger,
                    female,
                    today as i64 - a,
                    Came::Settled,
                    None,
                    den,
                    now,
                );
                if female && a > oldest {
                    oldest = a;
                    sow = Some(id);
                }
            }
            made[1] += n as usize;
            let since_birth = (doy + YEAR - 26) % YEAR;
            if since_birth <= 18 {
                for _ in 0..rng.range(1, 3) {
                    let f = rng.below(2) == 0;
                    self.new_animal(
                        Species::Badger,
                        f,
                        today as i64 - since_birth,
                        Came::Settled,
                        sow,
                        den,
                        now,
                    );
                    made[1] += 1;
                }
            }
        }
        // Hedgehogs: each to its own nest.
        for k in 0..room[2] {
            let Some(p) = self.pick_site(&g, Species::Hedgehog, None, &mut rng, now) else {
                break;
            };
            let den = self.new_den(Species::Hedgehog, p);
            let a = age(&mut rng, 1, 4);
            self.new_animal(
                Species::Hedgehog,
                k % 2 == 0,
                today as i64 - a,
                Came::Settled,
                None,
                den,
                now,
            );
            made[2] += 1;
        }
        // Roe deer: each its own lying-up place.
        for k in 0..room[3] {
            let Some(p) = self.pick_site(&g, Species::RoeDeer, None, &mut rng, now) else {
                break;
            };
            let den = self.new_den(Species::RoeDeer, p);
            let a = age(&mut rng, 1, 6);
            self.new_animal(
                Species::RoeDeer,
                k % 2 == 0,
                today as i64 - a,
                Came::Settled,
                None,
                den,
                now,
            );
            made[3] += 1;
        }
        made
    }

    /// Natural deaths at noon, and young with no one to keep them.
    fn wild_deaths(&mut self, day: u64, now: Tick) {
        for i in 0..self.wildlife.animals.len() {
            let a = &self.wildlife.animals[i];
            if !a.here_at(now) || a.fate != Fate::Alive {
                continue;
            }
            let w = a.species.ways();
            let age = a.age_days(day);
            let why = if age >= w.oldest {
                Some("died of old age")
            } else {
                let p = if age < YEAR {
                    w.die_young_ppm
                } else {
                    w.die_adult_ppm
                };
                let mut rng =
                    SimRng::stream(self.seed, "wild_death", (day << 24) ^ u64::from(a.id.0));
                (rng.below(1_000_000) < p).then_some("died (natural causes)")
            };
            if let Some(why) = why {
                self.wild_dies(i, now, why);
            }
        }
        // Young that cannot fend for themselves.
        for i in 0..self.wildlife.animals.len() {
            let a = &self.wildlife.animals[i];
            if !a.here_at(now)
                || a.fate != Fate::Alive
                || a.age_days(day) >= a.species.ways().weaned
            {
                continue;
            }
            let Some(m) = a.mother else {
                continue;
            };
            if self.wildlife.animals[m.index()].here_at(now) {
                continue;
            }
            let kept = match a.species {
                Species::Fox => self.den_adults(a.home, now, day).iter().any(|x| !x.female),
                Species::Badger => !self.den_adults(a.home, now, day).is_empty(),
                _ => false,
            };
            if !kept {
                self.wild_dies(
                    i,
                    now,
                    "died: its mother was gone and it was too young to fend for itself",
                );
            }
        }
    }

    fn wild_dies(&mut self, i: usize, now: Tick, why: &str) {
        let pos = self
            .animal_pos(AnimalId(i as u32), now)
            .unwrap_or_else(|| self.den_pos(&self.wildlife.animals[i]));
        let a = &mut self.wildlife.animals[i];
        a.fate = Fate::Died;
        a.fate_at = now;
        a.fate_pos = pos;
        a.why = why.to_string();
        let id = a.id;
        self.wildlife.died += 1;
        self.wild_happened(id, None, why.to_string());
    }

    /// Births at noon, in season.
    fn wild_births(&mut self, day: u64, now: Tick) {
        let doy = day_of_year(day);
        let year = ec_sim_folk::life::year_of(day);
        let mut litters: Vec<(AnimalId, u32, u64)> = Vec::new();
        let here: Vec<&Animal> = self
            .wildlife
            .animals
            .iter()
            .filter(|a| a.here_at(now))
            .collect();
        let any_male = |s: Species| {
            here.iter()
                .any(|a| a.species == s && !a.female && a.adult(day))
        };
        let draw = |key: u64, n: u64| hash_draw(self.seed, "wild_breed", (year << 32) ^ key, n);
        match doy {
            1 => {
                // Fox cubs: the earth's oldest vixen, with a dog fox there.
                for d in self.dens_in_use(Species::Fox, now) {
                    let adults = self.den_adults(d, now, day);
                    if !adults.iter().any(|a| !a.female) {
                        continue;
                    }
                    if let Some(m) = adults
                        .iter()
                        .filter(|a| a.female)
                        .min_by_key(|a| (a.born_day, a.id))
                    {
                        litters.push((m.id, d, 3 + draw(u64::from(m.id.0), 4)));
                    }
                }
            }
            26 => {
                for d in self.dens_in_use(Species::Badger, now) {
                    let adults = self.den_adults(d, now, day);
                    if !adults.iter().any(|a| !a.female) {
                        continue;
                    }
                    if let Some(m) = adults
                        .iter()
                        .filter(|a| a.female)
                        .min_by_key(|a| (a.born_day, a.id))
                    {
                        litters.push((m.id, d, 1 + draw(u64::from(m.id.0), 3)));
                    }
                }
            }
            _ => {}
        }
        for a in &here {
            if !a.female || !a.adult(day) {
                continue;
            }
            match a.species {
                Species::Hedgehog
                    if doy == 7 + draw(u64::from(a.id.0), 5)
                        && any_male(Species::Hedgehog)
                        && !hibernating(a, day) =>
                {
                    litters.push((a.id, a.home, 3 + draw(u64::from(a.id.0) ^ 0xFF, 4)));
                }
                Species::RoeDeer
                    if a.age_days(day) >= 2 * YEAR - 4
                        && doy == 5 + draw(u64::from(a.id.0), 3)
                        && any_male(Species::RoeDeer) =>
                {
                    let r = draw(u64::from(a.id.0) ^ 0xFF, 100);
                    litters.push((
                        a.id,
                        a.home,
                        if r < 25 {
                            1
                        } else if r < 90 {
                            2
                        } else {
                            3
                        },
                    ));
                }
                _ => {}
            }
        }
        for (mum, den, n) in litters {
            let s = self.wildlife.animals[mum.index()].species;
            let mut ids = Vec::new();
            for k in 0..n {
                let female = hash_draw(
                    self.seed,
                    "wild_sex",
                    (u64::from(mum.0) << 32) ^ (day << 8) ^ k,
                    2,
                ) == 0;
                ids.push(self.new_animal(s, female, day as i64, Came::Born, Some(mum), den, now));
            }
            let what = format!(
                "gave birth to {n} {}{} in its {} ({})",
                s.young(),
                if n == 1 { "" } else { "s" },
                s.home(),
                ids.iter()
                    .map(|i| i.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            self.wild_happened(mum, None, what);
        }
    }

    /// Young leaving home: to a home of their own, or off the map.
    fn wild_moves(&mut self, day: u64, now: Tick, goals: &mut BTreeMap<AnimalId, Goal>) {
        let doy = day_of_year(day);
        let g = self.wild_ground();
        let room = room(&g);
        let mut rng = SimRng::stream(self.seed, "wild_moves", day);
        let mut going: Vec<(usize, &'static str)> = Vec::new();
        for (i, a) in self.wildlife.animals.iter().enumerate() {
            if !a.here_at(now) || a.fate != Fate::Alive {
                continue;
            }
            let age = a.age_days(day);
            let key = u64::from(a.id.0);
            let with_mother = a
                .mother
                .is_some_and(|m| self.wildlife.animals[m.index()].home == a.home);
            match a.species {
                Species::Fox if (10..YEAR).contains(&age) && with_mother => {
                    let leave_day = 17 + hash_draw(self.seed, "wild_disperse", key, 8);
                    let goes = !a.female || hash_draw(self.seed, "wild_stays", key, 2) == 0;
                    if doy == leave_day && goes {
                        going.push((i, "away"));
                    }
                }
                Species::Badger if doy == 17 && (YEAR..2 * YEAR).contains(&age) && !a.female => {
                    if hash_draw(self.seed, "wild_disperse", key, 3) == 0 {
                        going.push((i, "away"));
                    }
                }
                Species::Hedgehog if age >= HEDGEHOG.weaned && with_mother => {
                    going.push((i, "near"));
                }
                Species::RoeDeer if doy == 5 && (20..2 * YEAR).contains(&age) && with_mother => {
                    going.push((i, if a.female { "near" } else { "away" }));
                }
                _ => {}
            }
        }
        // Setts with too many adults: the youngest go.
        if doy == 17 {
            for d in self.dens_in_use(Species::Badger, now) {
                let mut adults: Vec<(i64, usize)> = self
                    .den_adults(d, now, day)
                    .iter()
                    .map(|a| (-a.born_day, a.id.index()))
                    .collect();
                adults.sort_unstable();
                if adults.len() > SETT_MAX {
                    for (_, i) in adults[..adults.len() - SETT_MAX].iter() {
                        if !going.iter().any(|(j, _)| j == i) {
                            going.push((*i, "away"));
                        }
                    }
                }
            }
        }
        going.sort_unstable();
        for (i, how) in going {
            let a = self.wildlife.animals[i].clone();
            let s = a.species;
            let from = self.den_pos(&a);
            // A home on the map with room for it?
            let mut to: Option<u32> = None;
            match s {
                Species::Fox => {
                    // An earth missing one of its sex.
                    for d in self.dens_in_use(Species::Fox, now) {
                        if d != a.home
                            && !self
                                .den_adults(d, now, day)
                                .iter()
                                .any(|x| x.female == a.female)
                        {
                            to = Some(d);
                            break;
                        }
                    }
                    if to.is_none() && (self.dens_in_use(Species::Fox, now).len() as i64) < room[0]
                    {
                        if let Some(p) = self.pick_site(&g, s, None, &mut rng, now) {
                            to = Some(self.new_den(s, p));
                        }
                    }
                }
                Species::Badger => {
                    for d in self.dens_in_use(Species::Badger, now) {
                        if d != a.home && self.den_adults(d, now, day).len() < SETT_MAX {
                            to = Some(d);
                            break;
                        }
                    }
                    if to.is_none()
                        && (self.dens_in_use(Species::Badger, now).len() as i64) < room[1]
                    {
                        if let Some(p) = self.pick_site(&g, s, None, &mut rng, now) {
                            to = Some(self.new_den(s, p));
                        }
                    }
                }
                Species::Hedgehog | Species::RoeDeer => {
                    // Itself included: room for one more on its own?
                    if (self.independent(s, now, day) as i64) <= room[s.ix()] {
                        let near = (how == "near").then_some((from, 300_000));
                        let site = self
                            .pick_site(&g, s, near, &mut rng, now)
                            .or_else(|| self.pick_site(&g, s, None, &mut rng, now));
                        if let Some(p) = site {
                            to = Some(self.new_den(s, p));
                        }
                    }
                }
            }
            let id = a.id;
            match to {
                Some(d) => {
                    self.wildlife.animals[i].home = d;
                    let what = format!(
                        "left its mother's {} for one of its own ({:.0} m away)",
                        s.home(),
                        dist(from, self.wildlife.homes[d as usize].pos) as f64 / 1000.0
                    );
                    self.wild_happened(id, None, what);
                }
                None => {
                    let e = exit_point(&g, from);
                    goals.insert(id, Goal::Leave(e));
                    let what = format!(
                        "is leaving the map tonight by the {} edge: no room here",
                        edge_name(&g, e)
                    );
                    self.wildlife.log.push(Happening {
                        at: now,
                        animal: id,
                        what,
                    });
                }
            }
        }
    }

    /// Newcomers from beyond the map, where there is room.
    fn wild_newcomers(&mut self, day: u64, now: Tick) {
        let g = self.wild_ground();
        let room = room(&g);
        for s in Species::ALL {
            let mut rng = SimRng::stream(self.seed, "wild_come", (day << 4) | s.ix() as u64);
            if rng.below(4) != 0 {
                continue;
            }
            // What is missing, and where it would live.
            let mut want: Option<(bool, u32)> = None;
            match s {
                Species::Fox | Species::Badger => {
                    let dens = self.dens_in_use(s, now);
                    for d in &dens {
                        let adults = self.den_adults(*d, now, day);
                        let lack = [true, false]
                            .into_iter()
                            .find(|f| !adults.iter().any(|a| a.female == *f));
                        if let Some(f) = lack {
                            want = Some((f, *d));
                            break;
                        }
                    }
                    if want.is_none() && (dens.len() as i64) < room[s.ix()] {
                        if let Some(p) = self.pick_site(&g, s, None, &mut rng, now) {
                            want = Some((true, self.new_den(s, p)));
                        }
                    }
                }
                Species::Hedgehog | Species::RoeDeer => {
                    if (self.independent(s, now, day) as i64) < room[s.ix()] {
                        let female = rng.below(2) == 0;
                        if let Some(p) = self.pick_site(&g, s, None, &mut rng, now) {
                            want = Some((female, self.new_den(s, p)));
                        }
                    }
                }
            }
            let Some((female, den)) = want else {
                continue;
            };
            // In at dusk from a point on the edge.
            let (set, _) = sun(day);
            let came = (set.max(now as i64 + 1) as Tick) + rng.below(60) * MIN;
            let side = rng.below(4);
            let along = |lo: i64, hi: i64, rng: &mut SimRng| rng.range(lo, hi);
            let entry = match side {
                0 => PosMm::new(g.min.x, along(g.min.y, g.max.y, &mut rng), 0),
                1 => PosMm::new(g.max.x, along(g.min.y, g.max.y, &mut rng), 0),
                2 => PosMm::new(along(g.min.x, g.max.x, &mut rng), g.min.y, 0),
                _ => PosMm::new(along(g.min.x, g.max.x, &mut rng), g.max.y, 0),
            };
            let age = rng.range(YEAR, 3 * YEAR);
            let id = self.new_animal(s, female, day as i64 - age, Came::Arrived, None, den, came);
            self.wildlife.animals[id.index()].round = vec![Stop {
                kind: StopKind::Edge,
                pos: entry,
                arrive: came,
                leave: came,
            }];
            let what = format!(
                "a {} coming in from beyond the map tonight by the {} edge",
                s.sex(female),
                edge_name(&g, entry)
            );
            self.wildlife.log.push(Happening {
                at: now,
                animal: id,
                what,
            });
        }
    }

    /// Noon: the day's lifecycle, then everyone's next 24 hours.
    pub(crate) fn on_wild_day(&mut self, day: u64) {
        if !self.wildlife.on || day <= self.wildlife.day {
            return;
        }
        self.wildlife.day = day;
        self.schedule(at(day + 1, 12, 0), Event::WildDay { day: day + 1 });
        self.wild_refresh_ground();
        let now = self.tick;
        self.journal_catch_up(now);
        // Left last night: on record.
        let gone: Vec<AnimalId> = self
            .wildlife
            .animals
            .iter()
            .filter(|a| a.fate == Fate::Left && a.fate_at <= now && a.fate_at + DAY > now)
            .map(|a| a.id)
            .collect();
        for id in gone {
            let a = &self.wildlife.animals[id.index()];
            let g = self.wild_ground();
            let what = format!(
                "left the map by the {} edge at {} ({})",
                edge_name(&g, a.fate_pos),
                fmt_hm(a.fate_at),
                a.why
            );
            self.wild_happened(id, None, what);
        }
        self.wild_deaths(day, now);
        self.wild_births(day, now);
        let mut goals = BTreeMap::new();
        self.wild_moves(day, now, &mut goals);
        self.wild_newcomers(day, now);
        // Hibernation, for the journal.
        let doy = day_of_year(day);
        let turning: Vec<(AnimalId, bool)> = self
            .wildlife
            .animals
            .iter()
            .filter(|a| a.species == Species::Hedgehog && a.here_at(now) && doy != 0)
            .filter_map(|a| {
                let (was, is) = (hibernating(a, day - 1), hibernating(a, day));
                (was != is).then_some((a.id, is))
            })
            .collect();
        for (id, asleep) in turning {
            let what = if asleep {
                "has gone into hibernation in its nest"
            } else {
                "has woken from hibernation"
            };
            self.wild_happened(id, None, what.into());
        }
        self.wild_plan_all(day, now, &goals);
    }

    /// A building put up: ways through it are given up, homes under it
    /// moved.
    pub(crate) fn wild_after_build(&mut self) {
        let len = self.graph.footprints.len();
        let seen = self.wildlife.fp_seen as usize;
        if !self.wildlife.on || len <= seen {
            return;
        }
        let new: Vec<Footprint> = self.graph.footprints[seen..].to_vec();
        self.wildlife.fp_seen = len as u32;
        self.wild_refresh_ground();
        let now = self.tick;
        let g = self.wild_ground();
        let mut moved = vec![false; self.wildlife.homes.len()];
        for d in 0..self.wildlife.homes.len() {
            let den = self.wildlife.homes[d].clone();
            if !new.iter().any(|f| rect_gap(den.pos, f) < 2_000) {
                continue;
            }
            let folk: Vec<AnimalId> = self
                .wildlife
                .animals
                .iter()
                .filter(|a| a.home == d as u32 && (a.fate == Fate::Alive || a.here_at(now)))
                .map(|a| a.id)
                .collect();
            if folk.is_empty() {
                continue;
            }
            let mut rng = SimRng::stream(self.seed, "wild_rehome", now ^ (u64::from(den.id) << 40));
            let site = self
                .pick_site(
                    &g,
                    den.species,
                    Some((den.pos, den.species.ways().range_mm)),
                    &mut rng,
                    now,
                )
                .or_else(|| self.pick_site(&g, den.species, None, &mut rng, now));
            let Some(p) = site else {
                continue;
            };
            let old = den.pos;
            self.wildlife.homes[d].pos = p;
            self.wildlife.homes[d].moved += 1;
            moved[d] = true;
            for id in folk {
                let what = format!(
                    "its {} was built over; it is moving to a new one {:.0} m away",
                    den.species.home(),
                    dist(old, p) as f64 / 1000.0
                );
                self.wild_happened(id, None, what);
            }
        }
        for i in 0..self.wildlife.animals.len() {
            let a = &self.wildlife.animals[i];
            let arriving = a.fate == Fate::Alive && a.since > now;
            if !a.here_at(now) && !arriving {
                continue;
            }
            let hit = moved[a.home as usize] || crosses(&a.round, now, &new);
            if hit {
                self.wild_replan(i, now);
            }
        }
    }

    /// Plans the rest of animal `i`'s 24 hours from `now`, keeping what is
    /// past.
    fn wild_replan(&mut self, i: usize, now: Tick) {
        let ad = activity_day(now);
        let a = &self.wildlife.animals[i];
        // A kid with its mother goes as she does.
        let age = a.age_days(ad.max(1));
        if a.fate == Fate::Alive
            && a.species == Species::RoeDeer
            && (DEER.in_home..YEAR).contains(&age)
        {
            if let Some(m) = a.mother {
                let m = &self.wildlife.animals[m.index()];
                if m.here_at(now) && m.home == a.home && !m.round.is_empty() {
                    let r = m.round.clone();
                    self.wildlife.animals[i].round = r;
                    return;
                }
            }
        }
        let leaving = a.fate == Fate::Left && a.fate_at > now;
        let goal = leaving.then_some(Goal::Leave(a.fate_pos));
        let salt = 1 + (now % 1_000_003);
        if a.since > now {
            let stops = self.plan_wild_day(i, ad, now, goal, salt);
            self.set_round(i, stops, leaving);
            return;
        }
        let mut keep: Vec<Stop> = Vec::new();
        for s in &a.round {
            if s.arrive <= now {
                keep.push(*s);
            }
        }
        let (cur, kind) = pos_on(&a.round, now).unwrap_or((self.den_pos(a), Some(StopKind::Home)));
        // Cut the round at now.
        match kind {
            Some(_) => {
                if let Some(l) = keep.last_mut() {
                    l.leave = now;
                }
            }
            None => keep.push(Stop {
                kind: StopKind::Out,
                pos: cur,
                arrive: now,
                leave: now,
            }),
        }
        // Plan on from where it is (the planner reads the round so far).
        self.wildlife.animals[i].round = keep.clone();
        let tail = self.plan_wild_day(i, ad, now, goal, salt);
        let mut stops = keep;
        let last = stops.len() - 1;
        // The tail starts where it is now: join the two.
        stops[last].leave = tail[0].leave;
        stops.extend_from_slice(&tail[1..]);
        self.set_round(i, stops, leaving);
        // Kids with this mother follow.
        let id = self.wildlife.animals[i].id;
        for k in 0..self.wildlife.animals.len() {
            let kid = &self.wildlife.animals[k];
            if kid.mother == Some(id)
                && kid.species == Species::RoeDeer
                && kid.here_at(now)
                && k != i
            {
                let age = kid.age_days(day_of(now));
                if (DEER.in_home..YEAR).contains(&age) && kid.home == self.wildlife.animals[i].home
                {
                    let r = self.wildlife.animals[i].round.clone();
                    self.wildlife.animals[k].round = r;
                }
            }
        }
    }

    fn set_round(&mut self, i: usize, stops: Vec<Stop>, leaving: bool) {
        let a = &mut self.wildlife.animals[i];
        a.round = stops;
        if leaving {
            let last = *a.round.last().expect("stops");
            if last.kind == StopKind::Edge {
                a.fate_at = last.arrive;
                a.fate_pos = last.pos;
            } else {
                // Could not get out tonight: still here.
                a.fate = Fate::Alive;
                a.fate_at = 0;
                a.why.clear();
                self.wildlife.left -= 1;
            }
        }
    }
}

/// Whether what is left of a round from `now` meets any of `fps`.
fn crosses(round: &[Stop], now: Tick, fps: &[Footprint]) -> bool {
    for (k, s) in round.iter().enumerate() {
        if s.leave >= now && in_building(fps, s.pos) {
            return true;
        }
        if let Some(n) = round.get(k + 1) {
            if n.arrive > now {
                let from = if s.leave >= now {
                    s.pos
                } else {
                    pos_on(round, now).map_or(s.pos, |x| x.0)
                };
                if !clear_of(fps, from, n.pos) || in_building(fps, from) {
                    return true;
                }
            }
        }
    }
    false
}

// ------------------------------------------------------------- what is seen

/// What can be said of an animal at a moment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Seen {
    /// No such animal on the map (yet).
    NotHere,
    /// Out in the open on the map: it can be found.
    Out {
        pos: PosMm,
        hab: Habitat,
    },
    /// Gone past the map's edge for now (its range runs beyond it).
    Beyond {
        since: Tick,
    },
    /// In its home: since when, and whether hibernating or a young one not
    /// yet out.
    Home {
        since: Tick,
        hibernating: bool,
        unborn_out: bool,
    },
    Died {
        at: Tick,
        pos: PosMm,
        why: String,
    },
    Left {
        at: Tick,
        pos: PosMm,
    },
}

impl World {
    pub fn animal(&self, id: AnimalId) -> Option<&Animal> {
        self.wildlife.animals.get(id.index())
    }

    /// Where an animal truly is (on its round), if it is on the map now.
    pub fn animal_pos(&self, id: AnimalId, t: Tick) -> Option<PosMm> {
        let a = self.animal(id)?;
        if !a.here_at(t) {
            return None;
        }
        pos_on(&a.round, t).map(|x| x.0)
    }

    pub fn animal_seen(&self, id: AnimalId, t: Tick) -> Seen {
        let Some(a) = self.animal(id) else {
            return Seen::NotHere;
        };
        match a.fate {
            Fate::Died if t >= a.fate_at => {
                return Seen::Died {
                    at: a.fate_at,
                    pos: a.fate_pos,
                    why: a.why.clone(),
                }
            }
            Fate::Left if t >= a.fate_at => {
                return Seen::Left {
                    at: a.fate_at,
                    pos: a.fate_pos,
                }
            }
            _ => {}
        }
        if a.since > t {
            return Seen::NotHere;
        }
        let day = activity_day(t).max(1);
        match pos_on(&a.round, t) {
            Some((_, Some(StopKind::Home))) | None => Seen::Home {
                since: Self::in_since_at(a, t),
                hibernating: hibernating(a, day),
                unborn_out: a.age_days(day) < a.species.ways().in_home,
            },
            Some((p, _)) => {
                let g = self.wild_ground();
                if g.inside(p) {
                    Seen::Out {
                        pos: p,
                        hab: g.hab(p),
                    }
                } else {
                    let since = last_out(&g, &a.round, t).map_or(a.round[0].arrive, |x| x.0 + 1);
                    Seen::Beyond { since }
                }
            }
        }
    }

    /// Whether an animal can be seen (and so picked) at `t`.
    pub fn animal_visible(&self, id: AnimalId, t: Tick) -> bool {
        matches!(self.animal_seen(id, t), Seen::Out { .. })
    }

    /// Animals out in the open on the map at `t`.
    pub fn wild_visible(&self, t: Tick) -> Vec<(AnimalId, Species, PosMm)> {
        let g = self.wild_ground();
        self.wildlife
            .animals
            .iter()
            .filter(|a| a.here_at(t))
            .filter_map(|a| match pos_on(&a.round, t) {
                Some((p, k)) if k != Some(StopKind::Home) && g.inside(p) => {
                    Some((a.id, a.species, p))
                }
                _ => None,
            })
            .collect()
    }

    /// The nearest animal out in the open within `radius` of `p`.
    pub fn animal_near(&self, p: PosMm, radius: i64, t: Tick) -> Option<AnimalId> {
        self.wild_visible(t)
            .into_iter()
            .map(|(id, _, q)| (dist(p, q), id))
            .filter(|(d, _)| *d <= radius)
            .min()
            .map(|(_, id)| id)
    }

    /// Animals on the map, by kind.
    pub fn wild_counts(&self, t: Tick) -> [u32; 4] {
        let mut n = [0u32; 4];
        for a in &self.wildlife.animals {
            if a.here_at(t) {
                n[a.species.ix()] += 1;
            }
        }
        n
    }

    /// Animals on the map by district and kind (the distant view's counts).
    pub fn wild_by_district(&self, t: Tick, cell_mm: i64) -> BTreeMap<(u32, Species), u32> {
        let mut m = BTreeMap::new();
        for a in &self.wildlife.animals {
            if let Some(p) = self.animal_pos(a.id, t) {
                *m.entry((crate::partition::district_at(p, cell_mm), a.species))
                    .or_insert(0) += 1;
            }
        }
        m
    }

    /// The last moment an animal was out in the open on the map by `t`, and
    /// where: from today's round, else the journal's record.
    pub fn animal_last_seen(&self, id: AnimalId, t: Tick) -> Option<(Tick, PosMm)> {
        let a = self.animal(id)?;
        let g = self.wild_ground();
        let today = if a.round.is_empty() {
            None
        } else {
            last_out(
                &g,
                &a.round,
                t.min(
                    a.fate_at
                        .max(a.since)
                        .max(if a.fate == Fate::Alive { t } else { 0 }),
                ),
            )
        };
        let kept = self
            .journal_entry(id)
            .filter(|e| e.last_seen > 0 || e.first_seen > 0)
            .map(|e| (e.last_seen, e.last_pos));
        match (today, kept) {
            (Some(x), Some(y)) => Some(if x.0 >= y.0 { x } else { y }),
            (x, y) => x.or(y),
        }
    }

    pub fn journal_entry(&self, id: AnimalId) -> Option<&Entry> {
        self.wild_journal.entries.iter().find(|e| e.animal == id)
    }

    /// "Bramble (fox ANI-0003)" or "fox ANI-0003".
    pub fn animal_label(&self, id: AnimalId) -> String {
        let Some(a) = self.animal(id) else {
            return format!("{id}");
        };
        match self.journal_entry(id) {
            Some(e) if !e.name.is_empty() => format!("{} ({} {id})", e.name, a.species.name()),
            _ => format!("{} {id}", a.species.name()),
        }
    }

    fn where_label(&self, p: PosMm) -> String {
        // The nearest named street within 60 m.
        let mut best: Option<(i64, &str)> = None;
        for e in &self.graph.edges {
            if e.removed
                || !matches!(e.kind, EdgeKind::Street | EdgeKind::Footpath)
                || e.label.is_empty()
            {
                continue;
            }
            let (a, b) = (
                flat(self.graph.node(e.a).pos),
                flat(self.graph.node(e.b).pos),
            );
            let d = dist(p, closest_on_segment(p, a, b).0);
            if d <= 60_000 && best.is_none_or(|(x, _)| d < x) {
                best = Some((d, &e.label));
            }
        }
        let at = format!(
            "({:.0} m, {:.0} m)",
            p.x as f64 / 1000.0,
            p.y as f64 / 1000.0
        );
        match best {
            Some((d, l)) => format!("{at}, {:.0} m from {l}", d as f64 / 1000.0),
            None => at,
        }
    }

    /// What can be said of an animal now, in words.
    pub fn animal_status(&self, id: AnimalId, t: Tick) -> String {
        let Some(a) = self.animal(id) else {
            return format!("there is no animal numbered {id}");
        };
        let s = a.species;
        let last = self.animal_last_seen(id, t);
        let seen_note = |t0: Tick| match last {
            Some((lt, lp)) if lt <= t0 => {
                format!("; last seen {} at {}", fmt_hm(lt), self.where_label(lp))
            }
            _ => "; no sighting on record".to_string(),
        };
        match self.animal_seen(id, t) {
            Seen::NotHere => format!(
                "not on the map yet (coming in from beyond it at {})",
                fmt_hm(a.since)
            ),
            Seen::Out { pos, hab } => format!("out {} at {}", hab.label(), self.where_label(pos)),
            Seen::Beyond { since } => format!(
                "beyond the map's edge since {} (its range runs past it): cannot be seen there{}",
                fmt_hm(since),
                seen_note(t)
            ),
            Seen::Home {
                since,
                hibernating,
                unborn_out,
            } => {
                if unborn_out {
                    return format!(
                        "a {} in its {} with its mother since {}, too young to come out (cannot be seen); never seen out",
                        s.young(),
                        s.home(),
                        fmt_hm(since)
                    );
                }
                let what = if hibernating {
                    format!("hibernating in its {}", s.home())
                } else if s == Species::RoeDeer {
                    "lying up in cover".to_string()
                } else {
                    format!("in its {}", s.home())
                };
                format!(
                    "{what} since {} (cannot be seen){}",
                    fmt_hm(since),
                    seen_note(t)
                )
            }
            Seen::Died { at, pos, why } => format!(
                "{why} on day {} at {}, aged {}{}",
                day_of(at),
                self.where_label(pos),
                age_words(a.age_days(day_of(at))),
                seen_note(at)
            ),
            Seen::Left { at, pos } => {
                let g = self.wild_ground();
                format!(
                    "left the map by the {} edge at {} ({}){}",
                    edge_name(&g, pos),
                    fmt_hm(at),
                    a.why,
                    seen_note(at)
                )
            }
        }
    }

    /// An animal's panel.
    pub fn animal_lines(&self, id: AnimalId) -> Vec<String> {
        let Some(a) = self.animal(id) else {
            return vec![format!("No animal numbered {id}")];
        };
        let t = self.tick;
        let day = day_of(t);
        let mut v = Vec::new();
        let e = self.journal_entry(id);
        v.push(match e {
            Some(e) if !e.name.is_empty() => format!("{} ({id})", e.name),
            _ => format!("Unnamed {} ({id})", a.species.name()),
        });
        let age_at = if a.fate == Fate::Alive {
            day
        } else {
            day_of(a.fate_at)
        };
        v.push(format!(
            "{}: {}, {}",
            a.species.name(),
            a.species.sex(a.female),
            match a.came {
                Came::Born => format!(
                    "born here on day {} ({} old)",
                    a.born_day,
                    age_words(a.age_days(age_at))
                ),
                Came::Settled => format!("about {} old", age_words(a.age_days(age_at))),
                Came::Arrived => format!(
                    "came in from beyond the map on day {}, about {} old",
                    day_of(a.since),
                    age_words(a.age_days(age_at))
                ),
            }
        ));
        v.push(format!("Now: {}", self.animal_status(id, t)));
        if let Some(e) = e {
            v.push(format!(
                "Journal: {}first seen {} at {}{}",
                if e.tracked {
                    "followed; "
                } else {
                    "not followed; "
                },
                fmt_hm(e.first_seen),
                self.where_label(e.first_pos),
                if e.renames.is_empty() {
                    String::new()
                } else {
                    format!(
                        ", renamed {} time{}",
                        e.renames.len(),
                        if e.renames.len() == 1 { "" } else { "s" }
                    )
                }
            ));
        } else {
            v.push("Not in the journal: Enter names it, T follows it".into());
        }
        if let Some(m) = a.mother {
            v.push(format!("Mother: {}", self.animal_label(m)));
        }
        let young: Vec<String> = self
            .wildlife
            .animals
            .iter()
            .filter(|x| x.mother == Some(id) && x.here_at(t))
            .map(|x| self.animal_label(x.id))
            .collect();
        if !young.is_empty() {
            v.push(format!("Young here: {}", young.join(", ")));
        }
        v
    }

    /// The journal, for its panel.
    pub fn journal_lines(&self) -> Vec<String> {
        let t = self.tick;
        let mut v = vec![format!(
            "Wildlife journal: {} animals, {} followed{}",
            self.wild_journal.entries.len(),
            self.wild_journal
                .entries
                .iter()
                .filter(|e| e.tracked)
                .count(),
            if self.wild_journal.notify {
                "; notes on"
            } else {
                ""
            }
        )];
        for e in &self.wild_journal.entries {
            let a = &self.wildlife.animals[e.animal.index()];
            let archived = !a.here_at(t) && a.since <= t;
            v.push(format!(
                "{}{} {} ({}): {}",
                if archived { "[archived] " } else { "" },
                if e.name.is_empty() {
                    "unnamed"
                } else {
                    &e.name
                },
                a.species.name(),
                e.animal,
                self.animal_status(e.animal, t)
            ));
        }
        v
    }

    /// Journal entries whose name or kind contains `q` (any case).
    pub fn journal_find(&self, q: &str) -> Vec<AnimalId> {
        let q = q.to_lowercase();
        self.wild_journal
            .entries
            .iter()
            .filter(|e| {
                e.name.to_lowercase().contains(&q)
                    || self.wildlife.animals[e.animal.index()]
                        .species
                        .name()
                        .contains(&q)
            })
            .map(|e| e.animal)
            .collect()
    }

    /// The village panel's wildlife lines.
    pub fn wild_lines(&self) -> Vec<String> {
        if !self.wildlife.on {
            return Vec::new();
        }
        let n = self.wild_counts(self.tick);
        let out = self.wild_visible(self.tick).len();
        vec![
            format!(
                "Wildlife: {} foxes, {} badgers, {} hedgehogs, {} roe deer ({out} out in the open now)",
                n[0], n[1], n[2], n[3]
            ),
            format!(
                "  born {}, came in {}, died {}, left {}; journal {} ({} followed)",
                self.wildlife.born,
                self.wildlife.arrived,
                self.wildlife.died,
                self.wildlife.left,
                self.wild_journal.entries.len(),
                self.wild_journal.entries.iter().filter(|e| e.tracked).count()
            ),
        ]
    }

    /// At noon: each journal animal's last sighting from the 24 hours just
    /// gone, and a note for any seen again after a while.
    fn journal_catch_up(&mut self, now: Tick) {
        if self.wild_journal.entries.is_empty() {
            return;
        }
        let g = self.wild_ground();
        let notify = self.wild_journal.notify;
        let mut notes = Vec::new();
        for k in 0..self.wild_journal.entries.len() {
            let id = self.wild_journal.entries[k].animal;
            let a = &self.wildlife.animals[id.index()];
            if a.round.is_empty() {
                continue;
            }
            let upto = if a.fate == Fate::Alive {
                now
            } else {
                now.min(a.fate_at)
            };
            let Some((t, p)) = last_out(&g, &a.round, upto) else {
                continue;
            };
            let e = &mut self.wild_journal.entries[k];
            if t > e.last_seen {
                let first_today = first_out(&g, &a.round).unwrap_or(t);
                if notify && first_today > e.last_seen + REDISCOVER_DAYS * DAY {
                    notes.push((id, (first_today - e.last_seen) / DAY));
                }
                e.last_seen = t;
                e.last_pos = p;
            }
        }
        for (id, days) in notes {
            let text = format!(
                "{}: seen again after {days} days out of sight",
                self.animal_label(id)
            );
            self.wild_journal.note(Note {
                at: now,
                animal: id,
                text,
            });
        }
    }
}

/// The first moment a round has the animal out in the open on the ground.
pub fn first_out(g: &Ground, round: &[Stop]) -> Option<Tick> {
    for (i, s) in round.iter().enumerate() {
        if s.kind != StopKind::Home && g.inside(s.pos) {
            return Some(s.arrive);
        }
        if s.kind == StopKind::Home && i + 1 < round.len() && g.inside(s.pos) {
            return Some(s.leave);
        }
    }
    None
}

/// "2 years 3 days", "12 days".
pub fn age_words(days: i64) -> String {
    let (y, d) = (days.max(0) / YEAR, days.max(0) % YEAR);
    let ds = format!("{d} day{}", if d == 1 { "" } else { "s" });
    match y {
        0 => ds,
        1 => format!("1 year {ds}"),
        y => format!("{y} years {ds}"),
    }
}

// ---------------------------------------------------------------- commands

fn clean_name(name: &str) -> Result<String, String> {
    let n = name.trim();
    if n.is_empty() {
        return Err("a name cannot be empty".into());
    }
    if n.chars().count() > NAME_MAX {
        return Err(format!("a name can be at most {NAME_MAX} letters"));
    }
    if n.chars().any(|c| c.is_control()) {
        return Err("a name cannot hold control characters".into());
    }
    Ok(n.to_string())
}

impl World {
    pub(crate) fn cmd_set_wildlife(&mut self, on: bool) -> Result<String, String> {
        if self.wildlife.on == on {
            return Ok(if on {
                "Wildlife is already on"
            } else {
                "Wildlife is already off"
            }
            .into());
        }
        if !on {
            if !self.wildlife.animals.is_empty() {
                return Err("wild animals live here now: they cannot be taken off the map".into());
            }
            self.wildlife.on = false;
            return Ok("Wildlife off".into());
        }
        self.wildlife.on = true;
        self.wildlife.fp_seen = self.graph.footprints.len() as u32;
        self.wild_refresh_ground();
        let made = self.wild_settle();
        let now = self.tick;
        let ad = activity_day(now.max(12 * HOUR));
        let ad = if now < 12 * HOUR { 0 } else { ad };
        self.wildlife.day = ad;
        self.wild_plan_all(ad, now, &BTreeMap::new());
        self.schedule(at(ad + 1, 12, 0), Event::WildDay { day: ad + 1 });
        let dens = |s: Species, one: &str, many: &str| {
            let n = self.dens_in_use(s, now).len();
            format!("{n} {}", if n == 1 { one } else { many })
        };
        Ok(format!(
            "Wildlife on: {} foxes at {}, {} badgers at {}, {} hedgehogs, {} roe deer",
            made[0],
            dens(Species::Fox, "earth", "earths"),
            made[1],
            dens(Species::Badger, "sett", "setts"),
            made[2],
            made[3]
        ))
    }

    pub(crate) fn cmd_name_animal(&mut self, id: AnimalId, name: &str) -> Result<String, String> {
        let name = clean_name(name)?;
        if self.animal(id).is_none() {
            return Err(format!("there is no animal numbered {id}"));
        }
        let now = self.tick;
        let others = self
            .wild_journal
            .entries
            .iter()
            .filter(|e| e.animal != id && e.name == name)
            .count();
        let also = if others > 0 {
            format!(" (another animal is called {name} too)")
        } else {
            String::new()
        };
        if let Some(k) = self
            .wild_journal
            .entries
            .iter()
            .position(|e| e.animal == id)
        {
            let e = &mut self.wild_journal.entries[k];
            if e.name == name {
                return Ok(format!("{id} is already called {name}"));
            }
            let from = std::mem::replace(&mut e.name, name.clone());
            e.renames.push(Rename {
                at: now,
                from: from.clone(),
                to: name.clone(),
            });
            return Ok(if from.is_empty() {
                format!("{id} named {name}{also}")
            } else {
                format!("{from} ({id}) renamed {name}{also}")
            });
        }
        let pos = self.found_now(id)?;
        self.wild_journal.entries.push(Entry {
            animal: id,
            name: name.clone(),
            tracked: true,
            added: now,
            first_seen: now,
            first_pos: pos,
            last_seen: now,
            last_pos: pos,
            renames: Vec::new(),
        });
        let s = self.wildlife.animals[id.index()].species;
        Ok(format!(
            "{name}: a {} ({id}), in the journal and followed{also}",
            s.name()
        ))
    }

    /// An animal can be added to the journal only while it can be seen.
    fn found_now(&self, id: AnimalId) -> Result<PosMm, String> {
        let s = self.wildlife.animals[id.index()].species;
        match self.animal_seen(id, self.tick) {
            Seen::Out { pos, .. } => Ok(pos),
            Seen::NotHere => Err(format!("{id} is not on the map")),
            Seen::Home {
                unborn_out: true, ..
            } => Err(format!(
                "{id} is a {} still in its {}: nobody has seen it yet",
                s.young(),
                s.home()
            )),
            Seen::Home {
                hibernating: true, ..
            } => Err(format!("{id} is hibernating out of sight")),
            Seen::Home { .. } => Err(format!("{id} is in its {} out of sight", s.home())),
            Seen::Beyond { .. } => Err(format!("{id} is beyond the map's edge")),
            Seen::Died { .. } => Err(format!("{id} has died")),
            Seen::Left { .. } => Err(format!("{id} has left the map")),
        }
    }

    pub(crate) fn cmd_track_animal(&mut self, id: AnimalId, on: bool) -> Result<String, String> {
        if self.animal(id).is_none() {
            return Err(format!("there is no animal numbered {id}"));
        }
        let label = self.animal_label(id);
        if let Some(e) = self
            .wild_journal
            .entries
            .iter_mut()
            .find(|e| e.animal == id)
        {
            if e.tracked == on {
                return Ok(format!(
                    "{label} is already {}",
                    if on { "followed" } else { "not followed" }
                ));
            }
            e.tracked = on;
            return Ok(format!(
                "{label} {}",
                if on {
                    "followed again"
                } else {
                    "no longer followed (still in the journal)"
                }
            ));
        }
        if !on {
            return Err(format!("{label} is not in the journal"));
        }
        let pos = self.found_now(id)?;
        let now = self.tick;
        self.wild_journal.entries.push(Entry {
            animal: id,
            name: String::new(),
            tracked: true,
            added: now,
            first_seen: now,
            first_pos: pos,
            last_seen: now,
            last_pos: pos,
            renames: Vec::new(),
        });
        Ok(format!("{label} in the journal and followed"))
    }

    pub(crate) fn cmd_forget_animal(&mut self, id: AnimalId) -> Result<String, String> {
        let Some(k) = self
            .wild_journal
            .entries
            .iter()
            .position(|e| e.animal == id)
        else {
            return Err(format!("{id} is not in the journal"));
        };
        let label = self.animal_label(id);
        self.wild_journal.entries.remove(k);
        self.wild_journal.forgotten += 1;
        Ok(format!(
            "{label} taken out of the journal (the animal itself is untouched)"
        ))
    }

    pub(crate) fn cmd_set_wild_notes(&mut self, on: bool) -> Result<String, String> {
        self.wild_journal.notify = on;
        Ok(if on {
            "Wildlife notes on"
        } else {
            "Wildlife notes off"
        }
        .into())
    }

    // ----------------------------------------------------------- invariants

    /// Broken rules about the animals and the journal (empty when sound).
    pub fn wild_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        let w = &self.wildlife;
        let now = self.tick;
        for (i, d) in w.homes.iter().enumerate() {
            if d.id as usize != i {
                v.push(format!("home {i} numbered {}", d.id));
            }
        }
        let (mut died, mut left) = (0u32, 0u32);
        for (i, a) in w.animals.iter().enumerate() {
            if a.id.index() != i {
                v.push(format!("animal {i} numbered {}", a.id));
            }
            match a.fate {
                Fate::Died => died += 1,
                Fate::Left => left += 1,
                Fate::Alive => {}
            }
            let Some(den) = w.homes.get(a.home as usize) else {
                v.push(format!("{} has no home {}", a.id, a.home));
                continue;
            };
            if den.species != a.species {
                v.push(format!("{} lives in a {}'s home", a.id, den.species.name()));
            }
            if let Some(m) = a.mother {
                match w.animals.get(m.index()) {
                    Some(mm)
                        if mm.species == a.species
                            && mm.female
                            && mm.born_day < a.born_day
                            && m < a.id => {}
                    _ => v.push(format!("{} has an impossible mother {m}", a.id)),
                }
            }
            let arriving = a.fate == Fate::Alive && a.since > now;
            if !a.here_at(now) && !arriving {
                continue;
            }
            let r = &a.round;
            if r.is_empty() {
                v.push(format!("{} is on the map with no round", a.id));
                continue;
            }
            if !arriving
                && (r[0].arrive > now
                    || (r[r.len() - 1].leave < now && r[r.len() - 1].kind != StopKind::Edge))
            {
                v.push(format!("{}'s round does not cover now", a.id));
            }
            let fast = a.species.ways().speed * 11 / 10 + 1;
            for k in 0..r.len() {
                if r[k].leave < r[k].arrive {
                    v.push(format!("{} leaves a stop before it arrives", a.id));
                }
                if k > 0 && r[k].kind == StopKind::Edge && k + 1 != r.len() {
                    v.push(format!("{} leaves the map mid-round", a.id));
                }
                if let Some(n) = r.get(k + 1) {
                    if n.arrive < r[k].leave {
                        v.push(format!("{} arrives before it leaves", a.id));
                        continue;
                    }
                    let span = (n.arrive - r[k].leave) as i64;
                    if dist(r[k].pos, n.pos) > fast * span + 1_000 {
                        v.push(format!(
                            "{} jumps {} m in {} s at {}",
                            a.id,
                            dist(r[k].pos, n.pos) / 1000,
                            span,
                            fmt_hm(r[k].leave)
                        ));
                    }
                }
            }
            if a.fate == Fate::Left {
                let l = r[r.len() - 1];
                if l.kind != StopKind::Edge || l.arrive != a.fate_at || l.pos != a.fate_pos {
                    v.push(format!("{} left the map with no way to its edge", a.id));
                }
            }
            if a.here_at(now) {
                if let Some((p, _)) = pos_on(r, now) {
                    let disturbed = r.iter().any(|s| s.arrive == now || s.leave == now);
                    if !disturbed && in_building(&self.graph.footprints, p) {
                        v.push(format!(
                            "{} is inside a building at {}",
                            a.id,
                            fmt_clock(now)
                        ));
                    }
                }
            }
        }
        if died != w.died {
            v.push(format!("{died} dead on record, {} counted", w.died));
        }
        if left != w.left {
            v.push(format!("{left} gone on record, {} counted", w.left));
        }
        if (w.settled + w.born + w.arrived) as usize != w.animals.len() {
            v.push(format!(
                "{} settled, born or arrived but {} on record",
                w.settled + w.born + w.arrived,
                w.animals.len()
            ));
        }
        let mut seen = std::collections::BTreeSet::new();
        for e in &self.wild_journal.entries {
            if !seen.insert(e.animal) {
                v.push(format!("{} is in the journal twice", e.animal));
            }
            if e.animal.index() >= w.animals.len() {
                v.push(format!(
                    "the journal names {}, which never lived here",
                    e.animal
                ));
            }
            if let Some(r) = e.renames.last() {
                if r.to != e.name {
                    v.push(format!(
                        "{}'s name {} is not its last rename {}",
                        e.animal, e.name, r.to
                    ));
                }
            }
            if e.first_seen > e.last_seen || e.last_seen > now {
                v.push(format!("{}'s sightings are out of order", e.animal));
            }
        }
        v
    }
}
