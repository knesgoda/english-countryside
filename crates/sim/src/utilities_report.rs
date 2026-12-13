//! Section 45 report: water, sewers, power, gas and broadband in both
//! reference worlds (T-22 G2 part 1; SYS-07).
//!
//! The paired village and dense district (`crate::paired`) have their
//! utilities turned on and are checked as built: every building that needs
//! a supply is on all five mains from the county, a shop and the homes over
//! it share one connection, and demand is within supply. Then, in the
//! village: a water main bursts on the street of the shop with a flat over
//! it at 09:00 on a weekday, and is followed until mended (and saved and
//! reloaded half way); the same burst while the county road is shut for a
//! day, so the crew waits at the boundary and the Guaranteed Standards pay;
//! a power fault on a winter evening that the crew cannot reach for hours,
//! leaving homes cold; a week of bills; and ten villager years of faults
//! drawn from the industry's rates. In the dense district: a power fault
//! before dawn that shuts a school for the day, against a twin without it.

use crate::acceptance::Check;
use crate::model::*;
use crate::paired::{self, Paired};
use crate::utilities::*;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, day_of, fmt_tick, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::Tick;
use ec_sim_economy::ledger::Account;
use ec_sim_folk::people::{FactorKind, ResState};
use ec_sim_geography::graph::EdgeKind;

pub const UTIL_NAME: &str = "t22-utilities";
pub const UTIL_VERSION: u32 = 1;
/// Villager years of drawn faults in the village.
pub const YEARS: u64 = 10;

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

fn pounds(p: i64) -> String {
    format!("£{}.{:02}", p / 100, (p % 100).abs())
}

/// A paired world with utilities on.
pub fn with_utilities(mut p: Paired) -> Paired {
    p.w.submit(Command::SetUtilities { on: true })
        .expect("utilities on");
    p
}

/// The longest a burst can leave anyone without water with the roads open,
/// in minutes: told, getting going, the county road, half an hour on the
/// village roads, and the longest repair.
pub const LONGEST_WATER_CUT_MIN: i64 =
    ((WATER_TOLD + WATER_MOBILISE + crate::transport::REGION_LEG) / TICKS_PER_MINUTE) as i64
        + 30
        + WATER_FIX_LONG_MIN.1;

/// The street a building's supply comes from (its first street edge).
pub fn street_of(w: &World, b: BuildingId) -> Option<EdgeId> {
    let net = w.utility_network();
    let s = net.service[b.index()]?;
    w.graph.adjacency[s.index()]
        .iter()
        .copied()
        .filter(|e| w.graph.edge(*e).kind == EdgeKind::Street && !w.graph.edge(*e).removed)
        .min()
}

/// The cable section that feeds a building's power.
pub fn feeder_of(w: &World, b: BuildingId) -> Option<EdgeId> {
    let net = w.utility_network();
    let s = net.service[b.index()]?;
    net.parent[s.index()]
}

/// One reference world as built.
#[derive(Clone, Debug, Default)]
pub struct Built {
    pub name: String,
    pub buildings: usize,
    pub consumers: usize,
    pub served: usize,
    pub unserved: usize,
    pub main_km: f64,
    pub peak_kw: i64,
    pub rating_kw: i64,
    pub water_m3: f64,
    pub sewage_m3: f64,
    pub people: usize,
    /// The shop with homes over it: (places, distinct connections).
    pub shop_places: usize,
    pub shop_connections: usize,
    pub edges_before: usize,
    pub edges_after: usize,
}

pub fn built(p: &Paired) -> Built {
    let edges_before = p.w.graph.edges.len();
    let p = with_utilities(p.clone());
    let w = &p.w;
    let net = w.utility_network();
    let consumers = net.consumer.iter().filter(|x| **x).count();
    let unserved = net.unserved.iter().filter(|x| **x).count();
    let shop_place = w.shops[p.shop.index()].place;
    let mut places = vec![shop_place];
    places.extend(p.homes_above.iter().copied());
    let mut conns: Vec<Option<NodeId>> = places
        .iter()
        .map(|pl| net.service[w.place(*pl).building.index()])
        .collect();
    conns.sort();
    conns.dedup();
    let (water, sewage) = w.water_demand_l();
    Built {
        name: p.name.into(),
        buildings: w.buildings.len(),
        consumers,
        served: consumers - unserved,
        unserved,
        main_km: net.main_mm as f64 / 1e6,
        peak_kw: w.power_demand_kw(),
        rating_kw: w.power_rating_kw(),
        water_m3: water as f64 / 1e3,
        sewage_m3: sewage as f64 / 1e3,
        people: w.households.iter().map(|h| h.members.len()).sum(),
        shop_places: places.len(),
        shop_connections: conns.iter().filter(|c| c.is_some()).count(),
        edges_before,
        edges_after: w.graph.edges.len(),
    }
}

