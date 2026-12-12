//! Section 40: the way in from outside (T-25 part 1).

use ec_sim::gateway::*;
use ec_sim::gateway_report::*;
use ec_sim::model::*;
use ec_sim::world::{Command, World};
use ec_sim_core::ids::ResidentId;
use ec_sim_core::time::at;
use ec_sim_core::Tick;
use ec_sim_folk::life::Departure;

/// Ledger reasons for things that cross the county road.
fn crosses(reason: &str) -> bool {
    reason == "regional wholesale delivery"
        || reason.starts_with("collected by the merchant's lorry")
        || reason == "moved away with savings"
        || reason == "proceeds of their home sold elsewhere"
}

fn moved_away(w: &World, rid: ResidentId) -> Vec<Tick> {
    w.life
        .archive
        .iter()
        .filter(|a| a.who == rid && a.how == Departure::MovedAway)
        .map(|a| a.at)
        .collect()
}

#[test]
fn every_crate_has_one_receipt_and_goes_on_the_shelf_once() {
    let y = year(true);
    let w = &y.w;
    let goods: Vec<&Receipt> = w
        .gateway
        .receipts
        .iter()
        .filter(|r| r.freight == Freight::Goods)
        .collect();
    let stock = w
        .ledger
        .iter()
        .filter(|e| {
            e.ledger == Ledger::Stock
                && e.reason == "regional wholesale delivery"
                && e.tick >= y.start.tick
        })
        .count();
    assert!(goods.len() > 100, "{} crates in a year", goods.len());
    assert_eq!(goods.len(), stock, "receipts vs crates on the shelves");
    assert_eq!(w.gateway.book.crates_in as usize, goods.len());
    let mut orders: Vec<_> = goods.iter().map(|r| r.order.expect("an order")).collect();
    orders.sort();
    orders.dedup();
    assert_eq!(orders.len(), goods.len(), "an order crossed twice");
    for r in &goods {
        let o = r.order.unwrap();
        assert_eq!(
            w.finance.orders[o.index()].shipment,
            r.shipment,
            "receipt {}",
            r.id
        );
        let committed = r
            .shipment
            .is_some_and(|s| w.shipments[s.index()].committed_at.is_some());
        assert_eq!(r.received_at.is_some(), committed, "receipt {}", r.id);
    }
}

#[test]
fn nothing_crosses_while_the_road_is_shut() {
    let y = year(true);
    let (s0, s1) = (&y.s0, &y.s1);
    assert!(
        y.shut_said.starts_with("the county road is shut"),
        "{}",
        y.shut_said
    );
    let crossed: Vec<String> = y.w.ledger[s0.ledger..s1.ledger]
        .iter()
        .filter(|e| crosses(&e.reason))
        .map(|e| e.reason.clone())
        .collect();
    assert!(crossed.is_empty(), "{crossed:?}");
    let (a, b) = (&s0.book, &s1.book);
    assert_eq!(
        (a.crates_in, a.loads_out, a.households_in, a.leavers_out),
        (b.crates_in, b.loads_out, b.households_in, b.leavers_out)
    );
    assert_eq!((a.cars_in, a.cars_out), (b.cars_in, b.cars_out));
    assert_eq!((a.buses_in, a.buses_out), (b.buses_in, b.buses_out));
    assert_eq!(s0.households, s1.households);
    assert!(
        b.drives_refused > a.drives_refused,
        "nobody tried to drive out"
    );
    assert!(
        b.calls_missed > a.calls_missed,
        "the van never missed a call"
    );
}

#[test]
fn held_crates_come_once_when_it_opens() {
    let y = year(true);
    let w = &y.w;
    let held = &y.s1.held_orders;
    assert!(!held.is_empty(), "no crates waited");
    assert!(
        w.gateway.held_orders.is_empty(),
        "{:?}",
        w.gateway.held_orders
    );
    for o in held {
        let r: Vec<&Receipt> = w
            .gateway
            .receipts
            .iter()
            .filter(|r| r.order == Some(*o))
            .collect();
        assert_eq!(r.len(), 1, "order {o}");
        assert!(
            r[0].crossed_at >= shut_end(),
            "order {o} crossed while shut"
        );
        assert!(r[0].held_hours > 0, "order {o} held no hours");
        let s = w.finance.orders[o.index()].shipment.expect("shipped");
        assert!(w.shipments[s.index()].committed_at.is_some(), "order {o}");
    }
}

