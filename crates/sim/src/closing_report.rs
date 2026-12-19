//! Section 94 evidence: shops, pubs and workshops demolished, their
//! businesses wound down (GP-094 part 2). `ec_headless closing`.
//!
//! The Section 42 region (seed 0xEC37_0001) in Creative, with two
//! workshops and a shop with a flat built in Thornley and a day to hire.
//! At midnight (nobody at work) the pub, the new shop and a workshop come
//! down; then a week runs. Checked: what was in hand goes to the owner,
//! wages worked are paid, stock is sold off, orders are called off, the
//! staff are out of work and look again, nobody is hired or goes there
//! after, no rates are charged, and money and stock are still conserved.

use crate::acceptance::Check;
use crate::demolition::{CLOSING_MONEY, CLOSING_STOCK};
use crate::model::{Account, PlaceKind};
use crate::world::{Command, World};
use ec_sim_core::ids::{BuildingId, BusinessId, PlaceId, ResidentId};
use ec_sim_core::time::TICKS_PER_DAY;
use ec_sim_core::PosMm;
use ec_sim_folk::people::ResState;

pub const SEED: u64 = 0xEC37_0001;
/// Where the new premises go: Thornley's street, south side.
pub const WORKSHOPS: [i64; 2] = [-2300, -2330];
pub const SHOP_X: i64 = -2360;
pub const SOUTH_Y: i64 = -106;

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

pub struct ClosingReport {
    pub checks: Vec<Check>,
    pub said: Vec<String>,
}

impl ClosingReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn place(w: &mut World, def: &str, x: i64) -> BuildingId {
    w.submit(Command::PlaceBuilding {
        def: def.into(),
        front: PosMm::new(x * 1000, SOUTH_Y * 1000, 0),
        rot: 2,
    })
    .unwrap_or_else(|e| panic!("{def} at {x}: {e}"));
    BuildingId(w.buildings.len() as u32 - 1)
}

/// The region in Creative with the new premises, a day after they open.
pub fn world() -> (World, Vec<BuildingId>) {
    let mut w = crate::soak::region(SEED, false).w;
    w.submit(Command::SetPublicWorks {
        mode: crate::works::WorksMode::Creative,
        grant_p: 0,
    })
    .expect("creative");
    let mut new = vec![];
    for x in WORKSHOPS {
        new.push(place(&mut w, "ec.workshop", x));
    }
    // The shop opens late in the day, so its opening stock is still on the
    // shelf at midnight.
    let day = ec_sim_core::time::day_of(w.tick);
    w.run_until(ec_sim_core::time::at(day, 18, 30));
    new.push(place(&mut w, "ec.shop_with_flat", SHOP_X));
    // To the next midnight: a day of hiring, and nobody at work.
    w.run_until(ec_sim_core::time::at(day + 1, 0, 0));
    (w, new)
}

fn places_of(w: &World, b: BuildingId) -> Vec<PlaceId> {
    w.places
        .iter()
        .filter(|p| p.building == b)
        .map(|p| p.id)
        .collect()
}

fn business_of(w: &World, b: BuildingId) -> BusinessId {
    let ps = places_of(w, b);
    w.finance
        .businesses
        .iter()
        .find(|x| ps.contains(&x.place))
        .map(|x| x.id)
        .expect("a business")
}

fn staff(w: &World, b: BuildingId) -> Vec<ResidentId> {
    let ps = places_of(w, b);
    w.jobs
        .iter()
        .filter(|j| ps.contains(&j.place))
        .filter_map(|j| j.holder)
        .collect()
}

