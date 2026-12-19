//! Pasture and sheep (SYS-12 part 2; T-09 part 4).
//!
//! **Pasture.** A bare field can be put down to grass (`SetFieldUse`): a
//! contractor ploughs it and drills a new ley, which the farm pays for at
//! £375/ha (AHDB, "Grass leys for the arable rotation": a full reseed,
//! including ploughing). Grass is sown between April and September (AHDB:
//! "anytime between April and September"), so spring day 3 to autumn day
//! 2. The ley starts bare and grows. A pasture with no sheep on it, or on
//! their way to it, can be ploughed up again for arable.
//!
//! **The grass** is held as dry matter (DM), field by field, in grams,
//! and every gram is accounted for: what grew, less what was eaten, less
//! what died back, is what stands. It grows by AHDB's growth curve for
//! England (kg DM/ha/day: 0 in January, 5 in February, 10 in March, 25 in
//! April, 45 in May, 30 in June, 20 in July, 30 in August, 20 in September,
//! 15 in October, 10 in November, 5 in December), followed day by day
//! between the middles of the months, at the village's 13 days to each of
//! its own. On top of the curve the village's own weather counts (game
//! choices): nothing grows under snow or below 5 °C (grass grows from a
//! soil temperature of about 5 to 6 °C); half as much on dry or
//! waterlogged ground; nothing where flood water stands. Grass above 1,500
//! kg DM/ha dies back by 2% of the excess a day (old leaves die as new ones
//! grow; a game choice that tops a spring sward out near 3,800).
//!
//! **The sheep** are individuals: each has its own number, age, weight and
//! fate, and every one is accounted for (bought or born, less sold or
//! died, is what is alive; the sheep ledger says the same). A farm keeps
//! one flock of ewes with their ram (or rams: one for every 50 ewes, NSA:
//! an experienced ram covers 50 to 100) on one of its pastures at a time.
//! `BuyFlock` buys shearling ewes (18 months old) at £226 a head (FWI,
//! September 2025: Mule shearlings) and the rams they need at £1,162
//! (FWI: the NSA Builth Wells ram sale average, 21 September 2026). A
//! farm's pastures carry 14 ewes a hectare at most (the top of a low
//! lowland stocking rate).
//!
//! **Eating.** Each sheep eats its allowance of dry matter a day, a share
//! of its weight that follows its year (AHDB, "Planning grazing strategies
//! for better returns"): 1.5% when dry or early in lamb, 3% while flushed
//! before and while the ram is in, 2% in the last six weeks before
//! lambing, 3% for six weeks after it and 2.5% until weaning; lambs eat
//! grass from three weeks old, 4% of their weight. A ewe weighs 70 kg and
//! a ram 90 (game estimates). They graze the pasture down to 1,200 kg
//! DM/ha (AHDB's residual for ewes with low needs) and no further; the
//! rest is hay, bought by the tonne at £105 (BHSMA, September 2026: big
//! bale hay, national average), 85% dry matter, put out a 250 kg bale at a
//! time. Under deep snow they eat hay. A farm that cannot pay for hay
//! leaves its flock short, and its lambs grow more slowly for it.
//!
//! **Moving and looking.** The farm's workers look round the flock every
//! day (every three hours at lambing), walking out to it and back. When
//! the grass where it is falls below 1,500 kg DM/ha (AHDB's ideal
//! residual) and another of the farm's pastures has 2,000 or more, a
//! worker walks out, gathers the flock and drives it along the roads to
//! the other pasture's gate, then walks back. With flood harm on, a flock
//! with flood water standing on its pasture is moved to a dry one. The
//! flock goes with the worker, at walking pace: it is never anywhere it
//! was not driven to.
//!
//! **The sheep year** (NSA, "The sheep farming year"): in September cull
//! ewes are sold (at five years old, after four crops of lambs; £143 a
//! head, FAS, April 2026) and shearlings bought in to keep the flock at
//! the size the farm chose; in October the rams go in (two cycles, 34
//! days) and each ewe conceives on a day of them, or does not (5% barren,
//! sold at scanning 80 days later); singles, twins and triplets come at
//! about 25:58:12 in every 95 in lamb (about 1.8 lambs a ewe in lamb, a
//! game choice near AHDB's figures for lowland flocks). She lambs 145 days
//! after (NSA: "approximately 145 days"), in March or April. Lambs weigh
//! 2.5 kg at birth and grow 300 g a day on milk (NSA), weaned at eight
//! weeks (NSA), then 200 g a day on grass (a game choice), less when the
//! flock is short. About 11% die at birth or soon after (7% of singles,
//! 10% of twins, 18% of triplets, 5 more in every hundred if born in cold
//! rain or snow: game choices near AHDB's 10 to 12% from scanning to
//! rearing). Ewes and rams die at 2% a year (AHDB: 0 to 2.5%); a lamb that
//! loses its mother before 35 days is reared on milk powder (12 kg at
//! £2.05, £24.60 a lamb, FWI). Lambs are sold at 40 kg live (NSA), each
//! morning those that have reached it, at 325p/kg (FWI, October 2026:
//! 310 to 340p/kg liveweight); any left at the start of winter go as
//! stores at the same price by the kilo.

use crate::farm::{fmt_ha, CROP_DAYS};
use crate::model::*;
use crate::weather::Sky;
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::rng::SimRng;
use ec_sim_core::time::{day_of, time_of_day, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, PosMm, Tick};
use ec_sim_folk::life::{birthday_label, day_of_year, year_of, YEAR_DAYS};

const HOUR: Tick = TICKS_PER_HOUR;
const MIN: Tick = TICKS_PER_MINUTE;

/// A new ley: ploughed and drilled by a contractor, pence a hectare.
pub const LEY_P_PER_HA: i64 = 37_500;
/// Grass is sown from this day of the year to [`LEY_UNTIL`] (April to
/// September).
pub const LEY_FROM: u64 = 2;
pub const LEY_UNTIL: u64 = 15;
/// AHDB's grass growth for England, kg DM/ha/day, by month from March.
pub const GROWTH_KG_HA_DAY: [i64; 12] = [10, 25, 45, 30, 20, 30, 20, 15, 10, 5, 0, 5];
/// Grass does not grow below this, tenths of a degree C.
pub const GRASS_MIN_DC: i64 = 50;
/// Grass above this dies back, kg DM/ha ...
pub const DIEBACK_FROM_KG_HA: i64 = 1_500;
/// ... by this much of the excess a day, per mille.
pub const DIEBACK_PML_DAY: i64 = 20;
/// Sheep graze down to this and no further, kg DM/ha.
pub const FLOOR_KG_HA: i64 = 1_200;
/// The flock is moved on below this ...
pub const MOVE_AT_KG_HA: i64 = 1_500;
/// ... to a pasture with at least this.
pub const MOVE_TO_KG_HA: i64 = 2_000;
/// Ewes a hectare of pasture carries at most.
pub const MAX_EWES_PER_HA: i64 = 14;
pub const EWES_PER_RAM: u32 = 50;
/// Prices, pence.
pub const SHEARLING_P: i64 = 22_600;
pub const RAM_P: i64 = 116_200;
pub const CULL_P: i64 = 14_300;
pub const LAMB_P_PER_KG: i64 = 325;
pub const HAY_P_PER_T: i64 = 10_500;
pub const MILK_P: i64 = 2_460;
/// Hay: bought by the tonne, put out by the bale, this much dry matter.
pub const HAY_LOAD_KG: i64 = 1_000;
pub const BALE_KG: i64 = 250;
pub const HAY_DM_PML: i64 = 850;
/// Weights, grams.
pub const EWE_G: i64 = 70_000;
pub const RAM_G: i64 = 90_000;
pub const BIRTH_G: i64 = 2_500;
pub const SALE_G: i64 = 40_000;
/// Lamb growth, grams a real day: on milk, then on grass.
pub const MILK_G_DAY: i64 = 300;
pub const GRASS_G_DAY: i64 = 200;
/// Real days: weaning, lambs starting on grass, the last six weeks before
/// lambing and the first six after, a lamb that needs milk powder if it
/// loses its mother, gestation, the ram's time in, scanning.
pub const WEAN_DAYS: i64 = 56;
pub const GRAZE_DAYS: i64 = 21;
pub const SIX_WEEKS: i64 = 42;
pub const MILK_DAYS: i64 = 35;
pub const GESTATION_DAYS: i64 = 145;
pub const TUP_DAYS: i64 = 34;
pub const SCAN_DAYS: i64 = 80;
/// Days of the villager year: culls and replacements (September), the
/// flush begins, the rams go in (October), store lambs go (winter).
pub const CULL_DOY: u64 = 14;
pub const FLUSH_DOY: u64 = 16;
pub const TUP_DOY: u64 = 17;
pub const STORE_DOY: u64 = 21;
/// Ewes are culled at this age, rams at [`RAM_YEARS`] (villager years).
pub const CULL_YEARS: u64 = 5;
pub const RAM_YEARS: u64 = 6;
/// Ewes and rams die at 2% a year: the chance a day, per million.
pub const DEATH_PPM_DAY: u64 = 20_000 / YEAR_DAYS;
/// The morning round: sales, purchases, deaths found.
pub const MORNING: Tick = 8 * HOUR;
/// A look round the flock takes at least this long.
pub const LOOK_TIME: Tick = 15 * MIN;
/// At lambing they look every this often.
pub const LAMBING_LOOK: Tick = 3 * HOUR;

/// Ticks for `days` real days.
pub fn span(days: i64) -> Tick {
    (days * TICKS_PER_DAY as i64 / CROP_DAYS) as Tick
}
/// Real days in `dt`.
pub fn real_days(dt: Tick) -> i64 {
    dt as i64 * CROP_DAYS / TICKS_PER_DAY as i64
}
/// Ticks in a villager year.
pub const YEAR: Tick = YEAR_DAYS * TICKS_PER_DAY;

