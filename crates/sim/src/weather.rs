//! Weather and seasons (SYS-13 part 1; T-09 weather and ground).
//!
//! **What it is.** Every half hour the village's weather is worked out
//! afresh from the seed and what came before it, never at random from one
//! moment to the next:
//!
//! - **Spells.** The weather comes in spells of one to twelve hours (clear,
//!   fair with cloud, overcast, mist, drizzle, rain, heavy rain). When one
//!   ends the next is drawn from what usually follows it in that season
//!   ([`TRANSITIONS`]): sunshine clouds over before it rains, heavy rain
//!   eases to rain. Each spell brings its own air, a little warmer or colder
//!   than usual (kept from the spell before with a quarter fading each
//!   time), and its own wind.
//! - **Temperature** follows the season's usual highs and lows (Oxford
//!   averages 1991 to 2020, a little cooler for a Cotswold village,
//!   [`DAY_MAX_DC`], [`DAY_MIN_DC`]): coldest at sunrise, warmest at half
//!   past two. Clear skies widen the day's range, cloud and rain narrow it.
//! - **Rain falls as snow** at 1 °C or below. **Mist** forms on calm clear
//!   nights in autumn and winter when the ground is damp.
//! - **Sunrise and sunset** for each day of the villager year ([`SUNRISE`],
//!   [`SUNSET`]): the year's 28 days stand for its 365, spring day 1 for
//!   early March, with summer time (BST) from spring day 3 to autumn day 4.
//! - **The top of the ground** holds up to 40 mm of water: rain soaks in, the sun and
//!   wind dry it in daylight (more when warm), water above what the soil
//!   holds drains away over a few hours (kept by day, with what runs off
//!   ground that can take no more, for the brooks to come). Snow lies, and
//!   melts above 1 °C.
//!
//! **What it changes.** Deciding at the door: someone about to leave home
//! for an evening at the pub, a Sunday service or an afternoon with family
//! stays in when it is pouring or snowing (and in steady rain if they would
//! rather be at home anyway). Work, school, the shopping, the GP and taking
//! or fetching children go ahead in any weather. Each stay-in is noted on
//! the person and their day.
//!
//! **Settings.** Off in worlds made before it existed (no `weather` chunk,
//! nothing scheduled, every earlier report unchanged); `SetWeather` turns it
//! on, as a new village in the game does. `HoldWeather` keeps one sky (the
//! creative override): spells wait while it is held and carry on from
//! where they were when it is let go.
//!
//! Not yet (later sections): wet roads and fog for drivers, winter heating,
//! brooks and floods, crops and grazing.

use crate::model::*;
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{day_of, time_of_day, TICKS_PER_DAY, TICKS_PER_MINUTE};
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, SimRng, Tick};
use ec_sim_folk::life::{day_of_year, SEASON_DAYS};

const MIN: Tick = TICKS_PER_MINUTE;

/// The weather is worked out every half hour.
pub const STEP: Tick = 30 * MIN;

/// The sky, as people see it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sky {
    #[default]
    Clear,
    Cloudy,
    Overcast,
    Mist,
    Drizzle,
    Rain,
    HeavyRain,
    Snow,
}
persist_unit_enum!(Sky {
    Clear = 0,
    Cloudy = 1,
    Overcast = 2,
    Mist = 3,
    Drizzle = 4,
    Rain = 5,
    HeavyRain = 6,
    Snow = 7
});

impl Sky {
    pub const ALL: [Sky; 8] = [
        Sky::Clear,
        Sky::Cloudy,
        Sky::Overcast,
        Sky::Mist,
        Sky::Drizzle,
        Sky::Rain,
        Sky::HeavyRain,
        Sky::Snow,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Sky::Clear => "clear",
            Sky::Cloudy => "fair with cloud",
            Sky::Overcast => "overcast",
            Sky::Mist => "mist",
            Sky::Drizzle => "drizzle",
            Sky::Rain => "rain",
            Sky::HeavyRain => "heavy rain",
            Sky::Snow => "snow",
        }
    }

    pub fn code(self) -> usize {
        self as usize
    }

    /// Rain, drizzle or snow falling.
    pub fn wet(self) -> bool {
        matches!(self, Sky::Drizzle | Sky::Rain | Sky::HeavyRain | Sky::Snow)
    }

    /// Water falling in half an hour while this spell holds, µm (1,000 is
    /// a millimetre): drizzle 0.2 mm an hour, rain 0.8, heavy rain 4.
    pub fn fall_um(self) -> i64 {
        match self {
            Sky::Drizzle => 100,
            Sky::Rain | Sky::Snow => 400,
            Sky::HeavyRain => 2_000,
            _ => 0,
        }
    }

    /// Cloud cover, eighths of the sky.
    pub fn okta(self) -> u32 {
        match self {
            Sky::Clear => 1,
            Sky::Cloudy => 4,
            Sky::Drizzle => 7,
            _ => 8,
        }
    }
}

