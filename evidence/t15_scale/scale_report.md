# T-15 G2: scaling curves across the Core reference sizes

Fixture t15-scale-curves v1, seed 0xEC440001. Build: ec_headless 0.1.0 (7614bbb, release, linux x86_64). Host: linux x86_64, 4 cores.
**Cloud container numbers, not the reference Mac's.** Each rung ran in its own process, one after another.

8 of 8 checks pass.

- PASS Every Core reference size is measured: rungs [100, 300, 1000, 3000, 10000]
- PASS Each region is laid out by ordinary commands and lived in, in both places: 100: 0 refused, 60 in the town, 24 in the village, 0 of 38 homes empty, 2 stations; 300: 0 refused, 204 in the town, 56 in the village, 0 of 112 homes empty, 2 stations; 1000: 0 refused, 823 in the town, 239 in the village, 1 of 470 homes empty, 2 stations; 3000: 0 refused, 2521 in the town, 704 in the village, 2 of 1404 homes empty, 2 stations; 10000: 0 refused, 8287 in the town, 2317 in the village, 2 of 4678 homes empty, 2 stations
- PASS Each region is near its size: 100: 84 residents; 300: 260 residents; 1000: 1062 residents; 3000: 3225 residents; 10000: 10604 residents
- PASS The world is sound before and after the timed day: 100: 0 then 0 problems; 300: 0 then 0 problems; 1000: 0 then 0 problems; 3000: 0 then 0 problems; 10000: 0 then 0 problems
- PASS Watching eight people changes nothing else: 100: 8 watched, same: true; 300: 8 watched, same: true; 1000: 8 watched, same: true; 3000: 8 watched, same: true; 10000: 8 watched, same: true
- PASS Profiling changes nothing: 100: true; 300: true; 1000: true; 3000: true; 10000: true
- PASS A save at noon loads and runs on to the same midnight: 100: 163 KB, save 1 ms, load 1 ms, same: true; 300: 476 KB, save 3 ms, load 2 ms, same: true; 1000: 1941 KB, save 12 ms, load 9 ms, same: true; 3000: 6178 KB, save 39 ms, load 28 ms, same: true; 10000: 20445 KB, save 145 ms, load 89 ms, same: true
- PASS Every road edit is taken: 100: 20 of 20; 300: 20 of 20; 1000: 20 of 20; 3000: 20 of 20; 10000: 20 of 20

## The regions

| target | town mix | residents (town + village) | households | homes (empty) | buildings | road pieces | junctions | cars | build + fill s (days) | day timed |
|---|---|---|---|---|---|---|---|---|---|---|
| 100 | Village | 84 (60 + 24) | 38 | 38 (0) | 28 | 128 | 6 | 43 | 0.0 (1) | Thursday Day 4 00:00:00 |
| 300 | Village | 260 (204 + 56) | 112 | 112 (0) | 76 | 291 | 6 | 130 | 0.0 (1) | Thursday Day 4 00:00:00 |
| 1000 | Dense | 1062 (823 + 239) | 469 | 470 (1) | 138 | 572 | 10 | 539 | 0.1 (1) | Thursday Day 4 00:00:00 |
| 3000 | Dense | 3225 (2521 + 704) | 1402 | 1404 (2) | 403 | 1641 | 20 | 1621 | 3.2 (2) | Friday Day 5 00:00:00 |
| 10000 | Dense | 10604 (8287 + 2317) | 4676 | 4678 (2) | 1333 | 5346 | 56 | 5438 | 103.8 (2) | Friday Day 5 00:00:00 |

## The curves

One ordinary weekday, midnight to midnight, eight people watched, run flat out. It runs first, on a fresh copy of the world; the same day unwatched runs second and is a little quicker each time (a warm machine: watching adds no work to the simulation, it only keeps a note of who is watched), so the day's time here leans slow.