/// A fault followed to its end.
#[derive(Clone, Debug, Default)]
pub struct Followed {
    pub what: String,
    pub street: String,
    pub cut: usize,
    pub shop_cut: bool,
    pub shut_after: bool,
    pub shut_why: String,
    pub turned_away: usize,
    pub off_elsewhere: usize,
    pub broke: Tick,
    pub told: Tick,
    pub at_boundary: Tick,
    pub waited: String,
    pub on_site: Tick,
    pub closed_while_mending: bool,
    pub repair_label: String,
    pub fixed: Tick,
    pub reopened: bool,
    pub open_after: bool,
    pub sales_after: u64,
    pub payments: u32,
    pub paid_p: i64,
    pub ledger_p: i64,
    pub ledger_n: usize,
    pub expected_p: i64,
    pub hash: u64,
}

/// Break `u` on the street of the shop with a flat over it at `t`, and
/// follow it until mended and for a day after, to see the shop selling
/// again (its keepers are sent home while it is shut; since Section 65
/// they go home once the dug-up street opens, rather than staying where
/// it stranded them, so the shop sells again later than it used to).
pub fn follow(mut p: Paired, u: Utility, t: Tick, shut_road_hours: u32) -> (Followed, World) {
    let w = &mut p.w;
    w.run_until(t);
    if shut_road_hours > 0 {
        w.submit(Command::SetGateways { on: true })
            .expect("gateways");
        w.submit(Command::ShutCountyRoad {
            hours: shut_road_hours,
        })
        .expect("shut the county road");
    }
    let shop = w.shops[p.shop.index()].place;
    let b = w.place(shop).building;
    let e = street_of(w, b).expect("the shop's street");
    w.submit(Command::BreakMain {
        utility: u,
        edge: e,
    })
    .expect("break the main");
    let id = w.utilities.faults.len() as u32 - 1;
    let fault = w.utilities.faults[id as usize].clone();
    let mut f = Followed {
        what: u.fault_name().into(),
        street: w.graph.edge(e).label.clone(),
        cut: fault.cut.len(),
        shop_cut: fault.cut.binary_search(&b).is_ok(),
        shut_after: w.shut_now(shop),
        shut_why: w.shut_reason(shop).unwrap_or_default(),
        broke: fault.at,
        ..Default::default()
    };
    let sales0 = w.shops[p.shop.index()].sales_units;
    let ledger0 = w.ledger.len();
    let end = t + 3 * TICKS_PER_DAY;
    let mut fixed_seen = None;
    while w.tick < end {
        w.run_until(w.tick + MIN);
        let fl = &w.utilities.faults[id as usize];
        // Nobody else is without it.
        let off = w
            .buildings
            .iter()
            .filter(|x| w.supply_off(x.id, u) && fl.cut.binary_search(&x.id).is_err())
            .count();
        f.off_elsewhere = f.off_elsewhere.max(off);
        if f.waited.is_empty() && !fl.waiting.is_empty() {
            f.waited = fl.waiting.clone();
        }
        if fl.stage == crate::utilities::Stage::OnSite && f.repair_label.is_empty() {
            // The street is shut while it is dug up: by the crew's own
            // works, or under works already closing it.
            let by = w.graph.edge(e).closed_by;
            f.closed_while_mending = by.is_some();
            f.repair_label = match (fl.repair, by) {
                (Some(r), _) => w.repairs[r.index()].label.clone(),
                (None, Some(r)) => format!("dug under {}", w.repairs[r.index()].label),
                (None, None) => "(street left open)".into(),
            };
        }
        if fixed_seen.is_none() && !fl.open() {
            fixed_seen = Some(w.tick);
            f.open_after = !w.shut_now(shop);
            f.reopened = w.graph.edge(e).closed_by.is_none();
        }
        if fixed_seen.is_some_and(|x| w.tick >= x + 24 * HOUR) {
            break;
        }
    }
    let fl = w.utilities.faults[id as usize].clone();
    f.told = fl.told;
    f.at_boundary = fl.at_boundary.unwrap_or(0);
    f.on_site = fl.on_site.unwrap_or(0);
    f.fixed = fl.fixed.unwrap_or(0);
    f.payments = fl.payments;
    f.paid_p = fl.paid_p;
    f.sales_after = w.shops[p.shop.index()].sales_units - sales0;
    f.turned_away = w
        .residents
        .iter()
        .flat_map(|r| r.exceptions.iter())
        .filter(|(x, n)| *x >= t && n.contains("is shut: no "))
        .count();
    let why = match u {
        Utility::Water => "water supply guarantee",
        _ => "power supply guarantee",
    };
    let gs: Vec<_> = w.ledger[ledger0..]
        .iter()
        .filter(|l| l.reason == why)
        .collect();
    f.ledger_p = gs.iter().map(|l| l.amount).sum();
    f.ledger_n = gs.len();
    // What the cut households and businesses should have had.
    let off = fl.fixed.unwrap_or(w.tick).saturating_sub(fl.told);
    let net = w.utility_network();
    for b in &fl.cut {
        for pl in &net.places_of[b.index()] {
            let kind = w.place(*pl).kind;
            let paid_to = if kind == PlaceKind::Home {
                w.household_at(*pl).is_some()
            } else {
                w.business_at(*pl).is_some()
            };
            if paid_to {
                f.expected_p += guarantee_p(u, kind == PlaceKind::Home, off);
            }
        }
    }
    f.hash = w.state_hash();
    (f, p.w)
}

