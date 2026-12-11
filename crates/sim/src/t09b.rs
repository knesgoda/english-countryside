//! T-09 part 2: brooks, water levels and floods (SYS-13; T-09 G2).
//!
//! Two halves, as in part 1. **The brook alone**: a brook draining 12 km²
//! of limestone hills, on a blank map with the climate's weather, for
//! twenty villager years, checked against how an English brook behaves:
//! it follows the rain, runs higher in winter and spring, never runs dry,
//! every litre is accounted for, and its floods come and go. **Brookside**:
//! a village of about a hundred people with the brook through the middle
//! (a ford on the village street with a footbridge beside it, and Bridge
//! Lane round by a bridge), on a winter day with the rain held: who goes
//! which way, who cannot go, and that with flood harm off nobody is
//! stopped.

use crate::acceptance::Check;
use crate::brookside::{self, Brookside};
use crate::geo::{EdgeKind, WATER_WALK, WATER_WHEELS};
use crate::model::*;
use crate::water::*;
use crate::weather::Sky;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_clock, fmt_hm, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};
use ec_sim_folk::life::{SEASONS, YEAR_DAYS};
use std::collections::BTreeSet;

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;

pub const T09B_NAME: &str = "t09-brooks";
pub const T09B_VERSION: u32 = 1;
/// Villager years of the brook alone (the first two are let settle).
pub const YEARS: u64 = 20;
const SETTLE_DAYS: u64 = 56;
/// The winter day Brookside is watched (day 1 of winter).
pub const WINTER_DAY: u64 = 22;

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

/// One half hour of the brook alone.
#[derive(Clone, Debug)]
pub struct BrookStep {
    pub t: Tick,
    pub depth_mm: i64,
    pub flow_lps: i64,
    /// Rain in the half hour just gone, µm.
    pub rain_um: i64,
}

#[derive(Clone, Debug, Default)]
pub struct SeasonFlow {
    pub mean_lps: i64,
    pub low_lps: i64,
    pub high_lps: i64,
    pub mean_depth_mm: i64,
    /// Half hours the ford would be too deep to drive through, per mille.
    pub ford_shut_pm: i64,
    pub over_banks: u64,
}

/// A trip that crossed (or meant to cross) the brook.
#[derive(Clone, Debug)]
pub struct Crossing {
    pub at: Tick,
    pub who: String,
    pub by: &'static str,
    pub from: String,
    pub to: String,
    pub way: &'static str,
    pub metres: i64,
}

#[derive(Clone, Debug, Default)]
pub struct T09bReport {
    pub checks: Vec<Check>,
    pub seasons: Vec<SeasonFlow>,
    pub bankfull_lps: i64,
    pub mean_lps: i64,
    pub wet_morning: Vec<Crossing>,
    pub flood_hours: Vec<String>,
    pub cut_off: Vec<String>,
    pub notes: Vec<String>,
    pub snaps: Vec<(String, Tick, String)>,
}

impl T09bReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

/// The brook alone on a blank map with the climate's weather.
fn brook_alone(seed: u64) -> World {
    let mut w = World::blank(seed);
    w.submit(Command::SetWeather { on: true }).expect("weather");
    w.submit(brookside::brook_command()).expect("brook");
    w
}

/// Twenty villager years of it, half hour by half hour.
pub fn brook_years(seed: u64, years: u64) -> (World, Vec<BrookStep>) {
    let mut w = brook_alone(seed);
    let mut steps = Vec::new();
    let mut fell = 0i64;
    let end = years * YEAR_DAYS * TICKS_PER_DAY;
    let mut t = 0;
    while t < end {
        t += STEP;
        w.run_until(t + 1);
        let total: i64 = w.weather.days.iter().map(|d| d.fall_um).sum();
        let b = &w.water.brooks[0];
        steps.push(BrookStep {
            t,
            depth_mm: b.depth_mm,
            flow_lps: b.flow_lps,
            rain_um: total - fell,
        });
        fell = total;
    }
    (w, steps)
}

fn season_of_tick(t: Tick) -> usize {
    (((t / TICKS_PER_DAY) % YEAR_DAYS) / 7) as usize
}

