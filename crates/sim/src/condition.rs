//! Building history and condition (SYS-14 part 1; heritage).
//!
//! With building records on (`SetBuildingCondition`, journal tag
//! "condition"; off by default, so every world made before this section and
//! every frozen fixture is unchanged), every building has a record: when it
//! was built and by whom (or that it was standing when the records began),
//! its style and materials, the parts of its fabric and how worn each is,
//! who keeps it up, and its history. A new building in an old style says
//! when it was really built: the style is a look, not a claim to age.
//!
//! **Parts and their lives** follow the Decent Homes Standard's lifetimes
//! for building components (DCLG, *A Decent Home*, 2006, Annex A, table 1,
//! houses and bungalows; flats where it differs): walls 80 years, roof 50
//! (30 on flats), windows and doors 40 (30 on flats), boiler 15, wiring 30,
//! kitchen 30, bathroom 40. Each part of each building lasts between 85%
//! and 115% of that (fixed per building and part, from the world's seed),
//! so a street does not need every boiler in the same winter. Years are the
//! villagers' years (28 game days), the same years as the calendar and the
//! villagers' ages.
//!
//! **Upkeep.** Every night at 03:10 the parts past their lives are put in
//! hand, the key parts first (walls, roof, windows, boiler, wiring: the
//! Decent Homes Standard's key components), the longest waiting first. Who
//! pays: a business for its own premises (a shop and its flat, the pub, a
//! workshop, the farm); the parish for the homes it lets (it collects the
//! rent: the Landlord and Tenant Act 1985, section 11, puts structure,
//! exterior, heating, water and wiring on the landlord) and for the school,
//! surgery and bus stop it built; the diocese for the church; the owners in
//! the towns for anything else. The parish pays as public works do: from
//! its account in Management, by the explicit Creative subsidy in Creative,
//! and nothing while public works are off. A job nobody can pay for waits,
//! and the record says why.
//!
//! **Prices** (2026; trade guides for a three-bedroom house, put per
//! square metre of floor, or of roof for the roof, against the national
//! space standard's 93 m² for a two-storey three-bedroom house):
//! walls (repointing a whole semi) £5,000; roof £12,000 (Checkatrade);
//! windows and doors £7,500 (twelve uPVC windows, Checkatrade); boiler
//! £3,000 a home (Checkatrade); wiring £6,225 (Checkatrade); kitchen
//! £12,000 a home (Checkatrade's item averages, added up); bathroom £7,000
//! a home (Checkatrade).
//!
//! **What a job costs the village.** A villager year carries a real year's
//! wear but only four weeks of rents and wages (Kevin's 28-day year), so a
//! job is billed at a thirteenth of its real price ([`YEAR_SHARE`]): the
//! books keep the real balance between repairs and rents (English social
//! landlords spent £1,345 a home on capitalised major repairs in 2025, a
//! quarter of a £105 weekly rent). The record shows both.
//!
//! **Living with it.** A part that has gone a villager year past its life
//! without being replaced is failing: a failing roof, walls or windows
//! make a home damp; a failing boiler makes it cold whenever the usual
//! daily mean is below 15.5 °C (the base of UK heating degree days). Damp
//! and cold each take from the household's wellbeing. A home with a key
//! part past its life, or both kitchen and bathroom, is not decent (the
//! standard's criterion b).
//!
//! **Flooding** goes into the history, and the flood repairs (SYS-13 part
//! 3) leave a new kitchen and new wiring behind them, paid by the insurer.

use crate::content::BuildingDef;
use crate::model::*;
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{TICKS_PER_DAY, TICKS_PER_MINUTE};
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Tick};
use ec_sim_folk::life::{day_of_year, year_of, YEAR_DAYS};

/// A villager year in ticks.
pub const YEAR: i64 = (YEAR_DAYS * TICKS_PER_DAY) as i64;
/// The night survey, every day.
pub const SURVEY_AT: Tick = 3 * 60 * TICKS_PER_MINUTE + 10 * TICKS_PER_MINUTE;
/// A job is billed at its real price divided by this: real days per game
/// day, the same thirteen as the crops and the flood repairs (a villager
/// year of 28 days stands for 364 real ones).
pub const YEAR_SHARE: i64 = 13;
/// A part this long past its life is failing.
pub const FAIL_AFTER: i64 = YEAR;
/// History kept per building: the first entry and the latest ones.
pub const KEEP_HISTORY: usize = 24;
/// Buildings under this many years old are not normally listed (DCMS,
/// Principles of Selection for Listed Buildings, 2018).
pub const LISTING_AGE: i64 = 30;
/// Heating is needed when the usual daily mean is below this (tenths of a
/// degree C): the base temperature of UK heating degree days.
pub const HEATING_BASE_DC: i64 = 155;
/// Wellbeing taken by a damp home and by a cold one (thousandths).
pub const DAMP_SCORE: i64 = -150;
pub const COLD_SCORE: i64 = -150;

/// The national space standard's two-storey three-bedroom house (m²), the
/// size the trade prices are for; its roof covers half that.
pub const REF_FLOOR_M2: i64 = 93;
/// Prices (pence, 2026).
pub const WALLS_P: i64 = 500_000;
pub const ROOF_P: i64 = 1_200_000;
pub const WINDOWS_P: i64 = 750_000;
pub const BOILER_P: i64 = 300_000;
pub const WIRING_P: i64 = 622_500;
pub const KITCHEN_P: i64 = 1_200_000;
pub const BATHROOM_P: i64 = 700_000;