/// A burst followed, saved 45 minutes in, reloaded and run to the same
/// moment: the same world?
pub fn save_and_reload(p: &Paired, t: Tick) -> (bool, usize, u64, u64) {
    let mut a = p.clone();
    a.w.run_until(t);
    let shop = a.w.shops[a.shop.index()].place;
    let e = street_of(&a.w, a.w.place(shop).building).expect("street");
    a.w.submit(Command::BreakMain {
        utility: Utility::Water,
        edge: e,
    })
    .expect("break");
    let mut b = a.clone();
    a.w.run_until(t + 45 * MIN);
    let text = a.w.save_string();
    let mut loaded = World::load_string(&text).expect("load");
    let end = t + 12 * HOUR;
    loaded.run_until(end);
    b.w.run_until(end);
    let (x, y) = (loaded.state_hash(), b.w.state_hash());
    (x == y, text.len() / 1024, x, y)
}

/// Cold homes: a power fault at 18:00 on a heating day while the county
/// road is shut for three hours, against a twin without it.
#[derive(Clone, Debug, Default)]
pub struct Cold {
    pub day: u64,
    pub cut_homes: usize,
    pub off_min: i64,
    pub cold_households: usize,
    pub households_cut: usize,
    pub twin_cold: usize,
}

pub fn cold_evening(p: &Paired) -> Cold {
    let mut day = p.day;
    while !crate::condition::heating_day(day) {
        day += 1;
    }
    let t = at(day, 18, 0);
    // The fault: a feeding edge near the county end, so that it cuts many.
    let mut a = p.clone();
    a.w.run_until(t);
    let mut twin = a.clone();
    a.w.submit(Command::SetGateways { on: true })
        .expect("gateways");
    twin.w
        .submit(Command::SetGateways { on: true })
        .expect("gateways");
    a.w.submit(Command::ShutCountyRoad { hours: 3 })
        .expect("shut");
    let net = a.w.utility_network();
    let e = net
        .mains
        .iter()
        .copied()
        .max_by_key(|e| {
            let ed = a.w.graph.edge(*e);
            let child = if net.parent[ed.b.index()] == Some(*e) {
                ed.b
            } else if net.parent[ed.a.index()] == Some(*e) {
                ed.a
            } else {
                return (0, std::cmp::Reverse(*e));
            };
            // Most buildings fed through it, but not the whole village.
            let n = net.fed_through[child.index()];
            let all = net.consumer.iter().filter(|x| **x).count() as u32;
            (if n * 2 <= all { n } else { 0 }, std::cmp::Reverse(*e))
        })
        .expect("a main");
    a.w.submit(Command::BreakMain {
        utility: Utility::Power,
        edge: e,
    })
    .expect("break");
    let f = a.w.utilities.faults.last().unwrap().clone();
    let homes: Vec<PlaceId> = f
        .cut
        .iter()
        .flat_map(|b| net.places_of[b.index()].iter().copied())
        .filter(|pl| a.w.place(*pl).kind == PlaceKind::Home)
        .collect();
    let hh: Vec<HouseholdId> = homes.iter().filter_map(|h| a.w.household_at(*h)).collect();
    let end = at(day + 1, 12, 0);
    a.w.run_until(end);
    twin.w.run_until(end);
    let f = a.w.utilities.faults[f.id as usize].clone();
    let cold_in = |w: &World| {
        hh.iter()
            .filter(|h| {
                w.households[h.index()].members.iter().any(|m| {
                    w.resident(*m).factors.iter().any(|x| {
                        x.kind == FactorKind::Housing && x.score <= crate::condition::COLD_SCORE
                    })
                })
            })
            .count()
    };
    Cold {
        day,
        cut_homes: homes.len(),
        off_min: f.minutes_off(a.w.tick),
        cold_households: cold_in(&a.w),
        households_cut: hh.len(),
        twin_cold: cold_in(&twin.w),
    }
}