/// Grass growth at `t` by AHDB's curve, tenths of kg DM/ha/day: each
/// month's figure at its middle, and straight between.
pub fn growth_dkg(t: Tick) -> i64 {
    let doy = day_of_year(day_of(t)) as i64;
    // Hundredths of a real day since 1 March, in a year of 364.
    let year = YEAR_DAYS as i64 * CROP_DAYS * 100;
    let r = (doy * TICKS_PER_DAY as i64 + time_of_day(t) as i64) * CROP_DAYS * 100
        / TICKS_PER_DAY as i64;
    let len = year / 12;
    let x = (r - len / 2).rem_euclid(year);
    let m = (x / len).min(11);
    let frac = (x - m * len).min(len);
    let (a, b) = (
        GROWTH_KG_HA_DAY[m as usize],
        GROWTH_KG_HA_DAY[(m as usize + 1) % 12],
    );
    (a * 10 * (len - frac) + b * 10 * frac) / len
}

/// What a sheep is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Ewe,
    Ram,
    Lamb,
}
persist_unit_enum!(Kind {
    Ewe = 0,
    Ram = 1,
    Lamb = 2
});

/// Where a sheep's life went.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fate {
    #[default]
    Alive,
    Sold,
    Died,
}
persist_unit_enum!(Fate {
    Alive = 0,
    Sold = 1,
    Died = 2
});

/// One sheep.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheep {
    /// Its number (never reused).
    pub id: u32,
    pub farm: PlaceId,
    pub kind: Kind,
    pub female: bool,
    /// Born (ticks; before the world began for sheep bought in).
    pub born: i64,
    /// A lamb's mother.
    pub dam: Option<u32>,
    pub weight_g: i64,
    /// A ewe this season: put to the ram, in lamb from, due, carrying.
    pub tupped: Option<Tick>,
    pub conceived: Option<Tick>,
    pub due: Option<Tick>,
    pub litter: u32,
    /// When she last lambed.
    pub lambed: Option<Tick>,
    /// A lamb reared on milk powder.
    pub orphan: bool,
    pub fate: Fate,
    pub fate_at: Tick,
    pub why: String,
    /// Paid for it, or got for it, pence.
    pub pence: i64,
}
persist_struct!(Sheep {
    id,
    farm,
    kind,
    female,
    born,
    dam,
    weight_g,
    tupped,
    conceived,
    due,
    litter,
    lambed,
    orphan,
    fate,
    fate_at,
    why,
    pence
});

impl Sheep {
    pub fn new(
        id: u32,
        farm: PlaceId,
        kind: Kind,
        female: bool,
        born: i64,
        weight_g: i64,
    ) -> Sheep {
        Sheep {
            id,
            farm,
            kind,
            female,
            born,
            dam: None,
            weight_g,
            tupped: None,
            conceived: None,
            due: None,
            litter: 0,
            lambed: None,
            orphan: false,
            fate: Fate::Alive,
            fate_at: 0,
            why: String::new(),
            pence: 0,
        }
    }
    pub fn alive(&self) -> bool {
        self.fate == Fate::Alive
    }
    /// Age in real days at `t`.
    pub fn age_days(&self, t: Tick) -> i64 {
        (t as i64 - self.born).max(0) * CROP_DAYS / TICKS_PER_DAY as i64
    }
    /// Age in villager years at `t`.
    pub fn years(&self, t: Tick) -> u64 {
        (t as i64 - self.born).max(0) as u64 / YEAR
    }
    pub fn label(&self) -> String {
        let what = match (self.kind, self.female) {
            (Kind::Ewe, _) => "ewe",
            (Kind::Ram, _) => "ram",
            (Kind::Lamb, true) => "ewe lamb",
            (Kind::Lamb, false) => "ram lamb",
        };
        format!("{what} {:04}", self.id)
    }
}

/// A field put down to grass, and its grass (grams of dry matter).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pasture {
    pub field: u32,
    pub sown_at: Tick,
    pub cover_g: i64,
    pub grown_g: i64,
    pub eaten_g: i64,
    pub died_g: i64,
    /// Half hours it could not grow (cold, snow), grew at half (dry,
    /// waterlogged ground).
    pub cold_steps: u32,
    pub dry_steps: u32,
    pub wet_steps: u32,
}
persist_struct!(Pasture {
    field,
    sown_at,
    cover_g,
    grown_g,
    eaten_g,
    died_g,
    cold_steps,
    dry_steps,
    wet_steps
});

/// A farm's flock: where it is, its hay, its season, its tallies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flock {
    pub farm: PlaceId,
    /// The pasture (field) it is on; None while it is driven.
    pub on: Option<u32>,
    /// Ewes the farm keeps.
    pub ewes_wanted: u32,
    /// Hay in store (kg, the hay ledger), and put out (g of dry matter).
    pub hay_kg: i64,
    pub rack_g: i64,
    /// The last half hour's share of what they wanted that they had (per
    /// mille).
    pub fed_pml: i64,
    /// This season: the rams went in, the scan done; the years the
    /// September round, the rams and the stores were done.
    pub rams_in: Option<Tick>,
    pub scanned: bool,
    pub cull_year: u64,
    pub tup_year: u64,
    pub store_year: u64,
    /// Last looked at.
    pub last_look: Tick,
    /// A move the player asked for (the pasture), not yet made.
    pub move_to: Option<u32>,
    /// Why the work it wants is not going on.
    pub waiting: String,
    /// Head bought, born, sold, died.
    pub bought: u32,
    pub born: u32,
    pub sold: u32,
    pub died: u32,
    /// Dry matter eaten from grass and from hay, and short of what they
    /// wanted (g); hay bought (kg).
    pub grazed_g: i64,
    pub hay_fed_g: i64,
    pub short_g: i64,
    pub hay_bought_kg: i64,
    pub moves: u32,
    pub looks: u32,
    /// Lambing since the last morning round: ewes, lambs born, died.
    pub day_lambed: u32,
    pub day_born: u32,
    pub day_lost: u32,
}
persist_struct!(Flock {
    farm,
    on,
    ewes_wanted,
    hay_kg,
    rack_g,
    fed_pml,
    rams_in,
    scanned,
    cull_year,
    tup_year,
    store_year,
    last_look,
    move_to,
    waiting,
    bought,
    born,
    sold,
    died,
    grazed_g,
    hay_fed_g,
    short_g,
    hay_bought_kg,
    moves,
    looks,
    day_lambed,
    day_born,
    day_lost
});

impl Flock {
    pub fn new(farm: PlaceId, on: u32) -> Flock {
        Flock {
            farm,
            on: Some(on),
            ewes_wanted: 0,
            hay_kg: 0,
            rack_g: 0,
            fed_pml: 1000,
            rams_in: None,
            scanned: false,
            cull_year: 0,
            tup_year: 0,
            store_year: 0,
            last_look: 0,
            move_to: None,
            waiting: String::new(),
            bought: 0,
            born: 0,
            sold: 0,
            died: 0,
            grazed_g: 0,
            hay_fed_g: 0,
            short_g: 0,
            hay_bought_kg: 0,
            moves: 0,
            looks: 0,
            day_lambed: 0,
            day_born: 0,
            day_lost: 0,
        }
    }
}

/// Where a worker is on a job with the flock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Leg {
    /// Walking out to the flock.
    #[default]
    Out,
    /// With the flock: looking round it, or gathering it to move.
    There,
    /// Driving it to the other pasture.
    Driving,
    /// It is in; the worker is at its new pasture's gate.
    Penned,
    /// Walking back to the farmyard.
    Back,
}
persist_unit_enum!(Leg {
    Out = 0,
    There = 1,
    Driving = 2,
    Penned = 3,
    Back = 4
});

/// A worker's job with the flock: a look round it, or moving it from one
/// pasture to another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Errand {
    pub farm: PlaceId,
    /// Where they set off from and go back to: the farmyard, or home on a
    /// day nobody works.
    pub base: PlaceId,
    pub shepherd: ResidentId,
    pub moving: bool,
    pub from: u32,
    pub to: u32,
    pub leg: Leg,
    /// When this leg began.
    pub since: Tick,
    pub started: Tick,
    pub why: String,
}
persist_struct!(Errand {
    farm,
    base,
    shepherd,
    moving,
    from,
    to,
    leg,
    since,
    started,
    why
});

/// A finished (or abandoned) job with the flock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErrandLog {
    pub farm: PlaceId,
    pub base: PlaceId,
    pub shepherd: ResidentId,
    pub moving: bool,
    pub from: u32,
    pub to: u32,
    pub started: Tick,
    /// Set off with the flock, and delivered it (moves).
    pub drove: Tick,
    pub penned: Tick,
    pub ended: Tick,
    pub done: bool,
    pub note: String,
}
persist_struct!(ErrandLog {
    farm,
    base,
    shepherd,
    moving,
    from,
    to,
    started,
    drove,
    penned,
    ended,
    done,
    note
});

/// Something that happened to a flock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlockNote {
    pub t: Tick,
    pub farm: PlaceId,
    pub text: String,
}
persist_struct!(FlockNote { t, farm, text });

/// The village's pastures and sheep (`sheep` save chunk, written once a
/// field is put down to grass).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sheepfold {
    pub pastures: Vec<Pasture>,
    pub flocks: Vec<Flock>,
    pub sheep: Vec<Sheep>,
    pub errands: Vec<Errand>,
    pub log: Vec<ErrandLog>,
    pub notes: Vec<FlockNote>,
}
persist_struct!(Sheepfold {
    pastures,
    flocks,
    sheep,
    errands,
    log,
    notes
});

