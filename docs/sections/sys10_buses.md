# Section 7: SYS-10 transport, part 2a: the county bus

Source: PRD v0.18 SYS-10 ("residents travel multimodally by walking, cars, buses and rail"; "passengers
wait, board within capacity, disembark, transfer, seek alternatives"; "no impossible occupied-route
dispatch"), with T-06 (G2: overload or cancel a service, passengers queue and replan, no duplication or
impossible boarding) in view. T-06 itself names a two-settlement commuter train; this slice proves the same
rules on a bus first, because the village has roads and no railway yet. Builds on Section 6 (cars and work
in the towns).

Status: branch `sys10/buses`, in review.

## Why this slice next

The ten-year village from Section 6 had 38 posts in the towns and only 17 people who could afford a car to
reach them. A bus the player can bring to the village by building a stop is the plain English answer, and
it exercises the passenger rules the PRD asks for (waiting, capacity, full buses, cancelled calls,
replanning) before rail.

## What was built

1. **The bus stop.** A new building, "Bus stop" (`ec.bus_stop`, 3 m by 1.5 m, one "Bus shelter" unit with
   a public kerb). It appears in the build menu. Building the first stop brings the county bus to the
   village. Stops the bus cannot reach by road are left out of the run and say why.
2. **The timetable.** The bus company in the towns runs an hourly bus, Monday to Saturday, leaving the towns
   at 06:00 to 19:00. Each run goes 20 minutes to the county boundary, then calls at every stop it can reach,
   nearest first, waiting for its timetabled time at each, then goes back to the boundary and 20 minutes to
   the towns. The route is worked out from the road network and redone whenever a road is built, removed,
   closed or reopened. Buses (`BUS` ids) are real records: in the depot or on one run, with the kilometres
   they have driven.
3. **Passengers.** A villager whose day takes them to or from the towns and who has no car of their own
   walks to the nearest stop the bus serves, arriving two minutes early, and waits in the queue in the
   order they arrived. They board if there is a seat (a carer and the children with them need a seat each),
   pay the fare from the household purse through the ledger ("bus fare"; children ride free), ride
   (`ResState::Riding`), and get off at their stop or in the towns. Coming home they wait in the towns and
   catch the first bus that leaves at least five minutes after they finish.
4. **Full buses and duplicates.** When the bus is full, the people left behind stay in the queue for the
   next one, and the company puts on a second bus for that departure (up to six a day), which leaves the
   towns straight away. People are only counted as "left behind" when no second bus for the same departure
   is still to call.
5. **Cancelled calls and giving up.** A stop the bus cannot reach (the road is closed or gone) is skipped;
   the people waiting there are told why and riders bound for it get off at the next call, or ride back to
   the towns. Anyone who has waited 75 minutes gives up, walks home, misses work that day (shown in the
   person panel with the reason) and the family replans from where everyone is.
6. **Finding work by bus.** Someone looking for work who has no car and not the savings for one can take a
   post in the towns if a stop near home is served and the household has at least ten fares in hand. Car
   owners still drive.
7. **Planning.** The household planner and the care scheduler use the same bus timetable as the sim, so a
   parent who takes the bus is still planned to collect the children from school on time, or the care is
   handed to someone else when the bus cannot get them back.
8. **Road edits.** Removing a road is refused while the bus is on it, while a bus out on its run would have
   no road back to the towns, while riders would not get to their stop (including riders on a bus still on
   its way from the towns), or while someone at work in the towns by bus would have no bus home. Commuters whose stop is no longer served give up their posts with a
   reason.
9. **Builder.** The bus is drawn as a green box facing along the road, moving or standing at the stop;
   riders are not drawn as people while on board; people waiting are drawn spread along the kerb. Stop panel: the next buses at this stop,
   who is waiting and since when, the fare and the seats. Person panel: "on the county bus (BUS-0000) to ... (due 07:58)", "taking
   the bus to work in the towns", "taking the bus home to ...". Village panel: buses (and how many are in the
   village), people on board and waiting, how many go to work by bus, anyone left behind or calls missed.
   House panel: "Bus fares last week".
10. **Saves.** The bus service is a new optional save chunk (`bus`), written only when the bus has come to
    the village, so older saves load and saves with no stop are unchanged byte for byte.