/// A school shut for the day: a power fault before dawn on the school's
/// feed in the dense district, against a twin without it.
#[derive(Clone, Debug, Default)]
pub struct School {
    pub name: String,
    pub pupils: usize,
    pub at_school: usize,
    pub twin_at_school: usize,
    pub fixed: Tick,
    pub next_day: usize,
}

pub fn school_shut(p: &Paired) -> School {
    let mut a = p.clone();
    let day = p.day;
    // Out in the small hours: still out when the head decides, back
    // before anyone leaves for school.
    a.w.run_until(at(day, 3, 30));
    let mut twin = a.clone();
    let school =
        a.w.places
            .iter()
            .find(|pl| pl.kind == PlaceKind::School)
            .map(|pl| pl.id)
            .expect("a school");
    // The cable that feeds the school (power runs radially).
    let e = feeder_of(&a.w, a.w.place(school).building).expect("feeder");
    a.w.submit(Command::BreakMain {
        utility: Utility::Power,
        edge: e,
    })
    .expect("break");
    let pupils: Vec<ResidentId> =
        a.w.residents
            .iter()
            .filter(|r| r.school == Some(school))
            .map(|r| r.id)
            .collect();
    let there = |w: &World| {
        pupils
            .iter()
            .filter(|r| w.resident(**r).state == ResState::At(school))
            .count()
    };
    a.w.run_until(at(day, 11, 0));
    twin.w.run_until(at(day, 11, 0));
    let (x, y) = (there(&a.w), there(&twin.w));
    let fixed =
        a.w.utilities
            .faults
            .last()
            .and_then(|f| f.fixed)
            .unwrap_or(0);
    // The next school day.
    let mut next = day + 1;
    while (next - 1) % 7 >= 5 {
        next += 1;
    }
    a.w.run_until(at(next, 11, 0));
    School {
        name: a.w.place(school).name.clone(),
        pupils: pupils.len(),
        at_school: x,
        twin_at_school: y,
        fixed,
        next_day: there(&a.w),
    }
}

/// A week of bills in the village.
#[derive(Clone, Debug, Default)]
pub struct Week {
    pub households: usize,
    pub billed_p: i64,
    pub paid_p: i64,
    pub ledger_p: i64,
    pub owing: usize,
    pub owed_p: i64,
    pub off_for_debt: usize,
    pub by_size: Vec<(usize, i64)>,
    /// Households sent a bill this week.
    pub billed_households: usize,
}

pub fn week_of_bills(p: &Paired) -> Week {
    let mut a = p.clone();
    let l0 = a.w.ledger.len();
    a.w.run_until(at(p.day + 8, 0, 0));
    let w = &a.w;
    let ledger_p = w.ledger[l0..]
        .iter()
        .filter(|l| l.reason == "utility bills" && l.to == Account::External)
        .map(|l| l.amount)
        .sum();
    let mut by_size: Vec<(usize, i64)> =
        (1..=4).map(|n| (n, weekly_bills(n).iter().sum())).collect();
    by_size.dedup_by_key(|x| x.1);
    let live = w
        .households
        .iter()
        .filter(|h| !h.members.is_empty())
        .count();
    Week {
        households: live,
        billed_p: w.utilities.billed_p,
        paid_p: w.utilities.paid_p,
        ledger_p,
        owing: w.utilities.bills.iter().filter(|b| b.owed_p > 0).count(),
        owed_p: w.utilities.bills.iter().map(|b| b.owed_p).sum(),
        off_for_debt: w
            .buildings
            .iter()
            .filter(|b| ALL.iter().any(|u| w.supply_off(b.id, *u)))
            .count(),
        by_size,
        billed_households: w.utilities.bills.iter().filter(|b| b.billed_p > 0).count(),
    }
}

/// Ten villager years of drawn faults.
#[derive(Clone, Debug, Default)]
pub struct Years {
    pub days: u64,
    pub main_km: f64,
    pub customers: usize,
    pub bursts: usize,
    pub bursts_expected: f64,
    pub power: usize,
    pub power_expected: f64,
    pub interruptions: usize,
    pub ci_per_customer_year: f64,
    pub mean_power_min: f64,
    pub mean_water_min: f64,
    pub longest_min: i64,
    pub payments: u32,
    pub paid_p: i64,
    pub open_at_end: usize,
    pub owing_at_end: usize,
    pub billed_p: i64,
    pub paid_bills_p: i64,
    pub hash: u64,
}

