//! T-09 part 7: ice and snow on the roads (SYS-13 part 5; T-09 G2).
//!
//! Brookside (without its brook) through three villager winters of its
//! own weather, with winter roads on: first with no gritting, then with
//! its streets on a parish gritting route paid for in Management. Then the
//! first frosty evening again in Management with an empty parish account,
//! in Creative and with public works off. A snow day: a day of held snow
//! with and without the streets gritted. Braking on each surface (the T-31
//! street, someone stepping out 40 m ahead of the car). A save and load in
//! the deep snow. And winter roads off: nothing changes.

use crate::acceptance::Check;
use crate::brookside;
use crate::geo::EdgeKind;
use crate::model::*;
use crate::t31;
use crate::weather::{Sky, STEP};
use crate::winter::*;
use crate::works::{WorksMode, START_GRANT_P};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, day_of, time_of_day, TICKS_PER_DAY, TICKS_PER_HOUR};
use ec_sim_core::Tick;
use ec_sim_folk::life::day_of_year;

pub const WINTER_NAME: &str = "t09-winter-roads";
pub const WINTER_VERSION: u32 = 1;
/// Villager years of weather watched.
pub const YEARS: u64 = 3;
/// The snow day: held snow from 07:00 for this many hours.
pub const SNOW_HOURS: u64 = 24;
/// Someone steps out this far ahead of the car (mm).
pub const STEP_OUT_AHEAD_MM: i64 = 40_000;

const HOUR: Tick = TICKS_PER_HOUR;

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

fn money(p: i64) -> String {
    crate::works::pounds(p)
}

fn when(t: Tick) -> String {
    crate::farm::when(t)
}

fn t1(dc: i64) -> String {
    crate::weather::fmt_temp(dc)
}

fn mins(s: u64) -> String {
    format!("{}.{} min", s / 60, (s % 60) / 6)
}

/// One half hour's record.
#[derive(Clone, Debug, Default)]
pub struct StepRec {
    pub t: Tick,
    pub surface: Surface,
    pub air_dc: i64,
    pub road_dc: i64,
    pub sky: Sky,
    pub snow_um: i64,
    pub humidity: u32,
    pub wet: bool,
    pub salted: bool,
    /// A gritted street's surface (when there is a route).
    pub street: Option<Surface>,
    pub slowed_walks: u32,
    pub slowed_drives: u32,
    /// The evening's road forecast (at 18:00).
    pub forecast_dc: Option<i64>,
}

/// Brookside with weather and winter roads on, its works in `mode` with
/// `grant_p`, at the first day after it settled.
pub fn village(mode: WorksMode, grant_p: i64, grit_streets: bool) -> (World, u64) {
    let p = brookside::village_with(false);
    let mut w = p.w;
    w.run_until(at(p.day, 0, 0));
    w.submit(Command::SetWeather { on: true }).expect("weather");
    w.submit(Command::SetPublicWorks { mode, grant_p })
        .expect("public works");
    w.submit(Command::SetWinterRoads { on: true })
        .expect("winter roads");
    if grit_streets {
        for r in streets(&w) {
            w.submit(Command::GritRoad { road: r, on: true })
                .expect("the gritting route");
        }
    }
    (w, p.day)
}

/// The village's streets (not its service lanes or paths).
pub fn streets(w: &World) -> Vec<RoadId> {
    w.roads
        .iter()
        .filter(|r| !r.removed && r.kind == EdgeKind::Street)
        .map(|r| r.id)
        .collect()
}

/// The first day of the first winter on or after `day`.
pub fn winter_start(day: u64) -> u64 {
    let mut d = day;
    while day_of_year(d) < 21 {
        d += 1;
    }
    d
}

fn is_winter(day: u64) -> bool {
    day_of_year(day) >= 21
}

/// A street edge on the gritting route, to read its surface.
fn a_gritted_edge(w: &World) -> Option<EdgeId> {
    w.graph
        .edges
        .iter()
        .find(|e| !e.removed && e.road.is_some_and(|r| w.on_grit_route(r)))
        .map(|e| e.id)
}

