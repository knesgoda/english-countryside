//! In-crate tests for the railway (Section 35): the parts the public
//! commands cannot reach on their own.

use super::*;
use crate::rail_report::build;
use crate::villages_report::brookside_managed;
use ec_sim_core::time::at;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn rail(w: &mut World, x: i64, y: i64, raised: bool) -> Result<String, String> {
    w.submit(crate::world::Command::BuildRailway {
        to: m(x, y),
        bend: None,
        raised,
    })
}

/// Riding through the end of the line is not a way to go back where you
/// came from: Brookside to Brookside has no trip, Thornley (the end) goes
/// either way, and the towns are reached from a call on the way back.
#[test]
fn nobody_rides_through_the_end_of_the_line() {
    let f = build();
    let t = f.w.rail_times();
    let (b, th) = (f.brookside_station, f.thornley_station);
    assert_eq!(t.board_off(Some(b), Some(b)), None);
    assert_eq!(t.board_off(Some(b), Some(th)), Some((Some(0), Some(1))));
    assert_eq!(t.board_off(Some(th), Some(b)), Some((Some(1), Some(2))));
    assert_eq!(t.board_off(None, Some(b)), Some((None, Some(0))));
    assert_eq!(t.board_off(None, Some(th)), Some((None, Some(1))));
    assert_eq!(t.board_off(Some(b), None), Some((Some(2), None)));
    assert_eq!(t.board_off(Some(th), None), Some((Some(1), None)));
    assert!(!same_way(Half::Out, Half::In));
    assert!(same_way(Half::End, Half::In));
}

/// A train is at each platform at the time the timetable gives, and off
/// the map before and after the branch.
#[test]
fn the_train_is_where_the_timetable_says() {
    let f = build();
    let mut w = f.w.clone();
    let leaves = at(f.day, 7, 10);
    w.run_until(leaves + 1);
    let r = w
        .rail
        .runs
        .iter()
        .find(|r| r.leaves == leaves)
        .unwrap()
        .clone();
    assert_eq!(train_chain_at(&r, r.at_line - 1), None);
    assert_eq!(train_chain_at(&r, r.at_line), Some(0));
    for c in &r.calls {
        assert_eq!(train_chain_at(&r, c.due), Some(c.chain_mm));
        assert_eq!(train_chain_at(&r, c.due + DWELL - 1), Some(c.chain_mm));
    }
    assert_eq!(train_chain_at(&r, r.off_line), None);
    // Each second it moves no further than the line's speed.
    let mut last = train_chain_at(&r, r.at_line).unwrap();
    for t in r.at_line + 1..r.off_line {
        let c = train_chain_at(&r, t).unwrap();
        assert!(
            (c - last).abs() <= LINE_MM_PER_TICK + 1,
            "{t}: {last} to {c}"
        );
        last = c;
    }
}

/// Children ride half price with the adult they are with; under-fives free.
#[test]
fn children_pay_half_and_under_fives_ride_free() {
    let (w, _) = brookside_managed();
    let age = |a: u32| w.residents.iter().find(|r| r.age == a).map(|r| r.id);
    let adult = w.residents.iter().find(|r| is_adult(r.age)).unwrap().id;
    assert_eq!(w.fare_for(adult, false), FARE_P);
    if let Some(c) = (5..=15).find_map(age) {
        assert_eq!(w.fare_for(c, true), CHILD_FARE_P);
    }
    if let Some(c) = (0..=4).find_map(age) {
        assert_eq!(w.fare_for(c, true), 0);
    }
}

/// The line must bridge the brook, and a brook added later must pass under
/// a bridge.
#[test]
fn the_brook_is_crossed_on_a_bridge() {
    let p = crate::brookside::village_with(true);
    let mut w = p.w;
    w.submit(crate::world::Command::SetPublicWorks {
        mode: crate::works::WorksMode::Creative,
        grant_p: 0,
    })
    .unwrap();
    let e = rail(&mut w, -300, -230, false).unwrap_err();
    assert!(
        e.contains("Brook on the level") && e.contains("bridge"),
        "{e}"
    );
    rail(&mut w, 160, -230, false).unwrap();
    let e = rail(&mut w, 40, -230, false).unwrap_err();
    assert!(e.contains("on the level"), "{e}");
    let ok = rail(&mut w, 40, -230, true).unwrap();
    assert!(ok.contains("on a bridge"), "{ok}");
    rail(&mut w, -300, -230, false).unwrap();
    // Without the brook: the line first, then a brook across it is refused.
    let (mut w, _) = brookside_managed();
    rail(&mut w, -300, -230, false).unwrap();
    let e = w.submit(crate::brookside::brook_command()).unwrap_err();
    assert!(e.contains("railway"), "{e}");
}