/// Seasons in the order of the villager year.
pub const SPRING: usize = 0;
pub const SUMMER: usize = 1;
pub const AUTUMN: usize = 2;
pub const WINTER: usize = 3;

/// Season of game day `day` (0 spring .. 3 winter).
pub fn season_of(day: u64) -> usize {
    (day_of_year(day) / SEASON_DAYS) as usize
}

/// Usual afternoon high, tenths of a degree C, by day of the villager year
/// (Oxford 1991-2020 monthly averages, interpolated, 0.7 °C cooler).
pub const DAY_MAX_DC: [i64; 28] = [
    103, 116, 130, 144, 158, 172, 185, 198, 210, 219, 229, 226, 224, 214, 201, 186, 167, 148, 130,
    112, 98, 87, 79, 77, 76, 79, 82, 91,
];
/// Usual low around sunrise, tenths of a degree C.
pub const DAY_MIN_DC: [i64; 28] = [
    21, 28, 35, 43, 55, 67, 80, 93, 104, 113, 122, 121, 120, 114, 104, 93, 81, 68, 56, 43, 32, 23,
    16, 14, 13, 13, 12, 16,
];
/// Sunrise, minutes after midnight on the village clock (Cirencester,
/// 51.7° N; BST from spring day 3 to autumn day 4).
pub const SUNRISE: [u64; 28] = [
    401, 372, 402, 372, 345, 321, 303, 292, 289, 294, 307, 325, 345, 366, 387, 407, 428, 450, 413,
    437, 460, 479, 491, 494, 489, 475, 454, 429,
];
/// Sunset, minutes after midnight on the village clock.
pub const SUNSET: [u64; 28] = [
    1077, 1100, 1182, 1204, 1225, 1247, 1266, 1281, 1289, 1289, 1280, 1264, 1242, 1216, 1186, 1156,
    1126, 1097, 1010, 987, 970, 960, 959, 967, 984, 1006, 1030, 1054,
];

/// Whether the village clock is on summer time (BST) on game day `day`.
pub fn summer_time(day: u64) -> bool {
    (2..=17).contains(&day_of_year(day))
}

/// Sunrise and sunset on game day `day`, as times of day (ticks).
pub fn sun_times(day: u64) -> (Tick, Tick) {
    let d = day_of_year(day) as usize;
    (SUNRISE[d] * MIN, SUNSET[d] * MIN)
}

/// Whether it is dark (before sunrise or after sunset) at `t`.
pub fn dark_at(t: Tick) -> bool {
    let (rise, set) = sun_times(day_of(t));
    let tod = time_of_day(t);
    tod < rise || tod >= set
}

/// Warmest time of day.
const PEAK_MIN: u64 = 14 * 60 + 30;