impl Sheepfold {
    /// The pasture that is field `field`.
    pub fn pasture_of(&self, field: usize) -> Option<usize> {
        self.pastures.iter().position(|p| p.field == field as u32)
    }
    pub fn is_pasture(&self, field: usize) -> bool {
        !self.pastures.is_empty() && self.pasture_of(field).is_some()
    }
    pub fn flock_of(&self, farm: PlaceId) -> Option<usize> {
        self.flocks.iter().position(|f| f.farm == farm)
    }
    /// The sheep alive at a farm.
    pub fn alive_at(&self, farm: PlaceId) -> impl Iterator<Item = &Sheep> + '_ {
        self.sheep
            .iter()
            .filter(move |s| s.farm == farm && s.alive())
    }
    pub fn count(&self, farm: PlaceId, kind: Kind) -> usize {
        self.alive_at(farm).filter(|s| s.kind == kind).count()
    }
    /// The job going on with a farm's flock.
    pub fn errand_of(&self, farm: PlaceId) -> Option<usize> {
        self.errands.iter().position(|e| e.farm == farm)
    }
    /// The worker driving a farm's flock now.
    pub fn driver_of(&self, farm: PlaceId) -> Option<ResidentId> {
        self.errands
            .iter()
            .find(|e| e.farm == farm && e.leg == Leg::Driving)
            .map(|e| e.shepherd)
    }
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.sheep);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Sheepfold, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.sheep != Sheepfold::default()
}

/// "1,234": kg DM/ha with thousands.
pub fn fmt_kg(kg: i64) -> String {
    let s = kg.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if kg < 0 {
        format!("-{out}")
    } else {
        out
    }
}

impl World {
    // ------------------------------------------------------------ reading

    /// Grass on pasture `p`, kg DM/ha.
    pub fn cover_kg_ha(&self, p: usize) -> i64 {
        let pa = &self.sheep.pastures[p];
        let area = self.farm.fields[pa.field as usize].area_m2.max(1);
        pa.cover_g * 10 / area
    }

    /// Grass on field `field` if it is pasture, kg DM/ha.
    pub fn field_cover(&self, field: usize) -> Option<i64> {
        self.sheep.pasture_of(field).map(|p| self.cover_kg_ha(p))
    }

    /// Hectares of pasture a farm has, m².
    pub fn pasture_m2(&self, farm: PlaceId) -> i64 {
        self.sheep
            .pastures
            .iter()
            .map(|p| &self.farm.fields[p.field as usize])
            .filter(|f| f.farm == farm)
            .map(|f| f.area_m2)
            .sum()
    }

    /// Where a farm's flock is: on a pasture, or with the worker driving
    /// it (their place in the world).
    pub fn flock_pos(&self, farm: PlaceId) -> Option<PosMm> {
        let fl = &self.sheep.flocks[self.sheep.flock_of(farm)?];
        match fl.on {
            Some(f) => {
                let c = &self.farm.fields[f as usize].corners;
                let n = c.len() as i64;
                let (x, y) = c.iter().fold((0, 0), |a, p| (a.0 + p.x, a.1 + p.y));
                Some(PosMm::new(x / n, y / n, 0))
            }
            None => {
                let rid = self.sheep.driver_of(farm)?;
                Some(self.resident_pos(rid))
            }
        }
    }

    /// Why the flock keeps its farmyard standing now, if it does: a
    /// shepherd out with it, lambing, or no way to market.
    pub(crate) fn flock_busy(&self, farm: PlaceId, name: &str) -> Option<String> {
        if self.sheep.errand_of(farm).is_some() {
            return Some(format!(
                "{name}'s shepherd is out with the flock: wait until they are back"
            ));
        }
        // No sheep left: nothing to sell.
        self.sheep.alive_at(farm).next()?;
        if self.lambing_time(farm, self.tick) {
            return Some(format!(
                "it is lambing time at {name}: the flock can be sold once the lambs are a week old"
            ));
        }
        self.road_shut_why()
            .map(|why| format!("{name}'s flock cannot go to market: {why}"))
    }

    /// The flock sold up as its farmyard comes down: lambs by weight,
    /// ewes and rams as culls (a game choice: the market's floor), the hay
    /// left in store goes with the yard.
    pub(crate) fn flock_sold_up(&mut self, farm: PlaceId, name: &str) -> Vec<String> {
        let Some(fl) = self.sheep.flock_of(farm) else {
            return Vec::new();
        };
        let why = "sold as the farm closed";
        let lambs: Vec<usize> = self
            .sheep
            .alive_at(farm)
            .filter(|s| s.kind == Kind::Lamb)
            .map(|s| s.id as usize)
            .collect();
        let lamb_p_before: i64 = self
            .sheep
            .sheep
            .iter()
            .filter(|s| s.farm == farm && s.fate == Fate::Sold)
            .map(|s| s.pence)
            .sum();
        self.sell_lambs(farm, &lambs, why);
        let lamb_p: i64 = self
            .sheep
            .sheep
            .iter()
            .filter(|s| s.farm == farm && s.fate == Fate::Sold)
            .map(|s| s.pence)
            .sum::<i64>()
            - lamb_p_before;
        let adults: Vec<usize> = self.sheep.alive_at(farm).map(|s| s.id as usize).collect();
        let mut got = 0;
        let kg: i64 = adults.iter().map(|&i| self.sheep.sheep[i].weight_g).sum();
        for &id in &adults {
            let p = self.farm_paid(farm, CULL_P, "sheep sold as the farm closed");
            self.sheep_goes(id, Fate::Sold, why, p);
            got += p;
        }
        if !adults.is_empty() {
            let what = format!("{} sheep {why}", adults.len());
            self.gateway_sheep(farm, false, adults.len() as u32, kg, got, &what);
        }
        let hay = self.sheep.flocks[fl].hay_kg;
        if hay > 0 {
            self.transfer(
                Ledger::Hay,
                Account::HayLoft(farm),
                Account::External,
                hay,
                &format!("hay left at {name} as it came down"),
                None,
            );
        }
        let f = &mut self.sheep.flocks[fl];
        f.hay_kg = 0;
        f.rack_g = 0;
        f.on = None;
        f.move_to = None;
        f.ewes_wanted = 0;
        f.waiting = String::new();
        let n = adults.len() + lambs.len();
        let mut said = Vec::new();
        if n > 0 {
            let text = format!(
                "the flock sold up: {} ewes and rams and {} lambs for {}",
                adults.len(),
                lambs.len(),
                self.money_of_day(got + lamb_p)
            );
            self.sheep_note(farm, text.clone());
            said.push(text);
        }
        said
    }

    fn sheep_note(&mut self, farm: PlaceId, text: String) {
        let t = self.tick;
        self.log(format!("flock at {}: {text}", self.place(farm).name));
        self.sheep.notes.push(FlockNote { t, farm, text });
    }

    /// The farm's account and what it can spend (None: money is off).
    fn farm_purse(&self, farm: PlaceId) -> Option<(BusinessId, Account, i64)> {
        if !self.finance.enabled {
            return None;
        }
        let b = self.business_at(farm)?;
        let a = self.business_account(b);
        Some((b, a, self.balance(a)))
    }

    /// The farm pays `bill` for stock; Err (nothing paid) if it cannot.
    fn farm_pays(&mut self, farm: PlaceId, bill: i64, what: &str) -> Result<i64, String> {
        let Some((b, a, can)) = self.farm_purse(farm) else {
            return Ok(0);
        };
        if can < bill {
            return Err(format!(
                "the farm cannot pay for {what} ({} wanted, {} to spend)",
                self.money_of_day(bill),
                self.money_of_day(can.max(0))
            ));
        }
        let paid = self.move_money(a, Account::External, bill, what, None);
        self.finance.businesses[b.index()].week.stock_p += paid;
        Ok(paid)
    }

    /// The farm is paid `pence` for what it sold.
    fn farm_paid(&mut self, farm: PlaceId, pence: i64, what: &str) -> i64 {
        let Some((b, a, _)) = self.farm_purse(farm) else {
            return 0;
        };
        let got = self.move_money(Account::External, a, pence, what, None);
        self.finance.businesses[b.index()].week.takings_p += got;
        got
    }

    // ------------------------------------------------------------ commands

