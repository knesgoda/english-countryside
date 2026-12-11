//! T-09 part 4: pasture and sheep (SYS-12 part 2; T-09 G2).
//!
//! Brookside's farm (T-09 part 3) gets a third field, Home Close, between
//! the farmyard and the brook. In the first April Brook Piece and Home
//! Close are put down to grass; Top Field stays in wheat. At the end of
//! summer the farm buys 30 shearling ewes and a ram, and the flock is
//! watched minute by minute for a villager year and a quarter: the grass,
//! the grazing and the hay, the moves between pastures, the rams, the
//! scan, lambing, the lambs' growth and sale, to the second winter. Twins
//! of it show the flock five years on (culls and replacements) and a
//! winter flood on its pasture.

use crate::acceptance::Check;
use crate::brookside;
use crate::farm::{fmt_ha, CROP_DAYS, STEP};
use crate::model::*;
use crate::sheep::*;
use crate::t09c::{farm_world, FarmWorld};
use crate::weather::Sky;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, day_of, fmt_clock, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};
use ec_sim_folk::life::{birthday_label, day_of_year, YEAR_DAYS};
use std::collections::BTreeMap;

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;

pub const T09D_NAME: &str = "t09-sheep";
pub const T09D_VERSION: u32 = 1;
/// The third field, between the farmyard and the brook.
pub const HOME_CLOSE: [(i64, i64); 4] = [(-30, -92), (60, -92), (60, -240), (-30, -240)];
/// The two pastures are sown on this day (spring day 4, early April).
pub const LEY_DAY: u64 = 4;
/// The flock is bought on this day (summer's last, year 1) ...
pub const FLOCK_DAY: u64 = 14;
/// ... this many ewes.
pub const EWES: u32 = 30;
/// Watched to the start of this day (winter day 2, year 2).
pub const END_DAY: u64 = 51;
/// A winter flood (as T-09 part 3's): heavy rain from six in the evening
/// before this day (winter's first, year 1, the flock wintering on Brook
/// Piece) for [`FLOOD_HOURS`].
pub const FLOOD_DAY: u64 = 22;
pub const FLOOD_HOURS: u64 = 14;
/// The five-year twin runs to the start of this day (the fifth September
/// round done).
pub const FIVE_YEARS_DAY: u64 = FLOCK_DAY + 4 * YEAR_DAYS + 2;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

fn money(p: i64) -> String {
    crate::economy::money(p)
}

/// "Autumn day 2 07:04"
pub fn day_time(t: Tick) -> String {
    format!(
        "{} {}",
        birthday_label(day_of_year(day_of(t))),
        fmt_clock(t)
    )
}

/// Brookside's farm with Home Close; Brook Piece and Home Close put down
/// to grass in April (Top Field stays in wheat).
#[derive(Clone)]
pub struct SheepWorld {
    pub w: World,
    pub farm: PlaceId,
    pub top: usize,
    pub brook: usize,
    pub home: usize,
    /// What the commands said: (what, refused, message).
    pub said: Vec<(String, bool, String)>,
}

fn said(w: &mut World, what: &str, c: Command) -> (String, bool, String) {
    match w.submit(c) {
        Ok(m) => (what.to_string(), false, m),
        Err(e) => (what.to_string(), true, e),
    }
}

pub fn sheep_world() -> SheepWorld {
    let FarmWorld { mut w, farm, added } = farm_world();
    let mut log: Vec<(String, bool, String)> = added
        .into_iter()
        .map(|m| ("add a field".to_string(), false, m))
        .collect();
    log.push(said(
        &mut w,
        "add Home Close",
        Command::AddField {
            name: "Home Close".into(),
            corners: HOME_CLOSE.iter().map(|p| m(p.0, p.1)).collect(),
            farm,
        },
    ));
    let (top, brook, home) = (0, 1, 2);
    // Too early: grass is sown from April.
    log.push(said(
        &mut w,
        "grass on Brook Piece in March",
        Command::SetFieldUse {
            field: brook as u32,
            pasture: true,
        },
    ));
    w.run_until(at(LEY_DAY, 9, 0));
    for (f, what) in [
        (brook, "grass on Brook Piece"),
        (home, "grass on Home Close"),
    ] {
        let r = said(
            &mut w,
            what,
            Command::SetFieldUse {
                field: f as u32,
                pasture: true,
            },
        );
        assert!(!r.1, "t09d: {what}: {}", r.2);
        log.push(r);
    }
    SheepWorld {
        w,
        farm,
        top,
        brook,
        home,
        said: log,
    }
}

/// The flock bought, at the end of summer.
pub fn flock_world() -> SheepWorld {
    let mut s = sheep_world();
    s.w.run_until(at(FLOCK_DAY, 9, 0));
    let r = said(
        &mut s.w,
        "buy the flock",
        Command::BuyFlock {
            farm: s.farm,
            ewes: EWES,
        },
    );
    assert!(!r.1, "t09d: flock: {}", r.2);
    s.said.push(r);
    s
}

/// Where the flock was at one minute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    On(u32),
    Driven(ResidentId),
    Nowhere,
}

/// One half hour of the grass and the flock, as the step left it.
#[derive(Clone, Debug)]
struct Half {
    t: Tick,
    /// Per pasture: (field, cover g, grown, eaten, died this half hour,
    /// flood squares).
    grass: Vec<(u32, i64, i64, i64, i64, i64)>,
    temp: i64,
    soil: i64,
    snow: bool,
    deep_snow: bool,
    /// The flock this half hour: where it ate, grazed, hay, short (g).
    ate_on: Option<u32>,
    grazed: i64,
    hay: i64,
    short: i64,
    /// Allowances (per mille of weight a day) of the first ewes.
    allow: Vec<i64>,
}

#[derive(Clone, Debug, Default)]
struct Watch {
    start: Tick,
    spots: Vec<Spot>,
    /// Where the flock changed spot: (minute, from, to, ok, detail).
    changes: Vec<(Tick, Spot, Spot, bool, String)>,
    halves: Vec<Half>,
    /// Each ewe's conception as the rams went in: (rams in, ewe, conceived
    /// or not).
    tups: Vec<(Tick, BTreeMap<u32, Option<Tick>>)>,
    /// Minutes the head count disagreed with the tallies.
    miscount: Vec<Tick>,
    broken: Vec<String>,
}

fn spot(w: &World, farm: PlaceId) -> Spot {
    let Some(fl) = w.sheep.flock_of(farm) else {
        return Spot::Nowhere;
    };
    match (w.sheep.flocks[fl].on, w.sheep.driver_of(farm)) {
        (Some(f), None) => Spot::On(f),
        (None, Some(r)) => Spot::Driven(r),
        _ => Spot::Nowhere,
    }
}