pub fn years(p: &Paired) -> Years {
    let mut a = p.clone();
    let start = at(p.day, 0, 0);
    a.w.run_until(start);
    let net = a.w.utility_network();
    let customers = net.consumer.iter().filter(|x| **x).count();
    let main_km = net.main_mm as f64 / 1e6;
    let f0 = a.w.utilities.faults.len();
    let days = YEARS * ec_sim_folk::life::YEAR_DAYS;
    // Expected: from the same rates the draw uses, at the start.
    let year_days = ec_sim_folk::life::YEAR_DAYS as f64;
    let bursts_expected =
        MAINS_REPAIRS_PER_1000_KM as f64 * main_km / 1_000.0 * days as f64 / year_days;
    let (mut cut_mm, mut all_mm) = (0f64, 0f64);
    for e in &net.mains {
        let ed = a.w.graph.edge(*e);
        let l = ed.length_mm as f64;
        let n = if net.parent[ed.b.index()] == Some(*e) {
            net.fed_through[ed.b.index()]
        } else if net.parent[ed.a.index()] == Some(*e) {
            net.fed_through[ed.a.index()]
        } else {
            0
        };
        cut_mm += l * n as f64;
        all_mm += l;
    }
    let power_expected = POWER_CI_PER_100_TENTHS as f64 / 1_000.0 * customers as f64 * all_mm
        / cut_mm.max(1.0)
        * days as f64
        / year_days;
    a.w.run_until(start + days * TICKS_PER_DAY);
    let w = &a.w;
    let faults: Vec<&crate::utilities::Fault> = w.utilities.faults[f0..]
        .iter()
        .filter(|f| !f.scripted)
        .collect();
    let bursts = faults
        .iter()
        .filter(|f| f.utility == Utility::Water)
        .count();
    let power: Vec<&&crate::utilities::Fault> = faults
        .iter()
        .filter(|f| f.utility == Utility::Power)
        .collect();
    let interruptions: usize = power.iter().map(|f| f.cut.len()).sum();
    let fixed_power: Vec<i64> = power
        .iter()
        .filter(|f| f.fixed.is_some())
        .map(|f| f.minutes_off(w.tick))
        .collect();
    let fixed_water: Vec<i64> = faults
        .iter()
        .filter(|f| f.utility == Utility::Water && f.fixed.is_some())
        .map(|f| f.minutes_off(w.tick))
        .collect();
    let mean = |v: &[i64]| {
        if v.is_empty() {
            0.0
        } else {
            v.iter().sum::<i64>() as f64 / v.len() as f64
        }
    };
    Years {
        days,
        main_km,
        customers,
        bursts,
        bursts_expected,
        power: power.len(),
        power_expected,
        interruptions,
        ci_per_customer_year: interruptions as f64 / customers.max(1) as f64 / YEARS as f64,
        mean_power_min: mean(&fixed_power),
        mean_water_min: mean(&fixed_water),
        longest_min: faults
            .iter()
            .map(|f| f.minutes_off(w.tick))
            .max()
            .unwrap_or(0),
        payments: faults.iter().map(|f| f.payments).sum(),
        paid_p: faults.iter().map(|f| f.paid_p).sum(),
        open_at_end: w.utilities.open.len(),
        owing_at_end: w.utilities.bills.iter().filter(|b| b.owed_p > 0).count(),
        billed_p: w.utilities.billed_p,
        paid_bills_p: w.utilities.paid_p,
        hash: w.state_hash(),
    }
}

/// Refusals and the off switch.
pub fn refusals(p: &Paired) -> (Vec<(String, bool)>, bool) {
    let mut v = vec![];
    let mut off = p.clone();
    let e = street_of(
        &with_utilities(p.clone()).w,
        off.w.place(off.w.shops[off.shop.index()].place).building,
    )
    .expect("street");
    v.push((
        "breaking a main with utilities off".into(),
        off.w
            .submit(Command::BreakMain {
                utility: Utility::Water,
                edge: e,
            })
            .is_err(),
    ));
    let mut on = with_utilities(p.clone());
    v.push((
        "breaking a gas main (only water and power break here)".into(),
        on.w.submit(Command::BreakMain {
            utility: Utility::Gas,
            edge: e,
        })
        .is_err(),
    ));
    let path =
        on.w.graph
            .edges
            .iter()
            .find(|x| x.kind == EdgeKind::Footpath && !x.removed)
            .map(|x| x.id)
            .expect("a footpath");
    v.push((
        "breaking a main under a footpath".into(),
        on.w.submit(Command::BreakMain {
            utility: Utility::Water,
            edge: path,
        })
        .is_err(),
    ));
    on.w.submit(Command::BreakMain {
        utility: Utility::Water,
        edge: e,
    })
    .expect("break");
    v.push((
        "breaking the same main twice".into(),
        on.w.submit(Command::BreakMain {
            utility: Utility::Water,
            edge: e,
        })
        .is_err(),
    ));
    v.push((
        "turning utilities off while a fault is being mended".into(),
        on.w.submit(Command::SetUtilities { on: false }).is_err(),
    ));
    // A world that never turns them on saves no utilities chunk.
    let plain = !off.w.save_string().contains("\nutilities ");
    off.w.run_until(off.w.tick + 1);
    (v, plain)
}

