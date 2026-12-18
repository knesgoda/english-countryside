//! Calendar years, eras and money of the day (heritage part 2; SYS-15
//! schema; G1 decision 1: "Prices stay in 2026 pounds until eras exist,
//! then scale by era").
//!
//! A world can be given a calendar: the villager year it starts in becomes a
//! year of the common era (a new game village starts in 2026), so dates read
//! "Spring 2026" and graves "died 2029". Each year falls in one of the PRD's
//! illustrative eras (Norman to contemporary). Every definition the player
//! can build or switch on carries era metadata: the first year it existed in
//! England, and whether a village cannot do without it (the institutions it
//! runs on). That fixes the earliest year a village can start in historical
//! mode; relaxed (creative) mode lets the player pick an earlier year and
//! says plainly that it is a creative choice.
//!
//! Money: the books are kept in 2026 pence, as before, so no outcome
//! changes. Everything a person reads is in the money of the year on the
//! calendar, by the ONS consumer prices index (CPI, series D7BT): the bus
//! fare of £3.00 reads £1.42 in 1995. After 2026 prices stay in 2026 pounds
//! (no forecast).

use crate::content;
use crate::world::{Command, World};
use ec_sim_core::time::TICKS_PER_DAY;
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Tick};
use ec_sim_folk::life::{season_label, year_of, SEASONS, SEASON_DAYS, YEAR_DAYS};
use ec_sim_geography::graph::EdgeKind;
use ec_sim_geography::junction::{CrossingKind, Sign};

/// One of the PRD's illustrative eras (SYS-15). An era runs from `from`
/// until the next one starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Era {
    pub name: &'static str,
    pub from: u32,
    /// Where the boundary comes from.
    pub source: &'static str,
}

const FISH: &str = "Historic England periods list (FISH chronology)";

/// The eras in order. Historic England's periods where it has one; the
/// Norman and later medieval split, the Edwardian end and the end of the
/// post-war years follow the usual reigns and the post-war consensus, as
/// the PRD asks (illustrative; historians to validate).
pub const ERAS: [Era; 12] = [
    Era {
        name: "Norman",
        from: 1066,
        source: "the Norman kings, William I to Stephen (1066 to 1154)",
    },
    Era {
        name: "later medieval",
        from: 1154,
        source: "Henry II to Bosworth (1154 to 1485)",
    },
    Era {
        name: "Tudor",
        from: 1485,
        source: FISH,
    },
    Era {
        name: "Stuart",
        from: 1603,
        source: FISH,
    },
    Era {
        name: "Georgian",
        from: 1714,
        source: "Historic England periods list: Hanoverian, 1714 to 1837",
    },
    Era {
        name: "Victorian",
        from: 1837,
        source: FISH,
    },
    Era {
        name: "Edwardian",
        from: 1901,
        source: "Edward VII's reign from 1901, run on to the First World War",
    },
    Era {
        name: "First World War",
        from: 1914,
        source: FISH,
    },
    Era {
        name: "interwar",
        from: 1918,
        source: "Historic England periods list: interwar, 1919 to 1939",
    },
    Era {
        name: "Second World War",
        from: 1939,
        source: FISH,
    },
    Era {
        name: "post-war",
        from: 1945,
        source: "the post-war consensus, 1945 to 1979",
    },
    Era {
        name: "contemporary",
        from: 1979,
        source: "after the post-war consensus (1979 on)",
    },
];

/// The era a year falls in (years before 1066 count as Norman: the
/// calendar does not go back further).
pub fn era_of(year: u32) -> &'static Era {
    ERAS.iter()
        .rev()
        .find(|e| e.from <= year)
        .unwrap_or(&ERAS[0])
}

// ------------------------------------------------------------ prices

/// Prices in the game are 2026 prices (G1 decision 1).
pub const BASE_YEAR: u32 = 2026;
/// The first year of the ONS consumer prices index (CPI, D7BT).
pub const FIRST_INDEX_YEAR: u32 = 1988;

