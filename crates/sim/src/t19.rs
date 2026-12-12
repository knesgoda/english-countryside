//! T-19: simulation QA (G2; SYS-09, SYS-12, SYS-14, SYS-25; O-11).
//!
//! Three runs, each checked against what it should show:
//!
//! - **A blank map.** Newcomers turned away, with a reason the player can
//!   act on, while there is nowhere they can live; then the first household
//!   walking in from the regional road, the first shop worker, the first
//!   crate carried from the regional road to the shop's shelves, and the
//!   first sale from them.
//! - **The managed hamlet's year.** Brookside in Management with every
//!   system on (weather, winter roads with a gritting route, the regional
//!   economy, building condition with the parish doing the repairs, 999
//!   calls, fires, funerals), a county bus stop, a farm with two fields,
//!   and newcomers capped at the households it has. Its second villager
//!   year is watched hour by hour. On the second day of that winter a
//!   burst main shuts the junction with the regional road for two days. A
//!   twin with no burst main shows what recovering means.
//! - **Four other Brooksides over ten villager years**, each grown from its
//!   own seed: households, births and deaths, work, hunger, the parish's
//!   ordinary books and the wheat, each against a calibrated range.

use crate::acceptance::Check;
use crate::brookside;
use crate::geo::EdgeKind;
use crate::model::*;
use crate::t09c::{BROOK_PIECE, FARMYARD_FRONT, TOP_FIELD};
use crate::works::{pounds, WorksMode, START_GRANT_P};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_tick, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};
use ec_sim_folk::life::{mortality_ppm, YEAR_DAYS};
use std::collections::{BTreeMap, BTreeSet};

pub const T19_NAME: &str = "g2-t19-simulation-qa";
pub const T19_VERSION: u32 = 1;

/// The blank map's seed.
pub const BLANK_SEED: u64 = 0xEC19_0001;
/// The four other Brooksides of the long runs.
pub const SEEDS: [u64; 4] = [0xEC19_1001, 0xEC19_1002, 0xEC19_1003, 0xEC19_1004];
/// The hamlet's watched year (its second: the first is spent settling).
pub const WATCH_YEAR: u64 = 2;
/// The burst main: from 06:00 on this day (winter day 2 of year 2, a
/// Tuesday), for [`CLOSED_DAYS`] days of 24 hours each.
pub const BURST_DAY: u64 = 51;
pub const CLOSED_DAYS: u64 = 2;
pub const BURST_LABEL: &str = "Burst water main at the junction";
/// The county bus stop at the top of the village (metres; faces west).
pub const BUS_STOP: (i64, i64) = (284, 12);
/// Villager years in each long run, after the first.
pub const LONG_YEARS: u64 = 10;
/// England and Wales's total fertility rate (children per woman, x 100)
/// over the years the calendar can start from: 1.41 in 2024 (ONS Births
/// in England and Wales 2024, refreshed populations) to 1.81 in 2016 (ONS
/// Births in England and Wales 2016). Design call: births expected from
/// residents aged 15 to 44, half of them women, the rate spread evenly
/// over those 30 years (the residents have no recorded sex).
pub const TFR_X100: std::ops::RangeInclusive<u64> = 141..=181;
/// Unemployment the long runs should average (ONS 4.6%): a band for a
/// labour force of about 60 people.
pub const UNEMPLOYED_PCT: std::ops::RangeInclusive<u64> = 1..=10;
/// UK winter wheat in recent years (Defra, as cited in Section 20): the
/// mean of every field-year, t/ha x 100.
pub const WHEAT_MEAN: std::ops::RangeInclusive<i64> = 700..=900;
/// Any one field-year (design call: a poor year to a very good one).
pub const WHEAT_ANY: std::ops::RangeInclusive<i64> = 500..=1000;
/// Most hungry person-days per 1,000 after the first year. The Food
/// Foundation's Food Insecurity Tracker, round 16 (January 2025): 5% of UK
/// households had not eaten for a whole day in the past month because
/// they could not afford or get food, at least 1.7 household-days per
/// 1,000. Design call: the hamlet should be no hungrier than about that.
pub const HUNGER_PER_K: u64 = 2;

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn year_start(year: u64) -> Tick {
    at((year - 1) * YEAR_DAYS + 1, 0, 0)
}

/// Deci-degrees as "-1.5".
fn dc(v: i64) -> String {
    let s = if v < 0 { "-" } else { "" };
    format!("{s}{}.{}", v.abs() / 10, v.abs() % 10)
}

/// t/ha x 100 as "7.65".
fn tha(v: i64) -> String {
    format!("{}.{:02}", v / 100, v % 100)
}

// ---------------------------------------------------------------------
// The hamlet
// ---------------------------------------------------------------------

/// Brookside (without its brook), filled by newcomers, in Management with
/// the county's start-up grant: the village of Sections 31 to 35 when
/// `seed` is [`brookside::BROOKSIDE_SEED`].
pub fn managed(seed: u64) -> (World, u64) {
    let p = brookside::village_seeded(false, seed);
    let mut w = p.w;
    w.run_until(at(p.day, 0, 0));
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: START_GRANT_P,
    })
    .expect("t19: public works");
    (w, p.day)
}

#[derive(Clone)]
pub struct Hamlet {
    pub w: World,
    /// The day everything was turned on (a weekday in year 1).
    pub day: u64,
    /// Households when everything was turned on: the newcomers' cap.
    pub cap: u32,
    /// What each setting-up command said (refusals start "REFUSED").
    pub messages: Vec<String>,
}

