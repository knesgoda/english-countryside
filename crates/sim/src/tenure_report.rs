//! Section 39: who owns the homes (GP-044 part 1; G1 decision 5 part 2;
//! SYS-08, SYS-09, SYS-16).
//!
//! The blank village of Section 24 (six cottages, a shop with a flat, the
//! school, the surgery and a bus stop) with two terrace pairs and a block
//! of flats, built in Management with the regional economy, grants and
//! tenure on: newcomers buy or rent the homes, or are priced out. The same
//! village with the parish buying the flats for social rent; the village
//! built before tenure is switched on; a village whose only link to the
//! towns is a footpath (only retired people come); an owner's home sold
//! when its household is gone; a young adult who can afford nothing
//! waiting for a council home.

use crate::acceptance::Check;
use crate::model::*;
use crate::tenure::*;
use crate::works::{WorksMode, START_GRANT_P};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::at;
use ec_sim_core::{PosMm, Tick};

pub const TENURE_NAME: &str = "gp044-tenure";
pub const TENURE_VERSION: u32 = 1;
pub const TENURE_SEED: u64 = 0xEC39_0001;
/// Days the new village runs (two paydays).
pub const RUN_DAYS: u64 = 14;
/// The extra homes: two terrace pairs east of Church Lane, a block of
/// flats west of it (front, metres, rotation).
pub const TERRACES: [(i64, i64, u32); 2] = [(206, 30, 3), (206, 60, 3)];
pub const FLATS: (i64, i64, u32) = (194, 30, 1);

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

fn said(r: &Result<String, String>) -> String {
    match r {
        Ok(s) => s.clone(),
        Err(e) => format!("REFUSED {e}"),
    }
}

/// Money entries with this exact reason since tick `after`, into `to` (any
/// account if None).
fn paid(w: &World, reason: &str, after: Tick, to: Option<Account>) -> i64 {
    w.ledger
        .iter()
        .filter(|e| e.ledger == Ledger::Money && e.reason == reason && e.tick > after)
        .filter(|e| to.is_none_or(|a| e.to == a))
        .map(|e| e.amount)
        .sum()
}

fn money(p: i64) -> String {
    crate::works::pounds(p)
}

pub fn building(def: &str, (x, y, rot): (i64, i64, u32)) -> Command {
    Command::PlaceBuilding {
        def: def.into(),
        front: m(x, y),
        rot,
    }
}

fn road(a: (i64, i64), b: (i64, i64), kind: crate::geo::EdgeKind) -> Command {
    Command::BuildRoad {
        a: m(a.0, a.1),
        b: m(b.0, b.1),
        kind,
        bend: None,
        raised: false,
    }
}

/// The blank map in Management with the regional economy, grants and (if
/// `tenure`) tenure on, before anything is built.
pub fn blank(tenure: bool) -> World {
    let mut w = World::blank(TENURE_SEED);
    w.run_until(at(1, 8, 0));
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: START_GRANT_P,
    })
    .expect("works");
    w.submit(Command::SetRegionalEconomy { on: true })
        .expect("regional");
    w.submit(Command::SetGrants { on: true }).expect("grants");
    if tenure {
        w.submit(Command::SetTenure { on: true }).expect("tenure");
    }
    w
}

/// Build the village and its extra homes, all in one moment.
pub fn build(w: &mut World) {
    for (label, c) in crate::works_report::village() {
        w.submit(c).unwrap_or_else(|e| panic!("{label}: {e}"));
    }
    for t in TERRACES {
        w.submit(building("ec.terrace_pair", t)).expect("terrace");
    }
    w.submit(building("ec.flats_block", FLATS)).expect("flats");
}

/// The block of flats.
pub fn flats(w: &World) -> BuildingId {
    w.buildings
        .iter()
        .rev()
        .find(|b| w.building_defs[b.id.index()] == "ec.flats_block")
        .map(|b| b.id)
        .expect("flats")
}

/// The new village under tenure, built and run `RUN_DAYS` (`council`: the
/// parish buys the flats for social rent as soon as they are built).
pub fn village(council: bool) -> (World, Option<Result<String, String>>) {
    let mut w = blank(true);
    build(&mut w);
    let bought = council.then(|| {
        let f = flats(&w);
        w.submit(Command::BuyCouncilHomes { building: f })
    });
    w.run_until(at(RUN_DAYS + 1, 6, 0));
    (w, bought)
}

