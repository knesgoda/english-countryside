//! Cases found in review of Section 33 (fires): each fails without its fix.

use super::*;
use crate::fire_report::{station_place, STATION_AT};
use crate::villages_report::brookside_managed;
use crate::world::Command;
use ec_sim_core::time::at;
use ec_sim_core::PosMm;

/// Brookside with a fire station and fires on, at 20:00 the next day.
fn evening() -> (World, u64) {
    let (mut w, day) = brookside_managed();
    w.submit(Command::PlaceBuilding {
        def: "ec.fire_station".into(),
        front: PosMm::new(STATION_AT.0 * 1000, STATION_AT.1 * 1000, 0),
        rot: 0,
    })
    .unwrap();
    w.submit(Command::SetFires { on: true }).unwrap();
    w.run_until(at(day + 1, 20, 0));
    (w, day + 1)
}

fn occupied_home(w: &World) -> PlaceId {
    w.households
        .iter()
        .rev()
        .find(|h| !h.members.is_empty())
        .map(|h| h.home)
        .unwrap()
}

#[test]
fn a_fire_drawn_before_fires_were_turned_off_does_not_start() {
    let (mut w, _) = evening();
    let home = occupied_home(&w);
    // The night's draw picked this home for an hour from now.
    let t = w.tick + HOUR;
    w.schedule(t, Event::FireStart { place: home });
    let mut on = w.clone();
    w.submit(Command::SetFires { on: false }).unwrap();
    w.run_until(t + MIN);
    on.run_until(t + MIN);
    assert_eq!(on.fires.fires.len(), 1, "with fires on it starts");
    assert!(w.fires.fires.is_empty(), "fires off: no new fire");
}

#[test]
fn a_firefighter_waiting_at_the_station_stays_for_the_engine() {
    let (mut w, _) = evening();
    let home = occupied_home(&w);
    w.fires.scripted = vec![(false, (12, 4))];
    w.start_fire_now(home).unwrap();
    // Until the first of the crew is in, waiting for the others.
    let mut first = None;
    for _ in 0..600 {
        w.run_until(w.tick + 1);
        let st = &w.fires.stations[0];
        if let Some(r) = st.ready.first() {
            if st.ready.len() < CREW {
                first = Some(*r);
                break;
            }
        }
    }
    let r = first.expect("someone in before the crew is made up");
    let station = w.fires.stations[0].place;
    assert_eq!(w.resident(r).state, ResState::At(station));
    // Their household plans again (as anything can make it): they must
    // not walk off before the engine goes.
    let hh = w.resident(r).household;
    w.schedule(w.tick, Event::Replan { household: hh });
    loop {
        w.run_until(w.tick + 1);
        let u = w.fires.stations[0].engine;
        if w.emergency.responders[u.index()].phase != Stage::Mobilising {
            break;
        }
        let s = w.resident(r).state.clone();
        assert_eq!(s, ResState::At(station), "left the station at {}", w.tick);
    }
    assert_eq!(
        w.resident(r).state,
        ResState::Crew {
            unit: w.fires.stations[0].engine
        }
    );
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn crew_pay_the_council_could_not_afford_is_paid_later() {
    let (mut w, _) = evening();
    // Brookside's council has nothing left at a payday.
    let all = w.balance(Account::Parish);
    let gone = w.move_money(Account::Parish, Account::External, all, "test: spent", None);
    assert_eq!(gone, all);
    let st = station_place(&w);
    let roster = w.fires.stations[0].roster.len() as i64;
    assert!(roster > 0);
    let mark = w.ledger.len();
    w.fire_payday();
    let owed = w.fires.stations[0].owed_p;
    assert_eq!(owed, roster * retainer_week_p(), "this week unpaid");
    // Money comes in again; the next payday pays this week and last.
    w.move_money(
        Account::External,
        Account::Parish,
        100_000_000,
        "test: grant",
        None,
    );
    w.fire_payday();
    let paid: i64 = w.ledger[mark..]
        .iter()
        .filter(|e| e.reason == "on-call firefighters' pay")
        .map(|e| e.amount)
        .sum();
    assert_eq!(paid, 2 * roster * retainer_week_p(), "two weeks' retainers");
    assert_eq!(w.fires.stations[0].owed_p, 0);
    let lines = w.station_lines(st);
    assert!(!lines.iter().any(|l| l.contains("owed")), "{lines:?}");
}

#[test]
fn fires_off_and_on_again_still_draw_once_a_day() {
    let (mut w, day) = evening();
    w.submit(Command::SetFires { on: false }).unwrap();
    w.submit(Command::SetFires { on: true }).unwrap();
    w.run_until(at(day + 4, 12, 0));
    let draws = w
        .events
        .values()
        .filter(|e| matches!(e, Event::FireDraw { .. }))
        .count();
    assert_eq!(draws, 1, "one nightly draw pending");
    assert_eq!(w.fires.drawn, day + 4);
}
