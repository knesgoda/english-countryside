//! A fire station with an on-call crew, shared between two villages'
//! councils (SYS-11 shared services; T-08 part 2).

use ec_sim::fire::*;
use ec_sim::fire_report::{self as fr, station_place, STATION_AT};
use ec_sim::model::*;
use ec_sim::villages_report::{brookside_managed, found_netherby};
use ec_sim::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, TICKS_PER_DAY, TICKS_PER_MINUTE};
use ec_sim_core::PosMm;

const NETHERBY: VillageId = VillageId(1);
const MIN: u64 = TICKS_PER_MINUTE;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

/// Brookside with a fire station at the report's spot, a day on.
fn with_station() -> (World, u64) {
    let (mut w, day) = brookside_managed();
    w.submit(Command::PlaceBuilding {
        def: "ec.fire_station".into(),
        front: m(STATION_AT.0, STATION_AT.1),
        rot: 0,
    })
    .expect("station");
    w.submit(Command::SetFires { on: true }).expect("fires");
    w.run_until(at(day + 1, 0, 0));
    (w, day + 1)
}

/// The first occupied home whose household is all `home` (or all out).
fn home_where(w: &World, all_in: bool) -> PlaceId {
    w.households
        .iter()
        .filter(|h| !h.members.is_empty())
        .find(|h| {
            h.members.iter().all(|r| {
                let at_home = w.resident(*r).state == ResState::At(h.home);
                at_home == all_in
            })
        })
        .map(|h| h.home)
        .expect("such a home")
}

#[test]
fn the_report_passes() {
    let rep = fr::run();
    for c in &rep.checks {
        assert!(c.pass, "{}: {}", c.name, c.detail);
    }
}

#[test]
fn off_by_default_and_nothing_saved() {
    let (mut w, _) = brookside_managed();
    assert!(!w.save_string().contains("\nfires"));
    w.submit(Command::SetFires { on: true }).unwrap();
    assert!(w.save_string().contains("\nfires"));
    // 26,180 dwelling fires a year in 25.83 million homes, a villager year
    // being 28 days.
    assert_eq!(daily_risk_per_billion(), 36_198);
}

#[test]
fn how_far_a_fire_goes_and_what_it_costs() {
    assert_eq!(extent_at(true, 100, 10, 20), Extent::None);
    assert_eq!(extent_at(false, 9, 10, 20), Extent::Item);
    assert_eq!(extent_at(false, 10, 10, 20), Extent::Room);
    assert_eq!(extent_at(false, 20, 10, 20), Extent::Beyond);
    assert_eq!(bill_p(Extent::None, 80), 0);
    assert!(bill_p(Extent::Item, 80) < bill_p(Extent::Room, 80));
    assert!(bill_p(Extent::Room, 80) < bill_p(Extent::Beyond, 80));
    // A bigger home costs more to rebuild, not to put out a chip pan.
    assert_eq!(bill_p(Extent::Item, 80), bill_p(Extent::Item, 160));
    assert!((bill_p(Extent::Beyond, 160) - 2 * bill_p(Extent::Beyond, 80)).abs() <= 1);
    assert_eq!(repair_ticks(Extent::Item), 0);
    assert!(
        repair_ticks(Extent::Room) > 0 && repair_ticks(Extent::Room) < repair_ticks(Extent::Beyond)
    );
    // NJC retained rates (July 2025) brought to 2026 money.
    assert!(retainer_week_p() > RETAINER_P_2025 / 52);
    assert!(hourly_p() > HOURLY_P_2025 && disturbance_p() > DISTURBANCE_P_2025);
}

