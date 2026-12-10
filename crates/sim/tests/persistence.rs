//! Save format: chunk integrity, version 1 migration and atomic writes.

use ec_sim::acceptance::SAVE_MID_ROUTE;
use ec_sim::fixture::build;
use ec_sim::*;
use ec_sim_core::time::at;

const V1_MID_ROUTE: &str = include_str!("fixtures/v1_mid_route.ecsave");

#[test]
fn version1_save_migrates_to_identical_state() {
    let old = World::load_string(V1_MID_ROUTE).expect("v1 loads");
    let (mut fresh, _) = build(ACCEPTANCE_SEED);
    let (d, h, m) = SAVE_MID_ROUTE;
    fresh.run_until(at(d, h, m) + 30);
    assert_eq!(old.save_string(), fresh.save_string());
}

#[test]
fn v2_round_trip_and_manifest() {
    let (mut w, _) = build(ACCEPTANCE_SEED);
    w.run_until(at(1, 10, 0));
    let s = w.save_string();
    assert!(s.starts_with("ECSAVE 2 10\nmeta "));
    assert_eq!(World::load_string(&s).unwrap().save_string(), s);
}

#[test]
fn damaged_chunk_is_named() {
    let (w, _) = build(ACCEPTANCE_SEED);
    let s = w.save_string();
    let i = s
        .find("Avon & Row Stores")
        .unwrap_or_else(|| s.find("Avon%20&%20Row%20Stores").unwrap());
    let mut bad = s.clone();
    bad.replace_range(i..i + 1, "B");
    let err = World::load_string(&bad).unwrap_err().to_string();
    assert!(err.contains("damaged"), "{err}");
}

#[test]
fn atomic_save_keeps_backup() {
    let dir = std::env::temp_dir().join(format!("ec_save_test_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("slot.ecsave");
    let (mut w, _) = build(ACCEPTANCE_SEED);
    w.save_to_path(&path).unwrap();
    let first = w.state_hash();
    w.run_until(at(1, 9, 0));
    w.save_to_path(&path).unwrap();
    assert_eq!(
        World::load_from_path(&path).unwrap().state_hash(),
        w.state_hash()
    );
    assert_eq!(
        World::load_from_path(&path.with_extension("ecsave.bak"))
            .unwrap()
            .state_hash(),
        first
    );
    assert!(!path.with_extension("ecsave.tmp").exists());
    std::fs::remove_dir_all(&dir).ok();
}