/// A village whose only way to the regional road is a footpath: no car
/// can reach it and there is no work in it, so only retired people come.
pub fn footpath_village() -> World {
    use crate::geo::EdgeKind;
    let mut w = blank(true);
    w.submit(road((300, 0), (280, 0), EdgeKind::Footpath))
        .expect("footpath");
    w.submit(road((280, 0), (100, 0), EdgeKind::Street))
        .expect("street");
    for (x, y, r) in [(110, 6, 0), (122, 6, 0), (110, -6, 2)] {
        w.submit(building("ec.cottage", (x, y, r)))
            .expect("cottage");
    }
    w.submit(building("ec.terrace_pair", (190, 6, 0)))
        .expect("terrace");
    w.run_until(at(4, 6, 0));
    w
}

/// A row of the homes table.
#[derive(Clone, Debug)]
pub struct Row {
    pub home: String,
    pub kind: String,
    pub household: String,
    pub how: String,
    pub income: String,
    pub terms: String,
}

#[derive(Clone, Debug, Default)]
pub struct TenureReport {
    pub checks: Vec<Check>,
    pub rows: Vec<Row>,
    pub council_rows: Vec<Row>,
    pub panel: Vec<String>,
    pub household_lines: Vec<String>,
    pub messages: Vec<String>,
    pub sums: Vec<String>,
    pub hash: u64,
    pub save: String,
}

impl TenureReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

fn rows(w: &World) -> Vec<Row> {
    w.tenure
        .taken
        .iter()
        .map(|t| {
            let ty = w.home_type(t.home);
            let how = match t.how {
                0 => "council home".to_string(),
                1 if t.loan_p == 0 => "bought outright".to_string(),
                1 => "bought with a mortgage".to_string(),
                _ => "rented from a landlord".to_string(),
            };
            let terms = match t.how {
                0 => format!(
                    "{} a week",
                    money(crate::content::rent_p(w.dwelling_capacity(t.home)))
                ),
                1 => format!(
                    "{} + stamp duty {}; equity {}, loan {} ({} a week)",
                    money(t.price_p),
                    money(t.sdlt_p),
                    money(t.equity_p),
                    money(t.loan_p),
                    money((annual_payment_p(t.loan_p) + 26) / 52)
                ),
                _ => format!(
                    "{} a week ({} a month)",
                    money(t.rent_p),
                    money(ty.rent_pm())
                ),
            };
            Row {
                home: w.place(t.home).name.clone(),
                kind: ty.label().into(),
                household: w.households[t.household.index()].name.clone(),
                how,
                income: format!(
                    "{} a year ({} from work); savings {}",
                    money(t.income_p * 52),
                    money(t.work_p * 52),
                    money(t.cash_p)
                ),
                terms,
            }
        })
        .collect()
}

pub fn run() -> TenureReport {
    let mut rep = TenureReport::default();
    maths_checks(&mut rep);
    market_checks(&mut rep);
    council_checks(&mut rep);
    carry_on_checks(&mut rep);
    priced_out_checks(&mut rep);
    sale_checks(&mut rep);
    waiting_checks(&mut rep);
    rep
}

