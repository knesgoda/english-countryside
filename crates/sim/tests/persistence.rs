//! Save format: chunk integrity, version 1 migration and atomic writes.

use ec_sim::acceptance::SAVE_MID_ROUTE;
use ec_sim::fixture::build;
use ec_sim::*;
use ec_sim_core::time::at;

const V1_MID_ROUTE: &str = include_str!("fixtures/v1_mid_route.ecsave");
/// A version 2 save written before SYS-08 (old Resident/Household records).
const V2_PRE_FOLK: &str = include_str!("fixtures/v2_pre_folk_mid_route.ecsave");

/// Older saves load, keep every identity, re-save in the current layout and
/// keep running with the books balanced. (Their state cannot equal a fresh run
/// any more: daily life changed in SYS-08.)
#[test]
fn older_saves_migrate_and_keep_running() {
    for (label, text) in [("v1", V1_MID_ROUTE), ("v2 pre-SYS-08", V2_PRE_FOLK)] {
        let mut old = World::load_string(text).unwrap_or_else(|e| panic!("{label}: {e}"));
        let (fresh, _) = build(ACCEPTANCE_SEED);
        assert_eq!(old.residents.len(), fresh.residents.len(), "{label}");
        for (a, b) in old.residents.iter().zip(&fresh.residents) {
            assert_eq!(
                (a.id, &a.name, a.age, a.household),
                (b.id, &b.name, b.age, b.household),
                "{label}"
            );
        }
        let s = old.save_string();
        assert!(
            s.contains("Resident2") && !s.contains("Resident "),
            "{label}: re-saved in the new layout"
        );
        assert_eq!(
            World::load_string(&s).unwrap().save_string(),
            s,
            "{label}: round trip"
        );
        let (d, h, m) = SAVE_MID_ROUTE;
        old.run_until(at(d + 1, h, m));
        let bad: Vec<String> = old
            .check_invariants()
            .into_iter()
            .filter(|v| !v.contains("responsible adult"))
            .collect();
        assert!(bad.is_empty(), "{label}: {bad:?}");
        // From the first new dawn on, children are cared for as well.
        assert!(
            old.care_violations().is_empty(),
            "{label}: {:?}",
            old.care_violations()
        );
    }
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
