//! Section 37: what the ten-year soak turned up, one test for each fix.
//! Each starts from the two villages at the start of their second year
//! (built once, cloned for each test).

use super::*;
use crate::medical::{Category, Script};
use ec_sim_core::time::TICKS_PER_MINUTE;
use ec_sim_folk::people::{is_adult, needs_escort};
use std::sync::OnceLock;

const MIN: Tick = TICKS_PER_MINUTE;

/// Monday, the first day of the second villager year; the Saturday after.
const MONDAY: u64 = 29;
const SATURDAY: u64 = 34;

fn base() -> World {
    static BASE: OnceLock<World> = OnceLock::new();
    BASE.get_or_init(|| {
        let mut w = region(SEEDS[0], true).w;
        w.run_until(at(MONDAY, 3, 0));
        w
    })
    .clone()
}

fn place_named(w: &World, name: &str) -> PlaceId {
    w.places
        .iter()
        .find(|p| p.name == name)
        .unwrap_or_else(|| panic!("no {name}"))
        .id
}

fn home_of(w: &World, r: ResidentId) -> PlaceId {
    w.households[w.resident(r).household.index()].home
}

fn move_to(w: &mut World, r: ResidentId, p: PlaceId) {
    w.residents[r.index()].state = ResState::At(p);
    w.part_touch(r);
}

/// Who is ill: taken to hospital and kept in for `days`.
fn admitted(days: u32) -> Script {
    Script {
        cat: Category::Cat2,
        conveyed: true,
        admitted: true,
        wait_min: 5,
        stay: days,
    }
}

/// Everyone in `r`'s household: where they are, their note and plan.
fn family(w: &World, r: ResidentId) -> String {
    let h = w.resident(r).household;
    w.households[h.index()]
        .members
        .iter()
        .map(|m| {
            let x = w.resident(*m);
            format!(
                "\n  {} {} age {}: {} | {} | plan {} {:?}",
                m,
                x.name,
                x.age,
                state_label(w, &x.state),
                x.last_note,
                x.plan_idx,
                x.plan
                    .iter()
                    .map(|a| format!(
                        "{} {} {:?} {:?}",
                        fmt_tick(a.depart_at),
                        w.place(a.dest).name,
                        a.purpose,
                        a.carry
                    ))
                    .collect::<Vec<_>>()
            )
        })
        .collect()
}

/// The resident named at the start of a trace line ("Day 29 10:19:13 RES-0141 ...").
fn who(line: &str) -> Option<&str> {
    line.split_whitespace().nth(3)
}

#[test]
fn a_keeper_in_hospital_does_not_staff_their_shop() {
    let mut w = base();
    w.run_until(at(MONDAY, 11, 0));
    let now = w.tick;
    let wd = crate::daily::weekday(MONDAY);
    let mut tested = 0;
    for p in w.shops.iter().map(|s| s.place).collect::<Vec<_>>() {
        if !w.staffed_at(p, now) {
            continue;
        }
        let on: Vec<ResidentId> = w
            .jobs_at(p)
            .iter()
            .map(|j| &w.jobs[j.index()])
            .filter(|j| j.works_on(wd) && j.start_tod <= 11 * HOUR && 11 * HOUR < j.end_tod)
            .filter_map(|j| j.holder)
            .collect();
        for r in on {
            w.residents[r.index()].state = ResState::Care { case: CaseId(0) };
        }
        assert!(
            !w.staffed_at(p, now),
            "{} counted as staffed with everyone due on shift in hospital",
            w.place(p).name
        );
        tested += 1;
    }
    assert!(tested > 0, "no shop was staffed to test");
}