#[test]
fn at_the_average_response_the_shares_come_out_as_published() {
    // England's dwelling fires: 29% no fire damage, 34% the item, 22% the
    // room, 14% beyond. An engine at the average, 8 min 15 s after a call
    // two minutes in; every pair of spread times a second apart.
    let arrive = 2 * MIN + 8 * MIN + 15;
    let (mut item, mut room, mut beyond) = (0u64, 0u64, 0u64);
    for r in ROOM_AFTER.0..=ROOM_AFTER.1 {
        for b in BEYOND_AFTER.0..=BEYOND_AFTER.1 {
            match extent_at(false, arrive, r, r + b) {
                Extent::Item => item += 1,
                Extent::Room => room += 1,
                _ => beyond += 1,
            }
        }
    }
    let all = item + room + beyond;
    let burning = 1000 - NO_FIRE_DAMAGE_PER_MILLE;
    let per_mille = |n: u64| n * burning / all;
    assert_eq!(NO_FIRE_DAMAGE_PER_MILLE, 290);
    assert!(
        (330..=350).contains(&per_mille(item)),
        "item {}",
        per_mille(item)
    );
    assert!(
        (220..=240).contains(&per_mille(room)),
        "room {}",
        per_mille(room)
    );
    assert!(
        (130..=145).contains(&per_mille(beyond)),
        "beyond {}",
        per_mille(beyond)
    );
}

#[test]
fn sharing_a_station_needs_a_station_another_council_and_a_fair_share() {
    let (mut w, _) = with_station();
    let st = station_place(&w);
    let e = w
        .submit(Command::ShareStation {
            station: st,
            partner: NETHERBY,
            share_pct: 40,
        })
        .unwrap_err();
    assert!(e.starts_with("there is no village"), "{e}");
    found_netherby(&mut w);
    let home = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::Home)
        .unwrap()
        .id;
    let e = w
        .submit(Command::ShareStation {
            station: home,
            partner: NETHERBY,
            share_pct: 40,
        })
        .unwrap_err();
    assert_eq!(e, "that is not a fire station");
    let e = w
        .submit(Command::ShareStation {
            station: st,
            partner: NETHERBY,
            share_pct: 91,
        })
        .unwrap_err();
    assert!(e.contains("at most 90%"), "{e}");
    let e = w
        .submit(Command::ShareStation {
            station: st,
            partner: ec_sim::region::FIRST,
            share_pct: 40,
        })
        .unwrap_err();
    assert!(e.contains("already covered"), "{e}");
    let e = w
        .submit(Command::ShareStation {
            station: st,
            partner: NETHERBY,
            share_pct: 0,
        })
        .unwrap_err();
    assert!(e.contains("does not cover"), "{e}");
    w.submit(Command::ShareStation {
        station: st,
        partner: NETHERBY,
        share_pct: 40,
    })
    .unwrap();
    w.submit(Command::ShareStation {
        station: st,
        partner: NETHERBY,
        share_pct: 25,
    })
    .unwrap();
    assert_eq!(w.fires.stations[0].cover.len(), 1);
    assert_eq!(w.fires.stations[0].cover[0].share_pct, 25);
    let lines = w.station_lines(st);
    assert!(
        lines.iter().any(|l| l.contains("they pay 25%")),
        "{lines:?}"
    );
    w.submit(Command::ShareStation {
        station: st,
        partner: NETHERBY,
        share_pct: 0,
    })
    .unwrap();
    assert!(w.fires.stations[0].cover.is_empty());
}

