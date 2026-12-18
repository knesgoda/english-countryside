//! Each building its own (SYS-28 launch register, L1 tools: GP-005 custom
//! building colours, GP-006 building mirroring, GP-007 building protection;
//! SYS-03, 04, 09, 14, 20; Section 74).
//!
//! **Colours.** Every building has a look: its front door, its window
//! frames, its walls and its roof, each in a colour from a palette that
//! suits what it is made of. Until someone chooses, a building shows the
//! colours it was built in: walls and roof by its materials (the same
//! materials its record names: brick, render, stone; slate, stone slate,
//! clay tiles, concrete tiles, thatch), the door one of the usual front
//! door colours and white window frames, picked from the world's seed so a
//! street is not all one colour and the same seed paints the same street.
//! `PaintBuilding` ("paint") changes one part to a colour from its palette:
//! - a door or window frames: a painter's job (2026: £225 a door,
//!   Checkatrade's painting a door guide, November 2026; £150 a window,
//!   Checkatrade's uPVC spraying guide, July 2026, nine windows to a house
//!   of the national space standard's 93 m² and in proportion);
//! - rendered walls: repainted at £30 a square metre of wall (Checkatrade's
//!   exterior painting guide, November 2026: £20 to £40);
//! - brick walls: tinted (brick cannot be painted without spoiling it) at
//!   £16 a square metre (Checkatrade's brick tinting guide: £13.50 to
//!   £18.50; that page was last revised in 2022);
//! - a roof: a new roof of the same kind in another shade, at the price
//!   the building's record already uses for a new roof; with building
//!   records on, its roof is renewed.
//!
//! Stone and timber keep their own colour, and thatch has no shades: those
//! are refused with the reason. A colour is chosen by its place in
//! [`COLOURS`], which only ever grows, so a save or a journal always means
//! the same colour. The building keeps its id, name, people and history:
//! the look is written into its record as one more line.
//!
//! Who may paint follows the works rules: in Management a council paints
//! only the buildings it keeps (the parish's own: council homes, public
//! buildings), paid from its account; a home someone owns, a business's
//! premises or the church are refused with the reason (only their keepers
//! could). Creative paints anything, by the Creative subsidy.
//!
//! **Protection.** `ProtectBuilding` ("protect") locks a building against
//! anything done to it without the player:
//! - upkeep (Section 37) still keeps it standing, but when its windows and
//!   doors or its roof wear out, an unprotected building gets new ones in
//!   the usual colours (white frames, the door it was built with, the roof's
//!   own shade), while a protected one gets them like for like in its own;
//! - a delegate cannot start works on it, and nor can the player while it
//!   is protected (lift the protection first);
//! - painting it is refused unless the command overrides the protection
//!   (`force`), which is written into its history;
//! - nothing in the simulation demolishes a building on its own; should
//!   anything ever, it must ask [`World::automation_may_change`] first.
//!
//! **Mirroring.** A building whose doors are not the same on both sides
//! (the shop with a flat over, the pub, the shop with flats) can be built
//! mirrored: placing its definition with [`MIRRORED`] after its id builds
//! it with every door, stair and yard on the other side, and "left" and
//! "right" in their names swapped. Its footprint is the same, so its
//! collisions are; its doors are checked to reach a street, and its yard a
//! cart way, as any building's are. A building whose doors already match
//! mirrored is refused ("nothing to mirror"). Mirroring is chosen when
//! building: a building standing with people inside and paths worn to its
//! doors is not turned round.
//!
//! **Saved small.** Only buildings someone has painted, protected or built
//! mirrored are in the `looks` chunk; a world without any has none, so
//! every earlier save and fixture is unchanged.

use crate::condition::{Keeper, Part as Fabric};
use crate::model::*;
use crate::works::{Quote, WorksMode};
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, PosMm, Tick};

/// A definition id with this after it is that definition mirrored.
pub const MIRRORED: &str = "~mirrored";

/// The definition a placing id names, without [`MIRRORED`].
pub fn base_def(id: &str) -> &str {
    id.strip_suffix(MIRRORED).unwrap_or(id)
}

/// Prices (pence, 2026).
pub const DOOR_P: i64 = 22_500;
pub const WINDOW_P: i64 = 15_000;
/// Windows on a house of the space standard's 93 m² of floor.
pub const WINDOWS_PER_HOUSE: i64 = 9;
pub const RENDER_P_PER_M2: i64 = 3_000;
pub const BRICK_TINT_P_PER_M2: i64 = 1_600;
/// Share of a wall that is wall, not door or window (per mille, a design
/// call).
pub const SOLID_WALL_PM: i64 = 800;
/// Notes kept per building's look.
pub const KEEP_NOTES: usize = 8;