/// Village shop 1's shelf kept empty all Monday (anything delivered is
/// spoiled at once), with the trace on.
fn empty_shop_day() -> (World, PlaceId) {
    let mut w = base();
    w.trace_enabled = true;
    let a = place_named(&w, "Village shop 1");
    let si = w.shops.iter().position(|s| s.place == a).unwrap();
    let mut t = at(MONDAY, 6, 0);
    while t <= at(MONDAY, 19, 0) {
        w.run_until(t);
        let (sid, units) = (w.shops[si].id, w.shops[si].shelf_units);
        if units > 0 {
            w.shops[si].shelf_units = 0;
            w.transfer(
                Ledger::Stock,
                Account::Shelf(sid),
                Account::External,
                units,
                "spoiled (test)",
                None,
            );
        }
        t += 2 * MIN;
    }
    (w, a)
}

#[test]
fn turned_away_from_an_empty_shop_they_walk_on_to_the_next() {
    let (w, _) = empty_shop_day();
    let on: Vec<&String> = w
        .trace
        .iter()
        .filter(|l| {
            l.contains("left Village shop 1 empty-handed") && l.contains("trying Village shop")
        })
        .collect();
    assert!(
        !on.is_empty(),
        "nobody turned away from the empty shop tried another"
    );
    let bought = on.iter().filter_map(|l| who(l)).any(|r| {
        w.trace.iter().any(|l| {
            who(l) == Some(r) && l.contains(" bought ") && !l.contains("at Village shop 1")
        })
    });
    assert!(bought, "nobody who walked on bought anything: {on:?}");
}

#[test]
fn what_an_empty_shelf_could_not_sell_counts_towards_the_next_order() {
    let (w, a) = empty_shop_day();
    let s = w.shops.iter().find(|s| s.place == a).unwrap().id;
    let b = w.business_of_shop(s).unwrap();
    let wanted = w.business(b).retail.as_ref().unwrap().sold_today;
    let sold: i64 = w
        .ledger
        .iter()
        .filter(|e| {
            e.ledger == Ledger::Stock
                && e.from == Account::Shelf(s)
                && e.reason == "retail sale"
                && e.tick >= at(MONDAY, 0, 0)
        })
        .map(|e| e.amount)
        .sum();
    assert!(
        wanted > sold,
        "the shop's day counts {wanted} units, only what it sold ({sold})"
    );
}

#[test]
fn children_with_no_school_come_along_when_nobody_else_can_mind_them() {
    let mut w = base();
    w.run_until(at(SATURDAY, 5, 0));
    let along: Vec<String> = w
        .residents
        .iter()
        .filter(|x| x.state != ResState::Gone && is_adult(x.age))
        .flat_map(|x| {
            x.plan
                .iter()
                .filter(|a| a.purpose == Purpose::Shopping)
                .filter(|a| {
                    a.carry.iter().any(|k| {
                        let age = w.resident(*k).age;
                        needs_escort(age) && age >= 3
                    })
                })
                .map(move |a| format!("{} to {}", x.name, a.dest))
        })
        .collect();
    assert!(
        !along.is_empty(),
        "no grown-up takes children aged 3 to 10 shopping on a Saturday"
    );
}

#[test]
fn a_child_left_where_their_grown_up_was_taken_ill_is_fetched() {
    let mut w = base();
    w.run_until(at(SATURDAY, 7, 0));
    let shops: Vec<PlaceId> = w.shops.iter().map(|s| s.place).collect();
    let mut found = None;
    while found.is_none() && w.tick < at(SATURDAY, 18, 0) {
        w.run_until(w.tick + MIN);
        for x in w.residents.iter().filter(|x| is_adult(x.age)) {
            let ResState::At(p) = x.state else { continue };
            if !shops.contains(&p) {
                continue;
            }
            let hh = &w.households[x.household.index()];
            let kid = hh.members.iter().copied().find(|k| {
                let r = w.resident(*k);
                needs_escort(r.age) && r.state == ResState::At(p)
            });
            let other = hh
                .members
                .iter()
                .any(|m| *m != x.id && is_adult(w.resident(*m).age));
            if let (Some(k), true) = (kid, other) {
                found = Some((x.id, k, p));
                break;
            }
        }
    }
    let (adult, kid, shop) = found.expect("nobody at a shop with a young child on Saturday");
    w.medical.scripted.push(admitted(4));
    w.take_ill_now(adult).unwrap();
    w.run_until(w.tick + 4 * HOUR);
    assert_ne!(
        w.resident(kid).state,
        ResState::At(shop),
        "{} still at {} four hours after {} was taken ill there: {}",
        w.resident(kid).name,
        w.place(shop).name,
        w.resident(adult).name,
        family(&w, kid)
    );
}