#[test]
fn a_home_with_nobody_in_is_noticed_later() {
    let (mut w, day) = with_station();
    w.run_until(at(day, 11, 0));
    let empty = home_where(&w, false);
    let fi = w.start_fire_now(empty).unwrap() as usize;
    let f = &w.fires.fires[fi];
    assert_eq!(f.called - f.started, SPOTTED_EMPTY);
    assert!(f.notes[0].text.contains("nobody at home"));
    assert!(w.start_fire_now(empty).is_err(), "already on fire");
    w.run_until(at(day, 3, 0) + TICKS_PER_DAY);
    let f = &w.fires.fires[fi];
    assert!(f.out.is_some(), "{:?}", f.notes);
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn with_no_station_the_county_engine_comes() {
    let (mut w, day) = brookside_managed();
    w.submit(Command::SetFires { on: true }).unwrap();
    w.run_until(at(day, 20, 0));
    let home = home_where(&w, true);
    w.fires.scripted = vec![(false, (12, 4))];
    let fi = w.start_fire_now(home).unwrap() as usize;
    w.run_until(at(day, 23, 30));
    let f = w.fires.fires[fi].clone();
    let u = f.engine.expect("an engine");
    assert_eq!(w.emergency.responders[u.index()].name, "County fire engine");
    let took = f.arrived.unwrap() - f.called;
    assert!(
        took >= CALL_HANDLING + TURNOUT_WHOLETIME + 13 * MIN,
        "{took}"
    );
    assert!(f.out.is_some());
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn two_parents_on_call_never_both_leave_their_children() {
    let (mut w, day) = with_station();
    for h in [3, 7, 17, 21] {
        w.run_until(at(day, h, 0));
        let crew = w.crew_available(0);
        for c in &crew {
            let leaving: Vec<ResidentId> =
                crew.iter().filter(|x| x.1 == c.1).map(|x| x.0).collect();
            for r in &w.residents {
                if !needs_escort(r.age) || r.state != ResState::At(c.1) {
                    continue;
                }
                let hh = &w.households[r.household.index()];
                let cared = hh.members.iter().any(|a| {
                    *a != r.id
                        && !leaving.contains(a)
                        && is_adult(w.resident(*a).age)
                        && w.resident(*a).state == ResState::At(c.1)
                });
                let theirs = hh.members.iter().any(|a| leaving.contains(a));
                assert!(
                    cared || !theirs,
                    "{} would be left alone at {h}:00 if {leaving:?} all went",
                    r.name
                );
            }
        }
    }
}

#[test]
fn natural_fires_are_the_same_every_run() {
    let (mut w, day) = with_station();
    let mut v = w.clone();
    w.run_until(at(day + 20, 0, 0));
    v.run_until(at(day + 10, 0, 0));
    let saved = v.save_string();
    let mut v = World::load_string(&saved).unwrap();
    v.run_until(at(day + 20, 0, 0));
    assert_eq!(w.state_hash(), v.state_hash());
    assert_eq!(w.fires.fires, v.fires.fires);
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn a_station_with_nobody_near_has_no_crew_and_the_county_answers() {
    let (mut w, day) = brookside_managed();
    // Out along a lane west of Bridge Lane: no homes near.
    for (a, b) in [(-330, -530), (-530, -730)] {
        w.submit(Command::BuildRoad {
            a: m(a, -80),
            b: m(b, -80),
            kind: ec_sim::geo::EdgeKind::Street,
            bend: None,
            raised: false,
        })
        .expect("lane");
    }
    w.submit(Command::PlaceBuilding {
        def: "ec.fire_station".into(),
        front: m(-700, -74),
        rot: 0,
    })
    .expect("station");
    assert_eq!(w.fires.stations.len(), 1, "set up when built");
    w.submit(Command::SetFires { on: true }).unwrap();
    w.run_until(at(day + 1, 20, 0));
    let st = station_place(&w);
    assert!(w.fires.stations[0].roster.is_empty());
    let home = home_where(&w, true);
    let fi = w.start_fire_now(home).unwrap() as usize;
    w.run_until(at(day + 1, 23, 30));
    let f = &w.fires.fires[fi];
    let u = f.engine.expect("an engine");
    assert_eq!(w.emergency.responders[u.index()].name, "County fire engine");
    assert!(f.why.contains("only 0 of"), "{}", f.why);
    let lines = w.station_lines(st);
    assert!(
        lines
            .iter()
            .any(|l| l.contains("nobody within five minutes' walk")),
        "{lines:?}"
    );
}