/// How the spells follow one another, by season: from each spell (row:
/// clear, cloudy, overcast, mist, drizzle, rain, heavy rain) the weights of
/// what comes next. Tuned so that rain or drizzle falls about 9% of the
/// time in spring, 6% in summer (heavier, in showers) and 12% in autumn
/// and winter: some 800 mm a year (see the section notes).
pub const TRANSITIONS: [[[u32; 7]; 7]; 4] = [
    // Spring
    [
        [0, 8, 1, 2, 0, 0, 0],
        [6, 0, 5, 0, 1, 1, 1],
        [2, 5, 0, 1, 2, 2, 0],
        [4, 3, 2, 0, 0, 0, 0],
        [0, 1, 5, 1, 0, 2, 0],
        [0, 3, 4, 0, 2, 0, 1],
        [0, 3, 0, 0, 0, 3, 0],
    ],
    // Summer
    [
        [0, 8, 1, 1, 0, 0, 0],
        [8, 0, 3, 0, 1, 1, 1],
        [2, 6, 0, 0, 1, 2, 1],
        [5, 2, 1, 0, 0, 0, 0],
        [0, 2, 5, 0, 0, 2, 0],
        [0, 4, 3, 0, 1, 0, 1],
        [0, 4, 0, 0, 0, 2, 0],
    ],
    // Autumn
    [
        [0, 6, 2, 4, 0, 0, 0],
        [4, 0, 6, 1, 1, 1, 1],
        [2, 4, 0, 2, 3, 2, 1],
        [3, 3, 3, 0, 1, 0, 0],
        [0, 1, 5, 1, 0, 2, 0],
        [0, 3, 4, 1, 2, 0, 1],
        [0, 2, 0, 0, 0, 4, 0],
    ],
    // Winter
    [
        [0, 5, 2, 4, 0, 0, 0],
        [4, 0, 6, 1, 1, 1, 0],
        [2, 3, 0, 2, 3, 2, 1],
        [2, 2, 4, 0, 1, 0, 0],
        [0, 1, 5, 1, 0, 2, 0],
        [0, 3, 4, 1, 2, 0, 1],
        [0, 1, 0, 0, 0, 4, 0],
    ],
];

/// How long each kind of spell lasts, in half hours (shortest, longest).
pub const SPELL_STEPS: [(u64, u64); 7] =
    [(6, 24), (4, 16), (6, 24), (3, 8), (2, 8), (2, 8), (2, 4)];

/// Wind while each kind of spell holds, km/h (lightest, strongest); four
/// more in autumn and winter.
const SPELL_WIND: [(i64, i64); 7] = [
    (4, 14),
    (8, 20),
    (10, 24),
    (0, 6),
    (8, 20),
    (14, 32),
    (20, 48),
];

/// Chance (percent) that a winter or summer spell brings much colder or
/// warmer air.
const SNAP_CHANCE: u64 = 12;

/// The most the top of the ground holds (µm of water).
pub const SOIL_MAX_UM: i64 = 40_000;
/// What it holds once surplus water has drained away.
pub const FIELD_CAPACITY_UM: i64 = 30_000;
/// Waterlogged from here up.
pub const WATERLOGGED_UM: i64 = 36_000;
/// Surplus water drains away at this share each half hour.
const DRAIN_PER_STEP: i64 = 24;
/// Snow lies deep enough to keep people in: 30 mm (as water).
pub const DEEP_SNOW_UM: i64 = 3_000;
/// Mist forms on calm clear nights over ground at least this damp.
const MISTY_GROUND_UM: i64 = 20_000;
/// Rain falls as snow at or below this, tenths of a degree.
pub const SNOW_AT_DC: i64 = 10;

/// The ground in words.
pub fn ground_label(soil_um: i64) -> &'static str {
    match soil_um {
        s if s >= WATERLOGGED_UM => "waterlogged",
        s if s >= 29_000 => "wet",
        s if s >= 20_000 => "moist",
        s if s >= 12_000 => "firm",
        _ => "dry",
    }
}

/// The weather this half hour.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Now {
    pub sky: Sky,
    /// Tenths of a degree C.
    pub temp_dc: i64,
    pub wind_kph: u32,
    /// Relative humidity, percent.
    pub humidity: u32,
    /// Water falling in the half hour, µm (snow as water).
    pub fall_um: i64,
}
persist_struct!(Now {
    sky,
    temp_dc,
    wind_kph,
    humidity,
    fall_um
});

/// One day's weather, for the record and the report.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DayWx {
    pub day: u64,
    pub min_dc: i64,
    pub max_dc: i64,
    /// Rain and snow (as water), µm.
    pub fall_um: i64,
    /// Half hours of each sky (by [`Sky::code`]).
    pub skies: Vec<u32>,
    /// The ground and lying snow (as water) at the end of the day.
    pub soil_um: i64,
    pub snow_um: i64,
    /// Water the sun and wind took from the ground, µm.
    pub dried_um: i64,
    /// Water that drained from the ground or ran off it (for the brooks),
    /// µm.
    pub runoff_um: i64,
    /// People who stayed in because of the weather.
    pub stayed_in: u32,
}
persist_struct!(DayWx {
    day,
    min_dc,
    max_dc,
    fall_um,
    skies,
    soil_um,
    snow_um,
    dried_um,
    runoff_um,
    stayed_in
});