/// A part of a building's fabric.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    Walls,
    Roof,
    Windows,
    Boiler,
    Wiring,
    Kitchen,
    Bathroom,
}
persist_unit_enum!(Part { Walls = 0, Roof = 1, Windows = 2, Boiler = 3, Wiring = 4, Kitchen = 5, Bathroom = 6 });

impl Part {
    pub fn label(self) -> &'static str {
        match self {
            Part::Walls => "walls",
            Part::Roof => "roof",
            Part::Windows => "windows and doors",
            Part::Boiler => "boiler",
            Part::Wiring => "wiring",
            Part::Kitchen => "kitchen",
            Part::Bathroom => "bathroom",
        }
    }

    /// What replacing it is called.
    pub fn job(self) -> &'static str {
        match self {
            Part::Walls => "walls repointed and repaired",
            Part::Roof => "new roof",
            Part::Windows => "new windows and doors",
            Part::Boiler => "new boiler",
            Part::Wiring => "rewired",
            Part::Kitchen => "new kitchen",
            Part::Bathroom => "new bathroom",
        }
    }

    /// "boiler past its life", "windows and doors past their life".
    pub fn past_life(self) -> String {
        match self {
            Part::Windows => format!("{} past their life", self.label()),
            _ => format!("{} past its life", self.label()),
        }
    }

    /// A key component in the Decent Homes Standard.
    pub fn key(self) -> bool {
        !matches!(self, Part::Kitchen | Part::Bathroom)
    }

    /// Keeps the weather out: failing, the home is damp.
    pub fn keeps_dry(self) -> bool {
        matches!(self, Part::Walls | Part::Roof | Part::Windows)
    }

    /// Lifetime in years (Decent Homes Standard, Annex A, table 1).
    pub fn life_years(self, flats: bool) -> i64 {
        match self {
            Part::Walls => 80,
            Part::Roof => {
                if flats {
                    30
                } else {
                    50
                }
            }
            Part::Windows => {
                if flats {
                    30
                } else {
                    40
                }
            }
            Part::Boiler => 15,
            Part::Wiring => 30,
            Part::Kitchen => 30,
            Part::Bathroom => 40,
        }
    }
}

/// Who put a building up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Builder {
    /// It was standing when the records began.
    #[default]
    BeforeRecords,
    /// The parish, as public works.
    Parish,
    /// Others: a builder, a business, a family.
    Others,
    /// The diocese (the church).
    Diocese,
}
persist_unit_enum!(Builder { BeforeRecords = 0, Parish = 1, Others = 2, Diocese = 3 });

impl Builder {
    pub fn label(self) -> &'static str {
        match self {
            Builder::BeforeRecords => "before the records began",
            Builder::Parish => "the parish",
            Builder::Others => "private builders",
            Builder::Diocese => "the diocese",
        }
    }
}

/// One part of one building.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fabric {
    pub part: Part,
    /// When it was put in (ticks; before 0 for parts older than the
    /// records).
    pub installed: i64,
    /// How long it lasts (ticks).
    pub life: i64,
    /// Still the part the building had when it was built (or first
    /// surveyed).
    pub original: bool,
    /// Times replaced.
    pub replaced: u32,
    /// The full price of replacing it (pence, 2026).
    pub price_p: i64,
    /// Past its life and waiting for money since (None: not waiting).
    pub waiting: Option<Tick>,
}
persist_struct!(Fabric {
    part,
    installed,
    life,
    original,
    replaced,
    price_p,
    waiting
});

impl Fabric {
    pub fn age(&self, now: Tick) -> i64 {
        now as i64 - self.installed
    }
    /// Thousandths of its life used.
    pub fn wear(&self, now: Tick) -> i64 {
        self.age(now) * 1000 / self.life.max(1)
    }
    pub fn due(&self, now: Tick) -> bool {
        self.age(now) >= self.life
    }
    pub fn failing(&self, now: Tick) -> bool {
        self.age(now) >= self.life + FAIL_AFTER
    }
    /// When it reaches the end of its life (tick; may be before 0).
    pub fn due_at(&self) -> i64 {
        self.installed + self.life
    }
}

/// One line of a building's history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub at: Tick,
    pub text: String,
    /// The full price of the job (pence, 2026), or 0.
    pub job_p: i64,
    /// What was paid for it, and by whom.
    pub paid_p: i64,
    pub by: String,
}
persist_struct!(Entry {
    at,
    text,
    job_p,
    paid_p,
    by
});

/// A building's record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub building: BuildingId,
    /// When it was built (None: before the records began).
    pub built: Option<Tick>,
    pub builder: Builder,
    /// When the record began.
    pub began: Tick,
    pub parts: Vec<Fabric>,
    pub history: Vec<Entry>,
    /// Paid for its upkeep so far (pence, 2026).
    pub spent_p: i64,
}
persist_struct!(Record {
    building,
    built,
    builder,
    began,
    parts,
    history,
    spent_p
});

impl Record {
    /// Share of the fabric (by value) still as built or first surveyed,
    /// per mille.
    pub fn original_pm(&self) -> i64 {
        let all: i64 = self.parts.iter().map(|f| f.price_p).sum();
        let kept: i64 = self
            .parts
            .iter()
            .filter(|f| f.original)
            .map(|f| f.price_p)
            .sum();
        if all == 0 {
            1000
        } else {
            kept * 1000 / all
        }
    }

    pub fn part(&self, p: Part) -> Option<&Fabric> {
        self.parts.iter().find(|f| f.part == p)
    }

