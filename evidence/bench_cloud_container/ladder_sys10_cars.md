# Benchmark ladder with cars and work in the towns (cloud container, not Mac numbers)

Three consecutive runs on 2026-12-11, release build of the `sys10/vehicles` working tree with the review
fixes (the build line says 26cc474, the branch's first commit; the code is the PR's). Same machine, nothing
else running. Hashes are identical in every run. Each rung is timed on its third simulated day.

Section 5 for comparison (`ladder_sys08_life.md`): 10k day wall 0.35 to 0.38 s, max tick 1.6 to 1.7 ms at
02:00:30; 30k day wall 6.3 to 7.3 s, max tick 15 to 18 ms at the 15:15 school pick-up. The main branch,
rebuilt and run in the same hour alternately with this branch: 10k day wall 0.33 to 0.48 s, 30k 6.56 s.

| target | mix | residents | households | buildings | edges | build+fill s | fill days | day wall s | sim s per wall s | busy tick p50/p95/p99 ns | max tick ms (at) | save KB | save+load ms | RSS MB | invariants | hash |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 124621376 | 163/2817/7941 | 0.03 (Day 2 06:00:00) | 90 | 1 | 4 | 0 | 6365ec28af137c96 |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.03 | 2 | 0.01 | 10725708 | 345/4697/12548 | 0.06 (Day 3 15:20:00) | 1088 | 11 | 10 | 0 | e7ae9d0dd6cd27cd |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 1.75 | 2 | 0.45 | 192926 | 1927/78207/190742 | 1.56 (Day 3 02:00:30) | 10802 | 154 | 66 | 0 | e263f47c7b032293 |
| 30000 | Dense | 32538 | 15035 | 2923 | 12830 | 23.89 | 2 | 6.57 | 13141 | 4526/965578/2337322 | 18.12 (Day 3 15:15:50) | 32433 | 392 | 211 | 0 | a115a294862472b9 |
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 108772420 | 183/3185/9576 | 0.06 (Day 2 06:59:08) | 90 | 1 | 4 | 0 | 6365ec28af137c96 |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.03 | 2 | 0.01 | 9422600 | 359/5151/13784 | 0.38 (Day 3 04:23:58) | 1088 | 11 | 10 | 0 | e7ae9d0dd6cd27cd |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 1.80 | 2 | 0.42 | 203910 | 1903/71067/186408 | 1.41 (Day 3 02:00:30) | 10802 | 124 | 66 | 0 | e263f47c7b032293 |
| 30000 | Dense | 32538 | 15035 | 2923 | 12830 | 24.89 | 2 | 6.55 | 13198 | 5059/948204/2270838 | 15.61 (Day 3 15:15:50) | 32433 | 401 | 211 | 0 | a115a294862472b9 |
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 138265662 | 159/2690/6885 | 0.01 (Day 2 06:23:16) | 90 | 1 | 4 | 0 | 6365ec28af137c96 |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.03 | 2 | 0.01 | 8501122 | 418/6170/15682 | 0.10 (Day 3 06:00:00) | 1088 | 13 | 10 | 0 | e7ae9d0dd6cd27cd |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 1.67 | 2 | 0.40 | 217402 | 1867/65958/165920 | 1.64 (Day 3 02:00:30) | 10802 | 119 | 66 | 0 | e263f47c7b032293 |
| 30000 | Dense | 32538 | 15035 | 2923 | 12830 | 23.43 | 2 | 6.69 | 12907 | 4961/963944/2292767 | 17.56 (Day 3 15:15:50) | 32433 | 398 | 211 | 0 | a115a294862472b9 |

## What changed and why

- 10k: day wall 0.40 to 0.45 s, max tick 1.4 to 1.6 ms at 02:00:30. 30k: day wall 6.6 to 6.7 s, max tick
  16 to 18 ms at the 15:15 school pick-up. Save size and memory are unchanged. These are the Section 5
  numbers within this container's noise.
- An earlier set of three runs (before the review fixes, which do not touch these towns) had one run with a
  53 ms tick at 30k and a 2.1 ms tick at 1k at unremarkable moments. The same ticks were fast in the other
  runs with identical hashes, so that run was interrupted by the machine, not slowed by the sim.
- The first ladder with cars was slower: 10k day 0.51 to 0.58 s, 30k 10 to 10.5 s, build and fill 28 to
  30 s at 30k. Two causes, both fixed:
  1. Everyone looking for work tried for a post in the towns every morning, and the check counted every
     home in town and worked out a car route out before looking at whether the household could have a car
     at all. Most cannot, so the cheap test now comes first and the home count uses the cached index.
  2. Adding the driving state made the comparison `state == At(place)` (used in hot loops, such as
     counting who is inside a place) a separate function call instead of inline code. Equality is now
     written out so the common cases stay inline and comparing two trips is the rare slow path. A
     callgrind profile of a 3,000-person rung went from 2.60 to 2.35 billion instructions (main: 2.35).
- In these three-day ladder towns nobody can yet afford a car (newcomers arrive with £500), so the ladder
  measures the cost of the transport code paths, not of many drivers. The ten-year life run is where
  commuting shows up (17 commuters by year 10); it takes about 3 s, as before.