#[test]
fn the_grain_waits_in_the_granary_and_is_sold_once_when_it_opens() {
    let base = year(false);
    let y = year(true);
    assert!(y.s1.lots_kg > 0, "no grain waited");
    let crossed = |w: &World| -> Vec<Tick> {
        w.gateway
            .receipts
            .iter()
            .filter(|r| r.freight == Freight::Grain)
            .map(|r| r.crossed_at)
            .collect()
    };
    let b = crossed(&base.w);
    let t = crossed(&y.w);
    assert!(b.iter().all(|x| *x < shut_end()), "{b:?}");
    assert!(!t.is_empty() && t.iter().all(|x| *x >= shut_end()), "{t:?}");
    let sold = y
        .w
        .ledger
        .iter()
        .filter(|e| e.ledger == Ledger::Money && e.reason.starts_with("grain sold to the towns"))
        .filter(|e| e.tick >= y.start.tick)
        .count();
    assert_eq!(sold, t.len());
    assert_eq!(
        y.w.gateway.book.grain_kg_out,
        base.w.gateway.book.grain_kg_out
    );
    assert!(y.w.gateway.lots.is_empty());
}

#[test]
fn a_leaver_who_finds_the_road_shut_goes_home_and_leaves_when_it_opens() {
    let base = year(false);
    let y = year(true);
    let (a, b, c) = (y.movers[0], y.movers[1], y.movers[2]);
    assert_eq!(y.s1.to_leave, vec![b, c]);
    assert!(
        y.s1.b_note
            .starts_with("turned back at the county boundary"),
        "{}",
        y.s1.b_note
    );
    assert!(!y.c_set_off, "set off over a shut road");
    let ga = moved_away(&y.w, a);
    assert!(ga.len() == 1 && ga[0] < shut_at(), "{ga:?}");
    for r in [b, c] {
        let g = moved_away(&y.w, r);
        assert!(g.len() == 1 && g[0] >= shut_end(), "{r}: {g:?}");
    }
    let bb = moved_away(&base.w, b);
    assert!(bb.len() == 1 && bb[0] < shut_end(), "{bb:?}");
    assert!(y.w.gateway.to_leave.is_empty());
}

#[test]
fn newcomers_wait_until_it_opens() {
    let base = year(false);
    let y = year(true);
    let block = y.s1.block.clone().unwrap_or_default();
    assert!(block.starts_with("the county road is shut"), "{block}");
    assert_eq!(y.s0.households, y.s1.households);
    let came = |w: &World| -> Vec<Tick> {
        w.households[y.start.households..]
            .iter()
            .filter(|h| h.home == y.a_home)
            .filter_map(|h| {
                w.ledger
                    .iter()
                    .find(|e| {
                        e.to == Account::Household(h.id) || e.from == Account::Household(h.id)
                    })
                    .map(|e| e.tick)
            })
            .collect()
    };
    let t = came(&y.w);
    let b = came(&base.w);
    assert!(t.len() == 1 && t[0] >= shut_end(), "{t:?}");
    assert!(b.len() == 1 && b[0] < shut_end(), "{b:?}");
}

#[test]
fn the_train_keeps_running_and_the_bus_waits_in_the_towns() {
    let y = year(true);
    assert!(
        y.s1.town_trips > y.s0.town_trips,
        "no train journeys while shut"
    );
    assert_eq!(y.s0.book.buses_in, y.s1.book.buses_in);
    assert!(
        y.s1.bus_note.starts_with("held in the towns"),
        "{}",
        y.s1.bus_note
    );
    assert!(
        y.w.gateway.book.buses_in > y.s1.book.buses_in,
        "the bus never came back"
    );
}

#[test]
fn a_save_made_while_the_road_is_shut_replays_the_same() {
    let y = year(true);
    assert!(y.mid_tick > shut_at() && y.mid_tick < shut_end());
    let mut l = World::load_string(&y.mid_save).expect("load");
    assert!(l.road_shut());
    l.run_until(y.s1.tick);
    assert_eq!(l.gateway.held_orders, y.s1.held_orders);
    assert_eq!(l.gateway_lines(), y.s1.panel);
    l.run_until(at(LAST_DAY, 0, 0));
    assert_eq!(l.state_hash(), y.w.state_hash());
}

