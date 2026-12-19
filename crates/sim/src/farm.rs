//! Farms, fields and winter wheat (SYS-12 part 1; T-09 part 3).
//!
//! **Fields.** The player draws a field as a polygon of 3 to 12 corners and
//! names the farmyard that works it. It must not cover a building, another
//! field or the brook, and roads keep 2 m outside it (room for the hedge);
//! public footpaths may cross it. Its gate goes where it comes nearest a
//! road, lane or yard (within 25 m), with a short track out to it. The
//! field is a place of its own (its gate), a second unit of the farmyard's
//! building, so workers walk to it like anywhere else.
//!
//! **The crop.** Every field grows winter wheat. The villager year's 28
//! days stand for the real year's 365, so the crop lives about 13 days for
//! each of the village's: its clock is thermal time (degrees above 0 °C
//! added up, AHDB's measure), counted from the village's own weather every
//! half hour, thirteen-fold.
//!
//! - **Sowing** opens in mid September (autumn day 2) and runs to the end
//!   of February (AHDB: the latest safe sowing dates for some varieties).
//!   Drilled by early November, it loses nothing; later costs 3% of the
//!   yield for each village day (about a fortnight), a game choice (AHDB:
//!   late sown wheat still gives "respectable yields" in January).
//! - **It comes up** after 150 °C days (AHDB wheat growth guide).
//! - **It flowers and ripens** by development time: thermal time weighted
//!   by the square of daylength over twelve hours (long days hurry wheat
//!   on, so a crop sown late catches up), set so that a crop sown at the
//!   start of October in usual weather flowers in mid June and is ripe in
//!   early August, and one sown in January about a fortnight later.
//! - **The yield** could be 8.5 t/ha (UK wheat yields 7 to 9 t/ha in recent
//!   years, DEFRA). It loses (game choices, per mille of that): 3 for every
//!   half hour the ground is waterlogged while it grows, 1 for every half
//!   hour the ground is dry while the grain fills (10% at most: the dry
//!   summers of 2018 and 2025 cost UK wheat 6% and about 10%), 2 for every
//!   half hour of rain on it once ripe, and late sowing as above.
//! - **Water standing on it** (with flood harm on) kills the crop where it
//!   stands after four days, two in warm weather (UMN Extension: wheat can
//!   probably take three to four days of flooding; heat hastens the
//!   damage), counted on 10 m squares of the field.
//!
//! **The work.** Every half hour the farm looks at each field: sowing in
//! the window, harvest once ripe. The ground must allow it: daylight, no
//! rain or snow falling, no snow lying, the ground holding no more water
//! than it can (the surplus drained and the drying begun: Cotswold brash
//! drains freely), and no flood water standing on it. Workers
//! on shift in the farmyard with an hour or more of it left walk out to the
//! field (two at most: a tractor and drill each, or the combine and a
//! trailer) and work there; when it stops (done, dark, rain) they walk
//! back, and at the end of their shift they go home from wherever they
//! are. A worker drills 1.5 ha an hour (cultivating as they go); the
//! combine cuts 1.25 ha an hour for each of the two (stopping to empty
//! when alone). Every square metre sown or cut is credited only for the
//! time a worker was there.
//!
//! **The money and the grain.** Seed, fertiliser and sprays (£600/ha, AHDB:
//! seed £74, nitrogen £366 in 2022, crop protection £205) are bought from
//! the merchant when sowing starts. The grain goes into the farm's store
//! as it is cut (the grain ledger, in kg) and is sold to the merchant in
//! the towns when the field is finished, at £205/t (AHDB, 12 October 2026:
//! feed wheat for November 2026 at £206/t, £217.50 delivered to
//! Avonmouth). A farm runs on its bank overdraft (up to £20,000) between
//! harvests, and pays no business rates (agricultural land and buildings
//! are exempt).

use crate::model::*;
use crate::weather::{ground_label, Sky};
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{day_of, fmt_clock, time_of_day, TICKS_PER_DAY, TICKS_PER_HOUR};
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, PosMm, Tick};
use ec_sim_folk::life::{birthday_label, day_of_year, year_of, YEAR_DAYS};

const HOUR: Tick = TICKS_PER_HOUR;

/// The fields are worked out every half hour, with the weather.
pub const STEP: Tick = crate::weather::STEP;
/// Real days the crop lives for each village day (365 / 28).
pub const CROP_DAYS: i64 = 13;
/// One degree-day of thermal time, in the units kept: tenths of a degree
/// for half an hour, times [`CROP_DAYS`] (a half hour counted 13-fold).
pub const CD: i64 = 10 * 48;
/// Sowing opens on this day of the villager year (autumn day 2, mid
/// September) ...
pub const SOW_FROM: u64 = 15;
/// ... costs nothing up to the end of this one (early November) ...
pub const SOW_LATE: u64 = 18;
/// ... and closes at the end of this one (the end of February).
pub const SOW_UNTIL: u64 = 27;
/// Yield lost for each village day sown after [`SOW_LATE`], per mille.
pub const LATE_PML: i64 = 30;
/// Thermal time from sowing to coming up, °C days.
pub const EMERGE_CD: i64 = 150;
/// Development time (thermal time weighted by the square of daylength
/// over 12 hours) from coming up to flowering, and to ripe, in the same
/// units as °C days.
pub const FLOWER_CD: i64 = 2_250;
pub const RIPE_CD: i64 = 3_700;
/// What a field could yield, grams a square metre (8.5 t/ha).
pub const POTENTIAL_G_M2: i64 = 850;
/// Losses, per mille of that: each half hour waterlogged while growing,
/// dry while the grain fills, raining on it once ripe; and the most each
/// can take.
pub const WET_PML: i64 = 3;
pub const DRY_PML: i64 = 1;
pub const RAIN_PML: i64 = 2;
pub const LOSS_CAP_PML: i64 = 150;
/// A dry summer costs at most this (UK wheat in the dry years 2018 and
/// 2025 gave 6% and about 10% under the five-year average, DEFRA).
pub const DRY_CAP_PML: i64 = 100;
/// The ground is too dry for the filling grain below this (the weather's
/// "dry").
pub const DRY_SOIL_UM: i64 = 12_000;
/// The ground is too wet to work while it holds more than this: until the
/// surplus water has drained away and the sun or wind has begun to dry it
/// (Cotswold brash on limestone drains freely).
pub const WORK_SOIL_UM: i64 = crate::weather::FIELD_CAPACITY_UM;
/// Water standing on the crop kills it after this many hours of its life
/// (tenths) ...
pub const DROWN_TENTHS_H: i64 = 960;
/// ... twice as fast from this warm (tenths of a degree).
pub const WARM_DC: i64 = 150;
/// Squares of the field watched for standing water, this many mm across.
pub const CELL_MM: i64 = 10_000;
/// Square metres a worker drills an hour, and cuts with the combine.
pub const SOW_M2_PER_HOUR: i64 = 15_000;
pub const HARVEST_M2_PER_HOUR: i64 = 12_500;
/// At most this many work one field at once.
pub const CREW_MAX: usize = 2;
/// Seed, fertiliser and sprays, pence a hectare.
pub const INPUTS_P_PER_HA: i64 = 60_000;
/// The merchant's price, pence a tonne.
pub const PRICE_P_PER_T: i64 = 20_500;
/// What a farm may overdraw at the bank.
pub const OVERDRAFT_P: i64 = 2_000_000;
/// Roads keep this far outside a field (the hedge).
pub const HEDGE_MM: i64 = 2_000;
/// A field's gate is at most this far from a road.
pub const GATE_REACH_MM: i64 = crate::construction::DOOR_REACH_MM;
/// A field is 0.5 to 50 hectares.
pub const MIN_M2: i64 = 5_000;
pub const MAX_M2: i64 = 500_000;
/// Nobody is sent out with less than this left of their shift.
pub const LAST_OUT: Tick = HOUR;