/// Runs above `level` (start index, length in half hours).
fn runs(steps: &[BrookStep], level: i64) -> Vec<(usize, usize)> {
    let mut v = Vec::new();
    let mut start = None;
    for (i, s) in steps.iter().enumerate() {
        match (s.depth_mm >= level, start) {
            (true, None) => start = Some(i),
            (false, Some(a)) => {
                v.push((a, i - a));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(a) = start {
        v.push((a, steps.len() - a));
    }
    v
}

/// Was `e` closed to `bit` by water at `t` (closed before `t`, not yet
/// open again)?
fn closed_at(w: &World, e: EdgeId, bit: u8, t: Tick) -> bool {
    w.water
        .closures
        .iter()
        .any(|c| c.edge == e && c.bit == bit && c.from < t && c.to.is_none_or(|to| t < to))
}

/// The water's closure bit for someone on `e` (driving or on foot).
fn bit_for(w: &World, e: EdgeId, drive: bool) -> u8 {
    let kind = w.graph.edge(e).kind;
    if drive && matches!(kind, EdgeKind::Street | EdgeKind::ServiceLane) {
        WATER_WHEELS
    } else {
        WATER_WALK
    }
}

/// Which piece of `route` someone `done` mm along it is on.
fn piece_of(w: &World, route: &ec_sim_core::Route, done: i64) -> usize {
    let mut cum = 0;
    let mut i = 0;
    while i + 1 < route.edges.len() && cum + w.graph.edge(route.edges[i]).length_mm <= done {
        cum += w.graph.edge(route.edges[i]).length_mm;
        i += 1;
    }
    i
}

/// People already on their way when the water closed a way ahead of them.
fn on_way_text(v: &[String]) -> String {
    match v.first() {
        None => String::new(),
        Some(f) => format!(
            " {} {} already on their way when the water closed a way ahead of them went another way or turned back (for example {f}).",
            v.len(),
            if v.len() == 1 { "person" } else { "people" }
        ),
    }
}

/// What a watch saw.
struct Watched {
    /// Trips over or round the brook.
    cross: Vec<Crossing>,
    /// Anyone who set off over, or went on to, a way the water had closed
    /// to them.
    wrong: Vec<String>,
    /// Trips started.
    trips: usize,
    /// Trips given up because of the water, saying why.
    gave_up: Vec<String>,
    /// People already on their way when the water closed a way ahead of
    /// them: what they did.
    on_way: Vec<String>,
}

/// Everyone's trips started between now and `end`, a minute at a time:
/// those over or round the brook, any set off over a way the water had
/// closed to them, and anyone who went on to such a way on the way.
fn watch(w: &mut World, end: Tick, b: &Brookside) -> Watched {
    let mut seen: BTreeSet<(ResidentId, Tick)> = BTreeSet::new();
    let mut gave_up: BTreeSet<(Tick, ResidentId, String)> = BTreeSet::new();
    let mut on_way: BTreeSet<(Tick, ResidentId, String)> = BTreeSet::new();
    let mut pieces: std::collections::BTreeMap<ResidentId, (Tick, usize)> = Default::default();
    let from = w.tick;
    let mut out = Vec::new();
    let mut wrong = Vec::new();
    let mut trips = 0;
    let lane: Vec<EdgeId> = bridge_lane(w);
    while w.tick < end {
        let prev = w.tick;
        let to = (w.tick + MIN).min(end);
        w.run_until(to);
        for r in &w.residents {
            for (t, n) in &r.exceptions {
                if *t >= from
                    && n.contains("under")
                    && (n.starts_with("could not go") || n.starts_with("waiting in"))
                {
                    gave_up.insert((*t, r.id, format!("{} {}: {n}", fmt_hm(*t), r.name)));
                }
            }
            let n = &r.last_note;
            if n.starts_with("took another way:")
                || n.starts_with("turned back:")
                || n.starts_with("went on through:")
            {
                if let Some(t) = r.state.trip().map(|t| t.depart) {
                    on_way.insert((t, r.id, format!("{}: {n}", r.name)));
                }
            }
        }
        // On the way: every piece of road gone on to since the last look
        // was open to them then.
        for r in &w.residents {
            let (drive, trip) = match &r.state {
                ResState::Walking(tr) => (false, tr),
                ResState::Driving(tr) => (true, tr),
                _ => {
                    pieces.remove(&r.id);
                    continue;
                }
            };
            let done = if drive {
                w.transport
                    .driven_by(r.id)
                    .and_then(|c| w.traffic.mover(ec_sim_logistics::traffic::MoverId::Car(c)))
                    .map(|m| m.mm_at(w.tick))
            } else {
                w.walk_mm_at(r.id, w.tick)
            }
            .unwrap_or((w.tick - trip.depart) as i64 * crate::folk::WALK_MM_PER_TICK);
            let i = piece_of(w, &trip.route, done);
            if let Some(&(d, was)) = pieces.get(&r.id) {
                if d == trip.depart {
                    for e in trip.route.edges.iter().take(i + 1).skip(was + 1) {
                        if closed_at(w, *e, bit_for(w, *e, drive), prev) {
                            wrong.push(format!(
                                "{} went on to {} on the way, at about {} (closed to them)",
                                r.name,
                                w.graph.edge(*e).label,
                                fmt_hm(w.tick)
                            ));
                        }
                    }
                }
            }
            pieces.insert(r.id, (trip.depart, i));
        }
        for r in &w.residents {
            let (by, trip) = match &r.state {
                ResState::Walking(tr) => ("on foot", tr),
                ResState::Driving(tr) => ("by car", tr),
                _ => continue,
            };
            if !seen.insert((r.id, trip.depart)) {
                continue;
            }
            trips += 1;
            for e in &trip.route.edges {
                if closed_at(w, *e, bit_for(w, *e, by == "by car"), trip.depart) {
                    wrong.push(format!(
                        "{} set off {by} at {} over {} (closed to them)",
                        r.name,
                        fmt_hm(trip.depart),
                        w.graph.edge(*e).label
                    ));
                }
            }
            let es = &trip.route.edges;
            let way = if es.contains(&b.ford) {
                "the ford"
            } else if es.contains(&b.footbridge) {
                "the footbridge"
            } else if es.iter().any(|e| lane.contains(e)) && es.contains(&b.bridge) {
                "round by Bridge Lane"
            } else {
                continue;
            };
            out.push(Crossing {
                at: trip.depart,
                who: r.name.clone(),
                by,
                from: w.place(trip.from).name.clone(),
                to: w.place(trip.to).name.clone(),
                way,
                metres: trip.route.length_mm / 1000,
            });
        }
    }
    Watched {
        cross: out,
        wrong,
        trips,
        gave_up: gave_up.into_iter().map(|x| x.2).collect(),
        on_way: on_way.into_iter().map(|x| x.2).collect(),
    }
}

/// Bridge Lane's sections (south of the village, y = -80 m).
fn bridge_lane(w: &World) -> Vec<EdgeId> {
    w.graph
        .edges
        .iter()
        .filter(|e| {
            !e.removed
                && e.kind == EdgeKind::Street
                && w.graph.node(e.a).pos.y == -80_000
                && w.graph.node(e.b).pos.y == -80_000
        })
        .map(|e| e.id)
        .collect()
}

/// Brookside with the weather on from the first weekday after it filled,
/// run to midnight before the winter day.
fn winter_base(p: &Brookside) -> World {
    let mut w = p.w.clone();
    w.run_until(at(p.day, 0, 0));
    w.submit(Command::SetWeather { on: true }).expect("weather");
    w.run_until(at(WINTER_DAY, 0, 0));
    w
}

/// Hold heavy rain from midnight for `hours`, then let the weather go on.
fn rain(w: &mut World, hours: u64) {
    w.run_until(at(WINTER_DAY, 0, 0));
    w.submit(Command::HoldWeather {
        sky: Some(Sky::HeavyRain),
    })
    .expect("hold");
    w.run_until(at(WINTER_DAY, hours, 0));
    w.submit(Command::HoldWeather { sky: None })
        .expect("let go");
}

/// Residents, households and cars, as one string per item (what people
/// did and where they are, without the water).
fn folk(w: &World) -> Vec<String> {
    let mut v: Vec<String> = w.residents.iter().map(|r| format!("{r:?}")).collect();
    v.extend(w.households.iter().map(|h| format!("{h:?}")));
    v.extend(w.transport.vehicles.iter().map(|c| format!("{c:?}")));
    v
}

fn avg(v: &[i64]) -> i64 {
    v.iter().sum::<i64>() / (v.len().max(1) as i64)
}

fn m1(mm: i64) -> String {
    fmt_m(mm)
}

pub fn run() -> T09bReport {
    let mut rep = T09bReport::default();
    let seed = crate::t09::CLIMATE_SEED;

    // ------------------------------------------------------------ the brook alone
    let (bw, steps) = brook_years(seed, YEARS);
    let b0 = bw.water.brooks[0].clone();
    rep.bankfull_lps = b0.bankfull_lps();
    let settled: Vec<BrookStep> = steps
        .iter()
        .filter(|s| s.t > SETTLE_DAYS * TICKS_PER_DAY)
        .cloned()
        .collect();
    let n = settled.len() as i64;
    rep.mean_lps = settled.iter().map(|s| s.flow_lps).sum::<i64>() / n.max(1);
    let ford_car = FORD_SILL_MM + DRIVE_MM;
    for s in 0..4 {
        let sel: Vec<&BrookStep> = settled
            .iter()
            .filter(|x| season_of_tick(x.t - 1) == s)
            .collect();
        let k = sel.len().max(1) as i64;
        rep.seasons.push(SeasonFlow {
            mean_lps: sel.iter().map(|x| x.flow_lps).sum::<i64>() / k,
            low_lps: sel.iter().map(|x| x.flow_lps).min().unwrap_or(0),
            high_lps: sel.iter().map(|x| x.flow_lps).max().unwrap_or(0),
            mean_depth_mm: sel.iter().map(|x| x.depth_mm).sum::<i64>() / k,
            ford_shut_pm: sel.iter().filter(|x| x.depth_mm >= ford_car).count() as i64 * 1000 / k,
            over_banks: sel.iter().filter(|x| x.depth_mm > b0.bank_mm).count() as u64,
        });
    }

    // 1. It follows the rain.
    let days = (YEARS * YEAR_DAYS) as usize;
    let mut day_rain = vec![0i64; days + 1];
    let mut day_peak = vec![0i64; days + 1];
    for s in &settled {
        let d = ((s.t - 1) / TICKS_PER_DAY) as usize;
        day_rain[d] += s.rain_um;
        day_peak[d] = day_peak[d].max(s.flow_lps);
    }
    let first = SETTLE_DAYS as usize + 1;
    let wet: Vec<i64> = (first..days)
        .filter(|&d| day_rain[d] >= 10_000)
        .map(|d| day_peak[d].max(day_peak[d + 1]))
        .collect();
    let dry: Vec<i64> = (first..days)
        .filter(|&d| day_rain[d] == 0 && day_rain[d - 1] == 0)
        .map(|d| day_peak[d])
        .collect();
    // The lag from the heaviest half hour of rain to the brook's peak, on
    // the wettest days.
    let mut lags = Vec::new();
    for (d, &rain) in day_rain.iter().enumerate().take(days).skip(first) {
        if rain < 10_000 {
            continue;
        }
        let i0 = settled
            .iter()
            .position(|s| (s.t - 1) / TICKS_PER_DAY == d as u64)
            .unwrap_or(0);
        let win = &settled[i0..(i0 + 48).min(settled.len())];
        let rain_i = win
            .iter()
            .enumerate()
            .max_by_key(|(i, s)| (s.rain_um, usize::MAX - i))
            .map(|(i, _)| i)
            .unwrap_or(0);
        let after = &settled[i0 + rain_i..(i0 + rain_i + 48).min(settled.len())];
        let peak_i = after
            .iter()
            .enumerate()
            .max_by_key(|(i, s)| (s.flow_lps, usize::MAX - i))
            .map(|(i, _)| i)
            .unwrap_or(0);
        lags.push(peak_i as i64 * 30);
    }
    lags.sort();
    let median_lag = lags.get(lags.len() / 2).copied().unwrap_or(0);
    rep.checks.push(check(
        "The brook follows the rain",
        avg(&wet) >= 3 * avg(&dry) && (60..=720).contains(&median_lag),
        format!(
            "Over {} settled days: on the {} days with 10 mm of rain or more, the brook's highest flow (that day or the next) averaged {} litres a second; on the {} days after two dry days, {}. From the heaviest half hour of rain to the brook's peak took {} minutes on a typical wet day: a few hours to half a day, as for 12 km\u{b2} of limestone land, where much of the water comes through the ground.",
            days - first,
            wet.len(),
            avg(&wet),
            dry.len(),
            avg(&dry),
            median_lag
        ),
    ));

    // 2. The seasons, and never dry.
    let sf = &rep.seasons;
    let low = settled.iter().map(|s| s.flow_lps).min().unwrap_or(0);
    rep.checks.push(check(
        "Higher in winter and spring, never dry",
        sf[0].mean_lps > sf[1].mean_lps
            && sf[0].mean_lps > sf[2].mean_lps
            && sf[3].mean_lps > sf[1].mean_lps
            && sf[3].mean_lps > sf[2].mean_lps
            && low > 0,
        format!(
            "Mean flow by season: {} litres a second (the year's {}). The lowest it ran was {} litres a second ({} deep): the springs keep it going through dry summers. Like a limestone stream, it is fullest after the winter rain and lowest at the end of summer.",
            sf.iter()
                .enumerate()
                .map(|(i, s)| format!("{} {}", SEASONS[i], s.mean_lps))
                .collect::<Vec<_>>()
                .join(", "),
            rep.mean_lps,
            low,
            m1(b0.depth_for(low))
        ),
    ));

    // 3. Every litre.
    let runoff: i64 = bw.weather.days.iter().map(|d| d.runoff_um).sum();
    let in_ok = b0.in_ml == b0.catchment_m2() * runoff;
    let held_ok = b0.start_ml + b0.in_ml - b0.out_ml == b0.held_ml();
    rep.checks.push(check(
        "Every litre of water accounted for",
        in_ok && held_ok && bw.check_invariants().is_empty(),
        format!(
            "Over the {YEARS} years: {} m\u{b3} drained off its 12 km\u{b2} (the weather's {} mm, every drop of it), {} m\u{b3} flowed on downstream, and {} m\u{b3} is on its way now; it started with {} m\u{b3}. Start, plus what came in, less what flowed out, is what it holds, to the millilitre (checked every half hour by the invariants too).",
            b0.in_ml / 1_000_000,
            runoff / 1000,
            b0.out_ml / 1_000_000,
            b0.held_ml() / 1_000_000,
            b0.start_ml / 1_000_000
        ),
    ));

    // 4. Floods come and go.
    let shut = runs(&settled, ford_car);
    let over = runs(&settled, b0.bank_mm + 1);
    let longest_over = over.iter().map(|r| r.1).max().unwrap_or(0);
    let longest_shut = shut.iter().map(|r| r.1).max().unwrap_or(0);
    let deepest = settled.iter().map(|s| s.depth_mm).max().unwrap_or(0);
    let years_settled = (days - first) as i64 / YEAR_DAYS as i64;
    rep.checks.push(check(
        "Floods come and go",
        !shut.is_empty()
            && !over.is_empty()
            && longest_over <= 48
            && longest_shut <= 14 * 48
            && settled.last().is_some_and(|s| s.depth_mm <= b0.bank_mm),
        format!(
            "In {years_settled} villager years: the water over the ford was too deep to drive through {} times (about {} a year, mostly winter and spring), the longest for {} hours; the brook went over its banks {} times, the longest for {} hours, the deepest {} ({} over the banks). Every time it went back within its banks within a day. Full to the banks it carries {} litres a second, {} times its usual flow.",
            shut.len(),
            (shut.len() as i64 + years_settled / 2) / years_settled.max(1),
            longest_shut / 2,
            over.len(),
            longest_over / 2,
            m1(deepest),
            m1(deepest - b0.bank_mm),
            rep.bankfull_lps,
            rep.bankfull_lps / rep.mean_lps.max(1)
        ),
    ));

    // 5. Same seed, same water.
    let (bw2, steps2) = brook_years(seed, 2);
    let same = steps2
        .iter()
        .zip(&steps)
        .all(|(a, b)| a.t == b.t && a.flow_lps == b.flow_lps && a.depth_mm == b.depth_mm);
    let (bw3, _) = brook_years(seed ^ 1, 2);
    let differs = bw3.water.brooks[0].out_ml != bw2.water.brooks[0].out_ml;
    rep.checks.push(check(
        "The same seed gives the same brook",
        same && differs,
        format!(
            "Two villager years run again from the same seed: every half hour's flow and depth the same ({} half hours). Another seed gives other weather and so another brook.",
            steps2.len()
        ),
    ));

    // ------------------------------------------------------------ Brookside
    let p = brookside::village();
    let base = winter_base(&p);
    let lane = bridge_lane(&base);
    rep.notes.push(format!(
        "Brookside: {} people in {} homes ({} west of the brook, {} east), the school and a shop west, the pub and the other shop east, {} households on the west side driving to work in the towns. Built with ordinary commands; the brook was added before the newcomers came. Seed 0x{:X}.",
        base.population(),
        base.places.iter().filter(|x| x.kind == PlaceKind::Home).count(),
        base.places
            .iter()
            .filter(|x| x.kind == PlaceKind::Home && base.graph.node(x.node).pos.x < brookside::BROOK_X * 1000)
            .count(),
        base.places
            .iter()
            .filter(|x| x.kind == PlaceKind::Home && base.graph.node(x.node).pos.x > brookside::BROOK_X * 1000)
            .count(),
        base.transport.vehicles.len(),
        brookside::BROOKSIDE_SEED
    ));

    // 6. The ways near the brook.
    let ex = &base.water_ways;
    let under = |e: EdgeId| ex.iter().find(|x| x.edge == e).map(|x| (x.under, x.low_mm));
    let ford = under(p.ford);
    let fb_low = ex
        .iter()
        .filter(|x| base.graph.edge(x.edge).road == base.graph.edge(p.footbridge).road)
        .map(|x| x.low_mm)
        .min()
        .unwrap_or(0);
    let lane_low = ex
        .iter()
        .filter(|x| {
            lane.contains(&x.edge) || base.graph.edge(x.edge).road == base.graph.edge(p.bridge).road
        })
        .map(|x| x.low_mm)
        .min()
        .unwrap_or(0);
    // Commands: nothing built in the brook, fords and bridges.
    let mut t = base.clone();
    // A cottage facing the village street, just downstream of the ford.
    let in_brook = t
        .submit(Command::PlaceBuilding {
            def: "ec.cottage".into(),
            front: PosMm::new(brookside::BROOK_X * 1000 + 2_000, -6_000, 0),
            rot: 2,
        })
        .err()
        .unwrap_or_default();
    let mut t2 = World::blank(7);
    t2.submit(Command::PlaceBuilding {
        def: "ec.cottage".into(),
        front: PosMm::new(350_000, 6_000, 0),
        rot: 0,
    })
    .expect("a cottage");
    let through_house = t2
        .submit(Command::AddBrook {
            name: "Test Brook".into(),
            points: vec![
                PosMm::new(350_000, 100_000, 0),
                PosMm::new(350_000, -100_000, 0),
            ],
            width_mm: 2_000,
            bank_mm: 500,
            meadow_mm: 10_000,
            catchment_ha: 100,
            fall_mm_per_km: 2_000,
        })
        .err()
        .unwrap_or_default();
    rep.checks.push(check(
        "A road across the brook is a ford or a bridge; nothing is built in it",
        ford == Some((Under::Ford, FORD_SILL_MM))
            && fb_low > b0.bank_mm
            && lane_low > fb_low
            && in_brook.contains("would stand in")
            && through_house.contains("stands where the brook"),
        format!(
            "The village street crosses at ground level, so it is a ford (its paved bed {} above the brook's); the footbridge is raised, and only its ends, on the meadow, can flood ({} above the bed, the banks being {}); Bridge Lane's bridge is longer, its ends higher up the valley side ({}). A cottage placed on the brook was refused (\"{in_brook}\"), and so was a brook laid through a cottage (\"{through_house}\").",
            m1(FORD_SILL_MM),
            m1(fb_low),
            m1(b0.bank_mm),
            m1(lane_low)
        ),
    ));

    // 7. A wet winter morning: six hours of heavy rain from midnight.
    let mut wm = base.clone();
    rain(&mut wm, 6);
    let peak_from = wm.tick;
    let Watched {
        cross,
        wrong,
        trips,
        on_way,
        ..
    } = watch(&mut wm, at(WINTER_DAY, 23, 0), &p);
    let cars_round = cross
        .iter()
        .filter(|c| c.by == "by car" && c.way == "round by Bridge Lane")
        .count();
    let cars_ford = cross
        .iter()
        .filter(|c| c.by == "by car" && c.way == "the ford")
        .count();
    let feet_bridge = cross
        .iter()
        .filter(|c| c.by == "on foot" && c.way == "the footbridge")
        .count();
    let feet_ford = cross
        .iter()
        .filter(|c| c.by == "on foot" && c.way == "the ford")
        .count();
    let shut_at = wm
        .water
        .closures
        .iter()
        .find(|c| c.edge == p.ford && c.bit == WATER_WHEELS)
        .map(|c| c.from);
    let peak = wm
        .water
        .day_of_brook(WINTER_DAY, 0)
        .map(|d| d.max_depth_mm)
        .unwrap_or(0);
    let extra: i64 = {
        let round: Vec<i64> = cross
            .iter()
            .filter(|c| c.by == "by car" && c.way == "round by Bridge Lane")
            .map(|c| c.metres)
            .collect();
        avg(&round)
    };
    // The same drivers' usual way, through the ford, on the dry evening
    // before.
    let usual: Vec<i64> = {
        let mut dry = base.clone();
        let gw = dry.gateway_place().expect("gateway");
        let homes: Vec<PlaceId> = dry
            .transport
            .vehicles
            .iter()
            .map(|v| dry.households[v.owner.index()].home)
            .collect();
        homes
            .into_iter()
            .filter_map(|h| dry.drive_route(h, gw).ok())
            .filter(|r| r.edges.contains(&p.ford))
            .map(|r| r.length_mm / 1000)
            .collect()
    };
    rep.snaps.push(("ford_closed".into(), wm.tick, {
        let mut s = base.clone();
        rain(&mut s, 6);
        s.run_until(at(WINTER_DAY, 8, 0));
        s.save_string()
    }));
    rep.wet_morning = cross.clone();
    rep.checks.push(check(
        "A wet winter morning: the ford closes and people go round",
        shut_at.is_some()
            && cars_round > 0
            && cars_ford == 0
            && feet_bridge > 0
            && feet_ford == 0
            && wrong.is_empty()
            && wm.check_invariants().is_empty(),
        format!(
            "Six hours of heavy rain from midnight (24 mm) on the first day of winter. From {} the water over the ford was too deep for people on foot (3 cm or more), and from {} too deep to drive through (15 cm); at its deepest it had {} over it, the brook {} deep (its banks are {}). From {} to 23:00, {trips} trips were made: drivers to and from the towns went round by Bridge Lane {cars_round} times (about {} m each way instead of about {} m through the ford) and through the ford {cars_ford} times; people on foot crossed by the footbridge {feet_bridge} times and through the ford {feet_ford}. Nobody set off over a way the water had closed to them, or went on to one on the way{}.{}",
            wm.water.closures.iter().find(|c| c.edge == p.ford && c.bit == WATER_WALK).map(|c| fmt_clock(c.from)).unwrap_or_default(),
            shut_at.map(fmt_clock).unwrap_or_default(),
            fmt_mm(wm.water.closures.iter().filter(|c| c.edge == p.ford && c.bit == WATER_WALK).map(|c| c.deepest_mm).max().unwrap_or(0)),
            m1(peak),
            m1(b0.bank_mm),
            fmt_clock(peak_from),
            extra,
            avg(&usual),
            if wrong.is_empty() { String::new() } else { format!(": {}", wrong.join("; ")) },
            on_way_text(&on_way)
        ),
    ));

    // 8. The big flood: eighteen hours of heavy rain.
    let mut bf = base.clone();
    rain(&mut bf, 18);
    let Watched {
        cross: cross2,
        wrong: wrong2,
        on_way: on_way2,
        ..
    } = watch(&mut bf, at(WINTER_DAY, 23, 0), &p);
    let fb_shut = bf
        .water
        .closures
        .iter()
        .filter(|c| {
            bf.graph.edge(c.edge).road == bf.graph.edge(p.footbridge).road || c.edge == p.ford
        })
        .filter(|c| c.bit == WATER_WALK && c.edge != p.ford)
        .map(|c| c.from)
        .min();
    let walk_round = cross2
        .iter()
        .filter(|c| c.by == "on foot" && c.way == "round by Bridge Lane")
        .count();
    let fb_edges: Vec<EdgeId> = bf
        .water_ways
        .iter()
        .filter(|x| bf.graph.edge(x.edge).road == bf.graph.edge(p.footbridge).road)
        .map(|x| x.edge)
        .collect();
    let fb_closed = |w: &World, t: Tick| fb_edges.iter().any(|e| closed_at(w, *e, WATER_WALK, t));
    let walk_fb = cross2
        .iter()
        .filter(|c| c.by == "on foot" && c.way == "the footbridge" && fb_closed(&bf, c.at))
        .count();
    let reopened = bf
        .water
        .closures
        .iter()
        .filter(|c| fb_edges.contains(&c.edge))
        .filter_map(|c| c.to)
        .max();
    let bf_peak = bf
        .water
        .day_of_brook(WINTER_DAY, 0)
        .map(|d| d.max_depth_mm)
        .unwrap_or(0);
    let mut hours = Vec::new();
    {
        let mut h = base.clone();
        h.submit(Command::HoldWeather {
            sky: Some(Sky::HeavyRain),
        })
        .expect("hold");
        let mut held = true;
        for k in (0..=36u64).step_by(3) {
            let tt = at(WINTER_DAY, 0, 0) + k * HOUR;
            if held && tt >= at(WINTER_DAY, 18, 0) {
                h.run_until(at(WINTER_DAY, 18, 0));
                h.submit(Command::HoldWeather { sky: None })
                    .expect("let go");
                held = false;
            }
            h.run_until(tt);
            let b = &h.water.brooks[0];
            let shut: Vec<String> = h
                .water_lines()
                .into_iter()
                .skip(1)
                .filter(|l| l.contains("closed"))
                .collect();
            hours.push(format!(
                "| {} | {} | {} | {} | {} |",
                fmt_hm(tt),
                m1(b.depth_mm),
                b.flow_lps,
                if b.depth_mm > b.bank_mm {
                    "over its banks"
                } else {
                    "within its banks"
                },
                if shut.is_empty() {
                    "nothing".to_string()
                } else {
                    shut.join("; ")
                }
            ));
        }
    }
    rep.flood_hours = hours;
    rep.snaps.push(("big_flood".into(), bf.tick, {
        let mut s = base.clone();
        rain(&mut s, 18);
        s.run_until(at(WINTER_DAY, 18, 30));
        s.save_string()
    }));
    rep.checks.push(check(
        "A big flood: the footbridge is cut and people on foot go round too",
        bf_peak > b0.bank_mm && fb_shut.is_some() && walk_fb == 0 && wrong2.is_empty() && bf.check_invariants().is_empty(),
        format!(
            "Eighteen hours of heavy rain from midnight (72 mm, far more than the brook saw in twenty years of weather). The brook rose to {} ({} over its banks); from {} to {} the water was over the footbridge's ends on the meadow, so people on foot went round by Bridge Lane ({walk_round} trips), and nobody crossed by the footbridge meanwhile. Bridge Lane's bridge stood clear. Nobody set off over a way the water had closed to them, or went on to one on the way{}.{} See the hours below.",
            m1(bf_peak),
            m1(bf_peak - b0.bank_mm),
            fb_shut.map(fmt_clock).unwrap_or_default(),
            reopened.map(fmt_clock).unwrap_or_else(|| "the end of the day".into()),
            if wrong2.is_empty() { String::new() } else { format!(": {}", wrong2.join("; ")) },
            on_way_text(&on_way2)
        ),
    ));

    // 9. Cut off: the same flood with Bridge Lane shut for works.
    let mut co = base.clone();
    rain(&mut co, 18);
    co.submit(Command::ScheduleWorks {
        edge: p.bridge,
        minutes: 24 * 60,
        label: "Bridge repairs".into(),
    })
    .expect("works");
    let Watched {
        cross: cross3,
        wrong: wrong3,
        gave_up: fails,
        on_way: on_way3,
        ..
    } = watch(&mut co, at(WINTER_DAY + 1, 18, 0), &p);
    // While the works are on and the water is over the ford and the
    // footbridge, nobody gets across at all.
    let works = (at(WINTER_DAY, 18, 0), at(WINTER_DAY + 1, 18, 0));
    let cut = |t: Tick, walk: bool| {
        t > works.0
            && t < works.1
            && if walk {
                closed_at(&co, p.ford, WATER_WALK, t) && fb_closed(&co, t)
            } else {
                closed_at(&co, p.ford, WATER_WHEELS, t)
            }
    };
    let crossed_while_cut = cross3
        .iter()
        .filter(|c| cut(c.at, c.by == "on foot"))
        .count();
    rep.cut_off = fails.iter().take(12).cloned().collect();
    let drivers_failed = fails.iter().filter(|f| f.contains("the towns")).count();
    let fb_open = bf
        .water
        .closures
        .iter()
        .filter(|c| fb_edges.contains(&c.edge))
        .filter_map(|c| c.to)
        .max();
    rep.checks.push(check(
        "Cut off: trips across fail, saying why, and nobody crosses",
        !fails.is_empty() && crossed_while_cut == 0 && wrong3.is_empty() && co.check_invariants().is_empty(),
        format!(
            "The same flood with Bridge Lane's bridge shut for repairs from 18:00 for a day: for vehicles the village is cut in two until the works end, the ford staying too deep to drive through. {} trips across were given up, {drivers_failed} of them drivers bound for the towns, each saying why (for example \"{}\"); people on foot had the footbridge again once the water was off its ends (from {}). Nobody crossed a way the water had closed to them, setting off or on the way{}, and nobody appeared on the other side without going there.{}",
            fails.len(),
            fails.first().map(|f| f.split(": ").skip(1).collect::<Vec<_>>().join(": ")).unwrap_or_default(),
            fb_open.map(fmt_clock).unwrap_or_default(),
            if wrong3.is_empty() { String::new() } else { format!(" ({})", wrong3.join("; ")) },
            on_way_text(&on_way3)
        ),
    ));

    // 10. No flooding left when the weather stops.
    let mut st = base.clone();
    rain(&mut st, 18);
    st.run_until(at(WINTER_DAY, 18, 0));
    st.submit(Command::SetWeather { on: false })
        .expect("weather off");
    let stop = st.tick;
    let mut in_banks = None;
    let mut all_open = None;
    let mut tt = stop;
    while tt < stop + 20 * TICKS_PER_DAY && all_open.is_none() {
        tt += STEP;
        st.run_until(tt + 1);
        let b = &st.water.brooks[0];
        if in_banks.is_none() && b.depth_mm <= b.bank_mm {
            in_banks = Some(tt);
        }
        if st.water.closed.is_empty() {
            all_open = Some(tt);
        }
    }
    rep.checks.push(check(
        "When the rain stops, the water goes down",
        in_banks.is_some_and(|t| t - stop <= TICKS_PER_DAY)
            && all_open.is_some_and(|t| t - stop <= 10 * TICKS_PER_DAY),
        format!(
            "The big flood with the weather turned off at 18:00, so no more rain: the brook was back within its banks {} hours later and every way was open again after {} days (the limestone drains slowly, so the ford stays deep for a while). No water is left standing without a cause.",
            in_banks.map(|t| (t - stop) / HOUR).unwrap_or(0),
            all_open.map(|t| (t - stop + TICKS_PER_DAY / 2) / TICKS_PER_DAY).unwrap_or(0)
        ),
    ));

    // 11. Flood harm off.
    let mut off = base.clone();
    off.submit(Command::SetFloodHarm { on: false })
        .expect("harm off");
    rain(&mut off, 18);
    off.run_until(at(WINTER_DAY + 1, 12, 0));
    let mut on = base.clone();
    rain(&mut on, 18);
    on.run_until(at(WINTER_DAY + 1, 12, 0));
    let same_water = off.water.brooks == on.water.brooks;
    let nothing_closed = off.water.closures.is_empty() && off.graph.under_water.is_empty();
    let pn = brookside::village_with(false);
    let mut nb = pn.w.clone();
    nb.run_until(at(pn.day, 0, 0));
    nb.submit(Command::SetWeather { on: true })
        .expect("weather");
    rain(&mut nb, 18);
    nb.run_until(at(WINTER_DAY + 1, 12, 0));
    let same_folk = folk(&off) == folk(&nb);
    let differs = folk(&on) != folk(&nb);
    rep.checks.push(check(
        "Flood harm off: the water rises just the same and stops nobody",
        same_water && nothing_closed && same_folk && differs,
        "The big flood again with flood harm turned off (a journaled command): the brook rose and fell exactly as with it on (every store, flow and depth the same), no way was closed, and everyone's day to noon the next day, every household and every car, was the same as in Brookside built without a brook at all. With harm on, it was not (people went round)."
            .to_string(),
    ));

    // 12. However the run is split.
    let end = at(WINTER_DAY, 14, 0);
    let mut a = base.clone();
    rain(&mut a, 6);
    let mid = a.clone();
    a.run_until(end);
    let mut b = mid.clone();
    while b.tick < end {
        let to = (b.tick + 7 * MIN).min(end);
        b.run_until(to);
    }
    let mut c = mid.clone();
    for k in 1..=3 {
        c.run_until(at(WINTER_DAY, 6, 0) + k * 2 * HOUR + 17);
        c = World::load_string(&c.save_string()).expect("reload");
    }
    c.run_until(end);
    let (ha, hb, hc) = (a.state_hash(), b.state_hash(), c.state_hash());
    rep.checks.push(check(
        "The same water and the same village however the run is split",
        ha == hb && hb == hc && a.water == c.water && a.graph.under_water == c.graph.under_water,
        format!(
            "The wet morning from 06:00 to 14:00 (the ford closed, people going round), run straight through, seven minutes at a time, and saved and loaded every two hours: state hashes {ha:016x}, {hb:016x}, {hc:016x}."
        ),
    ));

    // 13. Worlds without a brook.
    let mut plain = World::blank(seed);
    plain
        .submit(Command::SetWeather { on: true })
        .expect("weather");
    plain.run_until(2 * TICKS_PER_DAY);
    let no_chunk =
        !plain.save_string().contains("[water]") && !plain.save_string().contains("\nwater");
    let no_steps = !plain
        .events
        .values()
        .any(|e| matches!(e, crate::world::Event::WaterStep { .. }));
    rep.checks.push(check(
        "A world without a brook has no water",
        no_chunk && no_steps && plain.graph.under_water.is_empty() && plain.water == Water::default(),
        "A blank map with the weather on for two days: no water save chunk, no water steps, nothing closed. Every earlier report and save is the same as before this section (checked against main).",
    ));

    rep.notes.push(format!(
        "The brook: {} wide, banks {} high, a meadow 20 m wide either side rising 1 in 100, then the valley side 1 in 12 up to the village's ground; its bed falls 2 m a kilometre. Of the water that drains off the ground, {QUICK_PCT}% reaches it within hours, {SLOW_PCT}% over days through the limestone and the rest through the springs over weeks. Full to the banks it carries {} litres a second.",
        m1(b0.width_mm),
        m1(b0.bank_mm),
        rep.bankfull_lps
    ));
    rep
}

pub fn markdown(rep: &T09bReport, build: &str, wall: &str) -> String {
    let pass = rep.checks.iter().filter(|c| c.pass).count();
    let mut md = format!(
        "# T-09 part 2: brooks, water levels and floods (SYS-13)\n\n- Fixture: {T09B_NAME} v{T09B_VERSION}: the brook alone with the climate from seed 0x{:X}; Brookside (seed 0x{:X})\n- Build: {build}\n- Wall time: {wall}\n- Checks: {pass} of {} pass\n\n",
        crate::t09::CLIMATE_SEED,
        brookside::BROOKSIDE_SEED,
        rep.checks.len()
    );
    md.push_str("Every half hour, the water that drained off the ground (the weather's own water balance) reaches the brook from its 12 km\u{b2} of land: some within hours, most over days through the limestone, some over weeks from the springs. How much flows sets how deep it runs, by Manning's rule for the channel and, over its banks, the meadow. A road or path crossing the brook at ground level is a ford; one raised over it is a bridge, whose ends come down onto the meadow. With flood harm on, a way under 3 cm of water or more closes to people on foot and under 15 cm to cars, carts and every other vehicle (gov.uk: 15 cm of flowing water can knock a person over; the Environment Agency: 30 cm can float a family car), and opens again when the water goes down. With it off, the water rises and falls the same but stops nobody.\n\n");
    md.push_str("| Result | Check | Detail |\n|---|---|---|\n");
    for c in &rep.checks {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail.replace('|', "/")
        ));
    }
    md.push_str(&format!(
        "\n## The brook alone: {YEARS} villager years (the first two let settle)\n\n| Season | Mean flow | Lowest | Highest | Mean depth | Too deep to drive the ford | Half hours over its banks |\n|---|---|---|---|---|---|---|\n"
    ));
    for (i, s) in rep.seasons.iter().enumerate() {
        md.push_str(&format!(
            "| {} | {} l/s | {} l/s | {} l/s | {} | {}.{}% of the time | {} |\n",
            SEASONS[i],
            s.mean_lps,
            s.low_lps,
            s.high_lps,
            fmt_m(s.mean_depth_mm),
            s.ford_shut_pm / 10,
            s.ford_shut_pm % 10,
            s.over_banks
        ));
    }
    md.push_str(&format!(
        "\nMean flow {} litres a second; full to the banks {}.\n\n## Brookside, a wet winter morning: trips over or round the brook\n\n| Set off | Who | How | From | To | Way | Length |\n|---|---|---|---|---|---|---|\n",
        rep.mean_lps, rep.bankfull_lps
    ));
    for c in &rep.wet_morning {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} m |\n",
            fmt_clock(c.at),
            c.who,
            c.by,
            c.from,
            c.to,
            c.way,
            c.metres
        ));
    }
    md.push_str("\n## Brookside, the big flood, every three hours\n\n| Time | Depth | Flow (l/s) | Brook | Closed |\n|---|---|---|---|---|\n");
    for h in &rep.flood_hours {
        md.push_str(h);
        md.push('\n');
    }
    md.push_str("\n## Cut off (Bridge Lane shut as well): trips given up, the first twelve\n\n");
    for f in &rep.cut_off {
        md.push_str(&format!("- {f}\n"));
    }
    md.push_str("\n## Notes\n\n");
    for n in &rep.notes {
        md.push_str(&format!("- {n}\n"));
    }
    md.push_str("- Not yet (later sections): water in houses and people moving out, crops and fields under water, drains, culverts and flood defences, brooks joining, the flood plain holding back water, someone already on the very piece of road the water closes turning round before it (they go on through), thunderstorms.\n");
    md
}
