# Benchmark ladder with junction controls (cloud container, not Mac numbers)

Release builds on 2026-12-11, same machine, nothing else running. The branch build is `sys10/junctions` at
4b3cf4f; main is 2884a0a (Section 7). Hashes are identical to main and to Section 7
(`ladder_sys10_buses.md`) at every rung: no car drives in the ladder runs, so no vehicle reaches a
junction and nothing in the new `traffic` save chunk is written. The junction rules are measured by T-30
instead (`evidence/sys10_junctions/t30_report.md`). Each rung is timed on its third simulated day.

## The branch, three runs of the default ladder

| target | mix | residents | households | buildings | edges | build+fill s | fill days | day wall s | sim s per wall s | busy tick p50/p95/p99 ns | max tick ms (at) | save KB | save+load ms | RSS MB | invariants | hash |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 121274392 | 160/2875/8295 | 0.04 (Day 2 04:23:43) | 90 | 1 | 5 | 0 | 6365ec28af137c96 |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.03 | 2 | 0.01 | 10204155 | 354/4967/12080 | 0.10 (Day 3 08:09:58) | 1088 | 14 | 10 | 0 | e7ae9d0dd6cd27cd |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 2.18 | 2 | 0.63 | 136168 | 2792/117655/257364 | 1.49 (Day 3 15:15:00) | 10802 | 142 | 79 | 0 | e263f47c7b032293 |
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 123692744 | 158/2660/7678 | 0.05 (Day 2 20:00:00) | 90 | 1 | 5 | 0 | 6365ec28af137c96 |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.03 | 2 | 0.01 | 10882685 | 340/4519/11862 | 0.06 (Day 3 15:20:00) | 1088 | 12 | 10 | 0 | e7ae9d0dd6cd27cd |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 2.01 | 2 | 0.53 | 162250 | 2343/91214/212973 | 2.15 (Day 3 02:00:30) | 10802 | 117 | 79 | 0 | e263f47c7b032293 |
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 101108803 | 200/3624/9765 | 0.03 (Day 2 06:59:08) | 90 | 1 | 5 | 0 | 6365ec28af137c96 |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.04 | 2 | 0.01 | 7665887 | 456/6686/17684 | 0.09 (Day 3 15:20:00) | 1088 | 16 | 10 | 0 | e7ae9d0dd6cd27cd |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 1.94 | 2 | 0.45 | 190013 | 1910/79245/184162 | 1.66 (Day 3 02:00:30) | 10802 | 127 | 79 | 0 | e263f47c7b032293 |

RSS at 10k reads 78 to 79 MB where Section 7 recorded 66 MB; main run in the same hour also reads 78 MB
(below), so the change is the container, not this branch.

## Against main, same hour

The 10k and 30k rungs run alternately, main then branch, three times each:

| build | 10k day wall s | 10k max tick ms | 30k day wall s | 30k max tick ms | 10k / 30k RSS MB |
|---|---|---|---|---|---|
| main | 0.48, 0.53, 0.47 | 1.86, 1.92, 1.92 | 7.61, 7.68, 7.54 | 16.28, 20.29, 15.86 | 78 / 211 |
| sys10/junctions | 0.55, 0.45, 0.41 | 3.56, 1.70, 4.86 | 7.36, 7.27, 7.40 | 20.06, 17.17, 19.55 | 78 / 211 |

Wall times are within the container's run-to-run noise of main. The slowest 30k tick is the same moment
(Day 3 15:15:50) in every run on both builds.

The branch's 3.56 ms and 4.86 ms 10k maxima fell at different moments (Day 3 10:38:37 and 19:51:00), not
at the nightly round, so the 10k rung was run four more times each, alternating:

| build | 10k max tick ms (at) |
|---|---|
| main | 2.35 (Day 3 09:40:20), 1.75 (02:00:30), 2.35 (02:00:30), 1.55 (02:00:30) |
| sys10/junctions | 2.07 (Day 3 04:40:35), 1.55 (02:00:30), 1.70 (09:48:16), 1.61 (02:00:30) |

Both builds show the odd one-off spike from the container; the usual slowest tick is the nightly round at
02:00:30, around 1.6 to 1.9 ms on both.