/// The village's weather (`weather` save chunk, written once it has been
/// turned on).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Weather {
    pub on: bool,
    /// The spell's kind (never snow: rain falls as snow when it is cold).
    pub kind: Sky,
    /// Spells drawn so far.
    pub spell: u64,
    /// When the spell ends.
    pub spell_until: Tick,
    /// How much warmer (or colder) than usual this spell's air is, tenths
    /// of a degree.
    pub anomaly_dc: i64,
    pub spell_wind: u32,
    /// Creative override: this sky is kept until let go.
    pub hold: Option<Sky>,
    /// When the weather was last worked out.
    pub last: Tick,
    pub now: Now,
    pub soil_um: i64,
    /// Snow lying, as water (ten of snow for one of water: 100 µm of water
    /// is a millimetre of snow).
    pub snow_um: i64,
    /// Every day's weather since it was turned on.
    pub days: Vec<DayWx>,
    /// People who stayed in: evenings out, family visits, church.
    pub evenings_in: u64,
    pub visits_in: u64,
    pub church_in: u64,
}
persist_struct!(Weather {
    on,
    kind,
    spell,
    spell_until,
    anomaly_dc,
    spell_wind,
    hold,
    last,
    now,
    soil_um,
    snow_um,
    days,
    evenings_in,
    visits_in,
    church_in
});

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.weather);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Weather, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.weather != Weather::default()
}

/// `(1 - cos(pi x)) / 2` for x in sixteenths, thousandths.
const EASE: [i64; 17] = [
    0, 10, 38, 84, 146, 222, 309, 402, 500, 598, 691, 778, 854, 916, 962, 990, 1000,
];

/// Smooth rise from 0 to 1,000 as `num` goes from 0 to `den`.
fn ease(num: u64, den: u64) -> i64 {
    if den == 0 || num >= den {
        return 1000;
    }
    let x = num * 16 * 1000 / den; // sixteenths, thousandths
    let i = (x / 1000) as usize;
    let f = (x % 1000) as i64;
    EASE[i] + (EASE[i + 1] - EASE[i]) * f / 1000
}

/// The day's high and low for this kind of sky: clear skies widen the
/// usual range by a fifth, cloud narrows it by a fifth, overcast, mist and
/// rain halve it.
fn range_for(kind: Sky, max: i64, min: i64) -> (i64, i64) {
    let mid = (max + min) / 2;
    let half = (max - min) / 2;
    let half = match kind {
        Sky::Clear => half * 6 / 5,
        Sky::Cloudy => half * 4 / 5,
        _ => half / 2,
    };
    (mid + half, mid - half)
}

/// Temperature at `t` under `kind` with this spell's air, tenths of a
/// degree: from the low at sunrise up to the high at half past two, then
/// down to the next morning's low.
pub fn temp_at(t: Tick, kind: Sky, anomaly_dc: i64) -> i64 {
    let day = day_of(t);
    let m = time_of_day(t) / MIN;
    let dy = |d: u64| day_of_year(d) as usize;
    let (rise, _) = sun_times(day);
    let rise = rise / MIN;
    let base = if m >= rise && m <= PEAK_MIN {
        let (hi, lo) = range_for(kind, DAY_MAX_DC[dy(day)], DAY_MIN_DC[dy(day)]);
        lo + (hi - lo) * ease(m - rise, PEAK_MIN - rise) / 1000
    } else {
        // Cooling from the last peak to the next sunrise.
        let (peak_day, pos) = if m > PEAK_MIN {
            (day, m - PEAK_MIN)
        } else {
            (day.saturating_sub(1).max(1), m + 1440 - PEAK_MIN)
        };
        let next = peak_day + 1;
        let next_rise = sun_times(next).0 / MIN;
        let span = 1440 - PEAK_MIN + next_rise;
        let (hi, _) = range_for(kind, DAY_MAX_DC[dy(peak_day)], DAY_MIN_DC[dy(peak_day)]);
        let (_, lo) = range_for(kind, DAY_MAX_DC[dy(next)], DAY_MIN_DC[dy(next)]);
        hi - (hi - lo) * ease(pos, span) / 1000
    };
    base + anomaly_dc
}

