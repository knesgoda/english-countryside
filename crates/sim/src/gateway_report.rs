//! Section 40 report: the way in from outside (T-25 part 1).
//!
//! Brookside and Thornley (the Section 37 region) with the county road's
//! contract switched on at the start of their second villager year. The
//! year runs twice from the same start: as it comes, and with the county
//! road shut beyond the boundary for two days just after the harvest, while
//! three villagers move away (one before it shuts, one who reaches it just
//! after it shuts and goes home to wait, one who decides while it is shut).

use crate::acceptance::Check;
use crate::gateway::*;
use crate::model::*;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_tick, TICKS_PER_HOUR};
use ec_sim_core::Tick;
use ec_sim_folk::life::{Departure, YEAR_DAYS};

pub const GATEWAY_NAME: &str = "t25-gateway";
pub const GATEWAY_VERSION: u32 = 1;
/// The Section 37 region's first seed.
pub const GATEWAY_SEED: u64 = 0xEC37_0001;
/// The second villager year: the contract is switched on as it starts.
pub const FIRST_DAY: u64 = YEAR_DAYS + 1;
pub const LAST_DAY: u64 = FIRST_DAY + YEAR_DAYS;
/// The first villager to move away: Sunday 06:00, before the road shuts
/// (left to itself, their home would be let again while it is shut).
pub const A_LEAVES: (u64, u64) = (42, 6);
/// The county road shuts on Monday at 20:00 for two days, just after the
/// harvest is in; the second villager sets off for it as it shuts.
pub const SHUT_AT: (u64, u64) = (43, 20);
pub const SHUT_HOURS: u32 = 48;
/// The third decides to move away while it is shut.
pub const C_LEAVES: (u64, u64) = (44, 10);
/// Saved half way through the shut.
pub const SAVE_AT: (u64, u64) = (44, 20);

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

fn said(r: &Result<String, String>) -> String {
    match r {
        Ok(s) => s.clone(),
        Err(e) => format!("REFUSED {e}"),
    }
}

fn money(p: i64) -> String {
    crate::works::pounds(p)
}

pub fn shut_at() -> Tick {
    at(SHUT_AT.0, SHUT_AT.1, 0)
}

pub fn shut_end() -> Tick {
    shut_at() + SHUT_HOURS as Tick * TICKS_PER_HOUR
}

/// The region at the start of its second year, with the county road's
/// contract on.
pub fn start() -> World {
    let r = crate::soak::region(GATEWAY_SEED, false);
    let mut w = r.w;
    w.run_until(at(FIRST_DAY, 0, 0));
    w.submit(Command::SetGateways { on: true })
        .expect("gateways");
    w
}

/// Three villagers who live alone and can move away (in ID order).
pub fn movers(w: &World) -> Vec<ResidentId> {
    w.households
        .iter()
        .filter(|h| h.members.len() == 1)
        .map(|h| h.members[0])
        .filter(|r| {
            let x = w.resident(*r);
            is_adult(x.age) && x.state == ResState::At(x.home) && !w.life.is_leaving(*r)
        })
        .take(3)
        .collect()
}

/// What the books said at a moment.
#[derive(Clone, Debug, Default)]
pub struct Look {
    pub tick: Tick,
    pub book: GatewayBook,
    pub ledger: usize,
    pub households: usize,
    pub town_trips: u64,
    pub held_orders: Vec<OrderId>,
    pub lots_kg: i64,
    pub b_note: String,
    pub to_leave: Vec<ResidentId>,
    pub block: Option<String>,
    pub panel: Vec<String>,
    pub cars_waiting: usize,
    pub bus_note: String,
}