/// ONS CPI INDEX 00: ALL ITEMS, 2015=100 (series D7BT), annual averages in
/// tenths, 1988 to 2025; 2026 is the average of January to October 2026
/// (released 18 November 2026).
pub const CPI_X10: [i64; 39] = [
    496, 522, 559, 601, 626, 642, 655, 672, 688, 701, // 1988-1997
    712, 721, 727, 736, 745, 755, 765, 781, 799, 818, // 1998-2007
    847, 866, 894, 934, 961, 985, 1000, 1000, 1007, 1034, // 2008-2017
    1059, 1078, 1087, 1116, 1217, 1305, 1339, 1384, 1423, // 2018-2026
];

/// The CPI for a year, in tenths. Years after 2026 keep 2026 prices; years
/// before 1988 have no index here.
pub fn cpi_x10(year: u32) -> Option<i64> {
    if year < FIRST_INDEX_YEAR {
        return None;
    }
    let y = year.min(BASE_YEAR);
    Some(CPI_X10[(y - FIRST_INDEX_YEAR) as usize])
}

/// `p` pence of 2026 money in the money of `year`, to the nearest penny.
/// The same `p` for years after 2026, and for years with no index.
pub fn of_year(p: i64, year: u32) -> i64 {
    let (Some(num), Some(den)) = (cpi_x10(year), cpi_x10(BASE_YEAR)) else {
        return p;
    };
    let x = p * num;
    let half = den / 2;
    if x >= 0 {
        (x + half) / den
    } else {
        -((-x + half) / den)
    }
}

/// What `p` pence of `year`'s money buys in 2026 money (the inverse of
/// [`of_year`]).
pub fn buys_in_base(p: i64, year: u32) -> i64 {
    let (Some(den), Some(num)) = (cpi_x10(year), cpi_x10(BASE_YEAR)) else {
        return p;
    };
    (p * num + den / 2) / den
}

// ------------------------------------------------------------ definitions

/// Era metadata for one definition (SYS-15: every data definition carries
/// it, so no later era needs the simulation rewritten).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EraTag {
    /// Namespaced id: a building (`ec.cottage`), road kind, sign, crossing,
    /// service or institution.
    pub id: &'static str,
    pub name: &'static str,
    /// The first year it existed in England, as far as the game is
    /// concerned (illustrative; historians to validate).
    pub from: u32,
    /// The village runs on it whether or not the player builds anything:
    /// an institution. Sets the earliest historical start.
    pub required: bool,
    /// Why that year.
    pub note: &'static str,
}

const fn tag(
    id: &'static str,
    name: &'static str,
    from: u32,
    required: bool,
    note: &'static str,
) -> EraTag {
    EraTag {
        id,
        name,
        from,
        required,
        note,
    }
}