/// Where a field's crop is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    /// Bare (stubble after harvest, or never sown).
    #[default]
    Stubble,
    /// Sown, not yet up.
    Sown,
    /// Up and growing.
    Growing,
    /// Flowering, then the grain filling.
    Flowering,
    /// Ripe: ready to cut.
    Ripe,
}
persist_unit_enum!(Stage {
    Stubble = 0,
    Sown = 1,
    Growing = 2,
    Flowering = 3,
    Ripe = 4
});

impl Stage {
    pub fn label(self) -> &'static str {
        match self {
            Stage::Stubble => "bare stubble",
            Stage::Sown => "sown, not yet up",
            Stage::Growing => "growing",
            Stage::Flowering => "flowering, the grain filling",
            Stage::Ripe => "ripe",
        }
    }
}

/// The work a field wants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Task {
    Sow,
    Harvest,
}

/// A field that passed `AddField`'s checks: its corners (on the ground),
/// the way its gate opens onto, the gate and where its track joins.
struct FieldPlan {
    corners: Vec<PosMm>,
    edge: EdgeId,
    gate: PosMm,
    join: PosMm,
}

/// An arable field and its crop (SYS-12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    /// Corners in order round it (on the ground).
    pub corners: Vec<PosMm>,
    /// The farmyard that works it, and the field's own place (its gate).
    pub farm: PlaceId,
    pub place: PlaceId,
    pub area_m2: i64,
    /// 10 m squares of it (for standing water).
    pub cells: u32,
    pub stage: Stage,
    /// Sown or cut so far in the work under way, m².
    pub done_m2: i64,
    /// Worker time on the work under way (ticks).
    pub work_ticks: i64,
    /// When the sowing finished (the crop's start).
    pub sown_at: Tick,
    /// Thermal time since sowing and development time since it came up
    /// ([`CD`] to the degree day).
    pub tt: i64,
    pub dev: i64,
    /// Losses so far, per mille of what it could yield.
    pub late_pml: i64,
    pub wet_pml: i64,
    pub dry_pml: i64,
    pub rain_pml: i64,
    /// Squares of the crop killed by standing water (sorted) ...
    pub dead: Vec<u32>,
    /// ... and those under water now, with how long (tenths of an hour of
    /// the crop's life).
    pub under: Vec<(u32, i64)>,
    /// Once the harvest starts: the area and grain it will give, and the
    /// grain cut so far (in the farm's store).
    pub crop_m2: i64,
    pub crop_kg: i64,
    pub cut_kg: i64,
    /// Why no work is going on now that is wanted (empty otherwise).
    pub waiting: String,
    /// The seed, fertiliser and sprays for this sowing are bought (they are
    /// paid for before anyone goes out to sow).
    pub inputs_paid: bool,
}
persist_struct!(Field {
    name,
    corners,
    farm,
    place,
    area_m2,
    cells,
    stage,
    done_m2,
    work_ticks,
    sown_at,
    tt,
    dev,
    late_pml,
    wet_pml,
    dry_pml,
    rain_pml,
    dead,
    under,
    crop_m2,
    crop_kg,
    cut_kg,
    waiting,
    inputs_paid
});

/// A worker sent out to a field: there since (None: on the way).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Crew {
    pub resident: ResidentId,
    pub field: u32,
    pub since: Option<Tick>,
}
persist_struct!(Crew {
    resident,
    field,
    since
});

/// Work credited to a worker at a field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkBit {
    pub field: u32,
    pub resident: ResidentId,
    pub from: Tick,
    pub to: Tick,
    /// 1 sowing, 2 harvest.
    pub task: u8,
    pub m2: i64,
}
persist_struct!(WorkBit {
    field,
    resident,
    from,
    to,
    task,
    m2
});

/// One crop, from sowing to the harvest sold (or lost).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Harvest {
    pub field: u32,
    pub sown_at: Tick,
    pub done_at: Tick,
    pub area_m2: i64,
    /// Lost to standing water.
    pub lost_m2: i64,
    pub kg: i64,
    pub pence: i64,
    pub late_pml: i64,
    pub wet_pml: i64,
    pub dry_pml: i64,
    pub rain_pml: i64,
}
persist_struct!(Harvest {
    field,
    sown_at,
    done_at,
    area_m2,
    lost_m2,
    kg,
    pence,
    late_pml,
    wet_pml,
    dry_pml,
    rain_pml
});

/// Something that happened to a field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FarmNote {
    pub t: Tick,
    pub field: u32,
    pub text: String,
}
persist_struct!(FarmNote { t, field, text });

/// The village's fields and farm work (`farm` save chunk, written once a
/// field exists).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Farms {
    pub fields: Vec<Field>,
    pub crew: Vec<Crew>,
    /// Grain in each farmyard's store, kg (by the farmyard's place, sorted).
    pub stores: Vec<(PlaceId, i64)>,
    /// When the fields were last worked out.
    pub last: Tick,
    pub harvests: Vec<Harvest>,
    pub notes: Vec<FarmNote>,
    pub work: Vec<WorkBit>,
    /// Walks out to the fields (and back).
    pub trips: u32,
}
persist_struct!(Farms {
    fields,
    crew,
    stores,
    last,
    harvests,
    notes,
    work,
    trips
});

impl Farms {
    pub fn store_total(&self) -> i64 {
        self.stores.iter().map(|s| s.1).sum()
    }
    pub fn store_of(&self, farm: PlaceId) -> i64 {
        self.stores
            .iter()
            .find(|s| s.0 == farm)
            .map(|s| s.1)
            .unwrap_or(0)
    }
    /// The field whose gate is this place.
    pub fn field_at(&self, place: PlaceId) -> Option<usize> {
        self.fields.iter().position(|f| f.place == place)
    }
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.farm);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Farms, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.farm != Farms::default()
}

// ------------------------------------------------------------ geometry

fn flat(p: PosMm) -> PosMm {
    PosMm::new(p.x, p.y, 0)
}

/// Twice the signed area (mm², i128).
fn area2(c: &[PosMm]) -> i128 {
    let n = c.len();
    (0..n)
        .map(|i| {
            let (a, b) = (c[i], c[(i + 1) % n]);
            a.x as i128 * b.y as i128 - b.x as i128 * a.y as i128
        })
        .sum()
}

/// Area of a polygon, m².
pub fn area_m2(c: &[PosMm]) -> i64 {
    (area2(c).abs() / 2 / 1_000_000) as i64
}

/// Is `p` strictly inside the polygon (even-odd rule)?
pub fn inside(c: &[PosMm], p: PosMm) -> bool {
    let n = c.len();
    let mut odd = false;
    for i in 0..n {
        let (a, b) = (c[i], c[(i + 1) % n]);
        if (a.y > p.y) != (b.y > p.y) {
            // x where the side crosses the line y = p.y, compared exactly.
            let lhs = (p.x - a.x) as i128 * (b.y - a.y) as i128;
            let rhs = (b.x - a.x) as i128 * (p.y - a.y) as i128;
            let left = if b.y > a.y { lhs < rhs } else { lhs > rhs };
            if left {
                odd = !odd;
            }
        }
    }
    odd
}

fn orient(a: PosMm, b: PosMm, c: PosMm) -> i32 {
    let v = (b.x - a.x) as i128 * (c.y - a.y) as i128 - (b.y - a.y) as i128 * (c.x - a.x) as i128;
    v.signum() as i32
}

fn on_seg(a: PosMm, b: PosMm, p: PosMm) -> bool {
    p.x >= a.x.min(b.x) && p.x <= a.x.max(b.x) && p.y >= a.y.min(b.y) && p.y <= a.y.max(b.y)
}

/// Do segments a-b and c-d touch or cross?
pub fn segs_meet(a: PosMm, b: PosMm, c: PosMm, d: PosMm) -> bool {
    let (o1, o2, o3, o4) = (
        orient(a, b, c),
        orient(a, b, d),
        orient(c, d, a),
        orient(c, d, b),
    );
    if o1 != o2 && o3 != o4 && o1 * o2 <= 0 && o3 * o4 <= 0 {
        return true;
    }
    (o1 == 0 && on_seg(a, b, c))
        || (o2 == 0 && on_seg(a, b, d))
        || (o3 == 0 && on_seg(c, d, a))
        || (o4 == 0 && on_seg(c, d, b))
}

