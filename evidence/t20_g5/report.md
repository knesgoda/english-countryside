# Section 72: the stress day (T-20 at G5)

Build ec_headless 0.1.0 (2dd6290, release, linux x86_64), linux x86_64, 4 cores, 754 s. 10/10 checks pass. `cargo run --release -p ec_headless -- t20g5`.

- [x] Each region is laid out by ordinary commands and lived in: 1000: 1062 residents, 469 households; 3000: 3225 residents, 1402 households; 10000: 10604 residents, 4676 households
- [x] Rapid construction: a command every 30 s from 07:00 to 10:00, nearly all taken, homes built: 1000: 360 of 360 taken, 340 homes built; 3000: 360 of 360 taken, 340 homes built; 10000: 360 of 360 taken, 340 homes built
- [x] Route edits every five minutes through the rush, every sort taken, each refusal with its reason: 1000: 36 of 36 taken (works 6/6, lights 6/6, turn 12/12, new street 6/6, street taken away 6/6); 3000: 28 of 36 taken (works 6/6, lights 6/6, turn 4/12, new street 6/6, street taken away 6/6); 10000: 36 of 36 taken (works 6/6, lights 6/6, turn 12/12, new street 6/6, street taken away 6/6)
- [x] Weather: heavy rain held through the morning rush, snow through the evening's: 1000: rain 240 minutes, snow 180; 3000: rain 240 minutes, snow 180; 10000: rain 240 minutes, snow 180
- [x] A save every game hour, each loading back to the same world: 1000: 24 saves, worst save 27 ms, load 15 ms, 3203 KB at midnight; 3000: 24 saves, worst save 69 ms, load 31 ms, 8175 KB at midnight; 10000: 24 saves, worst save 210 ms, load 115 ms, 24153 KB at midnight
- [x] The world stays sound under stress (checked every ten minutes; long waits no more often than unstressed): 1000: 144 checks, 0 problems; long waits at checks (unstressed / stressed): queues 0 / 0, kerbs 0 / 0; 3000: 144 checks, 0 problems; long waits at checks (unstressed / stressed): queues 0 / 0, kerbs 0 / 0; 10000: 144 checks, 0 problems; long waits at checks (unstressed / stressed): queues 54 / 53, kerbs 8 / 8
- [x] The same stress gives the same world: timed by kind, and from a save made at 08:30 in the middle of it: 1000: profiled same true, restored same true (2237 KB); 3000: profiled same true, restored same true (6590 KB); 10000: profiled same true, restored same true (20628 KB)
- [x] After each stress the day settles within two hours (no backlog: events waiting per household and waits in queues back near the unstressed day's): 1000: morning by 10:00, evening by 20:00; 3000: morning by 10:00, evening by 20:00; 10000: morning by 10:00, evening by 20:00
- [x] Memory, frames, ticks and queues profiled and kept for every size: 1000: 1440 minutes, 24 hours, 36 kinds of work, memory 46 MB; 3000: 1440 minutes, 24 hours, 38 kinds of work, memory 112 MB; 10000: 1440 minutes, 24 hours, 38 kinds of work, memory 288 MB
- [x] At 1,000 people every budget holds under stress: all within

## Budgets under stress

| budget | limit | 1000 | 3000 | 10000 |
|---|---|---|---|---|
| Real time never drops below 30 frames a second | 1x: no frame's simulation over 16.7 ms | within, worst 4.8 ms | within, worst 14.4 ms | OVER, worst 684.5 ms |
| P95 frame under 33.3 ms at every speed | simulation's P95 share of a busy frame at most 16.7 ms | within, worst P95 0.4 ms | within, worst P95 2.4 ms | OVER, worst P95 31.3 ms |
| 60x keeps its pace | 99% of its speed over the day | within, 100.0% | within, 100.0% | within, 99.5% |
| 300x keeps its pace | 95% of its speed over the day | within, 100.0% | within, 100.0% | OVER, 89.0% |
| Simulated minutes a second, flat out | at least 60 | within, 2670 | within, 400 | OVER, 13 |
| P95 busy second | at most 1 ms | within, 58 us | within, 310 us | OVER, 7009 us |
| P95 command response | at most 100 ms (the command and the game minute after it) | within, 4.1 ms | within, 36.8 ms | OVER, 324.0 ms |
| Every hourly save and load | each at most 1 s | within, worst 27 / 15 ms | within, worst 69 / 31 ms | within, worst 210 / 115 ms |
| Peak memory | at most 2 GB | within, 46 MB | within, 112 MB | within, 288 MB |

## 1000 people (1062 residents, 469 households), Thursday Day 4 00:00:00

Built and filled in 0 s (1 days). The day: 0.12 s unstressed, 0.54 s stressed (2670 simulated minutes a second). Building: 360 of 360 commands taken, 340 homes and 340 buildings added. Road edits: 36 of 36 taken. Events waiting at midnight: 878 stressed, 550 unstressed.

| busy seconds | p50 us | p95 us | p99 us | worst ms |
|---|---|---|---|---|
| unstressed | 0.2 | 22.4 | 93.6 | 5.1 |
| stressed | 0.9 | 58.1 | 509.9 | 4.8 (at Day 4 08:31:07) |
| 07:00 to 10:00 unstressed | | 28.3 | | 5.1 |
| 07:00 to 10:00 stressed | | 362.8 | | 4.8 |

| speed | busy frame P95 ms (unstressed / stressed) | worst frame ms | frames over 16.7 ms | longest slow stretch s | speed kept |
|---|---|---|---|---|---|
| 1x | 0.00 / 0.01 | 5.1 / 4.8 | 0 / 0 | 0.0 / 0.0 | 100.0% / 100.0% |
| 30x | 0.00 / 0.01 | 5.1 / 4.8 | 0 / 0 | 0.0 / 0.0 | 100.0% / 100.0% |
| 60x | 0.01 / 0.03 | 5.1 / 4.8 | 0 / 0 | 0.0 / 0.0 | 100.0% / 100.0% |
| 300x | 0.03 / 0.41 | 5.2 / 5.5 | 0 / 0 | 0.0 / 0.0 | 100.0% / 100.0% |

| commands | given | response P95 ms | worst ms |
|---|---|---|---|
| building | 360 | 3.8 | 9.0 |
| road edit | 36 | 4.1 | 4.4 |
| weather | 4 | 2.8 | 2.8 |

Saves: 24, worst save 27 ms, worst load 15 ms, 1880 KB at 00:00 and 3203 KB at 23:00. Memory (the process, sizes run in turn): 46 MB at most.

| queues, most at once | unstressed | stressed |
|---|---|---|
| events waiting | 1521 | 2579 |
| vehicles on the road | 225 | 207 |
| vehicles queued | 175 | 144 |
| longest in a queue (s) | 363 | 305 |
| people on foot | 115 | 92 |
| held at a kerb | 12 | 7 |
| longest at a kerb (s) | 154 | 85 |
| open emergency cases | 0 | 0 |

Long waits, at checks every ten minutes (unstressed / stressed): someone queued at one line over 20 minutes 0 / 0; someone waiting at a kerb over 20 minutes 0 / 0. Other problems unstressed: 0.

Each hour, unstressed / stressed. Settled: events waiting per household and the longest wait in a queue back near the unstressed hour's (busy time is not judged: the estate fills all day).

| hour | P95 busy second us | worst ms | most queued | longest queue wait s | events per household | settled |
|---|---|---|---|---|---|---|
| 00:00 | 9.8 / 11.7 | 0.0 / 0.1 | 0 / 0 | 0 / 0 | 1.17 / 1.17 | yes |
| 01:00 | 3.5 / 3.3 | 0.0 / 0.1 | 0 / 0 | 0 / 0 | 1.17 / 1.17 | yes |
| 02:00 | 10.1 / 11.3 | 0.2 / 0.2 | 0 / 0 | 0 / 0 | 1.18 / 1.18 | yes |
| 03:00 | 8.2 / 11.4 | 0.0 / 0.1 | 0 / 0 | 0 / 0 | 1.17 / 1.17 | yes |
| 04:00 | 18.4 / 18.7 | 0.1 / 0.1 | 0 / 0 | 0 / 0 | 2.06 / 2.06 | yes |
| 05:00 | 9.5 / 11.0 | 0.1 / 0.1 | 0 / 0 | 0 / 0 | 2.98 / 2.98 | yes |
| 06:00 | 9.3 / 12.7 | 0.1 / 1.4 | 68 / 68 | 131 / 131 | 3.01 / 3.01 | yes |
| 07:00 | 11.0 / 336.3 | 0.1 / 2.0 | 66 / 49 | 131 / 74 | 3.06 / 3.22 | yes |
| 08:00 | 74.9 / 287.8 | 5.1 / 4.8 | 175 / 144 | 363 / 305 | 3.05 / 3.59 | yes |
| 09:00 | 7.3 / 530.1 | 0.4 / 3.3 | 17 / 17 | 20 / 20 | 3.10 / 3.13 | yes |
| 10:00 | 7.7 / 31.5 | 0.0 / 1.6 | 0 / 4 | 0 / 49 | 2.92 / 2.86 | yes |
| 11:00 | 4.5 / 34.1 | 0.0 / 0.9 | 0 / 1 | 0 / 9 | 2.80 / 2.65 | yes |
| 12:00 | 7.9 / 29.9 | 0.1 / 0.7 | 0 / 1 | 0 / 7 | 2.80 / 2.55 | yes |
| 13:00 | 5.0 / 37.5 | 0.0 / 0.6 | 0 / 0 | 0 / 0 | 2.79 / 2.49 | yes |
| 14:00 | 8.0 / 40.2 | 0.0 / 0.8 | 0 / 0 | 0 / 0 | 2.79 / 2.45 | yes |
| 15:00 | 27.1 / 51.6 | 0.8 / 2.0 | 30 / 41 | 51 / 111 | 2.63 / 2.30 | yes |
| 16:00 | 27.3 / 40.2 | 0.5 / 1.2 | 25 / 16 | 51 / 51 | 2.43 / 2.11 | yes |
| 17:00 | 55.2 / 117.7 | 1.4 / 3.4 | 131 / 115 | 291 / 285 | 2.18 / 1.92 | yes |
| 18:00 | 18.8 / 64.8 | 0.4 / 1.3 | 8 / 16 | 51 / 45 | 1.86 / 1.71 | yes |
| 19:00 | 8.7 / 44.4 | 0.1 / 1.4 | 0 / 0 | 0 / 0 | 1.49 / 1.47 | yes |
| 20:00 | 4.3 / 41.5 | 0.1 / 0.9 | 0 / 0 | 0 / 0 | 1.50 / 1.30 | yes |
| 21:00 | 8.1 / 29.0 | 0.0 / 0.6 | 0 / 0 | 0 / 0 | 1.45 / 1.26 | yes |
| 22:00 | 6.7 / 22.6 | 0.2 / 0.4 | 0 / 0 | 0 / 0 | 1.20 / 1.14 | yes |
| 23:00 | 7.3 / 10.5 | 0.0 / 0.7 | 0 / 0 | 0 / 0 | 1.17 / 1.12 | yes |

Where the time goes, stressed:

| work | times | ms | share |
|---|---|---|---|
| Depart | 6338 | 76.6 | 25.4% |
| contact sweep | 45283 | 70.6 | 23.4% |
| WalkStep | 11448 | 62.2 | 20.6% |
| Arrive | 6387 | 38.0 | 12.6% |
| SettlementTick | 72 | 21.5 | 7.1% |
| TrafficStep | 4705 | 7.6 | 2.5% |
| PlanHousehold | 469 | 6.6 | 2.2% |
| Replan | 76 | 6.3 | 2.1% |

## 3000 people (3225 residents, 1402 households), Friday Day 5 00:00:00

Built and filled in 4 s (2 days). The day: 2.18 s unstressed, 3.60 s stressed (400 simulated minutes a second). Building: 360 of 360 commands taken, 340 homes and 340 buildings added. Road edits: 28 of 36 taken. Events waiting at midnight: 1962 stressed, 1640 unstressed.

Refused (first 6):

- Day 5 07:10:00 ban MOV-0018 (road edit): Block of flats 113, ground floor flat a would have no way back from the towns by car
- Day 5 07:25:00 ban MOV-0018 (road edit): Block of flats 113, ground floor flat a would have no way back from the towns by car
- Day 5 07:40:00 ban MOV-0084 (road edit): Terrace pair 96, left house would have no way back from the towns by car
- Day 5 07:55:00 ban MOV-0084 (road edit): Terrace pair 96, left house would have no way back from the towns by car
- Day 5 08:10:00 ban MOV-0000 (road edit): Block of flats 56, ground floor flat a would have no way back from the towns by car
- Day 5 08:25:00 ban MOV-0000 (road edit): Block of flats 56, ground floor flat a would have no way back from the towns by car

| busy seconds | p50 us | p95 us | p99 us | worst ms |
|---|---|---|---|---|
| unstressed | 5.1 | 266.3 | 671.7 | 39.8 |
| stressed | 5.5 | 310.1 | 1678.1 | 14.4 (at Day 5 08:35:32) |
| 07:00 to 10:00 unstressed | | 374.9 | | 39.8 |
| 07:00 to 10:00 stressed | | 1066.4 | | 14.4 |

| speed | busy frame P95 ms (unstressed / stressed) | worst frame ms | frames over 16.7 ms | longest slow stretch s | speed kept |
|---|---|---|---|---|---|
| 1x | 0.12 / 0.15 | 39.8 / 14.4 | 4 / 0 | 0.1 / 0.0 | 100.0% / 100.0% |
| 30x | 0.12 / 0.15 | 39.8 / 14.4 | 4 / 0 | 0.1 / 0.0 | 100.0% / 100.0% |
| 60x | 0.25 / 0.32 | 44.3 / 16.2 | 6 / 0 | 0.1 / 0.0 | 100.0% / 100.0% |
| 300x | 1.34 / 2.39 | 60.6 / 39.5 | 9 / 9 | 0.1 / 0.1 | 100.0% / 100.0% |

| commands | given | response P95 ms | worst ms |
|---|---|---|---|
| building | 360 | 36.8 | 78.4 |
| road edit | 36 | 27.3 | 49.9 |
| weather | 4 | 10.3 | 10.3 |

Saves: 24, worst save 69 ms, worst load 31 ms, 6017 KB at 00:00 and 8175 KB at 23:00. Memory (the process, sizes run in turn): 112 MB at most.

| queues, most at once | unstressed | stressed |
|---|---|---|
| events waiting | 4553 | 10304 |
| vehicles on the road | 657 | 621 |
| vehicles queued | 540 | 511 |
| longest in a queue (s) | 1332 | 1145 |
| people on foot | 398 | 371 |
| held at a kerb | 26 | 18 |
| longest at a kerb (s) | 763 | 853 |
| open emergency cases | 0 | 0 |

Long waits, at checks every ten minutes (unstressed / stressed): someone queued at one line over 20 minutes 0 / 0; someone waiting at a kerb over 20 minutes 0 / 0. Other problems unstressed: 0.

Each hour, unstressed / stressed. Settled: events waiting per household and the longest wait in a queue back near the unstressed hour's (busy time is not judged: the estate fills all day).

| hour | P95 busy second us | worst ms | most queued | longest queue wait s | events per household | settled |
|---|---|---|---|---|---|---|
| 00:00 | 19.7 / 43.2 | 0.1 / 0.1 | 0 / 0 | 0 / 0 | 1.17 / 1.17 | yes |
| 01:00 | 10.4 / 11.8 | 0.1 / 0.2 | 0 / 0 | 0 / 0 | 1.17 / 1.17 | yes |
| 02:00 | 46.3 / 55.1 | 1.9 / 0.6 | 0 / 0 | 0 / 0 | 1.17 / 1.17 | yes |
| 03:00 | 33.0 / 43.3 | 0.1 / 0.2 | 0 / 0 | 0 / 0 | 1.17 / 1.17 | yes |
| 04:00 | 42.1 / 30.8 | 0.2 / 0.3 | 0 / 0 | 0 / 0 | 2.10 / 2.10 | yes |
| 05:00 | 45.9 / 34.4 | 0.1 / 0.1 | 0 / 0 | 0 / 0 | 2.96 / 2.96 | yes |
| 06:00 | 69.8 / 66.6 | 0.6 / 10.2 | 213 / 213 | 491 / 491 | 2.97 / 2.97 | yes |
| 07:00 | 221.0 / 556.7 | 22.4 / 13.3 | 212 / 164 | 492 / 316 | 3.09 / 4.27 | no |
| 08:00 | 747.3 / 1568.3 | 39.8 / 14.4 | 540 / 511 | 1332 / 1145 | 3.02 / 3.67 | yes |
| 09:00 | 61.2 / 520.5 | 0.5 / 13.3 | 88 / 84 | 199 / 137 | 3.08 / 3.12 | yes |
| 10:00 | 63.0 / 98.5 | 0.4 / 4.7 | 2 / 6 | 17 / 59 | 2.96 / 2.96 | yes |
| 11:00 | 40.9 / 105.0 | 0.3 / 2.4 | 1 / 9 | 1 / 17 | 2.77 / 2.72 | yes |
| 12:00 | 38.6 / 57.0 | 0.3 / 1.7 | 0 / 1 | 0 / 2 | 2.71 / 2.63 | yes |
| 13:00 | 23.2 / 57.9 | 0.2 / 2.1 | 0 / 11 | 0 / 24 | 2.71 / 2.60 | yes |
| 14:00 | 13.7 / 95.8 | 0.1 / 1.7 | 0 / 1 | 0 / 2 | 2.71 / 2.58 | yes |
| 15:00 | 177.4 / 217.4 | 4.8 / 7.0 | 165 / 174 | 351 / 351 | 2.66 / 2.51 | yes |
| 16:00 | 224.0 / 193.8 | 8.8 / 3.8 | 162 / 103 | 471 / 231 | 2.46 / 2.31 | yes |
| 17:00 | 511.7 / 767.4 | 23.3 / 13.4 | 322 / 298 | 1131 / 705 | 2.18 / 2.07 | yes |
| 18:00 | 257.0 / 339.1 | 4.6 / 7.0 | 69 / 61 | 1191 / 225 | 2.00 / 1.87 | yes |
| 19:00 | 12.9 / 62.4 | 0.2 / 2.7 | 0 / 1 | 0 / 2 | 1.57 / 1.53 | yes |
| 20:00 | 17.4 / 77.4 | 0.3 / 1.8 | 0 / 0 | 0 / 0 | 1.38 / 1.34 | yes |
| 21:00 | 11.4 / 59.5 | 0.1 / 1.6 | 0 / 0 | 0 / 0 | 1.33 / 1.28 | yes |
| 22:00 | 8.6 / 10.4 | 0.4 / 0.9 | 0 / 0 | 0 / 0 | 1.19 / 1.16 | yes |
| 23:00 | 10.6 / 13.3 | 0.3 / 1.7 | 0 / 0 | 0 / 0 | 1.17 / 1.15 | yes |

Where the time goes, stressed:

| work | times | ms | share |
|---|---|---|---|
| contact sweep | 72939 | 1010.7 | 36.3% |
| WalkStep | 56950 | 809.5 | 29.0% |
| Depart | 15054 | 457.4 | 16.4% |
| Arrive | 18229 | 246.3 | 8.8% |
| TrafficStep | 18561 | 116.1 | 4.2% |
| SettlementTick | 72 | 49.5 | 1.8% |
| PlanHousehold | 1402 | 28.4 | 1.0% |
| Replan | 88 | 16.0 | 0.6% |

## 10000 people (10604 residents, 4676 households), Friday Day 5 00:00:00

Built and filled in 98 s (2 days). The day: 96.89 s unstressed, 113.72 s stressed (13 simulated minutes a second). Building: 360 of 360 commands taken, 340 homes and 340 buildings added. Road edits: 36 of 36 taken. Events waiting at midnight: 6176 stressed, 5851 unstressed.

| busy seconds | p50 us | p95 us | p99 us | worst ms |
|---|---|---|---|---|
| unstressed | 516.1 | 6348.4 | 12528.2 | 940.7 |
| stressed | 600.7 | 7009.3 | 15759.4 | 684.5 (at Day 5 17:20:00) |
| 07:00 to 10:00 unstressed | | 4555.4 | | 940.7 |
| 07:00 to 10:00 stressed | | 8264.3 | | 662.4 |

| speed | busy frame P95 ms (unstressed / stressed) | worst frame ms | frames over 16.7 ms | longest slow stretch s | speed kept |
|---|---|---|---|---|---|
| 1x | 5.12 / 5.70 | 940.7 / 684.5 | 333 / 571 | 1.0 / 0.7 | 100.0% / 100.0% |
| 30x | 5.04 / 5.59 | 1362.2 / 1321.5 | 265 / 490 | 2.7 / 2.3 | 99.9% / 99.8% |
| 60x | 9.66 / 11.22 | 1492.9 / 1321.4 | 681 / 974 | 2.9 / 2.8 | 99.7% / 99.5% |
| 300x | 30.74 / 31.30 | 2895.4 / 2123.9 | 668 / 873 | 43.0 / 48.2 | 90.9% / 89.0% |

| commands | given | response P95 ms | worst ms |
|---|---|---|---|
| building | 360 | 324.0 | 2357.5 |
| road edit | 36 | 273.6 | 324.0 |
| weather | 4 | 358.8 | 358.8 |

Saves: 24, worst save 210 ms, worst load 115 ms, 19393 KB at 00:00 and 24153 KB at 23:00. Memory (the process, sizes run in turn): 288 MB at most.

| queues, most at once | unstressed | stressed |
|---|---|---|
| events waiting | 15022 | 35040 |
| vehicles on the road | 3079 | 3085 |
| vehicles queued | 2977 | 2968 |
| longest in a queue (s) | 27207 | 26400 |
| people on foot | 1281 | 1112 |
| held at a kerb | 139 | 113 |
| longest at a kerb (s) | 5593 | 5653 |
| open emergency cases | 0 | 0 |

Long waits, at checks every ten minutes (unstressed / stressed): someone queued at one line over 20 minutes 54 / 53 (Day 5 07:00:00 to Day 5 23:00:00); someone waiting at a kerb over 20 minutes 8 / 8 (Day 5 09:10:00 to Day 5 10:20:00). Other problems unstressed: 0.

Each hour, unstressed / stressed. Settled: events waiting per household and the longest wait in a queue back near the unstressed hour's (busy time is not judged: the estate fills all day).

| hour | P95 busy second us | worst ms | most queued | longest queue wait s | events per household | settled |
|---|---|---|---|---|---|---|
| 00:00 | 35.5 / 50.2 | 0.5 / 0.8 | 0 / 0 | 0 / 0 | 1.16 / 1.16 | yes |
| 01:00 | 9.3 / 10.3 | 0.2 / 0.2 | 0 / 0 | 0 / 0 | 1.16 / 1.16 | yes |
| 02:00 | 12.4 / 57.0 | 4.5 / 4.9 | 0 / 0 | 0 / 0 | 1.16 / 1.16 | yes |
| 03:00 | 58.9 / 89.4 | 0.1 / 0.3 | 0 / 0 | 0 / 0 | 1.16 / 1.16 | yes |
| 04:00 | 89.2 / 102.5 | 0.5 / 1.1 | 0 / 0 | 0 / 0 | 2.07 / 2.07 | yes |
| 05:00 | 11.6 / 12.6 | 0.3 / 0.3 | 0 / 0 | 0 / 0 | 2.93 / 2.93 | yes |
| 06:00 | 396.4 / 467.3 | 14.4 / 31.4 | 770 / 770 | 1523 / 1523 | 2.91 / 2.91 | yes |
| 07:00 | 2640.9 / 6770.2 | 98.2 / 142.0 | 723 / 684 | 1873 / 1873 | 3.06 / 4.48 | no |
| 08:00 | 8264.9 / 11075.4 | 940.7 / 662.4 | 1884 / 1816 | 1574 / 1523 | 2.95 / 3.64 | yes |
| 09:00 | 2638.9 / 5815.5 | 30.3 / 142.5 | 1630 / 1505 | 5123 / 5123 | 2.84 / 3.24 | yes |
| 10:00 | 1289.3 / 1901.4 | 2.8 / 73.1 | 506 / 501 | 6191 / 6194 | 2.95 / 3.03 | yes |
| 11:00 | 151.3 / 499.5 | 1.5 / 11.6 | 0 / 9 | 0 / 51 | 2.78 / 2.84 | yes |
| 12:00 | 75.2 / 202.1 | 1.2 / 11.0 | 0 / 0 | 0 / 0 | 2.68 / 2.73 | yes |
| 13:00 | 74.6 / 167.4 | 0.4 / 7.0 | 0 / 0 | 0 / 0 | 2.68 / 2.71 | yes |
| 14:00 | 32.2 / 599.4 | 1.3 / 9.6 | 0 / 0 | 0 / 0 | 2.68 / 2.71 | yes |
| 15:00 | 2164.5 / 2072.3 | 75.5 / 87.1 | 723 / 737 | 1371 / 1371 | 2.63 / 2.62 | yes |
| 16:00 | 2048.2 / 2835.2 | 63.7 / 62.9 | 1144 / 1125 | 4731 / 4731 | 2.26 / 2.29 | yes |
| 17:00 | 9480.4 / 9752.7 | 401.4 / 684.5 | 2936 / 2968 | 8127 / 8100 | 1.89 / 1.93 | yes |
| 18:00 | 15826.9 / 16867.6 | 331.7 / 395.2 | 2977 / 2956 | 11727 / 11700 | 1.58 / 1.63 | yes |
| 19:00 | 8943.4 / 10111.1 | 71.4 / 172.8 | 2900 / 2886 | 15327 / 15300 | 1.47 / 1.56 | yes |
| 20:00 | 5443.0 / 4530.2 | 55.5 / 10.7 | 2215 / 2183 | 18927 / 18900 | 1.44 / 1.48 | yes |
| 21:00 | 4014.4 / 3100.1 | 24.3 / 7.1 | 1499 / 1415 | 22527 / 22500 | 1.42 / 1.47 | yes |
| 22:00 | 2163.8 / 2375.0 | 6.8 / 11.5 | 933 / 906 | 26127 / 26100 | 1.29 / 1.36 | yes |
| 23:00 | 760.6 / 918.5 | 3.6 / 4.7 | 209 / 39 | 27207 / 26400 | 1.29 / 1.32 | yes |

Where the time goes, stressed:

| work | times | ms | share |
|---|---|---|---|
| contact sweep | 119093 | 52404.7 | 56.4% |
| WalkStep | 274313 | 31248.7 | 33.6% |
| Depart | 43810 | 4500.1 | 4.8% |
| Arrive | 59822 | 2339.5 | 2.5% |
| TrafficStep | 180546 | 1768.9 | 1.9% |
| SettlementTick | 72 | 230.3 | 0.2% |
| PlanHousehold | 4677 | 120.8 | 0.1% |
| RepairEnd | 6 | 77.7 | 0.1% |