    /// `SetFieldUse`: put a bare field down to grass, or plough a pasture
    /// up for arable.
    pub(crate) fn cmd_set_field_use(
        &mut self,
        field: u32,
        pasture: bool,
    ) -> Result<String, String> {
        let i = field as usize;
        let Some(f) = self.farm.fields.get(i) else {
            return Err(format!("there is no field {field}"));
        };
        let name = f.name.clone();
        let farm = f.farm;
        if !self.field_live(i) {
            return Err(format!(
                "{name} went with {} when it came down",
                self.place(farm).name
            ));
        }
        let t = self.tick;
        let doy = day_of_year(day_of(t));
        if pasture {
            if self.sheep.is_pasture(i) {
                return Err(format!("{name} is already pasture"));
            }
            if f.has_crop() {
                return Err(format!(
                    "{name} has a crop in the ground (winter wheat, {})",
                    f.stage.label()
                ));
            }
            if f.done_m2 > 0 || self.farm.crew.iter().any(|c| c.field == field) {
                return Err(format!("{name} is being sown"));
            }
            if f.inputs_paid {
                return Err(format!("the seed for sowing {name} is already bought"));
            }
            if !(LEY_FROM..=LEY_UNTIL).contains(&doy) {
                return Err(format!(
                    "grass is sown from April to September ({} to {})",
                    birthday_label(LEY_FROM),
                    birthday_label(LEY_UNTIL)
                ));
            }
            let area = f.area_m2;
            let bill = area * LEY_P_PER_HA / 10_000;
            let paid = self.farm_pays(farm, bill, &format!("a new ley: {name}"))?;
            let f = &mut self.farm.fields[i];
            f.waiting.clear();
            self.sheep.pastures.push(Pasture {
                field,
                sown_at: t,
                ..Default::default()
            });
            let text = format!(
                "put down to grass: ploughed and a new ley drilled ({})",
                self.money_of_day(paid)
            );
            self.sheep_note(farm, format!("{name}: {text}"));
            Ok(format!(
                "{name} put down to grass: {} of new ley for {}",
                fmt_ha(area),
                self.money_of_day(paid)
            ))
        } else {
            let Some(p) = self.sheep.pasture_of(i) else {
                return Err(format!("{name} is already arable"));
            };
            if let Some(fl) = self.sheep.flock_of(farm) {
                if self.sheep.flocks[fl].on == Some(field) {
                    return Err(format!("the flock is on {name}"));
                }
            }
            if self
                .sheep
                .errands
                .iter()
                .any(|e| e.farm == farm && e.moving && (e.to == field || e.from == field))
            {
                return Err(format!("the flock is being moved to or from {name}"));
            }
            let cover = self.cover_kg_ha(p);
            let pa = self.sheep.pastures.remove(p);
            let text = format!(
                "ploughed up for arable: {} kg DM/ha of grass ({} kg in all) ploughed in",
                fmt_kg(cover),
                fmt_kg(pa.cover_g / 1000)
            );
            self.sheep_note(farm, format!("{name}: {text}"));
            Ok(format!("{name} {text}"))
        }
    }

    /// `BuyFlock`: buy shearling ewes (and the rams they need) for a farm
    /// with pasture.
    pub(crate) fn cmd_buy_flock(&mut self, farm: PlaceId, ewes: u32) -> Result<String, String> {
        if farm.index() >= self.places.len() || self.place(farm).kind != PlaceKind::Farm {
            return Err(format!("{farm} is not a farmyard"));
        }
        let fname = self.place(farm).name.clone();
        if ewes == 0 {
            return Err("buy at least one ewe".into());
        }
        let area = self.pasture_m2(farm);
        if area == 0 {
            return Err(format!(
                "{fname} has no pasture: put a field down to grass first"
            ));
        }
        let fl = self.sheep.flock_of(farm);
        let have = fl.map(|i| self.sheep.flocks[i].ewes_wanted).unwrap_or(0);
        let cap = (area * MAX_EWES_PER_HA / 10_000) as u32;
        if have + ewes > cap {
            return Err(format!(
                "its pastures ({}) carry {cap} ewes at most{}",
                fmt_ha(area),
                if have > 0 {
                    format!("; it keeps {have}")
                } else {
                    String::new()
                }
            ));
        }
        let on = match fl {
            Some(i) => match self.sheep.flocks[i].on {
                Some(f) => f,
                None => return Err("the flock is on the move: buy once it is in".into()),
            },
            None => {
                // The pasture with the most grass.
                let mut best: Option<(i64, u32)> = None;
                for (p, pa) in self.sheep.pastures.iter().enumerate() {
                    if self.farm.fields[pa.field as usize].farm != farm {
                        continue;
                    }
                    let c = self.cover_kg_ha(p);
                    if best.is_none_or(|b| c > b.0) {
                        best = Some((c, pa.field));
                    }
                }
                best.expect("a pasture").1
            }
        };
        let rams_have = self
            .sheep
            .alive_at(farm)
            .filter(|s| s.kind == Kind::Ram && s.years(self.tick) < RAM_YEARS)
            .count() as u32;
        let rams = (have + ewes)
            .div_ceil(EWES_PER_RAM)
            .saturating_sub(rams_have);
        let bill = ewes as i64 * SHEARLING_P + rams as i64 * RAM_P;
        let what = format!("{ewes} shearling ewes{}", rams_text(rams));
        // The gateway contract (T-25): the haulier brings them over the
        // county road.
        if let Some(why) = self.road_shut_why() {
            return Err(format!("the livestock haulier cannot bring them: {why}"));
        }
        let paid = self.farm_pays(farm, bill, &what)?;
        let i = match fl {
            Some(i) => i,
            None => {
                self.sheep.flocks.push(Flock::new(farm, on));
                self.sheep.flocks.len() - 1
            }
        };
        self.sheep.flocks[i].ewes_wanted += ewes;
        let each = if self.finance.enabled {
            (SHEARLING_P, RAM_P)
        } else {
            (0, 0)
        };
        for _ in 0..ewes {
            self.buy_sheep(i, Kind::Ewe, each.0);
        }
        for _ in 0..rams {
            self.buy_sheep(i, Kind::Ram, each.1);
        }
        self.gateway_sheep(
            farm,
            true,
            ewes + rams,
            ewes as i64 * EWE_G + rams as i64 * RAM_G,
            paid,
            &what,
        );
        let pname = self.farm.fields[on as usize].name.clone();
        let text = format!(
            "bought {what} for {}, onto {pname}",
            self.money_of_day(paid)
        );
        self.sheep_note(farm, text.clone());
        Ok(format!("{fname} {text}"))
    }

    /// `MoveFlock`: the farm is to move its flock to another of its
    /// pastures (a worker walks out and drives it there).
    pub(crate) fn cmd_move_flock(&mut self, farm: PlaceId, to: u32) -> Result<String, String> {
        let Some(fl) = self.sheep.flock_of(farm) else {
            return Err("there is no flock there".into());
        };
        let Some(f) = self.farm.fields.get(to as usize) else {
            return Err(format!("there is no field {to}"));
        };
        let name = f.name.clone();
        if f.farm != farm || !self.sheep.is_pasture(to as usize) {
            return Err(format!("{name} is not one of the farm's pastures"));
        }
        if self.water.harm && !f.under.is_empty() {
            return Err(format!("flood water is standing on {name}"));
        }
        match self.sheep.flocks[fl].on {
            Some(on) if on == to => return Err(format!("the flock is already on {name}")),
            None => return Err("the flock is on the move already".into()),
            _ => {}
        }
        self.sheep.flocks[fl].move_to = Some(to);
        Ok(format!("the flock is to go to {name}"))
    }

    /// A sheep bought (18 months old) joins flock `fl`.
    fn buy_sheep(&mut self, fl: usize, kind: Kind, pence: i64) {
        let t = self.tick;
        let farm = self.sheep.flocks[fl].farm;
        let id = self.sheep.sheep.len() as u32;
        let weight = if kind == Kind::Ram { RAM_G } else { EWE_G };
        let born = t as i64 - (YEAR * 3 / 2) as i64;
        let mut s = Sheep::new(id, farm, kind, kind == Kind::Ewe, born, weight);
        s.pence = pence;
        self.sheep.sheep.push(s);
        self.sheep.flocks[fl].bought += 1;
        self.transfer(
            Ledger::Sheep,
            Account::External,
            Account::Fold(farm),
            1,
            &format!("bought: {}", self.sheep.sheep[id as usize].label()),
            None,
        );
    }

    /// Sheep `id` leaves the flock: sold or dead.
    fn sheep_goes(&mut self, id: usize, fate: Fate, why: &str, pence: i64) {
        let t = self.tick;
        let s = &mut self.sheep.sheep[id];
        s.fate = fate;
        s.fate_at = t;
        s.why = why.to_string();
        s.pence = pence;
        let farm = s.farm;
        let label = s.label();
        let fl = self.sheep.flock_of(farm).expect("flock");
        match fate {
            Fate::Sold => self.sheep.flocks[fl].sold += 1,
            _ => self.sheep.flocks[fl].died += 1,
        }
        self.transfer(
            Ledger::Sheep,
            Account::Fold(farm),
            Account::External,
            1,
            &format!("{why}: {label}"),
            None,
        );
    }

    // ------------------------------------------------------------ the half hour

    /// The half hour for the grass and the sheep (from the farm step).
    pub(crate) fn sheep_step(&mut self, t: Tick) {
        if self.sheep.pastures.is_empty() && self.sheep.flocks.is_empty() {
            return;
        }
        self.grass_grows(t);
        for fl in 0..self.sheep.flocks.len() {
            // Sold up when its farmyard came down (Section 101).
            if self.place(self.sheep.flocks[fl].farm).kind == PlaceKind::Gone {
                continue;
            }
            self.flock_calendar(fl, t);
            self.flock_lambs(fl, t);
            self.flock_eats(fl, t);
        }
        self.flock_work(t);
    }

    fn grass_grows(&mut self, t: Tick) {
        let (temp, soil, _) = self.field_weather(t);
        let snow = self.weather.on && self.weather.snow_um > 0;
        let base = growth_dkg(t);
        for p in 0..self.sheep.pastures.len() {
            let f = &self.farm.fields[self.sheep.pastures[p].field as usize];
            let area = f.area_m2;
            let (cells, under) = (f.cells.max(1) as i64, f.under.len() as i64);
            let pa = &mut self.sheep.pastures[p];
            let mut g = base * area * CROP_DAYS / 4_800;
            if snow || temp < GRASS_MIN_DC {
                g = 0;
                pa.cold_steps += 1;
            } else if soil < crate::farm::DRY_SOIL_UM {
                g /= 2;
                pa.dry_steps += 1;
            } else if soil >= crate::weather::WATERLOGGED_UM {
                g /= 2;
                pa.wet_steps += 1;
            }
            g = g * (cells - under).max(0) / cells;
            let over = pa.cover_g - DIEBACK_FROM_KG_HA * area / 10;
            let died = (over.max(0) * DIEBACK_PML_DAY * CROP_DAYS / 48_000).min(pa.cover_g);
            pa.grown_g += g;
            pa.died_g += died;
            pa.cover_g += g - died;
        }
    }

