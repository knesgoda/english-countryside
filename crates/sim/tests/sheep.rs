//! Pasture and sheep (SYS-12 part 2; T-09 part 4).

use ec_sim::sheep::*;
use ec_sim::t09c::farm_world;
use ec_sim::t09d::{flock_world, sheep_world, EWES, FLOCK_DAY, LEY_DAY};
use ec_sim::world::{Command, World};
use ec_sim_core::time::at;

#[test]
fn t09d_every_check_passes() {
    let rep = ec_sim::t09d::run();
    let failed: Vec<String> = rep
        .checks
        .iter()
        .filter(|c| !c.pass)
        .map(|c| format!("{}: {}", c.name, c.detail))
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
    assert_eq!(rep.checks.len(), 16);
}

/// What a field can be: grass only on bare ground in the sowing months;
/// pasture back to arable only with no sheep on it.
#[test]
fn field_use_refused_with_reasons() {
    let fw = farm_world();
    let farm = fw.farm;
    let mut w = fw.w.clone();
    let e = w
        .submit(Command::SetFieldUse {
            field: 9,
            pasture: true,
        })
        .unwrap_err();
    assert_eq!(e, "there is no field 9");
    let e = w.submit(Command::BuyFlock { farm, ewes: 10 }).unwrap_err();
    assert!(e.contains("has no pasture"), "{e}");
    let e = w
        .submit(Command::SetFieldUse {
            field: 0,
            pasture: false,
        })
        .unwrap_err();
    assert_eq!(e, "Top Field is already arable");
    w.run_until(at(LEY_DAY, 9, 0));
    w.submit(Command::SetFieldUse {
        field: 0,
        pasture: true,
    })
    .unwrap();
    assert!(w.sheep.is_pasture(0));
    // Pasture grows no wheat and wants no sowing.
    assert_eq!(
        w.sowing_bill_p(farm),
        w.farm.fields[1].area_m2 * 60_000 / 10_000
    );
    let e = w.submit(Command::BuyFlock { farm, ewes: 0 }).unwrap_err();
    assert_eq!(e, "buy at least one ewe");
    let e = w.submit(Command::BuyFlock { farm, ewes: 48 }).unwrap_err();
    assert!(e.contains("carry 47 ewes at most"), "{e}");
    w.submit(Command::BuyFlock { farm, ewes: 20 }).unwrap();
    let e = w
        .submit(Command::SetFieldUse {
            field: 0,
            pasture: false,
        })
        .unwrap_err();
    assert_eq!(e, "the flock is on Top Field");
    let e = w.submit(Command::MoveFlock { farm, to: 1 }).unwrap_err();
    assert_eq!(e, "Brook Piece is not one of the farm's pastures");
    let e = w
        .submit(Command::BuyFlock {
            farm: ec_sim_core::ids::PlaceId(0),
            ewes: 5,
        })
        .unwrap_err();
    assert!(e.ends_with("is not a farmyard"), "{e}");
    assert!(w.check_invariants().is_empty());
}

/// Ploughing a pasture up: its grass is ploughed in and it is arable
/// again, ready to sow in the autumn.
#[test]
fn a_pasture_ploughed_up() {
    let mut s = sheep_world();
    s.w.run_until(at(LEY_DAY + 6, 12, 0));
    let cover = s.w.field_cover(s.home).unwrap();
    assert!(cover > 1_000, "grass grew: {cover}");
    let m =
        s.w.submit(Command::SetFieldUse {
            field: s.home as u32,
            pasture: false,
        })
        .unwrap();
    assert!(m.contains("ploughed in"), "{m}");
    assert!(!s.w.sheep.is_pasture(s.home));
    s.w.run_until(at(17, 12, 0));
    assert_ne!(
        s.w.farm.fields[s.home].stage,
        ec_sim::farm::Stage::Stubble,
        "sown with wheat once arable"
    );
    assert!(s.w.check_invariants().is_empty());
}

/// Saves keep every sheep, the grass and a flock on the road.
#[test]
fn saves_keep_the_flock() {
    let f = flock_world();
    let mut a = f.w.clone();
    a.run_until(at(FLOCK_DAY + 18, 12, 0));
    let s = a.save_string();
    let back = World::load_string(&s).unwrap();
    assert_eq!(back.save_string(), s);
    assert_eq!(back.sheep, a.sheep);
    assert!(s.contains("\nsheep "));
    assert!(a.sheep.sheep.len() > EWES as usize + 1, "lambs born");
}

/// Every sheep has its number; every one gone has its reason; none is
/// born before its mother.
#[test]
fn every_sheep_is_its_own() {
    let f = flock_world();
    let mut w = f.w.clone();
    w.run_until(at(FLOCK_DAY + 30, 0, 0));
    for (i, s) in w.sheep.sheep.iter().enumerate() {
        assert_eq!(s.id as usize, i);
        if !s.alive() {
            assert!(!s.why.is_empty() && s.fate_at > 0, "{}", s.label());
        }
        if let Some(d) = s.dam {
            let dam = &w.sheep.sheep[d as usize];
            assert_eq!(dam.kind, Kind::Ewe);
            assert!(dam.born < s.born);
        }
    }
    assert!(w.check_invariants().is_empty());
}