#[test]
fn brothers_and_sisters_somewhere_else_are_fetched_together() {
    let mut w = base();
    w.run_until(at(SATURDAY, 2, 0));
    // A household with two young children and a grown-up, all at home.
    let h = w
        .households
        .iter()
        .find(|h| {
            let at_home = |m: &ResidentId| w.resident(*m).state == ResState::At(h.home);
            h.members
                .iter()
                .filter(|m| needs_escort(w.resident(**m).age) && at_home(m))
                .count()
                >= 2
                && h.members
                    .iter()
                    .any(|m| is_adult(w.resident(*m).age) && at_home(m))
        })
        .expect("a family with two young children")
        .id;
    let kids: Vec<ResidentId> = w.households[h.index()]
        .members
        .iter()
        .copied()
        .filter(|m| needs_escort(w.resident(*m).age))
        .collect();
    // Left at the shop overnight (as after an illness or a replan).
    let v = w.village_of_household(h);
    let shop = w
        .shops
        .iter()
        .map(|s| s.place)
        .find(|p| w.village_of_place(*p) == v)
        .unwrap();
    for k in &kids {
        move_to(&mut w, *k, shop);
    }
    w.run_until(at(SATURDAY, 14, 0));
    let home = w.households[h.index()].home;
    for k in &kids {
        assert_eq!(
            w.resident(*k).state,
            ResState::At(home),
            "{} not brought home from {}: {}",
            w.resident(*k).name,
            w.place(shop).name,
            family(&w, *k)
        );
    }
}

#[test]
fn each_council_grits_its_own_roads_and_the_save_keeps_when() {
    let mut w = base();
    let thornley_road = w
        .roads
        .iter()
        .find(|r| !r.removed && r.kind == EdgeKind::Street && w.village_of_road(r.id) == THORNLEY_V)
        .unwrap()
        .id;
    // On the route from the start: off, and back on.
    w.submit(Command::GritRoad {
        road: thornley_road,
        on: false,
    })
    .expect("off Thornley's route");
    let said = w
        .submit(Command::GritRoad {
            road: thornley_road,
            on: true,
        })
        .expect("Thornley's street can be gritted");
    assert!(said.contains("Thornley"), "{said}");
    // Through the second year's winter.
    w.run_until(at(57, 0, 0));
    let thornley = w.council_label(Account::Council(1));
    let runs = |by: &str| {
        w.winter
            .runs
            .iter()
            .filter(|r| r.went && r.by == by)
            .count()
    };
    assert!(runs("the parish") > 0, "Brookside's gritter never went out");
    assert!(runs(&thornley) > 0, "{thornley}'s gritter never went out");
    assert!(!w.winter.councils_salted.is_empty());
    let back = World::load_string(&w.save_string()).unwrap();
    assert_eq!(back.winter.councils_salted, w.winter.councils_salted);
    assert_eq!(back.state_hash(), w.state_hash());
}

