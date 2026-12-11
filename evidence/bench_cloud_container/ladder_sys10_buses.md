# Benchmark ladder with the county bus (cloud container, not Mac numbers)

Three consecutive runs on 2026-12-11, release build of the `sys10/buses` working tree (the build line says
bbd198e, the branch point; the code is the PR's). Same machine, nothing else running. Hashes are identical in
every run and identical to Section 6 (`ladder_sys10_cars.md`) at every rung: the ladder towns have no bus
stop, so the bus never runs and nothing it adds is saved. Each rung is timed on its third simulated day.

| target | mix | residents | households | buildings | edges | build+fill s | fill days | day wall s | sim s per wall s | busy tick p50/p95/p99 ns | max tick ms (at) | save KB | save+load ms | RSS MB | invariants | hash |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 134339428 | 153/2551/7829 | 0.02 (Day 2 07:32:32) | 90 | 1 | 4 | 0 | 6365ec28af137c96 |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.03 | 2 | 0.01 | 11260740 | 320/4504/11740 | 0.09 (Day 3 04:21:03) | 1088 | 11 | 10 | 0 | e7ae9d0dd6cd27cd |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 1.77 | 2 | 0.42 | 204646 | 1811/70934/157816 | 2.21 (Day 3 02:00:30) | 10802 | 123 | 66 | 0 | e263f47c7b032293 |
| 30000 | Dense | 32538 | 15035 | 2923 | 12830 | 23.81 | 2 | 7.42 | 11647 | 5250/1068039/2603614 | 16.02 (Day 3 15:15:50) | 32433 | 398 | 211 | 0 | a115a294862472b9 |
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 133938537 | 160/2710/7699 | 0.02 (Day 2 07:51:12) | 90 | 1 | 4 | 0 | 6365ec28af137c96 |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.03 | 2 | 0.01 | 10965749 | 331/4574/11879 | 0.06 (Day 3 22:11:00) | 1088 | 11 | 10 | 0 | e7ae9d0dd6cd27cd |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 1.71 | 2 | 0.40 | 218201 | 1684/68882/154139 | 1.32 (Day 3 02:00:30) | 10802 | 120 | 66 | 0 | e263f47c7b032293 |
| 30000 | Dense | 32538 | 15035 | 2923 | 12830 | 23.81 | 2 | 7.13 | 12126 | 4499/1054626/2617887 | 17.03 (Day 3 15:15:50) | 32433 | 421 | 211 | 0 | a115a294862472b9 |
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 134387069 | 151/2607/7419 | 0.02 (Day 2 06:34:20) | 90 | 1 | 4 | 0 | 6365ec28af137c96 |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.03 | 2 | 0.01 | 10312779 | 355/5097/12763 | 0.07 (Day 3 15:20:00) | 1088 | 15 | 10 | 0 | e7ae9d0dd6cd27cd |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 1.81 | 2 | 0.44 | 197682 | 1820/73168/180217 | 3.28 (Day 3 10:21:28) | 10802 | 126 | 66 | 0 | e263f47c7b032293 |
| 30000 | Dense | 32538 | 15035 | 2923 | 12830 | 23.84 | 2 | 7.23 | 11947 | 4861/1060783/2587929 | 18.15 (Day 3 15:15:50) | 32433 | 398 | 211 | 0 | a115a294862472b9 |

## Against main, same hour

The 10k and 30k rungs run alternately with main (bbd198e), three times each:

| build | 10k day wall s | 10k max tick ms | 30k day wall s | 30k max tick ms |
|---|---|---|---|---|
| main | 0.40, 0.37, 0.41 | 1.64, 1.99, 1.73 | 6.54, 6.53, 6.83 | 17.4, 15.6, 16.9 |
| sys10/buses | 0.46, 0.38, 0.44 | 1.54, 1.39, 1.81 | 7.04, 6.52, 7.07 | 18.4, 15.1, 17.6 |

Callgrind on the 1k and 10k rungs together (build, fill and the timed day): 17.77 billion instructions
against 17.56 billion on main, 1.2% more. The extra work is spread thinly over the planner and the trip
handlers (the bus checks on every departure and arrival, and the care scheduler asking the shared
`reach_at`/`leave_by` estimate instead of a plain walk estimate). No single new hotspot. The wall time
difference is mostly this container's noise: the branch's best 30k day (6.52 s) beats main's worst.

Not measured here: a town with bus stops at scale. In the ten-year 150-home run the bus is about 3% of the
sim's instructions; a ladder rung with stops is a candidate for the next scale pass.
