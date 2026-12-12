//! Section 25 report: the regional economy, part 1 (G1 decisions 5, 7, 9).
//!
//! A new village of 24 cottages and a shop with a flat is built on the
//! blank map and the regional economy is switched on, nothing else: no
//! invitation to newcomers. It runs one villager year (28 game days),
//! minute by minute, watching every newcomer arrive, every car they bring,
//! a home that falls empty being re-let, and the villagers looking for work
//! in the towns. A second, small world has its cottages on a street that a
//! car cannot reach (only a footpath joins it to the main road) and no work
//! in walking distance: only retired people move in there. The savings,
//! car and job-finding draws are also checked against their sources over
//! large samples.

use crate::acceptance::Check;
use crate::geo::EdgeKind;
use crate::model::*;
use crate::regional::*;
use crate::works::pounds;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, SimRng, Tick};

pub const REGIONAL_SEED: u64 = 0xEC00_0025_0001;
pub const REGIONAL_NAME: &str = "s25-regional-economy";
pub const REGIONAL_VERSION: u32 = 1;
/// One villager year.
pub const DAYS: u64 = 28;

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

fn road(a: (i64, i64), b: (i64, i64), kind: EdgeKind) -> Command {
    Command::BuildRoad {
        a: m(a.0, a.1),
        b: m(b.0, b.1),
        kind,
        bend: None,
        raised: false,
    }
}

fn building(def: &str, x: i64, y: i64, rot: u32) -> Command {
    Command::PlaceBuilding {
        def: def.into(),
        front: m(x, y),
        rot,
    }
}

/// The village: a high street off the regional road with ten cottages on
/// each side, a shop with a flat (a service lane behind it) and a carrier's
/// yard, and a lane north with four more cottages and the village school.
pub fn village() -> Vec<Command> {
    let mut v = vec![
        road((300, 0), (60, 0), EdgeKind::Street),
        road((200, 0), (200, 120), EdgeKind::Street),
    ];
    for i in 0..10 {
        let x = 70 + 12 * i;
        v.push(building("ec.cottage", x, 6, 0));
        v.push(building("ec.cottage", x, -6, 2));
    }
    v.push(building("ec.shop_with_flat", 214, 6, 0));
    // A service lane round the back of the shop for the carter, and the
    // carrier's yard that fetches its stock from the regional road.
    v.push(road((226, 0), (226, 24), EdgeKind::ServiceLane));
    v.push(road((226, 24), (208, 24), EdgeKind::ServiceLane));
    v.push(building("ec.yard", 260, -6, 2));
    for i in 0..4 {
        v.push(building("ec.cottage", 206, 48 + 12 * i, 3));
    }
    v.push(building("ec.school", 194, 70, 1));
    v
}

/// The hamlet: a row of cottages on a street a car cannot reach, joined to
/// the main road only by a footpath.
pub fn hamlet() -> Vec<Command> {
    let mut v = vec![
        road((100, 100), (220, 100), EdgeKind::Street),
        road((300, 0), (220, 100), EdgeKind::Footpath),
    ];
    for i in 0..6 {
        v.push(building("ec.cottage", 110 + 12 * i, 106, 0));
    }
    v
}

fn built(seed: u64, cmds: Vec<Command>, on: bool) -> World {
    let mut w = World::blank(seed);
    w.run_until(at(1, 8, 0));
    for c in cmds {
        if let Err(e) = w.submit(c.clone()) {
            panic!("{c:?}: {e}");
        }
    }
    if on {
        w.submit(Command::SetRegionalEconomy { on: true })
            .expect("regional economy on");
    }
    w
}

/// One newcomer, as first seen.
#[derive(Clone, Debug)]
pub struct Newcomer {
    pub rid: ResidentId,
    pub at: Tick,
    /// "walking in from the county boundary", "driving in from the towns",
    /// or anything else (a failure).
    pub how: String,
    pub household: HouseholdId,
    /// Wanted work when they arrived.
    pub wants_work: bool,
}

