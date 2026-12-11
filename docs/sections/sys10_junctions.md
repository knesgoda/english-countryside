# Section 8: SYS-10 transport, part 2b: cars and buses at junction controls

Source: PRD v0.18 SYS-10 (vehicles obey junction controls) with T-30 (G2: give way, stop, signals and
turn bans under fixed demand, with throughput, queues and delay measured, deterministic, and every
vehicle accounted for). Builds on Section 2 (junctions with signs, crossings and a conflict graph, stored
but not yet obeyed), Section 6 (cars) and Section 7 (the county bus).

Status: merged to main as PR #8 (3115389). Pedestrian crossings followed in Section 9
(`docs/sections/sys02_crossings.md`).

## Why this slice next

Since Section 2 the player could set Give Way and Stop signs at a junction, but nothing drove through
them. Section 6 and 7 put cars and a bus on the roads. This slice makes those signs mean something, adds
the two controls a village actually gets (traffic lights and "no right turn") and measures what each costs
the people driving.

Pedestrian crossings (zebra, unmarked, signal) are split out into the next section. They need walkers to
pause at the kerb and vehicles to yield to them, which is its own set of rules and tests.

## What was built

1. **Stop lines and queues.** Every car and bus on the village roads stops 6 m short of each junction on its
   route and is let in only when the rules allow. Later arrivals queue behind it, one car length (7 m) or
   bus length (14 m) apart, and go one at a time, 2 s apart. Crossing the junction takes 3 s (left or
   straight on) or 4 s (right). A journey with no waiting takes exactly as long as before.