/// A part of a building's look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    #[default]
    Door,
    Windows,
    Walls,
    Roof,
}
persist_unit_enum!(Part { Door = 0, Windows = 1, Walls = 2, Roof = 3 });

pub const PARTS: [Part; 4] = [Part::Door, Part::Windows, Part::Walls, Part::Roof];

impl Part {
    pub fn label(self) -> &'static str {
        match self {
            Part::Door => "front door",
            Part::Windows => "window frames",
            Part::Walls => "walls",
            Part::Roof => "roof",
        }
    }
}

/// What a building's walls are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Walls {
    Brick,
    Render,
    Stone,
    Timber,
    /// Not on record.
    Unknown,
}

impl Walls {
    pub fn label(self) -> &'static str {
        match self {
            Walls::Brick => "brick",
            Walls::Render => "render",
            Walls::Stone => "stone",
            Walls::Timber => "timber",
            Walls::Unknown => "not on record",
        }
    }
}

/// What a building's roof is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Roof {
    Slate,
    StoneSlate,
    ClayTile,
    ConcreteTile,
    Thatch,
    /// No pitched roof on record (sheet, lead, a shelter).
    Unknown,
}

impl Roof {
    pub fn label(self) -> &'static str {
        match self {
            Roof::Slate => "slate",
            Roof::StoneSlate => "stone slate",
            Roof::ClayTile => "clay tiles",
            Roof::ConcreteTile => "concrete tiles",
            Roof::Thatch => "thatch",
            Roof::Unknown => "no pitched roof on record",
        }
    }
}

/// What a colour may be used on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
    Door,
    Windows,
    Render,
    Brick,
    Slate,
    StoneSlate,
    ClayTile,
    ConcreteTile,
}

/// One colour of the palettes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colour {
    pub name: &'static str,
    pub rgb: [u8; 3],
    pub fits: &'static [Fit],
}

impl Fit {
    pub fn label(self) -> &'static str {
        match self {
            Fit::Door => "front doors",
            Fit::Windows => "window frames",
            Fit::Render => "rendered walls",
            Fit::Brick => "brick walls (tinted)",
            Fit::Slate => "slate roofs",
            Fit::StoneSlate => "stone slate roofs",
            Fit::ClayTile => "clay tile roofs",
            Fit::ConcreteTile => "concrete tile roofs",
        }
    }
}

const fn c(name: &'static str, rgb: [u8; 3], fits: &'static [Fit]) -> Colour {
    Colour { name, rgb, fits }
}

use Fit as F;

/// Every colour that can be chosen, by its place in this list. The list
/// only grows: saves and journals keep the place.
pub const COLOURS: &[Colour] = &[
    // Doors and window frames: heritage paint colours (generic names).
    c("black", [18, 18, 20], &[F::Door, F::Windows]),
    c("white", [236, 236, 230], &[F::Door, F::Windows, F::Render]),
    c("Oxford blue", [33, 46, 82], &[F::Door]),
    c("deep green", [22, 56, 38], &[F::Door, F::Windows]),
    c("pillar-box red", [178, 24, 20], &[F::Door]),
    c("burgundy", [102, 22, 32], &[F::Door]),
    c("cream", [236, 226, 194], &[F::Door, F::Windows, F::Render]),
    c("sage", [158, 170, 140], &[F::Door, F::Render]),
    c(
        "pale grey",
        [178, 181, 178],
        &[F::Door, F::Windows, F::Render],
    ),
    c("natural oak", [140, 97, 52], &[F::Door, F::Windows]),
    c("mustard", [200, 156, 60], &[F::Door]),
    c("duck-egg blue", [160, 190, 188], &[F::Door]),
    c("anthracite grey", [56, 60, 66], &[F::Windows]),
    // Render: limewash and masonry paint shades.
    c("Suffolk pink", [222, 168, 158], &[F::Render]),
    c("ochre", [214, 176, 108], &[F::Render]),
    // Brick (tinted).
    c("red brick", [158, 70, 52], &[F::Brick]),
    c("orange-red brick", [184, 92, 56], &[F::Brick]),
    c("brown brick", [116, 72, 52], &[F::Brick]),
    c("buff brick", [198, 170, 120], &[F::Brick]),
    c("blue-grey brick", [70, 70, 82], &[F::Brick]),
    // Roofs, by what they are made of.
    c("blue-grey slate", [76, 82, 92], &[F::Slate]),
    c("purple-grey slate", [84, 74, 88], &[F::Slate]),
    c("green slate", [84, 98, 88], &[F::Slate]),
    c("buff stone slate", [158, 140, 108], &[F::StoneSlate]),
    c("grey stone slate", [128, 124, 116], &[F::StoneSlate]),
    c("red clay tile", [158, 76, 52], &[F::ClayTile]),
    c("brindle clay tile", [122, 72, 52], &[F::ClayTile]),
    c("dark clay tile", [82, 52, 42], &[F::ClayTile]),
    c("grey concrete tile", [108, 108, 108], &[F::ConcreteTile]),
    c("brown concrete tile", [102, 76, 62], &[F::ConcreteTile]),
    c("red concrete tile", [140, 76, 62], &[F::ConcreteTile]),
];

