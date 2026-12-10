# Status: first playable village slice

Updated 2026-12-10. Owner of production code: Claude. Decisions: Kevin.

## Done (headless evidence in evidence/acceptance)

1. Deterministic 100-resident fixture `village100-rear-lane-repair` v1, frozen seed `0xEC00015EED`.
   40 households, 19 jobs, one shop (Avon & Row Stores) with a flat above and one rear service approach.
   Residents, households, shop, jobs, shipments and payloads have typed IDs allocated in a fixed order.
2. Access is modelled per building as separate access points: public entrance, residential entrance,
   service approach. The scheduled repair (REP-0000, Day 1 09:00 to Day 3 17:00) closes only the rear
   service lane edge. Building, units, household and home are untouched.
3. Diagnostics distinguish: route closed, destination inaccessible, waiting for working access,
   delivery committed. Shop inspector says why the shelf is empty.
4. Temporary service access command with validation (length, building footprints, must join a street to
   a service yard, limit of two). Placing it replans the same pending shipment (same ID, same attempt).
5. Payload has exactly one `Support` owner. Commit happens only on a confirmed supported placement at the
   destination, is keyed to the persistent shipment, and is checked against the ledger.
6. Motion: `MotionAuthority::StandIn` applies each step after a fixed duration; `External` waits for a
   journaled `ConfirmMotion`. Both go through `World::complete_motion_step`. No authored clip is mapped,
   so everything runs on the stand-in. Review constants (0.480 / 0.6435 / 0.740 m) are recorded in
   `placeholder_view::seam::review_constants` for authored clip fixtures only and are not used anywhere.
7. Saves mid-route, mid-repair and immediately after delivery reload to identical state hashes and reach
   the same end state. Cancel during a lift rolls back (bench or cart) and retry commits once. Duplicate
   and stale confirmations are rejected. Journal replay and reruns are bit-identical.
8. Headless benchmark harness and a frame benchmark mode with a fixed camera route.

## Not done yet

- The 15-20 minute first-time player test has not been run with a person. It needs a human tester.
- No Mac measurements yet. The numbers in evidence/bench_cloud_container are from a Linux container.
- Placeholder only: boxes and capsules, gizmo roads. No art integration, by design.
- Residents use simple daily plans (work, school, shop, pub, church). No needs model, no household
  dependency care. Kept minimal on purpose: the brief asked for no extra economy for this fixture.
- A cart cannot be cancelled mid-route; the command is refused with a reason.

## Open questions for Kevin

1. PRD v0.18 still names Godot 4 and GDScript in SYS-05 and ADR-01/02. This code follows the founder
   direction of Rust on Bevy. Should the PRD text be updated, or is an ADR enough?
2. Bevy 0.20.1 is the only third-party dependency. The sim is std-only, including the save format.
   OK to keep it that way until a measured reason appears?
3. Mac benchmarks need Rust installed on the Mac (rustup). Approve installing it, or install it yourself?