/// The managed hamlet: every system on, a gritting route over every
/// street, a county bus stop, a farm with two fields, and newcomers capped
/// at the households it has.
pub fn hamlet(seed: u64) -> Hamlet {
    let (mut w, day) = managed(seed);
    let cap = w.live_households() as u32;
    let mut messages = Vec::new();
    let mut say = |what: &str, r: Result<String, String>| {
        messages.push(match r {
            Ok(s) => format!("{what}: {s}"),
            Err(e) => format!("REFUSED {what}: {e}"),
        })
    };
    for (what, c) in [
        ("weather", Command::SetWeather { on: true }),
        ("winter roads", Command::SetWinterRoads { on: true }),
        ("regional economy", Command::SetRegionalEconomy { on: true }),
        (
            "building condition",
            Command::SetBuildingCondition {
                on: true,
                parish_repairs: true,
            },
        ),
        ("999 calls", Command::SetMedical { on: true }),
        ("fires", Command::SetFires { on: true }),
        ("funerals", Command::SetFunerals { on: true }),
        (
            "newcomers",
            Command::SetSettlement {
                enabled: true,
                max_households: cap,
            },
        ),
    ] {
        let r = w.submit(c);
        say(what, r);
    }
    let streets: Vec<RoadId> = w
        .roads
        .iter()
        .filter(|r| !r.removed && r.kind == EdgeKind::Street)
        .map(|r| r.id)
        .collect();
    let mut gritted = 0;
    for r in &streets {
        if w.submit(Command::GritRoad { road: *r, on: true }).is_ok() {
            gritted += 1;
        }
    }
    say(
        "gritting route",
        if gritted == streets.len() {
            Ok(format!("all {gritted} streets"))
        } else {
            Err(format!("{gritted} of {} streets", streets.len()))
        },
    );
    let r = w.submit(Command::PlaceBuilding {
        def: "ec.bus_stop".into(),
        front: m(BUS_STOP.0, BUS_STOP.1),
        rot: 3,
    });
    say("bus stop", r);
    let r = w.submit(Command::PlaceBuilding {
        def: "ec.farmyard".into(),
        front: m(FARMYARD_FRONT.0, FARMYARD_FRONT.1),
        rot: 2,
    });
    say("farmyard", r);
    if let Some(farm) = w
        .places
        .iter()
        .rev()
        .find(|p| p.kind == PlaceKind::Farm)
        .map(|p| p.id)
    {
        for (name, c) in [("Top Field", &TOP_FIELD), ("Brook Piece", &BROOK_PIECE)] {
            let r = w.submit(Command::AddField {
                name: name.into(),
                corners: c.iter().map(|p| m(p.0, p.1)).collect(),
                farm,
            });
            say(name, r);
        }
    }
    Hamlet {
        w,
        day,
        cap,
        messages,
    }
}

/// Who is where and how the shops stand, at one moment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sample {
    pub people: u32,
    pub households: u32,
    pub hungry: u32,
    pub at_school: u32,
    pub in_towns: u32,
    pub employed: u32,
    pub seeking: u32,
    pub shelf: i64,
    pub unmet: u64,
    pub children: u32,
    pub retired: u32,
    /// Aged 15 to 44.
    pub fertile: u32,
}

pub fn sample(w: &World) -> Sample {
    let mut s = Sample {
        households: w.live_households() as u32,
        shelf: w.shops.iter().map(|s| s.shelf_units).sum(),
        unmet: w.shops.iter().map(|s| s.unmet_visits).sum(),
        ..Default::default()
    };
    for r in w.residents.iter().filter(|r| r.state != ResState::Gone) {
        s.people += 1;
        s.hungry += r.today.went_hungry as u32;
        if let ResState::At(p) = r.state {
            match w.place(p).kind {
                PlaceKind::School => s.at_school += 1,
                PlaceKind::Region => s.in_towns += 1,
                _ => {}
            }
        }
        if r.job.is_some() {
            s.employed += 1;
        } else if r.seeking_work {
            s.seeking += 1;
        }
        if (15..=44).contains(&r.age) {
            s.fertile += 1;
        }
        if r.age < 17 {
            s.children += 1;
        } else if r.age >= 67 {
            s.retired += 1;
        }
    }
    s
}

/// The parish's money from `from` (ledger index) on, by what it was for:
/// (into the parish?, reason without its numbers) -> (pence, entries).
pub fn parish_flows(w: &World, from: usize) -> BTreeMap<(bool, String), (i64, u32)> {
    let mut by: BTreeMap<(bool, String), (i64, u32)> = BTreeMap::new();
    for e in w.ledger[from..].iter().filter(|e| {
        e.ledger == Ledger::Money && (e.from == Account::Parish) != (e.to == Account::Parish)
    }) {
        let key: String = e
            .reason
            .split(|c: char| c.is_ascii_digit() || c == '(' || c == ':' || c == ',')
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
        let x = by.entry((e.to == Account::Parish, key)).or_default();
        x.0 += e.amount;
        x.1 += 1;
    }
    by
}

/// One-off money: the county's start-up grant, government capital grants
/// (and any repaid) and what the parish built with them. Everything else is
/// the parish's ordinary books.
pub fn one_off(reason: &str) -> bool {
    reason.starts_with("county start-up grant")
        || reason.starts_with("public works")
        || reason.starts_with("capital grant")
}

/// Ordinary income and outgoings in pence.
pub fn ordinary(by: &BTreeMap<(bool, String), (i64, u32)>) -> (i64, i64) {
    let mut io = (0, 0);
    for ((into, k), (p, _)) in by {
        if one_off(k) {
            continue;
        }
        if *into {
            io.0 += p;
        } else {
            io.1 += p;
        }
    }
    io
}

/// Crates put on shop shelves (ledger entries from `from` on, ticks in
/// `[t0, t1)`).
fn crates_in(w: &World, from: usize, t0: Tick, t1: Tick) -> Vec<(Tick, ShipmentId)> {
    w.ledger[from..]
        .iter()
        .filter(|e| {
            e.ledger == Ledger::Stock && e.reason == "delivery" && e.tick >= t0 && e.tick < t1
        })
        .filter_map(|e| e.reference.map(|r| (e.tick, r)))
        .collect()
}

/// The village edges that meet the junction with the regional road (all
/// but the regional road's own).
pub fn junction_edges(w: &World) -> Vec<EdgeId> {
    let Some(g) = w.gateway_place().map(|g| w.place(g).node) else {
        return Vec::new();
    };
    let Some(link) = w
        .graph
        .edges
        .iter()
        .find(|e| !e.removed && (e.a == g || e.b == g))
    else {
        return Vec::new();
    };
    let j = link.other(g);
    w.graph
        .edges
        .iter()
        .filter(|e| !e.removed && e.id != link.id && (e.a == j || e.b == j))
        .map(|e| e.id)
        .collect()
}

fn close_junction(w: &mut World, label: &str) -> Vec<String> {
    let mut out = Vec::new();
    for e in junction_edges(w) {
        let what = w.graph.edges[e.index()].label.clone();
        let r = w.submit(Command::ScheduleWorks {
            edge: e,
            minutes: 24 * 60,
            label: label.into(),
        });
        out.push(match r {
            Ok(s) => format!("{what}: {s}"),
            Err(e) => format!("REFUSED {what}: {e}"),
        });
    }
    out
}

/// A day of the watched year.
#[derive(Clone, Debug, Default)]
pub struct DayRow {
    pub day: u64,
    pub min_dc: i64,
    pub max_dc: i64,
    pub snow_mm: i64,
    pub grit_runs: u32,
    pub grit_p: i64,
    /// At 11:00.
    pub noon: Sample,
    /// At 23:00.
    pub night: Sample,
    pub crates: u32,
}

/// A day of the burst main beside the same day without it.
#[derive(Clone, Debug, Default)]
pub struct TwinRow {
    pub day: u64,
    pub burst: DayRow,
    pub control: DayRow,
}