/// Review finding: the gritting overlay and the panel showed the first
/// council's salt on every road; each road now shows its own council's.
#[test]
fn each_road_shows_its_own_councils_salt() {
    let mut w = base();
    let on_route = |w: &World, v: VillageId| {
        let r = *w
            .winter
            .gritted
            .iter()
            .find(|r| w.village_of_road(**r) == v)
            .unwrap();
        w.graph
            .edges
            .iter()
            .find(|e| !e.removed && e.road == Some(r))
            .unwrap()
            .id
    };
    let (brookside, thornley) = (on_route(&w, FIRST), on_route(&w, THORNLEY_V));
    let (parish, council) = (
        w.council_label(Account::Parish),
        w.council_label(Account::Council(1)),
    );
    // Brookside's salt down, Thornley's not.
    w.winter.salted_until = w.tick + HOUR;
    w.winter.councils_salted = vec![0];
    assert_eq!(w.edge_salted(brookside), Some(true));
    assert_eq!(w.edge_salted(thornley), Some(false));
    let lines = w.winter_lines().join("\n");
    assert!(
        lines.contains(&format!("{parish}'s roads salted until")),
        "{lines}"
    );
    assert!(
        lines.contains(&format!("no salt down on {council}'s roads")),
        "{lines}"
    );
    // And the other way round.
    w.winter.salted_until = 0;
    w.winter.councils_salted = vec![w.tick + HOUR];
    assert_eq!(w.edge_salted(brookside), Some(false));
    assert_eq!(w.edge_salted(thornley), Some(true));
    let lines = w.winter_lines().join("\n");
    assert!(
        lines.contains(&format!("no salt down on {parish}'s roads")),
        "{lines}"
    );
    assert!(
        lines.contains(&format!("{council}'s roads salted until")),
        "{lines}"
    );
    // Off the route: not drawn.
    let off = w
        .graph
        .edges
        .iter()
        .find(|e| !e.removed && e.road.is_none_or(|r| !w.on_grit_route(r)))
        .unwrap()
        .id;
    assert_eq!(w.edge_salted(off), None);
}

#[test]
fn a_carter_back_after_their_shift_goes_home() {
    let mut w = base();
    let yard = place_named(&w, "Carrier's yard 1");
    let carter = w
        .jobs
        .iter()
        .find(|j| j.place == yard && j.title == "Carter")
        .and_then(|j| j.holder)
        .unwrap();
    w.run_until(
        at(MONDAY, 1, 0)
            + w.jobs
                .iter()
                .find(|j| j.place == yard && j.title == "Carter")
                .unwrap()
                .end_tod,
    );
    let sid = w
        .shipments
        .iter()
        .find(|s| w.carts[s.cart.index()].depot == yard)
        .unwrap()
        .id;
    move_to(&mut w, carter, yard);
    assert_eq!(
        w.carter_at_home(sid, true),
        None,
        "sent out after the shift"
    );
    assert_eq!(
        w.shipments[sid.index()].blocked.as_deref(),
        Some("Waiting for the carter's next shift.")
    );
    // On shift, at the yard: sent.
    w.run_until(at(MONDAY + 1, 10, 0));
    move_to(&mut w, carter, yard);
    assert_eq!(w.carter_at_home(sid, true), Some(carter));
}