fn look(w: &World, b: Option<ResidentId>) -> Look {
    Look {
        b_note: b
            .and_then(|b| {
                w.resident(b)
                    .exceptions
                    .iter()
                    .rev()
                    .find(|e| e.1.starts_with("turned back"))
                    .map(|e| e.1.clone())
            })
            .unwrap_or_default(),
        tick: w.tick,
        book: w.gateway.book.clone(),
        ledger: w.ledger.len(),
        households: w.households.len(),
        town_trips: w.rail.stats.town_trips,
        held_orders: w.gateway.held_orders.clone(),
        lots_kg: w.gateway.lots.iter().map(|l| l.kg).sum(),
        to_leave: w.gateway.to_leave.iter().map(|x| x.0).collect(),
        block: w.settlement.last_block.clone(),
        panel: w.gateway_lines(),
        cars_waiting: w
            .residents
            .iter()
            .filter(|r| {
                r.last_note
                    .starts_with("waiting in the towns: the county road is shut")
            })
            .count(),
        bus_note: w
            .bus
            .runs
            .iter()
            .map(|r| r.note.clone())
            .find(|n| !n.is_empty())
            .unwrap_or_default(),
    }
}

/// The year, as it comes (`shut` false) or with the road shut.
#[derive(Clone)]
pub struct YearRun {
    pub w: World,
    pub start: Look,
    pub movers: Vec<ResidentId>,
    /// The home the first mover left.
    pub a_home: PlaceId,
    pub shut_said: String,
    pub c_set_off: bool,
    /// Just after it shut, half way, and just before it opened.
    pub s0: Look,
    pub s1: Look,
    pub mid_save: String,
    pub mid_tick: Tick,
}

pub fn year(shut: bool) -> YearRun {
    let mut w = start();
    let start = look(&w, None);
    let movers = movers(&w);
    assert!(movers.len() == 3, "three villagers living alone");
    let a_home = w.resident(movers[0]).home;
    w.run_until(at(A_LEAVES.0, A_LEAVES.1, 0));
    w.begin_leaving(movers[0], "a job far away");
    w.run_until(shut_at());
    w.begin_leaving(movers[1], "a job far away");
    let shut_said = if shut {
        said(&w.submit(Command::ShutCountyRoad { hours: SHUT_HOURS }))
    } else {
        String::new()
    };
    w.run_until(shut_at() + 60);
    let s0 = look(&w, Some(movers[1]));
    w.run_until(at(C_LEAVES.0, C_LEAVES.1, 0));
    let c_set_off = w.begin_leaving(movers[2], "a job far away");
    w.run_until(at(SAVE_AT.0, SAVE_AT.1, 0));
    let mid_save = w.save_string();
    let mid_tick = w.tick;
    w.run_until(shut_end() - 1);
    let s1 = look(&w, Some(movers[1]));
    w.run_until(at(LAST_DAY, 0, 0));
    YearRun {
        w,
        start,
        movers,
        a_home,
        shut_said,
        c_set_off,
        s0,
        s1,
        mid_save,
        mid_tick,
    }
}

#[derive(Clone, Debug, Default)]
pub struct GatewayReport {
    pub checks: Vec<Check>,
    pub sums: Vec<String>,
    pub receipts: Vec<String>,
    pub timeline: Vec<String>,
    pub panel_shut: Vec<String>,
    pub panel_after: Vec<String>,
    pub save: String,
}

impl GatewayReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

/// Stock entries with this reason since tick `after`.
fn stock_in(w: &World, after: Tick) -> (usize, i64) {
    let v: Vec<i64> = w
        .ledger
        .iter()
        .filter(|e| {
            e.ledger == Ledger::Stock
                && e.reason == "regional wholesale delivery"
                && e.tick >= after
        })
        .map(|e| e.amount)
        .collect();
    (v.len(), v.iter().sum())
}

fn reasons_between(w: &World, from: usize, to: usize, pred: impl Fn(&str) -> bool) -> usize {
    w.ledger[from..to]
        .iter()
        .filter(|e| pred(&e.reason))
        .count()
}

fn moved_away(w: &World, rid: ResidentId) -> Vec<Tick> {
    w.life
        .archive
        .iter()
        .filter(|a| a.who == rid && a.how == Departure::MovedAway)
        .map(|a| a.at)
        .collect()
}

