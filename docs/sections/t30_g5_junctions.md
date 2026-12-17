# Section 69: many junctions edited at peak demand (T-30 at G5)

Source: T-30 (G5, SYS-02, 05, 10, 17, 21, 22, 24): "stress repeated edits and many junctions at
peak demand against agreed Mac budgets; verify pedestrian accessibility and essential service
access." The junction editor itself is Section 53 (`docs/sections/t30_junction_editor.md`); this
section stresses it.

Status: merged (PR #75, 20e42b9). Checks: `ec_headless t30g5` (13 of 13). Evidence: `evidence/t30_g5/`.
Tests: `crates/sim/src/t30g5_tests.rs` (3).

## What changed in the game

- **A turn ban may not cut emergency vehicles off.** Before a ban is made, the roads a vehicle
  could drive from the county road (ambulance, police, the county's fire engine) and from each
  village fire station are worked out, and the way back too. A ban that would take any building
  (home, shop, school, farm, castle...) out of either is refused, naming the place: "emergency
  vehicles from the towns could no longer reach Cottage 57", or "the fire engine from Brackford
  fire station could no longer get back from...". Bus stops, fields, the gateway and stations for
  trains and trams are not driven to and are left out (bus stops keep their own check). The
  existing rule (every home with a car keeps a way to the towns and back) only covered homes with a
  car; a lane of homes without cars could be cut off from the ambulance. The test
  `a_ban_that_cuts_off_emergency_vehicles_is_refused` showed it (sold the cars on South Lane, banned
  the turn into it: accepted) before the rule.
- **The reach is found in one search each way** (`Graph::reach_from`, `Graph::reach_to`), over the
  same states routing uses once there are bans (which road a vehicle is on and which way it is
  going; no banned turn; no turning back on the same road), so it agrees with routing for every
  place (test `reach_agrees_with_routing_for_every_place`, with and without bans).
- **The car-home check now uses the same search.** It used to route every home with a car to the
  county road and back, two routes per home: about 0.2 s for a ban in the 10,000 town (a ban took
  240 ms there, over the 100 ms budget). Now it is two searches whatever the number of homes, and
  a ban there takes 50 to 66 ms from run to run (most of it the copy of the world a plan with a ban
  is tried on).
  Same answers, same refusals.

- **A plan is judged as a whole against the world before it.** A junction plan lifts its old
  bans before trying its new ones; the reach its new bans are checked against is taken before any
  is lifted, so a plan that leaves everyone no worse off is made even where one of its new bans
  closes a way that one of its lifted bans would have opened (found in review; test
  `a_plan_is_judged_against_the_world_before_it`).

## Review

One finding (`/code-review`), shown first by a failing test and then fixed: a plan that lifted a
ban and banned another turn was judged against the world with the first ban already lifted, so it
could be refused for "cutting off" a place that was out of reach before the plan.

## The run (`ec_headless t30g5`, about 6 minutes)

Two fixtures taken through a weekday morning twice from the same start: once with nobody touching
the junctions (the twin), once with a junction edit every 20 seconds from 07:00 to 09:30 going round
every junction with three or more arms (lights with signal crossings; a new signal plan, 15/60 s;
zebras and a Stop sign, lights off; a right turn banned with unmarked crossings; back to automatic),
and the busiest junction's lights switched on or off every 10 seconds from 08:00 to 08:15, then left
on. A house fire near the busiest junction at 08:05 and someone taken ill at home at 08:35 happen in
both runs.

- **Dense:** the T-15 test town at 3,000 people (3,225 people, 1,621 cars, 20 junctions with three
  or more arms; 3,075 vehicles through junctions from 07:00 to 09:30 without edits).
- **Rural:** seed 52's region (Brackford and Alderfield; 823 people, 360 cars, 5 junctions; 613
  vehicles), a Thursday.
- **Edit times at the Core size:** the same town at 10,000 people (56 junctions), the edited morning
  to 09:30 only. It is not taken through the other checks: its one road out jams the morning with no
  edits at all (below).

Each of the 1,622 edits is timed around the command alone; after each the report checks the
junction has exactly the plan sent (or, refused, that nothing changed, the whole world's hash for a
plan with a ban), that no footway or path changed, that every arm still has a crossing, and that
emergency vehicles reach every building they reached at 07:00. Every minute: the simulation's
invariants, the longest anyone has been on the road, the longest wait at one stop line.

| check | town (3,000) | region (seed 52) | town (10,000) |
|---|---|---|---|
| edits made / refused | 525 / 16 | 522 / 18 | 525 / 16 |
| edit time median / P95 / longest | 0.3 / 13.3 / 19.5 ms | 0.1 / 2.1 / 3.0 ms | 2.4 / 66.9 / 83.6 ms |
| a ban (median) | 12.4 ms | 2.0 ms | 66.0 ms |
| vehicles through junctions, with / without edits | 3,075 / 3,075 | 613 / 613 | |
| mean stop-line wait | 185 s / 167 s | 35.6 s / 33.5 s | |
| longest wait at one stop line | 21:43 / 22:12 | 4:04 / 4:06 | |
| mean kerb wait at a junction leg | 5.8 s / 0.7 s | 4.7 s / 1.5 s | |
| longest anyone was waiting at a kerb | 17:13 / 14:43 | 1:00 / 1:00 | |
| fire engine, ambulance (after the call) | 16, 19 min (same) | 16, 18 min (same) | |
| save during an amber | 08:15:10, identical | 08:18:02, identical | |
| replay of the journal | same hash | same hash | |
| peak, simulation and edits only | 1.8 s / 0.5 s | 0.3 s / under 0.1 s | |

The proposed budget (SYS-24's route-edit response, 100 ms at the 95th percentile, Section 44) is
met in this container at every size; G5 judges it on the reference Mac (T-15). Every refusal was a
ban that would have left a home with a car no way back from the towns (the banned right turn was
the only way into a cul-de-sac side street); none was refused for emergency reach alone in these
two fixtures (the car-home check comes first and covers the same homes there).

## What the run found

1. **A ban took 240 ms in the 10,000 town**, over the budget: fixed (above).
2. **The 10,000 town jams its morning without any edits.** Everyone working in the towns sets off
   within a few minutes of each other (08:31 to 08:35 for a 09:00 start) and the town has one road
   out to the county: queues of 70 to 200 cars wait in the side streets for up to 1.4 hours, and 549
   are queued on the spine at 09:00. T-15 already named this ("the jam is partly the test town's
   own"; a layout with more than one road out is G5 work). It is why the dense fixture here is the
   3,000 town.
3. **The 3,000 town's rush is just over the line too.** From 08:54 to 09:00, the last of about 650
   cars on the road wait 21 to 22 minutes at the junction nearest the county road, with or without
   edits. The simulation's own invariant on queue waits ("nobody queued 20 minutes under viable
   demand") is reported in a separate check for that reason: it held in the region throughout; in
   the town the edits must add no more than 5 minutes to the longest wait (they took 29 seconds off
   it). All other invariants held at every minute in both runs and both fixtures.
4. **People on foot wait a long time for a gap in the town's rush, edits or not.** At the minute
   checks, someone had been waiting at a kerb for a gap in the traffic for 14 minutes 43 seconds
   without edits (on Road 4, the side street with the longest queue) and 17 minutes 13 seconds with
   them (Road 10): under the 20-minute line the invariant draws, but not by much. Nobody crosses
   between the queued cars: a creeping queue never leaves a gap. At junction legs the mean wait at
   the kerb went from 0.7 s to 5.8 s with the edits (signal crossings make people wait for the green
   man). In the region the longest kerb wait was a minute in both runs.

## Limits and what to do next

- People on foot cannot cross between stationary queued cars, and drivers in slow traffic do not
  let others out of side roads (Highway Code rule 151 asks them to). Both make the rush worse than
  it would be; to do with the T-15 jam work.

- One weekday morning per fixture, one seed each; the edits follow a fixed round, not a player.
- The town at 10,000 is timed, not judged, until it has more than one road out (T-15 at G5).
- The edit time includes trying a plan with a ban on a copy of the whole world (the larger part at
  10,000); a lighter undo would bring it down further.
- The emergency reach is checked for road vehicles only; a place reached only on foot (a
  footpath-only cottage) is outside it, as before.
