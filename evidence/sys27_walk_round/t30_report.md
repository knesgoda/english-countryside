# T-30 G2: junction controls under fixed demand

- Fixture: t30-junction-controls v1
- Seed: 0xEC0000300001
- Build: ec_headless 0.1.0 (5625553, release, linux x86_64)
- Two junctions built from a blank map with player commands. The same timetable of drivers runs under each control: some set off for the towns between 04:00 and 04:15, others (who drove out at 02:00) come home in the same window. Controls are set at 03:30.
- Each run is made twice from scratch and once through a save a third of the way into the peak; vehicle and junction checks run every second.
- Wall time: 1.90s

64 of 64 checks pass.

| Result | Check | Detail |
|---|---|---|
| PASS | Rural T-junction, Give Way on the lanes (defaults): everyone set off and arrived | 78 of 78 drivers arrived by Day 1 04:35:50 |
| PASS | Rural T-junction, Give Way on the lanes (defaults): no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Rural T-junction, Give Way on the lanes (defaults): no junction passed without its control | 78 junction passes on the routes, 78 let in by the rules |
| PASS | Rural T-junction, Give Way on the lanes (defaults): deterministic, and through a save mid-peak | b0fce56026ba20dc / b0fce56026ba20dc / b0fce56026ba20dc |
| PASS | Rural T-junction, Stop sign on the south lane: everyone set off and arrived | 78 of 78 drivers arrived by Day 1 04:35:50 |
| PASS | Rural T-junction, Stop sign on the south lane: no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Rural T-junction, Stop sign on the south lane: no junction passed without its control | 78 junction passes on the routes, 78 let in by the rules |
| PASS | Rural T-junction, Stop sign on the south lane: deterministic, and through a save mid-peak | ffe943a81fde37bf / ffe943a81fde37bf / ffe943a81fde37bf |
| PASS | Rural T-junction, Traffic lights (green 7 to 30 s): everyone set off and arrived | 78 of 78 drivers arrived by Day 1 04:35:55 |
| PASS | Rural T-junction, Traffic lights (green 7 to 30 s): no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Rural T-junction, Traffic lights (green 7 to 30 s): no junction passed without its control | 78 junction passes on the routes, 78 let in by the rules |
| PASS | Rural T-junction, Traffic lights (green 7 to 30 s): deterministic, and through a save mid-peak | 88db3c0f7b4b5d09 / 88db3c0f7b4b5d09 / 88db3c0f7b4b5d09 |
| PASS | Busy crossroads, Give Way on the lanes (defaults): everyone set off and arrived | 196 of 196 drivers arrived by Day 1 04:36:05 |
| PASS | Busy crossroads, Give Way on the lanes (defaults): no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Busy crossroads, Give Way on the lanes (defaults): no junction passed without its control | 392 junction passes on the routes, 392 let in by the rules |
| PASS | Busy crossroads, Give Way on the lanes (defaults): deterministic, and through a save mid-peak | 5d8edef9c7920227 / 5d8edef9c7920227 / 5d8edef9c7920227 |
| PASS | Busy crossroads, Traffic lights (green 7 to 30 s): everyone set off and arrived | 196 of 196 drivers arrived by Day 1 04:36:07 |
| PASS | Busy crossroads, Traffic lights (green 7 to 30 s): no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Busy crossroads, Traffic lights (green 7 to 30 s): no junction passed without its control | 392 junction passes on the routes, 392 let in by the rules |
| PASS | Busy crossroads, Traffic lights (green 7 to 30 s): deterministic, and through a save mid-peak | 7ee41adef69c8a17 / 7ee41adef69c8a17 / 7ee41adef69c8a17 |
| PASS | Busy crossroads, Lights, plan changed to 10 to 45 s at 04:07:30: everyone set off and arrived | 196 of 196 drivers arrived by Day 1 04:36:21 |
| PASS | Busy crossroads, Lights, plan changed to 10 to 45 s at 04:07:30: no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Busy crossroads, Lights, plan changed to 10 to 45 s at 04:07:30: no junction passed without its control | 392 junction passes on the routes, 392 let in by the rules |
| PASS | Busy crossroads, Lights, plan changed to 10 to 45 s at 04:07:30: deterministic, and through a save mid-peak | e9866be29974b144 / e9866be29974b144 / e9866be29974b144 |
| PASS | Busy crossroads, Defaults, no right turn out of the south lane: everyone set off and arrived | 196 of 196 drivers arrived by Day 1 04:36:05 |
| PASS | Busy crossroads, Defaults, no right turn out of the south lane: no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Busy crossroads, Defaults, no right turn out of the south lane: no junction passed without its control | 352 junction passes on the routes, 352 let in by the rules |
| PASS | Busy crossroads, Defaults, no right turn out of the south lane: deterministic, and through a save mid-peak | a71b55c58ad99899 / a71b55c58ad99899 / a71b55c58ad99899 |
| PASS | Busy crossroads with people on foot, Unmarked crossings (defaults): everyone set off and arrived | 196 of 196 drivers, 24 of 24 on foot arrived by Day 1 04:36:05 |
| PASS | Busy crossroads with people on foot, Unmarked crossings (defaults): no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Busy crossroads with people on foot, Unmarked crossings (defaults): no junction passed without its control | 392 junction passes on the routes, 392 let in by the rules |
| PASS | Busy crossroads with people on foot, Unmarked crossings (defaults): every road crossed on foot was counted at its crossing | 30 roads to cross on the walkers' routes, 30 crossings counted |
| PASS | Busy crossroads with people on foot, Unmarked crossings (defaults): no one on foot, and no dog, touched a vehicle | bodies swept every quarter metre: 375 close vehicle-body pairs checked, 0 contacts, 0 drivers had to brake |
| PASS | Busy crossroads with people on foot, Unmarked crossings (defaults): nobody waited over a minute to cross between junctions (G1 decision 8) | longest wait at a kerb between junctions 26 s, counting waits given up and waits still going (longest before crossing there 26 s); 0 walked round to the junction instead |
| PASS | Busy crossroads with people on foot, Unmarked crossings (defaults): deterministic, and through a save mid-peak | ecd8ce7a0f22e503 / ecd8ce7a0f22e503 / ecd8ce7a0f22e503 |
| PASS | Busy crossroads with people on foot, A zebra on every arm: everyone set off and arrived | 196 of 196 drivers, 24 of 24 on foot arrived by Day 1 04:36:05 |
| PASS | Busy crossroads with people on foot, A zebra on every arm: no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Busy crossroads with people on foot, A zebra on every arm: no junction passed without its control | 392 junction passes on the routes, 392 let in by the rules |
| PASS | Busy crossroads with people on foot, A zebra on every arm: every road crossed on foot was counted at its crossing | 30 roads to cross on the walkers' routes, 30 crossings counted |
| PASS | Busy crossroads with people on foot, A zebra on every arm: no one on foot, and no dog, touched a vehicle | bodies swept every quarter metre: 444 close vehicle-body pairs checked, 0 contacts, 0 drivers had to brake |
| PASS | Busy crossroads with people on foot, A zebra on every arm: nobody waited over a minute to cross between junctions (G1 decision 8) | longest wait at a kerb between junctions 38 s, counting waits given up and waits still going (longest before crossing there 38 s); 0 walked round to the junction instead |
| PASS | Busy crossroads with people on foot, A zebra on every arm: deterministic, and through a save mid-peak | 5819691ada305713 / 5819691ada305713 / 5819691ada305713 |
| PASS | Busy crossroads with people on foot, Pedestrian lights on every arm: everyone set off and arrived | 196 of 196 drivers, 24 of 24 on foot arrived by Day 1 04:36:05 |
| PASS | Busy crossroads with people on foot, Pedestrian lights on every arm: no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Busy crossroads with people on foot, Pedestrian lights on every arm: no junction passed without its control | 392 junction passes on the routes, 392 let in by the rules |
| PASS | Busy crossroads with people on foot, Pedestrian lights on every arm: every road crossed on foot was counted at its crossing | 30 roads to cross on the walkers' routes, 30 crossings counted |
| PASS | Busy crossroads with people on foot, Pedestrian lights on every arm: no one on foot, and no dog, touched a vehicle | bodies swept every quarter metre: 456 close vehicle-body pairs checked, 0 contacts, 0 drivers had to brake |
| PASS | Busy crossroads with people on foot, Pedestrian lights on every arm: nobody waited over a minute to cross between junctions (G1 decision 8) | longest wait at a kerb between junctions 38 s, counting waits given up and waits still going (longest before crossing there 38 s); 0 walked round to the junction instead |
| PASS | Busy crossroads with people on foot, Pedestrian lights on every arm: deterministic, and through a save mid-peak | a4ddd157fd3afbee / a4ddd157fd3afbee / a4ddd157fd3afbee |
| PASS | Busy crossroads with people on foot, Traffic lights with a green-man stage: everyone set off and arrived | 196 of 196 drivers, 24 of 24 on foot arrived by Day 1 04:36:18 |
| PASS | Busy crossroads with people on foot, Traffic lights with a green-man stage: no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Busy crossroads with people on foot, Traffic lights with a green-man stage: no junction passed without its control | 392 junction passes on the routes, 392 let in by the rules |
| PASS | Busy crossroads with people on foot, Traffic lights with a green-man stage: every road crossed on foot was counted at its crossing | 31 roads to cross on the walkers' routes, 31 crossings counted |
| PASS | Busy crossroads with people on foot, Traffic lights with a green-man stage: no one on foot, and no dog, touched a vehicle | bodies swept every quarter metre: 542 close vehicle-body pairs checked, 0 contacts, 0 drivers had to brake |
| PASS | Busy crossroads with people on foot, Traffic lights with a green-man stage: nobody waited over a minute to cross between junctions (G1 decision 8) | longest wait at a kerb between junctions 60 s, counting waits given up and waits still going (longest before crossing there 6 s); 1 walked round to the junction instead |
| PASS | Busy crossroads with people on foot, Traffic lights with a green-man stage: deterministic, and through a save mid-peak | a3f6dacb029ca625 / a3f6dacb029ca625 / a3f6dacb029ca625 |
| PASS | Rural T: the Stop sign costs the lane more time than Give Way | the lane waited 37s with Give Way and 94s with the Stop sign (24 vehicles, at least 3s each) |
| PASS | Rural T: with signs the main road has priority over the lane | mean wait: main road 0.0s, lane 1.5s |
| PASS | Crossroads: the lights take turns and change for traffic | 73 greens with the default plan, 67 with the plan change |
| PASS | Crossroads: a new plan with longer greens changes the lights less often | 67 greens, against 73 |
| PASS | Crossroads: with no right turn out of the south lane, its drivers go by the back lane | by the back lane: 40 of them with the ban, 0 without; mean route 841 m against 471 m |
| PASS | On foot: at zebras drivers give way and people wait less at the junction's kerbs than at unmarked crossings | 2s waiting at the kerbs in all at zebras against 163s unmarked (whole walk: 1.9s a walker against 5.4s); drivers gave way 23 times against 23 |
| PASS | On foot: pedestrian lights stop the traffic for the green man, and nobody waits at them more than a cycle | 13 green men; worst wait at the lights 25s (a cycle from the end of a green man is 28s, plus a vehicle clearing the crossing) |
| PASS | On foot: traffic lights give people a stage of their own, at a cost to drivers | 14 green-man stages; mean driver delay 24.6s against 17.5s at the lights without them |