#[test]
fn turned_away_from_a_full_shop_they_leave_and_come_back() {
    let mut w = base();
    w.trace_enabled = true;
    w.run_until(at(MONDAY + 1, 9, 50));
    let shop = place_named(&w, "Village shop 3");
    let cap = crate::daily::place_rules(PlaceKind::Shop).2.unwrap() as usize;
    let at_home: Vec<ResidentId> = w
        .residents
        .iter()
        .filter(|x| {
            w.village_of_household(x.household) == THORNLEY_V
                && x.state == ResState::At(w.households[x.household.index()].home)
                && x.age >= 11
        })
        .map(|x| x.id)
        .collect();
    assert!(at_home.len() > cap + 1);
    let (crowd, shopper) = (&at_home[..cap + 1], at_home[cap + 1]);
    for r in crowd {
        // In the shop for the rest of the day.
        let x = &mut w.residents[r.index()];
        x.plan.clear();
        x.plan_idx = 0;
        x.plan_gen += 1;
        move_to(&mut w, *r, shop);
    }
    let home = home_of(&w, shopper);
    let now = w.tick;
    {
        let x = &mut w.residents[shopper.index()];
        x.plan = vec![
            Activity {
                depart_at: now,
                dest: shop,
                purpose: Purpose::Shopping,
                carry: vec![],
            },
            Activity {
                depart_at: now + HOUR,
                dest: home,
                purpose: Purpose::Home,
                carry: vec![],
            },
        ];
        x.plan_idx = 0;
        x.plan_gen += 1;
    }
    w.schedule_next(shopper);
    let walk = w.walk_est(home, shop);
    w.run_until(now + 5 * MIN + walk + MIN);
    let x = w.resident(shopper);
    assert!(x.last_note.contains("was full"), "{}", x.last_note);
    let next = &x.plan[x.plan_idx as usize];
    assert_eq!(next.dest, home);
    assert!(
        next.depart_at <= w.tick,
        "waits in the full shop until {}",
        fmt_tick(next.depart_at)
    );
    let again = x
        .plan
        .get(x.plan_idx as usize + 1)
        .cloned()
        .expect("comes back later");
    assert_eq!((again.dest, again.purpose), (shop, Purpose::Shopping));
    // The crowd goes home; the shopper comes back and buys.
    for r in crowd {
        let h = home_of(&w, *r);
        move_to(&mut w, *r, h);
    }
    w.run_until(again.depart_at + walk + 10 * MIN);
    let id = format!("{shopper} bought");
    assert!(
        w.trace
            .iter()
            .any(|l| l.contains(&id) && l.contains("at Village shop 3")),
        "did not come back and buy"
    );
}

#[test]
fn from_the_towns_the_bus_takes_everyone_home() {
    let mut w = base();
    w.run_until(at(MONDAY, 17, 0));
    let towns = w.transport.region.unwrap();
    let x = w
        .residents
        .iter()
        .find(|x| is_adult(x.age) && w.village_of_household(x.household) == THORNLEY_V)
        .unwrap()
        .id;
    let h = w.resident(x).household;
    let cash = w.households[h.index()].cash_p;
    w.move_money(
        Account::Household(h),
        Account::External,
        cash,
        "spent (test)",
        None,
    );
    assert_eq!(w.households[h.index()].cash_p, 0);
    let home = home_of(&w, x);
    assert!(
        w.bus_they_can_pay(x, towns, home),
        "left in the towns with no fare"
    );
    let stop = place_named(&w, "Bus stop 2");
    assert!(
        !w.bus_they_can_pay(x, stop, towns),
        "the fare out is still checked"
    );
}

#[test]
fn the_shopping_goes_to_whoever_finishes_work_first() {
    let mut w = base();
    let mut checked = 0;
    for day in MONDAY..MONDAY + 5 {
        w.run_until(at(day, 5, 30));
        for h in w.households.iter().filter(|h| !h.members.is_empty()) {
            let adults: Vec<&Resident> = h
                .members
                .iter()
                .map(|m| w.resident(*m))
                .filter(|r| is_adult(r.age) && r.state != ResState::Gone)
                .collect();
            let ends: Vec<Option<Tick>> = adults
                .iter()
                .map(|r| {
                    r.plan
                        .iter()
                        .any(|a| a.purpose == Purpose::Work)
                        .then(|| r.job.map(|j| w.jobs[j.index()].end_tod))
                        .flatten()
                })
                .collect();
            if adults.len() < 2 || ends.iter().any(|e| e.is_none()) {
                continue;
            }
            let Some(i) = adults
                .iter()
                .position(|r| r.plan.iter().any(|a| a.purpose == Purpose::Shopping))
            else {
                continue;
            };
            let first = ends.iter().flatten().min().copied().unwrap();
            assert_eq!(
                ends[i],
                Some(first),
                "day {day}: {} shops, finishing at {}, though someone finishes at {}",
                adults[i].name,
                ends[i].unwrap() / HOUR,
                first / HOUR
            );
            checked += 1;
        }
    }
    assert!(checked > 0, "no household with everyone working shopped");
}