/// Households formed since the list was `before_len` long that live in
/// `home` (a household keeps its home for life).
fn comers(w: &World, home: PlaceId, before_len: usize) -> Vec<HouseholdId> {
    w.households[before_len..]
        .iter()
        .filter(|h| h.home == home)
        .map(|h| h.id)
        .collect()
}

pub fn run() -> GatewayReport {
    let mut rep = GatewayReport::default();
    let base = year(false);
    let twin = year(true);
    books_checks(&mut rep, &base);
    capacity_checks(&mut rep, &base, &twin);
    shut_checks(&mut rep, &twin);
    reopen_checks(&mut rep, &base, &twin);
    replay_checks(&mut rep, &twin);
    off_checks(&mut rep);
    rep.panel_shut = twin.s1.panel.clone();
    rep.panel_after = twin.w.gateway_lines();
    rep.timeline = twin
        .w
        .gateway
        .log
        .iter()
        .map(|(t, l)| format!("{}: {l}", fmt_tick(*t)))
        .collect();
    rep.save = twin.mid_save.clone();
    rep
}

fn books_checks(rep: &mut GatewayReport, b: &YearRun) {
    let w = &b.w;
    let g = &w.gateway;
    let from = b.start.tick;
    let (crates, units) = stock_in(w, from);
    let goods: Vec<&Receipt> = g
        .receipts
        .iter()
        .filter(|r| r.freight == Freight::Goods)
        .collect();
    let receipt_units: i64 = goods.iter().map(|r| r.amount).sum();
    let mut orders: Vec<OrderId> = goods.iter().filter_map(|r| r.order).collect();
    orders.sort();
    orders.dedup();
    let one_each = orders.len() == goods.len()
        && goods.iter().all(|r| {
            r.order
                .is_some_and(|o| w.finance.orders[o.index()].shipment == r.shipment)
        });
    let on_shelf = goods.iter().filter(|r| r.received_at.is_some()).count();
    let committed = goods
        .iter()
        .filter(|r| {
            r.shipment
                .is_some_and(|s| w.shipments[s.index()].committed_at.is_some())
        })
        .count();
    let harvested: i64 = w
        .farm
        .harvests
        .iter()
        .filter(|h| h.done_at >= from)
        .map(|h| h.kg)
        .sum();
    let waiting: i64 = g.lots.iter().map(|l| l.kg).sum();
    let left: usize = w
        .life
        .archive
        .iter()
        .filter(|a| a.at >= from && a.how == Departure::MovedAway)
        .count();
    let ok_goods = crates as u32 == g.book.crates_in
        && units == g.book.units_in
        && goods.len() == crates
        && receipt_units == units
        && one_each
        && on_shelf == committed;
    rep.checks.push(check(
        "every crate over the county road is on the books, with a receipt",
        ok_goods,
        format!(
            "a villager year: {crates} crate(s), {units} units on {} van call(s), {} paid to the wholesaler; {} receipt(s) for {receipt_units} units, each naming its order's one shipment; {on_shelf} signed off on the shelf ({committed} committed)",
            g.book.calls,
            money(g.book.goods_p),
            goods.len()
        ),
    ));
    let grain: i64 = g
        .receipts
        .iter()
        .filter(|r| r.freight == Freight::Grain)
        .map(|r| r.amount)
        .sum();
    rep.checks.push(check(
        "grain leaves only on the merchant's lorry, sold as it crosses",
        harvested > 0 && grain == g.book.grain_kg_out && harvested == grain + waiting,
        format!(
            "harvested {:.1} t; {} load(s), {:.1} t over the county road for {}; {:.1} t still in the granary",
            harvested as f64 / 1000.0,
            g.book.loads_out,
            grain as f64 / 1000.0,
            money(g.book.grain_p),
            waiting as f64 / 1000.0
        ),
    ));
    rep.checks.push(check(
        "people in and out are counted at the boundary",
        g.book.leavers_out as usize == left && g.book.households_in >= 1,
        format!(
            "{} household(s) ({} people) moved in, {} relative(s) came, {} villager(s) moved away ({left} in the records); drives {} out and {} in, buses {} in and {} out",
            g.book.households_in,
            g.book.people_in,
            g.book.relatives_in,
            g.book.leavers_out,
            g.book.cars_out,
            g.book.cars_in,
            g.book.buses_in,
            g.book.buses_out
        ),
    ));
    let rows: Vec<&Receipt> = goods.iter().take(2).copied().collect();
    for r in rows
        .into_iter()
        .chain(g.receipts.iter().filter(|r| r.freight == Freight::Grain))
    {
        rep.receipts.push(receipt_line(r));
    }
}

