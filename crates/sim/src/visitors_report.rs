//! Section 41 report: visitors and livestock over the county road (T-25
//! part 2).
//!
//! Brookside and Thornley (the Section 37 region) with the county road's
//! books and visitors on from the start of their second villager year, and
//! the farm's flock bought that spring. The two years run twice from the
//! same start: as they come, and with the county road shut three times
//! (while the flock eats hay in winter; over a weekend just as the fat
//! lambs and the September sale fall due, with visitors in the village;
//! and on the day of scanning).

use crate::acceptance::Check;
use crate::gateway::*;
use crate::model::*;
use crate::sheep::{Fate, Kind};
use crate::visitors::*;
use crate::world::{Command, World};
use ec_sim_core::time::{at, fmt_tick, TICKS_PER_HOUR};
use ec_sim_core::Tick;

pub const VISITORS_NAME: &str = "t25-visitors";
pub const VISITORS_VERSION: u32 = 1;
pub const SEED: u64 = 0xEC37_0001;
/// The contract and visitors start with the second villager year ...
pub const FIRST_DAY: u64 = 29;
/// ... the flock is bought when grass can be sown ...
pub const FLOCK_DAY: u64 = 31;
/// ... and it runs to the end of the third.
pub const LAST_DAY: u64 = 85;
/// Shut while the flock is on hay (winter, year 2).
pub const HAY_SHUT: (u64, u64, u32) = (53, 7, 72);
/// Shut for three days over the fat lambs and the September sale: from
/// the first quarter hour after Saturday 11:00 with visitors in the
/// village (by Sunday 15:00 at the latest).
pub const SALE_SHUT: (u64, u64, u32) = (69, 11, 72);
/// Shut on the morning of scanning (year 3).
pub const SCAN_SHUT: (u64, u64, u32) = (80, 10, 24);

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

pub fn shut_from(s: (u64, u64, u32)) -> Tick {
    at(s.0, s.1, 0)
}

pub fn shut_to(s: (u64, u64, u32)) -> Tick {
    shut_from(s) + s.2 as Tick * TICKS_PER_HOUR
}

/// The region with the county road's books and visitors on, as the second
/// villager year starts.
pub fn start() -> World {
    let mut w = crate::soak::region(SEED, false).w;
    w.run_until(at(FIRST_DAY, 0, 0));
    w.submit(Command::SetGateways { on: true })
        .expect("gateways");
    w.submit(Command::SetVisitors { on: true })
        .expect("visitors");
    w
}

/// What was true at a moment.
#[derive(Clone, Debug, Default)]
pub struct Look {
    pub tick: Tick,
    pub ledger: usize,
    pub book: GatewayBook,
    pub stock: StockBook,
    pub visits: VisitBook,
    pub here: u32,
    pub parties_here: Vec<u32>,
    pub hay_kg: i64,
    pub fit_lambs: usize,
    pub scanned: bool,
    pub panel: Vec<String>,
}

fn look(w: &World) -> Look {
    let t = w.tick;
    Look {
        tick: t,
        ledger: w.ledger.len(),
        book: w.gateway.book.clone(),
        stock: w.gateway.stock.clone(),
        visits: w.visitors.book.clone(),
        here: w.visitors_here(),
        parties_here: w
            .visitors
            .visits
            .iter()
            .filter(|v| {
                matches!(
                    v.phase,
                    VisitPhase::Coming | VisitPhase::With | VisitPhase::Going
                )
            })
            .map(|v| v.id)
            .collect(),
        hay_kg: w.sheep.flocks.iter().map(|f| f.hay_kg).sum(),
        fit_lambs: w
            .sheep
            .sheep
            .iter()
            .filter(|s| {
                s.fate == Fate::Alive && s.kind == Kind::Lamb && s.weight_g >= crate::sheep::SALE_G
            })
            .count(),
        scanned: w.sheep.flocks.iter().all(|f| f.scanned),
        panel: [w.gateway_lines(), w.visitor_lines()].concat(),
    }
}

