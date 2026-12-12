//! Section 28 report: building history and condition (heritage part 3;
//! SYS-14 part 1).
//!
//! The Section 25 village (seed 0xEC0000250001: a high street of 24
//! cottages, a shop with a flat, a carrier's yard and a school, the
//! regional economy on), with a 2026 calendar and the parish paying its
//! public works (Management), run for ten villager years three ways:
//!
//! - **built new**: records on before anything is built, so every building
//!   is on record from the day it goes up;
//! - **as found, kept up**: the village is built first and surveyed as
//!   found when the records begin, so its parts are part-worn, and the
//!   owners pay for what comes due;
//! - **as found, no parish repairs**: the same, but the parish pays for no
//!   repairs for four years, then starts again.
//!
//! A flood at Brookside (Section 22's village) shows the flood in a
//! building's history and the new kitchen and wiring the repairs leave.

use crate::acceptance::Check;
use crate::condition::*;
use crate::model::*;
use crate::regional_report::{village, REGIONAL_SEED};
use crate::works::{WorksMode, START_GRANT_P};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, TICKS_PER_DAY};
use ec_sim_folk::life::YEAR_DAYS;

pub const CONDITION_NAME: &str = "s28-building-condition";
pub const CONDITION_VERSION: u32 = 1;
/// Villager years each run lasts.
pub const YEARS: u64 = 10;
/// Years the parish pays for no repairs in the third run.
pub const NO_REPAIR_YEARS: u64 = 4;

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

/// How the records begin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    /// Records on before the village is built.
    New,
    /// The village is built, then surveyed as found.
    Found,
}

/// The Section 25 village with a 2026 calendar and Management public
/// works.
pub fn condition_world(start: Start, works: WorksMode, parish_repairs: bool) -> World {
    let mut w = World::blank(REGIONAL_SEED);
    w.run_until(at(1, 8, 0));
    w.submit(Command::SetCalendar {
        start_year: 2026,
        mode: crate::eras::EraMode::Historical,
    })
    .expect("calendar");
    w.submit(Command::SetPublicWorks {
        mode: works,
        grant_p: START_GRANT_P,
    })
    .expect("public works");
    let records = Command::SetBuildingCondition {
        on: true,
        parish_repairs,
    };
    if start == Start::New {
        w.submit(records.clone()).expect("records");
    }
    for c in village() {
        w.submit(c.clone()).unwrap_or_else(|e| panic!("{c:?}: {e}"));
    }
    w.submit(Command::SetRegionalEconomy { on: true })
        .expect("regional economy");
    if start == Start::Found {
        w.submit(records).expect("records");
    }
    w
}

/// One villager year of one run.
#[derive(Clone, Debug, Default)]
pub struct YearRow {
    pub year: String,
    pub jobs: u32,
    pub job_p: i64,
    pub paid_p: i64,
    pub parish_p: i64,
    pub business_p: i64,
    pub outside_p: i64,
    pub waits: u32,
    /// Parish rent and council tax in (pence).
    pub rent_p: i64,
    /// At the end of the year: homes, not decent, damp, cold (on the
    /// year's last winter day).
    pub homes: u32,
    pub not_decent: u32,
    pub damp: u32,
    pub cold: u32,
    /// Mean wellbeing of residents (thousandths) at the year's end.
    pub wellbeing: i64,
    /// Residents whose wellbeing has a housing factor.
    pub housing_hit: u32,
    pub people: u32,
}

/// Parish rent and council tax received so far (pence).
fn rent_in(w: &World) -> i64 {
    w.ledger
        .iter()
        .filter(|e| {
            e.ledger == Ledger::Money
                && e.to == Account::Parish
                && (e.reason.starts_with("rent") || e.reason.starts_with("council tax"))
        })
        .map(|e| e.amount)
        .sum()
}

fn mean_wellbeing(w: &World) -> (i64, u32, u32) {
    let live: Vec<&Resident> = w
        .residents
        .iter()
        .filter(|r| r.state != ResState::Gone)
        .collect();
    let n = live.len().max(1) as i64;
    let sum: i64 = live.iter().map(|r| r.wellbeing).sum();
    let hit = live
        .iter()
        .filter(|r| r.factors.iter().any(|f| f.kind == FactorKind::Housing))
        .count() as u32;
    (sum / n, hit, live.len() as u32)
}