/// Run `w` half hour by half hour to `end`, recording the winter days.
pub fn watch(w: &mut World, end: Tick) -> Vec<StepRec> {
    let street = a_gritted_edge(w);
    let mut v = Vec::new();
    let mut s = (w.tick / STEP + 1) * STEP;
    while s <= end {
        // Just past the step, so that the step at `s` has been worked out.
        w.run_until(s + 1);
        if is_winter(day_of(s)) {
            let n = &w.weather.now;
            let today = w.winter.days.last();
            v.push(StepRec {
                t: s,
                surface: w.winter.surface,
                air_dc: n.temp_dc,
                road_dc: w.road_temp_now(),
                sky: n.sky,
                snow_um: w.weather.snow_um,
                humidity: n.humidity,
                wet: s < w.winter.wet_until,
                salted: w.salted_now(),
                street: street.map(|e| w.edge_surface(e)),
                slowed_walks: today.map_or(0, |d| d.walks_slowed),
                slowed_drives: today.map_or(0, |d| d.drives_slowed),
                forecast_dc: (time_of_day(s) == RUN_AT).then(|| w.frost_forecast(s)),
            });
        }
        s += STEP;
    }
    v
}

/// A winter's people: walks and drives slowed, minutes added.
#[derive(Clone, Debug, Default)]
pub struct WinterSum {
    pub icy_halves: u32,
    pub snowy_halves: u32,
    pub walks_slowed: u32,
    pub drives_slowed: u32,
    pub walk_extra: u64,
    pub drive_extra: u64,
    /// The day the weather slowed the most walks: (day, walks, seconds).
    pub worst: Option<(u64, u32, u64)>,
}

fn sum_winters(w: &World) -> WinterSum {
    let mut s = WinterSum::default();
    for d in w.winter.days.iter().filter(|d| is_winter(d.day)) {
        s.icy_halves += d.halves[Surface::Ice.code()];
        s.snowy_halves += d.halves[Surface::Snow.code()] + d.halves[Surface::Deep.code()];
        s.walks_slowed += d.walks_slowed;
        s.drives_slowed += d.drives_slowed;
        s.walk_extra += d.walk_extra;
        s.drive_extra += d.drive_extra;
        if s.worst.is_none_or(|x| d.walks_slowed > x.1) && d.walks_slowed > 0 {
            s.worst = Some((d.day, d.walks_slowed, d.walk_extra));
        }
    }
    s
}

/// An evening's forecast against the night that came.
#[derive(Clone, Debug, Default)]
pub struct Night {
    pub evening: Tick,
    pub forecast_dc: i64,
    pub low_dc: i64,
    pub ran: bool,
    pub paid_p: i64,
    pub icy_lanes: u32,
    pub icy_streets: u32,
}

fn nights(w: &World, steps: &[StepRec]) -> Vec<Night> {
    let mut v = Vec::new();
    for s in steps.iter().filter(|s| time_of_day(s.t) == RUN_AT) {
        let night: Vec<&StepRec> = steps
            .iter()
            .filter(|x| x.t > s.t && x.t <= s.t + FORECAST_SPAN)
            .collect();
        let run = w.winter.runs.iter().find(|r| r.at == s.t && !r.snow);
        v.push(Night {
            evening: s.t,
            forecast_dc: s.forecast_dc.unwrap_or(i64::MAX),
            low_dc: night.iter().map(|x| x.road_dc).min().unwrap_or(s.road_dc),
            ran: run.is_some_and(|r| r.went),
            paid_p: run.map_or(0, |r| r.paid_p),
            icy_lanes: night.iter().filter(|x| x.surface == Surface::Ice).count() as u32,
            icy_streets: night
                .iter()
                .filter(|x| x.street == Some(Surface::Ice))
                .count() as u32,
        });
    }
    v
}

/// One surface's braking on the T-31 street.
#[derive(Clone, Debug, Default)]
pub struct Brake {
    pub surface: Surface,
    pub speed_mm_s: i64,
    /// A second's reaction and the hardest braking, mm.
    pub stop_mm: i64,
    pub stopped_short: bool,
    pub contact_mm_s: Option<i64>,
}