#[derive(Clone)]
pub struct Run {
    pub w: World,
    pub start: Look,
    pub flock: Vec<String>,
    /// Parties expected from the survey's rate, millionths.
    pub expected_ppm: i64,
    /// (what the shut said, just after it shut, just before it opened).
    pub shuts: Vec<(String, Look, Look)>,
    /// When each shut began and when it opened.
    pub windows: Vec<(Tick, Tick)>,
    /// Every livestock and hay receipt, gathered daily (the gateway keeps
    /// only the last few hundred receipts of all kinds).
    pub crossings: Vec<Receipt>,
    pub buy_refused: String,
    pub mid_save: String,
    pub mid_tick: Tick,
}

/// Livestock and hay receipts issued since `seen`.
fn gather(w: &World, seen: &mut u32, into: &mut Vec<Receipt>) {
    for r in &w.gateway.receipts {
        if r.id >= *seen {
            if matches!(r.freight, Freight::Livestock | Freight::Fodder) {
                into.push(r.clone());
            }
            *seen = r.id + 1;
        }
    }
}

pub fn two_years(shut: bool) -> Run {
    let mut w = start();
    let start = look(&w);
    let mut flock = Vec::new();
    let mut expected = 0;
    let mut shuts = Vec::new();
    let mut windows = Vec::new();
    let mut crossings = Vec::new();
    let mut seen = w.gateway.next_receipt;
    let mut buy_refused = String::new();
    let mut mid_save = String::new();
    let mut mid_tick = 0;
    let plan = [HAY_SHUT, SALE_SHUT, SCAN_SHUT];
    for day in FIRST_DAY..LAST_DAY {
        // The day's chance of visitors, before the draw.
        w.run_until(at(day, 5, 59));
        gather(&w, &mut seen, &mut crossings);
        expected += w
            .households
            .iter()
            .filter(|h| !h.members.is_empty())
            .map(|h| visit_ppm(h.members.len(), day))
            .sum::<i64>();
        if day == FLOCK_DAY {
            w.run_until(at(day, 8, 0));
            flock = crate::soak::pasture_pub(&mut w);
        }
        for s in plan {
            if !shut || s.0 != day {
                continue;
            }
            w.run_until(shut_from(s));
            if s == SALE_SHUT {
                // Wait for visitors.
                while w.tick < at(70, 15, 0)
                    && !w
                        .visitors
                        .visits
                        .iter()
                        .any(|v| v.phase == VisitPhase::With)
                {
                    let t = w.tick + 15 * 60;
                    w.run_until(t);
                }
            }
            let from = w.tick;
            let to = from + s.2 as Tick * TICKS_PER_HOUR;
            let said_shut = said(&w.submit(Command::ShutCountyRoad { hours: s.2 }));
            let s0 = look(&w);
            if s == SALE_SHUT {
                let farm = w.sheep.flocks[0].farm;
                buy_refused = said(&w.submit(Command::BuyFlock { farm, ewes: 2 }));
                w.run_until(from + 30 * TICKS_PER_HOUR);
                gather(&w, &mut seen, &mut crossings);
                mid_save = w.save_string();
                mid_tick = w.tick;
            }
            w.run_until(to - 1);
            gather(&w, &mut seen, &mut crossings);
            let s1 = look(&w);
            shuts.push((said_shut, s0, s1));
            windows.push((from, to));
        }
    }
    w.run_until(at(LAST_DAY, 0, 0));
    gather(&w, &mut seen, &mut crossings);
    Run {
        w,
        start,
        flock,
        expected_ppm: expected,
        shuts,
        windows,
        crossings,
        buy_refused,
        mid_save,
        mid_tick,
    }
}