impl Weather {
    /// Turn the weather on at `t` (or carry on after it was turned off).
    pub fn start(&mut self, seed: u64, t: Tick) {
        self.on = true;
        if self.spell == 0 {
            self.kind = Sky::Cloudy;
            self.soil_um = match season_of(day_of(t)) {
                SPRING => 26_000,
                SUMMER => 18_000,
                AUTUMN => 22_000,
                _ => 30_000,
            };
        }
        if self.spell == 0 || self.spell_until <= t {
            self.next_spell(seed, t);
        }
        self.last = t;
        self.now = self.work_out(t);
        self.note_day(t);
    }

    /// Draw the next spell, starting at `t`.
    fn next_spell(&mut self, seed: u64, t: Tick) {
        let mut rng = SimRng::stream(seed, "weather", self.spell);
        let season = season_of(day_of(t));
        let row = &TRANSITIONS[season][self.kind.code().min(6)];
        let total: u32 = row.iter().sum();
        let mut pick = rng.below(total as u64) as u32;
        let mut next = 0;
        for (i, w) in row.iter().enumerate() {
            if pick < *w {
                next = i;
                break;
            }
            pick -= w;
        }
        self.kind = Sky::ALL[next];
        let (lo, hi) = SPELL_STEPS[next];
        self.spell_until = t + rng.range(lo as i64, hi as i64) as Tick * STEP;
        // Now and then a cold snap in winter or a hot spell in summer.
        // (as often colder as warmer, so the season's average holds).
        let mut nudge = rng.range(-20, 20);
        if matches!(season, WINTER | SUMMER) && rng.chance(SNAP_CHANCE) {
            nudge += if rng.chance(50) { -30 } else { 30 };
        }
        self.anomaly_dc = (self.anomaly_dc * 3 / 4 + nudge).clamp(-80, 60);
        let (wl, wh) = SPELL_WIND[next];
        let extra = if season >= AUTUMN { 4 } else { 0 };
        self.spell_wind = (rng.range(wl, wh) + extra) as u32;
        self.spell += 1;
    }

    /// The weather at `t` from the spell in hand.
    fn work_out(&self, t: Tick) -> Now {
        let base = self.hold.unwrap_or(self.kind);
        let temp_dc = temp_at(t, base, self.anomaly_dc);
        // Held snow brings air cold enough for it to lie.
        let temp_dc = if self.hold == Some(Sky::Snow) {
            temp_dc.min(0)
        } else {
            temp_dc
        };
        let wind = self.spell_wind;
        let day = day_of(t);
        let (rise, set) = sun_times(day);
        let tod = time_of_day(t);
        let night = tod >= set + 60 * MIN || tod < rise + 120 * MIN;
        let sky = if base == Sky::Snow || (base.wet() && temp_dc <= SNOW_AT_DC) {
            Sky::Snow
        } else if self.hold.is_none()
            && matches!(base, Sky::Clear | Sky::Cloudy)
            && wind <= 10
            && night
            && season_of(day) >= AUTUMN
            && self.soil_um >= MISTY_GROUND_UM
        {
            Sky::Mist
        } else {
            base
        };
        let humidity = match sky {
            Sky::Clear => 70,
            Sky::Cloudy => 75,
            Sky::Overcast => 85,
            Sky::Mist => 100,
            _ => 95,
        };
        let humidity = if dark_at(t) && sky != Sky::Mist {
            (humidity + 10).min(100)
        } else {
            humidity
        };
        Now {
            sky,
            temp_dc,
            wind_kph: wind,
            humidity,
            fall_um: base.fall_um(),
        }
    }