#[derive(Clone, Debug, Default)]
pub struct UtilReport {
    pub built: Vec<Built>,
    pub burst: Followed,
    pub reload: (bool, usize, u64, u64),
    pub shut_road: Followed,
    pub cold: Cold,
    pub school: School,
    pub week: Week,
    pub years: Years,
    pub refusals: Vec<(String, bool)>,
    pub plain_save: bool,
    pub checks: Vec<Check>,
}

impl UtilReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

pub fn run() -> UtilReport {
    let village = paired::village();
    let dense = paired::dense();
    let built_rows = vec![built(&village), built(&dense)];
    let v = with_utilities(village.clone());
    let d = with_utilities(dense);
    let nine = at(v.day, 9, 0);
    let (burst, _) = follow(v.clone(), Utility::Water, nine, 0);
    let reload = save_and_reload(&v, nine);
    let (shut_road, _) = follow(v.clone(), Utility::Water, nine, 24);
    let cold = cold_evening(&v);
    let school = school_shut(&d);
    let week = week_of_bills(&v);
    let years = years(&v);
    let (refusals, plain_save) = refusals(&village);
    let mut rep = UtilReport {
        built: built_rows,
        burst,
        reload,
        shut_road,
        cold,
        school,
        week,
        years,
        refusals,
        plain_save,
        checks: vec![],
    };
    rep.checks = checks(&rep);
    rep
}

