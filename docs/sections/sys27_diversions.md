# Section 16: going round a collision, and help from the next county (SYS-27 COL-03, T-31 G2 part 3)

Source: PRD v0.18 SYS-27 COL-03 ("Vehicles use real road routes and service capacity; queue, regional
mutual aid or explain unavailable service when blocked. Responders and damaged/stopped vehicles can
temporarily obstruct lanes; reroute other travelers and preserve safe emergency access"), T-31 at G2
("blocked road and unavailable-service recovery"). Builds on Sections 14 and 15.

Status: branch `sys27/diversions`, in review. Evidence: `evidence/sys27_diversions/t31g2c_report.md` (10 of
10) and its saves, `evidence/sys27_diversions_going_round.png`,
`evidence/sys27_diversions_next_county.png`. Tests: `crates/sim/tests/diversions.rs` (3). Run it:
`cargo run --release -p ec_headless -- t31g2c`.

Not in this section (next): buses going round (they keep to their stops), the police turning back a
queue that is already waiting, red-light and zebra faults.

## Design

1. **A scene blocks its road to traffic** while it is open (Section 14's cordon). Nothing new is
   stored for this: the blocked road sections are the open cases' scenes.
2. **Drivers go round when they can.** A driver who has a junction still to come before the scene, and
   another way from there to where they are going, takes the shortest such way:
   - when the scene opens (word gets round at once: everyone on the move, including someone still on
     the county road, knows);
   - at each junction they reach while it stays open (so a way that opens later, say when works on a
     back lane end, is taken);
   - and a drive planned while it is open goes round from the start.
   A driver with no junction left before the scene, or no other way (a dead end, or the only road out),
   waits behind the cordon as in Section 14 and goes on when it clears. People on foot are not affected.
3. **Emergency access is kept.** The ambulance, police, van and truck are never sent round: they drive
   to the scene by the real roads, and drivers pull over for them (Section 14). Buses keep to their
   stops and wait.
4. **Help from the next county.** The county has two ambulances and one police car. When a 999 call has
   waited 10 minutes with every one of them busy, control asks the next county, which sends one of its
   own: 25 minutes on blue lights to the edge of the village (the county's own take 13), then the
   village roads to the scene like any other. It takes its patient to the hospital in the towns (or the
   arrested driver to custody), then goes back to its own county (30 minutes) and is free again there.
   The county's own vehicles are always sent first when one is free, and only they bring people home:
   help from the next county is for 999 calls. The animal rescue van and the recovery truck have no
   such arrangement; their calls wait, with the reason.
5. **The waiting call says when.** "an ambulance must wait: both in the county are busy (...); the next
   county is asked at 04:41 if none is free", then "no ambulance free in the county: the next county
   asked for help" and "Ambulance 3 (next county) sent from the next county".
6. **Records.** Per case: how many drivers went round and how much further they drove between them
   ("1 driver went round (0.1 km further between them)"), and the first time, "traffic going another way
   round by Road 9". A driver is counted when their drive starts: checking whether there is a road out
   (someone thinking of a job in the region) plans a route but is not a drive, and is not counted. The
   village panel lists the next county's vehicles and calls answered.
7. **Saves.** Two optional chunks, `aid` (which vehicles are the next county's, calls answered) and
   `detours` (counts by case), written only once used. A vehicle on its way back to the next county saves
   as stage 9. Nothing changes in a world where neither happened.

## What was built

- `crates/sim/src/detours.rs`: the blocked sections, planning round them (`drive_path_now`), turning off
  at a junction (`scene_detour`, called when a scene opens and when a car reaches a stop line), records,
  panel line, checks.
- `crates/sim/src/aid.rs`: asking the next county (`mutual_aid`, from dispatch), its vehicles, their
  longer legs, going home (`Stage::ToBase`), panel line, checks.
- `sim_geography`: `route_avoiding` and `route_via_avoiding` (shortest path keeping off given sections,
  no banned turns; not counted as path requests).
- A responder's size now comes from its service (the next county's vehicles come after the truck in the
  list); `body_len` and `body_half_width` became `World` methods.
- **Bug found and fixed (from Section 14):** a change to the roads (works starting or ending, a road
  built) while a crew was at a scene called off the crew's own timer, so the scene never cleared. Only a
  vehicle on its way has a motion end to call off now. Test:
  `a_road_change_while_the_crews_are_at_the_scene_does_not_stop_them_finishing`.
- `crates/sim/src/t31g2c.rs` and `ec_headless t31g2c`: the report. The street of parts 1 and 2 gets a back
  lane from -265 m up behind the north row to -90 m, so there is a way round Robin's scene at -240 m; the
  help scenarios use the street without it.

## Results (seed 0xEC0000310001)

| Scenario | What happened |
|---|---|
| A way round | The neighbour sets off home 5 min after Robin is hit; plans round by the back lane (110 m further), never stops, home at 04:57 while the scene stays open until 05:32 |
| No way round (lane closed for works) | Waits 36 min with its front 29 m from the scene; home at 05:33, after it clears. Going round saved 35 min |
| Set off before it happened | On the county road when Robin is hit; told, goes round, home at 04:51 |
| The lane opens on the way | Planned the usual way (lane closed); the lane opens while they are on the street at 257 m; they turn off at its junction and go round |
| The services | Ambulance 16:51 and police 15:51 after the call, exactly as with no lane: they are not sent round |
| Three badly hurt at once | The third ambulance: the next county asked at 10 min, there after 38:39 min (was 87 min); it takes Poppy to hospital and is back at base in the next county three hours later; the county's own ambulances bring all three home |
| Two collisions, one police car | The second call waits, the next county is asked 10 min later, its police car there after 37:45 min; both investigated and cleared |

The same hash a second at a time, one jump, and through saves while a driver goes round and while the
next county's ambulance is on its way. Part 1 (`ec_headless t31g2`) still passes 23 of 23; its
three-hurt scenario now gets the next county's ambulance (38 min instead of 87; its check says so).
Part 2 is unchanged, and so is every report with harm off.

## Provisional numbers (for review at G2)

Ask the next county after 10 minutes with every county vehicle busy; their leg 25 minutes on blue
lights, 30 minutes back afterwards. Drivers take the shortest way round, however much further.

## Limits (next sections)

- Drivers already waiting in the queue stay there: the police do not turn them round.
- Everyone on the move knows at once; there is no "seeing it" or traffic news delay.
- A vehicle already sent from the next county is not called back when a county one comes free first.
- Buses keep to their stops and wait at the cordon.
- The next county has as many vehicles as it is asked for; their own calls are not modelled.
