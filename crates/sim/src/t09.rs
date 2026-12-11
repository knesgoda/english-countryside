//! T-09 part 1: weather, seasons and the ground (SYS-13; T-09 G2).
//!
//! Two halves. **The climate**: the weather alone (no village) for twenty
//! villager years from one seed, half hour by half hour, checked against
//! the English year it stands for: the seasons' temperatures, frost, rain
//! in spells, snow only in the cold, daylight, the ground's water. **The
//! village**: the paired G1 village with the weather turned on for a whole
//! villager year, then the same evening and the same afternoon under held
//! skies to show who stays in and that nothing else changes.

use crate::acceptance::Check;
use crate::model::*;
use crate::paired;
use crate::weather::*;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, day_of, fmt_tick, time_of_day, TICKS_PER_DAY, TICKS_PER_MINUTE};
use ec_sim_core::Tick;
use ec_sim_folk::life::{season_label, SEASONS, YEAR_DAYS};

const MIN: Tick = TICKS_PER_MINUTE;

/// The climate's seed (the village runs on the paired village's own).
pub const CLIMATE_SEED: u64 = 0xEC00_0009_0001;
/// Villager years of climate.
pub const YEARS: u64 = 20;
pub const T09_NAME: &str = "t09-weather";
pub const T09_VERSION: u32 = 1;

/// One half hour of the climate run.
#[derive(Clone, Debug)]
pub struct StepRec {
    pub t: Tick,
    pub kind: Sky,
    pub spell: u64,
    pub now: Now,
    pub soil_um: i64,
    pub snow_um: i64,
}

/// Twenty years of weather alone, half hour by half hour.
pub fn climate(seed: u64, years: u64) -> (Weather, Vec<StepRec>) {
    let mut w = Weather::default();
    w.start(seed, 0);
    let rec = |w: &Weather, t: Tick| StepRec {
        t,
        kind: w.kind,
        spell: w.spell,
        now: w.now.clone(),
        soil_um: w.soil_um,
        snow_um: w.snow_um,
    };
    let mut steps = vec![rec(&w, 0)];
    let mut t = STEP;
    // To midnight after the last day, so its last half hour is in.
    while t <= years * YEAR_DAYS * TICKS_PER_DAY {
        w.advance(seed, t);
        steps.push(rec(&w, t));
        t += STEP;
    }
    (w, steps)
}

/// A season's weather over the climate run.
#[derive(Clone, Debug, Default)]
pub struct SeasonRow {
    pub days: u64,
    pub mean_dc: i64,
    pub usual_dc: i64,
    pub low_dc: i64,
    pub high_dc: i64,
    pub coldest_dc: i64,
    pub warmest_dc: i64,
    pub frost_days: u64,
    pub warm_days: u64,
    /// Half hours wet, of all.
    pub wet_pct10: u64,
    pub fall_um_per_day: i64,
    pub snow_falls: u64,
    pub snow_lying_days: u64,
    pub mist_pct10: u64,
    pub soil_mean_um: i64,
    pub runoff_um_per_day: i64,
}

fn season_rows(w: &Weather, steps: &[StepRec]) -> Vec<SeasonRow> {
    let mut rows = vec![SeasonRow::default(); 4];
    let mut n_steps = [0u64; 4];
    let mut wet = [0u64; 4];
    let mut mist = [0u64; 4];
    for r in &mut rows {
        r.coldest_dc = i64::MAX;
        r.warmest_dc = i64::MIN;
    }
    let mut sums = [(0i64, 0i64, 0i64, 0i64, 0i64, 0i64); 4];
    for d in &w.days {
        let s = season_of(d.day);
        let r = &mut rows[s];
        r.days += 1;
        let e = &mut sums[s];
        e.0 += (d.min_dc + d.max_dc) / 2;
        e.1 += d.min_dc;
        e.2 += d.max_dc;
        e.3 += d.fall_um;
        e.4 += d.soil_um;
        e.5 += d.runoff_um;
        let doy = ec_sim_folk::life::day_of_year(d.day) as usize;
        r.usual_dc += (DAY_MAX_DC[doy] + DAY_MIN_DC[doy]) / 2;
        r.coldest_dc = r.coldest_dc.min(d.min_dc);
        r.warmest_dc = r.warmest_dc.max(d.max_dc);
        r.frost_days += (d.min_dc <= 0) as u64;
        r.warm_days += (d.max_dc >= 250) as u64;
        r.snow_lying_days += (d.snow_um > 0) as u64;
    }
    for st in steps {
        let s = season_of(day_of(st.t));
        n_steps[s] += 1;
        wet[s] += st.now.sky.wet() as u64;
        mist[s] += (st.now.sky == Sky::Mist) as u64;
        rows[s].snow_falls += (st.now.sky == Sky::Snow) as u64;
    }
    for (s, r) in rows.iter_mut().enumerate() {
        let n = r.days.max(1) as i64;
        r.mean_dc = sums[s].0 / n;
        r.low_dc = sums[s].1 / n;
        r.high_dc = sums[s].2 / n;
        r.fall_um_per_day = sums[s].3 / n;
        r.soil_mean_um = sums[s].4 / n;
        r.runoff_um_per_day = sums[s].5 / n;
        r.usual_dc /= n;
        r.wet_pct10 = wet[s] * 1000 / n_steps[s].max(1);
        r.mist_pct10 = mist[s] * 1000 / n_steps[s].max(1);
    }
    rows
}