/// Era metadata for everything that is not a building (buildings carry
/// theirs in the catalogue).
pub const OTHER_DEFINITIONS: [EraTag; 34] = [
    tag("road.street", "street", 1066, false, "streets and lanes"),
    tag(
        "flood.wall",
        "flood wall",
        1066,
        false,
        "walls against the water",
    ),
    tag(
        "flood.bank",
        "flood bank",
        1066,
        false,
        "earth banks against floods (the Commissions of Sewers kept them from 1427)",
    ),
    tag(
        "flood.guards",
        "flood guards",
        2003,
        false,
        "door guards and airbrick covers to a tested standard (BSI PAS 1188, 2003)",
    ),
    tag(
        "service.gritting",
        "gritting",
        1946,
        false,
        "councils' gritters spreading rock salt: in wide use after the Second World War, the main material by the 1960s (sand and cinders before)",
    ),
    tag("road.footpath", "footpath", 1066, false, "paths on foot"),
    tag(
        "road.service_lane",
        "service lane",
        1066,
        false,
        "back lanes",
    ),
    tag("road.yard", "yard surface", 1066, false, "yards"),
    tag(
        "road.temporary_access",
        "temporary service access",
        1066,
        false,
        "a way laid for works",
    ),
    tag("road.stair", "stair", 1066, false, "stairs"),
    tag(
        "sign.none",
        "priority (no sign)",
        1066,
        false,
        "priority by custom",
    ),
    tag(
        "sign.give_way",
        "Give Way",
        1965,
        false,
        "the Worboys signs of the Traffic Signs Regulations 1964, in force on 1 January 1965",
    ),
    tag(
        "sign.stop",
        "Stop",
        1965,
        false,
        "the octagonal STOP sign came with the Worboys signs in 1965 (HALT signs before)",
    ),
    tag(
        "crossing.unmarked",
        "unmarked crossing",
        1066,
        false,
        "crossing where there are no markings",
    ),
    tag(
        "crossing.zebra",
        "zebra crossing",
        1951,
        false,
        "zebra crossings came in on 31 October 1951",
    ),
    tag(
        "crossing.signal",
        "signal crossing",
        1969,
        false,
        "the pelican crossing came in 1969",
    ),
    tag(
        "junction.lights",
        "traffic lights",
        1927,
        false,
        "the first automatic traffic signals in Britain, Wolverhampton, 1927",
    ),
    tag(
        "crop.winter_wheat",
        "winter wheat",
        1066,
        false,
        "wheat has been grown in England since long before 1066",
    ),
    tag("land.grass", "grazing grass", 1066, false, "grazing"),
    tag(
        "stock.sheep",
        "sheep",
        1066,
        false,
        "sheep have been kept since long before 1066",
    ),
    tag(
        "vehicle.car",
        "private car",
        1896,
        false,
        "the Locomotives on Highways Act 1896 let cars use the roads",
    ),
    tag(
        "vehicle.bus",
        "county bus",
        1919,
        false,
        "country motor buses spread after the First World War (provisional)",
    ),
    tag(
        "service.gp",
        "NHS GP surgery",
        1948,
        true,
        "the NHS began on 5 July 1948",
    ),
    tag(
        "service.emergency",
        "ambulance, police car, recovery and animal rescue",
        1948,
        true,
        "NHS ambulance services from 5 July 1948",
    ),
    tag(
        "inst.council_tax",
        "council tax",
        1993,
        true,
        "council tax from 1 April 1993",
    ),
    tag(
        "inst.business_rates",
        "business rates",
        1990,
        true,
        "the uniform business rate from 1 April 1990",
    ),
    tag(
        "inst.state_pension",
        "new State Pension",
        2016,
        true,
        "the new State Pension from 6 April 2016 (its weekly rate is the game's pension)",
    ),
    tag(
        "inst.national_living_wage",
        "National Living Wage",
        2016,
        true,
        "the National Living Wage from 1 April 2016 (the game's wages)",
    ),
    tag(
        "inst.flood_re",
        "Flood Re",
        2016,
        true,
        "Flood Re, which sets a home's flood excess, from 4 April 2016",
    ),
    tag(
        "inst.funeral_payment",
        "Funeral Expenses Payment",
        1988,
        true,
        "Social Fund funeral payments from April 1988",
    ),
    tag(
        "inst.cremation",
        "cremation",
        1885,
        true,
        "the first legal cremation in Britain, at Woking, 26 March 1885",
    ),
    tag(
        "inst.parish_church",
        "parish and diocese",
        1066,
        true,
        "the parish system predates 1066",
    ),
    tag(
        "inst.school_places",
        "a school place for every child",
        1870,
        true,
        "the Elementary Education Act 1870",
    ),
    tag(
        "inst.towns_jobs",
        "work and shops in the towns",
        1066,
        true,
        "market towns",
    ),
];

/// Every definition's era metadata: the building catalogue, then the rest.
pub fn definitions() -> Vec<EraTag> {
    let mut v: Vec<EraTag> = content::catalogue()
        .into_iter()
        .map(|d| EraTag {
            id: d.id,
            name: d.name,
            from: d.from_year,
            required: false,
            note: d.era_note,
        })
        .collect();
    v.extend(OTHER_DEFINITIONS.iter().cloned());
    v
}

/// The era metadata for `id`.
pub fn era_tag(id: &str) -> Option<EraTag> {
    definitions().into_iter().find(|t| t.id == id)
}