fn maths_checks(rep: &mut TenureReport) {
    // Mortgage maths against floating point.
    let loan = 20_000_000;
    let a = annual_payment_p(loan);
    let r = MORTGAGE_RATE_BP as f64 / 10_000.0;
    let n = MORTGAGE_YEARS as i32;
    let fa = loan as f64 * r / (1.0 - (1.0 + r).powi(-n));
    let fb = |k: i32| loan as f64 * (1.0 + r).powi(k) - fa * ((1.0 + r).powi(k) - 1.0) / r;
    let close = |x: i64, y: f64| (x as f64 - y).abs() <= 2.0;
    let ok = close(a, fa)
        && close(balance_p(loan, 1), fb(1))
        && close(balance_p(loan, 12), fb(12))
        && balance_p(loan, MORTGAGE_YEARS) == 0
        && balance_p(loan, 0) == loan;
    rep.checks.push(check(
        "a mortgage repays over its term",
        ok,
        format!(
            "{} at 4.70% over 25 years: {} a year ({} a week); still owed after 1 year {}, after 12 {}, after 25 {} (floating point: {:.2}, {:.2}, {:.2})",
            money(loan),
            money(a),
            money((a + 26) / 52),
            money(balance_p(loan, 1)),
            money(balance_p(loan, 12)),
            money(balance_p(loan, 25)),
            fa / 100.0,
            fb(1) / 100.0,
            fb(12) / 100.0
        ),
    ));
    let cases = [
        (TERRACED_P, true, 0),
        (DETACHED_P, false, 1_363_355),
        (TERRACED_P, false, 244_742),
        (40_000_000, true, 500_000),
        (60_000_000, true, 2_000_000),
    ];
    let got: Vec<i64> = cases.iter().map(|c| sdlt_p(c.0, c.1)).collect();
    rep.checks.push(check(
        "stamp duty at the 2025 rates",
        cases.iter().zip(&got).all(|(c, g)| c.2 == *g),
        cases
            .iter()
            .zip(&got)
            .map(|(c, g)| {
                format!(
                    "{} {}: {}",
                    money(c.0),
                    if c.1 { "first-time buyer" } else { "mover" },
                    money(*g)
                )
            })
            .collect::<Vec<_>>()
            .join("; "),
    ));
    // Who can take what (a couple on the median pay and a mover's equity;
    // a lone worker at the living wage; a retired couple who sold up).
    let couple = Means {
        income_p: 2 * trade_week_p(5),
        work_p: 2 * trade_week_p(5),
        cash_p: 2_000_000,
        equity_p: MOVER_EQUITY_P,
    };
    let lone = Means {
        income_p: trade_week_p(0),
        work_p: trade_week_p(0),
        cash_p: 300_000,
        equity_p: 0,
    };
    let retired = Means {
        income_p: 2 * crate::economy::PENSION_P,
        work_p: 0,
        cash_p: 3_000_000,
        equity_p: ENGLAND_AVERAGE_P,
    };
    let kind = |o: Option<Offer>| match o {
        None => "nothing".to_string(),
        Some(Offer::Council) => "a council home".into(),
        Some(Offer::Rent { rent }) => format!("rent at {} a week", money(rent)),
        Some(Offer::Buy { loan: 0, .. }) => "buy outright".into(),
        Some(Offer::Buy { loan, .. }) => format!("buy with a {} mortgage", money(loan)),
    };
    let c_cot = market_offer(DETACHED_P, RENT_DETACHED_PM, &couple);
    let l_flat = market_offer(FLAT_P, RENT_FLAT_PM, &lone);
    let r_cot = market_offer(DETACHED_P, RENT_DETACHED_PM, &retired);
    let r_ter = market_offer(TERRACED_P, RENT_TERRACED_PM, &retired);
    rep.checks.push(check(
        "who can take which home",
        matches!(c_cot, Some(Offer::Buy { loan, .. }) if loan > 0)
            && l_flat.is_none()
            && r_cot.is_none()
            && matches!(r_ter, Some(Offer::Buy { loan: 0, .. })),
        format!(
            "a couple each on the median tenth ({} a year together) with £20,000 saved and a mover's equity: a cottage, {}; a lone worker on the living wage ({} a year) with £3,000: a flat, {}; a retired couple ({} a year) who sold an average home: a cottage, {}; a terrace house, {}",
            money(couple.income_p * 52),
            kind(c_cot),
            money(lone.income_p * 52),
            kind(l_flat),
            money(retired.income_p * 52),
            kind(r_cot),
            kind(r_ter)
        ),
    ));
}

/// The terms of each home taken obey the rules.
fn rules_hold(w: &World) -> (bool, String) {
    let mut bad = Vec::new();
    let (mut buys, mut lets, mut council) = (0, 0, 0);
    for t in &w.tenure.taken {
        let ty = w.home_type(t.home);
        match t.how {
            1 => {
                buys += 1;
                let own = t.price_p - t.loan_p;
                let ok = t.price_p == ty.price_p()
                    && t.sdlt_p == sdlt_p(t.price_p, t.equity_p == 0)
                    && (t.loan_p == 0
                        || (t.work_p > 0
                            && t.loan_p * 10 <= t.income_p * 52 * MAX_LTI_TENTHS
                            && own * 100 >= t.price_p * MIN_DEPOSIT_PCT));
                if !ok {
                    bad.push(format!("{} bought {:?}", t.household, t));
                }
            }
            2 => {
                lets += 1;
                if t.income_p * 52 < RENT_INCOME_MULTIPLE * ty.rent_pm() {
                    bad.push(format!("{} rented {:?}", t.household, t));
                }
            }
            _ => {
                council += 1;
                let m = Means {
                    income_p: t.income_p,
                    work_p: t.work_p,
                    cash_p: t.cash_p,
                    equity_p: t.equity_p,
                };
                if !in_need(market_offer(ty.price_p(), ty.rent_pm(), &m), &m) {
                    bad.push(format!("{} was not in housing need: {:?}", t.household, t));
                }
            }
        }
    }
    (
        bad.is_empty(),
        format!("{buys} bought, {lets} rented, {council} council lets; broken: {bad:?}"),
    )
}