## Rural T-junction

Demand: Main Street west: 30 set off for the towns, 12 come home; South Lane: 24 set off for the towns, 12 come home.

| Control | Through the junction | Waiting there (s, all vehicles) | Mean wait (s) | Delay per trip (s, mean / worst) | Greens |
|---|---|---|---|---|---|
| Give Way on the lanes (defaults) | 78 | 39 | 0.5 | 1.5 / 10 | - |
| Stop sign on the south lane | 78 | 96 | 1.2 | 2.2 / 10 | - |
| Traffic lights (green 7 to 30 s) | 78 | 564 | 7.2 | 8.2 / 26 | 57 |

By approach (through / waited s / longest queue seen):

| Control | Main Street from the east | Main Street from the west | South Lane |
|---|---|---|---|
| Give Way on the lanes (defaults) | 24 / 2 / 1 | 30 / 0 / 0 | 24 / 37 / 1 |
| Stop sign on the south lane | 24 / 2 / 1 | 30 / 0 / 0 | 24 / 94 / 1 |
| Traffic lights (green 7 to 30 s) | 24 / 137 / 2 | 30 / 206 / 1 | 24 / 221 / 1 |

## Busy crossroads

Demand: Main Street west: 60 set off for the towns, 24 come home; South Lane: 40 set off for the towns, 16 come home; North Lane: 40 set off for the towns, 16 come home.