#[test]
fn crates_go_to_the_other_yard_when_a_carter_is_in_hospital() {
    let mut w = base();
    w.trace_enabled = true;
    let yard = place_named(&w, "Carrier's yard 2");
    let carter = w
        .jobs
        .iter()
        .find(|j| j.place == yard && j.title == "Carter")
        .and_then(|j| j.holder)
        .unwrap();
    w.medical.scripted.push(admitted(6));
    w.take_ill_now(carter).unwrap();
    w.run_until(at(MONDAY + 2, 0, 0));
    let handed: Vec<&Shipment> = w
        .shipments
        .iter()
        .filter(|s| {
            s.history
                .iter()
                .any(|h| h.1.starts_with("Handed from Carrier's yard 2"))
        })
        .collect();
    assert!(!handed.is_empty(), "no crate left the sick carter's yard");
    assert!(
        handed.iter().any(|s| s.phase == Phase::Done),
        "none of them were delivered"
    );
    let passed: i64 = w
        .ledger
        .iter()
        .filter(|e| e.reason == "carriage passed on")
        .map(|e| e.amount)
        .sum();
    assert!(passed > 0, "the carriage was not passed on");
    // Nothing waits at the county road for the sick carter.
    let waiting = w
        .shipments
        .iter()
        .filter(|s| s.phase == Phase::Scheduled && w.carts[s.cart.index()].depot == yard)
        .count();
    assert_eq!(waiting, 0);
}

/// T-19 seed 4: a hamlet's only carter was in hospital for eleven days and
/// both shops ran out for six of them, with no other yard to take the
/// crates. Now someone looking for work takes a relief carter's post the
/// next morning, brings the crates in, is paid with the owner's help, and
/// gives the post up when the carter is back.
#[test]
fn a_relief_carter_stands_in_while_the_only_carter_is_in_hospital() {
    let mut w = crate::t19::hamlet(crate::t19::SEEDS[3]).w;
    w.trace_enabled = true;
    w.run_until(at(MONDAY, 3, 0));
    let own = w.jobs.iter().find(|j| j.title == "Carter").unwrap().clone();
    let (yard, carter) = (own.place, own.holder.unwrap());
    assert_eq!(
        w.jobs
            .iter()
            .filter(|j| crate::economy::is_carter(&j.title))
            .count(),
        1,
        "the hamlet should have one carter"
    );
    assert!(
        w.residents
            .iter()
            .any(|r| r.seeking_work && r.state != ResState::Gone),
        "nobody is looking for work"
    );
    w.medical.scripted.push(admitted(7));
    w.take_ill_now(carter).unwrap();
    w.run_until(at(MONDAY + 2, 23, 0));
    assert!(matches!(w.resident(carter).state, ResState::Patient { .. }));
    let post = w
        .jobs
        .iter()
        .find(|j| j.place == yard && j.title == crate::economy::RELIEF_CARTER)
        .expect("no relief carter's post opened");
    let (post, relief) = (post.id, post.holder.expect("nobody took the relief post"));
    assert_ne!(relief, carter);
    let brought = w
        .shipments
        .iter()
        .filter(|s| s.carter == Some(relief) && s.phase == Phase::Done)
        .count();
    assert!(brought > 0, "the relief carter brought no crates in");
    // Back from hospital: the relief gives the post up at their next
    // day's planning, paid for the hours they worked.
    w.run_until(at(MONDAY + 12, 23, 0));
    assert!(!matches!(
        w.resident(carter).state,
        ResState::Patient { .. }
    ));
    assert_eq!(
        w.jobs[post.index()].holder,
        None,
        "the relief kept the post"
    );
    assert_ne!(w.resident(relief).job, Some(post));
    let h = w.resident(relief).household;
    let paid: i64 = w
        .ledger
        .iter()
        .filter(|e| e.reason == "wages" && e.to == Account::Household(h))
        .filter(|e| {
            w.business_at(yard)
                .is_some_and(|b| e.from == w.business_account(b))
        })
        .map(|e| e.amount)
        .sum();
    assert!(paid > 0, "the relief carter was not paid");
    assert!(
        w.trace
            .iter()
            .any(|l| l.contains("relief carter's post opened")),
        "the post did not say why it opened"
    );
}