fn market_checks(rep: &mut TenureReport) {
    let (w, _) = village(false);
    let lived: Vec<&Household> = w
        .households
        .iter()
        .filter(|h| !h.members.is_empty() && w.is_dwelling(h.home))
        .collect();
    let homes = w.places.iter().filter(|p| w.is_dwelling(p.id)).count();
    let held = lived
        .iter()
        .filter(|h| w.holding_of(h.id).is_some())
        .count();
    let v = w.check_invariants();
    rep.checks.push(check(
        "every home has an owner",
        held == lived.len() && w.tenure.council.is_empty() && v.is_empty(),
        format!(
            "{homes} homes built after tenure was on; {} lived in, every one owned or let by a landlord ({held}); no council homes; invariants: {v:?}",
            lived.len()
        ),
    ));
    let (ok, detail) = rules_hold(&w);
    rep.checks.push(check(
        "buyers and tenants within the rules",
        ok && w.tenure.book.bought > 0 && w.tenure.book.let_privately > 0,
        format!(
            "loans at most 4.5 times income, at least 10% of the price from their own money, stamp duty as due; tenants earning 30 times the monthly rent: {detail}"
        ),
    ));
    // Payday: mortgages and private rents leave the village; the parish
    // collects no rent from homes it does not own.
    let mortgage = paid(&w, "mortgage", 0, None);
    let private = paid(&w, "rent to the landlord", 0, None);
    let council_rent = paid(&w, "rent", 0, None);
    let book = &w.tenure.book;
    rep.checks.push(check(
        "payday: mortgages to the bank, rent to landlords",
        mortgage > 0
            && private > 0
            && council_rent == 0
            && mortgage == book.mortgage_p
            && private == book.private_rent_p,
        format!(
            "two paydays: mortgage payments {}, rent to landlords {}, rent to the parish {} (the parish owns no homes); council tax still to the parish",
            money(mortgage),
            money(private),
            money(council_rent)
        ),
    ));
    // Pay in the towns.
    let mut bad = Vec::new();
    let mut seen = Vec::new();
    for j in &w.transport.posts {
        let job = &w.jobs[j.index()];
        let Some(holder) = job.holder else { continue };
        let tenth = w
            .tenure
            .pay
            .binary_search_by_key(&holder, |p| p.0)
            .ok()
            .map(|i| w.tenure.pay[i].1);
        let rate = crate::content::wage_rate_p(&job.title);
        let fits = tenth.is_some_and(|t| TOWNS_TRADES[t as usize].0 == job.title);
        if !fits || rate < 1_271 {
            bad.push(format!("{} {}", job.title, holder));
        }
        seen.push(format!("{} ({}/h)", job.title, money(rate)));
    }
    seen.sort();
    seen.dedup();
    rep.checks.push(check(
        "the towns pay what jobs pay",
        bad.is_empty() && !seen.is_empty(),
        format!(
            "{} posts held, each in its holder's tenth of the pay spread, none below the living wage: {}; wrong: {bad:?}",
            w.transport.posts.iter().filter(|j| w.jobs[j.index()].holder.is_some()).count(),
            seen.join(", ")
        ),
    ));
    let cottage = w
        .buildings
        .iter()
        .find(|b| w.building_defs[b.id.index()] == "ec.cottage")
        .map(|b| b.id)
        .expect("cottage");
    let k = w.keeper_of(cottage);
    rep.checks.push(check(
        "owners keep their own homes up",
        k == crate::condition::Keeper::HomeOwners,
        format!(
            "{} is kept up by {}",
            w.buildings[cottage.index()].name,
            w.keeper_label(k)
        ),
    ));
    // Saves and replays.
    let save = w.save_string();
    let back = World::load_string(&save).expect("load");
    let mut a = w.clone();
    let mut b = back.clone();
    a.run_until(a.tick + 86_400);
    b.run_until(b.tick + 86_400);
    let has_chunk = chunk_names(&save).iter().any(|c| c == "tenure");
    rep.checks.push(check(
        "saves, loads and replays",
        back.state_hash() == w.state_hash()
            && a.state_hash() == b.state_hash()
            && back.tenure == w.tenure
            && has_chunk,
        format!(
            "loaded hash {:016x} = saved {:016x}; a day on, {:016x} = {:016x}; tenure chunk present: {has_chunk}",
            back.state_hash(),
            w.state_hash(),
            a.state_hash(),
            b.state_hash()
        ),
    ));
    rep.rows = rows(&w);
    rep.panel = w.tenure_lines();
    for h in w
        .households
        .iter()
        .filter(|h| !h.members.is_empty())
        .take(4)
    {
        if let Some(l) = w.tenure_line(h.id) {
            rep.household_lines.push(format!("{}: {l}", h.name));
        }
    }
    rep.sums.push(format!(
        "New village after {RUN_DAYS} days: {} bought ({} outright), {} rented, {} priced out, {} households drawn again; stamp duty {}, equity brought {}",
        book.bought,
        book.outright,
        book.let_privately,
        book.priced_out,
        book.redraws,
        money(book.sdlt_p),
        money(book.equity_in_p)
    ));
    rep.hash = w.state_hash();
    rep.save = save;
}