| Control | Through the junction | Waiting there (s, all vehicles) | Mean wait (s) | Delay per trip (s, mean / worst) | Greens |
|---|---|---|---|---|---|
| Give Way on the lanes (defaults) | 196 | 327 | 1.6 | 2.6 / 14 | - |
| Traffic lights (green 7 to 30 s) | 196 | 3244 | 16.5 | 17.5 / 42 | 73 |
| Lights, plan changed to 10 to 45 s at 04:07:30 | 196 | 3746 | 19.1 | 20.1 / 51 | 67 |
| Defaults, no right turn out of the south lane | 156 | 113 | 0.7 | 2.5 / 24 | - |

By approach (through / waited s / longest queue seen):

| Control | Main Street from the east | North Lane | Main Street from the west | South Lane |
|---|---|---|---|---|
| Give Way on the lanes (defaults) | 56 / 49 / 2 | 40 / 115 / 1 | 60 / 0 / 0 | 40 / 163 / 1 |
| Traffic lights (green 7 to 30 s) | 56 / 959 / 4 | 40 / 647 / 2 | 60 / 1020 / 3 | 40 / 618 / 2 |
| Lights, plan changed to 10 to 45 s at 04:07:30 | 56 / 1090 / 4 | 40 / 748 / 3 | 60 / 1160 / 4 | 40 / 748 / 3 |
| Defaults, no right turn out of the south lane | 56 / 49 / 2 | 40 / 64 / 1 | 60 / 0 / 0 | 0 / 0 / 0 |