    /// Damp: a part that keeps the weather out is failing.
    pub fn damp(&self, now: Tick) -> bool {
        self.parts
            .iter()
            .any(|f| f.part.keeps_dry() && f.failing(now))
    }

    /// No working heating: the boiler is failing.
    pub fn no_heating(&self, now: Tick) -> bool {
        self.part(Part::Boiler).is_some_and(|f| f.failing(now))
    }

    /// Not decent on disrepair (criterion b): a key part past its life, or
    /// two other parts.
    pub fn not_decent(&self, now: Tick) -> bool {
        self.parts.iter().any(|f| f.part.key() && f.due(now))
            || self
                .parts
                .iter()
                .filter(|f| !f.part.key() && f.due(now))
                .count()
                >= 2
    }

    fn note(&mut self, e: Entry) {
        self.history.push(e);
        if self.history.len() > KEEP_HISTORY {
            // Keep the first line (built, or the first survey).
            self.history.remove(1);
        }
    }
}

/// Upkeep money for a period (pence, 2026).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpkeepBook {
    pub jobs: u32,
    /// Full price of the jobs done.
    pub job_p: i64,
    /// Paid by the parish from its account.
    pub parish_p: i64,
    /// Paid by the Creative subsidy.
    pub subsidy_p: i64,
    /// Paid by businesses.
    pub business_p: i64,
    /// Paid from outside the village (the diocese, owners in the towns,
    /// the insurer).
    pub outside_p: i64,
    /// Done at no charge (public works off, or no money kept).
    pub free_jobs: u32,
    /// Parts that came due and had to wait for money.
    pub waits: u32,
}
persist_struct!(UpkeepBook {
    jobs,
    job_p,
    parish_p,
    subsidy_p,
    business_p,
    outside_p,
    free_jobs,
    waits
});

impl UpkeepBook {
    pub fn paid_p(&self) -> i64 {
        self.parish_p + self.subsidy_p + self.business_p + self.outside_p
    }
}

/// Building records for the whole world.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Condition {
    pub on: bool,
    /// The parish pays for repairs to its buildings (a Management choice:
    /// off, its jobs wait).
    pub parish_repairs: bool,
    /// The day of the pending night survey.
    pub next: Option<u64>,
    /// By building, in building order.
    pub records: Vec<Record>,
    /// The villager year `year` covers.
    pub year_no: u64,
    pub year: UpkeepBook,
    pub total: UpkeepBook,
}
persist_struct!(Condition {
    on,
    parish_repairs,
    next,
    records,
    year_no,
    year,
    total
});

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.condition);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Condition, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.condition != Condition::default()
}

/// Who keeps a building up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keeper {
    Parish,
    Business(BusinessId),
    Diocese,
    /// Owners in the towns.
    Owners,
    /// Under tenure (Section 39), the households and landlords who own a
    /// building's homes.
    HomeOwners,
}

/// The usual daily mean below the heating base?
pub fn heating_day(day: u64) -> bool {
    let d = day_of_year(day) as usize;
    let mean = (crate::weather::DAY_MAX_DC[d] + crate::weather::DAY_MIN_DC[d]) / 2;
    mean < HEATING_BASE_DC
}

fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// A fixed draw for one part of one building (`n`: times replaced;
/// `salt`: what for).
fn draw(seed: u64, b: BuildingId, part: Part, n: u32, salt: u64) -> u64 {
    mix(seed ^ mix(((b.0 as u64) << 24) | ((part as u64) << 16) | n as u64) ^ salt)
}

/// How long this part lasts here (ticks): its standard life, 85% to 115%.
fn life_of(seed: u64, b: BuildingId, part: Part, n: u32, flats: bool) -> i64 {
    let pct = 850 + (draw(seed, b, part, n, 0x11fe) % 301) as i64;
    part.life_years(flats) * YEAR * pct / 1000
}

/// Size and make-up of a building, for its parts and their prices.
#[derive(Clone, Debug, Default)]
pub struct Shape {
    /// Roof over (mm²).
    pub footprint: i64,
    /// All floors (mm²).
    pub floor: i64,
    pub homes: i64,
    /// Floor that is not homes (mm²).
    pub other_floor: i64,
    /// Homes above the ground floor: lives of a flat.
    pub flats: bool,
    /// Sheds and barns round a yard: walls, roof and wiring only.
    pub yard: bool,
    /// Nothing to keep up (a bus shelter, the edge of the map).
    pub none: bool,
}

pub fn shape_of(def: &BuildingDef) -> Shape {
    let kinds: Vec<PlaceKind> = def.units.iter().map(|u| u.place).collect();
    let none = kinds.iter().all(|k| {
        matches!(
            k,
            PlaceKind::BusStop | PlaceKind::Gateway | PlaceKind::Region | PlaceKind::Field
        )
    });
    let yard = kinds
        .iter()
        .all(|k| matches!(k, PlaceKind::Depot | PlaceKind::Farm));
    let mut footprint = def.width_mm * def.depth_mm;
    // Sheds and barns cover about half a yard (a game figure).
    if yard {
        footprint /= 2;
    }
    let floor = footprint * crate::works::storeys(def) as i64;
    let homes = def
        .units
        .iter()
        .filter(|u| u.usage == UnitUse::Dwelling)
        .count() as i64;
    let mut other_floor = 0;
    for u in &def.units {
        if u.usage == UnitUse::Dwelling {
            continue;
        }
        let same = def.units.iter().filter(|v| v.floor == u.floor).count() as i64;
        other_floor += footprint / same.max(1);
    }
    let flats = def
        .units
        .iter()
        .any(|u| u.usage == UnitUse::Dwelling && u.floor > 0);
    Shape {
        footprint,
        floor,
        homes,
        other_floor,
        flats,
        yard,
        none,
    }
}