/// A resident steps out in front of a car on the T-31 street with the
/// roads held at `surface`.
pub fn braking(surface: Surface) -> Brake {
    let mut f = t31::build(t31::T31_SEED);
    f.w.submit(Command::SetWinterRoads { on: true })
        .expect("winter roads");
    f.w.submit(Command::HoldRoads {
        surface: Some(surface),
    })
    .expect("held roads");
    let track = t31::free_drive(&f);
    // The cottage furthest along the street, so the car is at full speed.
    let (_, rid) = *f.north.last().expect("a cottage");
    let into = crate::bodies::LANE_MM;
    // Where they leave the pavement, and how long they take to get there.
    let (kerb_x, to_kerb) = {
        let mut w = f.w.clone();
        w.fault_into_road(Actor::Resident(rid), into, t31::STEP_SPEED, 12)
            .expect("into the road");
        let fl = w.contact.faults.last().expect("the fault");
        let d = fl.path[0].dist_mm(fl.path[1]);
        (fl.path[1].x, ((d + fl.speed - 1) / fl.speed) as Tick)
    };
    // The driver sees them leave the pavement with the car this far off.
    let at = t31::reaches(&track, kerb_x - STEP_OUT_AHEAD_MM) - to_kerb;
    let set = t31::step_out(Actor::Resident(rid), into, t31::STEP_SPEED, 12);
    let (o, _) = t31::run(&f, "", "", at, &set, None, false);
    let speed = crate::transport::CAR_MM_PER_TICK * surface.drive_pace() / 1000;
    let decel = crate::contact::DECEL_MAX * surface.grip() / 1000;
    Brake {
        surface,
        speed_mm_s: speed,
        stop_mm: speed * crate::contact::REACT_TICKS as i64 + speed * speed / (2 * decel),
        stopped_short: o.incidents.is_empty() && o.stopped_short > 0,
        contact_mm_s: o.incidents.first().map(|i| i.rel_mm_s),
    }
}

/// The snow day: held snow from 07:00 on `day` for `SNOW_HOURS`, then let
/// go; watched to the next noon.
#[derive(Clone, Debug, Default)]
pub struct SnowDay {
    pub snowy_at: Option<Tick>,
    pub closed_at: Option<Tick>,
    pub deepest_um: i64,
    pub closed_edges: usize,
    pub could_not_drive: Vec<String>,
    pub waiting_in_towns: usize,
    pub drives_next_morning: u32,
    pub drive_extra: u64,
    pub walks_slowed: u32,
    pub runs: usize,
    pub open_streets: bool,
    pub save: String,
    pub hash: u64,
    pub violations: Vec<String>,
}

pub fn snow_day(mut w: World, day: u64) -> SnowDay {
    w.run_until(at(day, 7, 0));
    w.submit(Command::HoldWeather {
        sky: Some(Sky::Snow),
    })
    .expect("hold snow");
    let release = at(day, 7, 0) + SNOW_HOURS * HOUR;
    let end = at(day + 1, 12, 0);
    let mut out = SnowDay::default();
    let mut s = (w.tick / STEP + 1) * STEP;
    let mut released = false;
    while s <= end {
        if !released && s >= release {
            w.run_until(release);
            w.submit(Command::HoldWeather { sky: None })
                .expect("let the weather go");
            released = true;
        }
        w.run_until(s + 1);
        if out.snowy_at.is_none() && w.winter.surface >= Surface::Snow {
            out.snowy_at = Some(s);
        }
        if out.closed_at.is_none() && !w.winter.closed.is_empty() {
            out.closed_at = Some(s);
            out.save = w.save_string();
        }
        out.deepest_um = out.deepest_um.max(w.weather.snow_um);
        out.closed_edges = out.closed_edges.max(w.winter.closed.len());
        s += STEP;
    }
    let from = at(day + 1, 0, 0);
    for r in &w.residents {
        for (t, note) in &r.exceptions {
            if *t >= at(day, 7, 0) && note.contains("snow") {
                if note.starts_with("waiting in the towns") {
                    out.waiting_in_towns += 1;
                } else if note.starts_with("could not go") {
                    out.could_not_drive.push(format!("{}: {note}", r.name));
                }
            }
        }
    }
    if let Some(d) = w.winter.days.iter().find(|d| d.day == day_of(from)) {
        out.drives_next_morning = d.drives_slowed;
        out.drive_extra = d.drive_extra;
    }
    out.walks_slowed = w
        .winter
        .days
        .iter()
        .filter(|d| d.day == day || d.day == day + 1)
        .map(|d| d.walks_slowed)
        .sum();
    out.runs = w.winter.runs.iter().filter(|r| r.snow && r.went).count();
    out.open_streets = streets(&w).iter().all(|r| {
        w.graph
            .edges
            .iter()
            .filter(|e| !e.removed && e.road == Some(*r))
            .all(|e| w.winter.closed.binary_search(&e.id).is_err())
    });
    out.hash = w.state_hash();
    out.violations = w.check_invariants();
    out
}

