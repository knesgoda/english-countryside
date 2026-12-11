# T-30 G2: junction controls under fixed demand

- Fixture: t30-junction-controls v1
- Seed: 0xEC0000300001
- Build: ec_headless 0.1.0 (4b3cf4f, release, linux x86_64)
- Two junctions built from a blank map with player commands. The same timetable of drivers runs under each control: some set off for the towns between 04:00 and 04:15, others (who drove out at 02:00) come home in the same window. Controls are set at 03:30.
- Each run is made twice from scratch and once through a save a third of the way into the peak; vehicle and junction checks run every second.
- Wall time: 1.03s

33 of 33 checks pass.

| Result | Check | Detail |
|---|---|---|
| PASS | Rural T-junction, Give Way on the lanes (defaults): everyone set off and arrived | 78 of 78 arrived by Day 1 04:35:50 |
| PASS | Rural T-junction, Give Way on the lanes (defaults): no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Rural T-junction, Give Way on the lanes (defaults): no junction passed without its control | 78 junction passes on the routes, 78 let in by the rules |
| PASS | Rural T-junction, Give Way on the lanes (defaults): deterministic, and through a save mid-peak | ca521508adc8fd8b / ca521508adc8fd8b / ca521508adc8fd8b |
| PASS | Rural T-junction, Stop sign on the south lane: everyone set off and arrived | 78 of 78 arrived by Day 1 04:35:50 |
| PASS | Rural T-junction, Stop sign on the south lane: no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Rural T-junction, Stop sign on the south lane: no junction passed without its control | 78 junction passes on the routes, 78 let in by the rules |
| PASS | Rural T-junction, Stop sign on the south lane: deterministic, and through a save mid-peak | 711c7c2aac4d3b6a / 711c7c2aac4d3b6a / 711c7c2aac4d3b6a |
| PASS | Rural T-junction, Traffic lights (green 7 to 30 s): everyone set off and arrived | 78 of 78 arrived by Day 1 04:35:55 |
| PASS | Rural T-junction, Traffic lights (green 7 to 30 s): no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Rural T-junction, Traffic lights (green 7 to 30 s): no junction passed without its control | 78 junction passes on the routes, 78 let in by the rules |
| PASS | Rural T-junction, Traffic lights (green 7 to 30 s): deterministic, and through a save mid-peak | 9f6b603253ac992c / 9f6b603253ac992c / 9f6b603253ac992c |
| PASS | Busy crossroads, Give Way on the lanes (defaults): everyone set off and arrived | 196 of 196 arrived by Day 1 04:36:05 |
| PASS | Busy crossroads, Give Way on the lanes (defaults): no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Busy crossroads, Give Way on the lanes (defaults): no junction passed without its control | 392 junction passes on the routes, 392 let in by the rules |
| PASS | Busy crossroads, Give Way on the lanes (defaults): deterministic, and through a save mid-peak | 93b2b1bca18c7d28 / 93b2b1bca18c7d28 / 93b2b1bca18c7d28 |
| PASS | Busy crossroads, Traffic lights (green 7 to 30 s): everyone set off and arrived | 196 of 196 arrived by Day 1 04:36:07 |
| PASS | Busy crossroads, Traffic lights (green 7 to 30 s): no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Busy crossroads, Traffic lights (green 7 to 30 s): no junction passed without its control | 392 junction passes on the routes, 392 let in by the rules |
| PASS | Busy crossroads, Traffic lights (green 7 to 30 s): deterministic, and through a save mid-peak | 96a7543fdb1a714f / 96a7543fdb1a714f / 96a7543fdb1a714f |
| PASS | Busy crossroads, Lights, plan changed to 10 to 45 s at 04:07:30: everyone set off and arrived | 196 of 196 arrived by Day 1 04:36:21 |
| PASS | Busy crossroads, Lights, plan changed to 10 to 45 s at 04:07:30: no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Busy crossroads, Lights, plan changed to 10 to 45 s at 04:07:30: no junction passed without its control | 392 junction passes on the routes, 392 let in by the rules |
| PASS | Busy crossroads, Lights, plan changed to 10 to 45 s at 04:07:30: deterministic, and through a save mid-peak | cc93044320382a1d / cc93044320382a1d / cc93044320382a1d |
| PASS | Busy crossroads, Defaults, no right turn out of the south lane: everyone set off and arrived | 196 of 196 arrived by Day 1 04:36:05 |
| PASS | Busy crossroads, Defaults, no right turn out of the south lane: no conflicting admissions, stranded queues or lost agents | vehicle and junction checks every second, invariants at the end: none |
| PASS | Busy crossroads, Defaults, no right turn out of the south lane: no junction passed without its control | 352 junction passes on the routes, 352 let in by the rules |
| PASS | Busy crossroads, Defaults, no right turn out of the south lane: deterministic, and through a save mid-peak | e23c752ef525fa82 / e23c752ef525fa82 / e23c752ef525fa82 |
| PASS | Rural T: the Stop sign costs the lane more time than Give Way | the lane waited 37s with Give Way and 94s with the Stop sign (24 vehicles, at least 3s each) |
| PASS | Rural T: with signs the main road has priority over the lane | mean wait: main road 0.0s, lane 1.5s |
| PASS | Crossroads: the lights take turns and change for traffic | 73 greens with the default plan, 67 with the plan change |
| PASS | Crossroads: a new plan with longer greens changes the lights less often | 67 greens, against 73 |
| PASS | Crossroads: with no right turn out of the south lane, its drivers go by the back lane | by the back lane: 40 of them with the ban, 0 without; mean route 841 m against 471 m |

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

## Not in this run

- Pedestrian crossings (zebra, unmarked, signal) acting on walkers and vehicles: the next section.
- Comparison across fidelity tiers: only the detailed tier exists so far; the comparison is made when the coarser tiers are built.
