# Benchmark ladder after the villagers' lifecycle (cloud container, not Mac numbers)

Three consecutive runs on 2026-12-11, release build of the code in commit e554cf5 (the runs were taken on
the working tree just before that commit, so the build line says 5b3a893), same machine, nothing else
running. Hashes identical in every run. Each rung is timed on its third simulated day, which now includes
the nightly lifecycle round: birthdays, deaths and births at 02:00:00, then new couples, leaving home,
homes for those waiting and carers at 02:00:30. The "max tick" column now says when the worst tick was.

Before the lifecycle (SYS-09, same container, see ladder_sys09.md): 10k day wall 0.34 to 0.41 s, max tick
1.1 to 1.3 ms; 30k day wall 6.4 to 7.0 s, max tick 12 to 18 ms (the 15:15 school pick-up).

| target | mix | residents | households | buildings | edges | build+fill s | fill days | day wall s | sim s per wall s | busy tick p50/p95/p99 ns | max tick ms (at) | save KB | save+load ms | RSS MB | invariants | hash |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 134707012 | 152/2692/6900 | 0.03 (Day 2 19:32:00) | 90 | 1 | 4 | 0 | 4828a0decf5b4f3c |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.03 | 2 | 0.01 | 10909237 | 339/4596/11416 | 0.08 (Day 3 20:00:00) | 1088 | 11 | 10 | 0 | 454a95bdd6f8976f |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 1.55 | 2 | 0.35 | 245103 | 1752/55963/147868 | 1.62 (Day 3 02:00:30) | 10802 | 125 | 66 | 0 | d037dc3c77fd77bf |
| 30000 | Dense | 32538 | 15035 | 2923 | 12830 | 23.64 | 2 | 6.78 | 12752 | 5126/980230/2348252 | 14.80 (Day 3 15:15:50) | 32433 | 425 | 210 | 0 | 0ff26583b8f194f5 |
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 86887788 | 214/3798/10665 | 0.10 (Day 2 07:59:06) | 90 | 2 | 4 | 0 | 4828a0decf5b4f3c |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.04 | 2 | 0.01 | 7024174 | 498/7480/17235 | 0.10 (Day 3 15:20:00) | 1088 | 16 | 10 | 0 | 454a95bdd6f8976f |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 1.83 | 2 | 0.38 | 225877 | 1824/58228/153325 | 1.62 (Day 3 02:00:30) | 10802 | 119 | 66 | 0 | d037dc3c77fd77bf |
| 30000 | Dense | 32538 | 15035 | 2923 | 12830 | 23.47 | 2 | 7.25 | 11925 | 5473/1051023/2571910 | 18.07 (Day 3 15:15:50) | 32433 | 426 | 210 | 0 | 0ff26583b8f194f5 |
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 131166057 | 152/2574/6663 | 0.05 (Day 2 04:00:00) | 90 | 1 | 4 | 0 | 4828a0decf5b4f3c |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.03 | 2 | 0.01 | 9431150 | 376/5654/13361 | 0.10 (Day 3 19:30:00) | 1088 | 13 | 10 | 0 | 454a95bdd6f8976f |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 1.59 | 2 | 0.37 | 233399 | 1877/58487/153469 | 1.71 (Day 3 02:00:30) | 10802 | 136 | 66 | 0 | d037dc3c77fd77bf |
| 30000 | Dense | 32538 | 15035 | 2923 | 12830 | 23.49 | 2 | 6.31 | 13691 | 4775/887685/2126062 | 15.57 (Day 3 15:15:50) | 32433 | 422 | 210 | 0 | 0ff26583b8f194f5 |

## What changed and why

- 10k: day wall 0.35 to 0.38 s, max tick 1.6 to 1.7 ms, now at 02:00:30. 30k: day wall 6.3 to 7.3 s, max tick
  15 to 18 ms, still the 15:15 school pick-up. Save size and memory are unchanged at both rungs.
- The first ladder run with the lifecycle (before the fixes below) had the 02:00 round as the worst 10k
  tick (5.3 to 5.6 ms), and the worst 30k tick rose to 25 ms. With the round split in two (fix 5) but
  before fixes 1 and 2, the second half was still the worst 30k tick (18 ms at 02:00:30): part of it grew
  faster than the population. Fixed:
  1. Each new single who goes courting looked through every single in town for the closest in age. At
     30k that is about 50 people a night each looking through about 12,000. Singles are now grouped by age
     and the search looks outwards from the same age, with the same choice as before.
  2. Each person waiting for a home recounted the empty homes (every household and every place), and
     everyone of leaving-home age was checked against the whole waiting list. The empty homes are now
     counted once a night and again only after someone moves; the waiting list is looked up once.
  3. Birthdays were drawn from each resident's seeded stream every night. They are now worked out once
     per resident and kept (derived, never saved).
  4. Every couple was examined before the year's draw for a baby. The draw now comes first, so most
     couples are ruled out at once (same draw, same result).
  5. The round is split in two ticks, 30 s apart, so no single tick carries all of it.
- Fixes 1 to 4 leave every result unchanged (the ladder hashes are the same with and without them). Fix 5 moves the second
  half of the round by 30 s, which changes the hashes of worlds with the lifecycle on (not the frozen G0
  fixture: 9dbdd319df11ba21, 23 of 23).
- What is left at 02:00:30 in the 10k town is mostly real work: six or seven couples a night move in
  together, each walking to their new home on a planned route.
