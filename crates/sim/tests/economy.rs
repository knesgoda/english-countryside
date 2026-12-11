//! SYS-09 village economy: T-07, restocking through the county road, the
//! blocked cases and their reasons, wages for time worked, hardship and rent,
//! long-run stability, saves.

use ec_sim::economy::*;
use ec_sim::geo::EdgeKind;
use ec_sim::model::*;
use ec_sim::settlement::MemberSpec;
use ec_sim::*;
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, TICKS_PER_DAY};
use ec_sim_core::PosMm;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn road_kind(w: &mut World, a: (i64, i64), b: (i64, i64), kind: EdgeKind) -> String {
    w.submit(Command::BuildRoad {
        a: m(a.0, a.1),
        b: m(b.0, b.1),
        kind,
        bend: None,
        raised: false,
    })
    .unwrap()
}

fn road(w: &mut World, a: (i64, i64), b: (i64, i64)) {
    road_kind(w, a, b, EdgeKind::Street);
}

fn place(w: &mut World, def: &str, x: i64, y: i64, rot: u32) -> PlaceId {
    w.submit(Command::PlaceBuilding {
        def: def.into(),
        front: m(x, y),
        rot,
    })
    .unwrap();
    let b = BuildingId(w.buildings.len() as u32 - 1);
    w.places.iter().find(|p| p.building == b).unwrap().id
}

fn member(given: &str, age: u32, job: Option<&str>) -> MemberSpec {
    MemberSpec {
        given: given.into(),
        age,
        job: job.map(str::to_string),
        sociable: Some(2),
    }
}

fn invite(w: &mut World, home: PlaceId, surname: &str, members: Vec<MemberSpec>) {
    w.submit(Command::InviteHousehold {
        home,
        surname: surname.into(),
        members,
        kin: None,
    })
    .unwrap();
}

/// A street from the county road, a shop with a lane to its goods-in, and a
/// household to keep it.
fn shop_street(seed: u64, lane: bool) -> (World, ShopId) {
    let mut w = World::blank(seed);
    road(&mut w, (300, 0), (40, 0));
    if lane {
        road_kind(&mut w, (112, 0), (112, 24), EdgeKind::ServiceLane);
        road_kind(&mut w, (112, 24), (94, 24), EdgeKind::ServiceLane);
    }
    let shop_place = place(&mut w, "ec.shop_with_flat", 100, 6, 0);
    let flat = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::Home && p.building == w.place(shop_place).building)
        .unwrap()
        .id;
    invite(
        &mut w,
        flat,
        "Gale",
        vec![
            member("Ivy", 50, Some("Shopkeeper")),
            member("Len", 52, None),
        ],
    );
    let s = w.shops.iter().find(|s| s.place == shop_place).unwrap().id;
    (w, s)
}

#[test]
fn t07_passes_and_is_deterministic() {
    let rep = t07::run();
    for c in &rep.checks {
        assert!(c.pass, "{}: {}", c.name, c.detail);
    }
    assert!(rep.checks.len() >= 14);
}