/// Replays what [`two_years`] did after `t.mid_tick` on a world loaded
/// from its save.
pub fn replay_from_mid(t: &Run) -> Result<World, String> {
    let mut l = World::load_string(&t.mid_save).map_err(|e| format!("{e:?}"))?;
    for &(from, to) in &t.windows {
        if from > t.mid_tick {
            l.run_until(from);
            let hours = ((to - from) / TICKS_PER_HOUR) as u32;
            l.submit(Command::ShutCountyRoad { hours })?;
        }
    }
    l.run_until(at(LAST_DAY, 0, 0));
    Ok(l)
}

#[derive(Clone, Debug, Default)]
pub struct VisitorsReport {
    pub checks: Vec<Check>,
    pub receipts: Vec<String>,
    pub visits: Vec<String>,
    pub timeline: Vec<String>,
    pub panel_shut: Vec<String>,
    pub panel_after: Vec<String>,
    pub flock: Vec<String>,
    pub save: String,
}

impl VisitorsReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

/// Ledger entries for the sheep and hay crossing.
fn sheep_moves(w: &World, from: usize, to: usize) -> (i64, i64, i64) {
    let mut bought = 0;
    let mut sold = 0;
    let mut hay = 0;
    for e in &w.ledger[from..to] {
        match e.ledger {
            Ledger::Sheep if e.from == Account::External && e.reason.starts_with("bought") => {
                bought += e.amount
            }
            Ledger::Sheep
                if e.to == Account::External
                    && (e.reason.starts_with("sold") || e.reason.starts_with("barren")) =>
            {
                sold += e.amount
            }
            Ledger::Hay if e.from == Account::External => hay += e.amount,
            _ => {}
        }
    }
    (bought, sold, hay)
}

fn hours(t: Tick) -> String {
    format!("{:.1}", t as f64 / TICKS_PER_HOUR as f64)
}

pub fn run() -> VisitorsReport {
    let mut rep = VisitorsReport::default();
    let base = two_years(false);
    let twin = two_years(true);
    visitor_checks(&mut rep, &base);
    livestock_checks(&mut rep, &base);
    shut_checks(&mut rep, &base, &twin);
    end_checks(&mut rep, &base, &twin);
    off_checks(&mut rep);
    rep.flock = base.flock.clone();
    rep.panel_shut = twin
        .shuts
        .get(1)
        .map(|s| s.2.panel.clone())
        .unwrap_or_default();
    rep.panel_after = [twin.w.gateway_lines(), twin.w.visitor_lines()].concat();
    rep.timeline = twin
        .w
        .gateway
        .log
        .iter()
        .map(|(t, l)| format!("{}: {l}", fmt_tick(*t)))
        .collect();
    rep.receipts = base
        .crossings
        .iter()
        .filter(|r| matches!(r.freight, Freight::Livestock))
        .map(|r| {
            format!(
                "| {} | {} | {} | {} | {} | {} |",
                r.id,
                r.what,
                r.from,
                r.to,
                fmt_tick(r.crossed_at),
                r.vehicle
            )
        })
        .collect();
    rep.visits = twin
        .w
        .visitors
        .visits
        .iter()
        .filter(|v| {
            twin.windows.get(1).is_some_and(|&(from, to)| {
                v.due_at >= from - 24 * TICKS_PER_HOUR && v.due_at < to + 12 * TICKS_PER_HOUR
            })
        })
        .map(|v| {
            format!(
                "| {} | {} | {} | {} | {} | {} | {:?} | {} |",
                v.id,
                twin.w.households[v.host.index()].id,
                v.people,
                fmt_tick(v.due_at),
                v.crossed_in.map(fmt_tick).unwrap_or_else(|| "-".into()),
                v.crossed_out.map(fmt_tick).unwrap_or_else(|| "-".into()),
                v.phase,
                v.note
            )
        })
        .collect();
    rep.save = twin.mid_save.clone();
    rep
}