## Busy crossroads with people on foot

Demand: Main Street west: 60 set off for the towns, 24 come home; South Lane: 40 set off for the towns, 16 come home; North Lane: 40 set off for the towns, 16 come home; and 24 people on foot, 8 from each arm, walking to another arm through the junction.

| Control | Through the junction | Waiting there (s, all vehicles) | Mean wait (s) | Delay per trip (s, mean / worst) | Greens |
|---|---|---|---|---|---|
| Unmarked crossings (defaults) | 196 | 850 | 4.3 | 5.3 / 49 | - |
| A zebra on every arm | 196 | 915 | 4.6 | 5.6 / 36 | - |
| Pedestrian lights on every arm | 196 | 1050 | 5.3 | 6.3 / 49 | - |
| Traffic lights with a green-man stage | 196 | 4622 | 23.5 | 24.6 / 63 | 61 |

By approach (through / waited s / longest queue seen):

| Control | Main Street from the east | North Lane | Main Street from the west | South Lane |
|---|---|---|---|---|
| Unmarked crossings (defaults) | 56 / 110 / 2 | 40 / 279 / 3 | 60 / 25 / 1 | 40 / 436 / 3 |
| A zebra on every arm | 56 / 175 / 3 | 40 / 248 / 2 | 60 / 135 / 2 | 40 / 357 / 2 |
| Pedestrian lights on every arm | 56 / 149 / 3 | 40 / 311 / 2 | 60 / 139 / 2 | 40 / 451 / 3 |
| Traffic lights with a green-man stage | 56 / 1373 / 5 | 40 / 1053 / 4 | 60 / 1272 / 4 | 40 / 924 / 4 |

People on foot (roads crossed at the junction; time lost on the whole walk against walking with nobody about; waiting at the junction's kerbs alone; crossings of the street away from the junction, from the door's side of the road):

| Control | Arrived | Roads crossed | Lost per walker (s, mean / worst) | At the junction's kerbs (s, total / worst) | Away from the junction (crossings, s total / worst) | Walked round to the junction | Vehicles gave way | Green men | Contacts | Drivers braked |
|---|---|---|---|---|---|---|---|---|---|---|
| Unmarked crossings (defaults) | 24 of 24 | 30 | 5.4 / 26 | 163 / 18 | 2: 32 / 26 | 0 | 23 | - | 0 | 0 |
| A zebra on every arm | 24 of 24 | 30 | 1.9 / 38 | 2 / 1 | 2: 44 / 38 | 0 | 23 | - | 0 | 0 |
| Pedestrian lights on every arm | 24 of 24 | 30 | 7.4 / 38 | 209 / 25 | 2: 44 / 38 | 0 | 15 | 13 | 0 | 0 |
| Traffic lights with a green-man stage | 24 of 24 | 31 | 8.7 / 98 | 177 / 16 | 1: 6 / 6 | 1 | 1 | 14 | 0 | 0 |

## Not in this run

- Comparison across fidelity tiers: only the detailed tier exists so far; the comparison is made when the coarser tiers are built.
- Zebras and signal crossings away from junctions: people cross away from a junction only where their door is on the other side of the street, by a gap in the traffic.