/// A building of unknown definition (made before the catalogue): the
/// standard house, with or without a home.
fn shape_unknown(homes: i64, other: bool) -> Shape {
    let floor = REF_FLOOR_M2 * 1_000_000;
    Shape {
        footprint: floor / 2,
        floor,
        homes,
        other_floor: if other { floor } else { 0 },
        flats: false,
        yard: false,
        none: homes == 0 && !other,
    }
}

fn scaled(price: i64, area_mm2: i64, ref_mm2: i64) -> i64 {
    (price as i128 * area_mm2 as i128 / ref_mm2.max(1) as i128) as i64
}

/// The parts a building has, and the full price of replacing each.
pub fn parts_of(s: &Shape) -> Vec<(Part, i64)> {
    if s.none {
        return vec![];
    }
    let refl = REF_FLOOR_M2 * 1_000_000;
    let walls = (Part::Walls, scaled(WALLS_P, s.floor, refl));
    let roof = (Part::Roof, scaled(ROOF_P, s.footprint, refl / 2));
    let wiring = (Part::Wiring, scaled(WIRING_P, s.floor, refl));
    if s.yard {
        return vec![walls, roof, wiring];
    }
    let mut v = vec![
        walls,
        roof,
        (Part::Windows, scaled(WINDOWS_P, s.floor, refl)),
        (
            Part::Boiler,
            BOILER_P * s.homes + scaled(BOILER_P, s.other_floor, refl),
        ),
        wiring,
    ];
    if s.homes > 0 {
        v.push((Part::Kitchen, KITCHEN_P * s.homes));
        v.push((Part::Bathroom, BATHROOM_P * s.homes));
    }
    v
}

/// Style and materials of a definition (placeholder wording until the
/// art; a look, not a claim to age).
pub fn style_of(def_id: &str) -> (&'static str, &'static str) {
    match def_id {
        "ec.cottage" => ("a Cotswold cottage", "limestone walls, stone slate roof"),
        "ec.terrace_pair" => ("a pair of terraced houses", "brick walls, Welsh slate roof"),
        "ec.shop_with_flat" => (
            "a village shop with a flat over",
            "limestone walls, stone slate roof",
        ),
        "ec.pub" => ("a village inn", "limestone walls, stone slate roof"),
        "ec.workshop" => (
            "a workshop like a farm building",
            "limestone walls, clay tile roof",
        ),
        "ec.school" => (
            "a village school in the board-school manner",
            "brick with stone dressings, slate roof",
        ),
        "ec.flats_block" => ("a low block of flats", "brick walls, concrete tile roof"),
        "ec.shop_with_flats" => (
            "a shop with flats over, in the Victorian manner",
            "brick walls, slate roof",
        ),
        "ec.yard" => ("a carrier's yard with sheds", "timber and sheet roofs"),
        "ec.farmyard" => (
            "a farmyard with stone barns",
            "limestone, stone slate and sheet roofs",
        ),
        "ec.surgery" => ("a single-storey surgery", "brick walls, concrete tile roof"),
        "ec.church" => (
            "a parish church in the Gothic manner",
            "limestone, lead and stone slate roofs",
        ),
        "ec.bus_stop" => ("a bus shelter", "timber"),
        "ec.terrace_house" => ("a terraced house", "brick walls, Welsh slate roof"),
        "ec.georgian_house" => (
            "a Georgian town house over a basement",
            "Bath stone ashlar, slate roof behind a parapet",
        ),
        "ec.semi_house" => ("a semi-detached house", "brick and render, clay tile roof"),
        "ec.detached_house" => ("a detached house", "brick walls, clay tile roof"),
        _ => ("a building of its time", "as found"),
    }
}

/// Is there a home anywhere in the building, and anything else?
fn uses(w: &World, b: BuildingId) -> (i64, bool) {
    let homes = w.buildings[b.index()]
        .units
        .iter()
        .filter(|u| w.units[u.index()].usage == UnitUse::Dwelling)
        .count() as i64;
    let other = w.places.iter().any(|p| {
        p.building == b
            && !matches!(
                p.kind,
                PlaceKind::Home
                    | PlaceKind::BusStop
                    | PlaceKind::Gateway
                    | PlaceKind::Region
                    | PlaceKind::Field
            )
    });
    (homes, other)
}

impl World {
    pub fn condition_record(&self, b: BuildingId) -> Option<&Record> {
        let i = self
            .condition
            .records
            .binary_search_by_key(&b, |r| r.building)
            .ok()?;
        Some(&self.condition.records[i])
    }

    pub(crate) fn record_index(&self, b: BuildingId) -> Option<usize> {
        self.condition
            .records
            .binary_search_by_key(&b, |r| r.building)
            .ok()
    }

    fn shape(&self, b: BuildingId) -> Shape {
        match self
            .building_defs
            .get(b.index())
            .and_then(|d| self.def_ref(d))
        {
            Some(def) => shape_of(def),
            None => {
                let (homes, other) = uses(self, b);
                shape_unknown(homes, other)
            }
        }
    }