    /// The half hour (or part of one) since the weather was last worked
    /// out, under the weather that held through it: rain and snow, melting,
    /// drying and draining.
    fn pass(&mut self, t: Tick) {
        let span = t.saturating_sub(self.last) as i64;
        if span == 0 {
            return;
        }
        let part = |x: i64| x * span / STEP as i64;
        let now = self.now.clone();
        let mut runoff = 0;
        let mut dried = 0;
        let fell = part(now.fall_um);
        if now.sky == Sky::Snow {
            self.snow_um += fell;
        } else {
            self.soil_um += fell;
        }
        if self.snow_um > 0 && now.temp_dc > SNOW_AT_DC {
            // Two millimetres of snow an hour for each degree above 1 °C,
            // faster in rain.
            let melt = part((now.temp_dc - SNOW_AT_DC) * 10 + now.fall_um).max(1);
            let melt = melt.min(self.snow_um);
            self.snow_um -= melt;
            self.soil_um += melt;
        }
        let light = !dark_at(self.last);
        if light && !now.sky.wet() && self.snow_um == 0 {
            let f = match now.sky {
                Sky::Clear => 5,
                Sky::Cloudy => 4,
                Sky::Overcast => 3,
                _ => 0,
            };
            // About 4 mm a day on a warm sunny summer day, half a
            // millimetre on a grey winter one.
            let et = now.temp_dc.max(0) * f / 8 + now.wind_kph as i64;
            dried = part(et).min(self.soil_um);
            self.soil_um -= dried;
        }
        if self.soil_um > FIELD_CAPACITY_UM {
            let drain = part((self.soil_um - FIELD_CAPACITY_UM) / DRAIN_PER_STEP);
            self.soil_um -= drain;
            runoff += drain;
        }
        if self.soil_um > SOIL_MAX_UM {
            runoff += self.soil_um - SOIL_MAX_UM;
            self.soil_um = SOIL_MAX_UM;
        }
        let (soil, snow) = (self.soil_um, self.snow_um);
        let d = self.day_mut(day_of(self.last));
        d.fall_um += fell;
        d.dried_um += dried;
        d.runoff_um += runoff;
        // The day's water ends with this half hour's.
        d.soil_um = soil;
        d.snow_um = snow;
        if let Some(s) = d.skies.get_mut(now.sky.code()) {
            *s += 1;
        }
    }

    /// The record for `day`, started if need be.
    fn day_mut(&mut self, day: u64) -> &mut DayWx {
        if self.days.last().is_none_or(|d| d.day < day) {
            let t = self.now.temp_dc;
            self.days.push(DayWx {
                day,
                min_dc: t,
                max_dc: t,
                skies: vec![0; Sky::ALL.len()],
                ..DayWx::default()
            });
        }
        let i = self
            .days
            .iter()
            .rposition(|d| d.day == day)
            .unwrap_or(self.days.len() - 1);
        &mut self.days[i]
    }

    fn note_day(&mut self, t: Tick) {
        let (temp, soil, snow) = (self.now.temp_dc, self.soil_um, self.snow_um);
        let d = self.day_mut(day_of(t));
        d.min_dc = d.min_dc.min(temp);
        d.max_dc = d.max_dc.max(temp);
        d.soil_um = soil;
        d.snow_um = snow;
    }

    /// Work the weather out at `t`: what the last half hour did to the
    /// ground, then the next spell if this one is over, then the sky now.
    pub fn advance(&mut self, seed: u64, t: Tick) {
        if t <= self.last {
            return;
        }
        self.pass(t);
        if self.hold.is_some() {
            // Spells wait while the sky is held.
            self.spell_until += t - self.last;
        } else {
            while self.spell_until <= t {
                let at = self.spell_until;
                self.next_spell(seed, at);
            }
        }
        self.last = t;
        self.now = self.work_out(t);
        self.note_day(t);
    }

    /// The weather in a line: "Heavy rain, 7°C, wind 32 km/h; ground wet".
    pub fn line(&self) -> String {
        let n = &self.now;
        let mut s = format!(
            "{}{}, {}, wind {} km/h; ground {}",
            capital(n.sky.label()),
            if self.hold.is_some() { " (held)" } else { "" },
            fmt_temp(n.temp_dc),
            n.wind_kph,
            ground_label(self.soil_um)
        );
        if self.snow_um > 0 {
            s.push_str(&format!(", snow lying {} mm", (self.snow_um + 99) / 100));
        } else if n.temp_dc <= 0 {
            s.push_str(", frost");
        }
        s
    }
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// Tenths of a degree in words: "7.4°C", "-1.2°C".
pub fn fmt_temp(dc: i64) -> String {
    let sign = if dc < 0 { "-" } else { "" };
    format!("{sign}{}.{}°C", dc.abs() / 10, dc.abs() % 10)
}

/// A clock time from minutes after midnight.
fn hm(m: u64) -> String {
    format!("{:02}:{:02}", m / 60, m % 60)
}

/// What kind of outing a leg is, if the weather could put someone off it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outing {
    /// An evening (or afternoon) at the pub from home.
    Pub,
    /// A service at church.
    Church,
    /// An afternoon with family in another home.
    Family,
    /// A fête (Section 68; markets go ahead in any weather, as the
    /// shopping does).
    Fete,
}