/// What the minute-by-minute run saw.
#[derive(Default)]
pub struct Watch {
    pub newcomers: Vec<Newcomer>,
    /// Born in the village (not newcomers).
    pub born: usize,
    /// First time each home was lived in.
    pub first_in: Vec<(PlaceId, Tick)>,
    /// Cars brought: (car, when it appeared, where it stood 40 minutes on).
    pub cars: Vec<(VehicleId, Tick, String, bool)>,
    /// The home emptied on purpose, when, and when it was let again.
    pub emptied: Option<(PlaceId, Tick, Option<Tick>)>,
    /// Most posts held in the towns at once.
    pub posts_max: usize,
    /// Person-days of going hungry (counted at 23:00).
    pub hungry_days: usize,
    /// Each day at 23:00: day, people, households, posts in the towns
    /// held, looking for work, hungry today, village shop shelf.
    pub days: Vec<(u64, usize, usize, usize, usize, usize, i64)>,
    pub lines: Vec<String>,
    pub hashes: Vec<(u64, u64)>,
}

fn posts_held(w: &World) -> usize {
    w.transport
        .posts
        .iter()
        .filter(|j| w.jobs[j.index()].holder.is_some())
        .count()
}

/// Run the village from its build to the end of the villager year, minute
/// by minute. On day 3 at 09:00 everyone in the smallest household dies
/// (to watch the home re-let). `stop_at`: return early at this tick.
pub fn run_village(mut w: World, stop_at: Option<Tick>) -> (World, Watch) {
    let mut seen = w.residents.len();
    let mut cars_seen = w.transport.vehicles.len();
    let mut watch = Watch::default();
    let end = at(DAYS + 1, 0, 0);
    let empty_at = at(3, 9, 0);
    let mut pending: Vec<(VehicleId, Tick)> = Vec::new();
    let mut lived: Vec<bool> = vec![false; w.places.len()];
    while w.tick < end {
        if stop_at.is_some_and(|s| w.tick >= s) {
            break;
        }
        w.run_until(w.tick + TICKS_PER_MINUTE);
        if w.tick >= empty_at && watch.emptied.is_none() {
            let h = w
                .households
                .iter()
                .filter(|h| !h.members.is_empty())
                .min_by_key(|h| (h.members.len(), h.id))
                .map(|h| (h.id, h.home, h.members.clone()));
            if let Some((_, home, members)) = h {
                for r in members {
                    w.pass_away(r, "report: the home falls empty");
                }
                watch.emptied = Some((home, w.tick, None));
            }
        }
        for r in &w.residents[seen..] {
            // Born at home (newcomers are never at home when first seen).
            let born = matches!(r.state, ResState::At(p) if p == r.home);
            if born {
                watch.born += 1;
                continue;
            }
            let how = match &r.state {
                ResState::Walking(t) if w.place(t.from).kind == PlaceKind::Gateway => {
                    "walking in from the county boundary".to_string()
                }
                ResState::Driving(t) if w.is_region(t.from) => {
                    "driving in from the towns".to_string()
                }
                s => format!("{s:?}"),
            };
            watch.newcomers.push(Newcomer {
                rid: r.id,
                at: w.tick,
                how,
                household: r.household,
                wants_work: r.seeking_work,
            });
        }
        seen = w.residents.len();
        for v in &w.transport.vehicles[cars_seen..] {
            if v.note == "came with the household" {
                pending.push((v.id, w.tick));
            }
        }
        cars_seen = w.transport.vehicles.len();
        pending.retain(|(v, t)| {
            let car = &w.transport.vehicles[v.index()];
            let home = w.households[car.owner.index()].home;
            let (where_, ok) = match car.state {
                VehicleState::Parked(p) if p == home => ("parked at home".to_string(), true),
                ref s => (format!("{s:?}"), false),
            };
            if ok || w.tick >= t + 40 * TICKS_PER_MINUTE {
                watch.cars.push((*v, *t, where_, ok));
                return false;
            }
            true
        });
        if lived.len() < w.places.len() {
            lived.resize(w.places.len(), false);
        }
        for h in &w.households {
            if !h.members.is_empty() && !lived[h.home.index()] {
                lived[h.home.index()] = true;
                watch.first_in.push((h.home, w.tick));
            }
        }
        if let Some((home, _, again @ None)) = &mut watch.emptied {
            let back = w
                .households
                .iter()
                .any(|h| h.home == *home && !h.members.is_empty());
            if back {
                *again = Some(w.tick);
            }
        }
        watch.posts_max = watch.posts_max.max(posts_held(&w));
        if w.tick % TICKS_PER_DAY == 23 * TICKS_PER_HOUR {
            let hungry = w
                .residents
                .iter()
                .filter(|r| r.state != ResState::Gone && r.today.went_hungry)
                .count();
            watch.hungry_days += hungry;
            let looking = w
                .residents
                .iter()
                .filter(|r| r.state != ResState::Gone && r.seeking_work && r.job.is_none())
                .count();
            watch.days.push((
                w.tick / TICKS_PER_DAY + 1,
                w.population(),
                w.live_households(),
                posts_held(&w),
                looking,
                hungry,
                w.shops.iter().map(|s| s.shelf_units).sum(),
            ));
        }
        if w.tick.is_multiple_of(TICKS_PER_DAY) {
            watch.hashes.push((w.tick / TICKS_PER_DAY, w.state_hash()));
        }
    }
    (w, watch)
}