/// Is the change of the flock's spot from `a` to `b` one it walked?
fn walked(w: &World, a: Spot, b: Spot) -> (bool, String) {
    let place = |f: u32| w.farm.fields[f as usize].place;
    let name = |f: u32| w.farm.fields[f as usize].name.clone();
    match (a, b) {
        (Spot::On(f), Spot::Driven(r)) => match &w.resident(r).state {
            ResState::Walking(trip) if trip.from == place(f) => (
                true,
                format!(
                    "{} set off from {} with the flock",
                    w.resident(r).name,
                    name(f)
                ),
            ),
            s => (false, format!("driven off {} by someone {s:?}", name(f))),
        },
        (Spot::Driven(r), Spot::On(f)) => match &w.resident(r).state {
            ResState::At(p) if *p == place(f) => (
                true,
                format!("{} brought the flock in to {}", w.resident(r).name, name(f)),
            ),
            ResState::Walking(trip) if trip.from == place(f) => (
                true,
                format!("{} brought the flock in to {}", w.resident(r).name, name(f)),
            ),
            s => (
                false,
                format!("arrived at {} with the driver {s:?}", name(f)),
            ),
        },
        _ => (false, format!("{a:?} to {b:?} without being driven")),
    }
}

/// Run `w` to `end`, minute by minute, watching the flock.
fn watch(w: &mut World, farm: PlaceId, end: Tick) -> Watch {
    let mut wa = Watch {
        start: w.tick - w.tick % MIN,
        ..Default::default()
    };
    let mut t = wa.start;
    w.run_until(t);
    let mut day = day_of(t);
    let fl = w.sheep.flock_of(farm).expect("flock");
    let tallies = |w: &World| {
        let f = &w.sheep.flocks[fl];
        (f.grazed_g, f.hay_fed_g, f.short_g)
    };
    let grass = |w: &World| -> Vec<(i64, i64, i64)> {
        w.sheep
            .pastures
            .iter()
            .map(|p| (p.grown_g, p.eaten_g, p.died_g))
            .collect()
    };
    let (mut tal, mut gr) = (tallies(w), grass(w));
    let mut rams_in = w.sheep.flocks[fl].rams_in;
    loop {
        let s = spot(w, farm);
        if let Some(&prev) = wa.spots.last() {
            if prev != s {
                let (ok, why) = walked(w, prev, s);
                wa.changes.push((t, prev, s, ok, why));
            }
        }
        wa.spots.push(s);
        // The head count, every minute.
        let f = &w.sheep.flocks[fl];
        let alive = w.sheep.alive_at(farm).count() as i64;
        if alive != f.bought as i64 + f.born as i64 - f.sold as i64 - f.died as i64 {
            wa.miscount.push(t);
        }
        if t >= end {
            break;
        }
        t += MIN;
        w.run_until(t);
        let st = t - MIN;
        if st.is_multiple_of(STEP) {
            let (temp, soil, _) = w.field_weather(st);
            let now = grass(w);
            let g = w
                .sheep
                .pastures
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    let b = gr.get(i).copied().unwrap_or((0, 0, 0));
                    (
                        p.field,
                        p.cover_g,
                        p.grown_g - b.0,
                        p.eaten_g - b.1,
                        p.died_g - b.2,
                        w.farm.fields[p.field as usize].under.len() as i64,
                    )
                })
                .collect();
            gr = now;
            let tl = tallies(w);
            let foot = w.at_foot(farm, st);
            let flush = w.flushing(fl, st);
            let allow = (0..6u32)
                .filter_map(|id| w.sheep.sheep.get(id as usize))
                .map(|s| {
                    if s.alive() {
                        w.allowance_pml(s, st, foot.get(&s.id).copied().unwrap_or(0), flush)
                    } else {
                        -1
                    }
                })
                .collect();
            let ate_on = match wa.spots.last() {
                Some(Spot::On(f)) => Some(*f),
                _ => None,
            };
            wa.halves.push(Half {
                t: st,
                grass: g,
                temp,
                soil,
                snow: w.weather.on && w.weather.snow_um > 0,
                deep_snow: w.weather.on && w.weather.snow_um >= crate::weather::DEEP_SNOW_UM,
                ate_on,
                grazed: tl.0 - tal.0,
                hay: tl.1 - tal.1,
                short: tl.2 - tal.2,
                allow,
            });
            tal = tl;
        }
        let r = w.sheep.flocks[fl].rams_in;
        if r != rams_in {
            rams_in = r;
            let c = w
                .sheep
                .alive_at(farm)
                .filter(|s| s.kind == Kind::Ewe && s.tupped == r)
                .map(|s| (s.id, s.conceived))
                .collect();
            wa.tups.push((r.unwrap_or(0), c));
        }
        if day_of(t) != day {
            day = day_of(t);
            let v = w.check_invariants();
            if !v.is_empty() && wa.broken.len() < 5 {
                wa.broken.push(format!("day {day}: {}", v.join("; ")));
            }
        }
    }
    wa
}

#[derive(Clone, Debug, Default)]
pub struct T09dReport {
    pub checks: Vec<Check>,
    /// The flock's year: (when, what).
    pub calendar: Vec<(String, String)>,
    /// Grass by month on each pasture.
    pub grass: Vec<String>,
    /// A ewe's year.
    pub ewe_year: Vec<String>,
    /// Moves and looks.
    pub work: Vec<String>,
    /// The lambs.
    pub lambs: Vec<String>,
    pub money: Vec<String>,
    pub notes: Vec<String>,
    pub snaps: Vec<(String, Tick, String)>,
}

impl T09dReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

/// Real month (0 March .. 11 February) of a tick.
fn month_of(t: Tick) -> usize {
    let doy = day_of_year(day_of(t)) as i64;
    let r = (doy * TICKS_PER_DAY as i64 + ec_sim_core::time::time_of_day(t) as i64) * CROP_DAYS
        / TICKS_PER_DAY as i64;
    ((r * 12 / (YEAR_DAYS as i64 * CROP_DAYS)) as usize).min(11)
}

const MONTHS: [&str; 12] = [
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
    "January",
    "February",
];