pub fn receipt_line(r: &Receipt) -> String {
    format!(
        "| {} | {} | {} | {} | {} | {} | {} | {} | {} |",
        r.id,
        r.what,
        r.from,
        r.to,
        fmt_tick(r.ready_at),
        fmt_tick(r.crossed_at),
        r.received_at
            .map(fmt_tick)
            .unwrap_or_else(|| "not yet".into()),
        r.vehicle,
        r.held_hours
    )
}

fn capacity_checks(rep: &mut GatewayReport, b: &YearRun, t: &YearRun) {
    let mut most = 0;
    let mut loads_a_day = 0;
    let mut heaviest = 0;
    for w in [&b.w, &t.w] {
        let mut calls: Vec<(String, u32)> = Vec::new();
        for r in w
            .gateway
            .receipts
            .iter()
            .filter(|r| r.freight == Freight::Goods)
        {
            match calls.iter_mut().find(|c| c.0 == r.vehicle) {
                Some(c) => c.1 += 1,
                None => calls.push((r.vehicle.clone(), 1)),
            }
        }
        most = most.max(calls.iter().map(|c| c.1).max().unwrap_or(0));
        let mut days: Vec<(u64, u32)> = Vec::new();
        for r in w
            .gateway
            .receipts
            .iter()
            .filter(|r| r.freight == Freight::Grain)
        {
            heaviest = heaviest.max(r.amount);
            let d = r.crossed_at / 86_400;
            match days.iter_mut().find(|x| x.0 == d) {
                Some(x) => x.1 += 1,
                None => days.push((d, 1)),
            }
        }
        loads_a_day = loads_a_day.max(days.iter().map(|x| x.1).max().unwrap_or(0));
    }
    let bk = &b.w.gateway.book;
    let tk = &t.w.gateway.book;
    rep.checks.push(check(
        "the county road's capacity is accounted for",
        bk.peak <= ROAD_CAPACITY_VPH
            && tk.peak <= ROAD_CAPACITY_VPH
            && most <= VAN_CRATES
            && heaviest <= LORRY_KG
            && loads_a_day <= LORRIES_A_DAY,
        format!(
            "busiest hour {} vehicle(s) one way as it comes, {} after the shut, of {ROAD_CAPACITY_VPH} (DMRB TA 79/99); the van carried at most {most} of its {VAN_CRATES} crates a call ({} crate(s) waited a day because it was full as it comes, {} after the shut); the heaviest grain load {:.1} t of {:.1} t, at most {loads_a_day} load(s) a day",
            bk.peak,
            tk.peak,
            bk.crates_full,
            tk.crates_full,
            heaviest as f64 / 1000.0,
            LORRY_KG as f64 / 1000.0
        ),
    ));
}