#[derive(Clone, Debug, Default)]
pub struct WinterReport {
    pub checks: Vec<Check>,
    pub plain: WinterSum,
    pub gritted: WinterSum,
    pub nights: Vec<Night>,
    pub brakes: Vec<Brake>,
    pub run_price_p: i64,
    pub route_m: i64,
    pub hash: u64,
    /// An icy morning with the streets gritted, and the deep snow.
    pub ice_save: String,
    pub snow_save: String,
}

pub fn run() -> WinterReport {
    let mut rep = WinterReport::default();
    let mut checks = Vec::new();

    // ---- 1. Three winters with no gritting.
    let (mut plain, d0) = village(WorksMode::Management, START_GRANT_P, false);
    let end = at(d0 + YEARS * 28, 0, 0);
    let steps = watch(&mut plain, end);
    let cold_only = steps.iter().all(|s| match s.surface {
        Surface::Ice => s.road_dc <= 0,
        Surface::Snow | Surface::Deep => s.snow_um >= SNOW_LYING_UM || s.sky == Sky::Snow,
        Surface::Slush => false,
        Surface::Wet => s.wet || s.snow_um > 0,
        Surface::Dry => !s.wet && s.snow_um == 0,
    });
    let no_ice_warm = steps
        .iter()
        .filter(|s| s.road_dc > 0)
        .all(|s| s.surface != Surface::Ice);
    let icy: Vec<&StepRec> = steps.iter().filter(|s| s.surface == Surface::Ice).collect();
    let icy_nights = {
        let mut d: Vec<u64> = icy.iter().map(|s| day_of(s.t - 12 * HOUR)).collect();
        d.dedup();
        d.len()
    };
    let frost_air_above = icy.iter().filter(|s| s.air_dc > 0).count();
    rep.plain = sum_winters(&plain);
    let p = &rep.plain;
    checks.push(check(
        "Ice and snow come only with the cold and the wet",
        cold_only && no_ice_warm && !icy.is_empty(),
        format!(
            "{} winter half hours over {YEARS} winters: roads icy in {} ({icy_nights} nights; the road at or below 0 °C every time, the air still above freezing in {frost_air_above} of them: a clear night's road is three degrees colder than the air), snowy in {}, never icy with the road above freezing, never snowy without snow lying or falling, wet only after rain or melt",
            steps.len(),
            p.icy_halves,
            p.snowy_halves
        ),
    ));
    let (wd, ww, wx) = p.worst.unwrap_or_default();
    checks.push(check(
        "On ice and snow people walk and drive more slowly",
        p.walks_slowed > 0 && p.drives_slowed > 0 && p.walk_extra > 0 && p.drive_extra > 0,
        format!(
            "Over the winters, {} walks took {} longer in all and {} drives {} longer; the worst day ({}) slowed {ww} walks by {} (on ice 20% slower, on snow 7%; drives 42% slower on ice or snow, stretch by stretch)",
            p.walks_slowed,
            mins(p.walk_extra),
            p.drives_slowed,
            mins(p.drive_extra),
            when(at(wd, 0, 0)).trim_end_matches(", 00:00"),
            mins(wx)
        ),
    ));

    // ---- 2. The same winters with the streets gritted (Management).
    let (mut grit, _) = village(WorksMode::Management, START_GRANT_P, true);
    let parish0 = grit.balance(Account::Parish);
    rep.route_m = grit.grit_metres() / 1000;
    rep.run_price_p = run_price_p(rep.route_m);
    let gsteps = watch(&mut grit, end);
    rep.gritted = sum_winters(&grit);
    rep.nights = nights(&grit, &gsteps);
    let runs = &grit.winter.runs;
    let frost_runs: Vec<&GritRun> = runs.iter().filter(|r| !r.snow).collect();
    let all_evening = frost_runs
        .iter()
        .all(|r| time_of_day(r.at) == RUN_AT && r.forecast_dc <= FORECAST_DC && r.went);
    let mut missed = 0;
    let mut forecast_frosts = 0;
    let mut run_iff_forecast = true;
    for n in &rep.nights {
        if n.ran {
            forecast_frosts += 1;
        } else if n.low_dc <= 0 {
            missed += 1;
        }
        if n.ran != (n.forecast_dc <= FORECAST_DC) {
            run_iff_forecast = false;
        }
    }
    let never_icy_salted = gsteps
        .iter()
        .filter(|s| s.salted)
        .all(|s| s.street != Some(Surface::Ice));
    let icy_while_salted = gsteps
        .iter()
        .filter(|s| s.salted && s.surface == Surface::Ice)
        .count();
    checks.push(check(
        "The gritter goes out at six on a frosty forecast, and salt keeps the streets off the ice",
        all_evening
            && run_iff_forecast
            && forecast_frosts > 0
            && never_icy_salted
            && icy_while_salted > 0
            && missed == 0,
        format!(
            "{} evening runs, every one at 18:00 on a road forecast of +0.5 °C or below, and none otherwise; {} more in snow. In {icy_while_salted} half hours the lanes and pavements were icy while the salted streets stayed wet. Nights that froze with no salt down: {missed}",
            frost_runs.len(),
            runs.iter().filter(|r| r.snow).count()
        ),
    ));
    let g = &rep.gritted;
    checks.push(check(
        "Gritting the streets speeds the drives, not the walks",
        g.drive_extra < p.drive_extra && g.walk_extra == p.walk_extra,
        format!(
            "Drives slowed: {} ({} added) against {} ({} added) without gritting; walks slowed the same, {} ({} added): pavements are not gritted",
            g.drives_slowed,
            mins(g.drive_extra),
            p.drives_slowed,
            mins(p.drive_extra),
            g.walks_slowed,
            mins(g.walk_extra)
        ),
    ));
    let paid: i64 = runs.iter().map(|r| r.paid_p).sum();
    let parish_now = grit.balance(Account::Parish);
    let priced = runs
        .iter()
        .all(|r| r.price_p == run_price_p(r.metres) && (!r.went || r.paid_p == r.price_p));
    // The parish's other spending over the winters is the same with and
    // without the gritter: the difference is the gritting.
    let plain_parish = plain.balance(Account::Parish);
    checks.push(check(
        "Each run is paid for by the parish, at Suffolk's price a kilometre",
        priced && paid > 0 && plain_parish - parish_now == paid,
        format!(
            "Route {} m (the village's streets): {} a run ({} a km in 2024, {} in 2026 money). {} runs went out, {} paid in all: the parish ended {} lower than the same village with no gritting (it began with {})",
            rep.route_m,
            money(rep.run_price_p),
            money(RUN_P_PER_KM),
            money(crate::eras::buys_in_base(RUN_P_PER_KM, RUN_PRICE_YEAR)),
            runs.iter().filter(|r| r.went).count(),
            money(paid),
            money(plain_parish - parish_now),
            money(parish0)
        ),
    ));

    // ---- 3. Who pays: the first frosty evening in each mode.
    // The first evening the gritter went out before a night that froze,
    // with no salt down from an earlier run.
    let first = rep
        .nights
        .iter()
        .find(|n| {
            n.ran
                && n.icy_lanes > 0
                && !runs
                    .iter()
                    .any(|r| r.went && r.at < n.evening && r.at + SALT_LASTS > n.evening)
        })
        .map(|n| n.evening)
        .unwrap_or(end);
    let evening = |mode: WorksMode, grant: i64| -> (World, Option<GritRun>) {
        let (mut w, _) = village(mode, grant, true);
        w.run_until(first + HOUR);
        let r = w.winter.runs.iter().find(|r| r.at == first).cloned();
        (w, r)
    };
    let (broke, rb) = {
        let (mut w, _) = village(WorksMode::Management, 0, true);
        w.run_until(first - HOUR);
        // Fixture: the parish has spent its money elsewhere (through the
        // ledger).
        let all = w.balance(Account::Parish);
        w.move_money(
            Account::Parish,
            Account::External,
            all,
            "fixture: the parish account spent",
            None,
        );
        w.run_until(first + HOUR);
        let r = w.winter.runs.iter().find(|r| r.at == first).cloned();
        (w, r)
    };
    let (_, rc) = evening(WorksMode::Creative, 0);
    let (_, ro) = evening(WorksMode::Off, 0);
    let broke_icy = {
        let mut b = broke;
        let mut seen = false;
        let stop = first + FORECAST_SPAN;
        let e = a_gritted_edge(&b);
        while b.tick < stop {
            let t = b.tick + STEP;
            b.run_until(t);
            if e.is_some_and(|e| b.edge_surface(e) == Surface::Ice) {
                seen = true;
            }
        }
        seen
    };
    let pays = rb.as_ref().is_some_and(|r| !r.went && r.paid_p == 0)
        && rc
            .as_ref()
            .is_some_and(|r| r.went && r.by == "the Creative subsidy")
        && ro.as_ref().is_some_and(|r| r.went && r.paid_p == 0);
    checks.push(check(
        "No money, no gritter; Creative's subsidy pays; with works off it costs nothing",
        pays && broke_icy,
        format!(
            "The first evening the gritter went out before a frost ({}): with an empty parish account the run {}, and the streets iced that night; in Creative it went out paid by {}; with public works off it went out free ({})",
            when(first),
            rb.as_ref().map_or("was not looked at".into(), |r| r.by.clone()),
            rc.as_ref().map_or("nobody".into(), |r| r.by.clone()),
            ro.as_ref().map_or("not looked at".into(), |r| r.by.clone())
        ),
    ));
    // An icy morning with the streets gritted, for the screenshot.
    if let Some(s) = gsteps
        .iter()
        .find(|s| s.surface == Surface::Ice && s.salted && time_of_day(s.t) >= 6 * HOUR)
    {
        let (mut w, _) = village(WorksMode::Management, START_GRANT_P, true);
        w.run_until(s.t);
        rep.ice_save = w.save_string();
    }

    // ---- 4. The snow day.
    let sday = winter_start(d0 + 28) + 1;
    let (wplain, _) = village(WorksMode::Management, START_GRANT_P, false);
    let (wgrit, _) = village(WorksMode::Management, START_GRANT_P, true);
    let a = snow_day(wplain, sday);
    let b = snow_day(wgrit, sday);
    rep.snow_save = a.save.clone();
    checks.push(check(
        "Deep snow closes the roads: commuters stay home or wait in the towns, people on foot still go",
        a.closed_at.is_some()
            && a.closed_edges > 0
            && (!a.could_not_drive.is_empty() || a.waiting_in_towns > 0)
            && a.walks_slowed > 0
            && a.violations.is_empty(),
        format!(
            "Snow held from {} for {SNOW_HOURS} hours (8 mm an hour): the roads snowy from {}, closed to traffic at {} with {} lying ({} pieces of road closed; deepest {}). {} could not drive ({}), {} waited in the towns for the road home; {} walks slowed; checks broken: {}",
            when(at(sday, 7, 0)),
            a.snowy_at.map_or("never".into(), when),
            a.closed_at.map_or("never".into(), when),
            snow_depth(DEEP_UM),
            a.closed_edges,
            snow_depth(a.deepest_um),
            a.could_not_drive.len(),
            a.could_not_drive.first().cloned().unwrap_or_default(),
            a.waiting_in_towns,
            a.walks_slowed,
            a.violations.len()
        ),
    ));
    checks.push(check(
        "A gritted, ploughed street stays open through the snow",
        b.open_streets
            && b.runs > 0
            && b.could_not_drive.len() < a.could_not_drive.len().max(1)
            && b.violations.is_empty(),
        format!(
            "The same day with the streets on the gritting route: {} runs salting and ploughing while the snow fell; no street closed (only the untreated lanes: {} pieces), {} could not drive against {}{}; the next morning {} drives went, {} slower than usual on slush and wet",
            b.runs,
            b.closed_edges,
            b.could_not_drive.len(),
            a.could_not_drive.len(),
            b.could_not_drive.first().map(|x| format!(" ({x})")).unwrap_or_default(),
            b.drives_next_morning,
            mins(b.drive_extra)
        ),
    ));

    // ---- 5. Braking.
    for s in [Surface::Dry, Surface::Wet, Surface::Snow, Surface::Ice] {
        rep.brakes.push(braking(s));
    }
    let by = |s: Surface| rep.brakes.iter().find(|b| b.surface == s).unwrap();
    let ok = by(Surface::Dry).stopped_short
        && by(Surface::Ice).contact_mm_s.is_some()
        && by(Surface::Snow).stopped_short
        && by(Surface::Wet).contact_mm_s.is_some()
        && rep.brakes.iter().all(|b| {
            // Room enough (with a second's travel to spare for the moment
            // they are seen): stops; not enough: touches.
            if b.stop_mm + b.speed_mm_s <= STEP_OUT_AHEAD_MM {
                b.stopped_short
            } else if b.stop_mm > STEP_OUT_AHEAD_MM {
                b.contact_mm_s.is_some()
            } else {
                true
            }
        });
    checks.push(check(
        "Less grip, longer stops: on ice (and on a wet road at full speed) a driver cannot stop where they could on a dry one",
        ok,
        format!(
            "Someone steps out {} m ahead of the car on the T-31 street: {}",
            STEP_OUT_AHEAD_MM / 1000,
            rep.brakes
                .iter()
                .map(|b| format!(
                    "{} road at {} needs {:.1} m to stop and {}",
                    b.surface.label(),
                    mph(b.speed_mm_s),
                    b.stop_mm as f64 / 1000.0,
                    match b.contact_mm_s {
                        Some(v) => format!("touches them at {}", mph(v)),
                        None if b.stopped_short => "stops short".into(),
                        None => "misses them".into(),
                    }
                ))
                .collect::<Vec<_>>()
                .join("; ")
        ),
    ));

    // ---- 6. Saved and loaded in the deep snow.
    let saved = {
        let (w, _) = village(WorksMode::Management, START_GRANT_P, false);
        let mut a = w.clone();
        a.run_until(at(sday, 7, 0));
        a.submit(Command::HoldWeather {
            sky: Some(Sky::Snow),
        })
        .unwrap();
        a.run_until(at(sday + 1, 3, 0));
        let mut b = World::load_string(&a.save_string()).expect("load");
        let same_now = a.winter == b.winter && a.graph.under_water == b.graph.under_water;
        let stop = at(sday + 1, 12, 0);
        a.run_until(stop);
        b.run_until(stop);
        let ours = a
            .journal
            .iter()
            .filter(|j| {
                j.accepted
                    && matches!(
                        j.command,
                        Command::SetWinterRoads { .. } | Command::HoldWeather { .. }
                    )
            })
            .count();
        (
            same_now
                && a.state_hash() == b.state_hash()
                && !a.winter.closed.is_empty() == !b.winter.closed.is_empty(),
            a.winter.paces.len(),
            ours,
            a.state_hash(),
        )
    };
    rep.hash = saved.3;
    checks.push(check(
        "Saved and loaded in the snow, the village goes on the same",
        saved.0 && saved.2 >= 2,
        format!(
            "Saved at {} with the roads closed and trips under way slowed; loaded, both run to noon with the same state hash ({:016x}); winter roads and the held snow went through the journal",
            when(at(sday + 1, 3, 0)),
            saved.3
        ),
    ));

    // ---- 7. Off by default.
    let off = {
        let p = brookside::village_with(false);
        let mut w = p.w;
        w.run_until(at(p.day, 0, 0));
        w.submit(Command::SetWeather { on: true }).unwrap();
        w.run_until(at(sday, 7, 0));
        w.submit(Command::HoldWeather {
            sky: Some(Sky::Snow),
        })
        .unwrap();
        w.run_until(at(sday + 1, 9, 0));
        let chunk = w.save_string().contains("\nwinter");
        (
            w.winter == Winter::default(),
            chunk,
            w.graph.under_water.is_empty(),
            w.weather.snow_um,
        )
    };
    checks.push(check(
        "Off by default: older villages are untouched",
        off.0 && !off.1 && off.2,
        format!(
            "A village with weather but winter roads never turned on, under the same held snow ({} lying): no winter record and nothing saved for it, no road closed, nobody slowed",
            snow_depth(off.3)
        ),
    ));

    // Every run kept the rules.
    let broken: Vec<String> = plain
        .check_invariants()
        .into_iter()
        .chain(grit.check_invariants())
        .collect();
    checks.push(check(
        "Nothing is lost or made up over the winters",
        broken.is_empty() && plain.winter.paces.iter().all(|p| p.permille < 1000),
        format!(
            "Both villages after {YEARS} winters: checks broken {}{}",
            broken.len(),
            broken
                .first()
                .map(|b| format!(" (first: {b})"))
                .unwrap_or_default()
        ),
    ));
    let _ = TICKS_PER_DAY;
    rep.checks = checks;
    rep
}