#[test]
fn the_road_shuts_only_under_the_contract_and_for_three_days_at_most() {
    let mut w = ec_sim::soak::region(GATEWAY_SEED, false).w;
    w.run_until(at(FIRST_DAY, 0, 0));
    assert!(
        !w.save_string().contains("\ngateway"),
        "a gateway chunk with the contract off"
    );
    assert!(w.submit(Command::ShutCountyRoad { hours: 24 }).is_err());
    w.submit(Command::SetGateways { on: true }).expect("on");
    assert!(w
        .submit(Command::ShutCountyRoad {
            hours: MAX_SHUT_HOURS + 1
        })
        .is_err());
    assert!(
        w.submit(Command::ShutCountyRoad { hours: 0 }).is_err(),
        "opened an open road"
    );
    w.submit(Command::ShutCountyRoad {
        hours: MAX_SHUT_HOURS,
    })
    .expect("shut");
    assert!(
        w.submit(Command::SetGateways { on: false }).is_err(),
        "off while shut"
    );
    w.run_until(w.tick + 86_400);
    assert!(w.gateway_waiting() > 0, "nothing waits after a day shut");
    w.submit(Command::ShutCountyRoad { hours: 0 })
        .expect("open");
    assert!(!w.road_shut());
    assert!(
        w.submit(Command::SetGateways { on: false }).is_err(),
        "off while crates wait"
    );
    w.run_until(w.tick + 2 * 86_400);
    assert_eq!(w.gateway_waiting(), 0);
    w.submit(Command::SetGateways { on: false })
        .expect("off when empty");
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn without_the_contract_grain_is_sold_at_harvest_as_before() {
    let mut w = ec_sim::soak::region(GATEWAY_SEED, false).w;
    w.run_until(at(FIRST_DAY, 0, 0));
    let from = w.ledger.len();
    w.run_until(at(44, 0, 0));
    let sold: Vec<&str> = w.ledger[from..]
        .iter()
        .filter(|e| e.reason.starts_with("sold to the merchant in the towns"))
        .map(|e| e.reason.as_str())
        .collect();
    assert!(!sold.is_empty(), "no grain sold at harvest");
    assert!(w.gateway.receipts.is_empty() && w.gateway.lots.is_empty());
    assert_eq!(w.gateway.book.crates_in, 0);
}

/// Review finding: a villager waiting to move away who is out (here,
/// walking home after turning back at the boundary) when the road opens
/// still goes once they can set off.
#[test]
fn a_leaver_still_on_the_way_home_when_it_opens_still_goes() {
    let mut w = start();
    w.run_until(shut_at());
    let rid = movers(&w)[0];
    assert!(w.begin_leaving(rid, "a job far away"));
    w.submit(Command::ShutCountyRoad { hours: SHUT_HOURS })
        .expect("shut");
    let turned = |w: &World| {
        w.resident(rid)
            .exceptions
            .iter()
            .any(|e| e.1.starts_with("turned back at the county boundary"))
    };
    let until = w.tick + 3_600;
    while !turned(&w) && w.tick < until {
        let t = w.tick + 10;
        w.run_until(t);
    }
    assert!(turned(&w), "never reached the boundary");
    assert!(
        !matches!(w.resident(rid).state, ResState::At(_)),
        "{:?}",
        w.resident(rid).state
    );
    w.submit(Command::ShutCountyRoad { hours: 0 })
        .expect("open");
    let t = w.tick + 6 * 3_600;
    w.run_until(t);
    assert_eq!(
        moved_away(&w, rid).len(),
        1,
        "{}",
        w.resident(rid).last_note
    );
    assert!(w.gateway.to_leave.is_empty());
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

/// Review finding: a bus already on its way in from the towns when the road
/// shuts does not come in over it.
#[test]
fn a_bus_on_its_way_in_when_the_road_shuts_does_not_cross() {
    use ec_sim_logistics::bus::RunPhase;
    let mut w = start();
    let on_way = |w: &World| {
        w.bus
            .runs
            .iter()
            .find(|r| r.phase == RunPhase::ToBoundary)
            .map(|r| r.id)
    };
    let until = w.tick + 86_400;
    while on_way(&w).is_none() && w.tick < until {
        let t = w.tick + 60;
        w.run_until(t);
    }
    let run = on_way(&w).expect("a bus on its way in");
    w.submit(Command::ShutCountyRoad { hours: 2 })
        .expect("shut");
    let buses_in = w.gateway.book.buses_in;
    let t = w.tick + 3_600;
    w.run_until(t);
    assert_eq!(
        w.gateway.book.buses_in, buses_in,
        "a bus crossed a shut road"
    );
    let r = w.bus.runs.iter().find(|r| r.id == run).expect("the run");
    assert!(
        matches!(r.phase, RunPhase::HeldInTowns | RunPhase::ToBoundary),
        "{:?}: {}",
        r.phase,
        r.note
    );
    let t = w.tick + 2 * 3_600;
    w.run_until(t);
    assert!(w.gateway.book.buses_in > buses_in, "the bus never came in");
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}
