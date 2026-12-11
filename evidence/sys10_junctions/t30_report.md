# T-30 G2: junction controls under fixed demand

- Fixture: t30-junction-controls v1
- Seed: 0xEC0000300001
- Build: ec_headless 0.1.0 (3115389, release, linux x86_64)
- Two junctions built from a blank map with player commands. The same timetable of drivers runs under each control: some set off for the towns between 04:00 and 04:15, others (who drove out at 02:00) come home in the same window. Controls are set at 03:30.
- Each run is made twice from scratch and once through a save a third of the way into the peak; vehicle and junction checks run every second.
- Wall time: 1.93s

56 of 56 checks pass.

| Result | Check | Detail |
|---|---|---|
| PASS | Rural T-junction, Give Way on the lanes (defaults): everyone set off and arrived | 78 of 78 drivers arrived by Day 1 04:35:50 |
| PASS | Rural T-junction, Give Way on the lanes (defaults): no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Rural T-junction, Give Way on the lanes (defaults): no junction passed without its control | 78 junction passes on the routes, 78 let in by the rules |
| PASS | Rural T-junction, Give Way on the lanes (defaults): deterministic, and through a save mid-peak | 17d958770158f650 / 17d958770158f650 / 17d958770158f650 |
| PASS | Rural T-junction, Stop sign on the south lane: everyone set off and arrived | 78 of 78 drivers arrived by Day 1 04:35:50 |
| PASS | Rural T-junction, Stop sign on the south lane: no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Rural T-junction, Stop sign on the south lane: no junction passed without its control | 78 junction passes on the routes, 78 let in by the rules |
| PASS | Rural T-junction, Stop sign on the south lane: deterministic, and through a save mid-peak | ec481b6fd62778ff / ec481b6fd62778ff / ec481b6fd62778ff |
| PASS | Rural T-junction, Traffic lights (green 7 to 30 s): everyone set off and arrived | 78 of 78 drivers arrived by Day 1 04:35:55 |
| PASS | Rural T-junction, Traffic lights (green 7 to 30 s): no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Rural T-junction, Traffic lights (green 7 to 30 s): no junction passed without its control | 78 junction passes on the routes, 78 let in by the rules |
| PASS | Rural T-junction, Traffic lights (green 7 to 30 s): deterministic, and through a save mid-peak | e3af645b889d1b01 / e3af645b889d1b01 / e3af645b889d1b01 |
| PASS | Busy crossroads, Give Way on the lanes (defaults): everyone set off and arrived | 196 of 196 drivers arrived by Day 1 04:36:05 |
| PASS | Busy crossroads, Give Way on the lanes (defaults): no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Busy crossroads, Give Way on the lanes (defaults): no junction passed without its control | 392 junction passes on the routes, 392 let in by the rules |
| PASS | Busy crossroads, Give Way on the lanes (defaults): deterministic, and through a save mid-peak | e96c68d87ff5a065 / e96c68d87ff5a065 / e96c68d87ff5a065 |
| PASS | Busy crossroads, Traffic lights (green 7 to 30 s): everyone set off and arrived | 196 of 196 drivers arrived by Day 1 04:36:07 |
| PASS | Busy crossroads, Traffic lights (green 7 to 30 s): no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Busy crossroads, Traffic lights (green 7 to 30 s): no junction passed without its control | 392 junction passes on the routes, 392 let in by the rules |
| PASS | Busy crossroads, Traffic lights (green 7 to 30 s): deterministic, and through a save mid-peak | 296ec6f73ebaa956 / 296ec6f73ebaa956 / 296ec6f73ebaa956 |
| PASS | Busy crossroads, Lights, plan changed to 10 to 45 s at 04:07:30: everyone set off and arrived | 196 of 196 drivers arrived by Day 1 04:36:21 |
| PASS | Busy crossroads, Lights, plan changed to 10 to 45 s at 04:07:30: no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Busy crossroads, Lights, plan changed to 10 to 45 s at 04:07:30: no junction passed without its control | 392 junction passes on the routes, 392 let in by the rules |
| PASS | Busy crossroads, Lights, plan changed to 10 to 45 s at 04:07:30: deterministic, and through a save mid-peak | 9ed6b0b14c0786c2 / 9ed6b0b14c0786c2 / 9ed6b0b14c0786c2 |
| PASS | Busy crossroads, Defaults, no right turn out of the south lane: everyone set off and arrived | 196 of 196 drivers arrived by Day 1 04:36:05 |
| PASS | Busy crossroads, Defaults, no right turn out of the south lane: no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Busy crossroads, Defaults, no right turn out of the south lane: no junction passed without its control | 352 junction passes on the routes, 352 let in by the rules |
| PASS | Busy crossroads, Defaults, no right turn out of the south lane: deterministic, and through a save mid-peak | 9a1730df220bd02b / 9a1730df220bd02b / 9a1730df220bd02b |
| PASS | Busy crossroads with people on foot, Unmarked crossings (defaults): everyone set off and arrived | 196 of 196 drivers, 24 of 24 on foot arrived by Day 1 04:36:05 |
| PASS | Busy crossroads with people on foot, Unmarked crossings (defaults): no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Busy crossroads with people on foot, Unmarked crossings (defaults): no junction passed without its control | 392 junction passes on the routes, 392 let in by the rules |
| PASS | Busy crossroads with people on foot, Unmarked crossings (defaults): every road crossed on foot was counted at its crossing | 16 roads to cross on the walkers' routes, 16 crossings counted |
| PASS | Busy crossroads with people on foot, Unmarked crossings (defaults): deterministic, and through a save mid-peak | 4c7d5caf05fea195 / 4c7d5caf05fea195 / 4c7d5caf05fea195 |
| PASS | Busy crossroads with people on foot, A zebra on every arm: everyone set off and arrived | 196 of 196 drivers, 24 of 24 on foot arrived by Day 1 04:36:05 |
| PASS | Busy crossroads with people on foot, A zebra on every arm: no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Busy crossroads with people on foot, A zebra on every arm: no junction passed without its control | 392 junction passes on the routes, 392 let in by the rules |
| PASS | Busy crossroads with people on foot, A zebra on every arm: every road crossed on foot was counted at its crossing | 16 roads to cross on the walkers' routes, 16 crossings counted |
| PASS | Busy crossroads with people on foot, A zebra on every arm: deterministic, and through a save mid-peak | 20ad9cf6e3a5124c / 20ad9cf6e3a5124c / 20ad9cf6e3a5124c |
| PASS | Busy crossroads with people on foot, Pedestrian lights on every arm: everyone set off and arrived | 196 of 196 drivers, 24 of 24 on foot arrived by Day 1 04:36:05 |
| PASS | Busy crossroads with people on foot, Pedestrian lights on every arm: no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Busy crossroads with people on foot, Pedestrian lights on every arm: no junction passed without its control | 392 junction passes on the routes, 392 let in by the rules |
| PASS | Busy crossroads with people on foot, Pedestrian lights on every arm: every road crossed on foot was counted at its crossing | 16 roads to cross on the walkers' routes, 16 crossings counted |
| PASS | Busy crossroads with people on foot, Pedestrian lights on every arm: deterministic, and through a save mid-peak | ece27c11a2d0b3be / ece27c11a2d0b3be / ece27c11a2d0b3be |
| PASS | Busy crossroads with people on foot, Traffic lights with a green-man stage: everyone set off and arrived | 196 of 196 drivers, 24 of 24 on foot arrived by Day 1 04:36:13 |
| PASS | Busy crossroads with people on foot, Traffic lights with a green-man stage: no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Busy crossroads with people on foot, Traffic lights with a green-man stage: no junction passed without its control | 392 junction passes on the routes, 392 let in by the rules |
| PASS | Busy crossroads with people on foot, Traffic lights with a green-man stage: every road crossed on foot was counted at its crossing | 16 roads to cross on the walkers' routes, 16 crossings counted |
| PASS | Busy crossroads with people on foot, Traffic lights with a green-man stage: deterministic, and through a save mid-peak | 6a4f7633a4fd22a5 / 6a4f7633a4fd22a5 / 6a4f7633a4fd22a5 |
| PASS | Rural T: the Stop sign costs the lane more time than Give Way | the lane waited 37s with Give Way and 94s with the Stop sign (24 vehicles, at least 3s each) |
| PASS | Rural T: with signs the main road has priority over the lane | mean wait: main road 0.0s, lane 1.5s |
| PASS | Crossroads: the lights take turns and change for traffic | 73 greens with the default plan, 67 with the plan change |
| PASS | Crossroads: a new plan with longer greens changes the lights less often | 67 greens, against 73 |
| PASS | Crossroads: with no right turn out of the south lane, its drivers go by the back lane | by the back lane: 40 of them with the ban, 0 without; mean route 841 m against 471 m |
| PASS | On foot: at zebras people wait less, and drivers give way more, than at unmarked crossings | mean wait 0.0s at zebras against 1.2s unmarked; drivers gave way 13 times against 6 |
| PASS | On foot: pedestrian lights stop the traffic for the green man, and nobody waits more than a cycle | 12 green men; worst wait 22s (a cycle from the end of a green man is 28s, plus a vehicle clearing the crossing) |
| PASS | On foot: traffic lights give people a stage of their own, at a cost to drivers | 14 green-man stages; mean driver delay 25.0s against 17.5s at the lights without them |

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
| Unmarked crossings (defaults) | 196 | 359 | 1.8 | 2.8 / 15 | - |
| A zebra on every arm | 196 | 439 | 2.2 | 3.2 / 25 | - |
| Pedestrian lights on every arm | 196 | 865 | 4.4 | 5.4 / 39 | - |
| Traffic lights with a green-man stage | 196 | 4709 | 24.0 | 25.0 / 77 | 62 |

