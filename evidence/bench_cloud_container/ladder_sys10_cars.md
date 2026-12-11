# Benchmark ladder with cars and work in the towns (cloud container, not Mac numbers)

Three consecutive runs on 2026-12-11, release build of the `sys10/vehicles` working tree (the build line says
26cc474, the branch's first commit; the code is the PR's). Same machine, nothing else running. Hashes are
identical in every run. Each rung is timed on its third simulated day.

Section 5 for comparison (`ladder_sys08_life.md`): 10k day wall 0.35 to 0.38 s, max tick 1.6 to 1.7 ms at
02:00:30; 30k day wall 6.3 to 7.3 s, max tick 15 to 18 ms at the 15:15 school pick-up. The main branch,
rebuilt and run in the same hour alternately with this branch: 10k day wall 0.33 to 0.48 s, 30k 6.56 s.

| target | mix | residents | households | buildings | edges | build+fill s | fill days | day wall s | sim s per wall s | busy tick p50/p95/p99 ns | max tick ms (at) | save KB | save+load ms | RSS MB | invariants | hash |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 135962786 | 152/2704/7459 | 0.03 (Day 2 06:23:16) | 90 | 1 | 4 | 0 | dfd44b0f109f278a |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.03 | 2 | 0.01 | 11208261 | 333/4634/11545 | 0.06 (Day 3 06:00:00) | 1088 | 12 | 10 | 0 | 2ccf16790fc0dd49 |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 1.72 | 2 | 0.37 | 232946 | 1621/62783/154093 | 1.45 (Day 3 02:00:30) | 10802 | 109 | 66 | 0 | b294e5c6dcb138eb |
| 30000 | Dense | 32538 | 15035 | 2923 | 12830 | 23.30 | 2 | 6.54 | 13217 | 4742/950549/2295386 | 17.94 (Day 3 15:15:50) | 32433 | 349 | 211 | 0 | a59d7b1923966c3d |
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 134075091 | 153/2594/7292 | 0.04 (Day 2 06:00:00) | 90 | 1 | 4 | 0 | dfd44b0f109f278a |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.03 | 2 | 0.01 | 12023479 | 301/4162/10989 | 0.17 (Day 3 04:09:24) | 1088 | 12 | 10 | 0 | 2ccf16790fc0dd49 |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 1.78 | 2 | 0.48 | 181107 | 2132/81220/198707 | 2.57 (Day 3 04:26:39) | 10802 | 124 | 66 | 0 | b294e5c6dcb138eb |
| 30000 | Dense | 32538 | 15035 | 2923 | 12830 | 22.72 | 2 | 6.89 | 12547 | 4954/962238/2373608 | 17.84 (Day 3 15:15:50) | 32433 | 386 | 211 | 0 | a59d7b1923966c3d |
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 139308552 | 155/2683/7137 | 0.01 (Day 2 06:23:16) | 90 | 1 | 4 | 0 | dfd44b0f109f278a |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.03 | 2 | 0.01 | 7142384 | 368/5178/12617 | 2.07 (Day 3 10:25:03) | 1088 | 19 | 10 | 0 | 2ccf16790fc0dd49 |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 1.73 | 2 | 0.40 | 216485 | 1784/68073/158530 | 1.61 (Day 3 02:00:30) | 10802 | 120 | 66 | 0 | b294e5c6dcb138eb |
| 30000 | Dense | 32538 | 15035 | 2923 | 12830 | 22.88 | 2 | 6.71 | 12874 | 4870/962209/2333184 | 53.27 (Day 3 10:21:38) | 32433 | 334 | 211 | 0 | a59d7b1923966c3d |

## What changed and why

- 10k: day wall 0.37 to 0.48 s, max tick 1.5 to 1.6 ms at 02:00:30 (one run 2.6 ms at 04:26). 30k: day
  wall 6.5 to 6.9 s, max tick about 18 ms at the 15:15 school pick-up. Save size and memory are unchanged.
  These are the Section 5 numbers within this container's noise.
- One run had a 53 ms tick at 30k (Day 3 10:21:38) and a 2.1 ms tick at 1k (Day 3 10:25:03). The same
  ticks took far less in the other two runs, with identical hashes, so the work is the same: that run
  was interrupted by the machine, not slowed by the sim.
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