/// The nearest points of segments a-b (first) and c-d (second), and how
/// far apart they are (0 if they meet).
fn seg_gap(a: PosMm, b: PosMm, c: PosMm, d: PosMm) -> (i64, PosMm, PosMm) {
    use crate::geo::closest_on_segment;
    if segs_meet(a, b, c, d) {
        // Where they meet (or touch): near enough for the checks here.
        let (q, _, _) = closest_on_segment(a, c, d);
        return (0, a, q);
    }
    let mut best = (i64::MAX, a, c);
    for (p, on_first) in [(a, false), (b, false), (c, true), (d, true)] {
        let (q, _, _) = if on_first {
            closest_on_segment(p, a, b)
        } else {
            closest_on_segment(p, c, d)
        };
        let dist = q.dist_mm(p);
        if dist < best.0 {
            best = if on_first { (dist, q, p) } else { (dist, p, q) };
        }
    }
    best
}

/// The polygon's sides as (from, to).
fn sides(c: &[PosMm]) -> impl Iterator<Item = (PosMm, PosMm)> + '_ {
    (0..c.len()).map(move |i| (c[i], c[(i + 1) % c.len()]))
}

/// Do two polygons overlap (or touch)?
pub(crate) fn polys_meet(a: &[PosMm], b: &[PosMm]) -> bool {
    sides(a).any(|(p, q)| sides(b).any(|(r, s)| segs_meet(p, q, r, s)))
        || inside(a, b[0])
        || inside(b, a[0])
}

/// The nearest a segment comes to the polygon (0 if it touches or is
/// inside).
fn seg_to_poly(c: &[PosMm], p: PosMm, q: PosMm) -> i64 {
    if inside(c, p) || inside(c, q) {
        return 0;
    }
    sides(c)
        .map(|(a, b)| seg_gap(p, q, a, b).0)
        .min()
        .unwrap_or(i64::MAX)
}

/// Centres of the 10 m squares inside the field (row by row, south to
/// north, west to east: their order is their number).
pub fn cells_of(c: &[PosMm]) -> Vec<PosMm> {
    let (x0, x1) = (
        c.iter().map(|p| p.x).min().unwrap_or(0),
        c.iter().map(|p| p.x).max().unwrap_or(0),
    );
    let (y0, y1) = (
        c.iter().map(|p| p.y).min().unwrap_or(0),
        c.iter().map(|p| p.y).max().unwrap_or(0),
    );
    let grid = |v: i64| v.div_euclid(CELL_MM) * CELL_MM + CELL_MM / 2;
    let mut v = Vec::new();
    let mut y = grid(y0);
    while y <= y1 {
        let mut x = grid(x0);
        while x <= x1 {
            let p = PosMm::new(x, y, 0);
            if inside(c, p) {
                v.push(p);
            }
            x += CELL_MM;
        }
        y += CELL_MM;
    }
    v
}

/// Minutes of daylight on this day of the villager year.
pub fn daylight_min(doy: u64) -> i64 {
    let d = (doy % YEAR_DAYS) as usize;
    crate::weather::SUNSET[d] as i64 - crate::weather::SUNRISE[d] as i64
}

/// Days from the opening of sowing (0 on [`SOW_FROM`]).
fn from_opening(doy: u64) -> u64 {
    (doy + YEAR_DAYS - SOW_FROM) % YEAR_DAYS
}

/// Can sowing start (or carry on) on this day of the year?
pub fn sowing_open(doy: u64) -> bool {
    from_opening(doy) <= SOW_UNTIL - SOW_FROM
}

/// Yield lost (per mille) for sowing finished on this day of the year.
pub fn late_loss(doy: u64) -> i64 {
    from_opening(doy).saturating_sub(SOW_LATE - SOW_FROM) as i64 * LATE_PML
}

/// A day and time in the village's words: "Autumn day 3, year 1, 10:30".
pub fn when(t: Tick) -> String {
    let day = day_of(t);
    format!(
        "{}, year {}, {}",
        birthday_label(day_of_year(day)),
        year_of(day),
        fmt_clock(t)
    )
}

/// "3.4 ha"
pub fn fmt_ha(m2: i64) -> String {
    format!("{:.1} ha", m2 as f64 / 10_000.0)
}

/// "7.9 t/ha"
pub fn fmt_t_ha(kg: i64, m2: i64) -> String {
    format!("{:.1} t/ha", kg as f64 * 10.0 / m2.max(1) as f64)
}

impl Field {
    /// A bare field.
    pub fn new(name: String, corners: Vec<PosMm>, farm: PlaceId, place: PlaceId) -> Field {
        Field {
            area_m2: area_m2(&corners),
            cells: cells_of(&corners).len() as u32,
            name,
            corners,
            farm,
            place,
            stage: Stage::Stubble,
            done_m2: 0,
            work_ticks: 0,
            sown_at: 0,
            tt: 0,
            dev: 0,
            late_pml: 0,
            wet_pml: 0,
            dry_pml: 0,
            rain_pml: 0,
            dead: Vec::new(),
            under: Vec::new(),
            crop_m2: 0,
            crop_kg: 0,
            cut_kg: 0,
            waiting: String::new(),
            inputs_paid: false,
        }
    }

    /// The work it wants on this day of the year.
    pub fn task(&self, doy: u64) -> Option<Task> {
        match self.stage {
            Stage::Stubble if self.done_m2 > 0 || sowing_open(doy) => Some(Task::Sow),
            Stage::Ripe => Some(Task::Harvest),
            _ => None,
        }
    }
    /// How much the work under way covers, m².
    pub fn target_m2(&self, task: Task) -> i64 {
        match task {
            Task::Sow => self.area_m2,
            Task::Harvest => {
                if self.crop_m2 > 0 {
                    self.crop_m2
                } else {
                    self.live_m2()
                }
            }
        }
    }
    /// The crop's area less what standing water killed.
    pub fn live_m2(&self) -> i64 {
        self.area_m2 - self.dead_m2()
    }
    pub fn dead_m2(&self) -> i64 {
        self.area_m2 * self.dead.len() as i64 / self.cells.max(1) as i64
    }
    /// Yield losses so far, per mille.
    pub fn loss_pml(&self) -> i64 {
        (self.late_pml + self.wet_pml + self.dry_pml + self.rain_pml).min(900)
    }
    /// What it would give if cut now, kg.
    pub fn expected_kg(&self) -> i64 {
        self.live_m2() * POTENTIAL_G_M2 / 1000 * (1000 - self.loss_pml()) / 1000
    }
    pub fn has_crop(&self) -> bool {
        self.stage != Stage::Stubble
    }
    /// One half hour of the crop's life at `temp_dc` on day of year `doy`,
    /// with the ground at `soil_um` and `sky` overhead. Returns the stage it
    /// moved on to, if it did.
    pub fn grow(&mut self, temp_dc: i64, doy: u64, soil_um: i64, sky: Sky) -> Option<Stage> {
        let warmth = temp_dc.max(0) * CROP_DAYS;
        let before = self.stage;
        match self.stage {
            Stage::Stubble => {}
            Stage::Sown => {
                self.tt += warmth;
                if self.tt >= EMERGE_CD * CD {
                    self.stage = Stage::Growing;
                }
            }
            Stage::Growing | Stage::Flowering => {
                self.tt += warmth;
                let d = daylight_min(doy);
                self.dev += warmth * d * d / (720 * 720);
                if soil_um >= crate::weather::WATERLOGGED_UM {
                    self.wet_pml = (self.wet_pml + WET_PML).min(LOSS_CAP_PML);
                }
                if self.stage == Stage::Flowering && soil_um < DRY_SOIL_UM {
                    self.dry_pml = (self.dry_pml + DRY_PML).min(DRY_CAP_PML);
                }
                if self.stage == Stage::Growing && self.dev >= FLOWER_CD * CD {
                    self.stage = Stage::Flowering;
                }
                if self.dev >= RIPE_CD * CD {
                    self.stage = Stage::Ripe;
                }
            }
            Stage::Ripe => {
                if sky.wet() && self.done_m2 == 0 {
                    self.rain_pml = (self.rain_pml + RAIN_PML).min(LOSS_CAP_PML);
                }
            }
        }
        (self.stage != before).then_some(self.stage)
    }
}

