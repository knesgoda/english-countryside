//! T-07 economy check, G1 slice (PRD SYS-09/10): stock purchases, wages and
//! shipment transfers reconcile. The T-05 village (built from a blank map,
//! households invited) trades for two weeks. On the second Monday the county
//! road junction is closed before the wholesaler calls and reopened at noon,
//! so one crate waits at the county road with a reason and is then delivered
//! exactly once. Shared by the test suite and the headless runner.
//!
//! The check keeps its own records (who was at work each minute, who was
//! behind the counter each minute) and compares them with what the
//! simulation paid and sold, rather than trusting the simulation's books.

use crate::acceptance::Check;
use crate::economy::{CARRIAGE_P, PRICE_CEILING_PCT, PRICE_FLOOR_PCT, PRICE_STEP_UP_PCT};
use crate::geo::EdgeKind;
use crate::model::*;
use crate::t05::{self, COUNTY_JUNCTION};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_hm, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};
use ec_sim_economy::finance::BusinessKind;
use std::collections::BTreeMap;

pub const T07_SEED: u64 = 0xEC00_07EC_0001;
pub const T07_NAME: &str = "t07-village-economy";
pub const T07_VERSION: u32 = 1;
pub const T07_DAYS: u64 = 14;
/// From the second Monday, the first morning a crate is due: the county road
/// junction closes at 05:30 and reopens at 12:00.
pub const CLOSURE_DAY: u64 = 8;
pub const CLOSED_AT: (u64, u64) = (5, 30);
pub const REOPENED_AT: (u64, u64) = (12, 0);
/// The save taken while the crate waits.
pub const SAVE_AT: (u64, u64) = (9, 0);

const MIN: Tick = TICKS_PER_MINUTE;

#[derive(Clone, Debug, Default)]
pub struct T07Report {
    pub seed: u64,
    pub checks: Vec<Check>,
    pub player_actions: Vec<String>,
    /// The held crate's history.
    pub held_crate: Vec<String>,
    /// End-of-run books in plain words.
    pub books: Vec<String>,
    /// Per payday: (day, employee, sampled minutes, paid pence, expected pence).
    pub wage_rows: Vec<(u64, String, u64, i64, i64)>,
    pub final_hash: u64,
    pub hourly_checks: u64,
}