#[derive(Clone, Debug, Default)]
pub struct YearRun {
    pub cap: u32,
    pub setup: Vec<String>,
    pub days: Vec<DayRow>,
    pub twins: Vec<TwinRow>,
    pub closures: Vec<String>,
    /// Why shipments were held while the junction was shut (first seen).
    pub held: Vec<(Tick, String)>,
    pub crates_while_shut: u32,
    pub reopened: Tick,
    pub first_crate_after: Option<Tick>,
    pub shelves_back: Option<Tick>,
    pub hungry_after: (u32, u32),
    pub unmet_while_shut: (u64, u64),
    pub most_households: u32,
    pub flows: Vec<(bool, String, i64, u32)>,
    pub parish_start: i64,
    pub parish_end: i64,
    pub ordinary: (i64, i64),
    pub replayed: bool,
    pub mode_kept: bool,
    pub violations: Vec<String>,
    pub hash: u64,
    pub control_hash: u64,
    /// Day 52 12:00, the junction shut (for the game).
    pub save: String,
}

fn day_row(w: &World, day: u64, from: usize, noon: Sample, night: Sample) -> DayRow {
    let wx = w.weather.days.iter().find(|d| d.day == day);
    let (t0, t1) = (at(day, 0, 0), at(day + 1, 0, 0));
    let mut r = DayRow {
        day,
        min_dc: wx.map_or(0, |d| d.min_dc),
        max_dc: wx.map_or(0, |d| d.max_dc),
        snow_mm: wx.map_or(0, |d| d.snow_um / 1000),
        noon,
        night,
        crates: crates_in(w, from, t0, t1).len() as u32,
        ..Default::default()
    };
    for e in w.ledger[from..].iter().filter(|e| {
        e.ledger == Ledger::Money
            && e.from == Account::Parish
            && e.tick >= t0
            && e.tick < t1
            && e.reason.starts_with("gritting run")
    }) {
        r.grit_runs += 1;
        r.grit_p += e.amount;
    }
    r
}

/// The managed hamlet's second year, with the burst main and its twin.
pub fn year_run() -> YearRun {
    let h = hamlet(brookside::BROOKSIDE_SEED);
    let mut w = h.w;
    let mut run = YearRun {
        cap: h.cap,
        setup: h.messages,
        ..Default::default()
    };
    let (y0, y1) = (year_start(WATCH_YEAR), year_start(WATCH_YEAR + 1));
    w.run_until(y0);
    let from = w.ledger.len();
    run.parish_start = w.balance(Account::Parish);
    let burst = at(BURST_DAY, 6, 0);
    let reopen = burst + CLOSED_DAYS * TICKS_PER_DAY;
    run.reopened = reopen;
    let mut control: Option<World> = None;
    let mut noon = (Sample::default(), Sample::default());
    let mut held = BTreeSet::new();
    let mut unmet_at_burst = (0, 0);
    let mut hungry_after = (0, 0);
    let mut t = y0;
    while t < y1 {
        t += HOUR;
        if t > burst && control.is_none() {
            // The twin leaves here, the hour before the main bursts.
            w.run_until(burst);
            control = Some(w.clone());
            let s = sample(&w);
            unmet_at_burst = (s.unmet, s.unmet);
            run.closures.extend(close_junction(&mut w, BURST_LABEL));
        }
        for k in 1..CLOSED_DAYS {
            let again = burst + k * TICKS_PER_DAY;
            if t > again && t - HOUR <= again {
                // The repair overruns: shut again the second the first
                // closure ends.
                w.run_until(again + 1);
                run.closures.extend(close_junction(
                    &mut w,
                    &format!("{BURST_LABEL} (day {})", k + 1),
                ));
                if let Some(c) = control.as_mut() {
                    c.run_until(again + 1);
                }
            }
        }
        w.run_until(t);
        if let Some(c) = control.as_mut() {
            c.run_until(t);
        }
        if t == burst + 30 * HOUR {
            // Mid-closure, for the game: the second day of the works.
            run.save = w.save_string();
        }
        let s = sample(&w);
        run.most_households = run.most_households.max(s.households);
        if t > burst && t <= reopen {
            for sh in &w.shipments {
                if let Some(why) = &sh.blocked {
                    if held.insert(why.clone()) {
                        run.held.push((t, why.clone()));
                    }
                }
            }
            if t == reopen {
                let c = sample(control.as_ref().expect("twin"));
                run.unmet_while_shut = (s.unmet - unmet_at_burst.0, c.unmet - unmet_at_burst.1);
            }
        }
        if t > reopen {
            let c = control.as_ref().expect("twin");
            if run.shelves_back.is_none() && s.shelf * 10 >= sample(c).shelf * 9 {
                run.shelves_back = Some(t);
            }
        }
        if t % (6 * HOUR) == 0 {
            for v in w.check_invariants() {
                if run.violations.len() < 20 {
                    run.violations.push(format!("{}: {v}", fmt_tick(t)));
                }
            }
        }
        let day = ec_sim_core::time::day_of(t - 1);
        let hour = (t % TICKS_PER_DAY) / HOUR;
        if hour == 11 {
            noon = (s, control.as_ref().map(sample).unwrap_or_default());
        }
        if hour == 23 {
            let row = day_row(&w, day, from, noon.0, s);
            if let Some(c) = control.as_ref() {
                let cs = sample(c);
                if t >= reopen + TICKS_PER_DAY {
                    hungry_after.0 += s.hungry;
                    hungry_after.1 += cs.hungry;
                }
                let cfrom = from.min(c.ledger.len());
                run.twins.push(TwinRow {
                    day,
                    burst: row.clone(),
                    control: day_row(c, day, cfrom, noon.1, cs),
                });
            }
            run.days.push(row);
        }
    }
    run.hungry_after = hungry_after;
    run.crates_while_shut = crates_in(&w, from, burst, reopen).len() as u32;
    run.first_crate_after = crates_in(&w, from, reopen, y1).first().map(|c| c.0);
    let by = parish_flows(&w, from);
    run.ordinary = ordinary(&by);
    run.flows = by
        .into_iter()
        .map(|((i, k), (p, n))| (i, k, p, n))
        .collect();
    run.parish_end = w.balance(Account::Parish);
    let (inn, out) = run.flows.iter().fold((0, 0), |a, f| {
        if f.0 {
            (a.0 + f.2, a.1)
        } else {
            (a.0, a.1 + f.2)
        }
    });
    run.replayed = run.parish_start + inn - out == run.parish_end;
    run.mode_kept = w.works.mode == WorksMode::Management;
    for v in w.check_invariants() {
        run.violations.push(format!("end: {v}"));
    }
    run.hash = w.state_hash();
    run.control_hash = control.map(|c| c.state_hash()).unwrap_or(0);
    run
}