/// Find a colour by name.
pub fn colour_named(name: &str) -> Option<u32> {
    COLOURS
        .iter()
        .position(|c| c.name.eq_ignore_ascii_case(name))
        .map(|i| i as u32)
}

/// Doors a building is usually built with.
const USUAL_DOORS: [&str; 6] = [
    "black",
    "white",
    "Oxford blue",
    "deep green",
    "pillar-box red",
    "natural oak",
];

/// A colour as shown: its name, its colour and, if it can be repainted,
/// its place in [`COLOURS`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Swatch {
    pub name: &'static str,
    pub rgb: [u8; 3],
    pub paint: Option<u32>,
}

fn swatch(i: u32) -> Swatch {
    let c = &COLOURS[i as usize];
    Swatch {
        name: c.name,
        rgb: c.rgb,
        paint: Some(i),
    }
}

fn natural(name: &'static str, rgb: [u8; 3]) -> Swatch {
    Swatch {
        name,
        rgb,
        paint: None,
    }
}

/// One change to a building's look.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub at: Tick,
    pub text: String,
    /// What it cost (pence, 2026), or 0.
    pub p: i64,
}
persist_struct!(Note { at, text, p });

/// A building someone has painted, protected or built mirrored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Look {
    pub building: BuildingId,
    /// Chosen colours (places in [`COLOURS`]); None: as built.
    pub door: Option<u32>,
    pub windows: Option<u32>,
    pub walls: Option<u32>,
    pub roof: Option<u32>,
    pub mirrored: bool,
    pub protected: bool,
    pub notes: Vec<Note>,
}
persist_struct!(Look {
    building,
    door,
    windows,
    walls,
    roof,
    mirrored,
    protected,
    notes
});

impl Look {
    pub fn chosen(&self, p: Part) -> Option<u32> {
        match p {
            Part::Door => self.door,
            Part::Windows => self.windows,
            Part::Walls => self.walls,
            Part::Roof => self.roof,
        }
    }

    fn set(&mut self, p: Part, v: Option<u32>) {
        match p {
            Part::Door => self.door = v,
            Part::Windows => self.windows = v,
            Part::Walls => self.walls = v,
            Part::Roof => self.roof = v,
        }
    }

    fn note(&mut self, n: Note) {
        self.notes.push(n);
        if self.notes.len() > KEEP_NOTES {
            self.notes.remove(0);
        }
    }
}

/// Every building's look that is not simply as built, in building order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Looks {
    pub list: Vec<Look>,
}
persist_struct!(Looks { list });

pub(crate) fn wanted(w: &World) -> bool {
    !w.looks.list.is_empty()
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.looks);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Looks, DecodeError> {
    let l: Looks = Dec::new(s).get()?;
    for w in l.list.windows(2) {
        if w[0].building >= w[1].building {
            return Err(DecodeError(format!(
                "looks are not in building order at {}",
                w[1].building
            )));
        }
    }
    for k in &l.list {
        for v in [k.door, k.windows, k.walls, k.roof].into_iter().flatten() {
            if v as usize >= COLOURS.len() {
                return Err(DecodeError(format!(
                    "{} has colour {v}, which this build does not know",
                    k.building
                )));
            }
        }
    }
    Ok(l)
}

/// What a building's walls and roof are, from its materials as its record
/// gives them.
pub fn made_of(materials: &str) -> (Walls, Roof) {
    let m = materials.to_ascii_lowercase();
    let walls = if m.contains("render") {
        Walls::Render
    } else if m.contains("brick") {
        Walls::Brick
    } else if ["limestone", "stone", "ashlar", "sandstone", "flint"]
        .iter()
        .any(|k| m.contains(k))
    {
        Walls::Stone
    } else if m.contains("timber") {
        Walls::Timber
    } else {
        Walls::Unknown
    };
    let roof = if m.contains("stone slate") {
        Roof::StoneSlate
    } else if m.contains("slate") {
        Roof::Slate
    } else if m.contains("clay tile") {
        Roof::ClayTile
    } else if m.contains("concrete tile") {
        Roof::ConcreteTile
    } else if m.contains("thatch") {
        Roof::Thatch
    } else {
        Roof::Unknown
    };
    (walls, roof)
}