fn visitor_checks(rep: &mut VisitorsReport, b: &Run) {
    let w = &b.w;
    let book = &w.visitors.book;
    let expected = b.expected_ppm as f64 / 1_000_000.0;
    let drawn = book.drawn as f64;
    let sd = expected.sqrt();
    rep.checks.push(check(
        "friends and relatives come as often as the survey says",
        (drawn - expected).abs() <= 3.0 * sd && book.drawn > 0,
        format!(
            "{} part{} of {PARTY} drawn over two villager years (56 days); the survey's rate ({:.2} a person a year: 293.80 million visits by 67.35 million people) expects {expected:.1} for these households (3 SD {:.1})",
            book.drawn,
            if book.drawn == 1 { "y" } else { "ies" },
            VFR_VISITS_GB as f64 / GB_PEOPLE as f64,
            3.0 * sd
        ),
    ));
    let gone: Vec<&Visit> = w
        .visitors
        .visits
        .iter()
        .filter(|v| v.phase == VisitPhase::Gone)
        .collect();
    let crossed_ok = gone.iter().all(|v| {
        let (Some(i), Some(o)) = (v.crossed_in, v.crossed_out) else {
            return false;
        };
        let tod = i % ec_sim_core::time::TICKS_PER_DAY;
        (ARRIVE_FROM..ARRIVE_FROM + ARRIVE_SPAN).contains(&tod) && o > i
    });
    let stays: Vec<Tick> = gone
        .iter()
        .filter_map(|v| Some(v.crossed_out? - v.crossed_in?))
        .collect();
    let (lo, hi) = (
        stays.iter().min().copied().unwrap_or(0),
        stays.iter().max().copied().unwrap_or(0),
    );
    let weekend = gone
        .iter()
        .filter(|v| crate::daily::weekday(v.due_at / ec_sim_core::time::TICKS_PER_DAY + 1) >= 5)
        .count();
    rep.checks.push(check(
        "each party crosses in once and out once, the same day",
        book.people_in == book.people_out
            && book.parties_in == book.parties_out
            && w.visitors_here() == 0
            && crossed_ok
            && lo >= STAY_MIN
            && hi <= STAY_MIN + STAY_SPAN + 2 * TICKS_PER_HOUR,
        format!(
            "{} part{} ({} people) crossed in and {} ({} people) crossed out; all came between 11:00 and 15:00; boundary to boundary {} to {} hours; {weekend} of {} at weekends; {} found nobody in at first",
            book.parties_in,
            if book.parties_in == 1 { "y" } else { "ies" },
            book.people_in,
            book.parties_out,
            book.people_out,
            hours(lo),
            hours(hi),
            gone.len(),
            book.nobody_in
        ),
    ));
}

fn livestock_checks(rep: &mut VisitorsReport, b: &Run) {
    let w = &b.w;
    let g = &w.gateway.stock;
    let (bought, sold, hay) = sheep_moves(w, b.start.ledger, w.ledger.len());
    let receipts_in: i64 = b
        .crossings
        .iter()
        .filter(|r| r.freight == Freight::Livestock && r.to != "the livestock market")
        .map(|r| r.amount)
        .sum();
    let receipts_out: i64 = b
        .crossings
        .iter()
        .filter(|r| r.freight == Freight::Livestock && r.to == "the livestock market")
        .map(|r| r.amount)
        .sum();
    let hay_receipts: i64 = b
        .crossings
        .iter()
        .filter(|r| r.freight == Freight::Fodder)
        .map(|r| r.amount)
        .sum();
    rep.checks.push(check(
        "every sheep bought or sold and every load of hay crosses the county road, with a receipt",
        bought > 0
            && sold > 0
            && hay > 0
            && bought == g.sheep_in as i64
            && sold == g.sheep_out as i64
            && receipts_in == bought
            && receipts_out == sold
            && hay == g.hay_kg_in
            && hay_receipts == hay,
        format!(
            "{} sheep in on the livestock haulier's lorry ({}), {} out to market ({}), in {} trip(s); {:.1} t of hay in {} load(s) ({}); the sheep and hay ledgers agree head for head and kilo for kilo",
            g.sheep_in,
            money(g.sheep_in_p),
            g.sheep_out,
            money(g.sheep_out_p),
            g.sheep_trips,
            g.hay_kg_in as f64 / 1000.0,
            g.hay_loads,
            money(g.hay_p)
        ),
    ));
}