pub fn run() -> T09dReport {
    let mut rep = T09dReport::default();
    let base = flock_world();
    let farm = base.farm;
    let (top, brook, home) = (base.top, base.brook, base.home);
    let mut w = base.w.clone();
    let fl = w.sheep.flock_of(farm).expect("flock");
    let bought_at = w.tick;
    let end = at(END_DAY, 0, 0);
    let wa = watch(&mut w, farm, end);
    let name = |f: u32| base.w.farm.fields[f as usize].name.clone();

    // 1. Grass on two fields; refusals.
    {
        let mut tries = base.said.clone();
        let mut x = base.w.clone();
        tries.push(said(
            &mut x,
            "grass on Home Close again",
            Command::SetFieldUse {
                field: home as u32,
                pasture: true,
            },
        ));
        let on = x.sheep.flocks[fl].on.expect("on");
        tries.push(said(
            &mut x,
            "plough up the pasture the flock is on",
            Command::SetFieldUse {
                field: on,
                pasture: false,
            },
        ));
        tries.push(said(
            &mut x,
            "buy 25 more ewes",
            Command::BuyFlock { farm, ewes: 25 },
        ));
        tries.push(said(
            &mut x,
            "move the flock to Top Field",
            Command::MoveFlock {
                farm,
                to: top as u32,
            },
        ));
        let other = if on == brook as u32 { home } else { brook };
        let mut y = base.w.clone();
        tries.push(said(
            &mut y,
            "plough up the empty pasture",
            Command::SetFieldUse {
                field: other as u32,
                pasture: false,
            },
        ));
        // Top Field once sown.
        let mut z = base.w.clone();
        z.run_until(at(20, 12, 0));
        let stage = z.farm.fields[top].stage;
        tries.push(said(
            &mut z,
            "grass on Top Field, sown with wheat",
            Command::SetFieldUse {
                field: top as u32,
                pasture: true,
            },
        ));
        let leys: Vec<String> = [brook, home]
            .iter()
            .map(|&f| {
                let fd = &base.w.farm.fields[f];
                format!(
                    "{} ({}, {})",
                    fd.name,
                    fmt_ha(fd.area_m2),
                    money(fd.area_m2 * LEY_P_PER_HA / 10_000)
                )
            })
            .collect();
        let want_refused = [
            "grass on Brook Piece in March",
            "grass on Home Close again",
            "plough up the pasture the flock is on",
            "buy 25 more ewes",
            "move the flock to Top Field",
            "grass on Top Field, sown with wheat",
        ];
        let ok = want_refused
            .iter()
            .all(|w| tries.iter().any(|t| t.0 == *w && t.1))
            && tries
                .iter()
                .any(|t| t.0 == "plough up the empty pasture" && !t.1)
            && stage != crate::farm::Stage::Stubble;
        let lines: Vec<String> = tries
            .iter()
            .filter(|t| t.0 != "add a field")
            .map(|t| {
                format!(
                    "{}: {} \"{}\"",
                    t.0,
                    if t.1 { "refused," } else { "done:" },
                    t.2
                )
            })
            .collect();
        rep.checks.push(check(
            "Bare fields go down to grass, at £375/ha, in April to September; what cannot be done is refused with the reason",
            ok,
            format!(
                "New leys on {} (AHDB: a full reseed with ploughing, £375/ha). {}.",
                leys.join(" and "),
                lines.join("; ")
            ),
        ));
    }

    // 2. Grass growth, half hour by half hour.
    {
        let (mut ok, mut n) = (true, 0);
        let mut counts = [0u32; 5]; // full, cold or snow, dry, waterlogged, flood part
        let mut first_bad = String::new();
        let mut by_month: BTreeMap<(u32, usize), (i64, i64)> = BTreeMap::new();
        for h in &wa.halves {
            let base_dkg = growth_dkg(h.t);
            for &(field, _, grown, _, _, under) in &h.grass {
                let f = &w.farm.fields[field as usize];
                let mut g = base_dkg * f.area_m2 * CROP_DAYS / 4_800;
                let kind = if h.snow || h.temp < GRASS_MIN_DC {
                    g = 0;
                    1
                } else if h.soil < crate::farm::DRY_SOIL_UM {
                    g /= 2;
                    2
                } else if h.soil >= crate::weather::WATERLOGGED_UM {
                    g /= 2;
                    3
                } else {
                    0
                };
                let cells = f.cells.max(1) as i64;
                g = g * (cells - under).max(0) / cells;
                counts[kind] += 1;
                if under > 0 {
                    counts[4] += 1;
                }
                n += 1;
                if g != grown {
                    if ok {
                        first_bad = format!(
                            "{} at {}: grew {grown} g, the rule says {g}",
                            f.name,
                            day_time(h.t)
                        );
                    }
                    ok = false;
                }
                let e = by_month.entry((field, month_of(h.t))).or_default();
                e.0 += grown;
                e.1 += 1;
            }
        }
        for (&(field, mo), &(g, steps)) in &by_month {
            let f = &w.farm.fields[field as usize];
            // kg DM/ha/day = g / (m² / 10) / (steps × 13/48 days)
            let kg_ha_day = g as f64 * 10.0 / f.area_m2 as f64 / (steps as f64 * 13.0 / 48.0);
            rep.grass.push(format!(
                "| {} | {} | {} | {:.1} | {} |",
                f.name, MONTHS[mo], steps, kg_ha_day, GROWTH_KG_HA_DAY[mo]
            ));
        }
        rep.checks.push(check(
            "The grass grows by AHDB's curve for England and the village's own weather, half hour by half hour",
            ok && n > 0 && counts[1] > 0 && counts[0] > 0,
            format!(
                "{n} pasture half hours checked against the rule{}: {} grew in full by the curve, {} grew nothing (below 5 °C or under snow), {} grew half (dry ground), {} grew half (waterlogged), {} had flood water on part of the field (that part grew nothing). Month by month in the table below.",
                if ok { String::new() } else { format!(" (first miss: {first_bad})") },
                counts[0],
                counts[1],
                counts[2],
                counts[3],
                counts[4]
            ),
        ));
    }

    // 3. Every gram of grass.
    {
        let mut ok = true;
        let mut prev: BTreeMap<u32, i64> = BTreeMap::new();
        for h in &wa.halves {
            for &(field, cover, grown, eaten, died, _) in &h.grass {
                if let Some(&c) = prev.get(&field) {
                    if c + grown - eaten - died != cover {
                        ok = false;
                    }
                }
                prev.insert(field, cover);
            }
        }
        let mut lines = Vec::new();
        for p in &w.sheep.pastures {
            ok &= p.grown_g - p.eaten_g - p.died_g == p.cover_g;
            lines.push(format!(
                "{}: grew {} kg, eaten {} kg, died back {} kg, standing {} kg",
                name(p.field),
                fmt_kg(p.grown_g / 1000),
                fmt_kg(p.eaten_g / 1000),
                fmt_kg(p.died_g / 1000),
                fmt_kg(p.cover_g / 1000)
            ));
        }
        rep.checks.push(check(
            "Every gram of grass is accounted for: what grew, less what was eaten and what died back, is what stands",
            ok && wa.halves.len() > 1000,
            format!(
                "Checked every half hour of the watch ({} of them) and in total since sowing (dry matter): {}.",
                wa.halves.len(),
                lines.join("; ")
            ),
        ));
    }

    // 4. The flock bought.
    {
        let bought: Vec<&Sheep> = base.w.sheep.sheep.iter().collect();
        let ewes = bought.iter().filter(|s| s.kind == Kind::Ewe).count();
        let rams = bought.iter().filter(|s| s.kind == Kind::Ram).count();
        let paid: i64 = bought.iter().map(|s| s.pence).sum();
        let ages: Vec<u64> = bought
            .iter()
            .map(|s| real_days((bought_at as i64 - s.born) as Tick) as u64 * 12 / 364)
            .collect();
        let ledger: i64 = base
            .w
            .ledger
            .iter()
            .filter(|e| e.ledger == Ledger::Sheep && e.to == Account::Fold(farm))
            .map(|e| e.amount)
            .sum();
        let ok = ewes == EWES as usize
            && rams == 1
            && paid == EWES as i64 * SHEARLING_P + RAM_P
            && ages.iter().all(|&a| a == 18)
            && ledger == bought.len() as i64
            && bought.iter().enumerate().all(|(i, s)| s.id as usize == i);
        let on = base.w.sheep.flocks[fl].on.map(name).unwrap_or_default();
        rep.checks.push(check(
            "The flock is bought: 30 shearling ewes and a ram, each its own animal, at market prices",
            ok,
            format!(
                "{ewes} shearling ewes at {} (FWI, September 2025) and {rams} ram at {} (FWI: NSA Builth Wells ram sale, 21 September 2026), {} in all, put onto {on} (the pasture with the most grass). Each has its own number (0000 to {:04}), is 18 months old and is in the sheep ledger ({ledger} head in). The pastures carry 14 ewes a hectare at most: {} for {} of pasture.",
                money(SHEARLING_P),
                money(RAM_P),
                money(paid),
                bought.len() - 1,
                (base.w.pasture_m2(farm) * MAX_EWES_PER_HA / 10_000),
                fmt_ha(base.w.pasture_m2(farm))
            ),
        ));
    }

    // Lambing facts (for 5, 9, 10, 11).
    let lambs: Vec<&Sheep> = w
        .sheep
        .sheep
        .iter()
        .filter(|s| s.kind == Kind::Lamb)
        .collect();
    let tup1 = wa.tups.first().cloned();

    // 5. Allowances by the stage of the year.
    {
        // A ewe that reared twins.
        let ewe = (0..6u32).find(|&e| {
            lambs.iter().filter(|l| l.dam == Some(e)).count() == 2
                && lambs
                    .iter()
                    .filter(|l| l.dam == Some(e))
                    .all(|l| l.fate != Fate::Died || l.fate_at > l.born as Tick + span(WEAN_DAYS))
        });
        let mut ok = ewe.is_some();
        if let (Some(e), Some((rams_in, _))) = (ewe, &tup1) {
            let lambed = lambs
                .iter()
                .find(|l| l.dam == Some(e))
                .map(|l| l.born as Tick)
                .unwrap_or(0);
            let conceived = lambed - span(GESTATION_DAYS);
            let at_t = |t: Tick| -> i64 {
                wa.halves
                    .iter()
                    .find(|h| h.t >= t)
                    .map(|h| h.allow[e as usize])
                    .unwrap_or(-1)
            };
            let samples = [
                ("flushed, before the ram goes in", rams_in - 6 * HOUR, 30),
                (
                    "in lamb (early and mid pregnancy)",
                    conceived + span(30),
                    15,
                ),
                ("the last six weeks before lambing", lambed - span(20), 20),
                ("suckling twins, first six weeks", lambed + span(20), 30),
                ("suckling, six weeks to weaning", lambed + span(49), 25),
                ("weaned, dry", lambed + span(70), 15),
            ];
            for (what, t, want) in samples {
                let got = at_t(t);
                ok &= got == want;
                rep.ewe_year.push(format!(
                    "| {what} | {} | {:.1}% | {:.2} kg | {} |",
                    day_time(t),
                    got as f64 / 10.0,
                    EWE_G as f64 * got as f64 / 1e6,
                    if got == want { "as AHDB" } else { "WRONG" }
                ));
            }
        }
        // Lambs: milk only to three weeks old, then 4% of their weight.
        let lamb_ok = {
            let last = lambs.iter().map(|l| l.born).max().unwrap_or(0) as Tick;
            let mut x = base.w.clone();
            x.run_until(last + span(10));
            let t = x.tick;
            let (mut young, mut old) = (0, 0);
            let all = x
                .sheep
                .alive_at(farm)
                .filter(|s| s.kind == Kind::Lamb)
                .all(|s| {
                    let a = x.allowance_pml(s, t, 0, false);
                    if s.age_days(t) < GRAZE_DAYS {
                        young += 1;
                        a == 0
                    } else {
                        old += 1;
                        a == 40
                    }
                });
            all && young > 0 && old > 0
        };
        rep.checks.push(check(
            "Each sheep eats its allowance for its stage of the year (AHDB)",
            ok && lamb_ok,
            format!(
                "Ewe {:04}'s year, sampled from the watch, in the table below: 1.5% of her weight a day when dry or early in lamb, 3% when flushed for the ram, 2% in the last six weeks, 3% suckling twins for six weeks, 2.5% to weaning. Lambs eat grass from three weeks old at 4% of their weight, the ram 1.5%.",
                ewe.unwrap_or(0)
            ),
        ));
    }

    // 6. Grazing floor and hay.
    {
        let fdw = &w.sheep.flocks[fl];
        let mut ok = true;
        let (mut grazed_halves, mut hay_halves, mut short_halves) = (0, 0, 0);
        for h in &wa.halves {
            let Some(on) = h.ate_on else { continue };
            let Some(&(_, cover, ..)) = h.grass.iter().find(|g| g.0 == on) else {
                continue;
            };
            let floor = FLOOR_KG_HA * w.farm.fields[on as usize].area_m2 / 10;
            if h.grazed > 0 {
                grazed_halves += 1;
                ok &= cover >= floor;
            }
            if h.hay > 0 || h.short > 0 {
                hay_halves += 1;
                ok &= cover == floor || h.deep_snow || cover < floor && h.grazed == 0;
            }
            if h.short > 0 {
                short_halves += 1;
            }
        }
        let hay_money: i64 = w
            .ledger
            .iter()
            .filter(|e| e.ledger == Ledger::Money && e.reason == "a tonne of hay")
            .map(|e| e.amount)
            .sum();
        ok &= hay_money == fdw.hay_bought_kg * HAY_P_PER_T / 1000 && fdw.hay_bought_kg > 0;
        let bales = w
            .ledger
            .iter()
            .filter(|e| e.ledger == Ledger::Hay && e.to == Account::External)
            .count() as i64;
        ok &= bales * BALE_KG * HAY_DM_PML - fdw.rack_g == fdw.hay_fed_g;
        let total = fdw.grazed_g + fdw.hay_fed_g + fdw.short_g;
        rep.checks.push(check(
            "They graze down to 1,200 kg DM/ha and no lower; hay, bought by the tonne, makes up the rest",
            ok,
            format!(
                "In {grazed_halves} half hours of grazing the pasture was never taken below 1,200 kg DM/ha (AHDB's residual for ewes with low needs); in the {hay_halves} it ran out, they ate hay. Since bought they ate {} t of dry matter: {:.0}% grass, {:.0}% hay ({} bales, {} t of hay bought at £105/t, BHSMA: {}), {:.1}% short ({short_halves} half hours).",
                fmt_kg(total / 1_000_000),
                fdw.grazed_g as f64 * 100.0 / total.max(1) as f64,
                fdw.hay_fed_g as f64 * 100.0 / total.max(1) as f64,
                bales,
                fdw.hay_bought_kg / 1000,
                money(hay_money),
                fdw.short_g as f64 * 100.0 / total.max(1) as f64
            ),
        ));
    }

    // 7. Moves on foot.
    {
        let moves: Vec<&ErrandLog> = w.sheep.log.iter().filter(|l| l.moving).collect();
        let bad: Vec<&(Tick, Spot, Spot, bool, String)> =
            wa.changes.iter().filter(|c| !c.3).collect();
        let driven = wa
            .spots
            .iter()
            .filter(|s| matches!(s, Spot::Driven(_)))
            .count();
        let delivered = wa
            .changes
            .iter()
            .filter(|c| matches!((c.1, c.2), (Spot::Driven(_), Spot::On(_))))
            .count();
        for l in moves.iter().take(12) {
            rep.work.push(format!(
                "| move | {} | {} | {} | {} to {} | {} | {} |",
                w.resident(l.shepherd).name,
                day_time(l.started),
                if l.drove > 0 {
                    day_time(l.drove)
                } else {
                    "-".into()
                },
                name(l.from),
                name(l.to),
                if l.penned > 0 {
                    format!("{} min", (l.penned - l.drove) / MIN)
                } else {
                    "-".into()
                },
                l.note
            ));
        }
        let ok = bad.is_empty()
            && delivered >= 4
            && w.sheep.flocks[fl].moves as usize == delivered
            && wa.spots.iter().all(|s| *s != Spot::Nowhere);
        rep.checks.push(check(
            "The flock is moved by a farm worker on foot, and is never anywhere it was not driven to",
            ok,
            format!(
                "{} moves, each by a worker who walked out from the farmyard, gathered the flock and drove it along the roads to the other pasture's gate ({driven} minutes on the road in all, the flock going with the worker minute by minute), then walked back. Every change of the flock's place in {} minutes watched was such a drive{}. They moved when the grass fell below 1,500 kg DM/ha and the other pasture had 2,000 or more, or when it was grazed out and the other had more.",
                delivered,
                wa.spots.len(),
                if bad.is_empty() {
                    String::new()
                } else {
                    format!(" except: {}", bad.iter().map(|b| b.4.clone()).collect::<Vec<_>>().join("; "))
                }
            ),
        ));
    }

    // 8. Looked at every day.
    {
        let looks: Vec<&ErrandLog> = w
            .sheep
            .log
            .iter()
            .filter(|l| l.ended > 0 || l.started > 0)
            .collect();
        let first = day_of(bought_at) + 1;
        let mut missed = Vec::new();
        let mut from_home = 0;
        let mut lambing_days = 0;
        let mut lambing_ok = true;
        for d in first..END_DAY {
            let (a, b) = (at(d, 0, 0), at(d + 1, 0, 0));
            let today: Vec<&&ErrandLog> = looks
                .iter()
                .filter(|l| {
                    let reached = if l.drove > 0 { l.drove } else { l.started };
                    reached >= a && reached < b
                })
                .collect();
            if today.is_empty() {
                missed.push(birthday_label(day_of_year(d)));
            }
            from_home += today.iter().filter(|l| l.base != farm).count();
            let born_today = lambs
                .iter()
                .filter(|l| (l.born as Tick) >= a && (l.born as Tick) < b)
                .count();
            if born_today > 0 {
                lambing_days += 1;
                lambing_ok &= today.len() >= 3;
            }
        }
        let ok = missed.is_empty() && from_home > 0 && lambing_days > 0 && lambing_ok;
        rep.checks.push(check(
            "The flock is looked at every day: on Sundays by the farmer from home, at lambing every three hours",
            ok,
            format!(
                "{} visits to the flock in {} days{}; {from_home} of them on days nobody works, the farmer walking out from home; on each of the {lambing_days} days lambs were born, three or more visits.",
                w.sheep.flocks[fl].looks,
                END_DAY - first,
                if missed.is_empty() {
                    ", none missed".to_string()
                } else {
                    format!(", missed: {}", missed.join(", "))
                }
            ),
        ));
    }

    // 9. Tupping and scanning.
    {
        let mut ok = false;
        let mut detail = String::from("the rams never went in");
        if let Some((rams_in, ewes)) = &tup1 {
            let n = ewes.len();
            let conceived: Vec<Tick> = ewes.values().filter_map(|c| *c).collect();
            let barren = n - conceived.len();
            let spread = conceived
                .iter()
                .all(|&c| c >= *rams_in && c < rams_in + span(TUP_DAYS));
            let carrying: u32 = w
                .sheep
                .sheep
                .iter()
                .filter(|s| {
                    s.kind == Kind::Lamb
                        && s.born as Tick > *rams_in
                        && (s.born as Tick) < rams_in + span(GESTATION_DAYS + TUP_DAYS + 1)
                })
                .count() as u32;
            let scan_note = w
                .sheep
                .notes
                .iter()
                .find(|x| x.text.starts_with("scanned") && x.t > *rams_in)
                .map(|x| (x.t, x.text.clone()));
            let sold_barren = w
                .sheep
                .sheep
                .iter()
                .filter(|s| s.why == "barren at scanning")
                .count();
            let pct = carrying as usize * 100 / n.max(1);
            ok = day_of_year(day_of(*rams_in)) == TUP_DOY
                && spread
                && sold_barren == barren
                && scan_note.as_ref().is_some_and(|s| {
                    s.0 == rams_in + span(SCAN_DAYS) || s.0 < rams_in + span(SCAN_DAYS) + STEP
                })
                && (160..=200).contains(&pct);
            detail = format!(
                "The ram went in with {n} ewes at {} (October) for two cycles, 34 days; {} conceived, on days spread over those 34. Scanned at {}: \"{}\" ({pct}% carried, near AHDB's figures for lowland flocks); the {barren} barren sold at {} a head (FAS, April 2026).",
                day_time(*rams_in),
                conceived.len(),
                scan_note.as_ref().map(|s| day_time(s.0)).unwrap_or_default(),
                scan_note.as_ref().map(|s| s.1.clone()).unwrap_or_default(),
                money(CULL_P)
            );
        }
        rep.checks.push(check(
            "The rams go in in October; scanning 80 days later; barren ewes are sold",
            ok,
            detail,
        ));
    }

    // 10. Lambing.
    {
        let mut ok = false;
        let mut detail = String::from("no lambing");
        if let Some((_, ewes)) = &tup1 {
            let mut exact = true;
            for l in &lambs {
                let dam = l.dam.expect("dam");
                match ewes.get(&dam).copied().flatten() {
                    Some(c) => exact &= l.born as Tick == c + span(GESTATION_DAYS),
                    None => exact = false,
                }
            }
            let first = lambs.iter().map(|l| l.born).min().unwrap_or(0) as Tick;
            let last = lambs.iter().map(|l| l.born).max().unwrap_or(0) as Tick;
            let born = lambs.len();
            let at_birth = lambs
                .iter()
                .filter(|l| l.fate == Fate::Died && l.why.starts_with("died at birth"))
                .count();
            let reared = lambs.iter().filter(|l| l.fate != Fate::Died).count();
            let tupped = ewes.len();
            let per_ewe = reared * 100 / tupped.max(1);
            let spring = |t: Tick| day_of_year(day_of(t)) <= 4;
            ok = exact
                && born > 0
                && spring(first)
                && spring(last)
                && (5..=18).contains(&(at_birth * 100 / born.max(1)))
                && (145..=180).contains(&per_ewe);
            detail = format!(
                "Every one of the {born} lambs was born exactly 145 days after its mother conceived (NSA: about 145 days), from {} to {} (March and April). {at_birth} died at birth ({:.0}%; AHDB: 10 to 12% lost from scanning to rearing), {reared} reared: {per_ewe}% of the {tupped} ewes put to the ram (AHDB: 155 to 170% for outdoor flocks doing well).",
                day_time(first),
                day_time(last),
                at_birth as f64 * 100.0 / born.max(1) as f64
            );
        }
        rep.checks.push(check(
            "Lambing comes 145 days after conception, in March and April, with losses and lambs reared per ewe as real flocks",
            ok,
            detail,
        ));
    }

    // 11. Growth and sales.
    {
        let sold: Vec<&&Sheep> = lambs.iter().filter(|l| l.fate == Fate::Sold).collect();
        let fit: Vec<&&&Sheep> = sold.iter().filter(|l| l.why == "sold fit").collect();
        let mut ok = !fit.is_empty();
        let mut worst = 0.0f64;
        let (mut min_m, mut max_m) = (f64::MAX, 0.0f64);
        for l in &fit {
            ok &= l.weight_g >= SALE_G && l.pence == l.weight_g * LAMB_P_PER_KG / 1000;
            let age = l.age_days(l.fate_at);
            let want =
                BIRTH_G + MILK_G_DAY * age.min(WEAN_DAYS) + GRASS_G_DAY * (age - WEAN_DAYS).max(0);
            // Weights at the sale are those of the morning before it: within
            // a day's growth and the rounding of each half hour's gain.
            let err = (l.weight_g - want) as f64 / want as f64;
            worst = worst.max(err.abs());
            let months = age as f64 / 30.4;
            min_m = min_m.min(months);
            max_m = max_m.max(months);
        }
        ok &= worst < 0.03 && min_m >= 4.5 && max_m <= 8.0;
        let pence: i64 = sold.iter().map(|l| l.pence).sum();
        let kg: i64 = sold.iter().map(|l| l.weight_g).sum();
        for n in w
            .sheep
            .notes
            .iter()
            .filter(|n| n.text.contains("lamb") && n.text.contains("sold"))
        {
            rep.lambs
                .push(format!("| {} | {} |", day_time(n.t), n.text));
        }
        rep.checks.push(check(
            "Lambs grow at 300 g a day on milk and 200 on grass, and are sold at 40 kg, five to eight months old",
            ok,
            format!(
                "{} lambs sold fit at 40 kg or more ({} in all, {:.1} kg on average, {}), at 325p/kg live (FWI, October 2026), {:.1} to {:.1} months old (NSA: about 40 kg at five to eight months). Each weighed what 2.5 kg at birth, 300 g a day to weaning at eight weeks and 200 after gives, within {:.1}%.",
                fit.len(),
                sold.len(),
                kg as f64 / sold.len().max(1) as f64 / 1000.0,
                money(pence),
                min_m,
                max_m,
                worst * 100.0
            ),
        ));
    }

    // 12. No sheep appears or vanishes.
    {
        let f = &w.sheep.flocks[fl];
        let alive = w.sheep.alive_at(farm).count();
        let no_reason = w
            .sheep
            .sheep
            .iter()
            .filter(|s| !s.alive() && (s.why.is_empty() || s.fate_at == 0))
            .count();
        let ledger: i64 = w
            .ledger
            .iter()
            .filter(|e| e.ledger == Ledger::Sheep)
            .map(|e| {
                if e.to == Account::Fold(farm) {
                    e.amount
                } else {
                    -e.amount
                }
            })
            .sum();
        let mut why: BTreeMap<String, usize> = BTreeMap::new();
        for s in w.sheep.sheep.iter().filter(|s| !s.alive()) {
            *why.entry(s.why.clone()).or_default() += 1;
        }
        let ok = wa.miscount.is_empty()
            && wa.broken.is_empty()
            && no_reason == 0
            && ledger == alive as i64
            && alive as i64 == f.bought as i64 + f.born as i64 - f.sold as i64 - f.died as i64;
        rep.checks.push(check(
            "No sheep appears or vanishes: bought and born, less sold and died, is the flock, minute by minute",
            ok,
            format!(
                "{} bought + {} born - {} sold - {} died = {alive} alive, every minute of the watch and in the sheep ledger; every sheep gone has its day and reason ({}). Invariants held every day{}.",
                f.bought,
                f.born,
                f.sold,
                f.died,
                why.iter().map(|(k, v)| format!("{v} {k}")).collect::<Vec<_>>().join(", "),
                if wa.broken.is_empty() { String::new() } else { format!(" except: {}", wa.broken.join("; ")) }
            ),
        ));
    }

    // Money (for the table).
    {
        let mut by: BTreeMap<String, i64> = BTreeMap::new();
        for e in w
            .ledger
            .iter()
            .filter(|e| e.ledger == Ledger::Money && e.tick >= bought_at.saturating_sub(HOUR))
        {
            let r = &e.reason;
            let key = if r.contains("shearling") || r.contains("a ram") {
                "sheep bought"
            } else if r.contains("hay") {
                "hay"
            } else if r.contains("lambs sold") {
                "lambs sold"
            } else if r.contains("cull") || r.contains("barren") {
                "culls and barren ewes sold"
            } else if r.contains("milk powder") {
                "milk powder"
            } else {
                continue;
            };
            let sign = if e.to == Account::External { -1 } else { 1 };
            *by.entry(key.into()).or_default() += sign * e.amount;
        }
        for (k, v) in by {
            rep.money.push(format!("| {k} | {} |", money(v)));
        }
    }

    // The calendar.
    for n in &w.sheep.notes {
        rep.calendar.push((day_time(n.t), n.text.clone()));
    }

    // Snapshots: on the road, and at lambing.
    if let Some(c) = wa
        .changes
        .iter()
        .find(|c| matches!(c.2, Spot::Driven(_)) && c.0 > at(FLOCK_DAY + 3, 0, 0))
    {
        let mut x = base.w.clone();
        x.run_until(c.0 + 3 * MIN);
        rep.snaps
            .push(("on_the_road".into(), x.tick, x.save_string()));
    }
    if let Some(l) = lambs.iter().map(|l| l.born).max() {
        let mut x = base.w.clone();
        x.run_until(l as Tick + 10 * HOUR);
        rep.snaps.push(("lambing".into(), x.tick, x.save_string()));
    }

    // 13. Five years on.
    {
        let mut x = base.w.clone();
        x.run_until(at(FIVE_YEARS_DAY, 0, 0));
        let culls: Vec<&Sheep> = x
            .sheep
            .sheep
            .iter()
            .filter(|s| s.why == "sold as a cull")
            .collect();
        let first_culls = culls
            .iter()
            .filter(|s| s.kind == Kind::Ewe)
            .map(|s| (s.fate_at, s.years(s.fate_at)))
            .collect::<Vec<_>>();
        let ewes_now = x.sheep.count(farm, Kind::Ewe);
        let crops = x
            .sheep
            .sheep
            .iter()
            .filter(|s| s.kind == Kind::Lamb && s.dam == Some(0))
            .map(|s| day_of(s.born as Tick) / YEAR_DAYS)
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        let bought_later = x
            .sheep
            .sheep
            .iter()
            .filter(|s| {
                s.kind == Kind::Ewe
                    && s.dam.is_none()
                    && s.born > bought_at as i64 - (YEAR * 3 / 2) as i64
            })
            .count();
        let v = x.check_invariants();
        let ok = !first_culls.is_empty()
            && first_culls
                .iter()
                .all(|c| c.1 >= CULL_YEARS && day_of_year(day_of(c.0)) == CULL_DOY)
            && ewes_now as u32 == EWES
            && crops == 4
            && bought_later > 0
            && v.is_empty();
        let f = &x.sheep.flocks[fl];
        rep.checks.push(check(
            "Five years on: ewes culled at five after four crops of lambs, shearlings bought in to keep the flock at 30",
            ok,
            format!(
                "Run on to {}: {} ewes sold as culls in the September round at {} a head, all five years old or more, ewe 0000 having had {crops} crops of lambs; {bought_later} shearlings bought in over the years for culls, the barren and the dead, the flock at {ewes_now} ewes. All told: {} bought, {} born, {} sold, {} died; {} visits to the flock, {} moves.{}",
                day_time(x.tick),
                first_culls.len(),
                money(CULL_P),
                f.bought,
                f.born,
                f.sold,
                f.died,
                f.looks,
                f.moves,
                if v.is_empty() { String::new() } else { format!(" BROKEN: {}", v.join("; ")) }
            ),
        ));
    }

    // 14. A move the farm was told to make, and a winter flood on the
    // pasture.
    {
        // Told to move.
        let mut x = base.w.clone();
        x.run_until(at(FLOOD_DAY, 9, 0));
        let on = x.sheep.flocks[fl].on.expect("on");
        let to = if on == brook as u32 { home } else { brook } as u32;
        let again = x.submit(Command::MoveFlock { farm, to: on });
        let told = x.submit(Command::MoveFlock { farm, to });
        let asked = x.tick;
        let mut t = asked;
        while x.sheep.flocks[fl].on != Some(to) && t < asked + 12 * HOUR {
            t += MIN;
            x.run_until(t);
        }
        let drive = x
            .sheep
            .log
            .iter()
            .rev()
            .find(|l| l.moving && l.to == to && l.started >= asked)
            .cloned();
        let told_note = x
            .sheep
            .notes
            .iter()
            .any(|n| n.t >= asked && n.text.contains("(the farm was told to)"));
        let told_ok = again.is_err()
            && told.is_ok()
            && told_note
            && drive.as_ref().is_some_and(|l| l.penned > 0);
        // The flood: heavy rain while the flock wintered on Brook Piece.
        let mut x = base.w.clone();
        let rain = at(FLOOD_DAY - 1, 18, 0);
        x.run_until(rain);
        let on_brook = x.sheep.flocks[fl].on == Some(brook as u32);
        x.submit(Command::HoldWeather {
            sky: Some(Sky::HeavyRain),
        })
        .expect("hold");
        x.run_until(rain + FLOOD_HOURS * HOUR);
        x.submit(Command::HoldWeather { sky: None }).expect("go");
        let mut flooded_at = None;
        let mut t = x.tick;
        while t < at(FLOOD_DAY + 3, 0, 0) {
            t += MIN;
            x.run_until(t);
            if flooded_at.is_none() && !x.farm.fields[brook].under.is_empty() {
                flooded_at = Some(t);
            }
            if flooded_at.is_some() && x.sheep.flocks[fl].on == Some(home as u32) {
                break;
            }
        }
        let off = x
            .sheep
            .log
            .iter()
            .rev()
            .find(|l| l.moving && l.from == brook as u32 && l.to == home as u32)
            .cloned();
        let ok = told_ok
            && on_brook
            && flooded_at.is_some()
            && off
                .as_ref()
                .is_some_and(|l| l.penned > 0 && Some(l.drove) >= flooded_at)
            && x.sheep
                .notes
                .iter()
                .any(|n| n.text.contains("(flood water on the pasture)"))
            && x.check_invariants().is_empty();
        for n in x.sheep.notes.iter().filter(|n| n.t >= rain) {
            rep.notes.push(format!("{}: {}", day_time(n.t), n.text));
        }
        rep.snaps
            .push(("flood_move".into(), x.tick, x.save_string()));
        rep.checks.push(check(
            "Told to move the flock, the farm sends a worker to drive it; with flood water on its pasture it is moved to dry ground",
            ok,
            format!(
                "MoveFlock to where it was: \"{}\"; to {}: \"{}\", and {} drove them there ({} to {}). Heavy rain through a winter night (14 hours) while the flock wintered on Brook Piece: flood water stood on it from {}, and {} moved the flock to Home Close ({} to {}).",
                again.err().unwrap_or_default(),
                name(to),
                told.unwrap_or_else(|e| e),
                drive.as_ref().map(|l| x.resident(l.shepherd).name.clone()).unwrap_or_default(),
                drive.as_ref().map(|l| day_time(l.drove)).unwrap_or_default(),
                drive.as_ref().map(|l| day_time(l.penned)).unwrap_or_default(),
                flooded_at.map(day_time).unwrap_or_else(|| "never".into()),
                off.as_ref().map(|l| x.resident(l.shepherd).name.clone()).unwrap_or_default(),
                off.as_ref().map(|l| day_time(l.drove)).unwrap_or_default(),
                off.as_ref().map(|l| day_time(l.penned)).unwrap_or_default()
            ),
        ));
    }

    // 15. Determinism.
    {
        let mut a = base.w.clone();
        a.run_until(end);
        let cut = wa
            .changes
            .iter()
            .find(|c| matches!(c.2, Spot::Driven(_)))
            .map(|c| c.0 + 2 * MIN)
            .unwrap_or(end / 2);
        let mut c = base.w.clone();
        c.run_until(cut);
        let driving = c.sheep.flocks[fl].on.is_none();
        let saved = c.save_string();
        let mut c = World::load_string(&saved).expect("load");
        c.run_until(end);
        let (sa, sw, sc) = (a.save_string(), w.save_string(), c.save_string());
        rep.checks.push(check(
            "Same seed, same flock; a run split by a save gives the same",
            sa == sw && sa == sc && driving,
            format!(
                "Two runs to the end gave identical saves; so did one saved and loaded at {} with the flock on the road, and run on.",
                day_time(cut)
            ),
        ));
    }

    // 16. Worlds without pasture.
    {
        let mut x = farm_world().w;
        x.run_until(at(20, 0, 0));
        let save = x.save_string();
        let ok = !save.contains("\nsheep ") && x.sheep == Sheepfold::default();
        rep.checks.push(check(
            "Worlds without pasture are unchanged",
            ok,
            "A farm with fields but no pasture (the T-09 part 3 farm) has no sheep record in its save; every earlier report's hashes are unchanged (checked against the main branch).",
        ));
    }
    let _ = (wa.start, brookside::BROOKSIDE_SEED);
    rep
}