fn shut_checks(rep: &mut GatewayReport, t: &YearRun) {
    let w = &t.w;
    let (s0, s1) = (&t.s0, &t.s1);
    let crossed = reasons_between(w, s0.ledger, s1.ledger, |r| {
        r == "regional wholesale delivery"
            || r.starts_with("collected by the merchant's lorry")
            || r == "moved away with savings"
            || r == "proceeds of their home sold elsewhere"
    });
    let same = |a: &GatewayBook, b: &GatewayBook| {
        a.crates_in == b.crates_in
            && a.loads_out == b.loads_out
            && a.households_in == b.households_in
            && a.leavers_out == b.leavers_out
            && a.relatives_in == b.relatives_in
            && a.cars_in == b.cars_in
            && a.cars_out == b.cars_out
            && a.buses_in == b.buses_in
            && a.buses_out == b.buses_out
    };
    rep.checks.push(check(
        "while the county road is shut, nothing crosses it",
        t.shut_said.starts_with("the county road is shut")
            && crossed == 0
            && same(&s0.book, &s1.book)
            && s1.households == s0.households
            && s1.book.drives_refused > s0.book.drives_refused
            && s1.book.calls_missed > s0.book.calls_missed,
        format!(
            "\"{}\"; over the next two days no crate, grain, mover or car crossed (ledger entries that cross: {crossed}); {} drive(s) refused, {} van call(s) missed; {} people waiting in the towns for the road home",
            t.shut_said,
            s1.book.drives_refused - s0.book.drives_refused,
            s1.book.calls_missed - s0.book.calls_missed,
            s1.cars_waiting
        ),
    ));
    rep.checks.push(check(
        "the railway is another way in and keeps running",
        s1.town_trips > s0.town_trips,
        format!(
            "{} journey(s) to or from the towns by train while the road was shut; the bus: \"{}\"",
            s1.town_trips - s0.town_trips,
            s1.bus_note
        ),
    ));
    let b = t.movers[1];
    let c = t.movers[2];
    let block = s1.block.clone().unwrap_or_default();
    rep.checks.push(check(
        "what cannot cross waits, and nothing is lost",
        !s1.held_orders.is_empty()
            && s1.lots_kg > 0
            && s1.to_leave == vec![b, c]
            && s1.b_note.starts_with("turned back at the county boundary")
            && !t.c_set_off
            && block.starts_with("the county road is shut"),
        format!(
            "just before it opened: {} crate order(s) at the wholesaler, {:.1} t of grain in the granary; {}: \"{}\"; {} waiting at home to move away too; settlement: \"{block}\"",
            s1.held_orders.len(),
            s1.lots_kg as f64 / 1000.0,
            w.resident(b).name,
            s1.b_note,
            w.resident(c).name
        ),
    ));
}

