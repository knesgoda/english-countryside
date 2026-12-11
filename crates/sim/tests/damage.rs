//! SYS-13 part 3: flood water into buildings. The T-09 part 5 report
//! (`ec_headless t09e`) floods Water Lane; these cover the rest: anyone on
//! the way turned away at the door, a shut school and surgery, a home under
//! repair taking no newcomers, the save round-trip.

use ec_sim::brookside;
use ec_sim::damage::*;
use ec_sim::health::ReqState;
use ec_sim::model::*;
use ec_sim::paired;
use ec_sim::t09e;
use ec_sim::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, TICKS_PER_DAY, TICKS_PER_MINUTE};
use ec_sim_core::PosMm;

const MIN: u64 = TICKS_PER_MINUTE;

/// Mark `place` as flooded and being repaired for `days` (as if the water
/// had come and gone this tick).
fn shut(w: &mut World, place: PlaceId, days: u64) {
    let p = w.place(place).clone();
    let t = w.tick;
    w.damage.wet.push(Wet {
        place,
        building: p.building,
        kind: p.kind,
        area_m2: 50,
        water_in: t,
        water_out: Some(t),
        deepest_mm: 50,
        until: Some(t + days * TICKS_PER_DAY),
        damage_p: damage_p(50, 50),
        excess_p: 0,
        stock_lost: 0,
        done: false,
        household: None,
    });
}

fn walking_to(w: &World, kind: PlaceKind) -> Option<(ResidentId, PlaceId, u64)> {
    w.residents.iter().find_map(|r| match &r.state {
        ResState::Walking(t) if w.place(t.to).kind == kind && t.arrive > w.tick + 2 * MIN => {
            Some((r.id, t.to, t.arrive))
        }
        _ => None,
    })
}

