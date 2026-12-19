//! Section 101: a farmyard comes down, and its fields and flock with it.

use ec_sim::farm::{Crew, Stage};
use ec_sim::model::PlaceKind;
use ec_sim::t09c::{farm_world, FARMYARD_FRONT, TOP_FIELD};
use ec_sim::t09d::flock_world;
use ec_sim::world::{Command, World};
use ec_sim_core::ids::{BuildingId, PlaceId};
use ec_sim_core::time::{TICKS_PER_DAY, TICKS_PER_MINUTE};
use ec_sim_core::PosMm;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn yard(w: &World, farm: PlaceId) -> BuildingId {
    w.place(farm).building
}

/// Runs a day hour by hour, checking the invariants each hour.
fn lives_on(w: &mut World) {
    let end = w.tick + TICKS_PER_DAY;
    while w.tick < end {
        let t = w.tick + 60 * TICKS_PER_MINUTE;
        w.run_until(t);
        let v = w.check_invariants();
        assert!(v.is_empty(), "{v:?}");
    }
}

#[test]
fn a_farmyard_comes_down_and_its_fields_go_with_it() {
    let fw = farm_world();
    let mut w = fw.w.clone();
    let b = yard(&w, fw.farm);
    let r = w.submit(Command::Demolish { building: b }).expect("down");
    assert!(r.contains("2 fields"), "{r}");
    assert!(w.demolished(b));
    assert!(!w.field_live(0) && !w.field_live(1));
    assert!(w.field_line(0).contains("gone with"), "{}", w.field_line(0));
    lives_on(&mut w);
    // The land is free: a new farmyard on the same spot works a field
    // of the same name and shape.
    w.submit(Command::PlaceBuilding {
        def: "ec.farmyard".into(),
        front: m(FARMYARD_FRONT.0, FARMYARD_FRONT.1),
        rot: 2,
    })
    .expect("a new farmyard");
    let farm = w
        .places
        .iter()
        .rev()
        .find(|p| p.kind == PlaceKind::Farm)
        .unwrap()
        .id;
    w.submit(Command::AddField {
        name: "Top Field".into(),
        corners: TOP_FIELD.iter().map(|p| m(p.0, p.1)).collect(),
        farm,
    })
    .expect("the field again");
    assert!(w.field_live(2));
    // A field that went cannot be put to grass.
    let e = w
        .submit(Command::SetFieldUse {
            field: 0,
            pasture: true,
        })
        .unwrap_err();
    assert!(e.contains("went with"), "{e}");
    lives_on(&mut w);
    let back = World::load_string(&w.save_string()).expect("loads");
    assert_eq!(back.save_string(), w.save_string());
}

#[test]
fn the_crop_in_the_ground_is_lost() {
    let fw = farm_world();
    let mut w = fw.w.clone();
    w.farm.fields[0].stage = Stage::Growing;
    let before = w.farm.harvests.len();
    let r = w
        .submit(Command::Demolish {
            building: yard(&w, fw.farm),
        })
        .expect("down");
    assert!(r.contains("the crop lost on Top Field"), "{r}");
    assert_eq!(w.farm.harvests.len(), before + 1);
    assert_eq!(w.farm.harvests.last().unwrap().kg, 0);
    assert!(!w.farm.fields[0].has_crop());
    lives_on(&mut w);
}

#[test]
fn not_while_its_hands_are_out_or_its_harvest_is_under_way() {
    let fw = farm_world();
    let b = yard(&fw.w, fw.farm);
    let hand = fw.w.residents[0].id;
    let mut w = fw.w.clone();
    w.farm.crew.push(Crew {
        resident: hand,
        field: 0,
        since: None,
    });
    let r = w.demolish_refusal(b).unwrap_or_default();
    assert!(r.contains("hands are out"), "{r}");
    let mut w = fw.w.clone();
    w.farm.fields[1].stage = Stage::Ripe;
    w.farm.fields[1].done_m2 = 1_000;
    let r = w.demolish_refusal(b).unwrap_or_default();
    assert!(r.contains("harvest of Brook Piece is under way"), "{r}");
}

/// The flock world, moved on until nobody is out with the flock.
fn quiet_flock() -> (World, PlaceId) {
    let s = flock_world();
    let mut w = s.w;
    for _ in 0..200 {
        if w.demolish_refusal(yard(&w, s.farm)).is_none() {
            return (w, s.farm);
        }
        let t = w.tick + 10 * TICKS_PER_MINUTE;
        w.run_until(t);
    }
    panic!("{:?}", w.demolish_refusal(yard(&w, s.farm)));
}

#[test]
fn the_flock_is_sold_up() {
    let (mut w, farm) = quiet_flock();
    let alive = w.sheep.alive_at(farm).count();
    assert!(alive > 0);
    let r = w
        .submit(Command::Demolish {
            building: yard(&w, farm),
        })
        .expect("down");
    assert!(r.contains("the flock sold up"), "{r}");
    assert_eq!(w.sheep.alive_at(farm).count(), 0);
    assert!(w.sheep.pastures.is_empty());
    assert!(w
        .flock_lines()
        .iter()
        .any(|l| l.contains("sold up as the farm came down")));
    lives_on(&mut w);
    lives_on(&mut w);
    let back = World::load_string(&w.save_string()).expect("loads");
    assert_eq!(back.save_string(), w.save_string());
}

#[test]
fn not_at_lambing_time() {
    let (mut w, farm) = quiet_flock();
    let t = w.tick;
    let ewe = w
        .sheep
        .alive_at(farm)
        .find(|s| s.kind == ec_sim::sheep::Kind::Ewe)
        .unwrap()
        .id as usize;
    w.sheep.sheep[ewe].due = Some(t + TICKS_PER_DAY);
    let r = w.demolish_refusal(yard(&w, farm)).unwrap_or_default();
    assert!(r.contains("lambing time"), "{r}");
}

#[test]
fn an_overdraft_is_repaid_or_written_off() {
    let (mut w, farm) = quiet_flock();
    let biz = w.business_at(farm).expect("the farm's business");
    let cash = w.business(biz).cash_p;
    assert!(cash < 0, "the flock bought on the overdraft: {cash}");
    let r = w
        .submit(Command::Demolish {
            building: yard(&w, farm),
        })
        .expect("down");
    assert!(r.contains("an overdraft of"), "{r}");
    assert_eq!(w.business(biz).cash_p, 0);
    lives_on(&mut w);
}

#[test]
fn the_owner_keeps_something_to_live_on() {
    let (mut w, farm) = quiet_flock();
    let biz = w.business_at(farm).expect("the farm's business");
    let owner = w.owner_of(biz).expect("an owner");
    let keep = ec_sim::demolition::OWNER_KEEPS_P;
    let cash = w.households[owner.index()].cash_p;
    assert!(w.business(biz).cash_p < 0);
    let r = w
        .submit(Command::Demolish {
            building: yard(&w, farm),
        })
        .expect("down");
    assert!(w.households[owner.index()].cash_p >= cash.min(keep), "{r}");
    assert_eq!(w.business(biz).cash_p, 0);
    lives_on(&mut w);
}

#[test]
fn wild_animals_no_longer_find_a_field_there() {
    use ec_sim::wildlife::Habitat;
    let fw = farm_world();
    let mut w = fw.w.clone();
    let mid = m(-200, -176);
    assert_eq!(w.wild_ground().hab(mid), Habitat::Field);
    w.submit(Command::Demolish {
        building: yard(&w, fw.farm),
    })
    .expect("down");
    assert_ne!(w.wild_ground().hab(mid), Habitat::Field);
}