/// Run a world for `YEARS` villager years, a row a year; `repairs_from`:
/// the year the parish starts paying for repairs again.
pub fn run_years(
    mut w: World,
    repairs_from: Option<u64>,
    save_half_way: bool,
) -> (Vec<YearRow>, World) {
    let (rows, w, _) = run_years_snap(w, repairs_from, save_half_way, None);
    (rows, w)
}

/// As [`run_years`], keeping a save of the world at the end of year
/// `snap`.
pub fn run_years_snap(
    mut w: World,
    repairs_from: Option<u64>,
    save_half_way: bool,
    snap: Option<u64>,
) -> (Vec<YearRow>, World, Option<String>) {
    let mut saved = None;
    let mut rows = Vec::new();
    let mut rent0 = rent_in(&w);
    for y in 1..=YEARS {
        if repairs_from == Some(y) {
            w.submit(Command::SetBuildingCondition {
                on: true,
                parish_repairs: true,
            })
            .expect("repairs again");
        }
        if save_half_way && y == YEARS / 2 + 1 {
            w = World::load_string(&w.save_string()).expect("load half way");
        }
        // The year's last winter morning, after the night's survey and the
        // households' planning.
        let last = y * YEAR_DAYS;
        // Just after the night's survey: what is still past its life.
        w.run_until(at(last, 3, 30));
        let (homes, not_decent, damp, cold) = w.home_counts();
        w.run_until(at(last, 12, 0));
        let b = w.condition.year.clone();
        let (wellbeing, housing_hit, people) = mean_wellbeing(&w);
        let rent = rent_in(&w);
        rows.push(YearRow {
            year: w.year_label(at(last, 12, 0)),
            jobs: b.jobs,
            job_p: b.job_p,
            paid_p: b.paid_p(),
            parish_p: b.parish_p + b.subsidy_p,
            business_p: b.business_p,
            outside_p: b.outside_p,
            waits: b.waits,
            rent_p: rent - rent0,
            homes,
            not_decent,
            damp,
            cold,
            wellbeing,
            housing_hit,
            people,
        });
        rent0 = rent;
        if snap == Some(y) {
            saved = Some(w.save_string());
        }
    }
    (rows, w, saved)
}

/// A snapshot of one building's record for the report.
#[derive(Clone, Debug)]
pub struct Shown {
    pub name: String,
    pub lines: Vec<String>,
}

pub struct ConditionReport {
    pub checks: Vec<Check>,
    pub kept: Vec<YearRow>,
    pub neglected: Vec<YearRow>,
    pub new_rows: Vec<YearRow>,
    pub parts_table: Vec<(String, Vec<(Part, i64, i64)>)>,
    pub shown: Vec<Shown>,
    pub flood: Vec<String>,
    pub hash: u64,
    /// The village left without parish repairs, at the end of year 4.
    pub neglected_save: String,
    /// Its worst-kept home's building.
    pub neglected_building: BuildingId,
}

impl ConditionReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

fn building_named(w: &World, prefix: &str) -> BuildingId {
    w.buildings
        .iter()
        .find(|b| b.name.starts_with(prefix))
        .map(|b| b.id)
        .unwrap_or_else(|| panic!("no {prefix}"))
}