pub fn checks(r: &UtilReport) -> Vec<Check> {
    let mut c = vec![];
    let b = &r.built;
    c.push(check(
        "Every building that needs a supply is on all five mains from the county, in both worlds",
        b.iter()
            .all(|x| x.unserved == 0 && x.served == x.consumers && x.consumers > 0),
        b.iter()
            .map(|x| {
                format!(
                    "{}: {} of {} buildings need a supply, {} served",
                    x.name, x.consumers, x.buildings, x.served
                )
            })
            .collect::<Vec<_>>()
            .join("; "),
    ));
    c.push(check(
        "The mains add no junctions: turning utilities on changes no way",
        b.iter().all(|x| x.edges_before == x.edges_after),
        b.iter()
            .map(|x| {
                format!(
                    "{}: {} ways before, {} after",
                    x.name, x.edges_before, x.edges_after
                )
            })
            .collect::<Vec<_>>()
            .join("; "),
    ));
    c.push(check(
        "A shop and the homes over it share one connection",
        b.iter()
            .all(|x| x.shop_connections == 1 && x.shop_places >= 2),
        b.iter()
            .map(|x| {
                format!(
                    "{}: {} places, {} connection",
                    x.name, x.shop_places, x.shop_connections
                )
            })
            .collect::<Vec<_>>()
            .join("; "),
    ));
    c.push(check(
        "Demand is within supply",
        b.iter().all(|x| x.peak_kw > 0 && x.peak_kw * 100 <= x.rating_kw * REINFORCE_AT_PCT && x.water_m3 > 0.0),
        b.iter()
            .map(|x| {
                format!(
                    "{}: power peak {} kW of {} kW; water {:.1} m3 a day for {} people, sewage {:.1} m3",
                    x.name, x.peak_kw, x.rating_kw, x.water_m3, x.people, x.sewage_m3
                )
            })
            .collect::<Vec<_>>()
            .join("; "),
    ));
    let f = &r.burst;
    c.push(check(
        "A burst main cuts its section, shuts the shop and turns people away saying why; nobody else is cut",
        f.shop_cut && f.shut_after && f.shut_why.contains("no water") && f.off_elsewhere == 0 && f.turned_away > 0,
        format!(
            "{} on {}: {} buildings cut; the shop: \"{}\"; {} turned away; others without water at any minute: {}",
            f.what, f.street, f.cut, f.shut_why, f.turned_away, f.off_elsewhere
        ),
    ));
    c.push(check(
        "The crew is told, drives in, digs the street up and mends it; supply back and the shop trading again",
        f.told == f.broke + WATER_TOLD
            && f.on_site > f.at_boundary
            && f.at_boundary >= f.told + WATER_MOBILISE
            && f.closed_while_mending
            && f.reopened
            && f.open_after
            && f.sales_after > 0,
        format!(
            "broke {}, told {}, at the boundary {}, on site {} ({}), mended {} after {} min; street reopened {}; shop open {}, {} sold in the day after",
            fmt_tick(f.broke),
            fmt_tick(f.told),
            fmt_tick(f.at_boundary),
            fmt_tick(f.on_site),
            f.repair_label,
            fmt_tick(f.fixed),
            (f.fixed - f.broke) / MIN,
            f.reopened,
            f.open_after,
            f.sales_after
        ),
    ));
    c.push(check(
        "Back within 12 hours: no guarantee payments",
        f.payments == 0 && f.ledger_n == 0 && f.fixed - f.told <= GS_HOURS * HOUR,
        format!(
            "{} payments, {} in the books",
            f.payments,
            pounds(f.ledger_p)
        ),
    ));
    let (same, kb, x, y) = r.reload;
    c.push(check(
        "Saved 45 minutes into a burst and reloaded: the same world twelve hours on",
        same,
        format!("save {kb} KB; hashes {x:016x} and {y:016x}"),
    ));
    let s = &r.shut_road;
    c.push(check(
        "With the county road shut the crew waits at the boundary saying why, and comes when it opens",
        !s.waited.is_empty()
            && s.on_site >= s.broke + 24 * HOUR
            && s.fixed > s.on_site,
        format!(
            "at the boundary {} (\"{}\"); on site {}; mended {} after {} h",
            fmt_tick(s.at_boundary),
            s.waited,
            fmt_tick(s.on_site),
            fmt_tick(s.fixed),
            (s.fixed - s.broke) / HOUR
        ),
    ));
    c.push(check(
        "Over 12 hours: each household and business cut off is paid the guarantee, and the books show it",
        s.payments > 0 && s.paid_p == s.expected_p && s.ledger_p == s.paid_p && s.ledger_n == s.payments as usize,
        format!(
            "{} payments, {} paid, {} due by the rules, {} in the books ({} entries)",
            s.payments,
            pounds(s.paid_p),
            pounds(s.expected_p),
            pounds(s.ledger_p),
            s.ledger_n
        ),
    ));
    let k = &r.cold;
    c.push(check(
        "A power cut of hours on a winter evening leaves the homes it cut cold, and only those",
        k.cold_households > 0 && k.cold_households == k.households_cut && k.twin_cold == 0 && k.off_min >= 120,
        format!(
            "day {}: {} homes cut for {} min; {} of {} households cold the next morning; the twin: {}",
            k.day, k.cut_homes, k.off_min, k.cold_households, k.households_cut, k.twin_cold
        ),
    ));
    let sc = &r.school;
    c.push(check(
        "A school without power when the head decides, before families plan, stays shut all that day though the power comes back, and opens the next",
        sc.pupils > 0
            && sc.at_school == 0
            && sc.twin_at_school > 0
            && sc.next_day > 0
            && sc.fixed > 0
            && sc.fixed % TICKS_PER_DAY < 8 * HOUR,
        format!(
            "{}: {} pupils; at school at 11:00: {} (twin {}); power back {}; next school day {}",
            sc.name,
            sc.pupils,
            sc.at_school,
            sc.twin_at_school,
            fmt_tick(sc.fixed),
            sc.next_day
        ),
    ));
    let wk = &r.week;
    c.push(check(
        "A week's bills: every household billed, what is paid is in the books, what is not is owed, and nobody is cut off for it",
        wk.billed_p > 0
            && wk.billed_households == wk.households
            && wk.paid_p == wk.ledger_p
            && wk.billed_p == wk.paid_p + wk.owed_p
            && wk.off_for_debt == 0,
        format!(
            "{} households; billed {}, paid {} (books {}), {} owe {}; by size {}; buildings without a supply: {}",
            wk.households,
            pounds(wk.billed_p),
            pounds(wk.paid_p),
            pounds(wk.ledger_p),
            wk.owing,
            pounds(wk.owed_p),
            wk.by_size
                .iter()
                .map(|(n, p)| format!("{n}{}: {} a week", if *n == 4 { "+" } else { "" }, pounds(*p)))
                .collect::<Vec<_>>()
                .join(", "),
            wk.off_for_debt
        ),
    ));
    let yr = &r.years;
    let within = |n: usize, e: f64| (n as f64 - e).abs() <= 2.0 * e.sqrt() + 1.0;
    c.push(check(
        "Ten villager years: bursts and power faults at the industry's rates",
        within(yr.bursts, yr.bursts_expected) && within(yr.power, yr.power_expected),
        format!(
            "{:.1} km of mains: {} bursts (expected {:.1}); {} customers: {} power faults (expected {:.1}), {:.3} interruptions a customer a year (UKPN 0.376)",
            yr.main_km, yr.bursts, yr.bursts_expected, yr.customers, yr.power, yr.power_expected, yr.ci_per_customer_year
        ),
    ));
    c.push(check(
        "Ten villager years: each fault mended, power back in about an hour and a quarter on average, no burst longer than the longest repair and the crew's journey",
        yr.open_at_end <= 1
            && (40.0..=150.0).contains(&yr.mean_power_min)
            && yr.mean_water_min > 0.0
            && yr.longest_min <= LONGEST_WATER_CUT_MIN,
        format!(
            "mean power cut {:.0} min (UKPN 29.0 min lost over 0.376 interruptions: 77), mean water cut {:.0} min, longest {} min (at most {LONGEST_WATER_CUT_MIN}); {} guarantee payments ({}); open at the end {}",
            yr.mean_power_min, yr.mean_water_min, yr.longest_min, yr.payments, pounds(yr.paid_p), yr.open_at_end
        ),
    ));
    c.push(check(
        "Ten villager years: bills paid or owed, never lost",
        yr.billed_p > 0 && yr.paid_bills_p <= yr.billed_p,
        format!(
            "billed {}, paid {}; {} households owe at the end",
            pounds(yr.billed_p),
            pounds(yr.paid_bills_p),
            yr.owing_at_end
        ),
    ));
    c.push(check(
        "Refused with a reason; a world without utilities saves nothing for them",
        r.refusals.iter().all(|x| x.1) && r.plain_save,
        format!(
            "{}; no utilities chunk without them: {}",
            r.refusals
                .iter()
                .map(|x| format!("{}: {}", x.0, if x.1 { "refused" } else { "ALLOWED" }))
                .collect::<Vec<_>>()
                .join("; "),
            r.plain_save
        ),
    ));
    c
}