fn council_checks(rep: &mut TenureReport) {
    let (w, bought) = village(true);
    let bought = bought.expect("bought");
    let f = flats(&w);
    let homes: Vec<PlaceId> = w
        .places
        .iter()
        .filter(|p| p.building == f && w.is_dwelling(p.id))
        .map(|p| p.id)
        .collect();
    let award = w
        .grants
        .awards
        .iter()
        .find(|a| a.scheme == crate::grants::Scheme::SocialRent);
    let price = homes.len() as i64 * FLAT_P;
    let grant = homes.len() as i64 * SOCIAL_RENT_GRANT_P;
    rep.checks.push(check(
        "the parish buys the flats for social rent",
        bought.is_ok()
            && homes.iter().all(|h| w.is_council_home(*h))
            && award.is_some_and(|a| a.p == grant)
            && w.tenure.book.council_bought == homes.len() as u32,
        format!(
            "{}; {} homes at {} each = {}, Homes England grant {} ({} a home), the parish's share {}",
            bought.as_ref().map_or_else(|e| e.clone(), |s| s.clone()),
            homes.len(),
            money(FLAT_P),
            money(price),
            money(grant),
            money(SOCIAL_RENT_GRANT_P),
            money(price - grant)
        ),
    ));
    let council_lets: Vec<&Taken> = w.tenure.taken.iter().filter(|t| t.how == 0).collect();
    let (ok, detail) = rules_hold(&w);
    let lived = homes
        .iter()
        .filter(|h| {
            w.households
                .iter()
                .any(|x| x.home == **h && !x.members.is_empty())
        })
        .count();
    rep.checks.push(check(
        "council homes go to those the market prices out",
        ok && !council_lets.is_empty(),
        format!(
            "{lived} of {} flats let; every council tenant could neither buy nor rent a flat on the market and had less than £16,000 put by: {detail}",
            homes.len()
        ),
    ));
    // The rent comes to the parish.
    let rent = paid(&w, "rent", 0, Some(Account::Parish));
    rep.checks.push(check(
        "council rent to the parish",
        rent > 0 && w.tenure.council.len() == homes.len(),
        format!(
            "social rent paid to the parish over two paydays: {}",
            money(rent)
        ),
    ));
    // A lived-in building cannot be bought.
    let mut w2 = w.clone();
    let cottage = w2
        .buildings
        .iter()
        .find(|b| w2.building_defs[b.id.index()] == "ec.cottage")
        .map(|b| b.id)
        .expect("cottage");
    let r = w2.submit(Command::BuyCouncilHomes { building: cottage });
    rep.checks.push(check(
        "homes lived in are not for sale",
        r.is_err(),
        format!(
            "buying {}: {}",
            w2.buildings[cottage.index()].name,
            said(&r)
        ),
    ));
    rep.council_rows = rows(&w)
        .into_iter()
        .filter(|r| r.how == "council home")
        .collect();
    rep.messages
        .push(format!("Council homes: {}", bought.unwrap_or_default()));
}