By approach (through / waited s / longest queue seen):

| Control | Main Street from the east | North Lane | Main Street from the west | South Lane |
|---|---|---|---|---|
| Unmarked crossings (defaults) | 56 / 57 / 2 | 40 / 124 / 1 | 60 / 0 / 0 | 40 / 178 / 1 |
| A zebra on every arm | 56 / 86 / 2 | 40 / 126 / 1 | 60 / 24 / 1 | 40 / 203 / 2 |
| Pedestrian lights on every arm | 56 / 174 / 2 | 40 / 253 / 2 | 60 / 102 / 2 | 40 / 336 / 2 |
| Traffic lights with a green-man stage | 56 / 1462 / 5 | 40 / 1055 / 3 | 60 / 1384 / 4 | 40 / 808 / 3 |

People on foot (roads crossed at the junction; time lost waiting at the kerb against walking with nobody about):

| Control | Arrived | Roads crossed | Wait per walker (s, mean / worst) | Vehicles gave way | Green men |
|---|---|---|---|---|---|
| Unmarked crossings (defaults) | 24 of 24 | 16 | 1.2 / 8 | 6 | - |
| A zebra on every arm | 24 of 24 | 16 | 0.0 / 0 | 13 | - |
| Pedestrian lights on every arm | 24 of 24 | 16 | 2.9 / 22 | 0 | 12 |
| Traffic lights with a green-man stage | 24 of 24 | 16 | 4.8 / 15 | 0 | 14 |

## Not in this run

- Comparison across fidelity tiers: only the detailed tier exists so far; the comparison is made when the coarser tiers are built.
- Crossings away from junctions (mid-block zebras), footways and pavement sides: people cross at the junction's legs only.