/// Whether someone who would `homebody` (0 to 9) rather stay home goes on
/// `outing` in this weather: None if they go, else why they stay in.
pub fn puts_off(now: &Now, snow_um: i64, homebody: u32, outing: Outing) -> Option<&'static str> {
    match now.sky {
        Sky::HeavyRain => Some("heavy rain"),
        Sky::Snow => Some("snow"),
        _ if snow_um >= DEEP_SNOW_UM => Some("snow lying"),
        Sky::Rain => {
            let limit = match outing {
                Outing::Pub | Outing::Fete => 5,
                Outing::Family => 4,
                Outing::Church => 10,
            };
            (homebody >= limit).then_some("rain")
        }
        _ => None,
    }
}

impl World {
    /// `SetWeather`.
    pub(crate) fn cmd_set_weather(&mut self, on: bool) -> Result<String, String> {
        if self.weather.on == on {
            return Ok(if on {
                "The weather is already on".into()
            } else {
                "The weather is already off".into()
            });
        }
        if !on {
            // What fell since the last step fell before the weather stopped.
            self.weather_to(self.tick);
            self.weather.on = false;
            // The roads are no longer worked out (nor saved).
            self.surface = Default::default();
            if self.winter.on {
                self.winter_update(self.tick, false);
            }
            return Ok("The weather is off: the sky stays as it is".into());
        }
        let t = self.tick;
        self.weather.start(self.seed, t);
        self.schedule_weather_step((t / STEP + 1) * STEP);
        if self.winter.on {
            self.winter.last_snow_um = self.weather.snow_um;
            self.winter_update(t, false);
        }
        Ok(format!("The weather is on: {}", self.weather.line()))
    }

    /// `HoldWeather`.
    pub(crate) fn cmd_hold_weather(&mut self, sky: Option<Sky>) -> Result<String, String> {
        if !self.weather.on {
            return Err("the weather is off".into());
        }
        let t = self.tick;
        // What has fallen up to now fell under the old sky.
        self.weather_to(t);
        self.weather.hold = sky;
        self.weather.now = self.weather.work_out(t);
        self.weather.note_day(t);
        if self.winter.on {
            self.winter_update(t, false);
        }
        Ok(match sky {
            Some(s) => format!("The sky is held: {}", s.label()),
            None => format!("The weather carries on: {}", self.weather.line()),
        })
    }

    /// The half-hourly weather step.
    pub(crate) fn on_weather_step(&mut self, step: u64) {
        let t = self.tick;
        if !self.weather.on || step * STEP != t {
            return;
        }
        // (Already worked out at this tick if a command came first.)
        self.weather_to(t);
        self.schedule_weather_step(t + STEP);
        self.winter_step(t);
    }

    /// The next half-hourly step at `next`, unless it is already to come
    /// (the weather turned off and on again within a half hour).
    fn schedule_weather_step(&mut self, next: Tick) {
        let scheduled = self
            .events
            .range((next, 0)..=(next, u64::MAX))
            .any(|(_, e)| matches!(e, Event::WeatherStep { .. }));
        if !scheduled {
            self.schedule(next, Event::WeatherStep { step: next / STEP });
        }
    }

    /// The weather now, if the village has weather.
    pub fn weather_now(&self) -> Option<&Now> {
        self.weather.on.then_some(&self.weather.now)
    }

    /// Lines for the village panel.
    pub fn weather_lines(&self) -> Vec<String> {
        if !self.weather.on {
            return vec![];
        }
        let day = day_of(self.tick);
        let (rise, set) = sun_times(day);
        let w = &self.weather;
        let mut out = vec![format!("Weather: {}", w.line())];
        out.push(format!(
            "Sunrise {}, sunset {}{}",
            hm(rise / MIN),
            hm(set / MIN),
            if summer_time(day) { " (BST)" } else { "" }
        ));
        let stayed = w.evenings_in + w.visits_in + w.church_in;
        if stayed > 0 {
            out.push(format!(
                "Stayed in for the weather: {} evenings out, {} family visits, {} church",
                w.evenings_in, w.visits_in, w.church_in
            ));
        }
        out
    }