fn reopen_checks(rep: &mut GatewayReport, base: &YearRun, t: &YearRun) {
    let w = &t.w;
    let held = &t.s1.held_orders;
    let mut once = true;
    let mut units = 0;
    for o in held {
        let n = w
            .gateway
            .receipts
            .iter()
            .filter(|r| r.order == Some(*o))
            .count();
        let sid = w.finance.orders[o.index()].shipment;
        once &= n == 1 && sid.is_some();
        if let Some(s) = sid {
            once &= w.shipments[s.index()].committed_at.is_some();
            units += w.payloads[w.shipments[s.index()].payload.index()].units;
        }
    }
    let first_after = w
        .gateway
        .receipts
        .iter()
        .filter(|r| r.freight == Freight::Goods && r.crossed_at > shut_end())
        .map(|r| r.crossed_at)
        .min();
    rep.checks.push(check(
        "when it opens, each held crate comes once",
        once && !held.is_empty(),
        format!(
            "{} held order(s), {units} units: each has one shipment, one receipt and went on the shelf once; the first call after the road opened was {}",
            held.len(),
            first_after.map(fmt_tick).unwrap_or_default()
        ),
    ));
    let gr: Vec<&Receipt> = w
        .gateway
        .receipts
        .iter()
        .filter(|r| r.freight == Freight::Grain)
        .collect();
    let sold = w
        .ledger
        .iter()
        .filter(|e| e.ledger == Ledger::Money && e.reason.starts_with("grain sold to the towns"))
        .filter(|e| e.tick >= t.start.tick)
        .count();
    let base_kg = base.w.gateway.book.grain_kg_out;
    rep.checks.push(check(
        "the grain goes once, after the road opens",
        !gr.is_empty()
            && gr.iter().all(|r| r.crossed_at >= shut_end())
            && sold == gr.len()
            && w.gateway.book.grain_kg_out == base_kg,
        format!(
            "{}; sold {} time(s) for {} load(s), {:.1} t, as much as in the year without the shut ({:.1} t)",
            gr.first()
                .map(|r| format!(
                    "{} crossed {} after {} hours in the granary",
                    r.what,
                    fmt_tick(r.crossed_at),
                    r.held_hours
                ))
                .unwrap_or_default(),
            sold,
            gr.len(),
            w.gateway.book.grain_kg_out as f64 / 1000.0,
            base_kg as f64 / 1000.0
        ),
    ));
    let (a, b, c) = (t.movers[0], t.movers[1], t.movers[2]);
    let (ga, gb, gc) = (moved_away(w, a), moved_away(w, b), moved_away(w, c));
    let base_b = moved_away(&base.w, b);
    rep.checks.push(check(
        "leavers go once, when the road opens",
        ga.len() == 1
            && ga[0] < shut_at()
            && gb.len() == 1
            && gb[0] >= shut_end()
            && gc.len() == 1
            && gc[0] >= shut_end()
            && base_b.len() == 1
            && base_b[0] < shut_end(),
        format!(
            "{} left {} before it shut; {} reached the boundary just after it shut, went home and left {} (without the shut: {}); {} decided to go while it was shut and left {}",
            w.resident(a).name,
            ga.first().map(|t| fmt_tick(*t)).unwrap_or_default(),
            w.resident(b).name,
            gb.first().map(|t| fmt_tick(*t)).unwrap_or_default(),
            base_b.first().map(|t| fmt_tick(*t)).unwrap_or_default(),
            w.resident(c).name,
            gc.first().map(|t| fmt_tick(*t)).unwrap_or_default()
        ),
    ));
    let start_len = t.start.households;
    let came = comers(w, t.a_home, start_len);
    let base_came = comers(&base.w, t.a_home, start_len);
    let first_in = came.first().map(|h| {
        w.households[h.index()]
            .members
            .first()
            .map(|m| w.resident(*m).name.clone())
            .unwrap_or_default()
    });
    // When they came: the first ledger entry naming their household.
    let came_at = came.first().and_then(|h| {
        w.ledger
            .iter()
            .find(|e| e.to == Account::Household(*h) || e.from == Account::Household(*h))
            .map(|e| e.tick)
    });
    let base_at = base_came.first().and_then(|h| {
        base.w
            .ledger
            .iter()
            .find(|e| e.to == Account::Household(*h) || e.from == Account::Household(*h))
            .map(|e| e.tick)
    });
    let homes_once = w
        .households
        .iter()
        .filter(|h| !h.members.is_empty())
        .map(|h| h.home)
        .collect::<Vec<_>>();
    let mut sorted = homes_once.clone();
    sorted.sort();
    sorted.dedup();
    rep.checks.push(check(
        "newcomers come once, after the road opens",
        came.len() == 1
            && came_at.is_some_and(|t| t >= shut_end())
            && sorted.len() == homes_once.len()
            && base_at.is_some_and(|t| t < shut_end()),
        format!(
            "{}'s home stood empty when the road shut; {} household moved in once it opened, {} ({}); without the shut they came {}; every home lived in holds one household",
            w.resident(a).name,
            came.len(),
            came_at.map(fmt_tick).unwrap_or_default(),
            first_in.unwrap_or_default(),
            base_at.map(fmt_tick).unwrap_or_default()
        ),
    ));
    let v = w.check_invariants();
    let vb = base.w.check_invariants();
    rep.checks.push(check(
        "the books balance",
        v.is_empty() && vb.is_empty() && w.gateway_waiting() == 0,
        format!(
            "invariants with the shut {:?} and without {:?}; nothing left waiting at the year's end",
            v, vb
        ),
    ));
    rep.sums.push(format!(
        "As it comes: {} crate(s), {:.1} t of grain out, {} household(s) in, {} moved away, busiest hour {}. With the road shut two days: {} crate(s), {:.1} t, {} household(s) in, {} moved away, {} drive(s) refused.",
        base.w.gateway.book.crates_in,
        base.w.gateway.book.grain_kg_out as f64 / 1000.0,
        base.w.gateway.book.households_in,
        base.w.gateway.book.leavers_out,
        base.w.gateway.book.peak,
        w.gateway.book.crates_in,
        w.gateway.book.grain_kg_out as f64 / 1000.0,
        w.gateway.book.households_in,
        w.gateway.book.leavers_out,
        w.gateway.book.drives_refused
    ));
    let _ = units;
}