pub fn run() -> ClosingReport {
    let mut rep = ClosingReport {
        checks: vec![],
        said: vec![],
    };
    let (mut w, new) = world();
    let pub_b = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::Pub)
        .map(|p| p.building)
        .expect("a pub");
    let shop_b = new[2];
    let work_b = new[0];

    // 1. Refused while someone lives above, with the reason.
    let lived_shop = w
        .places
        .iter()
        .find(|p| {
            p.kind == PlaceKind::Shop
                && w.households
                    .iter()
                    .any(|h| !h.members.is_empty() && w.place(h.home).building == p.building)
        })
        .map(|p| p.building)
        .expect("a lived-over shop");
    let lived = w.clone().submit(Command::Demolish {
        building: lived_shop,
    });
    let school = w
        .places
        .iter()
        .find(|p| {
            matches!(
                p.kind,
                PlaceKind::Station | PlaceKind::BusStop | PlaceKind::TramStop
            ) && w.buildings.iter().any(|b| b.id == p.building)
        })
        .map(|p| p.building)
        .expect("a station or stop");
    let school_r = w.clone().submit(Command::Demolish { building: school });
    rep.checks.push(check(
        "Refused with the reason: people living above the shop; a station or stop (not yet)",
        lived.as_ref().is_err_and(|e| e.contains("live at"))
            && school_r
                .as_ref()
                .is_err_and(|e| e.contains("is a public building")),
        format!("{lived:?}; {school_r:?}"),
    ));

    // 2. The pub: what it had goes to its owner, its staff out of work.
    let biz = business_of(&w, pub_b);
    let owner = w.owner_of(biz);
    let acct = w.business_account(biz);
    let in_hand = w.balance(acct);
    let owner_before = owner.map(|h| w.households[h.index()].cash_p);
    let pub_staff = staff(&w, pub_b);
    let r = w.submit(Command::Demolish { building: pub_b });
    let owner_after = owner.map(|h| w.households[h.index()].cash_p);
    let to_owner: i64 = w
        .ledger
        .iter()
        .filter(|e| e.reason == CLOSING_MONEY && e.from == acct)
        .map(|e| e.amount)
        .sum();
    let out = pub_staff
        .iter()
        .all(|r| w.resident(*r).job.is_none() && w.resident(*r).seeking_work);
    rep.checks.push(check(
        "The pub comes down: what it had in hand goes to its owner, and its staff are out of work and looking",
        r.is_ok()
            && w.balance(acct) == 0
            && to_owner > 0
            && owner.is_some()
            && owner_after.unwrap_or(0) >= owner_before.unwrap_or(0) + to_owner.min(in_hand)
            && !pub_staff.is_empty()
            && out,
        format!(
            "\"{}\"; {} in hand, {} to the owner; staff {:?}",
            r.clone().unwrap_or_else(|e| e),
            w.money_of_day(in_hand),
            w.money_of_day(to_owner),
            pub_staff
        ),
    ));
    rep.said.push(r.unwrap_or_else(|e| e));

    // 3. The shop: stock sold off, orders called off, money settled.
    let sbiz = business_of(&w, shop_b);
    let sid = w.business(sbiz).shop.expect("a shop");
    let shelf = w.shops[sid.index()].shelf_units;
    let stock_before = w.stock_total();
    let shop_staff = staff(&w, shop_b);
    let r = w.submit(Command::Demolish { building: shop_b });
    let sold_off: i64 = w
        .ledger
        .iter()
        .filter(|e| e.reason == CLOSING_STOCK && e.from == Account::Shelf(sid))
        .map(|e| e.amount)
        .sum();
    let reserved = w
        .finance
        .orders
        .iter()
        .any(|o| o.shop == sid && o.reserved());
    rep.checks.push(check(
        "The shop comes down: its stock is sold off, nothing stays on order, its till is emptied and its staff are out of work",
        r.is_ok()
            && shelf > 0
            && sold_off == shelf
            && w.shops[sid.index()].shelf_units == 0
            && w.stock_total() == stock_before - shelf
            && !reserved
            && w.shops[sid.index()].till_p == 0
            && shop_staff.iter().all(|r| w.resident(*r).job.is_none()),
        format!(
            "\"{}\"; {shelf} units on the shelf, {sold_off} sold off; {} on its staff",
            r.clone().unwrap_or_else(|e| e),
            shop_staff.len()
        ),
    ));
    rep.said.push(r.unwrap_or_else(|e| e));

    // 4. A workshop: the day's wages are paid now, not on payday.
    let work_staff = staff(&w, work_b);
    let wbiz = business_of(&w, work_b);
    let wacct = w.business_account(wbiz);
    let wjobs: Vec<_> = {
        let ps = places_of(&w, work_b);
        w.jobs
            .iter()
            .filter(|j| ps.contains(&j.place))
            .map(|j| j.id)
            .collect()
    };
    // Owed to employees (a proprietor takes drawings, not wages).
    let accrued = w
        .finance
        .accruals
        .iter()
        .any(|a| wjobs.contains(&a.job) && !w.is_proprietor_job(a.job));
    let n = w.ledger.len();
    let r = w.submit(Command::Demolish { building: work_b });
    let wages: i64 = w.ledger[n..]
        .iter()
        .filter(|e| e.reason == "wages" && e.from == wacct)
        .map(|e| e.amount)
        .sum();
    rep.checks.push(check(
        "A workshop comes down: wages worked (if any) are paid there and then, nothing is left owing, and its staff are out of work",
        r.is_ok()
            && (wages > 0 || !accrued)
            && !w.finance.accruals.iter().any(|a| wjobs.contains(&a.job))
            && !work_staff.is_empty()
            && work_staff.iter().all(|r| w.resident(*r).job.is_none()),
        format!(
            "\"{}\"; wages owed before: {accrued}; paid at closing {}",
            r.clone().unwrap_or_else(|e| e),
            w.money_of_day(wages)
        ),
    ));
    rep.said.push(r.unwrap_or_else(|e| e));

    // 5. A week on.
    let gone: Vec<PlaceId> = [pub_b, shop_b, work_b]
        .iter()
        .flat_map(|b| places_of(&w, *b))
        .collect();
    let closed: Vec<BusinessId> = [pub_b, shop_b, work_b]
        .iter()
        .map(|b| business_of(&w, *b))
        .collect();
    let accounts: Vec<Account> = closed.iter().map(|b| w.business_account(*b)).collect();
    let from = w.tick;
    let ledger_from = w.ledger.len();
    let mut went = 0;
    let end = from + 7 * TICKS_PER_DAY;
    while w.tick < end {
        let t = w.tick;
        w.run_until(t + TICKS_PER_DAY / 24);
        went += w
            .residents
            .iter()
            .filter(|r| match &r.state {
                ResState::At(p) => gone.contains(p),
                ResState::Walking(t) | ResState::Driving(t) => gone.contains(&t.to),
                _ => false,
            })
            .count();
    }
    let hired = w
        .jobs
        .iter()
        .filter(|j| gone.contains(&j.place) && j.holder.is_some())
        .count();
    rep.checks.push(check(
        "A week on: nobody is hired there or goes there",
        hired == 0 && went == 0,
        format!("{hired} hired, {went} hourly sightings of anyone there or on the way"),
    ));
    let after: Vec<&crate::model::LedgerEntry> = w
        .ledger
        .iter()
        .skip(ledger_from)
        .filter(|e| accounts.contains(&e.from) || accounts.contains(&e.to))
        .collect();
    let new_orders = w
        .finance
        .orders
        .iter()
        .filter(|o| o.shop == sid && o.placed_at >= from)
        .count();
    rep.checks.push(check(
        "A week on: no rates, wages, drawings or orders on the closed businesses' books",
        after.is_empty() && new_orders == 0,
        format!(
            "{} ledger entries {:?}, {new_orders} orders",
            after.len(),
            after
                .iter()
                .map(|e| (&e.reason, e.amount, e.from, e.to))
                .collect::<Vec<_>>()
        ),
    ));
    let all_staff: Vec<ResidentId> = pub_staff
        .iter()
        .chain(&shop_staff)
        .chain(&work_staff)
        .copied()
        .collect();
    let working = all_staff
        .iter()
        .filter(|r| w.resident(**r).job.is_some())
        .count();
    rep.checks.push(check(
        "Those laid off look for work again, and some find it",
        working > 0,
        format!("{working} of {} in work again a week on", all_staff.len()),
    ));
    let inv = w.check_invariants();
    rep.checks.push(check(
        "Money and stock are still conserved, and every account agrees with the ledger",
        inv.is_empty(),
        format!("{inv:?}"),
    ));
    rep
}

pub fn markdown(rep: &ClosingReport, build: &str, wall: &str) -> String {
    let mut s = format!(
        "# Section 94: demolishing shops, pubs and workshops\n\nBuild: {build}. Wall time: {wall}.\n\n\
         GP-094 \"Selective demolition\", part 2: premises whose business is wound down as they come down. \
         The region of Section 42 (seed {SEED:#x}) in Creative, two workshops and a shop with a flat built in Thornley, a day to hire; \
         at midnight the pub, the new shop and a workshop come down, then a week runs. \
         Run it: `cargo run --release -p ec_headless -- closing`.\n\n## Checks: {} of {}\n\n",
        rep.checks.iter().filter(|c| c.pass).count(),
        rep.checks.len()
    );
    for c in &rep.checks {
        s.push_str(&format!(
            "- **{}** {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    s.push_str("\n## What the game said\n\n");
    for l in &rep.said {
        s.push_str(&format!("- {l}\n"));
    }
    s
}