fn shut_checks(rep: &mut VisitorsReport, base: &Run, t: &Run) {
    let w = &t.w;
    // Nothing crossed while any shut lasted.
    let mut crossed = 0;
    for (_, s0, s1) in &t.shuts {
        let (b, s, h) = sheep_moves(w, s0.ledger, s1.ledger);
        crossed += b + s + h;
        crossed += (s1.visits.parties_in - s0.visits.parties_in) as i64;
        crossed += (s1.visits.parties_out - s0.visits.parties_out) as i64;
    }
    let shut_said: Vec<String> = t.shuts.iter().map(|s| s.0.clone()).collect();
    rep.checks.push(check(
        "while the county road is shut, no sheep, hay or visitor crosses it",
        t.shuts.len() == 3
            && crossed == 0
            && shut_said
                .iter()
                .all(|s| s.starts_with("the county road is shut")),
        format!(
            "three shuts ({}); crossings while shut: {crossed}",
            t.windows
                .iter()
                .map(|&(a, b)| format!("{} to {}", fmt_tick(a), fmt_tick(b)))
                .collect::<Vec<_>>()
                .join("; ")
        ),
    ));
    if t.windows.len() < 3 {
        return;
    }
    let (hay_from, hay_to) = t.windows[0];
    let (sale_from, sale_to) = t.windows[1];
    let (scan_from, scan_to) = t.windows[2];
    // The hay shut.
    let (_, h0, h1) = &t.shuts[0];
    let hay_after = t
        .crossings
        .iter()
        .filter(|r| r.freight == Freight::Fodder && r.crossed_at >= hay_to)
        .map(|r| r.crossed_at)
        .min();
    let short_note = w
        .sheep
        .notes
        .iter()
        .find(|n| n.t >= hay_from && n.t < hay_to && n.text.contains("no hay can come"))
        .map(|n| n.text.clone());
    rep.checks.push(check(
        "no hay comes over a shut road: the flock eats what is in store, then goes short",
        h1.stock.hay_loads == h0.stock.hay_loads && hay_after.is_some(),
        format!(
            "{:.1} t in store when it shut, {:.1} t just before it opened; {}; the next load came {}",
            h0.hay_kg as f64 / 1000.0,
            h1.hay_kg as f64 / 1000.0,
            short_note.unwrap_or_else(|| "the store lasted".into()),
            hay_after.map(fmt_tick).unwrap_or_default()
        ),
    ));
    // The sale shut: visitors here stay, due visits are called off, lambs
    // and the September sale wait, a purchase is refused.
    let (_, s0, s1) = &t.shuts[1];
    let held: Vec<&Visit> = w
        .visitors
        .visits
        .iter()
        .filter(|v| s0.parties_here.contains(&v.id))
        .collect();
    let held_ok = !held.is_empty()
        && held
            .iter()
            .all(|v| v.crossed_out.is_some_and(|o| o >= sale_to));
    let off: Vec<&Visit> = w
        .visitors
        .visits
        .iter()
        .filter(|v| v.due_at >= sale_from && v.due_at < sale_to)
        .collect();
    let off_ok = !off.is_empty() && off.iter().all(|v| v.phase == VisitPhase::CalledOff);
    rep.checks.push(check(
        "visitors in the village when it shuts stay with their hosts and go once it opens; those due while it is shut never come",
        held_ok && off_ok && s1.here == s0.here,
        format!(
            "{} part{} ({} people) were here when it shut ({}), still here just before it opened, and crossed out {}; {} visit{} due while it was shut were called off (\"{}\")",
            held.len(),
            if held.len() == 1 { "y" } else { "ies" },
            s0.here,
            fmt_tick(sale_from),
            held.iter()
                .filter_map(|v| v.crossed_out)
                .map(fmt_tick)
                .collect::<Vec<_>>()
                .join(", "),
            off.len(),
            if off.len() == 1 { "" } else { "s" },
            off.first().map(|v| v.note.clone()).unwrap_or_default()
        ),
    ));
    let sold_after: Vec<&Receipt> = t
        .crossings
        .iter()
        .filter(|r| {
            r.freight == Freight::Livestock
                && r.to == "the livestock market"
                && r.what.contains("lamb")
                && r.crossed_at >= sale_to
                && r.crossed_at < sale_to + 2 * 86_400
        })
        .collect();
    let base_first = base
        .crossings
        .iter()
        .find(|r| r.freight == Freight::Livestock && r.what.contains("lamb"))
        .map(|r| r.what.clone())
        .unwrap_or_default();
    let topup_after = t
        .crossings
        .iter()
        .find(|r| {
            r.freight == Freight::Livestock
                && r.what.contains("shearling")
                && r.crossed_at >= sale_to
        })
        .map(|r| format!("{} {}", r.what, fmt_tick(r.crossed_at)));
    let base_topup = base
        .crossings
        .iter()
        .find(|r| {
            r.freight == Freight::Livestock
                && r.what.contains("shearling")
                && r.crossed_at >= sale_from
        })
        .map(|r| format!("{} {}", r.what, fmt_tick(r.crossed_at)));
    rep.checks.push(check(
        "fat lambs and the September sale wait for the haulier, and go once it opens",
        s1.fit_lambs > 0
            && !sold_after.is_empty()
            && topup_after.is_some()
            && base_topup.is_some()
            && t.buy_refused.starts_with("REFUSED the livestock haulier cannot bring them"),
        format!(
            "{} lamb(s) fit for sale were waiting just before it opened; then {}; the September purchase: {} (as it comes: {}); buying 2 more ewes while it was shut: {}; as it comes the first sale was {}",
            s1.fit_lambs,
            sold_after
                .iter()
                .map(|r| format!("{} {}", r.what, fmt_tick(r.crossed_at)))
                .collect::<Vec<_>>()
                .join("; "),
            topup_after.unwrap_or_default(),
            base_topup.unwrap_or_default(),
            t.buy_refused,
            base_first
        ),
    ));
    let (_, c0, c1) = &t.shuts[2];
    let scan = w
        .sheep
        .notes
        .iter()
        .find(|n| n.t >= scan_from && n.text.starts_with("scanned"));
    let scanned_after = scan.is_some_and(|n| n.t >= scan_to);
    let scan_note = scan.map(|n| format!("{}: {}", fmt_tick(n.t), n.text));
    let base_scan = base
        .w
        .sheep
        .notes
        .iter()
        .find(|n| n.t >= scan_from && n.text.starts_with("scanned"))
        .map(|n| format!("{}: {}", fmt_tick(n.t), n.text));
    rep.checks.push(check(
        "scanning waits for the contractor and the barren ewes for the haulier",
        !c0.scanned && !c1.scanned && scanned_after && base_scan.is_some(),
        format!(
            "not scanned while it was shut; {} (as it comes: {})",
            scan_note.unwrap_or_default(),
            base_scan.unwrap_or_default()
        ),
    ));
}