fn carry_on_checks(rep: &mut TenureReport) {
    let mut off = blank(false);
    build(&mut off);
    off.run_until(at(4, 6, 0));
    let mut on = off.clone();
    let r = on.submit(Command::SetTenure { on: true });
    let homes = on.places.iter().filter(|p| on.is_dwelling(p.id)).count();
    let all_council = on.tenure.council.len() == homes && on.tenure.holdings.is_empty();
    let lived = on
        .households
        .iter()
        .filter(|h| !h.members.is_empty())
        .count();
    off.run_until(at(6, 6, 0));
    on.run_until(at(6, 6, 0));
    let rent = |w: &World| paid(w, "rent", at(4, 6, 0), None);
    let (a, b) = (rent(&off), rent(&on));
    rep.checks.push(check(
        "a village carries on as it was",
        r.is_ok() && all_council && a == b && a > 0,
        format!(
            "{}; {lived} households stay council tenants; Friday's rent to the parish {} with tenure, {} without",
            said(&r),
            money(b),
            money(a)
        ),
    ));
    let mut fresh = blank(false);
    let refused = {
        let mut x = World::blank(TENURE_SEED);
        x.submit(Command::SetTenure { on: true })
    };
    let saved = fresh.save_string();
    let none = !chunk_names(&saved).iter().any(|c| c == "tenure");
    fresh.run_until(fresh.tick + 60);
    rep.checks.push(check(
        "off unless switched on",
        refused.is_err() && none && !fresh.tenure.on,
        format!(
            "a world without tenure saves no tenure chunk ({none}); without the regional economy: {}",
            said(&refused)
        ),
    ));
}

fn priced_out_checks(rep: &mut TenureReport) {
    let w = footpath_village();
    let note = w.tenure.note.clone().unwrap_or_default();
    let cottages: Vec<PlaceId> = w
        .places
        .iter()
        .filter(|p| w.is_dwelling(p.id) && w.home_type(p.id) == HomeType::Detached)
        .map(|p| p.id)
        .collect();
    let empty = cottages
        .iter()
        .filter(|c| {
            !w.households
                .iter()
                .any(|h| h.home == **c && !h.members.is_empty())
        })
        .count();
    let outright = w
        .tenure
        .taken
        .iter()
        .filter(|t| t.how == 1 && t.loan_p == 0)
        .count();
    rep.checks.push(check(
        "priced out, and the panel says so",
        empty == cottages.len() && w.tenure.book.priced_out > 0 && note.contains("Priced out"),
        format!(
            "only retired people can come (no car can reach the street, no work in it); none can afford a cottage ({}, {} a month), so all {empty} stand empty; {outright} terrace house(s) bought outright by retired households who sold up; the panel: \"{note}\"",
            money(DETACHED_P),
            money(RENT_DETACHED_PM)
        ),
    ));
}

fn sale_checks(rep: &mut TenureReport) {
    let (mut w, _) = village(false);
    // At night, everyone at home.
    w.run_until(at(RUN_DAYS + 2, 2, 0));
    // A mortgaged home whose household is all grown up (children left
    // would be taken in by a relative, and the household would go on).
    let x = w
        .tenure
        .holdings
        .iter()
        .find(|x| {
            x.kind == Hold::Owned
                && x.loan_p > 0
                && w.households[x.household.index()]
                    .members
                    .iter()
                    .all(|m| is_adult(w.resident(*m).age))
        })
        .cloned()
        .expect("a mortgaged home");
    let h = x.household;
    let left = w.mortgage_left_p(&x);
    let price = w.home_type(x.home).price_p();
    let members = w.households[h.index()].members.clone();
    let mark = w.ledger.len();
    for m in &members {
        let _ = w.pass_away(*m, "the report's test");
    }
    let sale: i64 = w.ledger[mark..]
        .iter()
        .filter(|t| t.ledger == Ledger::Money && t.reason.starts_with("sale of "))
        .map(|t| t.amount)
        .sum();
    let gone = w.holding_at(x.home).is_none();
    rep.checks.push(check(
        "an owner's home is sold when they are gone",
        gone && members.iter().all(|m| w.is_gone(*m)) && sale == price - left - x.owed_p,
        format!(
            "{} ({}) died: {} sold for {}, less {} still owed on the mortgage: {} to the estate",
            w.households[h.index()].name,
            members.len(),
            w.place(x.home).name,
            money(price),
            money(left + x.owed_p),
            money(sale)
        ),
    ));
    w.run_until(w.tick + 3 * 86_400);
    let again = w.holding_at(x.home).cloned();
    rep.checks.push(check(
        "the home goes back on the market",
        again.as_ref().is_some_and(|y| y.household != h),
        match &again {
            Some(y) => format!(
                "{} {} it",
                w.households[y.household.index()].name,
                if y.kind == Hold::Owned {
                    "bought"
                } else {
                    "rented"
                }
            ),
            None => "nobody has taken it".into(),
        },
    ));
}