/// The earliest year a village can start in historical mode, and the
/// institutions that set it: the newest thing it cannot do without.
pub fn earliest_start() -> (u32, Vec<EraTag>) {
    let req: Vec<EraTag> = definitions().into_iter().filter(|t| t.required).collect();
    let year = req.iter().map(|t| t.from).max().unwrap_or(BASE_YEAR);
    (year, req.into_iter().filter(|t| t.from == year).collect())
}

/// The earliest year in relaxed (creative) mode: the first year with prices.
pub const RELAXED_EARLIEST: u32 = FIRST_INDEX_YEAR;

/// How the calendar governs what can be built (SYS-15 era modes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EraMode {
    /// Only what existed in the calendar year can be built.
    #[default]
    Historical,
    /// Anything can be built in any year (a creative choice, not history).
    Relaxed,
    /// Historical, held at the year it was locked; time and seasons go on.
    Locked,
}
persist_unit_enum!(EraMode { Historical = 0, Relaxed = 1, Locked = 2 });

impl EraMode {
    pub fn label(self) -> &'static str {
        match self {
            EraMode::Historical => "historical",
            EraMode::Relaxed => "relaxed",
            EraMode::Locked => "era locked",
        }
    }
}

/// Whether `id` can be built or switched on in `year` under `mode`.
pub fn available_in(id: &str, year: u32, mode: EraMode) -> Result<(), String> {
    if mode == EraMode::Relaxed {
        return Ok(());
    }
    let Some(t) = era_tag(id) else {
        return Err(format!("`{id}` has no era metadata"));
    };
    if t.from > year {
        return Err(format!(
            "{}: not until {} ({}); it is {year}, {} era",
            t.name,
            t.from,
            t.note,
            era_of(year).name
        ));
    }
    Ok(())
}

/// The definition a command builds or switches on, if any.
pub fn command_definition(c: &Command) -> Option<String> {
    Some(match c {
        Command::BuildRoad { kind, .. } => match kind {
            EdgeKind::Street => "road.street",
            EdgeKind::Footpath => "road.footpath",
            EdgeKind::ServiceLane => "road.service_lane",
            EdgeKind::Yard => "road.yard",
            EdgeKind::TemporaryServiceAccess => "road.temporary_access",
            EdgeKind::Stair => "road.stair",
        }
        .to_string(),
        Command::PlaceTemporaryAccess { .. } => "road.temporary_access".into(),
        Command::PlaceBuilding { def, .. }
        | Command::PlaceBuildingAt { def, .. }
        | Command::PlaceBuildingFree { def, .. } => crate::looks::base_def(def).to_string(),
        Command::ZoneFrontage { kind, .. } => crate::zoning::spec(*kind).def.to_string(),
        Command::SetApproachSign { sign, .. } => match sign {
            Sign::None => "sign.none",
            Sign::GiveWay => "sign.give_way",
            Sign::Stop => "sign.stop",
        }
        .into(),
        Command::SetCrossing { kind, .. } => match kind {
            CrossingKind::Unmarked => "crossing.unmarked",
            CrossingKind::Zebra => "crossing.zebra",
            CrossingKind::Signal => "crossing.signal",
        }
        .into(),
        Command::SetJunctionLights { on: true, .. } => "junction.lights".into(),
        Command::AddField { .. } => "crop.winter_wheat".into(),
        Command::BuildFloodDefence { kind, .. } => match kind {
            crate::defences::DefenceKind::Wall => "flood.wall",
            crate::defences::DefenceKind::Bank => "flood.bank",
        }
        .into(),
        Command::FitFloodGuards { .. } => "flood.guards".into(),
        Command::GritRoad { on: true, .. } => "service.gritting".into(),
        Command::SetFieldUse { pasture: true, .. } => "land.grass".into(),
        Command::BuyFlock { .. } => "stock.sheep".into(),
        Command::SetHealthcare { on: true } => "service.gp".into(),
        Command::SetHarm { on: true } => "service.emergency".into(),
        Command::SetFunerals { on: true } => "inst.cremation".into(),
        _ => return None,
    })
}