    /// `SetBuildingCondition`.
    pub(crate) fn cmd_set_condition(
        &mut self,
        on: bool,
        parish_repairs: bool,
    ) -> Result<String, String> {
        if self.condition.on == on && self.condition.parish_repairs == parish_repairs {
            return Ok(if on {
                "Building records are already kept".into()
            } else {
                "Building records are already off".into()
            });
        }
        let was = self.condition.on;
        self.condition.on = on;
        self.condition.parish_repairs = parish_repairs;
        if !on {
            return Ok("Buildings are no longer surveyed or kept up".into());
        }
        let mut msg = String::new();
        if !was {
            // Anything standing without a record is surveyed as found.
            let t = self.tick;
            let mut found = 0;
            for i in 0..self.buildings.len() {
                let b = BuildingId(i as u32);
                if self.record_index(b).is_none() && !self.edge_of_map(b) && !self.demolished(b) {
                    self.new_record(b, None, t);
                    found += 1;
                }
            }
            if self.condition.next.is_none() {
                let day = ec_sim_core::time::day_of(t);
                let first = if t < day_start(day) + SURVEY_AT {
                    day
                } else {
                    day + 1
                };
                self.condition.next = Some(first);
                self.schedule(day_start(first) + SURVEY_AT, Event::Upkeep { day: first });
            }
            msg = if found > 0 {
                format!("Building records kept: {found} buildings surveyed as found")
            } else {
                "Building records kept".into()
            };
        }
        if !parish_repairs {
            if msg.is_empty() {
                msg = "The parish has stopped paying for repairs".into();
            } else {
                msg.push_str("; the parish pays for no repairs");
            }
        } else if was {
            msg = "The parish pays for repairs to its buildings again".into();
        }
        Ok(msg)
    }

    /// Start a building's record: new (`built` now) or surveyed as found.
    pub(crate) fn new_record(&mut self, b: BuildingId, built: Option<Tick>, t: Tick) {
        if self.record_index(b).is_some() || self.edge_of_map(b) {
            return;
        }
        let def_id = self
            .building_defs
            .get(b.index())
            .cloned()
            .unwrap_or_default();
        let def = self.find_def(&def_id);
        let shape = self.shape(b);
        let seed = self.seed;
        let mut parts = Vec::new();
        for (part, price_p) in parts_of(&shape) {
            let life = life_of(seed, b, part, 0, shape.flats);
            // New: put in today. As found: anywhere in its life, as likely
            // early as late.
            let age = match built {
                Some(_) => 0,
                None => (draw(seed, b, part, 0, 0xa9e) % life.max(1) as u64) as i64,
            };
            parts.push(Fabric {
                part,
                installed: t as i64 - age,
                life,
                original: true,
                replaced: 0,
                price_p,
                waiting: None,
            });
        }
        let builder = match (built, def.as_ref()) {
            (None, _) => Builder::BeforeRecords,
            (Some(_), Some(d)) if d.id == "ec.church" => Builder::Diocese,
            (Some(_), Some(d)) if crate::works::building_price(d).is_some() => Builder::Parish,
            (Some(_), _) => Builder::Others,
        };
        let text = match built {
            Some(_) => format!("built by {}", builder.label()),
            None => "standing when the records began: surveyed as found".to_string(),
        };
        let rec = Record {
            building: b,
            built,
            builder,
            began: t,
            parts,
            history: vec![Entry {
                at: t,
                text,
                job_p: 0,
                paid_p: 0,
                by: String::new(),
            }],
            spent_p: 0,
        };
        // Records stay in building order.
        let at = self.condition.records.partition_point(|r| r.building < b);
        self.condition.records.insert(at, rec);
    }

    /// The gateway and the towns: not buildings anyone keeps.
    fn edge_of_map(&self, b: BuildingId) -> bool {
        let mut places = self.places.iter().filter(|p| p.building == b).peekable();
        places.peek().is_some()
            && places.all(|p| matches!(p.kind, PlaceKind::Gateway | PlaceKind::Region))
    }

    /// A building has just been put up.
    pub(crate) fn condition_built(&mut self, b: BuildingId) {
        if self.condition.on {
            let t = self.tick;
            self.new_record(b, Some(t), t);
        }
    }

    /// Add a line to a building's history.
    pub(crate) fn condition_note(&mut self, b: BuildingId, text: String) {
        if !self.condition.on {
            return;
        }
        let at = self.tick;
        if let Some(i) = self.record_index(b) {
            self.condition.records[i].note(Entry {
                at,
                text,
                job_p: 0,
                paid_p: 0,
                by: String::new(),
            });
        }
    }

    /// A part renewed by the player's own works (a new roof in another
    /// shade, Section 74): it starts a new life, and the history says so.
    pub(crate) fn condition_renew(&mut self, b: BuildingId, part: Part, text: String) {
        if !self.condition.on {
            return;
        }
        let Some(i) = self.record_index(b) else {
            return;
        };
        let t = self.tick;
        let seed = self.seed;
        let flats = self.shape(b).flats;
        let mut job = 0;
        for f in self.condition.records[i].parts.iter_mut() {
            if f.part == part {
                f.replaced += 1;
                f.installed = t as i64;
                f.life = life_of(seed, b, f.part, f.replaced, flats);
                f.original = false;
                f.waiting = None;
                job = f.price_p;
            }
        }
        self.condition.records[i].note(Entry {
            at: t,
            text,
            job_p: job,
            paid_p: 0,
            by: String::new(),
        });
    }