#[test]
fn without_a_carrier_the_shop_says_to_build_a_yard() {
    let (mut w, s) = shop_street(21, true);
    let b = w.business_of_shop(s).unwrap();
    let note_of = |w: &World| w.business(b).retail.as_ref().unwrap().order_note.clone();
    let mut day = 1;
    while !note_of(&w).contains("Carrier") && day < 40 {
        day += 1;
        w.run_until(at(day, 21, 0));
    }
    let note = note_of(&w);
    assert!(note.contains("Build a Carrier's yard"), "{note}");
    assert!(
        w.finance.orders.is_empty(),
        "nothing is ordered that cannot be fetched"
    );
    // Once the shelf is bare, shoppers are told the same cause.
    w.run_until(at(day + 6, 21, 0));
    if w.shops[s.index()].shelf_units == 0 {
        assert!(w.shortage_reason(s).contains("Carrier's yard"));
        let told = w
            .residents
            .iter()
            .flat_map(|r| r.exceptions.iter())
            .any(|e| e.1.contains("shelf empty: no carrier's yard"));
        assert!(told, "a shopper was told why the shelf is empty");
    }
    // Build the yard and hire a carter: the next night it orders.
    place(&mut w, "ec.yard", 200, -6, 2);
    let home = place(&mut w, "ec.cottage", 60, 6, 0);
    invite(
        &mut w,
        home,
        "Webb",
        vec![member("Sam", 40, Some("Carter"))],
    );
    w.run_until(at(day + 8, 21, 0));
    assert!(!w.finance.orders.is_empty(), "{:?}", w.business(b).retail);
    w.run_until(at(day + 10, 21, 0));
    assert!(w.shipments.iter().any(|sh| sh.committed_at.is_some()));
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn a_goods_in_with_no_cart_way_says_so_until_a_lane_reaches_it() {
    let (mut w, s) = shop_street(22, false);
    place(&mut w, "ec.yard", 200, -6, 2);
    let home = place(&mut w, "ec.cottage", 60, 6, 0);
    invite(
        &mut w,
        home,
        "Webb",
        vec![member("Sam", 40, Some("Carter"))],
    );
    let b = w.business_of_shop(s).unwrap();
    let note_of = |w: &World| w.business(b).retail.as_ref().unwrap().order_note.clone();
    let mut day = 1;
    while !note_of(&w).contains("goods-in") && day < 40 {
        day += 1;
        w.run_until(at(day, 21, 0));
    }
    let note = note_of(&w);
    assert!(note.contains("goods-in"), "{note}");
    assert!(w.finance.orders.is_empty());
    // A service lane built later joins the stranded goods-in door.
    let msg = [
        road_kind(&mut w, (112, 0), (112, 24), EdgeKind::ServiceLane),
        road_kind(&mut w, (112, 24), (94, 24), EdgeKind::ServiceLane),
    ]
    .join("; ");
    assert!(msg.contains("goods-in can now take deliveries"), "{msg}");
    w.run_until(at(day + 3, 12, 0));
    assert!(
        w.shipments.iter().any(|sh| sh.committed_at.is_some()),
        "{:?}",
        w.business(b).retail
    );
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn a_shop_with_nobody_working_sells_nothing_and_cannot_keep_staff_it_cannot_pay() {
    let mut w = World::blank(23);
    road(&mut w, (300, 0), (40, 0));
    let home = place(&mut w, "ec.cottage", 60, 6, 0);
    let shop_place = place(&mut w, "ec.shop_with_flat", 100, 6, 0);
    // Nobody has the shop's jobs yet: it is never planned as open.
    assert!(!w.staffed_at(shop_place, at(1, 10, 0)));
    w.run_until(at(2, 12, 0));
    assert_eq!(w.shops[0].sales_units, 0);
    // An assistant, but no shopkeeper: paid only from what the till took.
    invite(
        &mut w,
        home,
        "Lowe",
        vec![member("Kay", 38, Some("Shop assistant"))],
    );
    w.run_until(at(5, 19, 0));
    let b = w.business_at(shop_place).unwrap();
    let paid: i64 = w
        .ledger
        .iter()
        .filter(|e| e.reason == "wages")
        .map(|e| e.amount)
        .sum();
    let week = &w.business(b).last_week;
    assert!(week.wages_short_p > 0, "{week:?}");
    assert_eq!(week.wages_p, paid);
    let kay = w
        .residents
        .iter()
        .find(|r| r.name.starts_with("Kay"))
        .unwrap();
    assert!(
        kay.exceptions
            .iter()
            .any(|e| e.1.contains("the employer ran short")),
        "{:?}",
        kay.exceptions
    );
    // A business that cannot pay lets the worker go, and does not rehire
    // until it can afford two weeks of wages.
    assert!(
        kay.job.is_none() && kay.seeking_work,
        "{:?}",
        kay.exceptions
    );
    let job = w
        .jobs
        .iter()
        .find(|j| j.title == "Shop assistant")
        .unwrap()
        .id;
    assert!(!w.hiring(job));
    w.run_until(at(8, 12, 0));
    // The assistant post stays empty. Kay may take the shop on herself, as
    // its proprietor, who draws from profits rather than a wage.
    assert_eq!(w.jobs[job.index()].holder, None);
    let kay = w
        .residents
        .iter()
        .find(|r| r.name.starts_with("Kay"))
        .unwrap();
    if let Some(j) = kay.job {
        assert!(w.is_proprietor_job(j), "{}", w.jobs[j.index()].title);
    }
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn hardship_means_cutting_back_and_support_never_hunger() {
    let mut w = World::blank(24);
    road(&mut w, (300, 0), (40, 0));
    let home = place(&mut w, "ec.cottage", 60, 6, 0);
    road_kind(&mut w, (112, 0), (112, 24), EdgeKind::ServiceLane);
    road_kind(&mut w, (112, 24), (94, 24), EdgeKind::ServiceLane);
    let shop_place = place(&mut w, "ec.shop_with_flat", 100, 6, 0);
    let flat = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::Home && p.building == w.place(shop_place).building)
        .unwrap()
        .id;
    place(&mut w, "ec.yard", 200, -6, 2);
    place(&mut w, "ec.pub", 240, -6, 2);
    invite(
        &mut w,
        flat,
        "Gale",
        vec![member("Ivy", 50, Some("Shopkeeper"))],
    );
    let yard_home = place(&mut w, "ec.cottage", 140, 6, 0);
    invite(
        &mut w,
        yard_home,
        "Webb",
        vec![member("Sam", 40, Some("Carter"))],
    );
    // A couple with no work to be had and only the savings they came with.
    invite(
        &mut w,
        home,
        "Moss",
        vec![member("Bea", 30, None), member("Cal", 31, None)],
    );
    let moss = HouseholdId(w.households.len() as u32 - 1);
    let mut arrears_seen = false;
    for week in 1..=6 {
        w.run_until(at(week * 7, 23, 0));
        arrears_seen |= w.budget(moss).arrears_p > 0;
        assert!(
            w.check_invariants().is_empty(),
            "{:?}",
            w.check_invariants()
        );
    }
    let b = w.budget(moss);
    assert!(b.cutting_back, "{b:?}");
    // Once their savings ran low, state support met their essentials:
    // rent is paid and nothing is owed.
    let support: i64 = w
        .ledger
        .iter()
        .filter(|e| e.reason == "state support" && e.to == Account::Household(moss))
        .map(|e| e.amount)
        .sum();
    assert!(support > 0);
    assert!(!arrears_seen || b.arrears_p == 0, "{b:?}");
    let lines = w.budget_lines(moss).join(" / ");
    assert!(
        lines.contains("state support") && lines.contains("Cutting back"),
        "{lines}"
    );
    // They still ate every day: rent never takes the week's food money.
    for d in 2..=42u64 {
        let (a, z) = ((d - 1) * TICKS_PER_DAY, d * TICKS_PER_DAY);
        let eaten: i64 = w
            .ledger
            .iter()
            .filter(|e| e.tick >= a && e.tick < z)
            .filter(|e| e.reason == "eaten" && e.from == Account::Pantry(moss))
            .map(|e| e.amount)
            .sum();
        assert_eq!(eaten, 2, "day {d}");
    }
    // Money worries show in how they feel, and they skip the pub.
    let bea = w
        .residents
        .iter()
        .find(|r| r.name.starts_with("Bea"))
        .unwrap();
    assert!(
        bea.factors
            .iter()
            .any(|f| f.kind == FactorKind::Money && f.score < 0),
        "{:?}",
        bea.factors
    );
    let last_fortnight = at(29, 0, 0);
    assert!(!w.ledger.iter().any(|e| e.tick >= last_fortnight
        && e.reason == "pub round"
        && e.from == Account::Household(moss)));
}

#[test]
fn half_a_year_settles_without_swings() {
    let (mut w, _) = t05::build(31);
    let s = ShopId(0);
    let mut prices = vec![w.shops[s.index()].price_p];
    // Household sizes each morning (families change as villagers age).
    let mut sizes: Vec<Vec<i64>> = vec![vec![]];
    for week in 1..=26u64 {
        for d in (week - 1) * 7 + 1..=week * 7 {
            w.run_until(at(d, 6, 0));
            sizes.push(
                w.households
                    .iter()
                    .map(|h| h.members.len() as i64)
                    .collect(),
            );
        }
        w.run_until(at(week * 7 + 1, 0, 0));
        assert!(
            w.check_invariants().is_empty(),
            "week {week}: {:?}",
            w.check_invariants()
        );
        prices.push(w.shops[s.index()].price_p);
    }
    let lo = WHOLESALE_P * PRICE_FLOOR_PCT / 100;
    let hi = WHOLESALE_P * PRICE_CEILING_PCT / 100;
    assert!(prices.iter().all(|p| (lo..=hi).contains(p)), "{prices:?}");
    // Direction changes: a settling price does not see-saw.
    let steps: Vec<i64> = prices
        .windows(2)
        .map(|p| (p[1] - p[0]).signum())
        .filter(|d| *d != 0)
        .collect();
    let reversals = steps.windows(2).filter(|d| d[0] != d[1]).count();
    assert!(reversals <= 2, "{prices:?}");
    // Everyone ate every day after the first (days 2 to 182: the run ends
    // before day 183's breakfast).
    for h in &w.households {
        for d in 2..=26 * 7u64 {
            let size = sizes[d as usize].get(h.id.index()).copied().unwrap_or(0);
            assert_eq!(meals_on(&w, h.id, d), size, "{} day {d}", h.name);
        }
    }
    assert_eq!(w.finance.paydays, 26);
    assert!(w.finance.parish.cash_p > 0);
}

#[test]
fn economy_saves_continue_identically() {
    let (mut w, _) = t05::build(41);
    w.run_until(at(5, 18, 30));
    let saved = w.save_string();
    assert!(saved.contains("\nfinance "), "the economy is saved");
    let mut b = World::load_string(&saved).unwrap();
    assert_eq!(b.state_hash(), w.state_hash());
    w.run_until(at(9, 12, 0));
    b.run_until(at(9, 12, 0));
    assert_eq!(b.state_hash(), w.state_hash());
}

#[test]
fn the_frozen_fixture_keeps_its_own_economy() {
    let (w, _) = build_fixture(ACCEPTANCE_SEED);
    assert!(!w.finance.enabled);
    assert!(!w.save_string().contains("\nfinance "), "no finance chunk");
}

/// Meals a household ate on day `d` (from its larder, through the ledger).
fn meals_on(w: &World, h: HouseholdId, d: u64) -> i64 {
    let (a, z) = ((d - 1) * TICKS_PER_DAY, d * TICKS_PER_DAY);
    w.ledger
        .iter()
        .filter(|e| e.tick >= a && e.tick < z)
        .filter(|e| e.reason == "eaten" && e.from == Account::Pantry(h))
        .map(|e| e.amount)
        .sum()
}

#[test]
fn an_unconnected_yard_does_not_take_the_orders() {
    let (mut w, s) = shop_street(31, true);
    // A yard with no cart way to the county road comes first in the books,
    // then one on the main street. Both have a carter.
    let lost = place(&mut w, "ec.yard", 60, 200, 0);
    let yard = place(&mut w, "ec.yard", 200, -6, 2);
    for (x, name) in [(140, "Sam"), (160, "Pat")] {
        let home = place(&mut w, "ec.cottage", x, 6, 0);
        invite(&mut w, home, name, vec![member(name, 40, Some("Carter"))]);
    }
    let cart_of = |w: &World, p: PlaceId| w.business(w.business_at(p).unwrap()).cart.unwrap();
    let (lost_cart, cart) = (cart_of(&w, lost), cart_of(&w, yard));
    w.run_until(at(12, 12, 0));
    let b = w.business_of_shop(s).unwrap();
    let note = w.business(b).retail.as_ref().unwrap().order_note.clone();
    assert!(!note.contains("nothing can be delivered"), "{note}");
    assert!(!w.finance.orders.is_empty(), "{note}");
    assert!(w.finance.orders.iter().all(|o| o.cart == Some(cart)));
    assert!(w.shipments.iter().all(|sh| sh.cart != lost_cart));
    assert!(w.shipments.iter().any(|sh| sh.committed_at.is_some()));
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn support_buys_a_week_of_food_at_the_dearest_price() {
    let (mut w, s) = shop_street(32, true);
    place(&mut w, "ec.yard", 200, -6, 2);
    let carter_home = place(&mut w, "ec.cottage", 140, 6, 0);
    invite(
        &mut w,
        carter_home,
        "Webb",
        vec![member("Sam", 40, Some("Carter"))],
    );
    // Five adults with no work, living on what they came with.
    let home = place(&mut w, "ec.cottage", 60, 6, 0);
    invite(
        &mut w,
        home,
        "Moss",
        ["Bea", "Cal", "Dot", "Eli", "Fay"]
            .iter()
            .zip([30, 31, 22, 20, 19])
            .map(|(n, a)| member(n, a, None))
            .collect(),
    );
    let moss = HouseholdId(w.households.len() as u32 - 1);
    let w_p = w
        .business(w.business_of_shop(s).unwrap())
        .retail
        .as_ref()
        .unwrap()
        .wholesale_p;
    let dear = w_p * PRICE_CEILING_PCT / 100;
    // The shop charges the most it is allowed to, all the way through.
    for d in 1..=56u64 {
        w.shops[s.index()].price_p = dear;
        w.run_until(at(d, 23, 0));
    }
    assert_eq!(w.food_price_p(), dear);
    let support: i64 = w
        .ledger
        .iter()
        .filter(|e| e.reason == "state support" && e.to == Account::Household(moss))
        .map(|e| e.amount)
        .sum();
    assert!(support > 0, "{:?}", w.budget(moss));
    // Over the last four weeks, on support, all five eat every day.
    for d in 29..=56u64 {
        let members = w.households[moss.index()].members.len() as i64;
        assert_eq!(meals_on(&w, moss, d), members, "day {d}");
    }
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn a_pensioner_with_dependants_is_topped_up() {
    let (mut w, _) = shop_street(33, true);
    place(&mut w, "ec.yard", 200, -6, 2);
    let carter_home = place(&mut w, "ec.cottage", 140, 6, 0);
    invite(
        &mut w,
        carter_home,
        "Webb",
        vec![member("Sam", 40, Some("Carter"))],
    );
    // A grandmother bringing up four grandchildren on her pension.
    let home = place(&mut w, "ec.cottage", 60, 6, 0);
    invite(
        &mut w,
        home,
        "Hale",
        vec![
            member("Rose", 70, None),
            member("Ada", 15, None),
            member("Ben", 14, None),
            member("Cy", 13, None),
            member("Di", 12, None),
        ],
    );
    let hale = HouseholdId(w.households.len() as u32 - 1);
    w.run_until(at(85, 12, 0));
    let support: i64 = w
        .ledger
        .iter()
        .filter(|e| e.reason == "state support" && e.to == Account::Household(hale))
        .map(|e| e.amount)
        .sum();
    let b = w.budget(hale);
    assert!(support > 0, "{b:?}");
    assert_eq!(b.arrears_p, 0, "{b:?}");
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}