11. **Invariants** (checked with all the others): every bus out is on exactly one run and every run has its
    bus; riders never exceed the seats; every rider listed on a run is riding that bus to the same place and
    everyone riding is listed; nobody is on board twice or waits twice; no bus is on a removed road; no run
    is driving without a leg; everyone waiting is at their stop; everyone with a post in the towns has a car
    or a served stop near home.

## Evidence

- `crates/sim/tests/bus.rs` (11 tests): with no car she takes the bus to work and home again (fare, wages,
  ledger, timings); with no stop and no car she keeps looking; a full bus leaves people waiting and the
  company adds a bus; with the road closed the bus cannot come and she goes home (missed work, replanned);
  a stop the bus cannot reach is skipped and the people there are told; a save on the bus continues
  identically; a road with the bus on it cannot be removed until it has passed; people on the bus home keep their stop
  while the bus is still beyond the map (a review finding); people at work in the towns
  keep their bus home; a parent who takes the bus still collects the children; a month of bus commuting
  keeps every check.
- `evidence/sys08/life_report.md`: the ten-year run now builds one bus stop beside the spine street. All 38
  posts in the towns are taken in year 1 (Section 6: none in year 1, 17 by year 10). 37 or 38 people go to
  work by bus each year, about 336 runs and 1,500 boardings a year, nobody left behind, no call missed,
  nobody gave up. Cars fall from 18 to 1, because the posts are all taken by bus riders before
  anyone has saved enough for a car. Every invariant passes
  every year; no child was ever without an adult; two runs and a mid-run save give identical hashes.
- T-05 15 of 15, T-07 14 of 14, frozen G0 fixture unchanged (9dbdd319df11ba21). Rerun on this branch, their
  reports match the committed ones apart from the build line and wall time, so they are left as they are.
- `evidence/bench_cloud_container/ladder_sys10_buses.md`: ladder towns have no bus stop; the hashes match
  Section 6 at every rung. Callgrind counts 1.2% more instructions on the 1k and 10k rungs; wall times are
  within the container's noise of main run in the same hour.
- Screenshots from the ten-year town (Monday, day 281): `evidence/sys10_bus_stop_panel.png` (06:19:45, ten
  people waiting for the 06:20 and the stop panel with their names and the next buses),
  `evidence/sys10_bus_rider.png` (06:20:30, the bus at the stop with all ten on board; Joan's panel: "on the
  county bus (BUS-0000) to the towns (due 06:41)" and her day by bus), `evidence/sys10_bus_village_panel.png`
  (the village panel's bus and posts lines).

## Provisional numbers (for G1 review)

| What | Value | Why |
|---|---|---|
| Fare | £3 a journey, children free | The capped single fare on English buses in 2026 |
| Seats | 30 | A small single-deck country bus |
| Timetable | Hourly, 06:00 to 19:00 from the towns, Monday to Saturday | A typical rural service; no Sunday bus |
| Speed in the village | 11 m/s (about 25 mph) | Slower than a car on narrow lanes |
| The towns | 20 minutes beyond the boundary | Same as the car |
| Waiting | Arrive 2 min early; give up after 75 min | Long enough to cover one missed bus |
| Taking work by bus | Ten fares in hand | A week of fares, so nobody starts work unable to pay |
| Second buses | Up to 6 a day | The company is not unlimited |

## Known limits (honest list)

- Bus drivers are company staff from the towns, not villagers. A village bus company with local drivers
  is a later step.
- One route, worked out by the sim from the stops the player builds. Player-drawn routes, several lines,
  and transfers come with the transport UI.
- No Sunday service, so Sunday shifts in the towns cannot be reached by bus (no current post works Sundays).
- Only commuting uses the bus. Shopping and visits beyond the map, and visitors arriving by bus, are later.
- The bus does not see other vehicles or junction controls yet (part 2b, T-30 G2), and it is drawn on top
  of cars on the same road.
- The 38 posts in the towns are now all taken in year 1 by older job seekers, so school leavers later still
  find no work and move away (20 in ten years, against 17 with cars only). The cap is now the number of
  posts, not the cost of getting there.
- The ladder towns have no bus stop, so the ladder does not measure the bus. In the ten-year run the bus is
  about 3% of the sim's work (callgrind on one year).

Next: part 2b, cars and buses obeying junction controls (stop, give way, signals, crossings, queues; T-30
G2). Then rail with stations and timetables for T-06, freight and visitors through the gateways, and
vehicle contact checks (T-31).
