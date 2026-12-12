//! Section 27 report: calendar years, eras and money of the day (heritage
//! part 2; SYS-15 schema; G1 decision 1).
//!
//! The Section 25 village (seed 0xEC0000250001: a high street of cottages,
//! a shop with a flat, a carrier's yard and a school, the regional economy
//! on) is built with and without a calendar. With a 2026 calendar nothing
//! anyone does changes; dates read as years. Started in 2016 it runs to
//! 2027, and the prices people read follow the ONS consumer prices index
//! year by year while the books stay in 2026 pence. Started in 1995
//! (relaxed, a creative choice) the books are the same as with no
//! calendar. A test year of 1940 shows that nothing is built before its
//! time.

use crate::acceptance::Check;
use crate::content;
use crate::economy::money;
use crate::eras::*;
use crate::regional_report::{village, REGIONAL_SEED};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, TICKS_PER_DAY};
use ec_sim_core::{PosMm, StateHasher};
use ec_sim_folk::life::YEAR_DAYS;
use ec_sim_geography::graph::EdgeKind;
use ec_sim_geography::junction::{CrossingKind, Sign};

pub const ERAS_NAME: &str = "s27-calendar-eras";
pub const ERAS_VERSION: u32 = 1;

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

/// The Section 25 village, regional economy on, and a calendar if asked
/// (submitted last, so the world without it differs by that one command).
pub fn village_world(cal: Option<(u32, EraMode)>) -> World {
    let mut w = World::blank(REGIONAL_SEED);
    w.run_until(at(1, 8, 0));
    for c in village() {
        w.submit(c.clone()).unwrap_or_else(|e| panic!("{c:?}: {e}"));
    }
    w.submit(Command::SetRegionalEconomy { on: true })
        .expect("regional economy");
    if let Some((start_year, mode)) = cal {
        w.submit(Command::SetCalendar { start_year, mode })
            .expect("calendar");
    }
    w
}

/// The people and the books: who is where, doing what, with how much,
/// and the shop's till and price. Leaves out the words (notes and logs),
/// which carry money of the day.
pub fn books_hash(w: &World) -> u64 {
    let mut s = String::new();
    for r in &w.residents {
        s.push_str(&format!(
            "{:?} {:?} {:?} {:?} {:?} {}\n",
            r.id, r.state, r.home, r.job, r.household, r.age
        ));
    }
    for h in &w.households {
        s.push_str(&format!(
            "{} {} {:?}\n",
            h.cash_p, h.pantry_units, h.members
        ));
    }
    for sh in &w.shops {
        s.push_str(&format!("{} {}\n", sh.till_p, sh.price_p));
    }
    s.push_str(&format!("{}\n", w.tick));
    StateHasher::of(s.as_bytes())
}

/// The shop's price as its panel shows it, and in the books.
fn shop_price(w: &World) -> (String, i64) {
    let s = ShopId(0);
    let b = w.business_of_shop(s).expect("the shop's business");
    let line = w
        .business_lines(b)
        .into_iter()
        .find(|l| l.starts_with("Price "))
        .unwrap_or_default();
    let shown = line
        .trim_start_matches("Price ")
        .split(' ')
        .next()
        .unwrap_or("")
        .to_string();
    (shown, w.shops[s.index()].price_p)
}

/// One villager year of the 2016 village.
#[derive(Clone, Debug)]
pub struct YearRow {
    pub year: u32,
    pub era: &'static str,
    pub cpi_x10: i64,
    /// The shop's price in the books (2026 pence) and as shown.
    pub price_p: i64,
    pub shown: String,
    pub date: String,
}

pub struct ErasReport {
    pub checks: Vec<Check>,
    pub years: Vec<YearRow>,
    pub refusals: Vec<(String, String)>,
    pub panel_1995: Vec<String>,
    pub hash_2016: u64,
}

impl ErasReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