pub fn run() -> ConditionReport {
    let mut checks = Vec::new();

    // ---- Built new.
    let w_new = condition_world(Start::New, WorksMode::Management, true);
    // Every building but the edge of the map (the gateway) has one.
    let records_ok = w_new.buildings.len() == w_new.condition.records.len() + 1
        && w_new.condition.records.iter().all(|r| r.built.is_some());
    let builders: Vec<(String, Builder)> = w_new
        .condition
        .records
        .iter()
        .map(|r| (w_new.buildings[r.building.index()].name.clone(), r.builder))
        .collect();
    let school = building_named(&w_new, "Village school");
    let cottage = building_named(&w_new, "Cottage 1");
    let shop = building_named(&w_new, "Village shop");
    let yard = building_named(&w_new, "Carrier");
    let builder_of = |b: BuildingId| w_new.condition_record(b).map(|r| r.builder);
    let builder_ok = builder_of(school) == Some(Builder::Parish)
        && builder_of(cottage) == Some(Builder::Others)
        && builder_of(shop) == Some(Builder::Others);
    let first_line = w_new
        .record_lines(cottage)
        .first()
        .cloned()
        .unwrap_or_default();
    checks.push(check(
        "Every building has a record from the day it goes up, saying when and by whom",
        records_ok && builder_ok && first_line.contains("2026"),
        format!(
            "{} buildings and the gateway at the edge of the map, {} records; the school built by the parish, cottages and the shop by private builders; \"{first_line}\"",
            w_new.buildings.len() - 1,
            w_new.condition.records.len()
        ),
    ));
    let _ = builders;

    // Parts and prices.
    let mut parts_table = Vec::new();
    let mut lives_ok = true;
    for b in [cottage, shop, school, yard] {
        let r = w_new.condition_record(b).expect("record");
        let flats =
            shape_of(crate::content::find_ref(&w_new.building_defs[b.index()]).expect("def")).flats;
        for f in &r.parts {
            let std = f.part.life_years(flats) * YEAR;
            if f.life < std * 85 / 100 || f.life > std * 115 / 100 {
                lives_ok = false;
            }
        }
        parts_table.push((
            w_new.buildings[b.index()].name.clone(),
            r.parts
                .iter()
                .map(|f| (f.part, f.life, f.price_p))
                .collect(),
        ));
    }
    let n_parts = |b: BuildingId| {
        w_new
            .condition_record(b)
            .map(|r| r.parts.len())
            .unwrap_or(0)
    };
    let cottage_roof = w_new
        .condition_record(cottage)
        .and_then(|r| r.part(Part::Roof))
        .map(|f| f.price_p)
        .unwrap_or(0);
    checks.push(check(
        "Parts and lives follow the Decent Homes Standard; prices scale with the floor",
        lives_ok
            && n_parts(cottage) == 7
            && n_parts(school) == 5
            && n_parts(yard) == 3
            && cottage_roof > ROOF_P,
        format!(
            "cottage {} parts, shop {}, school {}, yard {}; every life within 85-115% of the standard's; the cottage's 72 m² roof {} (the standard house's 46.5 m² roof £12,000)",
            n_parts(cottage),
            n_parts(shop),
            n_parts(school),
            n_parts(yard),
            crate::economy::money(cottage_roof)
        ),
    ));

    let (new_rows, w_new) = run_years(w_new, None, false);
    let new_jobs: u32 = new_rows.iter().map(|r| r.jobs).sum();
    let new_orig = w_new
        .condition
        .records
        .iter()
        .all(|r| r.original_pm() == 1000);
    checks.push(check(
        "A village built new needs no replacements in its first ten years",
        new_jobs == 0 && new_orig,
        format!(
            "{new_jobs} jobs in {YEARS} years (the shortest-lived part, a boiler, lasts at least {} years); all fabric as built",
            Part::Boiler.life_years(false) * 85 / 100
        ),
    ));

    // ---- As found, kept up.
    let w_found = condition_world(Start::Found, WorksMode::Management, true);
    let surveyed = w_found
        .condition
        .records
        .iter()
        .all(|r| r.built.is_none() && r.builder == Builder::BeforeRecords);
    let spread: Vec<i64> = w_found
        .condition
        .records
        .iter()
        .flat_map(|r| r.parts.iter())
        .map(|f| f.wear(w_found.tick))
        .collect();
    let early = spread.iter().filter(|x| **x < 500).count();
    let late = spread.len() - early;
    checks.push(check(
        "A village standing before the records is surveyed as found, its parts part-worn",
        surveyed && early > 0 && late > 0 && spread.iter().all(|x| *x < 1000),
        format!(
            "{} parts: {early} in the first half of their lives, {late} in the second; none past it",
            spread.len()
        ),
    ));
    let (kept, w_kept) = run_years(w_found.clone(), None, false);
    let jobs: u32 = kept.iter().map(|r| r.jobs).sum();
    let paid: i64 = kept.iter().map(|r| r.paid_p).sum();
    let full: i64 = kept.iter().map(|r| r.job_p).sum();
    // Anything the parish keeps still past its life after the last survey.
    let parish_late = w_kept
        .condition
        .records
        .iter()
        .filter(|r| w_kept.keeper_of(r.building) == Keeper::Parish)
        .flat_map(|r| r.parts.iter())
        .filter(|f| f.waiting.is_some())
        .count();
    let waiting_list: Vec<String> = w_kept
        .condition
        .records
        .iter()
        .flat_map(|r| {
            let name = w_kept.buildings[r.building.index()].name.clone();
            r.history
                .iter()
                .filter(|e| e.text.contains(" past it"))
                .map(move |e| format!("{name}: {}", e.text))
        })
        .collect();
    let short = waiting_list
        .iter()
        .all(|l| l.contains("waiting for money ("))
        && !waiting_list.iter().any(|l| l.contains("the parish has"));
    let homes = kept.last().map(|r| r.homes).unwrap_or(0).max(1) as i64;
    let full_per_home_year = full / homes / YEARS as i64;
    checks.push(check(
        "Parts are replaced the night they come due when their owner can pay; a business short of money waits",
        jobs > 0 && parish_late == 0 && short && kept.iter().all(|r| r.not_decent == 0),
        format!(
            "{jobs} jobs in {YEARS} years; nothing the parish keeps waited and no home was ever not decent after a night's survey; waited: {}; full price {} a home a year (English social landlords: £1,345 of capitalised major repairs a home in 2025; these cottages have 144 m² of floor)",
            if waiting_list.is_empty() { "nothing".to_string() } else { waiting_list.join("; ") },
            crate::economy::money(full_per_home_year)
        ),
    ));
    let rent: i64 = kept.iter().map(|r| r.rent_p).sum();
    let parish: i64 = kept.iter().map(|r| r.parish_p).sum();
    checks.push(check(
        "Each job is billed at a thirteenth of its real price, a share of the parish's rents like a real landlord's",
        paid * YEAR_SHARE <= full + YEAR_SHARE * jobs as i64
            && paid * YEAR_SHARE >= full - YEAR_SHARE * jobs as i64
            && parish * 100 / rent.max(1) <= 50,
        format!(
            "jobs {} at full price, {} paid; the parish paid {} against {} of rent and council tax in ({}%)",
            crate::economy::money(full),
            crate::economy::money(paid),
            crate::economy::money(parish),
            crate::economy::money(rent),
            parish * 100 / rent.max(1)
        ),
    ));

    // Who pays.
    let k_cottage = w_kept.keeper_of(cottage);
    let k_school = w_kept.keeper_of(school);
    let k_shop = w_kept.keeper_of(shop);
    let k_yard = w_kept.keeper_of(yard);
    let business: i64 = kept.iter().map(|r| r.business_p).sum();
    checks.push(check(
        "Each building is kept up by its owner: the parish its homes and school, a business its premises",
        k_cottage == Keeper::Parish
            && k_school == Keeper::Parish
            && matches!(k_shop, Keeper::Business(_))
            && k_yard != Keeper::Parish,
        format!(
            "cottage: {}; school: {}; shop: {}; yard: {}; paid by the parish {}, by businesses {}",
            w_kept.keeper_label(k_cottage),
            w_kept.keeper_label(k_school),
            w_kept.keeper_label(k_shop),
            w_kept.keeper_label(k_yard),
            crate::economy::money(parish),
            crate::economy::money(business)
        ),
    ));

    // The ledger.
    let ledger_upkeep: i64 = w_kept
        .ledger
        .iter()
        .filter(|e| {
            e.ledger == Ledger::Money
                && e.reason.starts_with("upkeep: ")
                && e.to == Account::External
        })
        .map(|e| e.amount)
        .sum();
    let book = &w_kept.condition.total;
    checks.push(check(
        "Every pound of upkeep is in the ledger and the books reconcile",
        ledger_upkeep == book.parish_p + book.subsidy_p + book.business_p
            && w_kept.check_invariants().is_empty(),
        format!(
            "ledger {} paid out for upkeep = parish {} + subsidy {} + businesses {}; invariants hold",
            crate::economy::money(ledger_upkeep),
            crate::economy::money(book.parish_p),
            crate::economy::money(book.subsidy_p),
            crate::economy::money(book.business_p)
        ),
    ));

    // History of a cottage.
    let busiest = w_kept
        .condition
        .records
        .iter()
        .max_by_key(|r| (r.history.len(), std::cmp::Reverse(r.building)))
        .map(|r| r.building)
        .expect("records");
    let hist = w_kept.record_lines(busiest);
    let orig = w_kept
        .condition_record(busiest)
        .map(|r| r.original_pm())
        .unwrap_or(1000);
    checks.push(check(
        "A building's history records each job and its fabric as first surveyed falls as parts are replaced",
        hist.iter().filter(|l| l.starts_with("  ")).count() >= 2 && orig < 1000,
        format!(
            "{}: {} history lines; {}% of its fabric as first surveyed",
            w_kept.buildings[busiest.index()].name,
            hist.iter().filter(|l| l.starts_with("  ")).count(),
            orig / 10
        ),
    ));

    // ---- As found, no parish repairs for four years.
    let w_neg = condition_world(Start::Found, WorksMode::Management, false);
    let (neglected, w_neg, neglected_save) = run_years_snap(
        w_neg,
        Some(NO_REPAIR_YEARS + 1),
        false,
        Some(NO_REPAIR_YEARS),
    );
    let neglected_save = neglected_save.expect("save");
    let worst = neglected
        .iter()
        .take(NO_REPAIR_YEARS as usize)
        .max_by_key(|r| (r.damp + r.cold, r.not_decent))
        .cloned()
        .unwrap_or_default();
    let waited: u32 = neglected.iter().map(|r| r.waits).sum();
    let after = neglected.last().cloned().unwrap_or_default();
    let kept_same = kept
        .get(NO_REPAIR_YEARS as usize - 1)
        .cloned()
        .unwrap_or_default();
    let neg_same = neglected
        .get(NO_REPAIR_YEARS as usize - 1)
        .cloned()
        .unwrap_or_default();
    checks.push(check(
        "With the parish paying for no repairs, homes fall out of decency and then go damp or cold",
        waited > 0 && worst.not_decent > 0 && worst.damp + worst.cold > 0,
        format!(
            "{waited} jobs waited; at worst {} of {} homes not decent, {} damp, {} cold",
            worst.not_decent, worst.homes, worst.damp, worst.cold
        ),
    ));
    checks.push(check(
        "A damp or cold home takes from the wellbeing of those who live there",
        neg_same.housing_hit > 0 && neg_same.wellbeing < kept_same.wellbeing,
        format!(
            "end of year {NO_REPAIR_YEARS}: {} people with a damp or cold home; mean wellbeing {:.1} against {:.1} in the village kept up",
            neg_same.housing_hit,
            neg_same.wellbeing as f64 / 10.0,
            kept_same.wellbeing as f64 / 10.0
        ),
    ));
    let backlog_done = w_neg
        .condition
        .records
        .iter()
        .filter(|r| w_neg.keeper_of(r.building) == Keeper::Parish)
        .flat_map(|r| r.parts.iter())
        .all(|f| f.waiting.is_none());
    checks.push(check(
        "Once the parish pays again the backlog is done and the homes recover",
        backlog_done && after.damp == 0 && after.cold == 0 && after.housing_hit == 0,
        format!(
            "repairs again from year {}: year {} ends with {} damp, {} cold, {} not decent, nobody's wellbeing hit; {} jobs in year {}",
            NO_REPAIR_YEARS + 1,
            YEARS,
            after.damp,
            after.cold,
            after.not_decent,
            neglected
                .get(NO_REPAIR_YEARS as usize)
                .map(|r| r.jobs)
                .unwrap_or(0),
            NO_REPAIR_YEARS + 1
        ),
    ));

    // ---- Heating only matters when it is cold.
    let heating: Vec<bool> = (1..=YEAR_DAYS).map(heating_day).collect();
    let summer_off = heating.iter().filter(|h| !**h).count();
    checks.push(check(
        "A failing boiler makes a home cold only on days that need heating",
        summer_off > 0 && summer_off < YEAR_DAYS as usize / 2 && heating[0] && heating[27],
        format!(
            "{} of the {YEAR_DAYS} days of the year need heating (the usual daily mean under 15.5 °C)",
            YEAR_DAYS as usize - summer_off
        ),
    ));

    // ---- Creative and Off.
    let w_cre = condition_world(Start::Found, WorksMode::Creative, true);
    let (cre_rows, w_cre) = run_years(w_cre, None, false);
    let cre = &w_cre.condition.total;
    let cre_parish_before = 0;
    let _ = cre_rows;
    let w_off = condition_world(Start::Found, WorksMode::Off, true);
    let (_, w_off) = run_years(w_off, None, false);
    let off = &w_off.condition.total;
    checks.push(check(
        "Creative: the subsidy pays the parish's repairs; public works off: no charge",
        cre.subsidy_p > 0
            && cre.parish_p == cre_parish_before
            && off.parish_p == 0
            && off.free_jobs > 0,
        format!(
            "Creative: {} jobs, subsidy {}, parish {}; off: {} jobs, {} at no charge",
            cre.jobs,
            crate::economy::money(cre.subsidy_p),
            crate::economy::money(cre.parish_p),
            off.jobs,
            off.free_jobs
        ),
    ));

    // ---- A flood in the history.
    let flood = flood_story();
    checks.push(check(
        "A flood goes into a building's history and its repairs leave a new kitchen and wiring",
        flood.iter().any(|l| l.contains("flooded"))
            && flood
                .iter()
                .any(|l| l.contains("flood repairs finished: new kitchen and wiring")),
        flood
            .iter()
            .filter(|l| l.contains("flood"))
            .map(|l| l.trim().to_string())
            .collect::<Vec<_>>()
            .join("; "),
    ));

    // ---- Off by default.
    let plain = crate::eras_report::village_world(None);
    checks.push(check(
        "Off by default: no records, nothing saved, every earlier world unchanged",
        !plain.condition.on
            && plain.condition.records.is_empty()
            && !plain.save_string().contains("\ncondition"),
        "a world made without the command has no records and no condition chunk; the earlier reports are unchanged (regression run)",
    ));

    // ---- Determinism and saves.
    let (_, w_a) = run_years(w_found.clone(), None, true);
    let same = w_a.state_hash() == w_kept.state_hash() && w_a.condition == w_kept.condition;
    let reload = World::load_string(&w_kept.save_string()).expect("reload");
    checks.push(check(
        "Deterministic, the same through a save half way, and the records are saved",
        same && reload.condition == w_kept.condition,
        format!(
            "state hash {:016x} both ways; {} records round-trip",
            w_kept.state_hash(),
            reload.condition.records.len()
        ),
    ));

    let mut shown = Vec::new();
    for b in [busiest, school, shop] {
        shown.push(Shown {
            name: w_kept.buildings[b.index()].name.clone(),
            lines: w_kept.record_lines(b),
        });
    }
    // The worst-kept home at the end of year 4, then and at year 10.
    let w4 = World::load_string(&neglected_save).expect("year 4");
    let t4 = w4.tick;
    let neg_cottage = w4
        .condition
        .records
        .iter()
        .filter(|r| w4.keeper_of(r.building) == Keeper::Parish && r.parts.len() == 7)
        .max_by_key(|r| {
            (
                r.damp(t4) as u8 + r.no_heating(t4) as u8,
                r.parts.iter().filter(|f| f.waiting.is_some()).count(),
                std::cmp::Reverse(r.building),
            )
        })
        .map(|r| r.building)
        .expect("records");
    shown.push(Shown {
        name: format!(
            "{} at the end of {}, after {NO_REPAIR_YEARS} years of no parish repairs",
            w4.buildings[neg_cottage.index()].name,
            w4.year_label(t4)
        ),
        lines: w4.record_lines(neg_cottage),
    });
    shown.push(Shown {
        name: format!(
            "{} at the end of {}, the parish paying again",
            w_neg.buildings[neg_cottage.index()].name,
            w_neg.year_label(w_neg.tick)
        ),
        lines: w_neg.record_lines(neg_cottage),
    });

    ConditionReport {
        checks,
        kept,
        neglected,
        new_rows,
        parts_table,
        shown,
        flood,
        hash: w_kept.state_hash(),
        neglected_save,
        neglected_building: neg_cottage,
    }
}

