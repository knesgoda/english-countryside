# Benchmark ladder with timed stairs (cloud container, not Mac numbers)

Release build on 2026-12-11, branch `g1/prep` (Section 11, uncommitted work on top of 2af9ec7). Three
runs: the first with the 30k rung, then two more of the smaller rungs. Hashes are the same in every run.

Hashes changed at every rung against Section 10, as expected: stairs now take 10 s a storey (13 m of
level walking), so every walk to or from an upstairs home takes longer, and the village shop now has a
stair (two more edges in the 100 rung). Wall times are within the run-to-run spread this container has
shown before (Section 10's 10k day: 0.55 to 0.70 s; 30k day in Sections 7 and 8: 6.6 to 7.4 s).

```
build: ec_headless 0.1.0 (2af9ec7, release, linux x86_64)
host_os: linux x86_64
Each rung: blank map -> town_commands (BuildRoad/PlaceBuilding) -> newcomers until every home is taken -> 1 simulated day timed.
```

| target | mix | residents | households | buildings | edges | build+fill s | fill days | day wall s | sim s per wall s | busy tick p50/p95/p99 ns | max tick ms (at) | save KB | save+load ms | RSS MB | invariants | hash |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 100 | Village | 97 | 39 | 26 | 109 | 0.00 | 1 | 0.00 | 128211787 | 176/2769/7378 | 0.01 (Day 2 06:23:16) | 90 | 1 | 5 | 0 | e8f1aac8c4c0c04d |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.03 | 2 | 0.01 | 10406384 | 372/4893/12849 | 0.07 (Day 3 15:20:00) | 1090 | 12 | 11 | 0 | 336a700dc7e33f69 |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 2.04 | 2 | 0.54 | 159821 | 2159/96376/226449 | 2.31 (Day 3 19:51:00) | 10790 | 161 | 79 | 0 | 4cce8ccf13608515 |
| 30000 | Dense | 32538 | 15035 | 2923 | 12830 | 26.40 | 2 | 7.50 | 11520 | 5479/1033278/2959132 | 19.94 (Day 3 15:15:50) | 32582 | 406 | 213 | 0 | f054e89557d4455b |

```
build: ec_headless 0.1.0 (2af9ec7, release, linux x86_64)
host_os: linux x86_64
Each rung: blank map -> town_commands (BuildRoad/PlaceBuilding) -> newcomers until every home is taken -> 1 simulated day timed.
```

| target | mix | residents | households | buildings | edges | build+fill s | fill days | day wall s | sim s per wall s | busy tick p50/p95/p99 ns | max tick ms (at) | save KB | save+load ms | RSS MB | invariants | hash |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 100 | Village | 97 | 39 | 26 | 109 | 0.00 | 1 | 0.00 | 123776206 | 160/2859/8124 | 0.03 (Day 2 11:20:00) | 90 | 1 | 5 | 0 | e8f1aac8c4c0c04d |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.03 | 2 | 0.01 | 9815935 | 388/5259/13497 | 0.09 (Day 3 21:53:00) | 1090 | 12 | 11 | 0 | 336a700dc7e33f69 |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 2.04 | 2 | 0.44 | 198338 | 1997/73558/181765 | 1.72 (Day 3 02:00:30) | 10790 | 124 | 79 | 0 | 4cce8ccf13608515 |

```
build: ec_headless 0.1.0 (2af9ec7, release, linux x86_64)
host_os: linux x86_64
Each rung: blank map -> town_commands (BuildRoad/PlaceBuilding) -> newcomers until every home is taken -> 1 simulated day timed.
```

| target | mix | residents | households | buildings | edges | build+fill s | fill days | day wall s | sim s per wall s | busy tick p50/p95/p99 ns | max tick ms (at) | save KB | save+load ms | RSS MB | invariants | hash |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 100 | Village | 97 | 39 | 26 | 109 | 0.00 | 1 | 0.00 | 88160746 | 231/4133/10901 | 0.03 (Day 2 07:59:17) | 90 | 2 | 5 | 0 | e8f1aac8c4c0c04d |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.04 | 2 | 0.01 | 6859008 | 540/7508/18830 | 0.13 (Day 3 15:20:00) | 1090 | 16 | 11 | 0 | 336a700dc7e33f69 |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 2.11 | 2 | 0.54 | 160952 | 2189/93425/235991 | 2.85 (Day 3 09:31:35) | 10790 | 145 | 79 | 0 | 4cce8ccf13608515 |