#[derive(Default)]
pub struct RegionalReport {
    pub checks: Vec<Check>,
    pub households: Vec<String>,
    pub days: Vec<String>,
    pub samples: Vec<String>,
    pub lines: Vec<String>,
    pub hamlet_lines: Vec<String>,
    pub snaps: Vec<(String, Tick, String)>,
}

impl RegionalReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

fn pct(n: usize, of: usize) -> f64 {
    if of == 0 {
        0.0
    } else {
        100.0 * n as f64 / of as f64
    }
}

/// Large samples of the three draws, against their sources.
fn samples(rep: &mut RegionalReport) {
    const N: u64 = 20_000;
    let mut rng = SimRng::stream(REGIONAL_SEED, "sample", 0);
    let mut work = [0usize; 4];
    let mut retired = [0usize; 3];
    for _ in 0..N {
        let s = draw_savings(&mut rng, false);
        work[match s {
            0 => 0,
            1..=99_999 => 1,
            100_000..=999_999 => 2,
            _ => 3,
        }] += 1;
        let s = draw_savings(&mut rng, true);
        retired[match s {
            0..=99_999 => 0,
            100_000..=999_999 => 1,
            _ => 2,
        }] += 1;
    }
    let mut cars = [0usize; 3];
    for _ in 0..N {
        cars[draw_cars(&mut rng)] += 1;
    }
    let close = |got: usize, want: u64| (pct(got, N as usize) - want as f64).abs() <= 1.5;
    let work_ok = work
        .iter()
        .zip(SAVINGS_WORKING.iter())
        .all(|(g, b)| close(*g, b.0));
    let ret_ok = retired
        .iter()
        .zip(SAVINGS_RETIRED.iter())
        .all(|(g, b)| close(*g, b.0));
    let cars_ok = cars.iter().zip(CARS.iter()).all(|(g, b)| close(*g, b.0));
    let show = |v: &[usize]| {
        v.iter()
            .map(|n| format!("{:.1}%", pct(*n, N as usize)))
            .collect::<Vec<_>>()
            .join(", ")
    };
    rep.samples.push(format!(
        "| Savings, working-age households | {} | 10%, 19%, 28%, 43% (nothing, under £1,000, £1,000 to £9,999, £10,000 or more) | FCA Financial Lives 2024 |",
        show(&work)
    ));
    rep.samples.push(format!(
        "| Savings, retired households | {} | 14%, 18%, 68% (under £1,000, £1,000 to £9,999, £10,000 or more) | FCA Financial Lives 2024 (aged 65 to 74) |",
        show(&retired)
    ));
    rep.samples.push(format!(
        "| Cars a household brings | {} | 8%, 33%, 59% (none, one, two or more) | Defra, Statistical Digest of Rural England, smaller rural settlements |",
        show(&cars)
    ));
    // Jobs: days to a post for 20,000 searchers, a villager quarter at a time.
    let mut found_in_quarter = 0;
    let mut days_total = 0u64;
    for i in 0..N {
        let rid = ResidentId(i as u32);
        let mut d = 0;
        while d < 2000 && !finds_post(REGIONAL_SEED, rid, d) {
            d += 1;
        }
        if d < QUARTER_DAYS {
            found_in_quarter += 1;
        }
        days_total += d + 1;
    }
    let q = pct(found_in_quarter, N as usize);
    let mean = days_total as f64 / N as f64;
    rep.samples.push(format!(
        "| Found a post in the towns within a villager quarter (7 game days) | {q:.1}% (mean {mean:.1} game days looking) | 27.8% a quarter | Bank of England, Gomes 2009, Labour market flows |"
    ));
    rep.checks.push(check(
        "Arrivals' savings follow the FCA spread",
        work_ok && ret_ok,
        format!(
            "{} draws each: working-age {}; retired {} (each within 1.5 points of its source)",
            N,
            show(&work),
            show(&retired)
        ),
    ));
    rep.checks.push(check(
        "Arrivals' cars follow the rural spread",
        cars_ok,
        format!("{N} draws: none, one, two: {} (8%, 33%, 59%)", show(&cars)),
    ));
    rep.checks.push(check(
        "Villagers looking for work find posts in the towns at the usual rate",
        (q - 27.8).abs() <= 1.5,
        format!(
            "{N} searchers: {q:.1}% within a villager quarter (27.8%); mean {mean:.1} game days"
        ),
    ));
}