fn waiting_checks(rep: &mut TenureReport) {
    let (mut w, _) = village(false);
    w.submit(Command::SetSettlement {
        enabled: false,
        max_households: 0,
    })
    .expect("settlement");
    // A grown-up child with no work wants a home of their own.
    let kid = w
        .residents
        .iter()
        .find(|r| {
            r.state != ResState::Gone
                && !is_adult(r.age)
                && w.households[r.household.index()].members.len() >= 3
        })
        .map(|r| r.id)
        .expect("a child");
    w.residents[kid.index()].age = 19;
    w.residents[kid.index()].seeking_work = false;
    let moved = w.want_own_home(kid);
    let note = w.resident(kid).last_note.clone();
    // The parish builds a terrace pair and buys it for social rent.
    let t = w.submit(building("ec.terrace_pair", (194, 60, 1)));
    let b = w.buildings.last().map(|b| b.id).expect("terrace");
    let r = w.submit(Command::BuyCouncilHomes { building: b });
    w.run_until(w.tick + 2 * 86_400);
    let home = w.resident(kid).home;
    rep.checks.push(check(
        "a young adult waits for a home they can afford",
        !moved && t.is_ok() && r.is_ok() && w.is_council_home(home) && w.place(home).building == b,
        format!(
            "{} (19, no work): \"{note}\"; then {}; next night they moved to {}, a council home",
            w.resident(kid).name,
            said(&r),
            w.place(home).name
        ),
    ));
}

pub fn markdown(rep: &TenureReport, build: &str, wall: &str) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "# Section 39: who owns the homes ({TENURE_NAME} v{TENURE_VERSION})\n\nBuild: {build}. Wall time: {wall}.\n\n"
    ));
    s.push_str("GP-044 \"Housing policies\" (part 1): homes have owners. Council homes are let at social rent to households the market prices out; homes built by others are bought with a mortgage or outright, or let by landlords, and households take only what they can afford. The towns pay what jobs pay. Run it: `cargo run --release -p ec_headless -- tenure`.\n\n");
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
    s.push_str("\n## Who took which home (the new village, 2026 money)\n\n| Home | Kind | Household | How | Household income | Terms |\n|---|---|---|---|---|---|\n");
    for r in &rep.rows {
        s.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} |\n",
            r.home, r.kind, r.household, r.how, r.income, r.terms
        ));
    }
    s.push_str("\n## Council tenants (the parish bought the flats)\n\n| Home | Household | Household income | Rent |\n|---|---|---|---|\n");
    for r in &rep.council_rows {
        s.push_str(&format!(
            "| {} | {} | {} | {} |\n",
            r.home, r.household, r.income, r.terms
        ));
    }
    s.push_str("\n## Village panel\n\n");
    for l in &rep.panel {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str("\n## Household panels\n\n");
    for l in &rep.household_lines {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str("\n## Messages\n\n");
    for l in &rep.messages {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str(&format!("\nState hash (new village): {:016x}\n", rep.hash));
    s
}

/// The chunks a save holds, from its manifest.
pub fn chunk_names(save: &str) -> Vec<String> {
    let mut lines = save.lines();
    let n: usize = lines
        .next()
        .and_then(|l| l.split(' ').nth(2))
        .and_then(|n| n.parse().ok())
        .unwrap_or(0);
    lines
        .take(n)
        .map(|l| l.split(' ').next().unwrap_or("").to_string())
        .collect()
}