fn wall_fit(w: Walls) -> Option<Fit> {
    match w {
        Walls::Brick => Some(Fit::Brick),
        Walls::Render => Some(Fit::Render),
        _ => None,
    }
}

fn roof_fit(r: Roof) -> Option<Fit> {
    match r {
        Roof::Slate => Some(Fit::Slate),
        Roof::StoneSlate => Some(Fit::StoneSlate),
        Roof::ClayTile => Some(Fit::ClayTile),
        Roof::ConcreteTile => Some(Fit::ConcreteTile),
        _ => None,
    }
}

/// The colours that suit a part made of this (places in [`COLOURS`]).
pub fn palette(fit: Fit) -> Vec<u32> {
    COLOURS
        .iter()
        .enumerate()
        .filter(|(_, c)| c.fits.contains(&fit))
        .map(|(i, _)| i as u32)
        .collect()
}

fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn pick(seed: u64, b: BuildingId, part: Part, n: usize) -> usize {
    (mix(seed
        ^ (b.0 as u64).wrapping_mul(0xA24B_AED4_963E_E407)
        ^ ((part as u64 + 1) * 0x9FB2_1C65))
        % n as u64) as usize
}

fn named(n: &str) -> u32 {
    colour_named(n).expect("a colour of the palettes")
}

/// A building's look as it stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    pub door: Option<Swatch>,
    pub windows: Option<Swatch>,
    pub walls: Swatch,
    pub roof: Option<Swatch>,
    pub made: (Walls, Roof),
    pub mirrored: bool,
    pub protected: bool,
}

impl Shown {
    pub fn part(&self, p: Part) -> Option<&Swatch> {
        match p {
            Part::Door => self.door.as_ref(),
            Part::Windows => self.windows.as_ref(),
            Part::Walls => Some(&self.walls),
            Part::Roof => self.roof.as_ref(),
        }
    }
}

/// A painting job, checked and priced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaintJob {
    pub building: BuildingId,
    pub part: Part,
    pub colour: u32,
    pub was: &'static str,
    pub what: String,
    pub p: i64,
    pub payer: Account,
    pub forced: bool,
}

/// The labels of a definition's handed doors and rooms, and their mirror.
const HANDED: [(&str, &str); 4] = [
    ("Left house", "Right house"),
    ("left front door", "right front door"),
    ("Left", "Right"),
    ("left", "right"),
];