#[test]
fn someone_on_the_way_is_turned_away_at_the_door() {
    let p = brookside::village();
    let mut w = p.w;
    w.run_until(at(p.day, 8, 0));
    let mut found = None;
    while found.is_none() && w.tick < at(p.day, 20, 0) {
        w.run_until(w.tick + MIN);
        found = walking_to(&w, PlaceKind::Shop);
    }
    let (rid, shop, arrive) = found.expect("someone walks to the shop");
    shut(&mut w, shop, 3);
    w.run_until(arrive + MIN);
    let name = w.place(shop).name.clone();
    let r = w.resident(rid);
    assert!(
        r.exceptions.iter().any(|e| e.1.starts_with("turned away: ")
            && e.1
                .contains(&format!("{name} is shut for flood repairs until"))),
        "{:?}",
        r.exceptions
    );
    assert!(
        !matches!(r.state, ResState::At(x) if x == shop),
        "{} stayed in the shut shop",
        r.name
    );
    // Nobody sets off for it the next day.
    let next = at(p.day + 1, 0, 0);
    w.run_until(next);
    while w.tick < next + TICKS_PER_DAY {
        w.run_until(w.tick + MIN);
        for r in &w.residents {
            if let ResState::Walking(t) = &r.state {
                assert!(
                    t.to != shop || t.purpose == Purpose::Home,
                    "{} set off for the shut shop",
                    r.name
                );
            }
        }
    }
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn a_shut_school_keeps_its_pupils_home_and_nobody_is_left_alone() {
    let p = brookside::village();
    let mut w = p.w;
    w.run_until(at(p.day, 0, 0));
    let schools: Vec<PlaceId> = w
        .places
        .iter()
        .filter(|x| x.kind == PlaceKind::School)
        .map(|x| x.id)
        .collect();
    assert!(!schools.is_empty());
    let pupils = w
        .residents
        .iter()
        .filter(|r| r.school.is_some_and(|s| schools.contains(&s)))
        .count();
    assert!(pupils > 0);
    for s in &schools {
        shut(&mut w, *s, 3);
    }
    let end = at(p.day, 18, 0);
    while w.tick < end {
        w.run_until(w.tick + MIN);
        for r in &w.residents {
            if let ResState::Walking(t) = &r.state {
                assert!(
                    !schools.contains(&t.to),
                    "{} set off for the shut school",
                    r.name
                );
            }
        }
        let v = w.check_invariants();
        assert!(v.is_empty(), "{v:?}");
    }
}

#[test]
fn a_shut_surgery_books_nobody() {
    let p = paired::village();
    let mut w = p.w;
    w.run_until(at(p.day, 0, 0));
    w.submit(Command::SetHealthcare { on: true }).unwrap();
    w.submit(Command::PlaceBuilding {
        def: "ec.surgery".into(),
        front: PosMm::new(284_000, -30_000, 0),
        rot: 3,
    })
    .unwrap();
    let s = w
        .places
        .iter()
        .rev()
        .find(|x| x.kind == PlaceKind::Surgery)
        .unwrap()
        .id;
    let mut open = w.clone();
    shut(&mut w, s, 5);
    let end = at(p.day + 4, 0, 0);
    open.run_until(end);
    w.run_until(end);
    let booked_here = |w: &World| {
        w.health
            .open
            .iter()
            .chain(w.health.done.iter())
            .filter(|q| {
                matches!(q.state, ReqState::Booked { at, .. } | ReqState::Seen { at, .. } if at == s)
            })
            .count()
    };
    assert!(booked_here(&open) > 0, "the open surgery books patients");
    assert_eq!(booked_here(&w), 0, "the shut surgery books nobody");
    assert!(w.check_invariants().is_empty());
}

#[test]
fn a_home_under_repair_takes_no_newcomers_until_it_is_done() {
    let p = brookside::village();
    let mut w = p.w;
    w.run_until(at(p.day, 0, 0));
    // A new lane up the valley side, and a cottage on it.
    w.submit(Command::BuildRoad {
        a: PosMm::new(t09e::LANE_X * 1000, 0, 0),
        b: PosMm::new(t09e::LANE_X * 1000, 24_000, 0),
        kind: ec_sim::geo::EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .expect("a lane");
    w.submit(Command::PlaceBuilding {
        def: "ec.cottage".into(),
        front: PosMm::new((t09e::LANE_X + 5) * 1000, 12_000, 0),
        rot: 3,
    })
    .expect("a new cottage");
    let home = w.places.last().unwrap().id;
    assert_eq!(w.place(home).kind, PlaceKind::Home);
    // Flooded before anyone moved in: two village days of repairs.
    shut(&mut w, home, 2);
    assert!(!w.vacant_homes().contains(&home));
    let lived = |w: &World| {
        w.households
            .iter()
            .any(|h| h.home == home && !h.members.is_empty())
    };
    w.run_until(at(p.day + 2, 0, 0) - MIN);
    assert!(!lived(&w), "nobody moves into a home under repair");
    w.run_until(at(p.day + 9, 0, 0));
    assert!(w.damage.wet[0].done, "repaired");
    assert!(lived(&w), "newcomers move in once it is repaired");
    assert!(w.check_invariants().is_empty());
}

#[test]
fn the_damage_survives_a_save_and_old_saves_have_no_chunk() {
    let lw = t09e::lane_world();
    let mut w = lw.w.clone();
    assert!(!w.save_string().contains("\ndamage "));
    t09e::storm(&mut w);
    w.run_until(at(t09e::STORM_DAY + 3, 0, 0));
    assert!(!w.damage.wet.is_empty());
    let s = w.save_string();
    assert!(s.contains("\ndamage "));
    let mut b = World::load_string(&s).expect("load");
    assert_eq!(b.damage, w.damage);
    assert_eq!(b.state_hash(), w.state_hash());
    let end = at(t09e::END_DAY, 0, 0);
    w.run_until(end);
    b.run_until(end);
    assert_eq!(b.save_string(), w.save_string());
    assert!(w.damage.wet.iter().all(|x| x.done));
}

#[test]
fn a_school_flooded_in_the_day_sends_every_pupil_home_looked_after() {
    let p = brookside::village();
    let mut w = p.w;
    w.run_until(at(p.day, 11, 0));
    let school = w
        .places
        .iter()
        .find(|x| x.kind == PlaceKind::School)
        .unwrap()
        .id;
    let inside = w
        .residents
        .iter()
        .filter(|r| r.state == ResState::At(school))
        .count();
    assert!(inside > 10, "a school day: {inside} in");
    w.flood_place_now(school, 50);
    assert!(w.shut_for_repairs(school));
    while w.tick < at(p.day, 20, 0) {
        w.run_until(w.tick + MIN);
        let v = w.check_invariants();
        assert!(v.is_empty(), "{v:?}");
    }
    let left: Vec<String> = w
        .residents
        .iter()
        .filter(|r| r.state == ResState::At(school))
        .map(|r| r.name.clone())
        .collect();
    assert!(left.is_empty(), "still at the flooded school: {left:?}");
    // Nobody is taken there the next morning.
    let next = at(p.day + 1, 0, 0);
    w.run_until(next);
    while w.tick < at(p.day + 1, 12, 0) {
        w.run_until(w.tick + MIN);
        for r in &w.residents {
            if let ResState::Walking(t) = &r.state {
                assert!(t.to != school, "{} set off for the shut school", r.name);
            }
        }
    }
}

#[test]
fn a_flooded_surgery_calls_off_its_appointments_without_a_miss() {
    let p = paired::village();
    let mut w = p.w;
    w.run_until(at(p.day, 0, 0));
    w.submit(Command::SetHealthcare { on: true }).unwrap();
    w.submit(Command::PlaceBuilding {
        def: "ec.surgery".into(),
        front: PosMm::new(284_000, -30_000, 0),
        rot: 3,
    })
    .unwrap();
    let s = w
        .places
        .iter()
        .rev()
        .find(|x| x.kind == PlaceKind::Surgery)
        .unwrap()
        .id;
    // Run until appointments are booked there for later.
    let booked = |w: &World| -> Vec<u32> {
        w.health
            .open
            .iter()
            .filter(|q| matches!(q.state, ReqState::Booked { at, slot, .. } if at == s && slot > w.tick))
            .map(|q| q.id)
            .collect()
    };
    while booked(&w).is_empty() && w.tick < at(p.day + 6, 0, 0) {
        w.run_until(w.tick + 30 * MIN);
    }
    let ids = booked(&w);
    assert!(!ids.is_empty(), "appointments booked");
    let missed = w.health.stats.missed;
    w.flood_place_now(s, 80);
    w.run_until(w.tick + 3 * TICKS_PER_DAY);
    assert_eq!(
        w.health.stats.missed, missed,
        "no missed appointment for the flood"
    );
    for id in ids {
        let q = w
            .health
            .open
            .iter()
            .chain(w.health.done.iter())
            .find(|q| q.id == id)
            .unwrap();
        assert_eq!(q.tries, 0);
        assert!(
            q.history.iter().any(|h| h.1.contains("called off")),
            "{:?}",
            q.history
        );
        assert!(
            !matches!(q.state, ReqState::Booked { at, .. } | ReqState::Seen { at, .. } if at == s),
            "{:?}",
            q.state
        );
    }
    assert!(w.check_invariants().is_empty());
}