    /// Flood repairs are finished: the insurer's builders leave a new
    /// kitchen (where a home flooded) and new wiring.
    pub(crate) fn condition_flood_repaired(&mut self, b: BuildingId, home: bool) {
        if !self.condition.on {
            return;
        }
        let Some(i) = self.record_index(b) else {
            return;
        };
        let t = self.tick;
        let seed = self.seed;
        let flats = self.shape(b).flats;
        let mut job = 0;
        let mut kitchen = false;
        for f in self.condition.records[i].parts.iter_mut() {
            let renew = f.part == Part::Wiring || (home && f.part == Part::Kitchen);
            if renew {
                f.replaced += 1;
                f.installed = t as i64;
                f.life = life_of(seed, b, f.part, f.replaced, flats);
                f.original = false;
                f.waiting = None;
                job += f.price_p;
                kitchen |= f.part == Part::Kitchen;
            }
        }
        if job == 0 {
            return;
        }
        self.condition.records[i].note(Entry {
            at: t,
            text: format!(
                "flood repairs finished: new {}",
                if kitchen {
                    "kitchen and wiring"
                } else {
                    "wiring"
                }
            ),
            job_p: job,
            paid_p: 0,
            by: "the insurer".into(),
        });
    }

    /// Who keeps building `b` up.
    pub fn keeper_of(&self, b: BuildingId) -> Keeper {
        let def = self.building_defs.get(b.index()).map(String::as_str);
        if def == Some("ec.church") {
            return Keeper::Diocese;
        }
        for p in self.places.iter().filter(|p| p.building == b) {
            if let Some(biz) = self.business_at(p.id) {
                return Keeper::Business(biz);
            }
        }
        let public = def
            .and_then(|d| self.def_ref(d))
            .is_some_and(|d| crate::works::building_price(d).is_some());
        let (homes, _) = uses(self, b);
        // Under tenure (Section 39) homes the council does not own are kept
        // by their owners: households or landlords.
        let council = !self.tenure.on
            || self
                .places
                .iter()
                .any(|p| p.building == b && self.is_council_home(p.id));
        if public || (homes > 0 && council) {
            Keeper::Parish
        } else if homes > 0 {
            Keeper::HomeOwners
        } else {
            Keeper::Owners
        }
    }

    pub fn keeper_label(&self, k: Keeper) -> String {
        match k {
            Keeper::Parish => "the parish".into(),
            Keeper::Business(b) => self.business(b).name.clone(),
            Keeper::Diocese => "the diocese".into(),
            Keeper::Owners => "its owners in the towns".into(),
            Keeper::HomeOwners => "the owners of its homes".into(),
        }
    }

    /// The night survey: parts past their lives are put in hand.
    pub(crate) fn on_upkeep(&mut self, day: u64) {
        if self.condition.next != Some(day) {
            return;
        }
        if !self.condition.on {
            self.condition.next = None;
            return;
        }
        self.condition.next = Some(day + 1);
        self.schedule(
            day_start(day + 1) + SURVEY_AT,
            Event::Upkeep { day: day + 1 },
        );
        let y = year_of(day);
        if self.condition.year_no != y {
            self.condition.year_no = y;
            self.condition.year = UpkeepBook::default();
        }
        let now = self.tick;
        // Everything due, key parts first, then the longest waiting.
        let mut due: Vec<(bool, Tick, usize, usize)> = Vec::new();
        for (i, r) in self.condition.records.iter().enumerate() {
            // A demolished building has no fabric left to keep (Section 76).
            if self.demolished(r.building) {
                continue;
            }
            for (j, f) in r.parts.iter().enumerate() {
                if f.due(now) {
                    due.push((!f.part.key(), f.waiting.unwrap_or(now), i, j));
                }
            }
        }
        due.sort();
        for (_, _, i, j) in due {
            self.upkeep_job(i, j);
        }
    }

    fn upkeep_job(&mut self, i: usize, j: usize) {
        let now = self.tick;
        let b = self.condition.records[i].building;
        let f = self.condition.records[i].parts[j].clone();
        let bill = (f.price_p + YEAR_SHARE / 2) / YEAR_SHARE;
        let keeper = self.keeper_of(b);
        let name = self.buildings[b.index()].name.clone();
        let what = format!("{} at {name}", f.part.job());
        let paid = self.upkeep_pay(keeper, b, bill, &what);
        let Some((paid_p, by)) = paid else {
            if f.waiting.is_none() {
                let why = self.upkeep_wait_reason(keeper, b, bill);
                self.condition.records[i].parts[j].waiting = Some(now);
                self.condition.year.waits += 1;
                self.condition.total.waits += 1;
                self.condition.records[i].note(Entry {
                    at: now,
                    text: format!("{}: {why}", f.part.past_life()),
                    job_p: f.price_p,
                    paid_p: 0,
                    by: String::new(),
                });
                self.log(format!("{name}: {}, {why}", f.part.past_life()));
            }
            return;
        };
        let seed = self.seed;
        let flats = self.shape(b).flats;
        let waited = f.waiting.map(|w| now - w);
        {
            let r = &mut self.condition.records[i];
            let x = &mut r.parts[j];
            x.replaced += 1;
            x.installed = now as i64;
            x.life = life_of(seed, b, f.part, x.replaced, flats);
            x.original = false;
            x.waiting = None;
            r.spent_p += paid_p;
        }
        let mut text = f.part.job().to_string();
        // New windows and doors, or a new roof: in the usual colours, or
        // like for like on a protected building (Section 74).
        text.push_str(&self.looks_after_renewal(b, f.part));
        if let Some(w) = waited.filter(|w| *w > 0) {
            let years = (w as i64 + YEAR / 2) / YEAR;
            text.push_str(&match years {
                0 => {
                    let days = (w + TICKS_PER_DAY / 2) / TICKS_PER_DAY;
                    format!(
                        " after waiting {days} day{}",
                        if days == 1 { "" } else { "s" }
                    )
                }
                1 => " after waiting a year".to_string(),
                n => format!(" after waiting {n} years"),
            });
        }
        self.condition.records[i].note(Entry {
            at: now,
            text,
            job_p: f.price_p,
            paid_p,
            by: by.clone(),
        });
        for book in [&mut self.condition.year, &mut self.condition.total] {
            book.jobs += 1;
            book.job_p += f.price_p;
            if paid_p == 0 {
                book.free_jobs += 1;
            }
            match keeper {
                Keeper::Parish if by.contains("subsidy") => book.subsidy_p += paid_p,
                Keeper::Parish => book.parish_p += paid_p,
                Keeper::Business(_) => book.business_p += paid_p,
                Keeper::Diocese | Keeper::Owners | Keeper::HomeOwners => book.outside_p += paid_p,
            }
        }
    }