fn swap_hand(s: &'static str) -> &'static str {
    for (a, b) in HANDED {
        if s == a {
            return b;
        }
        if s == b {
            return a;
        }
    }
    s
}

/// `def` mirrored: every door, stair and yard on the other side, "left"
/// and "right" swapped. Refused if its doors already match mirrored.
pub fn mirrored(def: &crate::content::BuildingDef) -> Result<crate::content::BuildingDef, String> {
    let spots = |flip: bool| {
        let mut v: Vec<(i64, i64, u32, u8)> = def
            .accesses
            .iter()
            .map(|a| (if flip { -a.x } else { a.x }, a.y, a.floor, a.kind as u8))
            .collect();
        v.sort();
        v
    };
    if spots(false) == spots(true) {
        return Err(format!(
            "{} is the same both ways round: nothing to mirror",
            def.name
        ));
    }
    let mut m = def.clone();
    for a in &mut m.accesses {
        a.x = -a.x;
        a.label = swap_hand(a.label);
    }
    for u in &mut m.units {
        u.label = swap_hand(u.label);
    }
    Ok(m)
}

impl World {
    fn look_index(&self, b: BuildingId) -> Result<usize, usize> {
        self.looks.list.binary_search_by_key(&b, |l| l.building)
    }

    /// The look of `b` someone has chosen, if any.
    pub fn look_record(&self, b: BuildingId) -> Option<&Look> {
        self.look_index(b).ok().map(|i| &self.looks.list[i])
    }

    fn look_mut(&mut self, b: BuildingId) -> &mut Look {
        let i = match self.look_index(b) {
            Ok(i) => i,
            Err(i) => {
                self.looks.list.insert(
                    i,
                    Look {
                        building: b,
                        door: None,
                        windows: None,
                        walls: None,
                        roof: None,
                        mirrored: false,
                        protected: false,
                        notes: Vec::new(),
                    },
                );
                i
            }
        };
        &mut self.looks.list[i]
    }

    /// Is `b` protected (GP-007)?
    pub fn protected(&self, b: BuildingId) -> bool {
        self.look_record(b).is_some_and(|l| l.protected)
    }

    /// Was `b` built mirrored (GP-006)?
    pub fn mirrored(&self, b: BuildingId) -> bool {
        self.look_record(b).is_some_and(|l| l.mirrored)
    }

    /// Anything the simulation does to a building on its own (upkeep,
    /// delegates, and anything that ever demolishes or upgrades) asks this
    /// first: a protected building is changed only by the player.
    pub fn automation_may_change(&self, b: BuildingId) -> Result<(), String> {
        if self.protected(b) {
            return Err(format!(
                "{} is protected: only you can change it",
                self.buildings[b.index()].name
            ));
        }
        Ok(())
    }

    /// What `b`'s walls and roof are made of.
    pub fn made_of(&self, b: BuildingId) -> (Walls, Roof) {
        let def = self
            .building_defs
            .get(b.index())
            .map(String::as_str)
            .unwrap_or("");
        made_of(self.style_of_def(def).1)
    }

    /// Does `b` have a front door (and windows) to paint: a door at
    /// ground level that is not a goods door?
    pub fn has_front_door(&self, b: BuildingId) -> bool {
        self.buildings[b.index()].accesses.iter().any(|a| {
            let a = self.access(*a);
            a.kind != AccessKind::Service
                && self.graph.node(a.node).pos.z == 0
                && (a.label.contains("door") || a.label.contains("front"))
        })
    }

    /// Where `b`'s ground doors that would be painted stand (each spot
    /// once, in order): the view draws a door at each.
    pub fn door_spots(&self, b: BuildingId) -> Vec<PosMm> {
        let mut spots: Vec<PosMm> = self.buildings[b.index()]
            .accesses
            .iter()
            .map(|a| self.access(*a))
            .filter(|a| {
                a.kind != AccessKind::Service
                    && self.graph.node(a.node).pos.z == 0
                    && (a.label.contains("door") || a.label.contains("front"))
            })
            .map(|a| self.graph.node(a.node).pos)
            .collect();
        spots.sort_by_key(|p| (p.x, p.y));
        spots.dedup_by_key(|p| (p.x, p.y));
        spots
    }

    /// Ground doors that would be painted.
    pub(crate) fn front_doors(&self, b: BuildingId) -> i64 {
        self.door_spots(b).len() as i64
    }

    /// The colour `b` was built with, for a part.
    fn as_built(&self, b: BuildingId, part: Part) -> Option<Swatch> {
        let (walls, roof) = self.made_of(b);
        let seed = self.seed;
        match part {
            Part::Door => self
                .has_front_door(b)
                .then(|| swatch(named(USUAL_DOORS[pick(seed, b, part, USUAL_DOORS.len())]))),
            Part::Windows => self.has_front_door(b).then(|| swatch(named("white"))),
            Part::Walls => Some(match walls {
                Walls::Brick => {
                    let usual = ["red brick", "orange-red brick", "brown brick"];
                    swatch(named(usual[pick(seed, b, part, usual.len())]))
                }
                Walls::Render => {
                    let usual = ["white", "cream"];
                    swatch(named(usual[pick(seed, b, part, usual.len())]))
                }
                Walls::Stone => {
                    let def = self.building_defs.get(b.index()).map(String::as_str);
                    let m = self.style_of_def(def.unwrap_or("")).1.to_ascii_lowercase();
                    if m.contains("bath stone") {
                        natural("Bath stone", [214, 196, 152])
                    } else if m.contains("limestone") {
                        natural("Cotswold limestone", [204, 178, 128])
                    } else {
                        natural("grey stone", [168, 163, 150])
                    }
                }
                Walls::Timber => natural("timber", [116, 86, 58]),
                Walls::Unknown => natural("as built", [204, 189, 158]),
            }),
            Part::Roof => match roof {
                Roof::Slate => Some(swatch(named("blue-grey slate"))),
                Roof::StoneSlate => Some(swatch(named("buff stone slate"))),
                Roof::ClayTile => Some(swatch(named("red clay tile"))),
                Roof::ConcreteTile => Some(swatch(named("grey concrete tile"))),
                Roof::Thatch => Some(natural("golden thatch", [186, 150, 86])),
                Roof::Unknown => None,
            },
        }
    }

    /// `b`'s look as it stands: what someone chose, or as built.
    pub fn look_of(&self, b: BuildingId) -> Shown {
        let rec = self.look_record(b);
        let part = |p: Part| match rec.and_then(|l| l.chosen(p)) {
            Some(i) => Some(swatch(i)),
            None => self.as_built(b, p),
        };
        Shown {
            door: part(Part::Door),
            windows: part(Part::Windows),
            walls: part(Part::Walls).expect("walls always have a colour"),
            roof: part(Part::Roof),
            made: self.made_of(b),
            mirrored: rec.is_some_and(|l| l.mirrored),
            protected: rec.is_some_and(|l| l.protected),
        }
    }

    /// The colours `b`'s part could be painted (places in [`COLOURS`]), or
    /// why it cannot be.
    pub fn paint_choices(&self, b: BuildingId, part: Part) -> Result<Vec<u32>, String> {
        let name = &self.buildings[b.index()].name;
        let (walls, roof) = self.made_of(b);
        let fit = match part {
            Part::Door | Part::Windows => {
                if !self.has_front_door(b) {
                    return Err(format!("{name} has no front door or windows to paint"));
                }
                if part == Part::Door {
                    Fit::Door
                } else {
                    Fit::Windows
                }
            }
            Part::Walls => wall_fit(walls).ok_or_else(|| match walls {
                Walls::Stone => {
                    format!("{name}'s walls are stone: stone keeps its own colour")
                }
                Walls::Timber => format!("{name} is timber: it keeps its own colour"),
                _ => format!("{name}'s walls are not on record as brick or render"),
            })?,
            Part::Roof => roof_fit(roof).ok_or_else(|| match roof {
                Roof::Thatch => format!("{name}'s roof is thatch: thatch has no shades to choose"),
                _ => format!("{name} has no pitched roof on record to change"),
            })?,
        };
        Ok(palette(fit))
    }

    /// Its walls' area (m²): all the way round, every storey, less doors
    /// and windows.
    pub(crate) fn wall_m2(&self, b: BuildingId) -> i64 {
        let def = self
            .building_defs
            .get(b.index())
            .and_then(|d| self.def_ref(d));
        let (w, d, storeys) = match def {
            Some(d) => (d.width_mm, d.depth_mm, crate::works::storeys(d) as i64),
            None => (8_000, 9_000, 2),
        };
        let round = 2 * (w + d);
        (round as i128
            * storeys as i128
            * crate::construction::STOREY_MM as i128
            * SOLID_WALL_PM as i128
            / 1_000
            / 1_000_000) as i64
    }

    /// Windows on `b`: nine to a 93 m² house, in proportion to its floor.
    pub(crate) fn windows_on(&self, b: BuildingId) -> i64 {
        let def = self
            .building_defs
            .get(b.index())
            .and_then(|d| self.def_ref(d));
        let floor = def.map_or(crate::condition::REF_FLOOR_M2 * 1_000_000, |d| {
            crate::condition::shape_of(d).floor
        });
        let ref_mm2 = crate::condition::REF_FLOOR_M2 * 1_000_000;
        ((WINDOWS_PER_HOUSE as i128 * floor as i128 + ref_mm2 as i128 / 2) / ref_mm2 as i128).max(2)
            as i64
    }

    /// A new roof for `b` (pence, 2026): the price its record uses.
    fn roof_p(&self, b: BuildingId) -> i64 {
        let def = self
            .building_defs
            .get(b.index())
            .and_then(|d| self.def_ref(d));
        let shape = match def {
            Some(d) => crate::condition::shape_of(d),
            None => return crate::condition::ROOF_P,
        };
        crate::condition::parts_of(&shape)
            .into_iter()
            .find(|(p, _)| *p == Fabric::Roof)
            .map_or(crate::condition::ROOF_P, |(_, p)| p)
    }

    /// Check and price painting `b`'s part in `colour`.
    pub fn paint_job(
        &self,
        b: BuildingId,
        part: Part,
        colour: u32,
        force: bool,
    ) -> Result<PaintJob, String> {
        let bld = self
            .buildings
            .get(b.index())
            .ok_or_else(|| format!("there is no building {b}"))?;
        let name = bld.name.clone();
        let choices = self.paint_choices(b, part)?;
        let Some(c) = COLOURS.get(colour as usize) else {
            return Err(format!("there is no colour {colour}"));
        };
        if !choices.contains(&colour) {
            let names: Vec<&str> = choices.iter().map(|i| COLOURS[*i as usize].name).collect();
            return Err(format!(
                "{} is not a colour for {name}'s {}: it can be {}",
                c.name,
                part.label(),
                names.join(", ")
            ));
        }
        let now = self.look_of(b);
        let was = now.part(part).map_or("none", |s| s.name);
        if now.part(part).and_then(|s| s.paint) == Some(colour) {
            return Err(format!("{name}'s {} is already {}", part.label(), c.name));
        }
        if now.protected && !force {
            return Err(format!(
                "{name} is protected: its look is kept as it is (override to repaint it anyway, or lift the protection)"
            ));
        }
        if self.project_on(b).is_some_and(|p| p.active()) {
            return Err(format!(
                "works are under way at {name}: paint it when they are finished"
            ));
        }
        let keeper = self.keeper_of(b);
        if self.works.mode == WorksMode::Management && keeper != Keeper::Parish {
            return Err(format!(
                "{} {} {name}: in Management only they could repaint it",
                self.keeper_label(keeper),
                match keeper {
                    Keeper::Business(_) => "keeps",
                    _ => "keep",
                }
            ));
        }
        let (p, what) = match part {
            Part::Door => {
                let n = self.front_doors(b).max(1);
                (
                    DOOR_P * n,
                    format!(
                        "{name}'s front door{} painted {}",
                        if n > 1 { "s" } else { "" },
                        c.name
                    ),
                )
            }
            Part::Windows => {
                let n = self.windows_on(b);
                (
                    WINDOW_P * n,
                    format!("{name}'s {n} window frames painted {}", c.name),
                )
            }
            Part::Walls => {
                let m2 = self.wall_m2(b);
                match now.made.0 {
                    Walls::Brick => (
                        BRICK_TINT_P_PER_M2 * m2,
                        format!("{name}'s brick tinted {} ({m2} m²)", c.name),
                    ),
                    _ => (
                        RENDER_P_PER_M2 * m2,
                        format!("{name}'s render painted {} ({m2} m²)", c.name),
                    ),
                }
            }
            Part::Roof => (self.roof_p(b), format!("{name} re-roofed in {}", c.name)),
        };
        Ok(PaintJob {
            building: b,
            part,
            colour,
            was,
            what,
            p,
            payer: self.council_of_building(b),
            forced: now.protected,
        })
    }

    /// `PaintBuilding`: paint a part of a building.
    pub(crate) fn cmd_paint_building(
        &mut self,
        b: BuildingId,
        part: Part,
        colour: u32,
        force: bool,
    ) -> Result<String, String> {
        let job = self.paint_job(b, part, colour, force)?;
        let at = self.tick;
        let mut text = format!("{} (was {})", job.what, job.was);
        if job.forced {
            text.push_str(", under your override of its protection");
        }
        let l = self.look_mut(b);
        l.set(part, Some(colour));
        l.note(Note {
            at,
            text: text.clone(),
            p: job.p,
        });
        if part == Part::Roof {
            self.condition_renew(
                b,
                Fabric::Roof,
                format!("a new roof in {}", COLOURS[colour as usize].name),
            );
        } else {
            self.condition_note(b, text.clone());
        }
        Ok(format!("{text}: {}", self.pounds_of_day(job.p)))
    }

    /// The works quote for painting (SYS-16).
    pub(crate) fn paint_quote(&self, c: &crate::world::Command) -> Option<Quote> {
        let crate::world::Command::PaintBuilding {
            building,
            part,
            colour,
            force,
        } = c
        else {
            return None;
        };
        let job = self.paint_job(*building, *part, *colour, *force).ok()?;
        Some(Quote {
            what: job.what,
            p: job.p,
            lights: None,
            crossings: vec![],
            payer: job.payer,
            grant: None,
        })
    }

    /// `ProtectBuilding`: lock a building against changes made without
    /// the player, or lift the lock.
    pub(crate) fn cmd_protect(&mut self, b: BuildingId, on: bool) -> Result<String, String> {
        let name = self
            .buildings
            .get(b.index())
            .ok_or_else(|| format!("there is no building {b}"))?
            .name
            .clone();
        if self.protected(b) == on {
            return Err(if on {
                format!("{name} is already protected")
            } else {
                format!("{name} is not protected")
            });
        }
        let at = self.tick;
        let text = if on {
            "protected by you: upkeep keeps its look like for like, and nothing changes it without you".to_string()
        } else {
            "protection lifted by you".to_string()
        };
        let l = self.look_mut(b);
        l.protected = on;
        l.note(Note {
            at,
            text: text.clone(),
            p: 0,
        });
        self.looks_tidy(b);
        self.condition_note(b, text);
        Ok(if on {
            format!("{name} is protected: its look is kept, and nothing is done to it without you")
        } else {
            format!("{name} is no longer protected")
        })
    }

    /// Mark a building just built from a mirrored definition.
    pub(crate) fn looks_built_mirrored(&mut self, b: BuildingId) {
        let at = self.tick;
        let l = self.look_mut(b);
        l.mirrored = true;
        l.note(Note {
            at,
            text: "built mirrored".into(),
            p: 0,
        });
        self.condition_note(b, "built mirrored: its doors on the other side".into());
    }

    /// A building rebuilt from another definition (Section 78): built
    /// mirrored or not, as its new definition says.
    pub(crate) fn looks_set_mirrored(&mut self, b: BuildingId, on: bool) {
        if self.mirrored(b) == on {
            return;
        }
        self.look_mut(b).mirrored = on;
        self.looks_tidy(b);
    }

    /// Clear any chosen colour `b` can no longer take (after a rebuild as
    /// something made of other stuff); the parts cleared.
    pub(crate) fn looks_unsuited_go(&mut self, b: BuildingId) -> Vec<&'static str> {
        let Some(l) = self.look_record(b).cloned() else {
            return vec![];
        };
        let mut gone = Vec::new();
        for p in PARTS {
            if let Some(c) = l.chosen(p) {
                if !self.paint_choices(b, p).is_ok_and(|ok| ok.contains(&c)) {
                    self.look_mut(b).set(p, None);
                    gone.push(p.label());
                }
            }
        }
        self.looks_tidy(b);
        gone
    }

    /// Keep the chunk small: an entry with nothing chosen, no flags and no
    /// history is dropped.
    fn looks_tidy(&mut self, b: BuildingId) {
        if let Ok(i) = self.look_index(b) {
            let l = &self.looks.list[i];
            let bare = l.door.is_none()
                && l.windows.is_none()
                && l.walls.is_none()
                && l.roof.is_none()
                && !l.mirrored
                && !l.protected
                && l.notes.is_empty();
            if bare {
                self.looks.list.remove(i);
            }
        }
    }

    /// Upkeep renewed a part of `b`: windows and doors, or a roof. An
    /// unprotected building gets them in the usual colours; a protected one
    /// like for like. The words to add to the history line.
    pub(crate) fn looks_after_renewal(&mut self, b: BuildingId, part: Fabric) -> String {
        let parts: &[Part] = match part {
            Fabric::Windows => &[Part::Door, Part::Windows],
            Fabric::Roof => &[Part::Roof],
            _ => return String::new(),
        };
        let Some(l) = self.look_record(b) else {
            return String::new();
        };
        if !parts.iter().any(|p| l.chosen(*p).is_some()) {
            return String::new();
        }
        if self.automation_may_change(b).is_err() {
            return ", like for like in its own colours (protected)".into();
        }
        let at = self.tick;
        let was: Vec<&str> = parts
            .iter()
            .filter_map(|p| l.chosen(*p).map(|i| COLOURS[i as usize].name))
            .collect();
        let text = format!(
            "{} renewed in the usual colours (it was {}; protect a building to keep its own)",
            if part == Fabric::Roof {
                "roof"
            } else {
                "windows and doors"
            },
            was.join(" and ")
        );
        let l = self.look_mut(b);
        for p in parts {
            l.set(*p, None);
        }
        l.note(Note { at, text, p: 0 });
        ", in the usual colours".into()
    }

    /// Lines for a building's panel.
    pub fn look_lines(&self, b: BuildingId) -> Vec<String> {
        let s = self.look_of(b);
        let mut v = Vec::new();
        let mut parts = Vec::new();
        for p in PARTS {
            if let Some(sw) = s.part(p) {
                parts.push(format!("{} {}", p.label(), sw.name));
            }
        }
        v.push(format!("Look: {}", parts.join("; ")));
        let mut flags = Vec::new();
        if s.protected {
            flags.push("Protected: kept as it is, changed only by you".to_string());
        }
        if s.mirrored {
            flags.push("Built mirrored".to_string());
        }
        v.extend(flags);
        if let Some(l) = self.look_record(b) {
            if let Some(n) = l.notes.last() {
                v.push(format!(
                    "Last change: {} ({}){}",
                    n.text,
                    self.date_label(ec_sim_core::time::day_of(n.at)),
                    if n.p > 0 {
                        format!(", {}", self.pounds_of_day(n.p))
                    } else {
                        String::new()
                    }
                ));
            }
        }
        v
    }

    /// Consistency of the looks (for the invariant checks).
    pub(crate) fn looks_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        for w in self.looks.list.windows(2) {
            if w[0].building >= w[1].building {
                v.push(format!("looks out of building order at {}", w[1].building));
            }
        }
        for l in &self.looks.list {
            if l.building.index() >= self.buildings.len() {
                v.push(format!("a look for {}, which does not stand", l.building));
                continue;
            }
            for p in PARTS {
                if let Some(c) = l.chosen(p) {
                    match self.paint_choices(l.building, p) {
                        Ok(ok) if ok.contains(&c) => {}
                        _ => v.push(format!(
                            "{}'s {} is {}, which does not suit it",
                            self.buildings[l.building.index()].name,
                            p.label(),
                            COLOURS.get(c as usize).map_or("?", |c| c.name)
                        )),
                    }
                }
            }
        }
        v
    }
}

#[cfg(test)]
#[path = "looks_tests.rs"]
mod tests;