pub fn run() -> RegionalReport {
    let mut rep = RegionalReport::default();

    // Off: the same village, no regional economy. Nobody comes uninvited,
    // and the save has no `regional` chunk.
    {
        let mut w = built(REGIONAL_SEED, village(), false);
        w.run_until(at(3, 8, 0));
        let save = w.save_string();
        let blank = World::blank(REGIONAL_SEED).save_string();
        let ok = w.regional == Regional::default()
            && !save.contains("\nregional")
            && !blank.contains("\nregional")
            && w.population() == 0;
        rep.checks.push(check(
            "Off by default: nothing changes in older worlds",
            ok,
            format!(
                "the same village without it: {} residents after two days (newcomers still wait for the player to welcome them), no `regional` chunk in its save or in a blank map's",
                w.population()
            ),
        ));
    }

    // On: the village for a villager year.
    let w0 = built(REGIONAL_SEED, village(), true);
    let built_at = w0.tick;
    let welcomed = w0.settlement.enabled;
    let homes: Vec<PlaceId> = w0.vacant_homes();
    let (w, watch) = run_village(w0.clone(), None);

    // Newcomers.
    let households: Vec<HouseholdId> = {
        let mut v: Vec<HouseholdId> = Vec::new();
        for n in &watch.newcomers {
            if !v.contains(&n.household) {
                v.push(n.household);
            }
        }
        v
    };
    let bad: Vec<&Newcomer> = watch
        .newcomers
        .iter()
        .filter(|n| !n.how.ends_with("county boundary") && !n.how.ends_with("towns"))
        .collect();
    let drivers = watch
        .newcomers
        .iter()
        .filter(|n| n.how.ends_with("towns"))
        .count();
    rep.checks.push(check(
        "Households move in on their own once the regional economy is on",
        welcomed && !households.is_empty() && w.regional.book.households as usize == households.len(),
        format!(
            "only the build and \"regional economy on\" were submitted (no welcome): {} households, {} people moved in over the villager year; {} babies were born",
            households.len(),
            watch.newcomers.len(),
            watch.born
        ),
    ));
    rep.checks.push(check(
        "Every newcomer comes in at the county boundary: on foot, or driving their own car from the towns",
        bad.is_empty() && drivers > 0,
        format!(
            "{} on foot from the boundary, {} driving in from the towns, {} anything else{}",
            watch.newcomers.len() - drivers,
            drivers,
            bad.len(),
            bad.first()
                .map(|n| format!(" (first: {} {})", n.rid, n.how))
                .unwrap_or_default()
        ),
    ));
    // New homes taken as soon as they are ready.
    let firsts: Vec<Tick> = homes
        .iter()
        .filter_map(|h| watch.first_in.iter().find(|(p, _)| p == h).map(|x| x.1))
        .collect();
    let last_first = firsts.iter().max().copied().unwrap_or(0);
    let all_taken = firsts.len() == homes.len();
    rep.checks.push(check(
        "New homes within reach of work are taken as soon as they are finished",
        all_taken
            && last_first <= built_at + homes.len() as Tick * crate::settlement::SETTLE_INTERVAL,
        format!(
            "{} of {} new homes lived in, one or two households every 20 minutes (the settlement pace); the last {} h {} min after the village was built",
            firsts.len(),
            homes.len(),
            (last_first - built_at) / TICKS_PER_HOUR,
            (last_first - built_at) % TICKS_PER_HOUR / 60
        ),
    ));
    // A home that falls empty waits the gap between tenants.
    let relet = match watch.emptied {
        Some((home, at_, Some(back))) => {
            let gap = back - at_;
            let ok = (REGIONAL_VOID..=REGIONAL_VOID + 2 * crate::settlement::SETTLE_INTERVAL + 60)
                .contains(&gap);
            check(
                "A home that falls empty is re-let after the usual gap between tenants",
                ok,
                format!(
                    "{} fell empty on day {} at {:02}:{:02}; new tenants moved in {} h {} min later (the gap is {} h {} min: 24 days in England, at a villager year every 28 days)",
                    w.place(home).name,
                    at_ / TICKS_PER_DAY + 1,
                    at_ % TICKS_PER_DAY / 3600,
                    at_ % 3600 / 60,
                    gap / 3600,
                    gap % 3600 / 60,
                    REGIONAL_VOID / 3600,
                    REGIONAL_VOID % 3600 / 60
                ),
            )
        }
        other => check(
            "A home that falls empty is re-let after the usual gap between tenants",
            false,
            format!("not seen: {other:?}"),
        ),
    };
    rep.checks.push(relet);
    // Cars.
    let cars_ok = watch.cars.iter().all(|c| c.3);
    let over: Vec<HouseholdId> = w
        .households
        .iter()
        .filter(|h| {
            let brought = w
                .transport
                .vehicles
                .iter()
                .filter(|v| v.owner == h.id && v.note == "came with the household")
                .count();
            let adults = h
                .members
                .iter()
                .filter(|m| is_adult(w.resident(**m).age))
                .count();
            brought > adults.max(1)
        })
        .map(|h| h.id)
        .collect();
    rep.checks.push(check(
        "Cars come with their households, driven in from the towns and parked at home",
        !watch.cars.is_empty()
            && cars_ok
            && over.is_empty()
            && watch.cars.len() as u32 == w.regional.book.cars,
        format!(
            "{} cars brought by {} households; {} of them were parked at home within 40 minutes of setting off from the towns{}; no household brought more cars than drivers",
            watch.cars.len(),
            households.len(),
            watch.cars.iter().filter(|c| c.3).count(),
            watch
                .cars
                .iter()
                .find(|c| !c.3)
                .map(|c| format!(" (not: {} set off {} {})", c.0, c.1, c.2))
                .unwrap_or_default()
        ),
    ));
    // Savings: the ledger agrees with the book.
    let brought: i64 = w
        .ledger
        .iter()
        .filter(|e| e.ledger == Ledger::Money && e.reason == "household arrived with savings")
        .map(|e| e.amount)
        .sum();
    rep.checks.push(check(
        "Savings come in through the ledger and the books reconcile",
        brought == w.regional.book.savings_p && w.check_invariants().is_empty(),
        format!(
            "{} brought by {} households (ledger {}); invariants hold",
            pounds(w.regional.book.savings_p),
            w.regional.book.households,
            pounds(brought)
        ),
    ));
    // Jobs.
    let old_cap = homes
        .len()
        .div_ceil(crate::transport::HOMES_PER_REGIONAL_POST);
    let b = &w.regional.book;
    let rate = pct(b.posts as usize, b.looked_days as usize);
    let wanting: Vec<&Newcomer> = watch.newcomers.iter().filter(|n| n.wants_work).collect();
    let employed = wanting
        .iter()
        .filter(|n| arrives_employed(REGIONAL_SEED, n.rid))
        .count();
    let settled = b.jobs_brought + b.jobs_lost_minding + b.jobs_lost_no_way;
    let pending = w.regional.bringing.len();
    rep.checks.push(check(
        "Most working newcomers move with a job in the towns and start it the next day",
        employed > 0 && settled as usize + pending == employed && b.jobs_brought > 0,
        format!(
            "of {} newcomers who wanted work, {employed} moved with a job ({:.0}%; 4.6% of working people are unemployed): {} started it the day after moving in, {} could not because a young child had nobody else to mind them, {} because they had no way to the towns; those look for work like anyone else",
            wanting.len(),
            pct(employed, wanting.len()),
            b.jobs_brought,
            b.jobs_lost_minding,
            b.jobs_lost_no_way
        ),
    ));
    rep.checks.push(check(
        "No fixed cap on posts in the towns, and those without one find them by looking",
        watch.posts_max > old_cap && b.looked_days > 0,
        format!(
            "up to {} posts held at once (the old rule allowed {} for {} homes); {} post(s) found in {} days of looking ({rate:.1}% a day; 4.55% expected)",
            watch.posts_max,
            old_cap,
            homes.len(),
            b.posts,
            b.looked_days
        ),
    ));
    // Shopping in the towns.
    let (units, spent) = w
        .ledger
        .iter()
        .filter(|e| e.reason == "bought in the towns" || e.reason == "shopping in the towns")
        .fold((0, 0), |(u, p), e| match e.ledger {
            Ledger::Stock => (u + e.amount, p),
            _ => (u, p + e.amount),
        });
    let person_days: usize = watch.hashes.len() * w.population().max(1);
    let t = &w.regional.shopping;
    // Households that arrived with the price of at least one unit.
    let could = w
        .ledger
        .iter()
        .filter(|e| e.reason == "household arrived with savings")
        .filter(|e| e.amount >= crate::regional::TOWNS_PRICE_P)
        .count() as u32;
    rep.checks.push(check(
        "Households moving in do a first shop on the way from the towns, as far as their savings go",
        t.moving_shops > 0 && t.moving_shops == could,
        format!(
            "{} of {} households bought {} units on the way in for {} (three days' food, less the day's provisions they bring); the rest arrived with no savings",
            t.moving_shops,
            b.households,
            t.moving_units,
            pounds(t.moving_p)
        ),
    ));
    rep.checks.push(check(
        "Drivers coming home from the towns buy the household's food there when the village shop could not",
        t.stops > 0 && units == t.units + t.moving_units && spent == t.spent_p + t.moving_p,
        format!(
            "{} stops at a supermarket in the towns on the way home, {} units for {} (ledger, with the first shops: {} units, {}); the village shop sold {} units; {} person-days of going hungry (of about {})",
            t.stops,
            t.units,
            pounds(t.spent_p),
            units,
            pounds(spent),
            w.shops.iter().map(|s| s.sales_units).sum::<u64>(),
            watch.hungry_days,
            person_days
        ),
    ));
    let looking = w
        .regional_lines()
        .into_iter()
        .find(|l| l.starts_with("Looking for work"));
    rep.checks.push(check(
        "Villagers looking for work stay visible, with why",
        looking.is_some(),
        looking
            .clone()
            .unwrap_or_else(|| "nobody is looking for work".into()),
    ));

    // The same run, saved half way and loaded.
    let half = at(15, 0, 0);
    let (wh, _) = run_village(w0.clone(), Some(half));
    let loaded = World::load_string(&wh.save_string()).expect("load half-way save");
    // Carry on the same way (the run's own events are all in the world).
    let mut wl = loaded;
    wl.run_until(at(DAYS + 1, 0, 0));
    let mut wr = wh;
    wr.run_until(at(DAYS + 1, 0, 0));
    let (_, twice) = run_village(w0.clone(), None);
    rep.checks.push(check(
        "Deterministic, and the same through a save half way",
        twice.hashes == watch.hashes && wl.state_hash() == wr.state_hash(),
        format!(
            "two runs: {} daily hashes equal (last {:016x}); saved on day 15 and loaded: {:016x} = {:016x}",
            watch.hashes.len(),
            watch.hashes.last().map_or(0, |h| h.1),
            wl.state_hash(),
            wr.state_hash()
        ),
    ));

    // The hamlet: only retired people.
    {
        let mut h = built(REGIONAL_SEED ^ 1, hamlet(), true);
        h.run_until(at(4, 0, 0));
        let hh: Vec<&Household> = h.households.iter().collect();
        let all_retired = hh.iter().all(|x| {
            x.members
                .iter()
                .filter(|m| is_adult(h.resident(**m).age))
                .all(|m| is_retired(h.resident(*m).age))
        });
        let cars = h
            .transport
            .vehicles
            .iter()
            .filter(|v| v.note == "came with the household")
            .count();
        let note = h.regional.note.clone().unwrap_or_default();
        rep.checks.push(check(
            "With no work within reach, only retired people move in, and the panel says why",
            !hh.is_empty()
                && all_retired
                && cars == 0
                && h.regional.book.retired_only == hh.len() as u32
                && note.starts_with("Only retired people"),
            format!(
                "Hamlet Row (a street a car cannot reach, a footpath to the main road, no work in walking distance): {} retired household(s) in 3 days, {} car(s); panel: \"{note}\"",
                hh.len(),
                cars
            ),
        ));
        rep.hamlet_lines = h.regional_lines();
    }

    samples(&mut rep);

    // Tables.
    for hid in &households {
        let x = &w.households[hid.index()];
        let first = watch
            .newcomers
            .iter()
            .find(|n| n.household == *hid)
            .map_or(0, |n| n.at);
        let people: Vec<&Newcomer> = watch
            .newcomers
            .iter()
            .filter(|n| n.household == *hid)
            .collect();
        let ages: Vec<String> = people
            .iter()
            .map(|n| w.resident(n.rid).age.to_string())
            .collect();
        let cars = w
            .transport
            .vehicles
            .iter()
            .filter(|v| v.owner == *hid && v.note == "came with the household")
            .count();
        let savings = w
            .ledger
            .iter()
            .find(|e| {
                e.reason == "household arrived with savings" && e.to == Account::Household(*hid)
            })
            .map_or(0, |e| e.amount);
        let jobs: Vec<String> = people
            .iter()
            .filter_map(|n| {
                let r = w.resident(n.rid);
                r.job.map(|j| {
                    let where_ = if w.is_regional_job(j) {
                        "the towns".to_string()
                    } else {
                        w.place(w.jobs[j.index()].place).name.clone()
                    };
                    format!("{} ({where_})", w.jobs[j.index()].title)
                })
            })
            .collect();
        rep.households.push(format!(
            "| day {} {:02}:{:02} | {} | {} | {} | {} | {} | {} |",
            first / TICKS_PER_DAY + 1,
            first % TICKS_PER_DAY / 3600,
            first % 3600 / 60,
            x.name,
            w.place(x.home).name,
            ages.join(", "),
            pounds(savings),
            cars,
            if jobs.is_empty() {
                "-".into()
            } else {
                jobs.join("; ")
            }
        ));
    }
    for d in &watch.days {
        rep.days.push(format!(
            "| {} | {} | {} | {} | {} | {} | {} |",
            d.0, d.1, d.2, d.3, d.4, d.5, d.6
        ));
    }
    rep.lines = w.regional_lines();
    rep.lines.extend(w.transport_lines());
    rep.snaps.push(("village".into(), w.tick, w.save_string()));
    // Moving-in morning: a household's cars coming in from the towns.
    let (wa, _) = run_village(w0.clone(), Some(at(1, 9, 21) + 25));
    rep.snaps
        .push(("arrival".into(), wa.tick, wa.save_string()));
    // An evening: villagers driving home from work in the towns.
    let (we, _) = run_village(w0.clone(), Some(at(5, 17, 20) + 5));
    rep.snaps
        .push(("evening".into(), we.tick, we.save_string()));
    rep
}