2. **The rules** (UK, left-hand traffic):
   - nobody enters while a vehicle making a conflicting movement (from the junction's conflict graph) is
     still inside;
   - a Stop sign means a full stop at the line first (3 s), for every vehicle in the queue;
   - Give Way and Stop approaches give way to any priority vehicle making a conflicting movement that is
     at its stop line or will be within 4 s;
   - on the main road a vehicle turning right gives way to oncoming traffic;
   - nobody enters when the road beyond is queued back to the junction.
3. **Traffic lights** (`L` in the junction panel). Split phasing: each arm has green in turn, so nobody on
   green gives way. Vehicle-actuated, like UK signals: green lasts at least 7 s, ends early when that arm
   is empty and someone waits elsewhere, and ends after 30 s when others are waiting. Then amber (3 s) and
   red and amber (2 s) for the next arm with traffic; nobody may enter for those 5 s. With nobody waiting
   elsewhere the lights rest on green. Amber means stop. Turning the lights off hands the junction back to
   its signs. Building a new arm onto a lit junction adds it to the cycle.
4. **Signal plans** (`K`). The shortest and longest green per junction (5 to 120 s). The builder cycles
   7/30, 10/45, 15/60 and 5/20. A change takes effect on the current green.
5. **Turn bans** (`M` picks a turn, `Y` bans or allows it). Cars, the county bus and carts route around a
   banned turn. Drivers already on their way with that turn still ahead take another way from where they
   are ("took another way: a turn ahead was banned"). A ban is refused, with the reason, when it would
   leave a home with a car no way to or from the towns, a bus stop unreachable, a vehicle on the road with
   no way on (there are no U-turns), or an arm with no way out at all. Lifting a ban is always allowed.
6. **Roads built under traffic.** Building a road onto one a vehicle is following splits its route at the
   new junction, and the vehicle obeys that junction. Removing a junction clears its queues and lights.
7. **Invariants**, checked with all the others: no two vehicles with conflicting movements inside a
   junction together; queues match the vehicles waiting in them; nobody waits at red with no change of
   lights coming; nobody queued for 20 minutes; every vehicle on a road that exists.
8. **Builder.** Light heads on posts at each arm with the lit lamp (red, red and amber, green, amber), a
   stop line when lit (signs hidden while the lights are on), queued vehicles drawn at the line, banned
   turns as a red line with a cross, the picked turn as a cyan (allowed) or red (banned) arrow. Junction
   panel: arms, signs and crossings, banned turns, turns from the picked arm, the lights and the plan,
   and per arm how many went through, the mean and longest wait, the longest queue and who is waiting now.
   Person panel: "stopped at JCT-0000 on Road 1 from the east: waiting at the lights (red) (24s)" or
   "queueing behind 2 vehicles".
9. **Saves.** A new optional save chunk (`traffic`): vehicles on the road, queues, lights and per-arm
   counts. Written only when there is something in it, so saves without traffic are unchanged byte for
   byte. Turn bans are kept in the junction records that were already saved.

## Evidence

- `evidence/sys10_junctions/t30_report.md` (`ec_headless t30`): 33 of 33 checks. Two junctions built from a
  blank map with player commands (a rural T and a busy crossroads with a back lane), the same timetable of
  drivers under each control, each run twice and once through a save a third of the way into the peak.
  Everyone arrives, no conflicting admissions or stranded queues, every junction pass on a route was let
  in by the rules, identical hashes. Results:

  | Junction | Control | Mean wait (s) | Greens |
  |---|---|---|---|
  | Rural T, 78 vehicles | Give Way on the lane | 0.5 | - |
  | | Stop sign on the lane | 1.2 | - |
  | | Lights 7 to 30 s | 7.2 | 57 |
  | Crossroads, 196 vehicles | Give Way on the lanes | 1.6 | - |
  | | Lights 7 to 30 s | 16.5 | 73 |
  | | Lights, plan changed to 10 to 45 s mid-peak | 19.1 | 67 |
  | | No right turn out of the south lane | 0.7 | - |

  With the ban, all 40 drivers leaving the south lane go by the back lane (none do without it), a mean
  route of 841 m against 471 m: less waiting at the junction, more driving.
- `evidence/sys10_junctions/t30_crossroads_*.txt` and the matching `.ecsave` files (written by
  `ec_headless t30`): the busiest second at the crossroads, with each waiting driver and why. Open one in
  the builder with `EC_LOAD=evidence/sys10_junctions/t30_crossroads_lights.ecsave cargo run --release -p ec_game`.
- `crates/sim/tests/traffic.rs` (17 tests): the lane gives way and the main road does not wait; a Stop
  sign holds each car 3 s and the queue goes one at a time; a save mid-queue continues identically; a
  junction built ahead of a driver is obeyed; the bus at a Stop sign; the lights give each arm green in
  turn and a save on amber continues; a green queue follows at headway; lights off hands back to the
  signs and a new arm joins the cycle; a plan change while vehicles are inside; a banned turn is driven
  around and kept through save and load; a driver on the way reroutes while one at the line with no other
  way makes the ban refused; a ban that would cut off a home is refused. Two more from the review: a ban
  that sends the car at the head of a queue another way keeps its place and the car behind still gets
  through (it used to wait for ever), and a Stop sign at a junction built after a car's last junction
  holds it up the full 3 s (it used to arrive on its old time).
- `crates/sim/tests/t30.rs`: every T-30 check passes and two runs give the same hashes.
- Screenshots (the T-30 crossroads saves): `evidence/sys10_junction_lights.png` (lights at 04:01:05,
  queues on three arms, the junction panel), `evidence/sys10_waiting_driver.png` (Sam Cotton's panel:
  "stopped at JCT-0000 on Road 1 from the east: waiting at the lights (red and amber) (24s)"),
  `evidence/sys10_turn_ban.png` (no right turn from the south lane, the banned turn drawn and listed).
- T-05 15 of 15, T-07 14 of 14, frozen G0 fixture unchanged (9dbdd319df11ba21). Their reports match the
  committed ones apart from the build line and wall time.
- `evidence/sys08/life_report.md`: every line of the ten-year run is unchanged; only the hash moved
  (41359eb6e6932efa to ca86b7edeaf34a1b) because the town's save now has a `traffic` chunk.
- `evidence/bench_cloud_container/ladder_sys10_junctions.md`: ladder hashes unchanged at every rung.

## Provisional numbers (for G1 review)

| What | Value | Why |
|---|---|---|
| Stop line | 6 m back from the junction | Room for the junction mouth |
| Queue spacing | Car 7 m, bus 14 m | Vehicle length plus a gap |
| Headway | 2 s | The usual saturation flow, about 1,800 vehicles an hour |
| Full stop at a Stop sign | 3 s | Stop, look, go |
| Give Way gap | 4 s | Common gap acceptance figure |
| Crossing time | 3 s left or straight, 4 s right | Short village junctions |
| Lights | Green 7 to 30 s, amber 3 s, red and amber 2 s | UK aspect sequence; 7 s is the usual minimum green |
| Stranded | 20 min in one queue | Never expected under any demand the village can make |

## What the numbers say (for Kevin)

At village traffic, lights cost drivers more than signs: 16.5 s mean wait at the crossroads against
1.6 s with Give Way. That is what happens on real quiet junctions too. Lights pay off when the side roads
cannot find gaps in heavy main-road traffic, which a village does not make yet. The ban shows the other
trade: almost no waiting at the junction, but 40 drivers driving 370 m further each.

## Known limits (honest list)

- Vehicles stop and start at once (no acceleration or braking), queue at fixed spacing and take a fixed
  time to clear a junction. One lane each way; no overtaking, no lanes for turning.
- No U-turns, so a driver at the line with a newly banned turn ahead has no way on; that ban is refused
  until they have passed.
- Carts route around banned turns but do not wait at junction controls (they keep the frozen G0 fixture's
  hash); they will when freight moves to vehicles.
- Lights cost nothing to install or run; costs come with the parish budget for roads.
- Split phasing only (one arm at a time). Phases that let two arms go together, and pedestrian phases,
  come with the crossings section.
- Pedestrian crossings are stored and shown but do not yet act on walkers or vehicles: next section.
- Only the detailed tier exists, so the T-30 comparison across fidelity tiers waits until coarser tiers
  are built.
- No car drives in the benchmark ladder runs (the hashes would change if one passed a junction), so the
  ladder does not exercise the junction rules. T-30 measures them instead; a ladder rung with traffic on
  the roads is a G1 task.