// ---------------------------------------------------------------------
// A blank map
// ---------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct BlankRun {
    pub steps: Vec<(String, String)>,
    pub no_homes: Option<String>,
    pub cut_off: Option<String>,
    pub households_cut_off: u32,
    pub shop_said: String,
    pub lane_said: String,
    pub first_arrival: Option<(Tick, String)>,
    pub first_staff: Option<(Tick, String)>,
    pub opening_stock: i64,
    pub first_crate: Option<(Tick, String)>,
    pub first_sale: Option<(Tick, String)>,
    pub sale_after_crate: Option<(Tick, String)>,
    pub households: u32,
    pub people: u32,
    pub violations: Vec<String>,
}

fn road(w: &mut World, a: (i64, i64), b: (i64, i64), kind: EdgeKind) -> Result<String, String> {
    w.submit(Command::BuildRoad {
        a: m(a.0, a.1),
        b: m(b.0, b.1),
        kind,
        bend: None,
        raised: false,
    })
}

fn build(w: &mut World, def: &str, x: i64, y: i64, rot: u32) -> Result<String, String> {
    w.submit(Command::PlaceBuilding {
        def: def.into(),
        front: m(x, y),
        rot,
    })
}

/// From a blank map to the first local purchase.
pub fn blank_run() -> BlankRun {
    let mut w = World::blank(BLANK_SEED);
    w.trace_enabled = true;
    let mut run = BlankRun::default();
    let mut step = |what: &str, r: Result<String, String>| {
        run.steps
            .push((what.into(), r.unwrap_or_else(|e| format!("REFUSED: {e}"))));
    };
    let r = w.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: START_GRANT_P,
    });
    step("Management, with the county's start-up grant", r);
    let r = w.submit(Command::SetSettlement {
        enabled: true,
        max_households: 8,
    });
    step("Newcomers on (up to 8 households)", r);
    w.run_until(at(1, 7, 0));
    run.no_homes = w.settlement.last_block.clone();
    // Two cottages on a street that does not reach the main road.
    let r = road(&mut w, (-100, 120), (-300, 120), EdgeKind::Street);
    step("A street on its own, north of where the village will be", r);
    for x in [-150, -250] {
        let r = build(&mut w, "ec.cottage", x, 126, 0);
        step(&format!("A cottage on it at x {x}"), r);
    }
    w.run_until(at(1, 8, 0));
    run.cut_off = w.settlement.last_block.clone();
    run.households_cut_off = w.live_households() as u32;
    // The main street from the regional road, and a lane up to the street.
    for (a, b) in [
        ((300, 0), (280, 0)),
        ((280, 0), (20, 0)),
        ((20, 0), (-150, 0)),
        ((-150, 0), (-150, 120)),
    ] {
        let r = road(&mut w, a, b, EdgeKind::Street);
        step(&format!("Street {a:?} to {b:?}"), r);
    }
    let r = build(&mut w, "ec.shop_with_flat", 90, 6, 0);
    run.shop_said = r.clone().unwrap_or_else(|e| format!("REFUSED: {e}"));
    step("A shop with a flat over it", r);
    let r = road(&mut w, (102, 0), (102, 24), EdgeKind::ServiceLane);
    step("A service lane behind the shop", r);
    let r = road(&mut w, (102, 24), (84, 24), EdgeKind::ServiceLane);
    run.lane_said = r.clone().unwrap_or_else(|e| format!("REFUSED: {e}"));
    step("... round to its goods-in", r);
    let r = build(&mut w, "ec.yard", 230, -6, 2);
    step("A carrier's yard", r);
    for x in [-90, -40, 160] {
        let r = build(&mut w, "ec.cottage", x, 6, 0);
        step(&format!("A cottage on the main street at x {x}"), r);
    }
    if let Some(s) = w.shops.first() {
        run.opening_stock = w
            .ledger
            .iter()
            .filter(|e| {
                e.ledger == Ledger::Stock
                    && e.reason == "opening stock"
                    && e.to == Account::Shelf(s.id)
            })
            .map(|e| e.amount)
            .sum();
    }
    let end = at(5, 0, 0);
    let mut t = w.tick;
    let mut trace_from = 0;
    while t < end {
        t += MIN;
        w.run_until(t);
        if run.first_arrival.is_none() {
            if let Some(l) = w.trace[trace_from..]
                .iter()
                .find(|l| l.contains("arrived from the region"))
            {
                run.first_arrival = Some((t, l.clone()));
            }
            trace_from = w.trace.len();
        }
        if run.first_staff.is_none() {
            if let Some(r) = w.residents.iter().find(|r| r.job.is_some()) {
                let job = r.job.expect("job");
                let place = w.place(w.jobs[job.index()].place).name.clone();
                run.first_staff = Some((t, format!("{} ({}) at {place}", r.name, r.id)));
            }
        }
        if run.first_crate.is_none() {
            if let Some(e) = w
                .ledger
                .iter()
                .find(|e| e.ledger == Ledger::Stock && e.reason == "delivery")
            {
                let shop = match e.to {
                    Account::Shelf(s) => w.shops[s.index()].name.clone(),
                    _ => "?".into(),
                };
                let sid = e.reference.expect("shipment");
                let sh = w.shipment(sid);
                let came = sh.history.first().map(|h| h.1.clone()).unwrap_or_default();
                run.first_crate = Some((
                    e.tick,
                    format!("{} units onto {shop}'s shelves ({sid}; {came})", e.amount),
                ));
            }
        }
        let sale = |e: &&LedgerEntry| e.ledger == Ledger::Stock && e.reason == "retail sale";
        if run.first_sale.is_none() || (run.sale_after_crate.is_none() && run.first_crate.is_some())
        {
            let after = run.first_crate.as_ref().map_or(Tick::MAX, |c| c.0);
            for e in w.ledger.iter().filter(sale) {
                let who = match e.to {
                    Account::Pantry(h) => w.households[h.index()].name.clone(),
                    _ => "?".into(),
                };
                let what = format!("{} unit(s) to {who}", e.amount);
                if run.first_sale.is_none() {
                    run.first_sale = Some((e.tick, what.clone()));
                }
                if e.tick >= after {
                    run.sale_after_crate = Some((e.tick, what));
                    break;
                }
            }
        }
    }
    run.households = w.live_households() as u32;
    run.people = w
        .residents
        .iter()
        .filter(|r| r.state != ResState::Gone)
        .count() as u32;
    run.violations = w.check_invariants();
    run
}

// ---------------------------------------------------------------------
// Ten villager years, four seeds
// ---------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct YearRow {
    pub year: u64,
    pub people: u32,
    pub households: u32,
    pub children: u32,
    pub retired: u32,
    pub births: u32,
    pub deaths: u32,
    pub moved_away: u32,
    /// Sum over the year's days of each live resident's chance of dying
    /// that day (parts per million of a death).
    pub death_ppm_days: u64,
    pub person_days: u64,
    /// Person-days of residents aged 15 to 44.
    pub fertile_days: u64,
    pub employed_days: u64,
    pub seeking_days: u64,
    pub hungry: u32,
    pub ordinary_in: i64,
    pub ordinary_out: i64,
    pub one_off: i64,
    /// Each field's harvest, t/ha x 100.
    pub wheat: Vec<i64>,
    pub most_households: u32,
}