impl T07Report {
    fn check(&mut self, name: &str, pass: bool, detail: impl Into<String>) {
        self.checks.push(Check {
            name: name.into(),
            pass,
            detail: detail.into(),
        });
    }
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

/// The check's own observations, made a minute at a time.
#[derive(Default)]
struct Watch {
    /// Employee minutes at work inside their shift since the last payday.
    minutes: BTreeMap<ResidentId, u64>,
    /// Shop place -> minutes when someone who works there was in.
    staffed: BTreeMap<PlaceId, Vec<bool>>,
    hourly: u64,
    violations: Vec<String>,
    ledger_seen: usize,
    /// (tick, shop place) of every retail sale.
    sales: Vec<(Tick, PlaceId)>,
}

fn observe(w: &World, watch: &mut Watch) {
    let minute = (w.tick / MIN) as usize;
    let day = w.tick / TICKS_PER_DAY + 1;
    let wd = crate::daily::weekday(day);
    let tod = w.tick % TICKS_PER_DAY;
    for j in &w.jobs {
        let Some(r) = j.holder else { continue };
        if w.resident(r).state != ResState::At(j.place) && !is_carting(w, r, j.place) {
            continue;
        }
        if j.days & (1 << wd) != 0
            && j.start_tod <= tod
            && tod < j.end_tod
            && !w.is_proprietor_job(j.id)
        {
            *watch.minutes.entry(r).or_default() += 1;
        }
    }
    for s in &w.shops {
        let v = watch.staffed.entry(s.place).or_default();
        if v.len() <= minute {
            v.resize(minute + 1, false);
        }
        v[minute] = w.staffed_now(s.place);
    }
    for e in &w.ledger[watch.ledger_seen..] {
        if e.reason == "retail sale" && e.ledger == Ledger::Money {
            if let Account::ShopTill(s) = e.to {
                watch.sales.push((e.tick, w.shops[s.index()].place));
            }
        }
    }
    watch.ledger_seen = w.ledger.len();
    if w.tick.is_multiple_of(TICKS_PER_HOUR) {
        watch.hourly += 1;
        for v in w.check_invariants() {
            watch.violations.push(format!("{}: {v}", fmt_hm(w.tick)));
        }
        // Reserved orders are not stock anywhere yet.
        for o in &w.finance.orders {
            if o.reserved()
                && w.ledger.iter().any(|e| {
                    e.ledger == Ledger::Stock && o.shipment.is_some_and(|s| e.reference == Some(s))
                })
            {
                watch.violations.push(format!(
                    "{}: reserved {} already has stock",
                    fmt_hm(w.tick),
                    o.id
                ));
            }
        }
    }
}

/// The carter is out with the yard's cart: still at work.
fn is_carting(w: &World, r: ResidentId, place: PlaceId) -> bool {
    matches!(w.resident(r).state, ResState::WithCart { from, .. } if from == place)
}

fn run_watched(w: &mut World, to: Tick, watch: &mut Watch, rep: &mut T07Report, prev: &mut Prev) {
    while w.tick < to {
        let next = (w.tick + MIN).min(to);
        w.run_until(next);
        observe(w, watch);
        if w.finance.paydays > prev.paydays {
            settle_payday(w, watch, rep, prev);
        }
    }
}

/// What the check remembers between paydays.
#[derive(Default)]
struct Prev {
    paydays: u64,
    ledger_at_payday: usize,
    wage_ok: bool,
    wage_detail: Vec<String>,
    parish_ok: bool,
    parish_detail: Vec<String>,
}

/// Compare a payday's wages and parish books with the ledger and with the
/// check's own minutes.
fn settle_payday(w: &World, watch: &mut Watch, rep: &mut T07Report, prev: &mut Prev) {
    prev.paydays = w.finance.paydays;
    let day = w.tick / TICKS_PER_DAY + 1;
    let entries = &w.ledger[prev.ledger_at_payday..];
    let payday_tick = entries
        .iter()
        .rev()
        .find(|e| e.reason == "wages" || e.reason == "rent")
        .map(|e| e.tick);
    let at_payday: Vec<_> = entries
        .iter()
        .filter(|e| Some(e.tick) == payday_tick)
        .collect();
    // Wages: each employee's household got rate x minutes they were seen at work.
    let mut by_household: BTreeMap<HouseholdId, (i64, i64, Vec<String>)> = BTreeMap::new();
    for (r, mins) in std::mem::take(&mut watch.minutes) {
        let res = w.resident(r);
        let job = res.job.expect("employee");
        let rate = crate::content::wage_rate_p(&w.jobs[job.index()].title);
        let e = by_household.entry(res.household).or_default();
        e.0 += mins as i64 * rate / 60;
        // A minute either side at each end of each day's stint.
        e.1 += 7 * 2 * rate / 60 + 2;
        e.2.push(format!("{} {} min", res.name, mins));
        rep.wage_rows
            .push((day, res.name.clone(), mins, 0, mins as i64 * rate / 60));
    }
    for (h, (expected, tol, who)) in by_household {
        let paid: i64 = at_payday
            .iter()
            .filter(|e| e.reason == "wages" && e.to == Account::Household(h))
            .map(|e| e.amount)
            .sum();
        for row in rep.wage_rows.iter_mut().filter(|r| r.0 == day && r.3 == 0) {
            if who.iter().any(|x| x.starts_with(&row.1)) {
                row.3 = paid;
            }
        }
        let ok = (paid - expected).abs() <= tol;
        prev.wage_ok &= ok;
        prev.wage_detail.push(format!(
            "day {day} {}: paid {} for {} (expected {}±{})",
            w.households[h.index()].name,
            crate::economy::money(paid),
            who.join(", "),
            crate::economy::money(expected),
            crate::economy::money(tol)
        ));
    }
    // Nobody is paid a wage for a proprietor's job.
    for e in at_payday.iter().filter(|e| e.reason == "wages") {
        if let Account::Household(h) = e.to {
            let only_owners = w.households[h.index()]
                .members
                .iter()
                .all(|m| w.resident(*m).job.is_none_or(|j| w.is_proprietor_job(j)));
            if only_owners {
                prev.wage_ok = false;
                prev.wage_detail
                    .push(format!("wages paid to proprietors' household {h}"));
            }
        }
    }
    // The parish's books for the week are exactly its ledger entries.
    let p = &w.finance.parish.last_week;
    let sum = |reason: &str, to_parish: bool| -> i64 {
        at_payday
            .iter()
            .filter(|e| e.reason == reason)
            .filter(|e| {
                if to_parish {
                    e.to == Account::Parish
                } else {
                    e.from == Account::Parish
                }
            })
            .map(|e| e.amount)
            .sum()
    };
    let rows = [
        (
            "rent",
            p.rent_p,
            sum("rent", true) + sum("rent arrears", true),
        ),
        ("council tax", p.council_tax_p, sum("council tax", true)),
        ("business rates", p.rates_p, sum("business rates", true)),
        (
            "education grant",
            p.grant_p,
            sum("county education grant", true),
        ),
        ("school wages", p.school_wages_p, sum("wages", false)),
        ("road upkeep", p.upkeep_p, sum("road upkeep", false)),
    ];
    for (what, book, ledger) in rows {
        if book != ledger {
            prev.parish_ok = false;
        }
        prev.parish_detail
            .push(format!("day {day} {what}: books {book} ledger {ledger}"));
    }
    prev.ledger_at_payday = w.ledger.len();
}

fn shop_business(w: &World) -> (ShopId, BusinessId) {
    let s = w.shops[0].id;
    (s, w.business_of_shop(s).expect("shop business"))
}

/// Run the whole T-07 script and check it, twice: identical both times.
pub fn run() -> T07Report {
    let mut rep = run_with(T07_SEED);
    let again = run_with(T07_SEED);
    rep.check(
        "two runs from the same seed end identically",
        again.final_hash == rep.final_hash,
        format!("{:016x} vs {:016x}", rep.final_hash, again.final_hash),
    );
    rep
}

pub fn run_with(seed: u64) -> T07Report {
    let (mut w, _refs) = t05::build(seed);
    let mut rep = T07Report {
        seed,
        ..Default::default()
    };
    let mut watch = Watch::default();
    let mut prev = Prev {
        wage_ok: true,
        parish_ok: true,
        ..Default::default()
    };
    let (shop, shop_biz) = shop_business(&w);
    let kinds: Vec<BusinessKind> = w.finance.businesses.iter().map(|b| b.kind).collect();
    rep.check(
        "a village built from a blank map trades",
        w.finance.enabled
            && [
                BusinessKind::Shop,
                BusinessKind::Pub,
                BusinessKind::Workshop,
                BusinessKind::Carrier,
            ]
            .iter()
            .all(|k| kinds.contains(k)),
        format!("businesses: {kinds:?}; the school is run by the parish"),
    );

    // Week one; then, from the second Monday, the first morning a crate is
    // due at the county road, the junction is closed half an hour before the
    // wholesaler calls.
    let mut day = CLOSURE_DAY;
    loop {
        run_watched(
            &mut w,
            at(day, CLOSED_AT.0, CLOSED_AT.1),
            &mut watch,
            &mut rep,
            &mut prev,
        );
        let due = at(day, 6, 0);
        if w.finance
            .orders
            .iter()
            .any(|o| o.shop == shop && o.reserved() && o.due_at == due)
            || day >= T07_DAYS - 3
        {
            break;
        }
        day += 1;
    }
    let closure_day = day;
    let stub = t05::road_between(&w, COUNTY_JUNCTION.0, COUNTY_JUNCTION.1)
        .expect("county road junction built");
    let res = w.submit(Command::RemoveRoad { road: stub });
    rep.player_actions.push(format!(
        "{} remove the county road junction: {res:?}",
        fmt_hm(w.tick)
    ));
    let saved_at = at(closure_day, SAVE_AT.0, SAVE_AT.1);
    run_watched(&mut w, saved_at, &mut watch, &mut rep, &mut prev);
    // While closed: a crate waits at the county road, and the shop says why.
    let held = w
        .shipments
        .iter()
        .find(|s| s.shop == shop && s.committed_at.is_none() && s.blocked.is_some())
        .map(|s| s.id);
    let reason = w.shortage_reason(shop);
    rep.check(
        "the closed road holds the crate at the county road, with a reason",
        held.is_some() && reason.starts_with("the delivery is held"),
        format!("{held:?}: {reason}"),
    );
    let save = w.save_string();
    let reopened = at(closure_day, REOPENED_AT.0, REOPENED_AT.1);
    let reopen = |w: &mut World, rep: &mut T07Report| {
        let res = w.submit(Command::BuildRoad {
            a: m(COUNTY_JUNCTION.0 .0, COUNTY_JUNCTION.0 .1),
            b: m(COUNTY_JUNCTION.1 .0, COUNTY_JUNCTION.1 .1),
            kind: EdgeKind::Street,
            bend: None,
            raised: false,
        });
        rep.player_actions.push(format!(
            "{} rebuild the county road junction: {res:?}",
            fmt_hm(w.tick)
        ));
    };
    run_watched(&mut w, reopened, &mut watch, &mut rep, &mut prev);
    reopen(&mut w, &mut rep);
    let end = at(T07_DAYS + 1, 0, 0);
    run_watched(&mut w, end, &mut watch, &mut rep, &mut prev);
    rep.final_hash = w.state_hash();
    rep.hourly_checks = watch.hourly;

    // The held crate: delivered once, after the road reopened.
    if let Some(sid) = held {
        let sh = w.shipment(sid);
        let commits = w
            .ledger
            .iter()
            .filter(|e| e.reference == Some(sid) && e.reason == "delivery")
            .count();
        rep.held_crate = sh
            .history
            .iter()
            .map(|(t, m)| format!("{} {m}", fmt_hm(*t)))
            .collect();
        rep.check(
            "after the road reopens the same crate is delivered exactly once",
            commits == 1 && sh.committed_at.is_some_and(|t| t >= reopened),
            format!(
                "{sid}: {commits} delivery commit(s), committed {}",
                sh.committed_at.map(fmt_hm).unwrap_or_default()
            ),
        );
    } else {
        rep.check(
            "after the road reopens the same crate is delivered exactly once",
            false,
            "no crate was held",
        );
    }

    // Stock reaches the shelf only by delivery, carried by the carter from the county road.
    let carter = w
        .jobs
        .iter()
        .find(|j| j.title == "Carter")
        .and_then(|j| j.holder);
    let gw = w.gateway_place();
    let shelf_in: Vec<&str> = w
        .ledger
        .iter()
        .filter(|e| e.ledger == Ledger::Stock && e.to == Account::Shelf(shop))
        .map(|e| e.reason.as_str())
        .collect();
    let delivered: Vec<&Shipment> = w
        .shipments
        .iter()
        .filter(|s| s.committed_at.is_some())
        .collect();
    let by_carter = delivered
        .iter()
        .all(|s| s.carter == carter && Some(s.depot) == gw);
    rep.check(
        "shop stock arrives only by delivery, fetched from the county road by the carter",
        by_carter
            && !delivered.is_empty()
            && shelf_in
                .iter()
                .all(|r| *r == "delivery" || *r == "opening stock"),
        format!(
            "{} crates delivered by {}; shelf stock came from {:?}",
            delivered.len(),
            carter
                .map(|c| w.resident(c).name.clone())
                .unwrap_or_default(),
            {
                let mut k: Vec<&str> = shelf_in.clone();
                k.sort();
                k.dedup();
                k
            }
        ),
    );

    // Every crate: bought once, carried once, shelved once, units agree.
    let wholesale = w
        .business(shop_biz)
        .retail
        .as_ref()
        .map(|r| r.wholesale_p)
        .unwrap_or_default();
    let mut bad = Vec::new();
    let mut arrived = 0;
    for o in &w.finance.orders {
        let Some(sid) = o.shipment else { continue };
        arrived += 1;
        let of = |reason: &str| -> Vec<i64> {
            w.ledger
                .iter()
                .filter(|e| e.reference == Some(sid) && e.reason == reason)
                .map(|e| e.amount)
                .collect()
        };
        let ok = of("wholesale purchase") == vec![o.bought * wholesale]
            && of("carriage") == vec![CARRIAGE_P]
            && of("regional wholesale delivery") == vec![o.bought]
            && (w.shipment(sid).committed_at.is_none() || of("delivery") == vec![o.bought]);
        if !ok {
            bad.push(o.id.to_string());
        }
    }
    let undelivered = w
        .finance
        .orders
        .iter()
        .filter(|o| o.placed_at < at(T07_DAYS - 1, 0, 0))
        .filter(|o| {
            o.reserved()
                || o.shipment
                    .is_some_and(|s| w.shipment(s).committed_at.is_none())
        })
        .count();
    rep.check(
        "every crate is bought once, carried once and shelved once",
        bad.is_empty() && arrived > 0 && undelivered == 0,
        format!(
            "{} orders, {arrived} arrived, mismatched {bad:?}, older orders still undelivered {undelivered}",
            w.finance.orders.len()
        ),
    );

    rep.check(
        "money and stock reconcile with the ledger every hour",
        watch.violations.is_empty() && watch.hourly > 0,
        if watch.violations.is_empty() {
            format!("{} hourly checks, no violations", watch.hourly)
        } else {
            watch
                .violations
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join("; ")
        },
    );

    let paydays = w.finance.paydays;
    rep.check(
        "wages match the time each employee was seen at work",
        prev.wage_ok && paydays == 2 && !prev.wage_detail.is_empty(),
        prev.wage_detail.join("; "),
    );

    rep.check(
        "the parish ledger reconciles with its weekly books",
        prev.parish_ok && paydays == 2,
        format!(
            "parish account {}; {}",
            crate::economy::money(w.finance.parish.cash_p),
            prev.parish_detail.join("; ")
        ),
    );

    // Owners are paid from profit.
    let drawn: Vec<String> = w
        .ledger
        .iter()
        .filter(|e| e.reason == "owner's drawings")
        .filter_map(|e| match e.to {
            Account::Household(h) => Some(w.households[h.index()].name.clone()),
            _ => None,
        })
        .fold(Vec::new(), |mut v, n| {
            if !v.contains(&n) {
                v.push(n)
            }
            v
        });
    rep.check(
        "owners take profit as drawings, not wages",
        !drawn.is_empty(),
        format!("drawings paid to {drawn:?}"),
    );

    // Sales only while someone who works there was in.
    let shop_place = w.shops[shop.index()].place;
    let unstaffed: Vec<String> = watch
        .sales
        .iter()
        .filter(|(t, p)| {
            let v = &watch.staffed[p];
            let i = (*t / MIN) as usize;
            !(v.get(i).copied().unwrap_or(false) || v.get(i + 1).copied().unwrap_or(false))
        })
        .map(|(t, _)| fmt_hm(*t))
        .collect();
    let refused = w
        .residents
        .iter()
        .flat_map(|r| r.exceptions.iter())
        .filter(|e| e.1.contains("no one behind the counter"))
        .count();
    rep.check(
        "the shop only sells while someone who works there is in",
        unstaffed.is_empty() && watch.sales.iter().any(|s| s.1 == shop_place),
        format!(
            "{} sales, {} while unstaffed {unstaffed:?}; {refused} visits found nobody behind the counter",
            watch.sales.len(),
            unstaffed.len()
        ),
    );

    // Nobody went without a meal.
    let mut hungry = Vec::new();
    for h in &w.households {
        for d in 2..=T07_DAYS {
            let (a, b) = ((d - 1) * TICKS_PER_DAY, d * TICKS_PER_DAY);
            let eaten: i64 = w
                .ledger
                .iter()
                .filter(|e| e.tick >= a && e.tick < b)
                .filter(|e| e.reason == "eaten" && e.from == Account::Pantry(h.id))
                .map(|e| e.amount)
                .sum();
            if eaten < h.members.len() as i64 {
                hungry.push(format!("{} day {d}: {eaten}/{}", h.name, h.members.len()));
            }
        }
    }
    rep.check(
        "every household eats every day, including through the closure",
        hungry.is_empty(),
        if hungry.is_empty() {
            format!("{} households x {} days", w.households.len(), T07_DAYS - 1)
        } else {
            hungry.join("; ")
        },
    );

    // Prices stay in bounds and move gradually.
    let r = w.business(shop_biz).retail.clone().unwrap_or_default();
    let (lo, hi) = (
        r.wholesale_p * PRICE_FLOOR_PCT / 100,
        r.wholesale_p * PRICE_CEILING_PCT / 100,
    );
    let mut last = crate::economy::OPENING_PRICE_P;
    let mut ok = true;
    for (_, (p, _)) in &r.price_log {
        ok &= *p >= lo && *p <= hi && (*p - last).abs() <= last * PRICE_STEP_UP_PCT / 100 + 1;
        last = *p;
    }
    rep.check(
        "shop prices stay within bounds and move in small steps",
        ok && (lo..=hi).contains(&w.shops[shop.index()].price_p),
        format!(
            "price {} within {}-{}; changes {:?}",
            w.shops[shop.index()].price_p,
            lo,
            hi,
            r.price_log
        ),
    );

    // Save while the crate waits, load, continue: identical.
    let mut w2 = World::load_string(&save).expect("mid-closure save loads");
    let mut rep2 = T07Report::default();
    let mut prev2 = Prev::default();
    let mut watch2 = Watch::default();
    run_watched(&mut w2, reopened, &mut watch2, &mut rep2, &mut prev2);
    reopen(&mut w2, &mut rep2);
    w2.run_until(end);
    rep.check(
        "a save taken while the crate waits continues identically",
        w2.state_hash() == rep.final_hash,
        format!("{:016x} vs {:016x}", w2.state_hash(), rep.final_hash),
    );

    rep.books.push(format!("Two weeks on, {}:", fmt_hm(w.tick)));
    for b in &w.finance.businesses {
        for l in w.business_lines(b.id) {
            rep.books.push(format!("  {l}"));
        }
    }
    for l in w.parish_lines() {
        rep.books.push(format!("  {l}"));
    }
    for h in &w.households {
        rep.books.push(format!(
            "  {}: {} in hand",
            h.name,
            crate::economy::money(h.cash_p)
        ));
        for l in w.budget_lines(h.id) {
            rep.books.push(format!("    {l}"));
        }
    }
    rep
}