    /// Lambs at foot (alive, not weaned) of each ewe at a farm, by ewe.
    pub(crate) fn at_foot(&self, farm: PlaceId, t: Tick) -> std::collections::BTreeMap<u32, u32> {
        let mut m = std::collections::BTreeMap::new();
        for s in self.sheep.alive_at(farm) {
            if s.kind == Kind::Lamb && s.age_days(t) < WEAN_DAYS {
                if let Some(d) = s.dam {
                    *m.entry(d).or_insert(0) += 1;
                }
            }
        }
        m
    }

    /// Is flock `fl`'s ram in with the ewes now (or are they flushed for
    /// it)?
    pub(crate) fn flushing(&self, fl: usize, t: Tick) -> bool {
        let f = &self.sheep.flocks[fl];
        let doy = day_of_year(day_of(t));
        match f.rams_in {
            Some(r) if t < r + span(TUP_DAYS) => true,
            _ => doy == FLUSH_DOY || (doy == TUP_DOY && f.tup_year < year_of(day_of(t))),
        }
    }

    /// A sheep's allowance of dry matter a day, per mille of its weight.
    pub fn allowance_pml(&self, s: &Sheep, t: Tick, at_foot: u32, flushing: bool) -> i64 {
        match s.kind {
            Kind::Ram => 15,
            Kind::Lamb if s.age_days(t) < GRAZE_DAYS => 0,
            Kind::Lamb => 40,
            Kind::Ewe => {
                if let Some(l) = s.lambed {
                    if at_foot > 0 && t < l + span(WEAN_DAYS) {
                        return if t < l + span(SIX_WEEKS) { 30 } else { 25 };
                    }
                }
                if let (Some(c), Some(d)) = (s.conceived, s.due) {
                    if t >= c {
                        return if d <= t + span(SIX_WEEKS) { 20 } else { 15 };
                    }
                }
                if flushing && s.years(t) >= 1 {
                    return 30;
                }
                15
            }
        }
    }

    /// What flock `fl` wants this half hour, g of dry matter.
    pub fn flock_wants_g(&self, fl: usize, t: Tick) -> i64 {
        let farm = self.sheep.flocks[fl].farm;
        let foot = self.at_foot(farm, t);
        let flush = self.flushing(fl, t);
        self.sheep
            .alive_at(farm)
            .map(|s| {
                let n = foot.get(&s.id).copied().unwrap_or(0);
                s.weight_g * self.allowance_pml(s, t, n, flush) * CROP_DAYS / 48_000
            })
            .sum()
    }

    /// Flock `fl` eats for the half hour: grass, then hay; the lambs grow
    /// by what they had.
    fn flock_eats(&mut self, fl: usize, t: Tick) {
        let farm = self.sheep.flocks[fl].farm;
        let Some(field) = self.sheep.flocks[fl].on else {
            // On the road: they eat when they are in.
            return;
        };
        let want = self.flock_wants_g(fl, t);
        let p = self
            .sheep
            .pasture_of(field as usize)
            .expect("flock on a pasture");
        let area = self.farm.fields[field as usize].area_m2;
        let snowed = self.weather.on && self.weather.snow_um >= crate::weather::DEEP_SNOW_UM;
        let pa = &mut self.sheep.pastures[p];
        let can = if snowed {
            0
        } else {
            (pa.cover_g - FLOOR_KG_HA * area / 10).max(0)
        };
        let grazed = want.min(can);
        pa.cover_g -= grazed;
        pa.eaten_g += grazed;
        let mut short = want - grazed;
        let mut why = String::new();
        // Hay: a bale put out when the rack runs out; a load bought when
        // the store does.
        while short > 0 && self.sheep.flocks[fl].rack_g < short {
            let f = &self.sheep.flocks[fl];
            if f.hay_kg >= BALE_KG {
                self.sheep.flocks[fl].hay_kg -= BALE_KG;
                self.sheep.flocks[fl].rack_g += BALE_KG * HAY_DM_PML;
                self.transfer(
                    Ledger::Hay,
                    Account::HayLoft(farm),
                    Account::External,
                    BALE_KG,
                    "a bale put out for the flock",
                    None,
                );
                continue;
            }
            // The hay merchant's lorry cannot come over a shut county road.
            if let Some(w) = self.road_shut_why() {
                why = format!("no hay can come: {w}");
                break;
            }
            let bill = HAY_LOAD_KG * HAY_P_PER_T / 1000;
            match self.farm_pays(farm, bill, "a tonne of hay") {
                Ok(paid) => {
                    self.gateway_hay(farm, HAY_LOAD_KG, paid);
                    self.sheep.flocks[fl].hay_kg += HAY_LOAD_KG;
                    self.sheep.flocks[fl].hay_bought_kg += HAY_LOAD_KG;
                    self.transfer(
                        Ledger::Hay,
                        Account::External,
                        Account::HayLoft(farm),
                        HAY_LOAD_KG,
                        "hay bought",
                        None,
                    );
                }
                Err(e) => {
                    why = e;
                    break;
                }
            }
        }
        let f = &mut self.sheep.flocks[fl];
        let hay = short.min(f.rack_g);
        f.rack_g -= hay;
        f.hay_fed_g += hay;
        f.grazed_g += grazed;
        short -= hay;
        f.short_g += short;
        let was = f.fed_pml;
        f.fed_pml = if want > 0 {
            (want - short) * 1000 / want
        } else {
            1000
        };
        let fed = f.fed_pml;
        if fed < 1000 && was == 1000 {
            let text = if why.is_empty() {
                "the flock is going short".to_string()
            } else {
                format!("the flock is going short: no grass left and {why}")
            };
            self.sheep_note(farm, text);
        } else if fed == 1000 && was < 1000 {
            self.sheep_note(farm, "the flock is fed in full again".into());
        }
        // The lambs grow.
        for i in 0..self.sheep.sheep.len() {
            let s = &self.sheep.sheep[i];
            if s.farm != farm || !s.alive() || s.kind != Kind::Lamb {
                continue;
            }
            let rate = if s.age_days(t) < WEAN_DAYS {
                MILK_G_DAY
            } else {
                GRASS_G_DAY
            };
            self.sheep.sheep[i].weight_g += rate * CROP_DAYS * fed / 48_000;
        }
    }

    /// The flock's year: the morning round, the rams, the scan.
    fn flock_calendar(&mut self, fl: usize, t: Tick) {
        let farm = self.sheep.flocks[fl].farm;
        let day = day_of(t);
        let (doy, year, tod) = (day_of_year(day), year_of(day), time_of_day(t));
        if tod == MORNING {
            self.morning_round(fl, t);
        }
        // With the gateway contract (T-25) the market days wait for the
        // haulier: over a shut county road they happen once it opens.
        let haulier = self.road_shut_why().is_none();
        let market_day = |d: u64| {
            if self.gateway.on {
                doy >= d && haulier
            } else {
                doy == d
            }
        };
        let (cull_day, store_day) = (market_day(CULL_DOY), market_day(STORE_DOY));
        let f = &self.sheep.flocks[fl];
        if cull_day && tod >= MORNING && f.cull_year < year && f.on.is_some() {
            self.sheep.flocks[fl].cull_year = year;
            self.september(fl);
        }
        let f = &self.sheep.flocks[fl];
        if doy == TUP_DOY && tod >= MORNING && f.tup_year < year {
            self.sheep.flocks[fl].tup_year = year;
            self.rams_in(fl, t);
        }
        let f = &self.sheep.flocks[fl];
        if store_day && tod >= MORNING && f.store_year < year {
            self.sheep.flocks[fl].store_year = year;
            let lambs: Vec<usize> = self
                .sheep
                .alive_at(farm)
                .filter(|s| s.kind == Kind::Lamb && s.age_days(t) >= WEAN_DAYS)
                .map(|s| s.id as usize)
                .collect();
            self.sell_lambs(farm, &lambs, "sold as stores");
        }
        let f = &self.sheep.flocks[fl];
        if let Some(r) = f.rams_in {
            if !f.scanned && t >= r + span(SCAN_DAYS) && haulier {
                self.sheep.flocks[fl].scanned = true;
                self.scan(fl, r);
            }
        }
    }

    /// Each morning: the lambing since yesterday, any found dead, the
    /// lambs that are fit sold.
    fn morning_round(&mut self, fl: usize, t: Tick) {
        let farm = self.sheep.flocks[fl].farm;
        let f = &mut self.sheep.flocks[fl];
        if f.day_lambed > 0 {
            let text = format!(
                "lambing: {} ewes lambed since yesterday morning, {} lambs born, {} died",
                f.day_lambed, f.day_born, f.day_lost
            );
            f.day_lambed = 0;
            f.day_born = 0;
            f.day_lost = 0;
            self.sheep_note(farm, text);
        }
        // Found dead.
        let day = day_of(t);
        let adults: Vec<usize> = self
            .sheep
            .alive_at(farm)
            .filter(|s| s.kind != Kind::Lamb)
            .map(|s| s.id as usize)
            .collect();
        for id in adults {
            let mut rng = SimRng::stream(self.seed, "sheep death", (day << 32) | id as u64);
            if rng.below(1_000_000) >= DEATH_PPM_DAY {
                continue;
            }
            let label = self.sheep.sheep[id].label();
            self.sheep_goes(id, Fate::Died, "found dead", 0);
            let mut text = format!("{label} found dead");
            // Her lambs: on milk powder if young.
            let orphans: Vec<usize> = self
                .sheep
                .alive_at(farm)
                .filter(|s| s.dam == Some(id as u32) && s.age_days(t) < MILK_DAYS)
                .map(|s| s.id as usize)
                .collect();
            if !orphans.is_empty() {
                let bill = MILK_P * orphans.len() as i64;
                match self.farm_pays(farm, bill, "milk powder for orphan lambs") {
                    Ok(_) => {
                        for o in &orphans {
                            self.sheep.sheep[*o].orphan = true;
                        }
                        text.push_str(&format!(
                            "; her {} lambs reared on milk powder",
                            orphans.len()
                        ));
                    }
                    Err(e) => {
                        for o in orphans {
                            self.sheep_goes(o, Fate::Died, "orphaned, not reared", 0);
                        }
                        text.push_str(&format!("; her lambs died ({e})"));
                    }
                }
            }
            self.sheep_note(farm, text);
        }
        // Lambs fit for sale.
        let fit: Vec<usize> = self
            .sheep
            .alive_at(farm)
            .filter(|s| s.kind == Kind::Lamb && s.age_days(t) >= WEAN_DAYS && s.weight_g >= SALE_G)
            .map(|s| s.id as usize)
            .collect();
        // Over a shut county road they stay on the farm (T-25).
        if let Some(why) = self.road_shut_why() {
            if !fit.is_empty() {
                let n = fit.len();
                self.sheep_note(
                    farm,
                    format!(
                        "{n} lamb{} fit for sale wait for the haulier: {why}",
                        if n == 1 { "" } else { "s" }
                    ),
                );
            }
            return;
        }
        self.sell_lambs(farm, &fit, "sold fit");
    }