#[derive(Clone, Debug, Default)]
pub struct SeedRun {
    pub seed: u64,
    pub cap: u32,
    pub setup_ok: bool,
    pub start_people: u32,
    pub years: Vec<YearRow>,
    pub violations: Vec<String>,
    pub hash: u64,
}

impl SeedRun {
    pub fn unemployed_pml(&self) -> u64 {
        let (e, s) = self
            .years
            .iter()
            .skip(1)
            .fold((0, 0), |a, y| (a.0 + y.employed_days, a.1 + y.seeking_days));
        s * 1000 / (e + s).max(1)
    }
    pub fn hungry_pml(&self) -> u64 {
        let (h, d) = self
            .years
            .iter()
            .fold((0, 0), |a, y| (a.0 + y.hungry as u64, a.1 + y.person_days));
        h * 1000 / d.max(1)
    }
    pub fn hungry_per_100k(&self) -> u64 {
        let (h, d) = self
            .years
            .iter()
            .fold((0, 0), |a, y| (a.0 + y.hungry as u64, a.1 + y.person_days));
        h * 100_000 / d.max(1)
    }
}

/// One Brookside over `years` villager years after its first.
pub fn long_run(seed: u64, years: u64) -> SeedRun {
    let h = hamlet(seed);
    let mut run = SeedRun {
        seed,
        cap: h.cap,
        setup_ok: h.messages.iter().all(|m| !m.starts_with("REFUSED")),
        ..Default::default()
    };
    let mut w = h.w;
    w.run_until(year_start(2));
    run.start_people = sample(&w).people;
    for year in 2..2 + years {
        let from = w.ledger.len();
        let harvests = w.farm.harvests.len();
        let mut row = YearRow {
            year,
            ..Default::default()
        };
        for day in (year - 1) * YEAR_DAYS + 1..=year * YEAR_DAYS {
            w.run_until(at(day, 23, 0));
            let s = sample(&w);
            row.hungry += s.hungry;
            row.person_days += s.people as u64;
            row.fertile_days += s.fertile as u64;
            row.employed_days += s.employed as u64;
            row.seeking_days += s.seeking as u64;
            row.most_households = row.most_households.max(s.households);
            row.death_ppm_days += w
                .residents
                .iter()
                .filter(|r| r.state != ResState::Gone)
                .map(|r| mortality_ppm(r.age))
                .sum::<u64>();
        }
        w.run_until(year_start(year + 1));
        let s = sample(&w);
        row.people = s.people;
        row.households = s.households;
        row.children = s.children;
        row.retired = s.retired;
        if let Some(b) = w.life.years.iter().find(|b| b.year == year) {
            row.births = b.births;
            row.deaths = b.deaths;
            row.moved_away = b.moved_away;
        }
        let by = parish_flows(&w, from);
        (row.ordinary_in, row.ordinary_out) = ordinary(&by);
        row.one_off = by
            .iter()
            .filter(|((_, k), _)| one_off(k))
            .map(|((i, _), (p, _))| if *i { *p } else { -*p })
            .sum();
        row.wheat = w.farm.harvests[harvests..]
            .iter()
            .filter(|h| h.area_m2 > 0)
            .map(|h| h.kg * 1000 / h.area_m2)
            .collect();
        for v in w.check_invariants() {
            if run.violations.len() < 20 {
                run.violations.push(format!("year {year}: {v}"));
            }
        }
        run.years.push(row);
    }
    run.hash = w.state_hash();
    run
}

// ---------------------------------------------------------------------
// The report
// ---------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct T19Report {
    pub checks: Vec<Check>,
    pub blank: BlankRun,
    pub year: YearRun,
    pub seeds: Vec<SeedRun>,
    pub repeat_hash: u64,
}

pub fn sqrt_ceil(x: u64) -> u64 {
    let mut r = (x as f64).sqrt() as u64;
    while r * r < x {
        r += 1;
    }
    r
}

/// Within two standard deviations of a Poisson count with expectation
/// `e_milli` / 1000 (plus one, for small numbers).
pub fn poisson_ok(obs: u64, e_milli: u64) -> bool {
    let band = 2 * sqrt_ceil(e_milli * 1000) + 1000;
    (obs * 1000).abs_diff(e_milli) <= band
}