fn end_checks(rep: &mut VisitorsReport, base: &Run, t: &Run) {
    // Every sheep that left the flock left the sheep ledger once.
    let once = |w: &World| {
        let left = w
            .ledger
            .iter()
            .filter(|e| e.ledger == Ledger::Sheep && e.to == Account::External)
            .count();
        let gone = w
            .sheep
            .sheep
            .iter()
            .filter(|s| s.fate != Fate::Alive)
            .count();
        left == gone
    };
    let vb = base.w.check_invariants();
    let vt = t.w.check_invariants();
    rep.checks.push(check(
        "the books balance",
        vb.is_empty() && vt.is_empty() && once(&base.w) && once(&t.w),
        format!(
            "invariants as it comes {vb:?} and with the shuts {vt:?}; every sheep that left (sold or died) left the ledger once"
        ),
    ));
    let ok = match replay_from_mid(t) {
        Ok(l) => {
            let same = l.state_hash() == t.w.state_hash();
            (
                same && t.mid_save.contains("\nvisitors"),
                format!(
                    "loaded at {} with {} visitor(s) staying on, the later shut put in again at the same moment, ran to the end: {:016x} = {:016x}",
                    fmt_tick(t.mid_tick),
                    t.shuts[1].1.here,
                    l.state_hash(),
                    t.w.state_hash()
                ),
            )
        }
        Err(e) => (false, format!("replay failed: {e}")),
    };
    rep.checks.push(check(
        "a save made while visitors wait for the road replays the same",
        ok.0,
        ok.1,
    ));
}