// ------------------------------------------------------------ the calendar

/// A world's calendar. Off (no `calendar` chunk) for every world made
/// before this section: those keep "year 1" dates.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Calendar {
    pub on: bool,
    /// The calendar year of villager year 1.
    pub start_year: u32,
    pub mode: EraMode,
    /// The year availability is held at, in locked mode.
    pub lock_year: u32,
}
persist_struct!(Calendar {
    on,
    start_year,
    mode,
    lock_year
});

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.calendar);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Calendar, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.calendar != Calendar::default()
}

/// "a, b and c".
pub(crate) fn and_list(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

fn day_of(t: Tick) -> u64 {
    t / TICKS_PER_DAY + 1
}

impl World {
    /// The calendar year of game day `day`, if the world has a calendar.
    pub fn calendar_year_of(&self, day: u64) -> Option<u32> {
        self.calendar
            .on
            .then(|| self.calendar.start_year + year_of(day) as u32 - 1)
    }

    /// The calendar year now.
    pub fn calendar_year(&self) -> Option<u32> {
        self.calendar_year_of(day_of(self.tick))
    }

    /// "Spring 2026", or "Spring, year 1" with no calendar.
    pub fn date_label(&self, day: u64) -> String {
        match self.calendar_year_of(day) {
            Some(y) => {
                let d = (day.max(1) - 1) % YEAR_DAYS;
                format!("{} {y}", SEASONS[(d / SEASON_DAYS) as usize])
            }
            None => season_label(day),
        }
    }

    /// "2029", or "year 4" with no calendar: the year of tick `t`.
    pub fn year_label(&self, t: Tick) -> String {
        match self.calendar_year_of(day_of(t)) {
            Some(y) => y.to_string(),
            None => format!("year {}", year_of(day_of(t))),
        }
    }

    /// A day and time: "Autumn day 3, 2026, 10:30" ("year 1" with no
    /// calendar).
    pub fn when(&self, t: Tick) -> String {
        let day = day_of(t);
        format!(
            "{}, {}, {}",
            ec_sim_folk::life::birthday_label(ec_sim_folk::life::day_of_year(day)),
            self.year_label(t),
            ec_sim_core::time::fmt_clock(t)
        )
    }

    /// The era now, with a calendar.
    pub fn era_now(&self) -> Option<&'static Era> {
        self.calendar_year().map(era_of)
    }

    /// `p` pence of 2026 money in the money of the year now.
    pub fn of_day(&self, p: i64) -> i64 {
        match self.calendar_year() {
            Some(y) => of_year(p, y),
            None => p,
        }
    }

    /// "£12.34" in the money of the year now.
    pub fn money_of_day(&self, p: i64) -> String {
        crate::economy::money(self.of_day(p))
    }

    /// "£12.34" in the money of the year of tick `t`: for a record of
    /// something paid then.
    pub fn money_at(&self, p: i64, t: Tick) -> String {
        crate::economy::money(self.of_year_at(p, t))
    }

    /// "£2,500,000" in the money of the year of tick `t`.
    pub fn pounds_at(&self, p: i64, t: Tick) -> String {
        crate::works::pounds(self.of_year_at(p, t))
    }

    fn of_year_at(&self, p: i64, t: Tick) -> i64 {
        match self.calendar_year_of(day_of(t)) {
            Some(y) => of_year(p, y),
            None => p,
        }
    }

    /// "£2,500,000" or "£14,163.84" in the money of the year now.
    pub fn pounds_of_day(&self, p: i64) -> String {
        crate::works::pounds(self.of_day(p))
    }

    /// The year that decides what can be built: the calendar year, or the
    /// year it was locked at.
    fn era_year(&self) -> Option<u32> {
        let y = self.calendar_year()?;
        Some(if self.calendar.mode == EraMode::Locked {
            self.calendar.lock_year
        } else {
            y
        })
    }

    /// Why a command cannot run in this era, if it cannot.
    pub(crate) fn era_refusal(&self, c: &Command) -> Option<String> {
        let year = self.era_year()?;
        if let Command::EditJunction { plan } = c {
            return self
                .plan_definitions(plan)
                .iter()
                .find_map(|id| self.available_in_year(id, year).err());
        }
        let id = command_definition(c)?;
        self.available_in_year(&id, year).err()
    }

    /// `available_in`, knowing this world's content packs.
    fn available_in_year(&self, id: &str, year: u32) -> Result<(), String> {
        let Some(p) = self.packs.def(id) else {
            return available_in(id, year, self.calendar.mode);
        };
        if self.calendar.mode == EraMode::Relaxed || p.def.from_year <= year {
            return Ok(());
        }
        Err(format!(
            "{}: not until {} ({}); it is {year}, {} era",
            p.def.name,
            p.def.from_year,
            p.def.era_note,
            era_of(year).name
        ))
    }

    /// Whether `id` can be built now (always, with no calendar). A
    /// definition built mirrored (Section 74) is asked as itself.
    pub fn available_now(&self, id: &str) -> Result<(), String> {
        let id = crate::looks::base_def(id);
        match self.era_year() {
            Some(y) => self.available_in_year(id, y),
            None => Ok(()),
        }
    }

    pub(crate) fn cmd_set_calendar(
        &mut self,
        start_year: u32,
        mode: EraMode,
    ) -> Result<String, String> {
        let c = &self.calendar;
        if c.on && c.start_year != start_year {
            return Err(format!(
                "The calendar is set: this village's first year was {}. Changing it would re-date its history",
                c.start_year
            ));
        }
        if start_year > BASE_YEAR {
            return Err(format!(
                "A village can start no later than {BASE_YEAR}: prices after that are not known"
            ));
        }
        if start_year < RELAXED_EARLIEST {
            return Err(format!(
                "A village can start no earlier than {RELAXED_EARLIEST}: prices before that need a historical price series the game does not have yet"
            ));
        }
        // The year it would be now with this calendar.
        let now = start_year + year_of(day_of(self.tick)) as u32 - 1;
        let (earliest, newest) = earliest_start();
        if mode != EraMode::Relaxed && now < earliest {
            let names: Vec<&str> = newest.iter().map(|t| t.name).collect();
            return Err(format!(
                "In {} mode it can be no earlier than {earliest}: the village runs on {}, which began then. Relaxed mode allows {now} as a creative choice",
                mode.label(),
                and_list(&names)
            ));
        }
        let was_on = self.calendar.on;
        self.calendar = Calendar {
            on: true,
            start_year,
            mode,
            lock_year: if mode == EraMode::Locked { now } else { 0 },
        };
        let era = era_of(now).name;
        Ok(match (was_on, mode) {
            (false, EraMode::Relaxed) => format!(
                "The calendar starts: it is {now} ({era} era), relaxed: today's village in {now}, a creative choice; prices are in {now} money"
            ),
            (false, _) => format!(
                "The calendar starts: it is {now} ({era} era); prices are in {now} money"
            ),
            (true, EraMode::Locked) => format!("Era locked at {now}"),
            (true, m) => format!("Calendar now {}", m.label()),
        })
    }

    /// Lines for the village panel.
    pub fn calendar_lines(&self) -> Vec<String> {
        let Some(y) = self.calendar_year() else {
            return vec![];
        };
        let era = era_of(y);
        let mut v = vec![format!(
            "{} ({} era); prices in {} money",
            self.date_label(day_of(self.tick)),
            era.name,
            y.min(BASE_YEAR)
        )];
        match self.calendar.mode {
            EraMode::Relaxed => v.push(format!(
                "Relaxed calendar: today's buildings and institutions in {y}, a creative choice, not history"
            )),
            EraMode::Locked => v.push(format!(
                "Era locked at {}: what can be built stays as it was then",
                self.calendar.lock_year
            )),
            EraMode::Historical => {}
        }
        if y < BASE_YEAR {
            v.push(format!(
                "£1.00 in {y} buys what {} buys in {BASE_YEAR} (ONS consumer prices index)",
                crate::economy::money(buys_in_base(100, y))
            ));
        }
        v
    }
}