/// The condition report after the fixes above: the flat above Village shop
/// 1 went a year without new wiring because the shop was £61 short of the
/// job while its owner had savings. The owner now puts in what the
/// business is short, as for a restock; an owner who cannot spare it all
/// leaves the job waiting, as before.
#[test]
fn an_owner_puts_in_for_a_repair_their_business_cannot_pay() {
    use crate::condition::{Keeper, SURVEY_AT, YEAR_SHARE};
    use crate::condition_report::{condition_world, Start};
    let mut w = condition_world(Start::Found, crate::works::WorksMode::Management, true);
    // Once the businesses have their owners.
    w.run_until(at(3, 12, 0));
    let soon = w.tick as i64 + ec_sim_core::time::TICKS_PER_DAY as i64;
    let mut first: Option<(usize, usize, i64)> = None;
    for (i, r) in w.condition.records.iter().enumerate() {
        let Keeper::Business(b) = w.keeper_of(r.building) else {
            continue;
        };
        if w.owner_of(b).is_none() {
            continue;
        }
        for (j, f) in r.parts.iter().enumerate() {
            if f.due_at() > soon && first.is_none_or(|(_, _, d)| f.due_at() < d) {
                first = Some((i, j, f.due_at()));
            }
        }
    }
    let (i, j, due) = first.expect("a part a business keeps");
    let Keeper::Business(b) = w.keeper_of(w.condition.records[i].building) else {
        unreachable!()
    };
    let bill = (w.condition.records[i].parts[j].price_p + YEAR_SHARE / 2) / YEAR_SHARE;
    // Just before the night survey that finds it due, the business's
    // money goes to its owner.
    let day = ec_sim_core::time::day_of(due.max(0) as u64);
    let mut survey = (day - 1) * ec_sim_core::time::TICKS_PER_DAY + SURVEY_AT;
    if (due.max(0) as u64) >= survey {
        survey += ec_sim_core::time::TICKS_PER_DAY;
    }
    w.run_until(survey - 120);
    assert_eq!(w.condition.records[i].parts[j].replaced, 0);
    let (acct, owner) = (w.business_account(b), w.owner_of(b).unwrap());
    let all = w.balance(acct);
    w.move_money(
        acct,
        Account::Household(owner),
        all,
        "test: drawn out",
        None,
    );
    let mut poor = w.clone();
    assert!(w.owner_spare(b) >= bill, "the owner cannot spare {bill}");
    w.run_until(survey + 60);
    assert_eq!(w.condition.records[i].parts[j].replaced, 1, "not replaced");
    let put_in: i64 = w
        .ledger
        .iter()
        .filter(|e| e.tick >= survey - 120 && e.reason == "owner's investment")
        .filter(|e| e.from == Account::Household(owner) && e.to == acct)
        .map(|e| e.amount)
        .sum();
    assert_eq!(put_in, bill);
    // An owner with nothing to spare: the job waits for money.
    let cash = poor.households[owner.index()].cash_p;
    poor.move_money(
        Account::Household(owner),
        Account::External,
        cash,
        "test: spent",
        None,
    );
    poor.run_until(survey + 60);
    let f = &poor.condition.records[i].parts[j];
    assert_eq!(f.replaced, 0);
    assert!(f.waiting.is_some(), "not waiting");
    assert!(poor.check_invariants().is_empty() && w.check_invariants().is_empty());
}