pub fn markdown(rep: &RegionalReport, build: &str, wall: &str) -> String {
    let pass = rep.checks.iter().filter(|c| c.pass).count();
    let mut md = format!(
        "# Section 25: the regional economy, part 1 (G1 decisions 5, 7, 9)\n\n- Fixture: {REGIONAL_NAME} v{REGIONAL_VERSION}: a new village of 24 cottages, a shop with a flat, a carrier's yard and a school on the blank map (seed 0x{REGIONAL_SEED:X}), run minute by minute for one villager year (28 game days); a hamlet a car cannot reach; samples of 20,000 draws\n- Build: {build}\n- Wall time: {wall}\n- Checks: {pass} of {} pass\n\n",
        rep.checks.len()
    );
    md.push_str("With the regional economy on, households move in on their own while the region wants homes: new homes within reach of work are taken as soon as they are finished, a home that falls empty is re-let after the usual gap between tenants, and where no work is within reach only retired people come. Newcomers bring a spread of savings and, often, their own cars, which they drive in from the towns. Most working newcomers move with a job in the towns; villagers looking for work find posts there at the rate people really do, with no fixed number of posts. Sources are in `docs/sections/sys09_regional_economy.md`.\n\n");
    md.push_str("| Result | Check | Detail |\n|---|---|---|\n");
    for c in &rep.checks {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail.replace('|', "/")
        ));
    }
    md.push_str("\n## Draws against their sources\n\n| Draw | Got | Source figure | Source |\n|---|---|---|---|\n");
    for s in &rep.samples {
        md.push_str(s);
        md.push('\n');
    }
    md.push_str("\n## Every household that moved in (the villager year)\n\n| Arrived | Household | Home | Ages | Savings | Cars | Work at the end |\n|---|---|---|---|---|---|---|\n");
    for h in &rep.households {
        md.push_str(h);
        md.push('\n');
    }
    md.push_str("\n## Day by day (at 23:00)\n\n| Day | People | Households | Posts held in the towns | Looking for work | Went hungry today | Village shop shelf |\n|---|---|---|---|---|---|---|\n");
    for d in &rep.days {
        md.push_str(d);
        md.push('\n');
    }
    md.push_str("\n## The village panel at the end of the year\n\n");
    for l in &rep.lines {
        md.push_str(&format!("- {l}\n"));
    }
    md.push_str("\n## The hamlet's panel\n\n");
    for l in &rep.hamlet_lines {
        md.push_str(&format!("- {l}\n"));
    }
    md
}