fn mph(mm_s: i64) -> String {
    let v = mm_s * 10 * 3600 / 1_609_344;
    format!("{}.{} mph", v / 10, v % 10)
}

pub fn markdown(rep: &WinterReport, build: &str, wall: &str) -> String {
    let mut md = String::new();
    md.push_str(&format!(
        "# Section 30: ice and snow on the roads ({WINTER_NAME} v{WINTER_VERSION})\n\n"
    ));
    md.push_str(&format!("Build: {build}. Wall time: {wall}.\n\n"));
    md.push_str("SYS-13 part 5, T-09 part 7: \"weather-dependent trips ... snow effects\". The roads and pavements ice over and fill with snow with the weather; people walk and drive more slowly on them and brake with less grip; deep snow closes the roads; a parish gritting route keeps its roads off the ice, at a price. Run it: `cargo run --release -p ec_headless -- winter`.\n\n");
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
    md.push_str("\n## Frosty evenings with the streets gritted\n\n| Evening | Forecast road low | Night's road low | Gritter | Paid | Lanes icy (half hours) | Streets icy |\n|---|---|---|---|---|---|---|\n");
    for n in rep.nights.iter().filter(|n| n.ran || n.low_dc <= 0) {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} |\n",
            when(n.evening),
            t1(n.forecast_dc),
            t1(n.low_dc),
            if n.ran { "went out" } else { "stayed in" },
            money(n.paid_p),
            n.icy_lanes,
            n.icy_streets
        ));
    }
    md.push_str("\n## Braking on each surface (someone steps out 40 m ahead)\n\n| Surface | Speed | Reaction and braking distance | Outcome |\n|---|---|---|---|\n");
    for b in &rep.brakes {
        md.push_str(&format!(
            "| {} | {} | {:.1} m | {} |\n",
            b.surface.label(),
            mph(b.speed_mm_s),
            b.stop_mm as f64 / 1000.0,
            match b.contact_mm_s {
                Some(v) => format!("touches them at {}", mph(v)),
                None if b.stopped_short => "stops short".into(),
                None => "misses them".into(),
            }
        ));
    }
    md.push_str(&format!(
        "\n## The winters\n\n| | No gritting | Streets gritted |\n|---|---|---|\n| Half hours icy (lanes and pavements) | {} | {} |\n| Half hours snowy | {} | {} |\n| Walks slowed (time added) | {} ({}) | {} ({}) |\n| Drives slowed (time added) | {} ({}) | {} ({}) |\n",
        rep.plain.icy_halves,
        rep.gritted.icy_halves,
        rep.plain.snowy_halves,
        rep.gritted.snowy_halves,
        rep.plain.walks_slowed,
        mins(rep.plain.walk_extra),
        rep.gritted.walks_slowed,
        mins(rep.gritted.walk_extra),
        rep.plain.drives_slowed,
        mins(rep.plain.drive_extra),
        rep.gritted.drives_slowed,
        mins(rep.gritted.drive_extra)
    ));
    md.push_str(&format!(
        "\nRoute: {} m, {} a run. State hash (snow day, saved and loaded): {:016x}\n",
        rep.route_m,
        money(rep.run_price_p),
        rep.hash
    ));
    md
}