    fn sell_lambs(&mut self, farm: PlaceId, lambs: &[usize], why: &str) {
        if lambs.is_empty() {
            return;
        }
        let mut total = 0;
        let mut kg = 0;
        for &id in lambs {
            let w = self.sheep.sheep[id].weight_g;
            let p = w * LAMB_P_PER_KG / 1000;
            let got = self.farm_paid(farm, p, "lambs sold");
            self.sheep_goes(id, Fate::Sold, why, got);
            total += got;
            kg += w;
        }
        let n = lambs.len() as i64;
        let what = format!("{n} lamb{} {why}", if n == 1 { "" } else { "s" });
        self.gateway_sheep(farm, false, n as u32, kg, total, &what);
        let text = format!(
            "{}{n} lamb{} {why} (average {:.1} kg live) for {}",
            if why == "sold as stores" {
                "the last "
            } else {
                ""
            },
            if n == 1 { "" } else { "s" },
            kg as f64 / n as f64 / 1000.0,
            self.money_of_day(total)
        );
        self.sheep_note(farm, text);
    }

    /// September: cull ewes and old rams sold, shearlings bought in.
    fn september(&mut self, fl: usize) {
        let t = self.tick;
        let farm = self.sheep.flocks[fl].farm;
        let old: Vec<usize> = self
            .sheep
            .alive_at(farm)
            .filter(|s| {
                (s.kind == Kind::Ewe && s.years(t) >= CULL_YEARS)
                    || (s.kind == Kind::Ram && s.years(t) >= RAM_YEARS)
            })
            .map(|s| s.id as usize)
            .collect();
        let mut got = 0;
        let kg: i64 = old.iter().map(|&i| self.sheep.sheep[i].weight_g).sum();
        for &id in &old {
            let p = self.farm_paid(farm, CULL_P, "cull sheep sold");
            self.sheep_goes(id, Fate::Sold, "sold as a cull", p);
            got += p;
        }
        if !old.is_empty() {
            let what = format!(
                "{} cull{}",
                old.len(),
                if old.len() == 1 { "" } else { "s" }
            );
            self.gateway_sheep(farm, false, old.len() as u32, kg, got, &what);
            self.sheep_note(
                farm,
                format!(
                    "{} cull{} sold for {}",
                    old.len(),
                    if old.len() == 1 { "" } else { "s" },
                    self.money_of_day(got)
                ),
            );
        }
        self.replace(fl);
    }

    /// Shearlings (and rams) bought to bring the flock back to its size.
    fn replace(&mut self, fl: usize) {
        let t = self.tick;
        let farm = self.sheep.flocks[fl].farm;
        let want = self.sheep.flocks[fl].ewes_wanted;
        let ewes = self.sheep.count(farm, Kind::Ewe) as u32;
        let rams = self
            .sheep
            .alive_at(farm)
            .filter(|s| s.kind == Kind::Ram && s.years(t) < RAM_YEARS)
            .count() as u32;
        let need_e = want.saturating_sub(ewes);
        let need_r = want.div_ceil(EWES_PER_RAM).saturating_sub(rams);
        let (mut be, mut br) = (0, 0);
        let mut why = String::new();
        let mut paid = 0;
        for k in 0..need_e + need_r {
            let (kind, p) = if k < need_r {
                (Kind::Ram, RAM_P)
            } else {
                (Kind::Ewe, SHEARLING_P)
            };
            let what = if kind == Kind::Ram {
                "a ram"
            } else {
                "a shearling ewe"
            };
            match self.farm_pays(farm, p, what) {
                Ok(x) => {
                    paid += x;
                    self.buy_sheep(fl, kind, x);
                    if kind == Kind::Ram {
                        br += 1;
                    } else {
                        be += 1;
                    }
                }
                Err(e) => {
                    why = e;
                    break;
                }
            }
        }
        if be + br > 0 {
            let what = format!(
                "{be} shearling ewe{}{}",
                if be == 1 { "" } else { "s" },
                rams_text(br)
            );
            self.gateway_sheep(
                farm,
                true,
                be + br,
                be as i64 * EWE_G + br as i64 * RAM_G,
                paid,
                &what,
            );
            self.sheep_note(
                farm,
                format!(
                    "bought in {be} shearling ewe{}{} for {}",
                    if be == 1 { "" } else { "s" },
                    rams_text(br),
                    self.money_of_day(paid)
                ),
            );
        }
        if !why.is_empty() {
            self.sheep_note(farm, format!("flock short of its size: {why}"));
        }
    }

    /// October: the rams go in; each ewe conceives on a day of their time
    /// in, or not.
    fn rams_in(&mut self, fl: usize, t: Tick) {
        let farm = self.sheep.flocks[fl].farm;
        let year = year_of(day_of(t));
        let rams = self.sheep.count(farm, Kind::Ram);
        if rams == 0 {
            if self.sheep.count(farm, Kind::Ewe) > 0 {
                self.sheep_note(
                    farm,
                    "no ram: the ewes are not put to the tup this year".into(),
                );
            }
            return;
        }
        let ewes: Vec<usize> = self
            .sheep
            .alive_at(farm)
            .filter(|s| s.kind == Kind::Ewe && s.years(t) >= 1 && s.due.is_none())
            .map(|s| s.id as usize)
            .collect();
        if ewes.is_empty() {
            self.sheep_note(farm, "no ewes old enough for the ram this year".into());
            return;
        }
        let window = span(TUP_DAYS);
        for &id in &ewes {
            let mut rng = SimRng::stream(self.seed, "tup", (year << 32) | id as u64);
            let s = &mut self.sheep.sheep[id];
            s.tupped = Some(t);
            s.conceived = None;
            s.litter = 0;
            if rng.below(100) < 5 {
                continue;
            }
            let c = t + rng.below(window);
            let r = rng.below(95);
            s.litter = if r < 25 {
                1
            } else if r < 83 {
                2
            } else {
                3
            };
            s.conceived = Some(c);
            s.due = Some(c + span(GESTATION_DAYS));
        }
        let f = &mut self.sheep.flocks[fl];
        f.rams_in = Some(t);
        f.scanned = false;
        self.sheep_note(
            farm,
            format!(
                "the ram{} went in with {} ewes",
                if rams == 1 { "" } else { "s" },
                ewes.len()
            ),
        );
    }

    /// Scanning: the lambs each ewe carries counted; barren ewes sold.
    fn scan(&mut self, fl: usize, rams_in: Tick) {
        let farm = self.sheep.flocks[fl].farm;
        let tupped: Vec<usize> = self
            .sheep
            .alive_at(farm)
            .filter(|s| s.kind == Kind::Ewe && s.tupped == Some(rams_in))
            .map(|s| s.id as usize)
            .collect();
        let lambs: u32 = tupped.iter().map(|&i| self.sheep.sheep[i].litter).sum();
        let barren: Vec<usize> = tupped
            .iter()
            .copied()
            .filter(|&i| self.sheep.sheep[i].conceived.is_none())
            .collect();
        let mut got = 0;
        let kg: i64 = barren.iter().map(|&i| self.sheep.sheep[i].weight_g).sum();
        for &id in &barren {
            let p = self.farm_paid(farm, CULL_P, "barren ewe sold");
            self.sheep_goes(id, Fate::Sold, "barren at scanning", p);
            got += p;
        }
        if !barren.is_empty() {
            let what = format!(
                "{} barren ewe{}",
                barren.len(),
                if barren.len() == 1 { "" } else { "s" }
            );
            self.gateway_sheep(farm, false, barren.len() as u32, kg, got, &what);
        }
        let pct = lambs as usize * 100 / tupped.len().max(1);
        self.sheep_note(
            farm,
            format!(
                "scanned: {} ewes carrying {lambs} lambs ({pct}%); {}",
                tupped.len(),
                if barren.is_empty() {
                    "none barren".to_string()
                } else {
                    format!(
                        "{} barren sold for {}",
                        barren.len(),
                        self.money_of_day(got)
                    )
                }
            ),
        );
    }