pub fn run() -> T19Report {
    let mut rep = T19Report {
        blank: blank_run(),
        year: year_run(),
        ..Default::default()
    };
    for s in SEEDS {
        rep.seeds.push(long_run(s, LONG_YEARS));
    }
    rep.repeat_hash = long_run(SEEDS[0], LONG_YEARS).hash;
    let mut checks = Vec::new();

    // A blank map.
    let b = &rep.blank;
    let no_homes = b.no_homes.clone().unwrap_or_default();
    checks.push(check(
        "blank map: newcomers turned away while there are no homes, saying so",
        no_homes.contains("no empty homes"),
        format!("\"{no_homes}\""),
    ));
    let cut = b.cut_off.clone().unwrap_or_default();
    checks.push(check(
        "blank map: homes no one can reach turn newcomers away with an actionable reason",
        cut.contains("none can be reached on foot from the main road") && b.households_cut_off == 0,
        format!("\"{cut}\"; households {}", b.households_cut_off),
    ));
    checks.push(check(
        "blank map: a shop with no cart way to its goods-in is built with a warning, and the lane clears it",
        b.shop_said.contains("deliveries cannot reach it yet")
            && !b.lane_said.starts_with("REFUSED"),
        format!("shop: \"{}\"; lane: \"{}\"", b.shop_said, b.lane_said),
    ));
    let arr = b
        .first_arrival
        .clone()
        .unwrap_or((Tick::MAX, String::new()));
    let staff = b.first_staff.clone().unwrap_or((Tick::MAX, String::new()));
    let crate_ = b.first_crate.clone().unwrap_or((Tick::MAX, String::new()));
    let sale = b
        .sale_after_crate
        .clone()
        .unwrap_or((Tick::MAX, String::new()));
    checks.push(check(
        "blank map: the first household walks in from the regional road",
        arr.0 < Tick::MAX,
        format!("{} {}", fmt_tick(arr.0.min(at(9, 0, 0))), arr.1),
    ));
    checks.push(check(
        "blank map: first occupants, then a shop worker, then a crate on the shelves, then a sale from them",
        arr.0 <= staff.0 && staff.0 <= crate_.0 && crate_.0 <= sale.0 && sale.0 < Tick::MAX,
        format!(
            "arrived {}; staff {}; crate {}; sale {}",
            fmt_tick(arr.0.min(at(9, 0, 0))),
            fmt_tick(staff.0.min(at(9, 0, 0))),
            fmt_tick(crate_.0.min(at(9, 0, 0))),
            fmt_tick(sale.0.min(at(9, 0, 0)))
        ),
    ));
    checks.push(check(
        "blank map: the books balance",
        b.violations.is_empty(),
        format!(
            "{} households, {} people; {} invariant violations",
            b.households,
            b.people,
            b.violations.len()
        ),
    ));

    // The hamlet's year.
    let y = &rep.year;
    checks.push(check(
        "hamlet: every system on, gritting route, bus stop and farm set up",
        y.setup.iter().all(|m| !m.starts_with("REFUSED")),
        y.setup
            .iter()
            .filter(|m| m.starts_with("REFUSED"))
            .cloned()
            .collect::<Vec<_>>()
            .join("; "),
    ));
    let last = y.days.last().map(|d| d.night).unwrap_or_default();
    checks.push(check(
        "hamlet: the capped size holds all year (never above the cap, full at the end)",
        y.most_households <= y.cap && last.households + 2 >= y.cap,
        format!(
            "cap {}; most at any hour {}; at the end {} households, {} people",
            y.cap, y.most_households, last.households, last.people
        ),
    ));
    let winter: Vec<&DayRow> = y
        .days
        .iter()
        .filter(|d| (d.day - 1) % YEAR_DAYS >= 21)
        .collect();
    let frosts = winter.iter().filter(|d| d.min_dc <= 0).count();
    let runs: u32 = y.days.iter().map(|d| d.grit_runs).sum();
    let grit: i64 = y.days.iter().map(|d| d.grit_p).sum();
    checks.push(check(
        "hamlet: winter comes, and the parish grits its roads",
        frosts > 0 && runs > 0,
        format!(
            "{frosts} of {} winter days with frost; {runs} gritting runs, {} from the parish",
            winter.len(),
            pounds(grit)
        ),
    ));
    checks.push(check(
        "freight: the burst main shuts the junction for two days",
        y.closures.len() >= 2 && y.closures.iter().all(|c| !c.starts_with("REFUSED")),
        y.closures.join("; "),
    ));
    checks.push(check(
        "freight: no crate gets through while it is shut, and the held ones say why",
        y.crates_while_shut == 0 && !y.held.is_empty(),
        format!(
            "{} crates onto shelves while shut; reasons: {}",
            y.crates_while_shut,
            y.held
                .iter()
                .map(|h| format!("\"{}\"", h.1))
                .collect::<Vec<_>>()
                .join("; ")
        ),
    ));
    let first = y.first_crate_after.map(|t| t - y.reopened);
    let back = y.shelves_back.map(|t| t - y.reopened);
    checks.push(check(
        "freight: deliveries resume within a day of reopening and the shelves recover within two",
        first.is_some_and(|d| d <= TICKS_PER_DAY) && back.is_some_and(|d| d <= 2 * TICKS_PER_DAY),
        format!(
            "first crate {} after reopening; shelves back to 90% of the twin's {} after",
            first.map_or("never".into(), |d| format!(
                "{} h {} min",
                d / HOUR,
                d % HOUR / MIN
            )),
            back.map_or("never".into(), |d| format!("{} h", d / HOUR))
        ),
    ));
    let after: Vec<&TwinRow> = y
        .twins
        .iter()
        .filter(|r| at(r.day, 11, 0) > y.reopened && crate::daily::weekday(r.day) < 5)
        .collect();
    let school_ok = after
        .iter()
        .all(|r| r.burst.noon.at_school + 1 >= r.control.noon.at_school);
    let towns_ok = after
        .first()
        .is_some_and(|r| r.burst.noon.in_towns * 10 >= r.control.noon.in_towns * 9);
    checks.push(check(
        "services: school and work in the towns are back the first weekday after reopening",
        !after.is_empty() && school_ok && towns_ok,
        after
            .iter()
            .map(|r| {
                format!(
                    "day {}: school {} (twin {}), in the towns {} (twin {})",
                    r.day,
                    r.burst.noon.at_school,
                    r.control.noon.at_school,
                    r.burst.noon.in_towns,
                    r.control.noon.in_towns
                )
            })
            .collect::<Vec<_>>()
            .join("; "),
    ));
    checks.push(check(
        "services: no more hunger than the twin from a day after reopening",
        y.hungry_after.0 <= y.hungry_after.1 + 2,
        format!(
            "hungry person-days {} (twin {}); empty-shelf visits while shut {} (twin {})",
            y.hungry_after.0, y.hungry_after.1, y.unmet_while_shut.0, y.unmet_while_shut.1
        ),
    ));
    checks.push(check(
        "parish: its books replay from the ledger, and ordinary income pays the ordinary bills",
        y.replayed && y.ordinary.0 >= y.ordinary.1 && y.mode_kept,
        format!(
            "{} + in - out = {}; ordinary income {} against {} out; Management kept: {}",
            pounds(y.parish_start),
            pounds(y.parish_end),
            pounds(y.ordinary.0),
            pounds(y.ordinary.1),
            y.mode_kept
        ),
    ));
    checks.push(check(
        "hamlet: no invariant broken (checked every six hours)",
        y.violations.is_empty(),
        y.violations.join("; "),
    ));

    // Ten villager years.
    let all = &rep.seeds;
    checks.push(check(
        "long runs: every hamlet set up",
        all.iter().all(|s| s.setup_ok),
        all.iter()
            .map(|s| format!("{:#x}: cap {}", s.seed, s.cap))
            .collect::<Vec<_>>()
            .join("; "),
    ));
    checks.push(check(
        "long runs: the capped size holds every year",
        all.iter().all(|s| {
            s.years
                .iter()
                .all(|y| y.most_households <= s.cap && y.households + 2 >= s.cap)
        }),
        all.iter()
            .map(|s| {
                format!(
                    "{:#x}: households {}..{} (cap {}), people {} -> {}",
                    s.seed,
                    s.years.iter().map(|y| y.households).min().unwrap_or(0),
                    s.years.iter().map(|y| y.most_households).max().unwrap_or(0),
                    s.cap,
                    s.start_people,
                    s.years.last().map_or(0, |y| y.people)
                )
            })
            .collect::<Vec<_>>()
            .join("; "),
    ));
    let deaths: u64 = all
        .iter()
        .flat_map(|s| s.years.iter())
        .map(|y| y.deaths as u64)
        .sum();
    let e_deaths: u64 = all
        .iter()
        .flat_map(|s| s.years.iter())
        .map(|y| y.death_ppm_days)
        .sum::<u64>()
        / (YEAR_DAYS * 1000);
    checks.push(check(
        "long runs: deaths match the life table",
        poisson_ok(deaths, e_deaths),
        format!(
            "{deaths} deaths against {}.{:03} expected from the residents' ages (within two standard deviations)",
            e_deaths / 1000,
            e_deaths % 1000
        ),
    ));
    let births: u64 = all
        .iter()
        .flat_map(|s| s.years.iter())
        .map(|y| y.births as u64)
        .sum();
    let fdays: u64 = all
        .iter()
        .flat_map(|s| s.years.iter())
        .map(|y| y.fertile_days)
        .sum();
    // Expected births (x 1000) at a fertility rate: per person-year aged
    // 15-44, TFR / 2 (women) / 30 (years).
    let e_at = |tfr: u64| fdays * tfr * 10 / (60 * YEAR_DAYS);
    let (lo, hi) = (e_at(*TFR_X100.start()), e_at(*TFR_X100.end()));
    let implied = births * 60 * YEAR_DAYS * 100 / fdays.max(1);
    checks.push(check(
        "long runs: births match England and Wales's fertility since 2016",
        (births * 1000 + 2 * sqrt_ceil(lo * 1000) + 1000 >= lo)
            && (births * 1000 <= hi + 2 * sqrt_ceil(hi * 1000) + 1000),
        format!(
            "{births} births in {} person-years aged 15-44: {}.{:03} expected at 1.41 children per woman, {}.{:03} at 1.81 (implied rate {}.{:02})",
            fdays / YEAR_DAYS,
            lo / 1000,
            lo % 1000,
            hi / 1000,
            hi % 1000,
            implied / 100,
            implied % 100
        ),
    ));
    checks.push(check(
        "long runs: unemployment averages within 1-10% after the first two years (ONS 4.6%)",
        all.iter()
            .all(|s| UNEMPLOYED_PCT.contains(&s.unemployed_pml().div_ceil(10))),
        all.iter()
            .map(|s| {
                let p = s.unemployed_pml();
                format!("{:#x}: {}.{}%", s.seed, p / 10, p % 10)
            })
            .collect::<Vec<_>>()
            .join("; "),
    ));
    checks.push(check(
        "long runs: under 2 hungry person-days per 1,000 (UK: 5% of households went a whole day without food in a month)",
        all.iter().all(|s| s.hungry_pml() < HUNGER_PER_K),
        all.iter()
            .map(|s| {
                let p = s.hungry_per_100k();
                format!(
                    "{:#x}: {}.{:02} per 1,000 person-days",
                    s.seed,
                    p / 100,
                    p % 100
                )
            })
            .collect::<Vec<_>>()
            .join("; "),
    ));
    checks.push(check(
        "long runs: the parish's ordinary income covers its ordinary bills every year",
        all.iter()
            .all(|s| s.years.iter().all(|y| y.ordinary_in >= y.ordinary_out)),
        all.iter()
            .map(|s| {
                let worst = s
                    .years
                    .iter()
                    .map(|y| y.ordinary_in - y.ordinary_out)
                    .min()
                    .unwrap_or(0);
                format!("{:#x}: worst year {}", s.seed, pounds(worst))
            })
            .collect::<Vec<_>>()
            .join("; "),
    ));
    let wheat: Vec<i64> = all
        .iter()
        .flat_map(|s| s.years.iter())
        .flat_map(|y| y.wheat.iter().copied())
        .collect();
    let mean = wheat.iter().sum::<i64>() / (wheat.len().max(1) as i64);
    checks.push(check(
        "long runs: wheat yields sit in Defra's range",
        !wheat.is_empty()
            && WHEAT_MEAN.contains(&mean)
            && wheat.iter().all(|t| WHEAT_ANY.contains(t)),
        format!(
            "{} field-years, mean {} t/ha (7-9), lowest {}, highest {}",
            wheat.len(),
            tha(mean),
            tha(wheat.iter().copied().min().unwrap_or(0)),
            tha(wheat.iter().copied().max().unwrap_or(0))
        ),
    ));
    checks.push(check(
        "long runs: no invariant broken",
        all.iter().all(|s| s.violations.is_empty()),
        all.iter()
            .flat_map(|s| s.violations.iter().cloned())
            .collect::<Vec<_>>()
            .join("; "),
    ));
    checks.push(check(
        "long runs: deterministic (one seed run twice)",
        rep.repeat_hash == all[0].hash,
        format!("{:016x} and {:016x}", all[0].hash, rep.repeat_hash),
    ));
    rep.checks = checks;
    rep
}