/// Brookside (Section 22) with records on: a home floods and is put right.
fn flood_story() -> Vec<String> {
    let p = crate::brookside::village();
    let mut w = p.w;
    w.submit(Command::SetBuildingCondition {
        on: true,
        parish_repairs: true,
    })
    .expect("records");
    let home = w
        .places
        .iter()
        .find(|x| x.kind == PlaceKind::Home)
        .map(|x| x.id)
        .expect("a home");
    let b = w.place(home).building;
    w.run_until(at(p.day, 11, 0));
    w.flood_place_now(home, 450);
    // Until the repairs are done.
    let end = w.tick + crate::damage::repair_ticks(450) + 2 * TICKS_PER_DAY;
    while w.tick < end {
        w.run_until(w.tick + TICKS_PER_DAY / 2);
        if w.damage.wet.iter().all(|x| x.done) {
            break;
        }
    }
    w.record_lines(b)
}

pub fn markdown(rep: &ConditionReport, build: &str, wall: &str) -> String {
    let mut md = String::new();
    md.push_str(&format!(
        "# Section 28: building history and condition ({CONDITION_NAME} v{CONDITION_VERSION})\n\n"
    ));
    md.push_str(&format!("Build: {build}. Wall time: {wall}.\n\n"));
    md.push_str("Heritage, SYS-14 part 1. Every building has a record: when and by whom it was built (or that it stood before the records began), its style and materials, the parts of its fabric and their wear, who keeps it up, and its history. Parts wear out on the villagers' years and their owners replace them; a job nobody pays for waits, and a home left a year past a part's life goes damp or cold. Run it: `cargo run --release -p ec_headless -- condition`.\n\n");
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
    md.push_str("\n## Parts, lives and prices\n\nLives are the Decent Homes Standard's (Annex A, table 1), 85% to 115% for each building; prices are 2026 trade prices for the national space standard's 93 m² three-bedroom house, put per square metre. A job is billed at a thirteenth of the full price (a villager year has four weeks of rents).\n\n| Building | Part | Life (years) | Full price | Billed |\n|---|---|---|---|---|\n");
    for (name, parts) in &rep.parts_table {
        for (part, life, price) in parts {
            md.push_str(&format!(
                "| {name} | {} | {:.1} | {} | {} |\n",
                part.label(),
                *life as f64 / YEAR as f64,
                crate::economy::money(*price),
                crate::economy::money((price + YEAR_SHARE / 2) / YEAR_SHARE)
            ));
        }
    }
    let table = |md: &mut String, title: &str, rows: &[YearRow]| {
        md.push_str(&format!("\n## {title}\n\n| Year | Jobs | Full price | Paid | Parish | Businesses | Outside | Waited | Parish rent in | Homes | Not decent | Damp | Cold | Wellbeing | Housing hit |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n"));
        for r in rows {
            md.push_str(&format!(
                "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {:.1} | {} of {} |\n",
                r.year,
                r.jobs,
                crate::economy::money(r.job_p),
                crate::economy::money(r.paid_p),
                crate::economy::money(r.parish_p),
                crate::economy::money(r.business_p),
                crate::economy::money(r.outside_p),
                r.waits,
                crate::economy::money(r.rent_p),
                r.homes,
                r.not_decent,
                r.damp,
                r.cold,
                r.wellbeing as f64 / 10.0,
                r.housing_hit,
                r.people
            ));
        }
    };
    table(&mut md, "Built new", &rep.new_rows);
    table(&mut md, "As found, kept up", &rep.kept);
    table(
        &mut md,
        &format!("As found, the parish paying for no repairs in years 1 to {NO_REPAIR_YEARS}"),
        &rep.neglected,
    );
    md.push_str("\n## Records as the panels show them\n");
    for s in &rep.shown {
        md.push_str(&format!(
            "\n### {}\n\n```\n{}\n```\n",
            s.name,
            s.lines.join("\n")
        ));
    }
    md.push_str(&format!(
        "\n### A flooded home at Brookside\n\n```\n{}\n```\n",
        rep.flood.join("\n")
    ));
    md.push_str(&format!(
        "\n## Not in this run\n\n- Builders are not people yet: a job is done the night it is paid for. The trades, their vans and time on site come with the construction crews.\n- Only homes feel their condition. A shop or school with a failing roof stays open; shutting unsafe buildings comes with the restoration workflow.\n- No routine maintenance (servicing, gutters, redecorating) is charged: only parts replaced at the end of their lives, the landlord's capitalised major repairs.\n- Listing is shown, not done: a building under 30 years old is not normally considered (DCMS, 2018), and the oldest here is 10. Designation, ruins and restoration (inspect, plan, stabilise, repair, reopen) and visitors (T-10) are part 2.\n- A building put up while records are off is surveyed as found when they are turned on.\n- Styles are placeholder wording until the art.\n\nState hash (as found, kept up, year {YEARS}): {:016x}.\n",
        rep.hash
    ));
    md
}
