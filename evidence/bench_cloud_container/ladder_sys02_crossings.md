# Benchmark ladder with junction crossings (cloud container, not Mac numbers)

Release builds on 2026-12-11, same machine, nothing else running. The branch build is `sys02/crossings`
(uncommitted work on top of 3115389); main is 3115389 (Section 8). Hashes are identical to main at every
rung: no car drives in the ladder runs, so crossings are never tracked and nothing in the new `walkers`
save chunk is written. The crossing rules are measured by T-30 instead
(`evidence/sys10_junctions/t30_report.md`, the people-on-foot block). Each rung is timed on its third
simulated day.

## The branch, three runs of the default ladder

| target | mix | residents | households | buildings | edges | build+fill s | fill days | day wall s | sim s per wall s | busy tick p50/p95/p99 ns | max tick ms (at) | save KB | save+load ms | RSS MB | invariants | hash |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 50256956 | 206/3949/8534 | 0.02 (Day 2 07:17:04) | 90 | 1 | 5 | 0 | 6365ec28af137c96 |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.04 | 2 | 0.01 | 7107160 | 493/7370/17682 | 0.10 (Day 3 15:20:00) | 1088 | 15 | 10 | 0 | e7ae9d0dd6cd27cd |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 1.94 | 2 | 0.41 | 209975 | 1887/68300/168150 | 1.69 (Day 3 02:00:30) | 10802 | 125 | 66 | 0 | e263f47c7b032293 |
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 109912197 | 180/3469/8419 | 0.04 (Day 2 04:47:46) | 90 | 1 | 5 | 0 | 6365ec28af137c96 |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.03 | 2 | 0.01 | 7520520 | 477/7014/17182 | 0.09 (Day 3 15:20:00) | 1088 | 14 | 10 | 0 | e7ae9d0dd6cd27cd |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 1.96 | 2 | 0.43 | 201006 | 1816/74293/169676 | 1.55 (Day 3 02:00:30) | 10802 | 125 | 66 | 0 | e263f47c7b032293 |
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 135191803 | 153/2537/7024 | 0.02 (Day 2 09:42:18) | 90 | 1 | 5 | 0 | 6365ec28af137c96 |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.03 | 2 | 0.01 | 10640916 | 350/4835/11511 | 0.08 (Day 3 19:30:00) | 1088 | 12 | 10 | 0 | e7ae9d0dd6cd27cd |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 2.01 | 2 | 0.43 | 203177 | 1902/72847/171049 | 1.72 (Day 3 02:00:30) | 10802 | 126 | 66 | 0 | e263f47c7b032293 |

## Against main, same hour

The 10k and 30k rungs run alternately, main then branch, three times each:

| build | 10k day wall s | 10k max tick ms | 30k day wall s | 30k max tick ms | 10k / 30k RSS MB |
|---|---|---|---|---|---|
| main | 0.45, 0.56, 0.38 | 3.07, 2.13, 1.93 | 7.74, 7.05, 7.15 | 22.15, 17.76, 17.45 | 78 / 211 |
| sys02/crossings | 0.54, 0.58, 0.45 | 1.74, 2.46, 1.46 | 7.17, 7.59, 7.05 | 14.88, 20.35, 18.59 | 78 / 211 |

Wall times are within the container's run-to-run noise of main. The slowest 30k tick is the same moment
(Day 3 15:15:50) in every run on both builds; the branch's slowest 10k tick is the nightly round at
02:00:30 in all three runs.

## With traffic: the ten-year town (`ec_headless life`)

The ladder has no cars, so it cannot show the cost of tracking walks through junctions. The ten-year
town has cars and the county bus, so there crossings are on. Two runs each, alternating:

| build | wall s (one run) | final hash |
|---|---|---|
| main | 3.60, 3.43 | ca86b7edeaf34a1b |
| sys02/crossings | 3.74, 3.84 | f8cfc522bb4bc555 |

About 5 to 10% slower. Every line of the life report other than the hash is unchanged. A ladder rung
with traffic on the roads remains a G1 task.