| target | residents | day s | sim min per s | busy seconds | busy second p50 / p95 / p99 us | worst second ms (at) | peak vehicles | peak walking | collisions (hurt) | save KB | save / load ms | edit p95 ms | memory MB (one world / peak) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 100 | 84 | 0.00 | 623203 | 1378 | 0.3 / 6.3 / 13.4 | 0.1 (Day 4 19:21:12) | 17 | 3 | 0 (0) | 163 | 1 / 1 | 0.2 | 9 / 12 |
| 300 | 260 | 0.02 | 94843 | 4376 | 0.5 / 13.5 / 43.7 | 0.4 (Day 4 18:00:00) | 65 | 38 | 0 (0) | 476 | 3 / 2 | 0.3 | 9 / 16 |
| 1000 | 1062 | 0.13 | 11094 | 18093 | 0.4 / 29.1 / 106.0 | 1.7 (Day 4 17:00:00) | 225 | 115 | 0 (0) | 1941 | 12 / 9 | 1.0 | 11 / 35 |
| 3000 | 3225 | 2.01 | 715 | 36147 | 5.1 / 286.1 / 619.6 | 21.4 (Day 5 17:40:07) | 657 | 398 | 0 (0) | 6178 | 39 / 28 | 5.4 | 26 / 100 |
| 10000 | 10604 | 104.79 | 14 | 59282 | 641.5 / 6639.6 / 11307.8 | 803.4 (Day 5 17:00:00) | 3091 | 1282 | 1 (1) | 20445 | 145 / 89 | 57.2 | 83 / 347 |

## At the game's speeds