    /// Ewes due by now lamb.
    fn flock_lambs(&mut self, fl: usize, t: Tick) {
        let farm = self.sheep.flocks[fl].farm;
        let due: Vec<usize> = self
            .sheep
            .alive_at(farm)
            .filter(|s| s.kind == Kind::Ewe && s.due.is_some_and(|d| d <= t))
            .map(|s| s.id as usize)
            .collect();
        if due.is_empty() {
            return;
        }
        let (temp, _, sky) = self.field_weather(t);
        let cold_wet = temp < GRASS_MIN_DC && sky.wet() || sky == Sky::Snow;
        for ewe in due {
            let n = self.sheep.sheep[ewe].litter;
            let born_at = self.sheep.sheep[ewe].due.expect("due");
            let base = match n {
                1 => 7,
                2 => 10,
                _ => 18,
            } + if cold_wet { 5 } else { 0 };
            let mut lost = 0;
            for _ in 0..n {
                let id = self.sheep.sheep.len() as u32;
                let mut rng = SimRng::stream(self.seed, "lamb", id as u64);
                let female = rng.below(2) == 0;
                let dies = rng.below(100) < base;
                let mut lamb = Sheep::new(id, farm, Kind::Lamb, female, born_at as i64, BIRTH_G);
                lamb.dam = Some(ewe as u32);
                self.sheep.sheep.push(lamb);
                self.sheep.flocks[fl].born += 1;
                let label = self.sheep.sheep[id as usize].label();
                self.transfer(
                    Ledger::Sheep,
                    Account::External,
                    Account::Fold(farm),
                    1,
                    &format!("born: {label}"),
                    None,
                );
                if dies {
                    lost += 1;
                    let why = if cold_wet {
                        "died at birth (cold and wet)"
                    } else {
                        "died at birth"
                    };
                    self.sheep_goes(id as usize, Fate::Died, why, 0);
                }
            }
            let s = &mut self.sheep.sheep[ewe];
            s.lambed = Some(born_at);
            s.due = None;
            s.conceived = None;
            s.litter = 0;
            let f = &mut self.sheep.flocks[fl];
            f.day_lambed += 1;
            f.day_born += n;
            f.day_lost += lost;
        }
    }

    // ------------------------------------------------------------ the work

    /// Is it lambing time at a farm: a ewe due within two weeks, or a lamb
    /// under a week old?
    pub fn lambing_time(&self, farm: PlaceId, t: Tick) -> bool {
        self.sheep.alive_at(farm).any(|s| {
            (s.kind == Kind::Ewe && s.due.is_some_and(|d| d <= t + span(14)))
                || (s.kind == Kind::Lamb && s.age_days(t) < 7)
        })
    }

    /// The flock's work this half hour: jobs under way go on; a move or a
    /// look round started if one is wanted and someone is free.
    fn flock_work(&mut self, t: Tick) {
        // Jobs under way.
        let mut i = 0;
        while i < self.sheep.errands.len() {
            if self.errand_goes_on(i, t) {
                i += 1;
            }
        }
        if crate::weather::dark_at(t) {
            return;
        }
        for fl in 0..self.sheep.flocks.len() {
            let farm = self.sheep.flocks[fl].farm;
            if self.sheep.errand_of(farm).is_some() {
                continue;
            }
            let Some(on) = self.sheep.flocks[fl].on else {
                continue;
            };
            if self.sheep.alive_at(farm).next().is_none() {
                continue;
            }
            let (to, why) = match self.move_wanted(fl) {
                Some(m) => (Some(m.0), m.1),
                None => (None, String::new()),
            };
            let look = {
                let f = &self.sheep.flocks[fl];
                let today = day_of(t) > day_of(f.last_look) || f.looks == 0;
                today || (self.lambing_time(farm, t) && t >= f.last_look + LAMBING_LOOK)
            };
            if to.is_none() && !look {
                continue;
            }
            let Some((rid, base)) = self.flock_hand(farm, t) else {
                self.sheep.flocks[fl].waiting = format!(
                    "nobody free at {} to {}",
                    self.place(farm).name,
                    if to.is_some() {
                        "move the flock"
                    } else {
                        "look round the flock"
                    }
                );
                continue;
            };
            let place = self.farm.fields[on as usize].place;
            match self.start_walk(rid, base, place, Purpose::FarmWork, &[]) {
                Ok(()) => {
                    self.farm.trips += 1;
                    self.sheep.flocks[fl].waiting.clear();
                    self.sheep.errands.push(Errand {
                        farm,
                        base,
                        shepherd: rid,
                        moving: to.is_some(),
                        from: on,
                        to: to.unwrap_or(on),
                        leg: Leg::Out,
                        since: t,
                        started: t,
                        why,
                    });
                }
                Err(_) => {
                    self.sheep.flocks[fl].waiting =
                        format!("no way from {} to the flock", self.place(base).name);
                }
            }
        }
    }

    /// Who can go out to a farm's flock now, and from where: a hand on
    /// shift in the farmyard; on a day nobody works, the farmer from home
    /// (stock are looked at every day), between eight and four.
    fn flock_hand(&self, farm: PlaceId, t: Tick) -> Option<(ResidentId, PlaceId)> {
        if let Some(rid) = self.free_hands(farm).into_iter().next() {
            return Some((rid, farm));
        }
        let wd = crate::daily::weekday(t / TICKS_PER_DAY + 1);
        let jobs = self.jobs_at(farm);
        if jobs.iter().any(|j| self.jobs[j.index()].works_on(wd)) {
            return None;
        }
        let tod = time_of_day(t);
        if !(8 * HOUR..16 * HOUR).contains(&tod) {
            return None;
        }
        let j = jobs.first()?;
        let rid = self.jobs[j.index()].holder?;
        let r = self.resident(rid);
        // At home, and not setting off anywhere within the hour and a half
        // a look round takes at most.
        let next = r
            .plan
            .get(r.plan_idx as usize)
            .map(|a| a.depart_at)
            .unwrap_or(Tick::MAX);
        (r.state == ResState::At(r.home) && next > t + 3 * HOUR / 2).then_some((rid, r.home))
    }

    /// Should flock `fl` move, and where to (the field, and why)?
    fn move_wanted(&self, fl: usize) -> Option<(u32, String)> {
        let f = &self.sheep.flocks[fl];
        let on = f.on?;
        let here = self.sheep.pasture_of(on as usize)?;
        let flooded =
            |field: u32| self.water.harm && !self.farm.fields[field as usize].under.is_empty();
        let cover = self.cover_kg_ha(here);
        let mut best: Option<(i64, u32)> = None;
        for (p, pa) in self.sheep.pastures.iter().enumerate() {
            if pa.field == on
                || self.farm.fields[pa.field as usize].farm != f.farm
                || flooded(pa.field)
            {
                continue;
            }
            let c = self.cover_kg_ha(p);
            if best.is_none_or(|b| c > b.0) {
                best = Some((c, pa.field));
            }
        }
        if let Some(to) = f.move_to {
            if to != on && self.sheep.is_pasture(to as usize) && !flooded(to) {
                return Some((to, "the farm was told to".into()));
            }
        }
        let (c, to) = best?;
        if flooded(on) {
            return Some((to, "flood water on the pasture".into()));
        }
        if cover <= FLOOR_KG_HA + 50 && c >= MOVE_AT_KG_HA + 100 {
            return Some((
                to,
                format!(
                    "grazed out; {} has {}",
                    self.farm.fields[to as usize].name,
                    fmt_kg(c)
                ),
            ));
        }
        if cover < MOVE_AT_KG_HA && c >= MOVE_TO_KG_HA {
            return Some((
                to,
                format!(
                    "grazed down to {} kg DM/ha; {} has {}",
                    fmt_kg(cover),
                    self.farm.fields[to as usize].name,
                    fmt_kg(c)
                ),
            ));
        }
        None
    }

    /// Errand `i` at the half hour. Returns false if it ended (and is
    /// gone).
    fn errand_goes_on(&mut self, i: usize, t: Tick) -> bool {
        let e = self.sheep.errands[i].clone();
        let from = self.farm.fields[e.from as usize].place;
        let to = self.farm.fields[e.to as usize].place;
        let state = self.resident(e.shepherd).state.clone();
        match (e.leg, &state) {
            (Leg::Out, ResState::Walking(trip)) if trip.to == from => true,
            (Leg::Back, ResState::Walking(trip)) if trip.to == e.base => true,
            // The flock goes with them wherever they walk.
            (Leg::Driving, ResState::Walking(_)) => true,
            (Leg::There, ResState::At(p)) if *p == from => {
                if !e.moving {
                    if t < e.since + LOOK_TIME {
                        return true;
                    }
                    return self.errand_home(i, from, true, "looked round");
                }
                // Gathered: drive them to the other pasture.
                match self.start_walk(e.shepherd, from, to, Purpose::FarmWork, &[]) {
                    Ok(()) => {
                        self.farm.trips += 1;
                        let fl = self.sheep.flock_of(e.farm).expect("flock");
                        self.sheep.flocks[fl].on = None;
                        let er = &mut self.sheep.errands[i];
                        er.leg = Leg::Driving;
                        er.since = t;
                        true
                    }
                    Err(f) => {
                        let why = match f {
                            crate::geo::RouteFail::Closed { closed_edges } => self
                                .flooded_reason(&closed_edges, crate::geo::Mode::Walk)
                                .unwrap_or_else(|| "the way is closed".into()),
                            crate::geo::RouteFail::NoConnection => "there is no way there".into(),
                        };
                        let note = format!(
                            "could not move the flock to {}: {why}",
                            self.farm.fields[e.to as usize].name
                        );
                        self.errand_home(i, from, false, &note)
                    }
                }
            }
            (Leg::Penned, ResState::At(p)) => {
                let p = *p;
                self.errand_home(i, p, true, "moved the flock")
            }
            (Leg::Driving, _) => {
                // Stopped somewhere that is not a pasture of theirs (or
                // could not go on): the flock stays with them.
                true
            }
            _ => {
                self.errand_ends(i, false, "the worker went off to other things");
                false
            }
        }
    }

