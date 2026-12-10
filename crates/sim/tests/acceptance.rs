//! Headless assertions for the first playable delivery-interruption slice.

use ec_sim::fixture::build;
use ec_sim::model::*;
use ec_sim::world::JournalEntry;
use ec_sim::*;
use ec_sim_core::time::at;

#[test]
fn frozen_acceptance_run_passes() {
    let rep = acceptance::run();
    for c in &rep.checks {
        println!(
            "{} {}: {}",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        );
    }
    assert!(rep.all_pass(), "acceptance checks failed");
}

#[test]
fn fixture_ids_are_stable_across_builds() {
    let (a, ra) = build(ACCEPTANCE_SEED);
    let (b, rb) = build(ACCEPTANCE_SEED);
    assert_eq!(ra, rb);
    assert_eq!(a.state_hash(), b.state_hash());
    assert_eq!(a.residents[0].name, b.residents[0].name);
}

#[test]
fn save_encoding_round_trips_exactly() {
    let (mut w, _) = build(ACCEPTANCE_SEED);
    w.run_until(at(1, 10, 0));
    let s = w.save_string();
    let w2 = World::load_string(&s).unwrap();
    assert_eq!(w2.save_string(), s);
}

#[test]
fn fixed_clock_fast_forward_equals_single_stepping() {
    let (mut a, _) = build(ACCEPTANCE_SEED);
    let (mut b, _) = build(ACCEPTANCE_SEED);
    a.run_until(at(1, 11, 0));
    while b.tick < at(1, 11, 0) {
        b.step();
    }
    assert_eq!(a.state_hash(), b.state_hash());
}

/// Advance in External mode, confirming every awaited motion step `copies` times.
fn drive_external(
    w: &mut World,
    sid: ec_sim_core::ids::ShipmentId,
    until_phase: Phase,
    copies: usize,
    end: u64,
) {
    while w.tick < end {
        let sh = w.shipment(sid).clone();
        if sh.phase == until_phase {
            return;
        }
        if sh.phase.is_motion_step() {
            for _ in 0..copies {
                let _ = w.submit(Command::ConfirmMotion {
                    shipment: sid,
                    phase: sh.phase,
                    attempt: sh.attempt,
                });
            }
        }
        w.step();
    }
}