The game runs the simulation in its frames. Modelled from the timed day at 30 frames a second, with 16.7 ms of each frame kept for drawing and the interface and the rest (16.7 ms) for the simulation; a frame that runs long stretches, and the next owes more (at most a quarter second's worth), as the game's own loop does. Nothing is ever skipped: a slow stretch runs the game slower than chosen.

| target | speed | busy frames | busy frame p95 ms | worst frame ms | frames over 16.7 ms | frames under 30 fps | longest slow stretch s | speed kept |
|---|---|---|---|---|---|---|---|---|
| 100 | 1x | 86400 of 2592001 | 0.00 | 0.1 | 0 | 0 | 0.0 | 100.0% |
| 100 | 30x | 86400 of 86400 | 0.00 | 0.1 | 0 | 0 | 0.0 | 100.0% |
| 100 | 60x | 43200 of 43200 | 0.00 | 0.1 | 0 | 0 | 0.0 | 100.0% |
| 100 | 300x | 8640 of 8640 | 0.00 | 0.1 | 0 | 0 | 0.0 | 100.0% |
| 300 | 1x | 86400 of 2592001 | 0.00 | 0.4 | 0 | 0 | 0.0 | 100.0% |
| 300 | 30x | 86400 of 86400 | 0.00 | 0.4 | 0 | 0 | 0.0 | 100.0% |
| 300 | 60x | 43200 of 43200 | 0.00 | 0.4 | 0 | 0 | 0.0 | 100.0% |
| 300 | 300x | 8640 of 8640 | 0.01 | 0.7 | 0 | 0 | 0.0 | 100.0% |
| 1000 | 1x | 86400 of 2592001 | 0.00 | 1.7 | 0 | 0 | 0.0 | 100.0% |
| 1000 | 30x | 86400 of 86400 | 0.00 | 1.7 | 0 | 0 | 0.0 | 100.0% |
| 1000 | 60x | 43200 of 43200 | 0.01 | 1.8 | 0 | 0 | 0.0 | 100.0% |
| 1000 | 300x | 8640 of 8640 | 0.04 | 3.5 | 0 | 0 | 0.0 | 100.0% |
| 3000 | 1x | 86400 of 2592000 | 0.13 | 21.4 | 1 | 1 | 0.0 | 100.0% |
| 3000 | 30x | 86400 of 86400 | 0.13 | 21.4 | 1 | 1 | 0.0 | 100.0% |
| 3000 | 60x | 43200 of 43200 | 0.26 | 22.2 | 2 | 2 | 0.0 | 100.0% |
| 3000 | 300x | 8639 of 8639 | 1.38 | 51.6 | 4 | 4 | 0.1 | 100.0% |
| 10000 | 1x | 86400 of 2591811 | 5.65 | 803.4 | 222 | 222 | 0.8 | 100.0% |
| 10000 | 30x | 86222 of 86222 | 5.59 | 1785.2 | 168 | 168 | 2.4 | 99.9% |
| 10000 | 60x | 42865 of 42865 | 10.93 | 1815.1 | 637 | 637 | 2.5 | 99.7% |
| 10000 | 300x | 7286 of 7286 | 34.17 | 2686.1 | 842 | 842 | 42.4 | 90.2% |

## Proposed budgets

SYS-24 asks for budgets agreed from the first baseline, before candidates are compared. These are proposals for the G2 review; G5 measures them on the reference Mac (Apple M5, 16 GB). Cloud container figures only say how far each is.

| budget | limit | 100 | 1000 | 10000 |
|---|---|---|---|---|
| Real time never drops below 30 frames a second | 1x: no frame's simulation over its 16.7 ms | within worst 0.1 ms | within worst 1.7 ms | OVER worst 803.4 ms |
| P95 frame under 33.3 ms at every speed (SYS-24) | the simulation's P95 share of a busy frame at most 16.7 ms, 1x to 300x | within worst P95 0.0 ms | within worst P95 0.0 ms | OVER worst P95 34.2 ms |
| Fast speeds keep their pace | 60x keeps 99% of its speed over the day | within 100.0% | within 100.0% | within 99.7% |
| Fastest speed keeps its pace | 300x keeps 95% of its speed over the day | within 100.0% | within 100.0% | OVER 90.2% |
| Simulated minutes a second, flat out | at least 60 (an hour of game time in a minute) | within 623203 | within 11094 | OVER 14 |
| P95 busy second | at most 1 ms | within 6 us | within 29 us | OVER 6640 us |
| P95 road-edit response | at most 100 ms (the command and the game minute after it) | within 0 ms | within 1 ms | within 57 ms |
| Checkpoint save and load | each at most 1 s | within 1 / 1 ms | within 12 / 9 ms | within 145 / 89 ms |
| Peak memory | at most 2 GB (a 16 GB Mac, with room for the game and the system) | within 12 MB | within 35 MB | within 347 MB |

## Where the time goes

The same day profiled, each event timed by kind (the contact and district sweeps run around each busy second). Top ten at each size.

**100 residents** (2 ms in all)

| work | times | ms | share |
|---|---|---|---|
| Depart | 144 | 0.5 | 29.8% |
| PlanHousehold | 38 | 0.3 | 16.4% |
| BusStep | 98 | 0.2 | 10.8% |
| TrafficStep | 220 | 0.2 | 10.6% |
| contact sweep | 1408 | 0.1 | 6.5% |
| Arrive | 104 | 0.1 | 5.3% |
| SettlementTick | 72 | 0.1 | 4.9% |
| TrainStep | 105 | 0.1 | 3.9% |
| district sweep | 1408 | 0.0 | 2.6% |
| BusLeave | 14 | 0.0 | 2.5% |

**300 residents** (11 ms in all)

| work | times | ms | share |
|---|---|---|---|
| Depart | 922 | 4.6 | 43.3% |
| contact sweep | 4612 | 1.4 | 13.3% |
| PlanHousehold | 112 | 1.1 | 10.1% |
| Arrive | 1007 | 1.1 | 9.9% |
| WalkStep | 426 | 0.7 | 6.4% |
| TrafficStep | 533 | 0.4 | 4.0% |
| BusStep | 98 | 0.4 | 3.8% |
| TrainStep | 105 | 0.2 | 2.1% |
| ShipmentDue | 249 | 0.2 | 1.7% |
| SettlementTick | 72 | 0.2 | 1.6% |

**1000 residents** (120 ms in all)

| work | times | ms | share |
|---|---|---|---|
| contact sweep | 21452 | 35.6 | 29.8% |
| WalkStep | 4945 | 30.2 | 25.2% |
| Depart | 3948 | 28.2 | 23.6% |
| Arrive | 4426 | 10.4 | 8.7% |
| PlanHousehold | 469 | 5.1 | 4.3% |
| TrafficStep | 2379 | 2.7 | 2.3% |
| CartNode | 2980 | 1.4 | 1.2% |
| MotionDone | 192 | 1.1 | 0.9% |
| TrainStep | 105 | 1.0 | 0.9% |
| SettlementTick | 72 | 1.0 | 0.8% |

**3000 residents** (1913 ms in all)

| work | times | ms | share |
|---|---|---|---|
| contact sweep | 53408 | 1181.5 | 61.8% |
| WalkStep | 27592 | 357.0 | 18.7% |
| Depart | 13173 | 146.2 | 7.6% |
| Arrive | 15167 | 112.7 | 5.9% |
| TrafficStep | 17941 | 68.4 | 3.6% |
| PlanHousehold | 1402 | 19.6 | 1.0% |
| MotionDone | 208 | 4.6 | 0.2% |
| SettlementTick | 72 | 3.3 | 0.2% |
| BusStep | 154 | 3.1 | 0.2% |
| TrainStep | 112 | 2.8 | 0.1% |

**10000 residents** (101222 ms in all)

| work | times | ms | share |
|---|---|---|---|
| contact sweep | 108890 | 67173.7 | 66.4% |
| WalkStep | 290568 | 27648.4 | 27.3% |
| Depart | 41313 | 2951.6 | 2.9% |
| Arrive | 47649 | 1892.4 | 1.9% |
| TrafficStep | 178045 | 1216.7 | 1.2% |
| PlanHousehold | 4677 | 147.8 | 0.1% |
| ResponderStep | 215 | 52.2 | 0.1% |
| BusStep | 378 | 45.8 | 0.0% |
| Payday | 1 | 21.3 | 0.0% |
| SettlementTick | 72 | 14.0 | 0.0% |

## Road edits at 08:00

Each on its own copy of the world at 08:00 on the timed day: the command, then the game minute after it, against the same minute with no edit.

| target | edit | taken | command ms | minute after ms | minute with no edit ms |
|---|---|---|---|---|---|
| 100 | works close Road 1 for an hour | yes | 0.05 | 0.0 | 0.0 |
| 100 | works close Road 3 for an hour | yes | 0.03 | 0.0 | 0.0 |
| 100 | works close Road 3 for an hour | yes | 0.12 | 0.0 | 0.0 |
| 100 | works close Road 3 for an hour | yes | 0.03 | 0.0 | 0.0 |
| 100 | works close Road 3 for an hour | yes | 0.03 | 0.0 | 0.0 |
| 100 | works close Road 4 for an hour | yes | 0.02 | 0.0 | 0.0 |
| 100 | works close Road 7 for an hour | yes | 0.04 | 0.0 | 0.0 |
| 100 | works close Road 7 for an hour | yes | 0.03 | 0.0 | 0.0 |
| 100 | works close Road 10 for an hour | yes | 0.03 | 0.0 | 0.0 |
| 100 | works close Road 6 for an hour | yes | 0.02 | 0.0 | 0.0 |
| 100 | new street off the town's street at y 0 m | yes | 0.14 | 0.0 | 0.0 |
| 100 | new street off the town's street at y 0 m | yes | 0.12 | 0.0 | 0.0 |
| 100 | new street off the town's street at y 0 m | yes | 0.12 | 0.0 | 0.0 |
| 100 | new street off the town's street at y 0 m | yes | 0.11 | 0.0 | 0.0 |
| 100 | new street off the town's street at y 0 m | yes | 0.13 | 0.0 | 0.0 |
| 100 | take away the new street at y 0 m | yes | 0.12 | 0.0 | 0.0 |
| 100 | take away the new street at y 0 m | yes | 0.13 | 0.0 | 0.0 |
| 100 | take away the new street at y 0 m | yes | 0.11 | 0.0 | 0.0 |
| 100 | take away the new street at y 0 m | yes | 0.12 | 0.0 | 0.0 |
| 100 | take away the new street at y 0 m | yes | 0.10 | 0.0 | 0.0 |
| 300 | works close Road 3 for an hour | yes | 0.11 | 0.0 | 0.0 |
| 300 | works close Road 4 for an hour | yes | 0.09 | 0.1 | 0.0 |
| 300 | works close Road 5 for an hour | yes | 0.11 | 0.0 | 0.0 |
| 300 | works close Road 5 for an hour | yes | 0.09 | 0.0 | 0.0 |
| 300 | works close Road 3 for an hour | yes | 0.09 | 0.0 | 0.0 |
| 300 | works close Road 3 for an hour | yes | 0.08 | 0.0 | 0.0 |
| 300 | works close Road 3 for an hour | yes | 0.09 | 0.0 | 0.0 |
| 300 | works close Road 7 for an hour | yes | 0.08 | 0.0 | 0.0 |
| 300 | works close Road 8 for an hour | yes | 0.09 | 0.0 | 0.0 |
| 300 | works close Road 13 for an hour | yes | 0.09 | 0.0 | 0.0 |
| 300 | new street off the town's street at y 0 m | yes | 0.31 | 0.0 | 0.0 |
| 300 | new street off the town's street at y 0 m | yes | 0.29 | 0.0 | 0.0 |
| 300 | new street off the town's street at y 0 m | yes | 0.31 | 0.0 | 0.0 |
| 300 | new street off the town's street at y 0 m | yes | 0.30 | 0.0 | 0.0 |
| 300 | new street off the town's street at y 0 m | yes | 0.27 | 0.0 | 0.0 |
| 300 | take away the new street at y 0 m | yes | 0.26 | 0.0 | 0.0 |
| 300 | take away the new street at y 0 m | yes | 0.30 | 0.0 | 0.0 |
| 300 | take away the new street at y 0 m | yes | 0.26 | 0.0 | 0.0 |
| 300 | take away the new street at y 0 m | yes | 0.26 | 0.0 | 0.0 |
| 300 | take away the new street at y 0 m | yes | 0.25 | 0.0 | 0.0 |
| 1000 | works close Road 3 for an hour | yes | 0.31 | 0.2 | 0.1 |
| 1000 | works close Road 3 for an hour | yes | 0.30 | 0.2 | 0.1 |
| 1000 | works close Road 4 for an hour | yes | 0.29 | 0.2 | 0.1 |
| 1000 | works close Road 5 for an hour | yes | 0.32 | 0.2 | 0.1 |
| 1000 | works close Road 9 for an hour | yes | 0.29 | 0.2 | 0.1 |
| 1000 | works close Road 10 for an hour | yes | 0.29 | 0.2 | 0.1 |
| 1000 | works close Road 11 for an hour | yes | 0.32 | 0.2 | 0.1 |
| 1000 | works close Road 11 for an hour | yes | 0.29 | 0.2 | 0.1 |
| 1000 | works close Road 13 for an hour | yes | 0.33 | 0.2 | 0.1 |
| 1000 | works close Road 14 for an hour | yes | 0.29 | 0.2 | 0.1 |
| 1000 | new street off the town's street at y 0 m | yes | 0.80 | 0.1 | 0.1 |
| 1000 | new street off the town's street at y 0 m | yes | 0.77 | 0.2 | 0.1 |
| 1000 | new street off the town's street at y 0 m | yes | 0.75 | 0.1 | 0.1 |
| 1000 | new street off the town's street at y 60 m | yes | 0.73 | 0.1 | 0.1 |
| 1000 | new street off the town's street at y 60 m | yes | 0.72 | 0.1 | 0.1 |
| 1000 | take away the new street at y 0 m | yes | 0.85 | 0.2 | 0.1 |
| 1000 | take away the new street at y 0 m | yes | 0.87 | 0.1 | 0.1 |
| 1000 | take away the new street at y 0 m | yes | 0.90 | 0.1 | 0.1 |
| 1000 | take away the new street at y 60 m | yes | 0.87 | 0.1 | 0.1 |
| 1000 | take away the new street at y 60 m | yes | 0.87 | 0.1 | 0.1 |
| 3000 | works close Road 4 for an hour | yes | 1.28 | 0.4 | 0.5 |
| 3000 | works close Road 7 for an hour | yes | 1.19 | 0.5 | 0.5 |
| 3000 | works close Road 9 for an hour | yes | 1.16 | 0.5 | 0.5 |
| 3000 | works close Road 11 for an hour | yes | 1.13 | 0.6 | 0.5 |
| 3000 | works close Road 16 for an hour | yes | 1.13 | 0.4 | 0.5 |
| 3000 | works close Road 19 for an hour | yes | 1.13 | 0.5 | 0.5 |
| 3000 | works close Road 21 for an hour | yes | 1.13 | 0.4 | 0.5 |
| 3000 | works close Road 22 for an hour | yes | 1.08 | 0.4 | 0.5 |
| 3000 | works close Road 24 for an hour | yes | 1.07 | 0.5 | 0.5 |
| 3000 | works close Road 26 for an hour | yes | 1.11 | 0.4 | 0.5 |
| 3000 | new street off the town's street at y -60 m | yes | 2.43 | 0.5 | 0.5 |
| 3000 | new street off the town's street at y -60 m | yes | 2.43 | 0.4 | 0.5 |
| 3000 | new street off the town's street at y 0 m | yes | 2.49 | 0.4 | 0.5 |
| 3000 | new street off the town's street at y 60 m | yes | 2.27 | 0.5 | 0.5 |
| 3000 | new street off the town's street at y 120 m | yes | 2.36 | 0.4 | 0.5 |
| 3000 | take away the new street at y -60 m | yes | 4.76 | 0.5 | 0.5 |
| 3000 | take away the new street at y -60 m | yes | 5.17 | 0.5 | 0.5 |
| 3000 | take away the new street at y 0 m | yes | 4.68 | 0.5 | 0.5 |
| 3000 | take away the new street at y 60 m | yes | 4.86 | 0.5 | 0.5 |
| 3000 | take away the new street at y 120 m | yes | 4.76 | 0.5 | 0.5 |
| 10000 | works close Road 8 for an hour | yes | 11.33 | 15.3 | 6.9 |
| 10000 | works close Road 15 for an hour | yes | 12.36 | 12.6 | 6.9 |
| 10000 | works close Road 23 for an hour | yes | 9.92 | 13.8 | 6.9 |
| 10000 | works close Road 30 for an hour | yes | 14.32 | 20.8 | 6.9 |
| 10000 | works close Road 39 for an hour | yes | 10.42 | 12.3 | 6.9 |
| 10000 | works close Road 48 for an hour | yes | 9.92 | 11.8 | 6.9 |
| 10000 | works close Road 54 for an hour | yes | 10.00 | 12.3 | 6.9 |
| 10000 | works close Road 59 for an hour | yes | 10.10 | 12.3 | 6.9 |
| 10000 | works close Road 65 for an hour | yes | 10.13 | 12.2 | 6.9 |
| 10000 | works close Road 71 for an hour | yes | 9.95 | 11.9 | 6.9 |
| 10000 | new street off the town's street at y -300 m | yes | 15.12 | 10.9 | 6.9 |
| 10000 | new street off the town's street at y -180 m | yes | 15.29 | 10.9 | 6.9 |
| 10000 | new street off the town's street at y -60 m | yes | 17.23 | 11.7 | 6.9 |
| 10000 | new street off the town's street at y 60 m | yes | 16.68 | 12.3 | 6.9 |
| 10000 | new street off the town's street at y 180 m | yes | 15.92 | 10.6 | 6.9 |
| 10000 | take away the new street at y -300 m | yes | 45.78 | 11.5 | 6.9 |
| 10000 | take away the new street at y -180 m | yes | 43.83 | 10.9 | 6.9 |
| 10000 | take away the new street at y -60 m | yes | 49.01 | 14.1 | 6.9 |
| 10000 | take away the new street at y 60 m | yes | 44.95 | 10.8 | 6.9 |
| 10000 | take away the new street at y 180 m | yes | 44.34 | 11.4 | 6.9 |

## Hashes

- 100: a8d0cc592130d313 (day watched 0.00 s, unwatched, run second, 0.00 s)
- 300: 6fd9288c3330d67d (day watched 0.02 s, unwatched, run second, 0.01 s)
- 1000: 626f26757a59e6c1 (day watched 0.13 s, unwatched, run second, 0.12 s)
- 3000: 163d54c60b9bfc96 (day watched 2.01 s, unwatched, run second, 1.99 s)
- 10000: 6bda3a9efbfa7aa1 (day watched 104.79 s, unwatched, run second, 103.56 s)