    /// The outing `rid` is about to set off on from `here`, if the weather
    /// could put them off it: from their own home, nobody with them, to the
    /// pub or church for pleasure, or a retired person's afternoon with
    /// family (the leg after it brings them home).
    fn outing(&self, rid: ResidentId, here: PlaceId, idx: usize) -> Option<Outing> {
        let r = self.resident(rid);
        let act = r.plan.get(idx)?;
        if here != r.home || !act.carry.is_empty() {
            return None;
        }
        if self.fete_leg(rid, idx) {
            return Some(Outing::Fete);
        }
        match (act.purpose, self.place(act.dest).kind) {
            (Purpose::Leisure, PlaceKind::Pub) => Some(Outing::Pub),
            (Purpose::Leisure, PlaceKind::Church) => Some(Outing::Church),
            (Purpose::Visit, PlaceKind::Home)
                if ec_sim_folk::people::is_retired(r.age)
                    && act.dest != r.home
                    && r.plan
                        .get(idx + 1)
                        .is_some_and(|n| n.dest == r.home && n.purpose == Purpose::Home) =>
            {
                Some(Outing::Family)
            }
            _ => None,
        }
    }

    /// Deciding at the door: `rid` is about to leave `here` on plan leg
    /// `idx`. True if the weather keeps them in (the leg is passed over
    /// and noted).
    pub(crate) fn stays_in(&mut self, rid: ResidentId, here: PlaceId, idx: usize) -> bool {
        if !self.weather.on {
            return false;
        }
        let Some(outing) = self.outing(rid, here, idx) else {
            return false;
        };
        let homebody = self.resident(rid).traits.homebody;
        let Some(why) = puts_off(&self.weather.now, self.weather.snow_um, homebody, outing) else {
            return false;
        };
        let dest = self.resident(rid).plan[idx].dest;
        let note = format!("stayed in: {why}");
        self.log(format!(
            "{rid} {note} (not going to {})",
            self.place(dest).name
        ));
        self.step_note(rid, dest, &note);
        self.residents[rid.index()].last_note = note;
        self.residents[rid.index()].plan_idx += 1;
        match outing {
            Outing::Pub => self.weather.evenings_in += 1,
            Outing::Church => self.weather.church_in += 1,
            Outing::Family => self.weather.visits_in += 1,
            Outing::Fete => self.event_stayed_in(rid, dest),
        }
        let t = self.tick;
        self.weather.day_mut(day_of(t)).stayed_in += 1;
        true
    }

    /// Weather checks: the ground and snow in range, the sky consistent
    /// with the temperature, and a step to come while it is on.
    pub(crate) fn weather_violations(&self) -> Vec<String> {
        let w = &self.weather;
        let mut v = vec![];
        if !(0..=SOIL_MAX_UM).contains(&w.soil_um) {
            v.push(format!(
                "weather: ground water {} µm out of range",
                w.soil_um
            ));
        }
        if w.snow_um < 0 {
            v.push(format!("weather: snow lying {} µm", w.snow_um));
        }
        if w.now.sky == Sky::Snow && w.now.temp_dc > SNOW_AT_DC && w.hold != Some(Sky::Snow) {
            v.push(format!(
                "weather: snow falling at {}",
                fmt_temp(w.now.temp_dc)
            ));
        }
        if w.kind == Sky::Snow {
            v.push("weather: a spell of snow (snow is rain in the cold)".into());
        }
        if w.on {
            // The next step; or, worked out early this very half hour (a
            // command first), this half hour's own step still to run.
            let due = (w.last / STEP + 1) * STEP;
            let at = |t: Tick| {
                self.events
                    .range((t, 0)..=(t, u64::MAX))
                    .any(|(_, e)| matches!(e, Event::WeatherStep { step } if *step * STEP == t))
            };
            let pending =
                at(due) || (w.last.is_multiple_of(STEP) && w.last == self.tick && at(w.last));
            if !pending {
                v.push("weather: on, with no half-hourly step to come".into());
            }
        }
        v
    }
}

/// Run the weather alone (no village) from game day 1 for `days` days with
/// `seed`, as the village would: for the report's climate checks.
pub fn run_alone(seed: u64, days: u64) -> Weather {
    let mut w = Weather::default();
    w.start(seed, 0);
    let mut t = STEP;
    while t <= days * TICKS_PER_DAY {
        w.advance(seed, t);
        t += STEP;
    }
    w
}