    /// Pay for a job: what was paid and by whom, or None if it must wait.
    fn upkeep_pay(
        &mut self,
        k: Keeper,
        b: BuildingId,
        bill: i64,
        what: &str,
    ) -> Option<(i64, String)> {
        use crate::works::WorksMode;
        let reason = format!("upkeep: {what}");
        match k {
            Keeper::Parish => {
                if !self.condition.parish_repairs {
                    return None;
                }
                // The council of the building's village.
                let council = self.council_of_building(b);
                match self.works.mode {
                    WorksMode::Off => Some((0, "no charge: public works are off".into())),
                    _ if !self.finance.enabled => Some((0, "no charge: the books are off".into())),
                    WorksMode::Creative => {
                        self.move_money(
                            Account::External,
                            council,
                            bill,
                            &format!("Creative subsidy for {reason}"),
                            None,
                        );
                        let paid = self.move_money(council, Account::External, bill, &reason, None);
                        Some((paid, "the Creative subsidy".into()))
                    }
                    WorksMode::Management => {
                        if self.balance(council) < bill {
                            return None;
                        }
                        let paid = self.move_money(council, Account::External, bill, &reason, None);
                        Some((paid, self.council_label(council)))
                    }
                }
            }
            Keeper::Business(b) => {
                if !self.finance.enabled {
                    return Some((0, "no charge: the books are off".into()));
                }
                let acct = self.business_account(b);
                // The owner puts in what the business is short, as for a
                // restock, if their household can spare all of it
                // (Section 37: the flat above a shop went without new
                // wiring for want of £61 while its owner had savings).
                let short = bill - self.balance(acct);
                if short > 0 && self.owner_spare(b) >= short {
                    self.owner_puts_in(b, short);
                }
                if self.balance(acct) < bill {
                    return None;
                }
                let paid = self.move_money(acct, Account::External, bill, &reason, None);
                Some((paid, self.business(b).name.clone()))
            }
            Keeper::Diocese => Some((bill, "the diocese".into())),
            Keeper::Owners => Some((bill, "its owners in the towns".into())),
            Keeper::HomeOwners => Some((bill, "the owners of its homes".into())),
        }
    }

    fn upkeep_wait_reason(&self, k: Keeper, b: BuildingId, bill: i64) -> String {
        let council = self.council_of_building(b);
        match k {
            Keeper::Parish if !self.condition.parish_repairs => {
                format!(
                    "waiting: {} is paying for no repairs",
                    self.council_label(council)
                )
            }
            Keeper::Parish => format!(
                "waiting for money ({} has {}, the job is {})",
                self.council_label(council),
                self.money_of_day(self.balance(council)),
                self.money_of_day(bill)
            ),
            Keeper::Business(b) => format!(
                "waiting for money ({} has {}, the job is {})",
                self.business(b).name,
                self.money_of_day(self.balance(self.business_account(b))),
                self.money_of_day(bill)
            ),
            _ => "waiting".into(),
        }
    }

    /// Damp and cold at a home today.
    pub fn home_trouble(&self, home: PlaceId) -> (bool, bool) {
        if !self.condition.on {
            return (false, false);
        }
        let Some(r) = self.condition_record(self.place(home).building) else {
            return (false, false);
        };
        let now = self.tick;
        let day = ec_sim_core::time::day_of(now);
        (r.damp(now), r.no_heating(now) && heating_day(day))
    }

    /// Wellbeing taken by the state of a household's home today.
    pub(crate) fn housing_score(&self, home: PlaceId) -> i64 {
        let (damp, cold) = self.home_trouble(home);
        (if damp { DAMP_SCORE } else { 0 }) + (if cold { COLD_SCORE } else { 0 })
    }

    /// Homes on record, not decent, damp, cold (today).
    pub fn home_counts(&self) -> (u32, u32, u32, u32) {
        let now = self.tick;
        let day = ec_sim_core::time::day_of(now);
        let (mut all, mut bad, mut damp, mut cold) = (0, 0, 0, 0);
        for p in self.places.iter().filter(|p| p.kind == PlaceKind::Home) {
            let Some(r) = self.condition_record(p.building) else {
                continue;
            };
            all += 1;
            if r.not_decent(now) {
                bad += 1;
            }
            if r.damp(now) {
                damp += 1;
            }
            if r.no_heating(now) && heating_day(day) {
                cold += 1;
            }
        }
        (all, bad, damp, cold)
    }

    /// Years (villager years) between two ticks, rounded down.
    fn years(t: i64) -> i64 {
        t.div_euclid(YEAR)
    }