/// A field cannot be laid out across the line.
#[test]
fn no_field_across_the_railway() {
    let fw = crate::t09c::farm_world();
    let mut w = fw.w.clone();
    let gw = w.rail_gateway().unwrap();
    let (gx, gy) = (gw.x / 1000, gw.y / 1000);
    // Through a field already there: refused.
    let e = rail(&mut w, gx - 600, gy, false).unwrap_err();
    assert!(e.contains("would run through Top Field"), "{e}");
    rail(&mut w, gx - 60, gy, false).unwrap();
    let corners = vec![
        m(gx - 58, gy - 60),
        m(gx - 2, gy - 60),
        m(gx - 2, gy + 60),
        m(gx - 58, gy + 60),
    ];
    let e = w
        .submit(crate::world::Command::AddField {
            name: "Rail Close".into(),
            corners,
            farm: fw.farm,
        })
        .unwrap_err();
    assert!(e.contains("railway"), "{e}");
}

/// The rail chunk saves and loads every part of the railway.
#[test]
fn the_rail_chunk_round_trips() {
    let f = build();
    let mut w = f.w.clone();
    w.submit(crate::world::Command::DisruptTrain {
        leaves: at(f.day, 9, 10),
        cancel: false,
    })
    .unwrap();
    w.run_until(at(f.day, 7, 30));
    assert!(!w.rail.runs.is_empty() && !w.rail.disrupt.is_empty());
    let back = load_chunk(&save_chunk(&w)).unwrap();
    assert_eq!(back, w.rail);
}

/// Someone on the platform who cannot pay the fare does not board: within
/// the villages they walk instead.
#[test]
fn who_cannot_pay_walks_instead() {
    let f = build();
    let mut w = f.w.clone();
    let sam = f.joiners[1];
    let h = w.resident(sam).household;
    w.run_until(at(f.day, 7, 26));
    assert!(
        w.rail.waiting.iter().any(|x| x.who == sam),
        "{}",
        w.resident(sam).last_note
    );
    let cash = w.households[h.index()].cash_p;
    w.move_money(
        Account::Household(h),
        Account::External,
        cash,
        "test: spent",
        None,
    );
    w.run_until(at(f.day, 7, 29));
    assert!(!matches!(w.resident(sam).state, ResState::Train { .. }));
    assert!(matches!(w.resident(sam).state, ResState::Walking(_)));
    assert!(
        w.resident(sam)
            .last_note
            .contains("could not pay the train fare"),
        "{}",
        w.resident(sam).last_note
    );
    assert!(w.rail_violations().is_empty());
}

/// Someone who waits 75 minutes on a platform for a train that never comes
/// (Sunday night) gives up and goes home.
#[test]
fn nobody_waits_all_night_on_a_platform() {
    let f = build();
    let mut w = f.w.clone();
    let sam = f.joiners[1];
    // Late on Sunday, no more trains: put him on the platform by hand with
    // a leg to Brookside in his plan.
    let sunday = f.day + 6;
    w.run_until(at(sunday, 20, 0));
    let station = f.thornley_station;
    let home = w.resident(sam).home;
    let _ = home;
    let r = &mut w.residents[sam.index()];
    r.state = ResState::At(station);
    r.plan = vec![Activity {
        depart_at: at(sunday, 20, 0),
        dest: f.workshop,
        purpose: Purpose::Visit,
        carry: vec![],
    }];
    r.plan_idx = 0;
    w.join_rail_queue(sam, station, f.brookside_station, vec![]);
    w.run_until(at(sunday, 21, 20));
    assert!(!w.rail.waiting.iter().any(|x| x.who == sam));
    assert!(
        w.resident(sam).last_note.contains("no train came")
            || matches!(w.resident(sam).state, ResState::Walking(_)),
        "{}",
        w.resident(sam).last_note
    );
}