impl World {
    /// The place whose job a worker here is doing: a field's farmyard.
    pub fn work_site(&self, place: PlaceId) -> PlaceId {
        if self.farm.fields.is_empty() || self.place(place).kind != PlaceKind::Field {
            return place;
        }
        match self.farm.field_at(place) {
            Some(i) => self.farm.fields[i].farm,
            None => place,
        }
    }

    /// Is field `i` still there: its farmyard standing (Section 101)?
    pub fn field_live(&self, i: usize) -> bool {
        self.farm
            .fields
            .get(i)
            .is_some_and(|f| self.place(f.place).kind == PlaceKind::Field)
    }

    /// The fields whose farmyard stands: only they hold their land.
    pub(crate) fn standing_fields(&self) -> impl Iterator<Item = &Field> + '_ {
        self.farm
            .fields
            .iter()
            .filter(|f| self.place(f.place).kind == PlaceKind::Field)
    }

    /// Why farmyard `farm` cannot come down now, if it cannot.
    pub(crate) fn farm_busy(&self, farm: PlaceId, name: &str) -> Option<String> {
        let ours = |i: u32| {
            self.farm
                .fields
                .get(i as usize)
                .is_some_and(|f| f.farm == farm)
        };
        if self.farm.crew.iter().any(|c| ours(c.field)) {
            return Some(format!(
                "{name}'s hands are out in its fields: wait until they are back"
            ));
        }
        if let Some(f) = self
            .farm
            .fields
            .iter()
            .find(|f| f.farm == farm && f.stage == Stage::Ripe && f.done_m2 > 0)
        {
            return Some(format!(
                "the harvest of {} is under way: let it finish",
                f.name
            ));
        }
        if self.gateway.lots.iter().any(|l| l.farm == farm) {
            return Some(format!(
                "{name}'s grain waits in the granary for the merchant's lorry: let it be collected"
            ));
        }
        self.flock_busy(farm, name)
    }

    /// Farmyard `farm` closes as it comes down: its flock sold, any grain
    /// in its store sold to the merchant, the crops in its fields lost, and
    /// the fields go with it (their land is free again).
    pub(crate) fn farm_closes(&mut self, farm: PlaceId, name: &str) -> Vec<String> {
        let mut said = self.flock_sold_up(farm, name);
        let fields: Vec<usize> = (0..self.farm.fields.len())
            .filter(|i| self.farm.fields[*i].farm == farm && self.field_live(*i))
            .collect();
        let mut lost = Vec::new();
        for &fi in &fields {
            let f = &self.farm.fields[fi];
            if f.has_crop() || f.done_m2 > 0 {
                lost.push(f.name.clone());
                self.crop_ends(fi, &format!("crop lost: {name} came down"));
            } else if f.inputs_paid {
                self.farm.fields[fi].inputs_paid = false;
                self.farm_note(
                    fi,
                    format!("the seed bought for it is lost: {name} came down"),
                );
            }
        }
        let kg = self.farm.store_of(farm);
        if kg > 0 {
            self.store_add(farm, -kg);
            self.transfer(
                Ledger::Grain,
                Account::Granary(farm),
                Account::External,
                kg,
                &format!("sold to the merchant as {name} closed"),
                None,
            );
            let mut pence = 0;
            if self.finance.enabled {
                if let Some(b) = self.business_at(farm) {
                    let to = self.business_account(b);
                    pence = self.move_money(
                        Account::External,
                        to,
                        kg * PRICE_P_PER_T / 1000,
                        &format!("grain sold as {name} closed"),
                        None,
                    );
                    self.finance.businesses[b.index()].week.takings_p += pence;
                }
            }
            said.push(format!(
                "{:.1} t of grain sold for {}",
                kg as f64 / 1000.0,
                self.money_of_day(pence)
            ));
        }
        self.sheep
            .pastures
            .retain(|p| !fields.contains(&(p.field as usize)));
        if !fields.is_empty() {
            let area: i64 = fields.iter().map(|i| self.farm.fields[*i].area_m2).sum();
            let n = fields.len();
            said.push(format!(
                "{n} field{} ({}) go with it{}",
                if n == 1 { "" } else { "s" },
                fmt_ha(area),
                if lost.is_empty() {
                    String::new()
                } else {
                    format!(", the crop lost on {}", lost.join(" and "))
                }
            ));
        }
        said
    }

    /// The bill for sowing every field this farmyard works, pence.
    pub fn sowing_bill_p(&self, farm: PlaceId) -> i64 {
        self.farm
            .fields
            .iter()
            .enumerate()
            .filter(|(i, f)| f.farm == farm && !self.sheep.is_pasture(*i) && self.field_live(*i))
            .map(|(_, f)| f.area_m2 * INPUTS_P_PER_HA / 10_000)
            .sum()
    }

    fn farm_note(&mut self, field: usize, text: String) {
        let t = self.tick;
        self.farm_note_at(field, t, text);
    }

    fn farm_note_at(&mut self, field: usize, t: Tick, text: String) {
        self.log(format!("{}: {text}", self.farm.fields[field].name));
        self.farm.notes.push(FarmNote {
            t,
            field: field as u32,
            text,
        });
    }

    // ------------------------------------------------------------ the land a field holds

    /// A field a new road from `p` to `q` would cross, or come within 2 m
    /// of (room for its hedge): the refusal, in words. Footpaths may cross
    /// a field, as they may when a field is drawn over one.
    pub(crate) fn field_in_way(&self, p: PosMm, q: PosMm) -> Option<String> {
        self.standing_fields().find_map(|f| {
            let gap = seg_to_poly(&f.corners, flat(p), flat(q));
            if gap == 0 {
                Some(format!("would run through {}", f.name))
            } else if gap < HEDGE_MM {
                Some(format!(
                    "would come too close to {} (leave 2 m for its hedge)",
                    f.name
                ))
            } else {
                None
            }
        })
    }

    /// The field a building with this footprint would stand in, if any.
    pub(crate) fn field_under(&self, fp: &crate::geo::Footprint) -> Option<String> {
        let r = fp.corners();
        self.standing_fields()
            .find(|f| polys_meet(&r, &f.corners))
            .map(|f| f.name.clone())
    }

    /// The field a line along `points` would run through, or come within
    /// `clear` of, if any.
    pub(crate) fn field_by_line(&self, points: &[PosMm], clear: i64) -> Option<String> {
        self.standing_fields()
            .find(|f| {
                points.windows(2).any(|s| {
                    let (p, q) = (flat(s[0]), flat(s[1]));
                    inside(&f.corners, p) || seg_to_poly(&f.corners, p, q) < clear
                })
            })
            .map(|f| f.name.clone())
    }

    /// The field a brook along `points` would run through (or too close to
    /// for its banks), if any: the same test a field drawn by a brook meets.
    pub(crate) fn field_by_brook(&self, points: &[PosMm], width_mm: i64) -> Option<String> {
        let clear = width_mm / 2 + 500;
        self.standing_fields()
            .find(|f| {
                points.windows(2).any(|s| {
                    let (p, q) = (flat(s[0]), flat(s[1]));
                    inside(&f.corners, p) || seg_to_poly(&f.corners, p, q) < clear
                })
            })
            .map(|f| f.name.clone())
    }

    // ------------------------------------------------------------ drawing a field

    /// What adding this field would do, without doing it (the builder's
    /// preview while a field is drawn): its area and gate, or why it
    /// cannot be.
    pub fn preview_field(
        &self,
        name: &str,
        corners: &[PosMm],
        farm: PlaceId,
    ) -> Result<String, String> {
        let plan = self.check_field(name, corners, farm)?;
        Ok(format!(
            "{} of arable worked from {}, its gate onto {}",
            fmt_ha(area_m2(&plan.corners)),
            self.place(farm).name,
            self.graph.edge(plan.edge).label
        ))
    }

    /// Everything `AddField` checks; the field's corners and its gate.
    fn check_field(
        &self,
        name: &str,
        corners: &[PosMm],
        farm: PlaceId,
    ) -> Result<FieldPlan, String> {
        use crate::geo::EdgeKind;
        let name = name.trim();
        if name.is_empty() {
            return Err("the field needs a name".into());
        }
        if self.standing_fields().any(|f| f.name == name) {
            return Err(format!("there is already a field called {name}"));
        }
        if !(3..=12).contains(&corners.len()) {
            return Err("a field has 3 to 12 corners".into());
        }
        let c: Vec<PosMm> = corners.iter().map(|p| flat(*p)).collect();
        let n = c.len();
        for i in 0..n {
            if c[i] == c[(i + 1) % n] {
                return Err("two corners are in the same place".into());
            }
        }
        // Its sides must not cross (sides that share a corner may touch
        // there only).
        for i in 0..n {
            for j in i + 1..n {
                if j == i + 1 || (i == 0 && j == n - 1) {
                    continue;
                }
                if segs_meet(c[i], c[(i + 1) % n], c[j], c[(j + 1) % n]) {
                    return Err("its sides cross".into());
                }
            }
        }
        let area = area_m2(&c);
        if !(MIN_M2..=MAX_M2).contains(&area) {
            let this = if area < 10_000 {
                format!("{area} m²")
            } else {
                fmt_ha(area)
            };
            return Err(format!("a field is 0.5 to 50 hectares (this is {this})"));
        }
        if !self.weather.on {
            return Err("crops grow by the weather: turn the weather on first".into());
        }
        if farm.index() >= self.places.len() || self.place(farm).kind != PlaceKind::Farm {
            return Err("a field is worked from a farmyard".into());
        }
        if let Some(f) = self.standing_fields().find(|f| polys_meet(&f.corners, &c)) {
            return Err(format!("it overlaps {}", f.name));
        }
        if let Some(why) = self.rail_through_field(&c) {
            return Err(why);
        }
        // Not on land zoned for houses (Section 51).
        for (zi, z) in self.zoning.zones.iter().enumerate() {
            for (pi, p) in z.plots.iter().enumerate() {
                if !p.removed && polys_meet(&p.quad(), &c) {
                    return Err(format!("it overlaps the plot of {}", self.address(zi, pi)));
                }
            }
        }
        if let Some(why) = self.prop_in_shape(&c).or_else(|| self.annexe_in_shape(&c)) {
            return Err(why);
        }
        for fp in &self.graph.footprints {
            // Its true shape, turned or not (Section 50).
            let r = fp.corners();
            if polys_meet(&r, &c) {
                return Err(format!(
                    "{} stands there",
                    self.buildings[fp.building.index()].name
                ));
            }
        }
        // Nor over a castle's pieces (Section 58).
        for (what, f) in self.castle_footprints() {
            if polys_meet(&f.corners(), &c) {
                return Err(format!("it covers {what}"));
            }
        }
        for e in &self.graph.edges {
            if e.removed || matches!(e.kind, EdgeKind::Footpath | EdgeKind::Stair) {
                continue;
            }
            let (p, q) = (
                flat(self.graph.node(e.a).pos),
                flat(self.graph.node(e.b).pos),
            );
            let gap = seg_to_poly(&c, p, q);
            if gap == 0 {
                return Err(format!("{} runs through it", e.label));
            }
            if gap < HEDGE_MM {
                return Err(format!(
                    "it comes too close to {} (leave 2 m for the hedge)",
                    e.label
                ));
            }
        }
        for b in &self.water.brooks {
            let clear = b.width_mm / 2 + 500;
            let near = b.points.windows(2).any(|s| {
                let (p, q) = (flat(s[0]), flat(s[1]));
                inside(&c, p) || seg_to_poly(&c, p, q) < clear
            });
            if near {
                return Err(format!("{} runs through it", b.name));
            }
        }
        // The gate: where the field comes nearest a road, lane or yard on
        // the ground.
        let mut best: Option<(i64, usize, EdgeId, PosMm, PosMm)> = None;
        for e in &self.graph.edges {
            if e.removed
                || e.closed_by.is_some()
                || !matches!(
                    e.kind,
                    EdgeKind::Street | EdgeKind::ServiceLane | EdgeKind::Yard
                )
            {
                continue;
            }
            let (p, q) = (self.graph.node(e.a).pos, self.graph.node(e.b).pos);
            if p.z != 0 || q.z != 0 {
                continue;
            }
            for (i, (a, b)) in sides(&c).enumerate() {
                let (d, on_field, on_road) = seg_gap(a, b, p, q);
                if d > GATE_REACH_MM || best.as_ref().is_some_and(|x| d >= x.0) {
                    continue;
                }
                let blocked = self.graph.footprints.iter().any(|f| {
                    crate::geo::bbox_overlaps(on_field, on_road, f)
                        && f.blocks_segment(on_field, on_road)
                });
                if !blocked {
                    best = Some((d, i, e.id, on_field, on_road));
                }
            }
        }
        let Some((_, _, edge, gate, join)) = best else {
            return Err(format!(
                "no road, lane or yard within {} m of it for a gate",
                GATE_REACH_MM / 1000
            ));
        };
        Ok(FieldPlan {
            corners: c,
            edge,
            gate,
            join,
        })
    }

    /// `AddField`.
    pub(crate) fn cmd_add_field(
        &mut self,
        name: &str,
        corners: &[PosMm],
        farm: PlaceId,
    ) -> Result<String, String> {
        use crate::geo::EdgeKind;
        let FieldPlan {
            corners: c,
            edge,
            gate: gate_pos,
            join,
        } = self.check_field(name, corners, farm)?;
        let name = name.trim();
        let area = area_m2(&c);
        let road_name = self.graph.edge(edge).label.clone();
        let mut g = self.graph.clone();
        let s = crate::construction::join_at(&mut g, edge, join, "field gateway")?;
        let gate = g.add_node(gate_pos, &format!("{name} gate"));
        g.add_edge(gate, s, EdgeKind::Yard, &format!("{name} track"));
        self.graph = g;
        // A unit of the farmyard's building, with its own way in.
        let building = self.place(farm).building;
        let uid = UnitId(self.units.len() as u32);
        let aid = AccessId(self.accesses.len() as u32);
        let pid = PlaceId(self.places.len() as u32);
        self.units.push(Unit {
            id: uid,
            building,
            floor: 0,
            usage: UnitUse::Workplace,
            label: name.to_string(),
        });
        self.accesses.push(AccessPoint {
            id: aid,
            building,
            unit: uid,
            kind: AccessKind::Service,
            node: gate,
            label: format!("{name} gate"),
        });
        let b = &mut self.buildings[building.index()];
        b.units.push(uid);
        b.accesses.push(aid);
        self.places.push(Place {
            id: pid,
            name: name.to_string(),
            kind: PlaceKind::Field,
            building,
            unit: uid,
            access: aid,
            node: gate,
        });
        let first = self.farm.fields.is_empty();
        self.farm
            .fields
            .push(Field::new(name.to_string(), c, farm, pid));
        if let Err(i) = self.farm.stores.binary_search_by_key(&farm, |s| s.0) {
            self.farm.stores.insert(i, (farm, 0));
        }
        let t = self.tick;
        if first {
            self.farm.last = t;
            self.schedule_farm_step((t / STEP + 1) * STEP);
        }
        self.places_by_kind = Default::default();
        self.jobs_at = Default::default();
        self.network_changed();
        let doy = day_of_year(day_of(t));
        let when = if sowing_open(doy) {
            "ready to sow".to_string()
        } else {
            "sowing opens in autumn (day 2)".to_string()
        };
        Ok(format!(
            "{name} added: {} of arable worked from {}, its gate onto {road_name}; {when}",
            fmt_ha(area),
            self.place(farm).name
        ))
    }

    fn schedule_farm_step(&mut self, next: Tick) {
        let scheduled = self
            .events
            .range((next, 0)..=(next, u64::MAX))
            .any(|(_, e)| matches!(e, Event::FarmStep { .. }));
        if !scheduled {
            self.schedule(next, Event::FarmStep { step: next / STEP });
        }
    }

    // ------------------------------------------------------------ the half hour

    /// The half-hourly farm step: work done, the crops, the work handed
    /// out.
    pub(crate) fn on_farm_step(&mut self, step: u64) {
        let t = self.tick;
        if self.farm.fields.is_empty() || step * STEP != t {
            return;
        }
        if self.weather.on {
            self.weather_to(t);
        }
        if !self.water.brooks.is_empty() {
            // The water up to now has risen or fallen (whichever came first).
            self.water_advance(t);
        }
        self.farm_credit_all(t);
        self.farm_grow(t);
        // The pastures and the sheep (SYS-12 part 2): the stock are seen to
        // before the field work takes the hands.
        self.sheep_step(t);
        self.farm_assign(t);
        self.farm.last = t;
        self.schedule_farm_step(t + STEP);
    }

    /// The weather the fields have now: temperature, ground, sky.
    pub(crate) fn field_weather(&self, t: Tick) -> (i64, i64, Sky) {
        if self.weather.on {
            let n = &self.weather.now;
            (n.temp_dc, self.weather.soil_um, n.sky)
        } else {
            // The usual weather when it is off: a fair day, firm ground.
            (
                crate::weather::temp_at(t, Sky::Cloudy, 0),
                crate::weather::FIELD_CAPACITY_UM / 2,
                Sky::Cloudy,
            )
        }
    }

    fn farm_grow(&mut self, t: Tick) {
        let doy = day_of_year(day_of(t));
        let (temp, soil, sky) = self.field_weather(t);
        let floods = self.water.harm
            && (self.water.brooks.iter().any(|b| b.depth_mm > b.bank_mm)
                || self.ground_water_standing());
        for i in 0..self.farm.fields.len() {
            if !self.field_live(i) {
                continue;
            }
            if self.sheep.is_pasture(i) {
                // Grass, not wheat (the sheep step grows it); flood water
                // standing on it is still watched.
                if floods || !self.farm.fields[i].under.is_empty() {
                    self.field_water(i, temp);
                }
                continue;
            }
            // The window closes on a field never sown.
            {
                let f = &self.farm.fields[i];
                if f.stage == Stage::Stubble
                    && f.done_m2 == 0
                    && doy == (SOW_UNTIL + 1) % YEAR_DAYS
                    && time_of_day(t) < STEP
                {
                    let why = if f.waiting.is_empty() {
                        "the sowing window closed".to_string()
                    } else {
                        format!("not sown this year: {}", f.waiting)
                    };
                    self.farm_note(i, why);
                }
            }
            // A ripe crop left standing to the next sowing is lost.
            if self.farm.fields[i].stage == Stage::Ripe
                && self.farm.fields[i].done_m2 == 0
                && doy == SOW_FROM
                && time_of_day(t) < STEP
            {
                self.crop_ends(i, "never harvested: the crop was lost");
                continue;
            }
            if let Some(s) = self.farm.fields[i].grow(temp, doy, soil, sky) {
                let f = &self.farm.fields[i];
                let text = match s {
                    Stage::Growing => "the wheat is up".to_string(),
                    Stage::Flowering => "the wheat is flowering".to_string(),
                    Stage::Ripe => {
                        format!("ripe, {} °C days after sowing: ready to cut", f.tt / CD)
                    }
                    _ => s.label().to_string(),
                };
                self.farm_note(i, text);
            }
            if floods || !self.farm.fields[i].under.is_empty() {
                self.field_water(i, temp);
            }
        }
    }

    /// Standing water on a field this half hour (with flood harm on).
    fn field_water(&mut self, i: usize, temp: i64) {
        if !self.water.harm {
            self.farm.fields[i].under.clear();
            return;
        }
        let cells = cells_of(&self.farm.fields[i].corners);
        let rate = if temp >= WARM_DC { 130 } else { 65 };
        let f = &self.farm.fields[i];
        let crop = f.has_crop() && f.done_m2 == 0;
        let mut under = Vec::new();
        let mut killed = Vec::new();
        for (k, p) in cells.iter().enumerate() {
            let k = k as u32;
            if f.dead.binary_search(&k).is_ok() {
                continue;
            }
            if self.water_at(*p) <= 0 {
                continue;
            }
            let was = f
                .under
                .binary_search_by_key(&k, |u| u.0)
                .map(|j| f.under[j].1)
                .unwrap_or(0);
            let h = was + rate;
            if crop && h >= DROWN_TENTHS_H {
                killed.push(k);
            } else {
                under.push((k, h));
            }
        }
        let started = f.under.is_empty() && !under.is_empty();
        let f = &mut self.farm.fields[i];
        f.under = under;
        if !killed.is_empty() {
            f.dead.extend(killed.iter().copied());
            f.dead.sort();
            let lost = f.dead_m2();
            let all = f.dead.len() as u32 >= f.cells;
            let text = format!(
                "standing water killed the crop on {} more ({} lost in all)",
                fmt_ha(f.area_m2 * killed.len() as i64 / f.cells.max(1) as i64),
                fmt_ha(lost)
            );
            self.farm_note(i, text);
            if all {
                self.crop_ends(i, "the whole crop drowned");
            }
        } else if started {
            let text = format!(
                "flood water standing on {}",
                fmt_ha(
                    self.farm.fields[i].area_m2 * self.farm.fields[i].under.len() as i64
                        / self.farm.fields[i].cells.max(1) as i64
                )
            );
            self.farm_note(i, text);
        }
    }

    /// What stops work on field `i` now, if anything.
    pub fn field_blocked(&self, i: usize) -> Option<String> {
        let t = self.tick;
        if crate::weather::dark_at(t) {
            return Some("it is dark".into());
        }
        if self.weather.on {
            let n = &self.weather.now;
            match n.sky {
                Sky::Snow => return Some("it is snowing".into()),
                Sky::Drizzle => return Some("it is drizzling".into()),
                Sky::Rain => return Some("it is raining".into()),
                Sky::HeavyRain => return Some("it is pouring".into()),
                _ => {}
            }
            if self.weather.snow_um > 0 {
                return Some("snow is lying".into());
            }
            if self.weather.soil_um > WORK_SOIL_UM {
                return Some(match ground_label(self.weather.soil_um) {
                    "waterlogged" => "the ground is waterlogged".into(),
                    _ => "the ground is too wet to work".into(),
                });
            }
        }
        if self.water.harm && !self.farm.fields[i].under.is_empty() {
            return Some("flood water is standing on it".into());
        }
        None
    }

    /// Farm workers free to go out now: on shift in the farmyard with an
    /// hour or more of it left, and not already sent.
    pub(crate) fn free_hands(&self, farm: PlaceId) -> Vec<ResidentId> {
        let t = self.tick;
        let day = t / TICKS_PER_DAY + 1;
        let wd = crate::daily::weekday(day);
        let tod = time_of_day(t);
        let mut v = Vec::new();
        for j in self.jobs_at(farm) {
            let job = &self.jobs[j.index()];
            let Some(rid) = job.holder else { continue };
            if !job.works_on(wd) || tod < job.start_tod || tod + LAST_OUT > job.end_tod {
                continue;
            }
            if self.resident(rid).state != ResState::At(farm)
                || self.farm.crew.iter().any(|c| c.resident == rid)
                || self.sheep.errands.iter().any(|e| e.shepherd == rid)
            {
                continue;
            }
            v.push(rid);
        }
        v
    }

    fn farm_assign(&mut self, t: Tick) {
        let doy = day_of_year(day_of(t));
        for i in 0..self.farm.fields.len() {
            if self.sheep.is_pasture(i) || !self.field_live(i) {
                continue;
            }
            let task = self.farm.fields[i].task(doy);
            let blocked = task.and_then(|_| self.field_blocked(i));
            let place = self.farm.fields[i].place;
            let farm = self.farm.fields[i].farm;
            if task.is_none() || blocked.is_some() {
                // Back to the farmyard, those out here.
                let out: Vec<ResidentId> = self
                    .farm
                    .crew
                    .iter()
                    .filter(|c| c.field == i as u32 && c.since.is_some())
                    .map(|c| c.resident)
                    .collect();
                for rid in out {
                    if self
                        .start_walk(rid, place, farm, Purpose::FarmWork, &[])
                        .is_ok()
                    {
                        self.farm.trips += 1;
                    }
                }
                self.farm.fields[i].waiting = blocked.unwrap_or_default();
                continue;
            }
            let have = self
                .farm
                .crew
                .iter()
                .filter(|c| c.field == i as u32)
                .count();
            if task == Some(Task::Sow) && !self.farm.fields[i].inputs_paid {
                if let Err(e) = self.buy_inputs(i) {
                    self.farm.fields[i].waiting = e;
                    continue;
                }
            }
            let mut sent = 0;
            let mut why = String::new();
            if have < CREW_MAX {
                for rid in self.free_hands(farm).into_iter().take(CREW_MAX - have) {
                    match self.start_walk(rid, farm, place, Purpose::FarmWork, &[]) {
                        Ok(()) => {
                            self.farm.crew.push(Crew {
                                resident: rid,
                                field: i as u32,
                                since: None,
                            });
                            self.farm.trips += 1;
                            sent += 1;
                        }
                        Err(f) => {
                            why = match f {
                                crate::geo::RouteFail::Closed { closed_edges } => self
                                    .flooded_reason(&closed_edges, crate::geo::Mode::Walk)
                                    .unwrap_or_else(|| "the way to it is closed".into()),
                                crate::geo::RouteFail::NoConnection => {
                                    "there is no way to it from the farmyard".into()
                                }
                            };
                        }
                    }
                }
            }
            self.farm.fields[i].waiting = if have + sent > 0 {
                String::new()
            } else if !why.is_empty() {
                why
            } else {
                format!("nobody free at {}", self.place(farm).name)
            };
        }
    }

    // ------------------------------------------------------------ the work

    /// Credit everyone out at a field up to `t`; forget anyone no longer
    /// there or on the way.
    fn farm_credit_all(&mut self, t: Tick) {
        let mut i = 0;
        while i < self.farm.crew.len() {
            let c = self.farm.crew[i].clone();
            let place = self.farm.fields[c.field as usize].place;
            let r = self.resident(c.resident);
            let ok = match (&r.state, c.since) {
                (ResState::At(p), Some(_)) => *p == place,
                (ResState::Walking(trip), None) => trip.to == place,
                _ => false,
            };
            if !ok {
                self.farm.crew.remove(i);
                continue;
            }
            self.credit(i, t);
            i += 1;
        }
    }

    /// `rid` reached `to` on farm work.
    pub(crate) fn farm_arrived(&mut self, rid: ResidentId, to: PlaceId) {
        let t = self.tick;
        if let Some(i) = self.farm.crew.iter().position(|c| c.resident == rid) {
            let field = self.farm.crew[i].field as usize;
            if self.farm.fields[field].place == to {
                self.farm.crew[i].since = Some(t);
                self.residents[rid.index()].last_note =
                    format!("working at {}", self.farm.fields[field].name);
            } else {
                self.farm.crew.remove(i);
            }
        }
    }

    /// `rid` is leaving `here`: if it is a field they were working, their
    /// time there counts.
    pub(crate) fn farm_left(&mut self, rid: ResidentId, here: PlaceId) {
        if self.farm.crew.is_empty() || self.place(here).kind != PlaceKind::Field {
            return;
        }
        let t = self.tick;
        if let Some(i) = self.farm.crew.iter().position(|c| c.resident == rid) {
            self.credit(i, t);
            self.farm.crew.remove(i);
        }
    }

    /// The work crew member `ci` did since they were last credited, up to
    /// `upto`.
    fn credit(&mut self, ci: usize, upto: Tick) {
        let c = self.farm.crew[ci].clone();
        let Some(since) = c.since else { return };
        if upto <= since {
            return;
        }
        self.farm.crew[ci].since = Some(upto);
        let fi = c.field as usize;
        let doy = day_of_year(day_of(since));
        let Some(task) = self.farm.fields[fi].task(doy) else {
            return;
        };
        let rate = match task {
            Task::Sow => SOW_M2_PER_HOUR,
            Task::Harvest => HARVEST_M2_PER_HOUR,
        };
        let dt = (upto - since) as i64;
        if self.farm.fields[fi].done_m2 == 0 {
            self.work_begins(fi, task, since);
        }
        let f = &mut self.farm.fields[fi];
        let target = f.target_m2(task);
        let m2 = (rate * dt / HOUR as i64).min(target - f.done_m2);
        f.done_m2 += m2;
        f.work_ticks += dt;
        self.farm.work.push(WorkBit {
            field: c.field,
            resident: c.resident,
            from: since,
            to: upto,
            task: if task == Task::Sow { 1 } else { 2 },
            m2,
        });
        if task == Task::Harvest {
            let f = &self.farm.fields[fi];
            let due = f.crop_kg * f.done_m2 / target.max(1);
            let kg = due - f.cut_kg;
            if kg > 0 {
                let farm = f.farm;
                let reason = format!("harvest: {}", f.name);
                self.farm.fields[fi].cut_kg += kg;
                self.store_add(farm, kg);
                self.transfer(
                    Ledger::Grain,
                    Account::External,
                    Account::Granary(farm),
                    kg,
                    &reason,
                    None,
                );
            }
        }
        if self.farm.fields[fi].done_m2 >= target {
            match task {
                Task::Sow => self.sowing_done(fi, upto),
                Task::Harvest => self.harvest_done(fi),
            }
        }
    }

    pub(crate) fn store_add(&mut self, farm: PlaceId, kg: i64) {
        match self.farm.stores.binary_search_by_key(&farm, |s| s.0) {
            Ok(i) => self.farm.stores[i].1 += kg,
            Err(i) => self.farm.stores.insert(i, (farm, kg)),
        }
    }

    /// Buys the seed, fertiliser and sprays for sowing field `fi` from the
    /// merchant, all of it or none: a farm that cannot pay (its overdraft
    /// spent) does not sow, and says why.
    fn buy_inputs(&mut self, fi: usize) -> Result<(), String> {
        let f = &self.farm.fields[fi];
        let (name, farm) = (f.name.clone(), f.farm);
        let bill = f.area_m2 * INPUTS_P_PER_HA / 10_000;
        if self.finance.enabled {
            if let Some(b) = self.business_at(farm) {
                let from = self.business_account(b);
                let can = self.balance(from);
                if can < bill {
                    return Err(format!(
                        "the farm cannot pay for the seed and fertiliser ({} wanted, {} to spend)",
                        self.money_of_day(bill),
                        self.money_of_day(can.max(0))
                    ));
                }
                let paid = self.move_money(
                    from,
                    Account::External,
                    bill,
                    &format!("seed, fertiliser and sprays: {name}"),
                    None,
                );
                debug_assert_eq!(paid, bill);
                self.finance.businesses[b.index()].week.stock_p += paid;
            }
        }
        self.farm.fields[fi].inputs_paid = true;
        Ok(())
    }

    /// The first work on a field: noted when sowing starts (its inputs were
    /// bought before anyone went out); what the crop will give when the
    /// harvest does.
    fn work_begins(&mut self, fi: usize, task: Task, at: Tick) {
        match task {
            Task::Sow => {
                self.farm_note_at(fi, at, "sowing started".into());
            }
            Task::Harvest => {
                let f = &mut self.farm.fields[fi];
                f.crop_m2 = f.live_m2();
                f.crop_kg = f.expected_kg();
                self.farm_note_at(fi, at, "harvest started".into());
            }
        }
    }

    fn sowing_done(&mut self, fi: usize, at: Tick) {
        let doy = day_of_year(day_of(at));
        let f = &mut self.farm.fields[fi];
        f.stage = Stage::Sown;
        f.sown_at = at;
        f.tt = 0;
        f.dev = 0;
        f.late_pml = late_loss(doy);
        f.wet_pml = 0;
        f.dry_pml = 0;
        f.rain_pml = 0;
        f.dead.clear();
        f.done_m2 = 0;
        f.inputs_paid = false;
        let hours = f.work_ticks as f64 / HOUR as f64;
        f.work_ticks = 0;
        let late = f.late_pml;
        let text = if late > 0 {
            format!(
                "sown ({hours:.1} hours' work); late, so {}% less to come",
                late / 10
            )
        } else {
            format!("sown ({hours:.1} hours' work)")
        };
        self.farm_note(fi, text);
    }

    fn harvest_done(&mut self, fi: usize) {
        let f = &self.farm.fields[fi];
        let (farm, kg, name) = (f.farm, f.cut_kg, f.name.clone());
        let mut pence = 0;
        // The gateway contract (T-25): the grain waits in the granary for
        // the merchant's lorry, and is sold when it crosses the county road.
        let held = kg > 0 && self.gateway.on;
        if held {
            self.grain_ready(farm, &name, kg);
        } else if kg > 0 {
            self.store_add(farm, -kg);
            self.transfer(
                Ledger::Grain,
                Account::Granary(farm),
                Account::External,
                kg,
                &format!("sold to the merchant in the towns: {name}"),
                None,
            );
            if self.finance.enabled {
                if let Some(b) = self.business_at(farm) {
                    let to = self.business_account(b);
                    pence = self.move_money(
                        Account::External,
                        to,
                        kg * PRICE_P_PER_T / 1000,
                        &format!("grain sold to the towns: {name}"),
                        None,
                    );
                    self.finance.businesses[b.index()].week.takings_p += pence;
                }
            }
        }
        let f = &self.farm.fields[fi];
        let hours = f.work_ticks as f64 / HOUR as f64;
        let sold = if held {
            "in the granary for the merchant's lorry".to_string()
        } else {
            format!("sold for {}", self.money_of_day(pence))
        };
        let text = format!(
            "harvested: {:.1} t from {} ({}), {hours:.1} hours' work; {sold}",
            kg as f64 / 1000.0,
            fmt_ha(f.crop_m2),
            fmt_t_ha(kg, f.crop_m2),
        );
        self.farm_note(fi, text);
        self.record_crop(fi, pence);
    }

    /// The crop ends without (more) harvest.
    fn crop_ends(&mut self, fi: usize, why: &str) {
        self.farm_note(fi, why.to_string());
        self.record_crop(fi, 0);
    }

    fn record_crop(&mut self, fi: usize, pence: i64) {
        let t = self.tick;
        let f = &self.farm.fields[fi];
        self.farm.harvests.push(Harvest {
            field: fi as u32,
            sown_at: f.sown_at,
            done_at: t,
            area_m2: f.area_m2,
            lost_m2: f.dead_m2(),
            kg: f.cut_kg,
            pence,
            late_pml: f.late_pml,
            wet_pml: f.wet_pml,
            dry_pml: f.dry_pml,
            rain_pml: f.rain_pml,
        });
        let f = &mut self.farm.fields[fi];
        *f = Field::new(f.name.clone(), f.corners.clone(), f.farm, f.place);
    }

    // ------------------------------------------------------------ telling

    /// A field in a line: "Top Field (3.4 ha): growing, 1,234 °C days; ...".
    pub fn field_line(&self, i: usize) -> String {
        if let Some(s) = self.pasture_line(i) {
            return s;
        }
        let f = &self.farm.fields[i];
        if !self.field_live(i) {
            return format!(
                "{} ({}): gone with {} (demolished)",
                f.name,
                fmt_ha(f.area_m2),
                self.place(f.farm).name
            );
        }
        let mut s = format!("{} ({}): ", f.name, fmt_ha(f.area_m2));
        let doy = day_of_year(day_of(self.tick));
        match (f.stage, f.task(doy)) {
            (Stage::Stubble, Some(Task::Sow)) if f.done_m2 > 0 => s.push_str(&format!(
                "sowing, {} of {} done",
                fmt_ha(f.done_m2),
                fmt_ha(f.area_m2)
            )),
            (Stage::Stubble, Some(Task::Sow)) => s.push_str("bare, ready to sow"),
            (Stage::Stubble, _) => s.push_str("bare stubble (sowing opens in autumn)"),
            (Stage::Ripe, _) if f.done_m2 > 0 => s.push_str(&format!(
                "harvesting, {} of {} cut ({:.1} t so far)",
                fmt_ha(f.done_m2),
                fmt_ha(f.target_m2(Task::Harvest)),
                f.cut_kg as f64 / 1000.0
            )),
            (stage, _) => {
                s.push_str(&format!("winter wheat, {}", stage.label()));
                s.push_str(&format!(", {} °C days since sowing", f.tt / CD));
                s.push_str(&format!(
                    "; {:.1} t/ha in prospect",
                    f.expected_kg() as f64 * 10.0 / f.area_m2.max(1) as f64
                ));
            }
        }
        if !f.dead.is_empty() {
            s.push_str(&format!("; {} drowned", fmt_ha(f.dead_m2())));
        }
        if !f.under.is_empty() {
            s.push_str("; flood water on it");
        }
        let crew = self
            .farm
            .crew
            .iter()
            .filter(|c| c.field == i as u32)
            .count();
        if crew > 0 {
            s.push_str(&format!("; {crew} at work"));
        } else if !f.waiting.is_empty() {
            s.push_str(&format!("; waiting: {}", f.waiting));
        }
        s
    }

    /// Every field, a line each, then the last harvests.
    pub fn farm_lines(&self) -> Vec<String> {
        let mut v: Vec<String> = (0..self.farm.fields.len())
            .map(|i| self.field_line(i))
            .collect();
        v.extend(self.flock_lines());
        for h in self.farm.harvests.iter().rev().take(3) {
            let name = &self.farm.fields[h.field as usize].name;
            v.push(format!(
                "Harvest {}: {name} gave {:.1} t ({}), sold for {}",
                self.when(h.done_at),
                h.kg as f64 / 1000.0,
                fmt_t_ha(h.kg, h.area_m2 - h.lost_m2),
                // Sold then: in the money of that year.
                self.money_at(h.pence, h.done_at)
            ));
        }
        v
    }

    pub(crate) fn farm_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        for c in &self.farm.crew {
            let Some(f) = self.farm.fields.get(c.field as usize) else {
                v.push(format!("{} sent to a field that is not there", c.resident));
                continue;
            };
            let r = self.resident(c.resident);
            let ok = match (&r.state, c.since) {
                (ResState::At(p), Some(_)) => *p == f.place,
                (ResState::Walking(trip), None) => trip.to == f.place,
                // Moved on since the last half hour: checked at the next.
                _ => true,
            };
            if !ok {
                v.push(format!(
                    "{} counted at {} but is not there",
                    c.resident, f.name
                ));
            }
        }
        for (i, f) in self.farm.fields.iter().enumerate() {
            let gone = self.place(f.place).kind == PlaceKind::Gone;
            if self.place(f.place).kind != PlaceKind::Field && !gone {
                v.push(format!("{} has no gate place", f.name));
            }
            if gone
                && (f.has_crop()
                    || f.done_m2 > 0
                    || self.farm.crew.iter().any(|c| c.field == i as u32))
            {
                v.push(format!(
                    "{} is worked though its farmyard came down",
                    f.name
                ));
            }
            if f.done_m2 < 0 || f.done_m2 > f.area_m2 {
                v.push(format!("{} work out of range", f.name));
            }
            if f.cut_kg > f.crop_kg && f.crop_kg > 0 {
                v.push(format!("{} cut more than it grew", f.name));
            }
            if f.dead.windows(2).any(|w| w[0] >= w[1]) {
                v.push(format!("field {i} dead squares out of order"));
            }
        }
        if self.farm.stores.windows(2).any(|w| w[0].0 >= w[1].0) {
            v.push("grain stores out of order".into());
        }
        v
    }
}

#[cfg(test)]
#[path = "farm_tests.rs"]
mod tests;