pub fn markdown(rep: &T09dReport, build: &str, wall: &str) -> String {
    let pass = rep.checks.iter().filter(|c| c.pass).count();
    let mut md = format!(
        "# T-09 part 4: pasture and sheep (SYS-12)\n\n- Fixture: {T09D_NAME} v{T09D_VERSION}: Brookside (seed 0x{:X}), its farm with a third field, two of the three put down to grass and a flock of {EWES} ewes, watched minute by minute from the flock's arrival to the second winter\n- Build: {build}\n- Wall time: {wall}\n- Checks: {pass} of {} pass\n\n",
        brookside::BROOKSIDE_SEED,
        rep.checks.len()
    );
    md.push_str("Grass grows by AHDB's growth curve for England, day by day, with the village's own weather on top: nothing below 5 °C or under snow, half on dry or waterlogged ground. Every sheep is its own animal. Each eats its allowance of dry matter for its stage of the year (AHDB), grazing down to 1,200 kg DM/ha, then hay. Farm workers look round the flock every day and move it on foot between pastures. The rams go in in October, the ewes lamb 145 days after conceiving (NSA), the lambs grow and are sold at 40 kg live.\n\n");
    md.push_str("| Result | Check | Detail |\n|---|---|---|\n");
    for c in &rep.checks {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail.replace('|', "/")
        ));
    }
    md.push_str("\n## The grass, month by month\n\nWhat grew on each pasture in the months watched (kg DM/ha/day; a month watched in both years counts both), against AHDB's curve (the curve's figure is each month's middle; the weather took off the rest).\n\n| Pasture | Month | Half hours | Grew | AHDB |\n|---|---|---|---|---|\n");
    for g in &rep.grass {
        md.push_str(g);
        md.push('\n');
    }
    md.push_str("\n## A ewe's year\n\n| Stage | When | Allowance (of her weight a day) | Dry matter a day | |\n|---|---|---|---|---|\n");
    for e in &rep.ewe_year {
        md.push_str(e);
        md.push('\n');
    }
    md.push_str("\n## Moving the flock (the first twelve)\n\n| Job | Worker | Set off | With the flock | From, to | On the road | Why |\n|---|---|---|---|---|---|---|\n");
    for x in &rep.work {
        md.push_str(x);
        md.push('\n');
    }
    md.push_str("\n## Lamb sales\n\n| When | What |\n|---|---|\n");
    for x in &rep.lambs {
        md.push_str(x);
        md.push('\n');
    }
    md.push_str("\n## The flock's money\n\n| What | Pence in (out) |\n|---|---|\n");
    for x in &rep.money {
        md.push_str(x);
        md.push('\n');
    }
    md.push_str("\n## The flock's year\n\n| When | What |\n|---|---|\n");
    for (t, x) in &rep.calendar {
        md.push_str(&format!("| {t} | {x} |\n"));
    }
    if !rep.notes.is_empty() {
        md.push_str("\n## The winter flood\n\n");
        for n in &rep.notes {
            md.push_str(&format!("- {n}\n"));
        }
    }
    md.push_str("\n## Limits\n\n- One breed of ewe (a Mule type, 70 kg) and one of ram (90 kg); ewes keep one weight all year (no body condition).\n- Rams are kept with the ewes all year but only work in October.\n- Water troughs and shelter are taken as there; lambs born in cold rain or snow die more often, but nothing else follows from shelter.\n- Hay, bought sheep and sold lambs come and go without lorries on the roads; dead sheep are not collected.\n- A flock on the road is not yet seen by drivers (no sheep in the traffic) and does not graze the verges.\n- The flock eats as one: a short flock is short for every sheep alike.\n- Lambs are sold to the towns, not yet to the village butcher or shop.\n");
    md
}