#[test]
fn duplicate_external_events_commit_inventory_once() {
    let (mut w, r) = build(ACCEPTANCE_SEED);
    w.motion = MotionAuthority::External;
    let sid = r.shipments[0];
    w.run_until(at(1, 8, 0) + 1);
    let shelf0 = w.shop(r.shop).shelf_units;
    let sales0 = w.shop(r.shop).sales_units as i64;
    drive_external(&mut w, sid, Phase::Done, 3, at(1, 9, 0));
    assert_eq!(w.shipment(sid).phase, Phase::Done);
    let commits = w
        .ledger
        .iter()
        .filter(|e| e.reference == Some(sid) && e.reason == "delivery")
        .count();
    assert_eq!(commits, 1);
    let sold = w.shop(r.shop).sales_units as i64 - sales0;
    assert_eq!(w.shop(r.shop).shelf_units, shelf0 + 12 - sold);
    assert!(
        w.rejected_motion > 0,
        "duplicates must be seen and rejected"
    );
    // A late duplicate after completion is also rejected and changes nothing.
    let h = w.shop(r.shop).shelf_units;
    let res = w.submit(Command::ConfirmMotion {
        shipment: sid,
        phase: Phase::SupportedAtDestination,
        attempt: 1,
    });
    assert!(res.is_err());
    assert_eq!(w.shop(r.shop).shelf_units, h);
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn reach_pause_or_clip_completion_never_commits() {
    let (mut w, r) = build(ACCEPTANCE_SEED);
    w.motion = MotionAuthority::External;
    let sid = r.shipments[0];
    w.run_until(at(1, 8, 0) + 1);
    drive_external(&mut w, sid, Phase::SupportedAtDestination, 1, at(1, 9, 0));
    // Crate has risen into the carter's hands at the destination; nothing committed yet.
    assert!(w.shipment(sid).committed_at.is_none());
    assert!(matches!(
        w.payload(w.shipment(sid).payload).support,
        Support::Hands(_)
    ));
    // Out-of-order confirmations (e.g. a clip ending early) are refused.
    assert!(w
        .submit(Command::ConfirmMotion {
            shipment: sid,
            phase: Phase::HandsRelease,
            attempt: 1
        })
        .is_err());
    // Stand-in confirmations are refused while external authority is mapped? No: the
    // stand-in only schedules in StandIn mode, so nothing else can commit here.
    for _ in 0..600 {
        w.step();
    }
    assert!(
        w.shipment(sid).committed_at.is_none(),
        "time passing alone must not commit"
    );
    assert!(w
        .submit(Command::ConfirmMotion {
            shipment: sid,
            phase: Phase::SupportedAtDestination,
            attempt: 1
        })
        .is_ok());
    assert!(w.shipment(sid).committed_at.is_some());
}

#[test]
fn cancel_mid_lift_at_depot_rolls_back_then_retry_commits_once() {
    let (mut w, r) = build(ACCEPTANCE_SEED);
    let sid = r.shipments[0];
    // Approach 20 + grip 3 + source leaves 3 => crate in hands during ReceivesOntoCart.
    w.run_until(at(1, 8, 0) + 27);
    assert_eq!(w.shipment(sid).phase, Phase::ReceivesOntoCart);
    assert!(matches!(
        w.payload(w.shipment(sid).payload).support,
        Support::Hands(_)
    ));
    let res = w.submit(Command::CancelDeliveryAttempt { shipment: sid });
    assert!(res.is_ok(), "{res:?}");
    assert_eq!(
        w.payload(w.shipment(sid).payload).support,
        Support::DepotBench(r.depot_place)
    );
    assert_eq!(w.shipment(sid).attempt, 2);
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
    // The stale stand-in event from attempt 1 fires and is ignored.
    w.run_until(at(1, 8, 5));
    assert_eq!(w.shipment(sid).phase, Phase::Scheduled);
    assert!(w.shipment(sid).on_hold);
    let res = w.submit(Command::RetryDelivery { shipment: sid });
    assert!(res.is_ok(), "{res:?}");
    w.run_until(at(1, 8, 30));
    let commits = w
        .ledger
        .iter()
        .filter(|e| e.reference == Some(sid) && e.reason == "delivery")
        .count();
    assert_eq!(commits, 1);
    assert_eq!(w.shipment(sid).phase, Phase::Done);
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn cancel_mid_lift_at_destination_returns_crate_to_cart() {
    let (mut w, r) = build(ACCEPTANCE_SEED);
    let sid = r.shipments[0];
    while w.shipment(sid).phase != Phase::SupportedAtDestination {
        w.step();
    }
    let res = w.submit(Command::CancelDeliveryAttempt { shipment: sid });
    assert!(res.is_ok(), "{res:?}");
    assert_eq!(
        w.payload(w.shipment(sid).payload).support,
        Support::Cart(r.cart)
    );
    assert_eq!(w.shipment(sid).phase, Phase::HoldingAtDestination);
    assert!(w.shipment(sid).committed_at.is_none());
    w.run_until(w.tick + 60);
    assert!(
        w.shipment(sid).committed_at.is_none(),
        "stale attempt must not commit"
    );
    assert!(w.submit(Command::RetryDelivery { shipment: sid }).is_ok());
    w.run_until(w.tick + 600);
    let commits = w
        .ledger
        .iter()
        .filter(|e| e.reference == Some(sid) && e.reason == "delivery")
        .count();
    assert_eq!(commits, 1);
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn cancel_during_travel_is_refused_with_reason() {
    let (mut w, r) = build(ACCEPTANCE_SEED);
    let sid = r.shipments[0];
    w.run_until(at(1, 8, 2));
    assert_eq!(w.shipment(sid).phase, Phase::Travel);
    let res = w.submit(Command::CancelDeliveryAttempt { shipment: sid });
    assert!(res.is_err());
    let j: &JournalEntry = w.journal.last().unwrap();
    assert!(!j.accepted);
}

#[test]
fn repair_end_alone_also_recovers_without_player() {
    let (mut w, r) = build(ACCEPTANCE_SEED);
    w.run_until(at(3, 18, 0));
    let s = w.shipment(r.shipments[1]);
    assert!(s.committed_at.unwrap() >= at(3, 17, 0));
    assert!(w.check_invariants().is_empty());
}