fn replay_checks(rep: &mut GatewayReport, t: &YearRun) {
    let loaded = World::load_string(&t.mid_save);
    let ok = match loaded {
        Ok(mut l) => {
            let h0 = l.state_hash();
            l.run_until(at(LAST_DAY, 0, 0));
            let same = l.state_hash() == t.w.state_hash();
            let chunk = t.mid_save.contains("gateway");
            (same && chunk, format!("loaded at {} (hash {h0:016x}), ran to the year's end: {:016x} = {:016x}; gateway chunk present: {chunk}", fmt_tick(t.mid_tick), l.state_hash(), t.w.state_hash()))
        }
        Err(e) => (false, format!("load failed: {e:?}")),
    };
    rep.checks.push(check(
        "a save made while the road is shut replays the same",
        ok.0,
        ok.1,
    ));
}

fn off_checks(rep: &mut GatewayReport) {
    let r = crate::soak::region(GATEWAY_SEED, false);
    let mut w = r.w;
    let save = w.save_string();
    let shut = w.submit(Command::ShutCountyRoad { hours: 24 });
    w.submit(Command::SetGateways { on: true }).expect("on");
    let long = w.submit(Command::ShutCountyRoad {
        hours: MAX_SHUT_HOURS + 1,
    });
    let open = w.submit(Command::ShutCountyRoad { hours: 0 });
    rep.checks.push(check(
        "off unless switched on; shut for at most three days",
        !save.contains("\ngateway") && shut.is_err() && long.is_err() && open.is_err(),
        format!(
            "a world without the contract saves no gateway chunk ({}), and shutting the road: {}; with it on, 73 hours: {}; opening an open road: {}",
            !save.contains("\ngateway"),
            said(&shut),
            said(&long),
            said(&open)
        ),
    ));
}

pub fn markdown(rep: &GatewayReport, build: &str, wall: &str) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "# Section 40: the way in from outside ({GATEWAY_NAME} v{GATEWAY_VERSION})\n\nBuild: {build}. Wall time: {wall}.\n\n"
    ));
    s.push_str("T-25 (part 1): \"External road/rail gateway imports goods, carries visitors/migrants/freight, accounts for capacity and receipts; interruption/recovery no duplicate deliveries or inflow.\" Brookside and Thornley's second villager year runs twice from the same start: as it comes, and with the county road shut beyond the boundary for two days just after the harvest. Run it: `cargo run --release -p ec_headless -- gateway`.\n\n");
    s.push_str(&format!(
        "## Checks: {} of {}\n\n",
        rep.checks.iter().filter(|c| c.pass).count(),
        rep.checks.len()
    ));
    for c in &rep.checks {
        s.push_str(&format!(
            "- **{}** {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    for l in &rep.sums {
        s.push_str(&format!("\n{l}\n"));
    }
    s.push_str("\n## Receipts (as it comes: the first two crates and the grain)\n\n| No. | What | From | To | Ready | Crossed | Received | Carried by | Hours held |\n|---|---|---|---|---|---|---|---|---|\n");
    for l in &rep.receipts {
        s.push_str(l);
        s.push('\n');
    }
    s.push_str("\n## The village panel while the road was shut\n\n");
    for l in &rep.panel_shut {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str("\n## And at the year's end\n\n");
    for l in &rep.panel_after {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str("\n## At the county road (with the shut)\n\n");
    for l in &rep.timeline {
        s.push_str(&format!("- {l}\n"));
    }
    s
}