pub fn markdown(rep: &T19Report, build: &str, wall: &str) -> String {
    let mut md = String::new();
    md.push_str(&format!(
        "# T-19: simulation QA ({T19_NAME} v{T19_VERSION})\n\n"
    ));
    md.push_str(&format!("Build: {build}. Wall time: {wall}.\n\n"));
    md.push_str("T-19 (G2; SYS-09, SYS-12, SYS-14, SYS-25): \"Run multi-seed, long-run economy, population and farm simulations within calibrated ranges. Run the full-year managed hamlet through winter and a freight interruption. Verify the capped size, essential service recovery and ordinary ledger funding. From a blank map, trace the first occupants, delivered stock and local purchase, including a blocked case with an actionable reason.\" O-11: the recovery window is measured. Run it: `cargo run --release -p ec_headless -- t19`.\n\n");
    let passed = rep.checks.iter().filter(|c| c.pass).count();
    md.push_str(&format!("## Checks: {passed} of {}\n\n", rep.checks.len()));
    for c in &rep.checks {
        md.push_str(&format!(
            "- **{}** {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }

    let b = &rep.blank;
    md.push_str(&format!("\n## A blank map (seed {BLANK_SEED:#x})\n\n"));
    md.push_str(&format!(
        "Before anything is built, at 07:00: \"{}\"\n\n",
        b.no_homes.clone().unwrap_or_default()
    ));
    md.push_str("| What the player did | What the game said |\n|---|---|\n");
    for (what, said) in &b.steps {
        md.push_str(&format!("| {what} | {said} |\n"));
    }
    md.push_str(&format!(
        "\nWith only the street on its own, at 08:00: \"{}\"\n\n",
        b.cut_off.clone().unwrap_or_default()
    ));
    let line = |x: &Option<(Tick, String)>| {
        x.as_ref()
            .map_or("not seen".into(), |(t, s)| format!("{}: {s}", fmt_tick(*t)))
    };
    md.push_str(&format!(
        "- First household: {}\n- First shop worker: {}\n- Shop's opening stock: {} units\n- First crate on the shelves: {}\n- First sale: {}\n- First sale after the first crate: {}\n- After four days: {} households, {} people.\n",
        line(&b.first_arrival),
        line(&b.first_staff),
        b.opening_stock,
        line(&b.first_crate),
        line(&b.first_sale),
        line(&b.sale_after_crate),
        b.households,
        b.people
    ));

    let y = &rep.year;
    md.push_str(&format!(
        "\n## The managed hamlet's year (Brookside, villager year {WATCH_YEAR})\n\n"
    ));
    for s in &y.setup {
        md.push_str(&format!("- {s}\n"));
    }
    md.push_str(&format!(
        "\nAt {} (a {}) a burst water main shuts the village's road from the junction with the regional road, for a day and then, the repair overrunning, another:\n\n",
        fmt_tick(at(BURST_DAY, 6, 0)),
        crate::daily::weekday_name(BURST_DAY)
    ));
    for c in &y.closures {
        md.push_str(&format!("- {c}\n"));
    }
    md.push_str("\nWhy held shipments waited (first time each reason was seen):\n\n");
    for (t, why) in &y.held {
        md.push_str(&format!("- {}: {why}\n", fmt_tick(*t)));
    }
    md.push_str(&format!(
        "\n### Recovery (O-11)\n\nReopened {}. First crate on a shelf after that: {}. Shelves back to 90% of the twin's: {}.\n\n",
        fmt_tick(y.reopened),
        y.first_crate_after.map_or("never".into(), fmt_tick),
        y.shelves_back.map_or("never".into(), fmt_tick)
    ));
    md.push_str("| Day | Weekday | Min/max C | Hungry | At school 11:00 | In the towns 11:00 | Crates | Shelf units 23:00 |\n|---|---|---|---|---|---|---|---|\n");
    for r in &y.twins {
        md.push_str(&format!(
            "| {} | {} | {}/{} | {} ({}) | {} ({}) | {} ({}) | {} ({}) | {} ({}) |\n",
            r.day,
            crate::daily::weekday_name(r.day),
            dc(r.burst.min_dc),
            dc(r.burst.max_dc),
            r.burst.night.hungry,
            r.control.night.hungry,
            r.burst.noon.at_school,
            r.control.noon.at_school,
            r.burst.noon.in_towns,
            r.control.noon.in_towns,
            r.burst.crates,
            r.control.crates,
            r.burst.night.shelf,
            r.control.night.shelf
        ));
    }
    md.push_str("\nIn brackets: the twin with no burst main.\n\n### The year, day by day\n\n| Day | Min/max C | Snow mm | Gritting | People | Households | Hungry | At school | In the towns | Crates | Shelf |\n|---|---|---|---|---|---|---|---|---|---|---|\n");
    for d in &y.days {
        md.push_str(&format!(
            "| {} | {}/{} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            d.day,
            dc(d.min_dc),
            dc(d.max_dc),
            d.snow_mm,
            if d.grit_runs > 0 {
                format!("{} ({})", d.grit_runs, pounds(d.grit_p))
            } else {
                String::new()
            },
            d.night.people,
            d.night.households,
            d.night.hungry,
            d.noon.at_school,
            d.noon.in_towns,
            d.crates,
            d.night.shelf
        ));
    }
    md.push_str(&format!(
        "\n### The parish's year\n\nStart {}, end {}.\n\n| In/out | What for | Amount | Entries |\n|---|---|---|---|\n",
        pounds(y.parish_start),
        pounds(y.parish_end)
    ));
    for (i, k, p, n) in &y.flows {
        md.push_str(&format!(
            "| {} | {k}{} | {} | {n} |\n",
            if *i { "in" } else { "out" },
            if one_off(k) { " (one-off)" } else { "" },
            pounds(*p)
        ));
    }

    md.push_str(&format!(
        "\n## Ten villager years, four seeds\n\nEach is Brookside grown from its own seed (the same streets and buildings, different newcomers), set up as the hamlet above, then watched from villager year 2 to year {}.\n\n",
        LONG_YEARS + 1
    ));
    for s in &rep.seeds {
        md.push_str(&format!(
            "### Seed {:#x} (cap {} households, {} people at the start of year 2)\n\n| Year | People | Households | Children/retired | Births | Deaths (expected) | Moved away | Unemployed | Hungry | Parish ordinary in | Out | Wheat t/ha |\n|---|---|---|---|---|---|---|---|---|---|---|---|\n",
            s.seed, s.cap, s.start_people
        ));
        for y in &s.years {
            let e = y.death_ppm_days / YEAR_DAYS / 1000;
            let u = y.seeking_days * 1000 / (y.employed_days + y.seeking_days).max(1);
            md.push_str(&format!(
                "| {} | {} | {} | {}/{} | {} | {} ({}.{:02}) | {} | {}.{}% | {} | {} | {} | {} |\n",
                y.year,
                y.people,
                y.households,
                y.children,
                y.retired,
                y.births,
                y.deaths,
                e / 1000,
                e % 1000 / 10,
                y.moved_away,
                u / 10,
                u % 10,
                y.hungry,
                pounds(y.ordinary_in),
                pounds(y.ordinary_out),
                y.wheat
                    .iter()
                    .map(|t| tha(*t))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        md.push_str(&format!("\nState hash at the end: {:016x}\n\n", s.hash));
    }
    md.push_str(&format!(
        "Hamlet year state hash: {:016x} (twin {:016x})\n",
        y.hash, y.control_hash
    ));
    md
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bus::TOWN_CATCH;
    use crate::regional::TOWNS_SHOP_TIME;

    /// Codex review of PR #39: a commuter by bus ready to leave the towns
    /// in time for the last bus home must not stop to shop if that makes
    /// them miss it and wait in the towns overnight.
    #[test]
    fn no_shopping_in_the_towns_that_misses_the_last_bus_home() {
        let mut w = hamlet(brookside::BROOKSIDE_SEED).w;
        let day = 30;
        let last = w
            .bus_departures(at(day, 0, 0))
            .into_iter()
            .filter(|t| *t < at(day + 1, 0, 0))
            .max()
            .expect("a bus today");
        // Ready to go home with just time to catch the last bus, not to
        // shop first.
        let ready = last - TOWN_CATCH - 10 * MIN;
        assert!(ready + TOWNS_SHOP_TIME + TOWN_CATCH > last);
        w.run_until(ready);
        let towns = w.region_place().expect("the towns");
        let rid = w
            .residents
            .iter()
            .find(|r| {
                r.state != ResState::Gone
                    && r.job.is_some_and(|j| w.is_regional_job(j))
                    && w.rides_bus(r.id)
            })
            .map(|r| r.id)
            .expect("a bus commuter");
        let h = w.resident(rid).household;
        w.households[h.index()].shop_list = 3;
        let home = w.households[h.index()].home;
        let now = w.transit_trip(towns, home, ready).expect("a bus home now");
        assert_eq!(now.1 / TICKS_PER_DAY, ready / TICKS_PER_DAY, "home today");
        let pantry = w.households[h.index()].pantry_units;
        assert!(
            !w.towns_shop(rid, towns),
            "stopped to shop and missed the last bus"
        );
        assert_eq!(w.households[h.index()].pantry_units, pantry);
        // An hour earlier, with buses still to come, they shop.
        let mut w2 = hamlet(brookside::BROOKSIDE_SEED).w;
        w2.run_until(ready - HOUR);
        w2.households[h.index()].shop_list = 3;
        w2.households[h.index()].cash_p += 10_000;
        assert!(w2.towns_shop(rid, towns));
    }
}