/// The 2016 village, run year by year to 2027: (rows, world).
fn run_2016(save_half_way: bool) -> (Vec<YearRow>, World) {
    let mut w = village_world(Some((2016, EraMode::Historical)));
    let mut rows = vec![];
    for y in 1..=12u64 {
        // Noon on the first day of each villager year.
        let t = at((y - 1) * YEAR_DAYS + 1, 12, 0);
        w.run_until(t);
        if save_half_way && y == 6 {
            w = World::load_string(&w.save_string()).expect("load half way");
        }
        let year = w.calendar_year().expect("calendar");
        let (shown, price_p) = shop_price(&w);
        rows.push(YearRow {
            year,
            era: era_of(year).name,
            cpi_x10: cpi_x10(year).unwrap_or(0),
            price_p,
            shown,
            date: w.date_label(t / TICKS_PER_DAY + 1),
        });
    }
    (rows, w)
}

pub fn run() -> ErasReport {
    let mut checks = vec![];

    // ---- 1. the eras
    let ordered = ERAS.windows(2).all(|p| p[0].from < p[1].from);
    let samples = [
        (1066, "Norman"),
        (1153, "Norman"),
        (1154, "later medieval"),
        (1500, "Tudor"),
        (1700, "Stuart"),
        (1800, "Georgian"),
        (1850, "Victorian"),
        (1905, "Edwardian"),
        (1916, "First World War"),
        (1930, "interwar"),
        (1942, "Second World War"),
        (1960, "post-war"),
        (1979, "contemporary"),
        (2026, "contemporary"),
    ];
    let wrong: Vec<String> = samples
        .iter()
        .filter(|(y, n)| era_of(*y).name != *n)
        .map(|(y, n)| format!("{y} is {} not {n}", era_of(*y).name))
        .collect();
    checks.push(check(
        "The PRD's eras, in order, each with where its dates come from",
        ERAS.len() == 12
            && ERAS[0].from == 1066
            && ordered
            && ERAS.iter().all(|e| !e.source.is_empty())
            && wrong.is_empty(),
        format!(
            "{}; {} sample years each in the right era{}",
            ERAS.iter()
                .map(|e| format!("{} from {}", e.name, e.from))
                .collect::<Vec<_>>()
                .join(", "),
            samples.len(),
            if wrong.is_empty() {
                String::new()
            } else {
                format!(" (wrong: {})", wrong.join("; "))
            }
        ),
    ));

    // ---- 2. every definition
    let defs = definitions();
    let mut ids: Vec<&str> = defs.iter().map(|d| d.id).collect();
    ids.sort();
    ids.dedup();
    let cat = content::catalogue();
    let mut cmds: Vec<Command> = vec![];
    for kind in [
        EdgeKind::Street,
        EdgeKind::Footpath,
        EdgeKind::ServiceLane,
        EdgeKind::Yard,
        EdgeKind::TemporaryServiceAccess,
        EdgeKind::Stair,
    ] {
        cmds.push(Command::BuildRoad {
            a: PosMm::new(0, 0, 0),
            b: PosMm::new(1, 0, 0),
            kind,
            bend: None,
            raised: false,
        });
    }
    for d in &cat {
        cmds.push(Command::PlaceBuilding {
            def: d.id.into(),
            front: PosMm::new(0, 0, 0),
            rot: 0,
        });
    }
    for sign in [Sign::None, Sign::GiveWay, Sign::Stop] {
        cmds.push(Command::SetApproachSign {
            approach: ApproachId(0),
            sign,
        });
    }
    for kind in [
        CrossingKind::Unmarked,
        CrossingKind::Zebra,
        CrossingKind::Signal,
    ] {
        cmds.push(Command::SetCrossing {
            crossing: CrossingId(0),
            kind,
        });
    }
    cmds.push(Command::SetJunctionLights {
        junction: JunctionId(0),
        on: true,
    });
    cmds.push(Command::SetHealthcare { on: true });
    cmds.push(Command::SetHarm { on: true });
    cmds.push(Command::SetFunerals { on: true });
    for kind in [
        crate::defences::DefenceKind::Wall,
        crate::defences::DefenceKind::Bank,
    ] {
        cmds.push(Command::BuildFloodDefence {
            kind,
            points: vec![],
            crest_mm: 0,
        });
    }
    cmds.push(Command::FitFloodGuards {
        building: BuildingId(0),
    });
    cmds.push(Command::GritRoad {
        road: RoadId(0),
        on: true,
    });
    let untagged: Vec<String> = cmds
        .iter()
        .filter_map(command_definition)
        .filter(|id| era_tag(id).is_none())
        .collect();
    let tagged_cmds = cmds.iter().filter_map(command_definition).count();
    checks.push(check(
        "Every definition carries era metadata, and every command that builds or switches something on names one",
        ids.len() == defs.len()
            && defs.len() == cat.len() + OTHER_DEFINITIONS.len()
            && defs
                .iter()
                .all(|d| (1066..=BASE_YEAR).contains(&d.from) && !d.note.is_empty())
            && untagged.is_empty()
            && tagged_cmds == cmds.len(),
        format!(
            "{} definitions ({} buildings, {} roads, signs, crossings, crops, stock, services and institutions), ids unique, first years 1066 to {}; {} commands of every kind each name a tagged definition{}",
            defs.len(),
            cat.len(),
            OTHER_DEFINITIONS.len(),
            defs.iter().map(|d| d.from).max().unwrap_or(0),
            tagged_cmds,
            if untagged.is_empty() {
                String::new()
            } else {
                format!(" (untagged: {})", untagged.join(", "))
            }
        ),
    ));

    // ---- 3. the earliest start
    let (earliest, newest) = earliest_start();
    let newest_names: Vec<&str> = newest.iter().map(|t| t.name).collect();
    let required = defs.iter().filter(|d| d.required).count();
    checks.push(check(
        "A village can start in historical mode no earlier than the newest institution it runs on",
        earliest == 2016
            && newest_names
                == ["new State Pension", "National Living Wage", "Flood Re"]
            && RELAXED_EARLIEST == FIRST_INDEX_YEAR,
        format!(
            "{required} institutions the village runs on; the newest began in {earliest}: {}; relaxed (creative) mode from {RELAXED_EARLIEST}, the first year with prices",
            newest_names.join(", ")
        ),
    ));

    // ---- 4. the price index
    let rising = CPI_X10.windows(2).all(|p| p[0] <= p[1]);
    let same_2026 = [0, 1, 99, 300, 520, 351_800, -12_345, 300_000_000]
        .iter()
        .all(|p| of_year(*p, 2026) == *p && of_year(*p, 2040) == *p);
    checks.push(check(
        "Prices follow the ONS consumer prices index from 1988; 2026 prices are unchanged and later years keep them",
        CPI_X10.len() == (BASE_YEAR - FIRST_INDEX_YEAR + 1) as usize
            && rising
            && same_2026
            && buys_in_base(100, 1988) == 287
            && of_year(300, 1995) == 142
            && of_year(520, 2016) == 368,
        format!(
            "{} annual values, 1988 {:.1} to 2026 {:.1} (January to October), never falling; £1.00 in 1988 buys what {} buys in 2026; the £3.00 bus fare reads {} in 1995 and the £5.20 shop price {} in 2016; any price in 2026 or 2040 reads as it is",
            CPI_X10.len(),
            CPI_X10[0] as f64 / 10.0,
            CPI_X10[CPI_X10.len() - 1] as f64 / 10.0,
            money(buys_in_base(100, 1988)),
            money(of_year(300, 1995)),
            money(of_year(520, 2016))
        ),
    ));

    // ---- 5. no calendar
    let mut off = village_world(None);
    let off_ok = off.date_label(1) == "Spring, year 1"
        && off.money_of_day(520) == "£5.20"
        && off.calendar_lines().is_empty()
        && off.calendar_year().is_none()
        && !off.save_string().contains("calendar");
    checks.push(check(
        "With no calendar nothing changes: older worlds keep their dates and 2026 pounds, and save no calendar",
        off_ok,
        format!(
            "dates read \"{}\", the £5.20 price reads {}, no calendar lines, no calendar chunk in the save",
            off.date_label(1),
            off.money_of_day(520)
        ),
    ));

    // ---- 6. a 2026 calendar changes no outcome
    let mut on = village_world(Some((2026, EraMode::Historical)));
    off.run_until(at(YEAR_DAYS + 2, 12, 0));
    on.run_until(at(YEAR_DAYS + 2, 12, 0));
    let mut stripped = on.clone();
    stripped.calendar = Calendar::default();
    stripped.journal.pop();
    let same = stripped.state_hash() == off.state_hash();
    checks.push(check(
        "A 2026 calendar changes nothing anyone does",
        same,
        format!(
            "the village with a 2026 calendar and without one, after {} days: taken out the calendar and its one command, the saves hash the same ({:016x})",
            YEAR_DAYS + 1,
            off.state_hash()
        ),
    ));

    // ---- 7. dates
    let d1 = on.date_label(1);
    let d29 = on.date_label(YEAR_DAYS + 1);
    let when = on.when(at(YEAR_DAYS + 1, 10, 30));
    let life_first = on.life_lines().into_iter().next().unwrap_or_default();
    let grave_year = on.year_label(at(YEAR_DAYS + 1, 9, 0));
    checks.push(check(
        "Dates read as calendar years: a new villager year is a new year",
        d1 == "Spring 2026"
            && d29 == "Spring 2027"
            && when.contains("2027")
            && life_first.starts_with("Spring 2027")
            && grave_year == "2027",
        format!(
            "day 1 \"{d1}\", day {} \"{d29}\", a time \"{when}\", the village panel \"{life_first}\", a year \"{grave_year}\"",
            YEAR_DAYS + 1
        ),
    ));

    // ---- 8. 1995 relaxed: prices shown in 1995 money
    let mut w95 = village_world(Some((1995, EraMode::Relaxed)));
    w95.run_until(at(2, 12, 0));
    let (shown95, p95) = shop_price(&w95);
    let panel_1995 = w95.calendar_lines();
    checks.push(check(
        "Started in 1995 (relaxed), prices read in 1995 money and the panel says it is a creative choice",
        shown95 == money(of_year(p95, 1995))
            && panel_1995.len() == 3
            && panel_1995[0].contains("contemporary era")
            && panel_1995[0].contains("1995 money")
            && panel_1995[1].contains("creative choice")
            && panel_1995[2].contains("£2.12"),
        format!(
            "the shop's price {} in the books reads {shown95}; panel: {}",
            money(p95),
            panel_1995.join(" | ")
        ),
    ));

    // ---- 9. the books are the same in any year
    let mut off95 = village_world(None);
    off95.run_until(at(YEAR_DAYS + 2, 12, 0));
    w95.run_until(at(YEAR_DAYS + 2, 12, 0));
    let (b_off, b_95) = (books_hash(&off95), books_hash(&w95));
    checks.push(check(
        "The books are kept in 2026 pence whatever the year: the 1995 village does exactly what the village with no calendar does",
        b_off == b_95,
        format!(
            "after {} days every resident's place, job and household, every household's money and food and the shop's till and price are the same ({b_off:016x})",
            YEAR_DAYS + 1
        ),
    ));

    // ---- 10. 2016 to 2027
    let (years, w16) = run_2016(false);
    let follows = years
        .iter()
        .all(|r| r.shown == money(of_year(r.price_p, r.year)));
    let dates_ok = years.iter().all(|r| r.date == format!("Spring {}", r.year));
    let shown_p: Vec<i64> = years.iter().map(|r| of_year(r.price_p, r.year)).collect();
    let last = years.last().cloned();
    checks.push(check(
        "Started in 2016, the prices people read rise with the index each year and reach 2026 money in 2026",
        years.len() == 12
            && years[0].year == 2016
            && follows
            && dates_ok
            && years
                .iter()
                .find(|r| r.year == 2026)
                .is_some_and(|r| r.shown == money(r.price_p))
            && last.as_ref().is_some_and(|r| r.year == 2027 && r.shown == money(r.price_p)),
        format!(
            "{} villager years, 2016 to 2027; each year the shop's price reads its books price times that year's index over 2026's ({}); in 2026 and 2027 the reading is the books price",
            years.len(),
            shown_p
                .iter()
                .zip(&years)
                .map(|(p, r)| format!("{} {}", r.year, money(*p)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    ));

    // ---- 11. the calendar's rules
    let mut refusals = vec![];
    let mut try_cal = |w: &mut World, y: u32, m: EraMode, label: &str| -> bool {
        let r = w.submit(Command::SetCalendar {
            start_year: y,
            mode: m,
        });
        refusals.push((
            label.to_string(),
            match &r {
                Ok(s) => format!("accepted: {s}"),
                Err(e) => format!("refused: {e}"),
            },
        ));
        r.is_ok()
    };
    let mut fresh = village_world(None);
    let a = !try_cal(&mut fresh, 2010, EraMode::Historical, "historical, 2010");
    let b = !try_cal(&mut fresh, 1980, EraMode::Relaxed, "relaxed, 1980");
    let c = !try_cal(&mut fresh, 2030, EraMode::Historical, "historical, 2030");
    let mut set = village_world(Some((2020, EraMode::Historical)));
    let d = !try_cal(
        &mut set,
        2021,
        EraMode::Historical,
        "set to 2020, then 2021",
    );
    let e = try_cal(
        &mut set,
        2020,
        EraMode::Locked,
        "set to 2020, then era locked",
    );
    let locked = set.calendar.lock_year == 2020;
    let mut r95 = village_world(Some((1995, EraMode::Relaxed)));
    let f = !try_cal(
        &mut r95,
        1995,
        EraMode::Historical,
        "1995 relaxed, then historical",
    );
    let historical_msg = refusals[0].1.clone();
    checks.push(check(
        "The calendar is set once, and historical mode keeps to the years the village's institutions existed",
        a && b && c && d && e && locked && f && historical_msg.contains("Flood Re"),
        refusals
            .iter()
            .map(|(k, v)| format!("{k}: {v}"))
            .collect::<Vec<_>>()
            .join("; "),
    ));

    // ---- 12. nothing before its time (a test year)
    let mut old = village_world(Some((2026, EraMode::Historical)));
    // A test year: the calendar cannot be set this early yet (no prices),
    // so the year is put in directly to show the rule.
    old.calendar.start_year = 1940;
    // The high street's junction with the lane north: a minor arm, and a
    // crossing there.
    let appr = old
        .junctions
        .approaches
        .iter()
        .find(|a| !a.priority && !old.junctions.junctions[a.junction.index()].removed)
        .expect("a minor approach")
        .clone();
    let jn = appr.junction;
    let appr = appr.id;
    let xing = old
        .junctions
        .crossings
        .iter()
        .find(|x| !x.removed && x.junction == jn)
        .map(|x| x.id)
        .expect("a crossing");
    let mut seen: Vec<String> = vec![];
    fn attempt(seen: &mut Vec<String>, w: &mut World, c: Command, label: &str) -> bool {
        let r = w.submit(c);
        seen.push(format!(
            "{label}: {}",
            match &r {
                Ok(_) => "built".to_string(),
                Err(e) => format!("refused ({e})"),
            }
        ));
        r.is_ok()
    }
    let z = !attempt(
        &mut seen,
        &mut old,
        Command::SetCrossing {
            crossing: xing,
            kind: CrossingKind::Zebra,
        },
        "zebra crossing",
    );
    let p = !attempt(
        &mut seen,
        &mut old,
        Command::SetCrossing {
            crossing: xing,
            kind: CrossingKind::Signal,
        },
        "signal crossing",
    );
    let g = !attempt(
        &mut seen,
        &mut old,
        Command::SetApproachSign {
            approach: appr,
            sign: Sign::GiveWay,
        },
        "Give Way sign",
    );
    let pv = old.preview_building("ec.surgery", PosMm::new(150_000, 30_000, 0), 0);
    let s = !pv.ok && pv.reason.as_deref().is_some_and(|r| r.contains("1948"));
    seen.push(format!(
        "GP surgery (preview): {}",
        pv.reason.clone().unwrap_or("allowed".into())
    ));
    old.calendar.mode = EraMode::Relaxed;
    let rz = attempt(
        &mut seen,
        &mut old,
        Command::SetCrossing {
            crossing: xing,
            kind: CrossingKind::Zebra,
        },
        "zebra crossing, relaxed",
    );
    old.calendar.mode = EraMode::Historical;
    let l = attempt(
        &mut seen,
        &mut old,
        Command::SetJunctionLights {
            junction: jn,
            on: true,
        },
        "traffic lights",
    );
    checks.push(check(
        "Nothing is built before its time in historical mode; relaxed mode allows it",
        z && p && g && s && l && rz,
        format!("In a test year of 1940: {}", seen.join("; ")),
    ));

    // ---- 13. save, load, determinism
    let (_, again) = run_2016(false);
    let (_, halfway) = run_2016(true);
    let saved = w16.save_string();
    checks.push(check(
        "Deterministic, the same through a save half way, and the calendar is saved",
        w16.state_hash() == again.state_hash()
            && w16.state_hash() == halfway.state_hash()
            && saved.contains("calendar")
            && World::load_string(&saved)
                .map(|x| x.calendar == w16.calendar)
                .unwrap_or(false),
        format!(
            "the 2016 village to 2027 twice from scratch, and once saved and loaded in 2021: {:016x} each time; the calendar chunk loads back as saved",
            w16.state_hash()
        ),
    ));

    ErasReport {
        checks,
        years,
        refusals,
        panel_1995,
        hash_2016: w16.state_hash(),
    }
}

pub fn markdown(rep: &ErasReport, build: &str, wall: &str) -> String {
    let mut md = String::new();
    md.push_str(&format!(
        "# Section 27: calendar years, eras and money of the day ({ERAS_NAME} v{ERAS_VERSION})\n\n"
    ));
    md.push_str(&format!("Build: {build}. Wall time: {wall}.\n\n"));
    md.push_str("Heritage part 2 (SYS-15 schema, G1 decision 1). A world can be given a calendar: villager year 1 becomes a year of the common era, each year falls in one of the PRD's eras, every definition carries the first year it existed, and prices read in the money of the year by the ONS consumer prices index while the books stay in 2026 pence. Run it: `cargo run --release -p ec_headless -- eras`.\n\n");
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
    md.push_str("\n## The eras\n\n| Era | From | Source |\n|---|---|---|\n");
    for e in ERAS.iter() {
        md.push_str(&format!("| {} | {} | {} |\n", e.name, e.from, e.source));
    }
    md.push_str("\n## Definitions and the first year of each\n\n| Id | Name | From | Runs the village | Why |\n|---|---|---|---|---|\n");
    for d in definitions() {
        md.push_str(&format!(
            "| `{}` | {} | {} | {} | {} |\n",
            d.id,
            d.name,
            d.from,
            if d.required { "yes" } else { "" },
            d.note
        ));
    }
    md.push_str("\n## The 2016 village, year by year\n\nNoon on the first day of each villager year. The books keep the shop's price in 2026 pence; the panel shows it in the money of the year.\n\n| Date | Era | CPI (2015=100) | Price in the books | Price shown |\n|---|---|---|---|---|\n");
    for r in &rep.years {
        md.push_str(&format!(
            "| {} | {} | {:.1} | {} | {} |\n",
            r.date,
            r.era,
            r.cpi_x10 as f64 / 10.0,
            money(r.price_p),
            r.shown
        ));
    }
    md.push_str("\n## The 1995 village's calendar panel\n\n");
    for l in &rep.panel_1995 {
        md.push_str(&format!("> {l}\n>\n"));
    }
    md.push_str("\n## Setting the calendar\n\n");
    for (k, v) in &rep.refusals {
        md.push_str(&format!("- {k}: {v}\n"));
    }
    md.push_str(&format!(
        "\nState hash of the 2016 village in 2027: `{:016x}`.\n",
        rep.hash_2016
    ));
    md.push_str("\n## Limits\n\n- One index for everything: wages, rents, fares and prices all move with the consumer prices index, so a 2016 wage buys what a 2026 wage buys. Real wages, house prices and the relative prices of an era come with historical content.\n- Savings keep their value: the books are in 2026 pence, so money held from year to year never loses value to inflation.\n- No prices before 1988 (the ONS consumer prices index starts then), so no earlier start, and no pounds, shillings and pence yet.\n- Every building and institution is today's, even in a relaxed 1995 village; the panel says so.\n- Era lock holds what can be built at the year it was locked; with today's content nothing new has arrived since 2016, so it does not change anything yet.\n");
    md
}