    /// The calendar year (or villager year) of a tick that may be before
    /// the start of the world.
    fn year_at(&self, t: i64) -> String {
        let y = Self::years(t) + 1;
        if self.calendar.on {
            format!("{}", self.calendar.start_year as i64 + y - 1)
        } else if y >= 1 {
            format!("year {y}")
        } else {
            format!("{} years before year 1", 1 - y)
        }
    }

    /// A building's record, for its panel.
    pub fn record_lines(&self, b: BuildingId) -> Vec<String> {
        let Some(r) = self.condition_record(b) else {
            return vec![];
        };
        let now = self.tick;
        let def_id = self
            .building_defs
            .get(b.index())
            .cloned()
            .unwrap_or_default();
        let (style, materials) = self.style_of_def(&def_id);
        let mut v = Vec::new();
        match r.built {
            Some(t) => v.push(format!(
                "Built {} by {}: {style} ({materials})",
                self.date_label(ec_sim_core::time::day_of(t)),
                r.builder.label()
            )),
            None => v.push(format!(
                "Standing before the records began: {style} ({materials})"
            )),
        }
        // Condition: the worst part.
        let failing: Vec<&str> = r
            .parts
            .iter()
            .filter(|f| f.failing(now))
            .map(|f| f.part.label())
            .collect();
        let due: Vec<&str> = r
            .parts
            .iter()
            .filter(|f| f.due(now) && !f.failing(now))
            .map(|f| f.part.label())
            .collect();
        let state = if !failing.is_empty() {
            let mut s = format!("failing ({})", failing.join(", "));
            if r.damp(now) {
                s.push_str("; damp");
            }
            if r.no_heating(now) {
                s.push_str("; no heating");
            }
            s
        } else if !due.is_empty() {
            format!("poor ({} past its life)", due.join(", "))
        } else if r.parts.iter().any(|f| f.wear(now) >= 750) {
            "fair".to_string()
        } else {
            "good".to_string()
        };
        let next = r
            .parts
            .iter()
            .filter(|f| !f.due(now))
            .min_by_key(|f| (f.due_at(), f.part));
        let mut line = format!("Condition: {state}");
        if let Some(f) = next {
            line.push_str(&format!(
                ". Next due: {} in {}",
                f.part.label(),
                self.year_at(f.due_at())
            ));
        }
        if !r.parts.is_empty() {
            line.push_str(&format!(
                ". {}% of its fabric (by value) as {}",
                r.original_pm() / 10,
                if r.built.is_some() {
                    "built"
                } else {
                    "first surveyed"
                }
            ));
        }
        v.push(line);
        if r.parts.is_empty() {
            v.push("Nothing to keep up but the paint".into());
        } else {
            v.push(format!(
                "Kept up by {}; {} spent so far",
                self.keeper_label(self.keeper_of(b)),
                self.pounds_of_day(r.spent_p)
            ));
            let parts: Vec<String> = r
                .parts
                .iter()
                .map(|f| {
                    format!(
                        "{} {}/{}",
                        f.part.label(),
                        Self::years(f.age(now)).max(0),
                        Self::years(f.life + YEAR / 2)
                    )
                })
                .collect();
            v.push(format!(
                "Parts (years old / expected life): {}",
                parts.join(", ")
            ));
        }
        v.push(match r.built {
            Some(t) if Self::years(now as i64 - t as i64) < LISTING_AGE => {
                "Not listed: under 30 years old, so not normally considered".into()
            }
            Some(_) => "Not listed: old enough to be put forward for listing".into(),
            None => "Not listed (its age is not on record)".into(),
        });
        v.push("History:".into());
        for e in &r.history {
            let mut l = format!(
                "  {}: {}",
                self.date_label(ec_sim_core::time::day_of(e.at)),
                e.text
            );
            if e.job_p > 0 && !e.by.is_empty() {
                if e.paid_p > 0 {
                    l.push_str(&format!(
                        " (a {} job; {} from {})",
                        self.money_at(e.job_p, e.at),
                        self.money_at(e.paid_p, e.at),
                        e.by
                    ));
                } else {
                    l.push_str(&format!(
                        " (a {} job; {})",
                        self.money_at(e.job_p, e.at),
                        e.by
                    ));
                }
            }
            v.push(l);
        }
        v
    }

    /// The village's buildings, for the village panel.
    pub fn condition_lines(&self) -> Vec<String> {
        if !self.condition.on && self.condition.records.is_empty() {
            return vec![];
        }
        let (homes, bad, damp, cold) = self.home_counts();
        let waiting = self
            .condition
            .records
            .iter()
            .flat_map(|r| r.parts.iter())
            .filter(|f| f.waiting.is_some())
            .count();
        let mut v = vec![format!(
            "Buildings: {} on record; {homes} homes, {bad} not decent, {damp} damp, {cold} cold; {waiting} jobs waiting for money",
            self.condition
                .records
                .iter()
                .filter(|r| !self.demolished(r.building))
                .count()
        )];
        let y = &self.condition.year;
        v.push(format!(
            "Upkeep this year: {} jobs, {} paid (parish {}, Creative subsidy {}, businesses {}, from outside {})",
            y.jobs,
            self.money_of_day(y.paid_p()),
            self.money_of_day(y.parish_p),
            self.money_of_day(y.subsidy_p),
            self.money_of_day(y.business_p),
            self.money_of_day(y.outside_p)
        ));
        if !self.condition.parish_repairs && self.condition.on {
            v.push("The parish is paying for no repairs".into());
        }
        v
    }
}

fn day_start(day: u64) -> Tick {
    (day - 1) * TICKS_PER_DAY
}