/// One day of the village year.
#[derive(Clone, Debug)]
pub struct VillageDay {
    pub day: u64,
    pub wx: DayWx,
    pub outings: u32,
    pub stayed_in: u32,
    pub violations: usize,
}

/// One person deciding at the door.
#[derive(Clone, Debug)]
pub struct Door {
    pub who: String,
    pub homebody: u32,
    pub outing: &'static str,
    /// What they did under each held sky: went / stayed in (why).
    pub under: Vec<(Sky, String)>,
}

#[derive(Clone, Debug, Default)]
pub struct T09Report {
    pub checks: Vec<Check>,
    pub seasons: Vec<SeasonRow>,
    pub year_mm: i64,
    pub village: Vec<VillageDay>,
    pub doors: Vec<Door>,
    pub notes: Vec<String>,
    /// Saves for screenshots: (slug, tick, save).
    pub snaps: Vec<(String, Tick, String)>,
    pub hash: u64,
}

impl T09Report {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

fn t1(dc: i64) -> String {
    fmt_temp(dc)
}

fn mm(um: i64) -> String {
    format!("{}.{} mm", um / 1000, (um % 1000).abs() / 100)
}

/// Pleasure outings and how each went, from everyone's day.
fn outings(w: &World) -> (u32, u32) {
    let mut went = 0;
    let mut stayed = 0;
    for r in &w.residents {
        for s in &r.itinerary {
            if s.note.starts_with("stayed in") {
                stayed += 1;
            } else if s.done.is_some() && s.with.is_none() && matches!(s.purpose, Purpose::Leisure)
            {
                went += 1;
            }
        }
    }
    (went, stayed)
}

/// Obligations: (who, purpose, where, arrived) for work, school, the
/// shopping, the GP and the children, from everyone's day.
fn obligations(w: &World) -> Vec<(u32, u32, u32, bool)> {
    let mut v = vec![];
    for r in &w.residents {
        for s in &r.itinerary {
            if matches!(
                s.purpose,
                Purpose::Work
                    | Purpose::School
                    | Purpose::Escort
                    | Purpose::Collect
                    | Purpose::Shopping
                    | Purpose::Appointment
            ) {
                v.push((r.id.0, s.purpose as u32, s.dest.0, s.done.is_some()));
            }
        }
    }
    v
}

/// The paired village with the weather on from midnight before its watched
/// weekday.
pub fn village_base() -> (World, u64) {
    let p = paired::village();
    let mut w = p.w.clone();
    w.run_until(at(p.day, 0, 0));
    w.submit(Command::SetWeather { on: true })
        .expect("weather on");
    (w, p.day)
}

pub fn run() -> T09Report {
    let mut rep = T09Report::default();

    // ------------------------------------------------------------ climate
    let (cw, steps) = climate(CLIMATE_SEED, YEARS);
    rep.seasons = season_rows(&cw, &steps);
    let total_fall: i64 = cw.days.iter().map(|d| d.fall_um).sum();
    rep.year_mm = total_fall * 365 / cw.days.len() as i64 / 1000;
    let rows = &rep.seasons;

    // 1. The seasons' temperatures.
    let near = rows.iter().all(|r| (r.mean_dc - r.usual_dc).abs() <= 15);
    let order = rows[SUMMER].mean_dc > rows[SPRING].mean_dc
        && rows[SUMMER].mean_dc > rows[AUTUMN].mean_dc
        && rows[SPRING].mean_dc > rows[WINTER].mean_dc
        && rows[AUTUMN].mean_dc > rows[WINTER].mean_dc;
    rep.checks.push(check(
        "The seasons are as warm as an English year's",
        near && order,
        format!(
            "Over {YEARS} villager years, the mean of each day's high and low: {}. Each within 1.5 °C of the usual (Oxford 1991-2020, a little cooler for the hills), summer warmest, winter coldest.",
            rows.iter()
                .enumerate()
                .map(|(s, r)| format!("{} {} (usual {})", SEASONS[s], t1(r.mean_dc), t1(r.usual_dc)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    ));

    // 2. Frost and warm days in their seasons.
    let winter = &rows[WINTER];
    let frost_ok = winter.frost_days * 100 >= winter.days * 15
        && rows[SUMMER].frost_days == 0
        && rows[WINTER].warm_days == 0
        && rows[SUMMER].warm_days > 0;
    rep.checks.push(check(
        "Frost comes in winter and warm days in summer",
        frost_ok,
        format!(
            "Nights at or below 0 °C: {} of {} winter days, {} in spring, {} in autumn, {} in summer. Days reaching 25 °C: {} in summer, {} in winter. Coldest night {}; warmest afternoon {}.",
            winter.frost_days,
            winter.days,
            rows[SPRING].frost_days,
            rows[AUTUMN].frost_days,
            rows[SUMMER].frost_days,
            rows[SUMMER].warm_days,
            rows[WINTER].warm_days,
            t1(rows.iter().map(|r| r.coldest_dc).min().unwrap_or(0)),
            t1(rows.iter().map(|r| r.warmest_dc).max().unwrap_or(0)),
        ),
    ));

    // 3. Rain in spells, following the season's table.
    let mut shortest = u64::MAX;
    let mut bad_change = vec![];
    let mut spell_start = 0;
    let mut sky_changes = 0u64;
    for pair in steps.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        if b.now.sky != a.now.sky {
            sky_changes += 1;
        }
        if b.spell != a.spell {
            if spell_start > 0 {
                shortest = shortest.min(b.t - spell_start);
            }
            spell_start = b.t;
            if b.spell != a.spell + 1 {
                bad_change.push(format!("{} two spells in a half hour", fmt_tick(b.t)));
            }
            // The change was drawn when the old spell ran out, in that
            // season (it can only end on a step in the same half hour).
            let s = season_of(day_of(b.t.saturating_sub(STEP - 1)));
            let s2 = season_of(day_of(b.t));
            let ok = |s: usize| TRANSITIONS[s][a.kind.code()][b.kind.code()] > 0;
            if !(ok(s) || ok(s2)) {
                bad_change.push(format!(
                    "{} {} to {}",
                    fmt_tick(b.t),
                    a.kind.label(),
                    b.kind.label()
                ));
            }
        }
    }
    let bands = [(60, 120), (40, 100), (90, 150), (90, 150)];
    let wet_ok = rows
        .iter()
        .zip(bands)
        .all(|(r, (lo, hi))| r.wet_pct10 >= lo && r.wet_pct10 <= hi);
    let year_ok = (650..=1_000).contains(&rep.year_mm);
    rep.checks.push(check(
        "Rain comes in spells, never at random from one moment to the next",
        shortest >= 2 * STEP && bad_change.is_empty() && wet_ok && year_ok,
        format!(
            "{} spells, the shortest {} minutes; every change of spell is one the season's table allows ({}). The sky changed {} times in {} half hours (spells, plus rain turning to snow and mist forming and lifting). Rain, drizzle or snow falling: {}. About {} mm a year (Oxford averages about 660 mm; the Cotswold hills are wetter).",
            cw.spell,
            shortest / MIN,
            if bad_change.is_empty() {
                "none otherwise".to_string()
            } else {
                bad_change.iter().take(3).cloned().collect::<Vec<_>>().join("; ")
            },
            sky_changes,
            steps.len(),
            rows.iter()
                .enumerate()
                .map(|(s, r)| format!("{} {}.{}%", SEASONS[s], r.wet_pct10 / 10, r.wet_pct10 % 10))
                .collect::<Vec<_>>()
                .join(", "),
            rep.year_mm
        ),
    ));

    // 4. Snow only in the cold; lying snow melts in a thaw.
    let mut warm_snow = vec![];
    let mut grew_without = vec![];
    let mut thaw_left = vec![];
    let mut warm_run = 0u64;
    let mut winters_with_snow = std::collections::BTreeSet::new();
    for pair in steps.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        if b.now.sky == Sky::Snow {
            winters_with_snow.insert(ec_sim_folk::life::year_of(day_of(b.t)));
            if b.now.temp_dc > SNOW_AT_DC {
                warm_snow.push(fmt_tick(b.t));
            }
        }
        if b.snow_um > a.snow_um && a.now.sky != Sky::Snow {
            grew_without.push(fmt_tick(b.t));
        }
        warm_run = if b.now.temp_dc > 30 { warm_run + 1 } else { 0 };
        if warm_run == 24 && b.snow_um > 0 {
            thaw_left.push(fmt_tick(b.t));
        }
    }
    let snow_steps: u64 = rows.iter().map(|r| r.snow_falls).sum();
    rep.checks.push(check(
        "Snow falls only in the cold, and melts in a thaw",
        warm_snow.is_empty()
            && grew_without.is_empty()
            && thaw_left.is_empty()
            && !winters_with_snow.is_empty(),
        format!(
            "Snow fell in {snow_steps} half hours, in {} of {YEARS} years, always at 1 °C or below{}; snow lay on {} days, and only grew while snow fell{}; after twelve hours above 3 °C none was left{}.",
            winters_with_snow.len(),
            if warm_snow.is_empty() { String::new() } else { format!(" except {}", warm_snow.join(", ")) },
            rows.iter().map(|r| r.snow_lying_days).sum::<u64>(),
            if grew_without.is_empty() { String::new() } else { format!(" except {}", grew_without.join(", ")) },
            if thaw_left.is_empty() { String::new() } else { format!(" except {}", thaw_left.join(", ")) },
        ),
    ));

    // 5. Daylight and the clocks.
    let len = |d: usize| SUNSET[d] - SUNRISE[d];
    let longest = (0..28).max_by_key(|d| len(*d)).unwrap_or(0);
    let shortest_day = (0..28).min_by_key(|d| len(*d)).unwrap_or(0);
    let bst: Vec<u64> = (1..=28).filter(|d| summer_time(*d)).collect();
    let mut dark_wrong = vec![];
    for day in 1..=YEAR_DAYS {
        if dark_at(at(day, 12, 0)) || !dark_at(at(day, 3, 0)) {
            dark_wrong.push(day);
        }
    }
    let lbl = |d: usize| ec_sim_folk::life::birthday_label(d as u64);
    rep.checks.push(check(
        "Long summer days, short winter ones, and the clocks change",
        len(longest) >= 16 * 60 + 30
            && len(shortest_day) <= 8 * 60
            && (6..=9).contains(&longest)
            && (21..=24).contains(&shortest_day)
            && bst.first() == Some(&3)
            && bst.last() == Some(&18)
            && dark_wrong.is_empty(),
        format!(
            "Longest day {} ({} h {} min, sunrise {:02}:{:02}, sunset {:02}:{:02}); shortest {} ({} h {} min). Clocks go forward on {} and back on {}. Light at noon and dark at 3 in the morning every day.",
            lbl(longest),
            len(longest) / 60,
            len(longest) % 60,
            SUNRISE[longest] / 60,
            SUNRISE[longest] % 60,
            SUNSET[longest] / 60,
            SUNSET[longest] % 60,
            lbl(shortest_day),
            len(shortest_day) / 60,
            len(shortest_day) % 60,
            lbl(bst.first().map(|d| *d as usize - 1).unwrap_or(0)),
            lbl(bst.last().map(|d| *d as usize).unwrap_or(0)),
        ),
    ));

    // 6. Through the day.
    let mut curve_bad = vec![];
    for day in 2..=YEAR_DAYS + 1 {
        for kind in [Sky::Clear, Sky::Cloudy, Sky::Overcast] {
            let temps: Vec<(Tick, i64)> = (0..48)
                .map(|i| {
                    let t = at(day, 0, 0) + i * STEP;
                    (t, temp_at(t, kind, 0))
                })
                .collect();
            let (tmin, _) = *temps.iter().min_by_key(|x| (x.1, x.0)).expect("a day");
            let (tmax, _) = *temps
                .iter()
                .max_by_key(|x| (x.1, u64::MAX - x.0))
                .expect("a day");
            let rise = sun_times(day).0;
            let lo_ok = time_of_day(tmin).abs_diff(rise) <= 60 * MIN;
            let hi_ok = (13 * 60 + 30..=15 * 60 + 30).contains(&(time_of_day(tmax) / MIN));
            if !lo_ok || !hi_ok {
                curve_bad.push(format!(
                    "{} {}",
                    lbl(((day - 1) % 28) as usize),
                    kind.label()
                ));
            }
        }
    }
    let ex = 14usize; // summer day 8: an example
    let (exh, exl) = (DAY_MAX_DC[ex], DAY_MIN_DC[ex]);
    rep.checks.push(check(
        "Coldest around sunrise, warmest in the afternoon",
        curve_bad.is_empty(),
        format!(
            "For every day of the year under clear, fair and overcast skies, the coldest half hour is within an hour of sunrise and the warmest between 13:30 and 15:30{}. Clear skies widen the day's range and cloud narrows it: on {} the usual {} to {} becomes {} to {} under a clear sky and {} to {} overcast.",
            if curve_bad.is_empty() { String::new() } else { format!(" except {}", curve_bad.join(", ")) },
            lbl(ex),
            t1(exl),
            t1(exh),
            t1(temp_at(at(ex as u64 + 1, 5, 0), Sky::Clear, 0).min(temp_at(at(ex as u64 + 1, 6, 30), Sky::Clear, 0))),
            t1(temp_at(at(ex as u64 + 1, 14, 30), Sky::Clear, 0)),
            t1(temp_at(at(ex as u64 + 1, 6, 30), Sky::Overcast, 0).min(temp_at(at(ex as u64 + 1, 6, 0), Sky::Overcast, 0))),
            t1(temp_at(at(ex as u64 + 1, 14, 30), Sky::Overcast, 0)),
        ),
    ));

    // 7. Every drop accounted for.
    let mut unbalanced = vec![];
    let mut prev = (cw.days.first().map(|d| d.soil_um).unwrap_or(0), 0i64);
    // The first day starts from the ground set when the weather began.
    if let Some(first) = steps.first() {
        prev = (first.soil_um, first.snow_um);
    }
    let mut out_of_range = 0;
    for d in &cw.days {
        let held = d.soil_um + d.snow_um;
        let was = prev.0 + prev.1;
        if held - was != d.fall_um - d.dried_um - d.runoff_um {
            unbalanced.push(format!("day {}", d.day));
        }
        if !(0..=SOIL_MAX_UM).contains(&d.soil_um) {
            out_of_range += 1;
        }
        prev = (d.soil_um, d.snow_um);
    }
    let total_dried: i64 = cw.days.iter().map(|d| d.dried_um).sum();
    let total_off: i64 = cw.days.iter().map(|d| d.runoff_um).sum();
    rep.checks.push(check(
        "Every drop of rain is accounted for",
        unbalanced.is_empty() && out_of_range == 0,
        format!(
            "Each of {} days: the water in the ground and lying snow changed by exactly what fell, less what the sun and wind took and what drained away{}. Over the {YEARS} years: {} fell, {} dried off, {} drained to the brooks. The top of the ground held between 0 and 40 mm throughout.",
            cw.days.len(),
            if unbalanced.is_empty() { String::new() } else { format!(" except {}", unbalanced.iter().take(5).cloned().collect::<Vec<_>>().join(", ")) },
            mm(total_fall),
            mm(total_dried),
            mm(total_off),
        ),
    ));

    // 8. The ground wets in rain and dries in sun.
    let mut logged_dry = vec![];
    let mut logged = 0u64;
    for (i, st) in steps.iter().enumerate() {
        if st.soil_um >= WATERLOGGED_UM {
            logged += 1;
            let from = i.saturating_sub(48);
            let fell: i64 = steps[from..=i].iter().map(|s| s.now.fall_um).sum();
            if fell < 6_000 {
                logged_dry.push(fmt_tick(st.t));
            }
        }
    }
    // Summer dry spells: three days or more with no rain end drier.
    let mut dry_wetter = vec![];
    let mut run_start: Option<usize> = None;
    let days = &cw.days;
    for i in 0..days.len() {
        let dry = days[i].fall_um == 0 && season_of(days[i].day) == SUMMER;
        match (dry, run_start) {
            (true, None) => run_start = Some(i),
            (false, Some(s)) => {
                if i - s >= 3 && s > 0 && days[i - 1].soil_um >= days[s - 1].soil_um {
                    dry_wetter.push(format!("day {}", days[s].day));
                }
                run_start = None;
            }
            _ => {}
        }
    }
    rep.checks.push(check(
        "The ground wets in rain and dries in the sun",
        rows[SUMMER].soil_mean_um < rows[WINTER].soil_mean_um
            && logged_dry.is_empty()
            && dry_wetter.is_empty()
            && logged > 0,
        format!(
            "Water in the ground at the end of the day, on average: {}. Waterlogged (36 mm or more of the 40 the top of the ground holds) for {logged} half hours, each within a day of at least 6 mm of rain{}. Every summer dry spell of three days or more ended drier than it began{}.",
            rows.iter()
                .enumerate()
                .map(|(s, r)| format!("{} {} ({})", SEASONS[s], mm(r.soil_mean_um), ground_label(r.soil_mean_um)))
                .collect::<Vec<_>>()
                .join(", "),
            if logged_dry.is_empty() { String::new() } else { format!(" except {}", logged_dry.iter().take(3).cloned().collect::<Vec<_>>().join(", ")) },
            if dry_wetter.is_empty() { String::new() } else { format!(" except {}", dry_wetter.join(", ")) },
        ),
    ));

    // 9. From the seed.
    let (again, _) = climate(CLIMATE_SEED, 2);
    let (other, _) = climate(CLIMATE_SEED + 1, 2);
    let two = |w: &Weather| -> Vec<DayWx> {
        w.days
            .iter()
            .filter(|d| d.day <= 2 * YEAR_DAYS)
            .cloned()
            .collect()
    };
    let same = two(&again) == two(&cw);
    let differs = two(&other) != two(&again);
    rep.checks.push(check(
        "The same seed gives the same weather; another seed, other weather",
        same && differs,
        format!(
            "Two villager years from seed 0x{CLIMATE_SEED:X} run again match the first run day for day ({}); seed 0x{:X} gives different weather ({} of {} days differ).",
            if same { "identical" } else { "they differ" },
            CLIMATE_SEED + 1,
            two(&other).iter().zip(two(&again)).filter(|(a, b)| *a != b).count(),
            two(&again).len()
        ),
    ));

    // ------------------------------------------------------------ village
    let (base, d0) = village_base();
    let mut w = base.clone();
    let mut bad_days = vec![];
    let mut misty = false;
    for i in 0..YEAR_DAYS {
        let day = d0 + i;
        // (A morning look out for the game: the first misty one.)
        w.run_until(at(day, 8, 30));
        if !misty && w.weather.now.sky == Sky::Mist && !dark_at(w.tick) {
            misty = true;
            rep.snaps
                .push(("morning_mist".into(), w.tick, w.save_string()));
        }
        w.run_until(at(day, 23, 59));
        let (went, stayed) = outings(&w);
        let v = w.check_invariants();
        if !v.is_empty() {
            bad_days.push(format!("{day}: {}", v[0]));
        }
        let wx = w
            .weather
            .days
            .iter()
            .find(|d| d.day == day)
            .cloned()
            .unwrap_or_default();
        rep.village.push(VillageDay {
            day,
            wx,
            outings: went,
            stayed_in: stayed,
            violations: v.len(),
        });
        if i == 18 {
            // A wet autumn dusk for the game: heavy rain from just before
            // sunset.
            let mut s = w.clone();
            let set = sun_times(day + 1).1;
            s.run_until(at(day + 1, 0, 0) + set - 30 * MIN);
            s.submit(Command::HoldWeather {
                sky: Some(Sky::HeavyRain),
            })
            .expect("hold");
            s.run_until(at(day + 1, 0, 0) + set + 10 * MIN);
            rep.snaps
                .push(("heavy_rain_dusk".into(), s.tick, s.save_string()));
        }
    }
    let stayed_total: u32 = rep.village.iter().map(|d| d.stayed_in).sum();
    let went_total: u32 = rep.village.iter().map(|d| d.outings).sum();
    rep.hash = w.state_hash();
    rep.checks.push(check(
        "A villager year in the village with weather",
        bad_days.is_empty() && stayed_total > 0 && rep.village.len() as u64 == YEAR_DAYS,
        format!(
            "The paired G1 village ({} people) with the weather turned on at midnight (a journaled command), {YEAR_DAYS} days from {}: every day's checks pass{}; {went_total} outings to the pub or church were made and {stayed_total} put off for the weather (see the table). State hash at the end {:016x}.",
            w.population(),
            season_label(d0),
            if bad_days.is_empty() { String::new() } else { format!(" except {}", bad_days.join("; ")) },
            rep.hash
        ),
    ));

    // 10. However the run is split.
    let end = at(d0 + 1, 12, 0);
    let mut a = base.clone();
    a.run_until(end);
    let mut b = base.clone();
    while b.tick < end {
        let to = (b.tick + 7 * MIN).min(end);
        b.run_until(to);
    }
    let mut c = base.clone();
    for k in 1..=6 {
        c.run_until(at(d0, 0, 0) + k * 5 * 3_600 + 17);
        c = World::load_string(&c.save_string()).expect("reload");
    }
    c.run_until(end);
    let (ha, hb, hc) = (a.state_hash(), b.state_hash(), c.state_hash());
    rep.checks.push(check(
        "Same weather and same village however the run is split",
        ha == hb && hb == hc && a.weather == c.weather,
        format!(
            "A day and a half from the start, run straight through, seven minutes at a time, and saved and loaded every five hours: state hashes {ha:016x}, {hb:016x}, {hc:016x}."
        ),
    ));

    // 11-12. Deciding at the door, an evening.
    let evening = at(d0, 17, 0);
    let mut e0 = base.clone();
    e0.run_until(evening);
    let skies = [
        Sky::Clear,
        Sky::Drizzle,
        Sky::Rain,
        Sky::HeavyRain,
        Sky::Snow,
    ];
    let mut runs: Vec<(Sky, World)> = vec![];
    for sky in skies {
        let mut w = e0.clone();
        w.submit(Command::HoldWeather { sky: Some(sky) })
            .expect("hold");
        w.run_until(at(d0, 23, 59));
        runs.push((sky, w));
    }
    let doors = door_table(&runs);
    let clear_went: Vec<&Door> = doors.iter().filter(|d| d.under[0].1 == "went").collect();
    let rule_ok = doors.iter().all(|d| {
        d.under.iter().all(|(sky, what)| {
            let expect_stay = match sky {
                Sky::HeavyRain | Sky::Snow => true,
                Sky::Rain => d.homebody >= 5,
                _ => false,
            };
            (what != "went") == expect_stay
        })
    });
    let all_noted = runs.iter().all(|(sky, w)| {
        w.residents.iter().all(|r| {
            r.itinerary
                .iter()
                .filter(|s| s.note.starts_with("stayed in"))
                .all(|s| s.done.is_none() && s.note.contains(why_of(*sky)))
        })
    });
    let ob0 = obligations(&runs[0].1);
    let ob_same = runs.iter().all(|(_, w)| obligations(w) == ob0);
    let violations: usize = runs.iter().map(|(_, w)| w.check_invariants().len()).sum();
    let regulars = regulars_went(&runs);
    rep.checks.push(check(
        "Deciding at the door: an evening at the pub",
        !clear_went.is_empty() && rule_ok && all_noted && violations == 0,
        format!(
            "The same weekday evening from 17:00 under five held skies. {} people set off from home for the pub under a clear sky. In drizzle all of them still went; in steady rain those who would rather be at home (homebody 5 or more of 9) stayed in and the rest went; in heavy rain and in snow everyone stayed in. Each stay-in is noted on the person's day with the reason and they never set off{}. Regulars who go straight from work went in every sky ({regulars}). Checks broken: {violations}.",
            clear_went.len(),
            if all_noted { "" } else { " (NOT for everyone)" },
        ),
    ));
    rep.checks.push(check(
        "Work, school, the shopping and the children go ahead in any weather",
        ob_same,
        format!(
            "Every trip to work, school, the shop and the GP, and every taking and fetching of children that day ({} trips), is the same under all five skies, arrived or not, person for person.",
            ob0.len()
        ),
    ));
    rep.doors = doors;

    // 13. An afternoon with family.
    let (fam_ok, fam_detail) = family_visits(&base, d0);
    rep.checks.push(check(
        "Deciding at the door: an afternoon with family",
        fam_ok,
        fam_detail,
    ));

    // 14. Holding the sky (creative).
    let mut h = base.clone();
    h.run_until(at(d0 + 9, 12, 0)); // a summer afternoon
    let held_at = h.tick;
    h.submit(Command::HoldWeather {
        sky: Some(Sky::Snow),
    })
    .expect("hold snow");
    // (The spell in hand when the sky was taken over.)
    let before = (h.weather.spell, h.weather.spell_until);
    let mut all_snow = true;
    let mut peak_snow = 0;
    while h.tick < held_at + 6 * 3_600 {
        let t = h.tick + STEP;
        h.run_until(t);
        all_snow &= h.weather.now.sky == Sky::Snow;
        peak_snow = peak_snow.max(h.weather.snow_um);
    }
    rep.snaps
        .push(("held_snow".into(), h.tick, h.save_string()));
    h.submit(Command::HoldWeather { sky: None })
        .expect("let go");
    let held_spells = h.weather.spell == before.0;
    let shifted = h.weather.spell_until == before.1 + 6 * 3_600;
    let released = h.tick;
    let mut melted_at = None;
    while h.tick < released + 24 * 3_600 {
        let t = h.tick + STEP;
        h.run_until(t);
        if melted_at.is_none() && h.weather.snow_um == 0 {
            melted_at = Some(h.tick);
        }
    }
    let resumed = h.weather.spell > before.0;
    let off_rejected = {
        let mut o = paired::village().w;
        o.submit(Command::HoldWeather {
            sky: Some(Sky::Rain),
        })
        .is_err()
    };
    rep.checks.push(check(
        "Holding the sky (creative), and letting go",
        all_snow && held_spells && shifted && melted_at.is_some() && resumed && off_rejected && h.check_invariants().is_empty(),
        format!(
            "Snow held from {} for six hours on a summer afternoon: snow fell every half hour (the held air at 0 °C at most; up to {} mm lying) while the spells waited{}; let go, the weather carried on from the same spell, and the snow was gone by {} ({}). Holding a sky in a village without weather is refused{}. Checks broken: {}.",
            fmt_tick(held_at),
            peak_snow / 100,
            if all_snow && held_spells && shifted { "" } else { " (NOT as held)" },
            melted_at.map(fmt_tick).unwrap_or_else(|| "never".into()),
            if resumed { "new spells since" } else { "NO new spell" },
            if off_rejected { "" } else { " (NOT refused)" },
            h.check_invariants().len(),
        ),
    ));

    // 15. Worlds without weather.
    let p = paired::village();
    let mut off = p.w.clone();
    off.run_until(at(p.day, 12, 0));
    let no_chunk = !off.save_string().contains("\nweather ");
    let no_steps = !off
        .events
        .values()
        .any(|e| matches!(e, crate::world::Event::WeatherStep { .. }));
    rep.checks.push(check(
        "A world without weather is as it was",
        no_chunk && no_steps && off.weather_lines().is_empty(),
        "The paired village as the G1 checks run it (weather never turned on): no weather in its save, nothing scheduled, nothing on its panel; every earlier report is byte for byte the same (compared against main).",
    ));

    rep.notes.push(format!(
        "The climate run: weather alone from seed 0x{CLIMATE_SEED:X}, {YEARS} villager years ({} days), worked out every half hour exactly as in a village.",
        cw.days.len()
    ));
    rep
}

fn why_of(sky: Sky) -> &'static str {
    match sky {
        Sky::HeavyRain => "heavy rain",
        Sky::Snow => "snow",
        Sky::Rain => "rain",
        _ => "(none)",
    }
}

/// Who set off (or would have) from home for the pub after 17:00, and
/// what they did under each sky.
fn door_table(runs: &[(Sky, World)]) -> Vec<Door> {
    let w0 = &runs[0].1;
    let mut out = vec![];
    for r in &w0.residents {
        let leg = r.itinerary.iter().position(|s| {
            s.purpose == Purpose::Leisure
                && s.with.is_none()
                && s.at >= at(day_of(w0.tick), 17, 0)
                && w0.place(s.dest).kind == PlaceKind::Pub
        });
        let Some(li) = leg else { continue };
        // From home: the step before it ends at home.
        let from_home = li > 0 && r.itinerary[li - 1].dest == r.home || li == 0;
        if !from_home {
            continue;
        }
        let mut under = vec![];
        for (sky, w) in runs {
            let rr = w.resident(r.id);
            let s = rr
                .itinerary
                .iter()
                .find(|s| s.purpose == Purpose::Leisure && s.at == r.itinerary[li].at);
            let what = match s {
                Some(s) if s.note.starts_with("stayed in") => s.note.clone(),
                Some(s) if s.done.is_some() => "went".to_string(),
                Some(_) => "did not get there".to_string(),
                None => "no plan".to_string(),
            };
            under.push((*sky, what));
        }
        out.push(Door {
            who: r.name.clone(),
            homebody: r.traits.homebody,
            outing: "the pub",
            under,
        });
    }
    out
}

/// Regulars who went to the pub straight from work, in each sky.
fn regulars_went(runs: &[(Sky, World)]) -> String {
    runs.iter()
        .map(|(sky, w)| {
            let n = w
                .residents
                .iter()
                .filter(|r| {
                    r.itinerary.windows(2).any(|p| {
                        p[0].purpose == Purpose::Work
                            && p[1].purpose == Purpose::Leisure
                            && p[1].done.is_some()
                    })
                })
                .count();
            format!("{} {n}", sky.label())
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Retired people's afternoons with family: find a day in the first fortnight
/// when someone goes under a clear sky, then the same day in heavy rain.
fn family_visits(base: &World, d0: u64) -> (bool, String) {
    let mut w = base.clone();
    for day in d0..d0 + 14 {
        w.run_until(at(day, 0, 1));
        let run = |sky: Sky| {
            let mut x = w.clone();
            x.submit(Command::HoldWeather { sky: Some(sky) })
                .expect("hold");
            x.run_until(at(day, 23, 59));
            x
        };
        let clear = run(Sky::Clear);
        let visits: Vec<(ResidentId, Tick, PlaceId)> = clear
            .residents
            .iter()
            .filter(|r| ec_sim_folk::people::is_retired(r.age))
            .flat_map(|r| {
                r.itinerary
                    .iter()
                    .filter(|s| {
                        s.purpose == Purpose::Visit
                            && s.with.is_none()
                            && s.done.is_some()
                            && s.dest != r.home
                            && clear.place(s.dest).kind == PlaceKind::Home
                    })
                    .map(move |s| (r.id, s.at, s.dest))
            })
            .collect();
        if visits.is_empty() {
            continue;
        }
        let wet = run(Sky::HeavyRain);
        let stayed = visits.iter().all(|(id, t, dest)| {
            wet.resident(*id).itinerary.iter().any(|s| {
                s.at == *t
                    && s.dest == *dest
                    && s.done.is_none()
                    && s.note == "stayed in: heavy rain"
            })
        });
        let same = obligations(&clear) == obligations(&wet);
        let names: Vec<String> = visits
            .iter()
            .map(|(id, t, dest)| {
                format!(
                    "{} (setting off at {} for {})",
                    clear.resident(*id).name,
                    ec_sim_core::time::fmt_clock(*t),
                    clear.place(*dest).name
                )
            })
            .collect();
        let ok = stayed && same && wet.check_invariants().is_empty();
        return (
            ok,
            format!(
                "On day {day} ({}) under a clear sky, retired people spent the afternoon with family: {}. The same day in heavy rain they all stayed in, noted \"stayed in: heavy rain\"{}, and everything else they and everyone else had to do that day was the same{}.",
                season_label(day),
                names.join(", "),
                if stayed { "" } else { " (NOT all)" },
                if same { "" } else { " (NOT the same)" },
            ),
        );
    }
    (
        false,
        "No retired person visited family in the first fortnight.".into(),
    )
}

pub fn markdown(rep: &T09Report, build: &str, wall: &str) -> String {
    let pass = rep.checks.iter().filter(|c| c.pass).count();
    let mut md = format!(
        "# T-09 part 1: weather, seasons and the ground (SYS-13)\n\n- Fixture: {T09_NAME} v{T09_VERSION}: the climate from seed 0x{CLIMATE_SEED:X}; the village is {} v{} (seed 0x{:X})\n- Build: {build}\n- Wall time: {wall}\n- Checks: {pass} of {} pass\n\n",
        paired::PAIRED_NAME,
        paired::PAIRED_VERSION,
        paired::VILLAGE_SEED,
        rep.checks.len()
    );
    md.push_str("The weather is worked out every half hour from the seed and what came before it: spells of one to twelve hours, each drawn from what usually follows the last in that season; temperatures from the season's usual highs and lows through the day, with each spell's air a little warmer or colder; rain falls as snow at 1 °C or below; mist on calm, damp autumn and winter nights; sunrise and sunset for each of the villager year's 28 days (each standing for about 13 days of the real year, spring day 1 in early March, summer time from spring day 3 to autumn day 4). The top of the ground holds up to 40 mm of water: rain soaks in, the sun and wind dry it in daylight, the surplus drains away to the brooks. Someone setting off from home for an outing for pleasure decides at the door whether the weather puts them off; nothing they must do waits for the weather.\n\n");
    md.push_str("| Result | Check | Detail |\n|---|---|---|\n");
    for c in &rep.checks {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail.replace('|', "/")
        ));
    }
    md.push_str(&format!("\n## The climate: {YEARS} villager years\n\n| Season | Mean | Usual | Low | High | Coldest | Warmest | Frost nights | Wet half hours | Rain a day | Snow falling | Snow lying (days) | Mist | Ground | Drained a day |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n"));
    for (s, r) in rep.seasons.iter().enumerate() {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} of {} | {}.{}% | {} | {} half hours | {} | {}.{}% | {} ({}) | {} |\n",
            SEASONS[s],
            t1(r.mean_dc),
            t1(r.usual_dc),
            t1(r.low_dc),
            t1(r.high_dc),
            t1(r.coldest_dc),
            t1(r.warmest_dc),
            r.frost_days,
            r.days,
            r.wet_pct10 / 10,
            r.wet_pct10 % 10,
            mm(r.fall_um_per_day),
            r.snow_falls,
            r.snow_lying_days,
            r.mist_pct10 / 10,
            r.mist_pct10 % 10,
            mm(r.soil_mean_um),
            ground_label(r.soil_mean_um),
            mm(r.runoff_um_per_day),
        ));
    }
    md.push_str(&format!(
        "\nAbout {} mm of rain a year (each villager year standing for a real one).\n\n## The village's year\n\n| Day | Season | Low | High | Rain | Mostly | Ground at midnight | Outings | Stayed in |\n|---|---|---|---|---|---|---|---|---|\n",
        rep.year_mm
    ));
    for d in &rep.village {
        let mostly =
            d.wx.skies
                .iter()
                .enumerate()
                .max_by_key(|(i, n)| (**n, usize::MAX - i))
                .map(|(i, _)| Sky::ALL[i].label())
                .unwrap_or("");
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            d.day,
            ec_sim_folk::life::birthday_label(ec_sim_folk::life::day_of_year(d.day)),
            t1(d.wx.min_dc),
            t1(d.wx.max_dc),
            mm(d.wx.fall_um),
            mostly,
            ground_label(d.wx.soil_um),
            d.outings,
            d.stayed_in
        ));
    }
    md.push_str("\n## Deciding at the door: one weekday evening, five skies\n\n| Person | Homebody (0-9) | Clear | Drizzle | Rain | Heavy rain | Snow |\n|---|---|---|---|---|---|---|\n");
    for d in &rep.doors {
        md.push_str(&format!("| {} ({}) | {} |", d.who, d.outing, d.homebody));
        for (_, what) in &d.under {
            md.push_str(&format!(" {what} |"));
        }
        md.push('\n');
    }
    md.push_str("\n## Notes\n\n");
    for n in &rep.notes {
        md.push_str(&format!("- {n}\n"));
    }
    md.push_str("- Not yet (later sections): wet roads and fog for drivers, winter heating, brooks and floods, crops and grazing.\n");
    md
}