fn off_checks(rep: &mut VisitorsReport) {
    let mut w = crate::soak::region(SEED, false).w;
    w.run_until(at(FIRST_DAY, 0, 0));
    let save = w.save_string();
    let no_gate = w.submit(Command::SetVisitors { on: true });
    w.submit(Command::SetGateways { on: true }).expect("on");
    w.submit(Command::SetVisitors { on: true }).expect("on");
    // A Saturday afternoon with someone visiting.
    let mut off_busy = Ok(String::new());
    for d in FIRST_DAY..FIRST_DAY + 14 {
        w.run_until(at(d, 14, 0));
        if w.visitors_here() > 0 {
            off_busy = w.submit(Command::SetVisitors { on: false });
            break;
        }
    }
    rep.checks.push(check(
        "off unless switched on, and not switched off with visitors here",
        !save.contains("\nvisitors")
            && no_gate.is_err()
            && off_busy.as_ref().is_err_and(|e| e.contains("visitor")),
        format!(
            "a world without visitors saves no visitors chunk ({}); visitors without the county road's books: {}; switching them off with visitors in the village: {}",
            !save.contains("\nvisitors"),
            said(&no_gate),
            said(&off_busy)
        ),
    ));
}

pub fn markdown(rep: &VisitorsReport, build: &str, wall: &str) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "# Section 41: visitors and livestock over the county road ({VISITORS_NAME} v{VISITORS_VERSION})\n\nBuild: {build}. Wall time: {wall}.\n\n"
    ));
    s.push_str("T-25 (part 2): \"External road/rail gateway imports goods, carries visitors/migrants/freight, accounts for capacity and receipts; interruption/recovery no duplicate deliveries or inflow.\" Brookside and Thornley's second and third villager years run twice from the same start, with the county road's books and visitors on and a flock of 30 ewes bought in the spring: as they come, and with the county road shut three times. Run it: `cargo run --release -p ec_headless -- visitors`.\n\n");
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
    s.push_str("\n## The flock (as it comes)\n\n");
    for l in &rep.flock {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str("\n## Livestock receipts (as it comes)\n\n| No. | What | From | To | Crossed | Carried by |\n|---|---|---|---|---|---|\n");
    for l in &rep.receipts {
        s.push_str(l);
        s.push('\n');
    }
    s.push_str("\n## Visits around the weekend shut\n\n| Visit | Hosts | People | Due | Crossed in | Crossed out | Now | Note |\n|---|---|---|---|---|---|---|---|\n");
    for l in &rep.visits {
        s.push_str(l);
        s.push('\n');
    }
    s.push_str("\n## The village panel just before the weekend shut ended\n\n");
    for l in &rep.panel_shut {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str("\n## And at the end\n\n");
    for l in &rep.panel_after {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str("\n## At the county road (with the shuts, latest)\n\n");
    for l in &rep.timeline {
        s.push_str(&format!("- {l}\n"));
    }
    s
}