    /// The worker on errand `i` walks back from `here`: Back, or the
    /// errand ends where they are if they cannot.
    fn errand_home(&mut self, i: usize, here: PlaceId, done: bool, note: &str) -> bool {
        let e = self.sheep.errands[i].clone();
        if e.shepherd.index() < self.residents.len()
            && self
                .start_walk(e.shepherd, here, e.base, Purpose::FarmWork, &[])
                .is_ok()
        {
            self.farm.trips += 1;
            let er = &mut self.sheep.errands[i];
            er.leg = Leg::Back;
            er.since = self.tick;
            if !done {
                er.why = format!("failed: {note}");
            } else if er.why.is_empty() || !er.moving {
                er.why = note.to_string();
            }
            if !done {
                let farm = e.farm;
                self.sheep_note(farm, note.to_string());
            }
            return true;
        }
        self.errand_ends(i, done, note);
        false
    }

    fn errand_ends(&mut self, i: usize, done: bool, note: &str) {
        let t = self.tick;
        let e = self.sheep.errands.remove(i);
        let ok = done && !e.why.starts_with("failed");
        let note = if e.why.is_empty() {
            note.to_string()
        } else {
            e.why.clone()
        };
        // The log opened when they reached the flock; else a new line.
        if let Some(l) = self
            .sheep
            .log
            .iter_mut()
            .rev()
            .find(|l| l.shepherd == e.shepherd && l.ended == 0)
        {
            l.ended = t;
            l.done = ok;
            l.note = note;
            return;
        }
        self.sheep.log.push(ErrandLog {
            farm: e.farm,
            base: e.base,
            shepherd: e.shepherd,
            moving: e.moving,
            from: e.from,
            to: e.to,
            started: e.started,
            drove: 0,
            penned: 0,
            ended: t,
            done: false,
            note,
        });
    }

    /// `rid` reached `to` on farm work: their errand with the flock moves
    /// on.
    pub(crate) fn flock_arrived(&mut self, rid: ResidentId, to: PlaceId) {
        let Some(i) = self.sheep.errands.iter().position(|e| e.shepherd == rid) else {
            return;
        };
        let t = self.tick;
        let e = self.sheep.errands[i].clone();
        let from = self.farm.fields[e.from as usize].place;
        let fl = self.sheep.flock_of(e.farm).expect("flock");
        match e.leg {
            Leg::Out if to == from => {
                let er = &mut self.sheep.errands[i];
                er.leg = Leg::There;
                er.since = t;
                // Opened in the log when they reach the flock.
                self.sheep.log.push(ErrandLog {
                    farm: e.farm,
                    base: e.base,
                    shepherd: rid,
                    moving: e.moving,
                    from: e.from,
                    to: e.to,
                    started: e.started,
                    drove: 0,
                    penned: 0,
                    ended: 0,
                    done: false,
                    note: String::new(),
                });
                let f = &mut self.sheep.flocks[fl];
                f.last_look = t;
                f.looks += 1;
                self.residents[rid.index()].last_note = if e.moving {
                    "gathering the flock".into()
                } else {
                    "looking round the flock".into()
                };
            }
            Leg::Driving => {
                // The flock goes in wherever they reach one of the farm's
                // pastures (the one meant, or back where they set off if
                // they were turned back).
                let Some(field) = self.farm.field_at(to) else {
                    return;
                };
                if self.farm.fields[field].farm != e.farm || !self.sheep.is_pasture(field) {
                    return;
                }
                let f = &mut self.sheep.flocks[fl];
                f.on = Some(field as u32);
                if field as u32 != e.from {
                    f.moves += 1;
                }
                if f.move_to == Some(field as u32) {
                    f.move_to = None;
                }
                let er = &mut self.sheep.errands[i];
                er.leg = Leg::Penned;
                er.since = t;
                if let Some(l) = self
                    .sheep
                    .log
                    .iter_mut()
                    .rev()
                    .find(|l| l.shepherd == rid && l.ended == 0)
                {
                    l.drove = e.since;
                    l.penned = t;
                    l.to = field as u32;
                }
                let (a, b) = (
                    self.farm.fields[e.from as usize].name.clone(),
                    self.farm.fields[field].name.clone(),
                );
                let who = self.resident(rid).name.clone();
                let text = if field as u32 == e.to {
                    format!("{who} moved the flock from {a} to {b} ({})", e.why)
                } else {
                    format!("{who} brought the flock back to {b}: the way to the other pasture was closed")
                };
                self.sheep_note(e.farm, text);
            }
            Leg::Back if to == e.base => {
                self.errand_ends(i, true, "");
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------ telling

    /// A pasture in a line.
    pub fn pasture_line(&self, field: usize) -> Option<String> {
        let p = self.sheep.pasture_of(field)?;
        let f = &self.farm.fields[field];
        let mut s = format!(
            "{} ({}): pasture, {} kg DM/ha of grass",
            f.name,
            fmt_ha(f.area_m2),
            fmt_kg(self.cover_kg_ha(p))
        );
        if let Some(fl) = self.sheep.flock_of(f.farm) {
            if self.sheep.flocks[fl].on == Some(field as u32) {
                s.push_str("; the flock is here");
            }
        }
        if !f.under.is_empty() {
            s.push_str("; flood water on it");
        }
        Some(s)
    }

    /// The flocks, a line each, then their last news.
    pub fn flock_lines(&self) -> Vec<String> {
        let t = self.tick;
        let mut v = Vec::new();
        for f in &self.sheep.flocks {
            let farm = f.farm;
            if self.place(farm).kind == PlaceKind::Gone {
                v.push(format!(
                    "Flock ({}): sold up as the farm came down",
                    self.place(farm).name
                ));
                continue;
            }
            let (e, r, l) = (
                self.sheep.count(farm, Kind::Ewe),
                self.sheep.count(farm, Kind::Ram),
                self.sheep.count(farm, Kind::Lamb),
            );
            let inlamb = self
                .sheep
                .alive_at(farm)
                .filter(|s| s.conceived.is_some_and(|c| c <= t))
                .count();
            let mut s = format!(
                "Flock ({}): {e} ewe{}, {r} ram{}, {l} lamb{}",
                self.place(farm).name,
                if e == 1 { "" } else { "s" },
                if r == 1 { "" } else { "s" },
                if l == 1 { "" } else { "s" }
            );
            if inlamb > 0 {
                s.push_str(&format!(
                    "; {inlamb} ewe{} in lamb",
                    if inlamb == 1 { "" } else { "s" }
                ));
            }
            match (f.on, self.sheep.driver_of(farm)) {
                (Some(on), _) => s.push_str(&format!(" on {}", self.farm.fields[on as usize].name)),
                (None, Some(rid)) => {
                    s.push_str(&format!(", on the road with {}", self.resident(rid).name))
                }
                _ => {}
            }
            if f.fed_pml < 1000 {
                s.push_str(&format!("; fed {}% of what they need", f.fed_pml / 10));
            }
            s.push_str(&format!("; {} kg of hay in store", fmt_kg(f.hay_kg)));
            if !f.waiting.is_empty() {
                s.push_str(&format!("; waiting: {}", f.waiting));
            }
            v.push(s);
        }
        for n in self.sheep.notes.iter().rev().take(3) {
            v.push(format!("{}: {}", self.when(n.t), n.text));
        }
        v
    }

    pub(crate) fn sheep_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        let t = self.tick;
        for p in &self.sheep.pastures {
            if p.grown_g - p.eaten_g - p.died_g != p.cover_g {
                v.push(format!("pasture {} grass not conserved", p.field));
            }
            if p.cover_g < 0 {
                v.push(format!("pasture {} grass below nothing", p.field));
            }
            match self.farm.fields.get(p.field as usize) {
                Some(f) if f.has_crop() || f.done_m2 > 0 => {
                    v.push(format!("{} is pasture with a crop", f.name))
                }
                None => v.push(format!("pasture {} has no field", p.field)),
                _ => {}
            }
        }
        for f in &self.sheep.flocks {
            let alive = self.sheep.alive_at(f.farm).count() as i64;
            let tally = f.bought as i64 + f.born as i64 - f.sold as i64 - f.died as i64;
            if alive != tally {
                v.push(format!(
                    "flock at {}: {alive} alive but {tally} bought and born less sold and died",
                    f.farm
                ));
            }
            match f.on {
                Some(on) if !self.sheep.is_pasture(on as usize) => v.push(format!(
                    "flock at {} on a field that is not pasture",
                    f.farm
                )),
                Some(_) if self.sheep.driver_of(f.farm).is_some() => {
                    v.push(format!("flock at {} both in and on the road", f.farm))
                }
                None if self.sheep.driver_of(f.farm).is_none()
                    && self.place(f.farm).kind != PlaceKind::Gone =>
                {
                    v.push(format!("flock at {} nowhere", f.farm))
                }
                _ => {}
            }
            if f.hay_kg < 0 || f.rack_g < 0 {
                v.push(format!("flock at {} hay below nothing", f.farm));
            }
        }
        for (i, s) in self.sheep.sheep.iter().enumerate() {
            if s.id as usize != i {
                v.push(format!("sheep {i} numbered {}", s.id));
            }
            if s.dam.is_some_and(|d| d >= s.id) {
                v.push(format!("{} born before its mother", s.label()));
            }
            if s.alive() && s.born > t as i64 {
                v.push(format!("{} not born yet", s.label()));
            }
            if self.sheep.flock_of(s.farm).is_none() {
                v.push(format!("{} has no flock", s.label()));
            }
        }
        v
    }
}

fn rams_text(n: u32) -> String {
    match n {
        0 => String::new(),
        1 => " and a ram".into(),
        n => format!(" and {n} rams"),
    }
}

#[cfg(test)]
#[path = "sheep_tests.rs"]
mod tests;