pub fn markdown(r: &UtilReport, build: &str, wall: &str) -> String {
    let mut md = String::new();
    md.push_str("# Utilities: water, sewers, power, gas and broadband (Section 45; T-22 G2 part 1, SYS-07)\n\n");
    md.push_str(&format!(
        "Fixture {UTIL_NAME} v{UTIL_VERSION}. Build: {build}. Wall time {wall}.\n\n"
    ));
    let pass = r.checks.iter().filter(|c| c.pass).count();
    md.push_str(&format!("{pass} of {} checks pass.\n\n", r.checks.len()));
    for c in &r.checks {
        md.push_str(&format!(
            "- {} {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    md.push_str("\n## Both worlds as built\n\n| world | buildings | need a supply | served | street mains | people | power peak / rating | water a day | sewage a day |\n|---|---|---|---|---|---|---|---|---|\n");
    for x in &r.built {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {:.1} km | {} | {} / {} kW | {:.1} m3 | {:.1} m3 |\n",
            x.name,
            x.buildings,
            x.consumers,
            x.served,
            x.main_km,
            x.people,
            x.peak_kw,
            x.rating_kw,
            x.water_m3,
            x.sewage_m3
        ));
    }
    md.push_str("\n## Faults followed\n\n| fault | street | cut | broke | told | at the boundary | on site | mended | off (min) | payments |\n|---|---|---|---|---|---|---|---|---|---|\n");
    for (label, f) in [
        ("burst main", &r.burst),
        ("burst main, county road shut 24 h", &r.shut_road),
    ] {
        md.push_str(&format!(
            "| {label} | {} | {} | {} | {} | {} | {} | {} | {} | {} ({}) |\n",
            f.street,
            f.cut,
            fmt_tick(f.broke),
            fmt_tick(f.told),
            fmt_tick(f.at_boundary),
            fmt_tick(f.on_site),
            fmt_tick(f.fixed),
            (f.fixed - f.broke) / MIN,
            f.payments,
            pounds(f.paid_p)
        ));
    }
    let y = &r.years;
    md.push_str(&format!(
        "\n## Ten villager years in the village\n\n{} days, {:.1} km of mains, {} customers. {} bursts (expected {:.1}), {} power faults (expected {:.1}), {} customer interruptions ({:.3} a customer a year). Mean power cut {:.0} min, mean water cut {:.0} min, longest {} min. Guarantee payments: {} ({}). Bills: {} billed, {} paid; {} households owe at the end.\n",
        y.days, y.main_km, y.customers, y.bursts, y.bursts_expected, y.power, y.power_expected, y.interruptions, y.ci_per_customer_year,
        y.mean_power_min, y.mean_water_min, y.longest_min, y.payments, pounds(y.paid_p), pounds(y.billed_p), pounds(y.paid_bills_p), y.owing_at_end
    ));
    md.push_str(&format!("\nEnd hash {:016x}.\n", y.hash));
    md.push_str("\n## Not in this run\n\n- Substations and local capacity: the supply's rating is the county's feeders, reinforced at no cost to the village.\n- Gas leaks, sewer blockages and sewer flooding, broadband faults (and their payments): only water mains and power cables break.\n- Businesses' own bills, and connection charges for new buildings.\n- Crews' vans are timed over the real roads, not driven as vehicles; bottled water stations; storms.\n- Underground and surface transit with transfers (T-22 G2 part 2).\n");
    let _ = day_of(0);
    md
}
