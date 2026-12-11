# Benchmark ladder with bodies, contact checks and dogs (cloud container, not Mac numbers)

Release builds on 2026-12-11, same machine. The branch build is `sys27/contact` (uncommitted work on top of
bcf9516); main is bcf9516 (Section 9). This container was noticeably slower and noisier tonight than when
the Section 9 numbers were taken (main itself ran the 10k day in 0.50 to 0.61 s, against 0.38 to 0.56 s
then), so the wall times below only compare builds run in the same hour. Instruction counts (callgrind) do
not depend on the machine's load and are the firmer comparison.

Ladder hashes changed at every rung, as expected: the ladder towns have the lifecycle on, so one household
in four that moves in brings a dog, and dogs are saved and hashed. With the dog chance set to 0 the hashes
match main. No car drives in the ladder towns, so walks are not laid out on the pavements and no contact
checks run; that work is measured by the ten-year town below and by T-31.

## The branch, three runs of the default ladder

| target | mix | residents | households | buildings | edges | build+fill s | fill days | day wall s | sim s per wall s | busy tick p50/p95/p99 ns | max tick ms (at) | save KB | save+load ms | RSS MB | invariants | hash |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 105680188 | 170/3274/9419 | 0.03 (Day 2 15:30:51) | 90 | 1 | 5 | 0 | 904307db32cb6834 |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.04 | 2 | 0.01 | 7639330 | 461/6086/15882 | 0.20 (Day 3 22:11:46) | 1091 | 14 | 11 | 0 | 4cfc9e4b51699916 |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 2.29 | 2 | 0.55 | 156036 | 2425/92919/202943 | 2.76 (Day 3 04:00:08) | 10829 | 154 | 79 | 0 | 1e5b75c9442bc561 |
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 84407065 | 126/3005/8999 | 0.31 (Day 2 10:01:00) | 90 | 2 | 5 | 0 | 904307db32cb6834 |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.03 | 2 | 0.01 | 10128736 | 400/5001/12065 | 0.07 (Day 3 15:20:00) | 1091 | 12 | 11 | 0 | 4cfc9e4b51699916 |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 2.17 | 2 | 0.56 | 155036 | 2461/93119/213365 | 2.33 (Day 3 02:00:30) | 10829 | 160 | 79 | 0 | 1e5b75c9442bc561 |
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 105806110 | 163/3617/9284 | 0.03 (Day 2 19:48:00) | 90 | 1 | 5 | 0 | 904307db32cb6834 |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.04 | 2 | 0.01 | 7960522 | 454/7502/17409 | 0.09 (Day 3 15:20:00) | 1091 | 15 | 11 | 0 | 4cfc9e4b51699916 |
| 10000 | Dense | 10910 | 5012 | 975 | 4292 | 3.00 | 2 | 0.70 | 123748 | 2746/129582/300717 | 3.00 (Day 3 19:51:00) | 10829 | 145 | 79 | 0 | 1e5b75c9442bc561 |

## Against main, same hour

The 10k and 30k rungs, main then branch, three times each:

| build | 10k day wall s | 10k max tick ms | 30k day wall s | 30k busy tick p50 ns | 30k max tick ms | 10k / 30k RSS MB |
|---|---|---|---|---|---|---|
| main | 0.51, 0.55, 0.50 | 1.61, 1.81, 2.36 | 7.37, 7.76, 7.83 | 5243, 5417, 5949 | 29.60, 19.68, 16.15 | 79 / 212 |
| sys27/contact | 0.59, 0.45, 0.56 | 3.19, 1.69, 2.40 | 7.73, 8.28, 8.85 | 5799, 6729, 6447 | 21.76, 19.23, 22.02 | 67 / 213 |

Instructions for the whole 10k ladder run (build, fill and three days), callgrind: main 17.26 billion,
branch 17.36 billion (0.6% more). The first branch runs had a 30k typical tick of 9 to 10 microseconds
against main's 5 to 6, because finding a person's dog looked through every dog in town on every arrival
home; dogs are now looked up by household, which put it back within noise of main.

## With traffic: the ten-year town (`ec_headless life`)

The ten-year town has cars and the county bus, so every walk there is laid out on the pavements (which
side of each street, where to cross) and checked against vehicles. Instructions for the whole run,
callgrind:

| build | instructions | of which laying out walks |
|---|---|---|
| main (Section 9) | 31.98 billion | - |
| branch, first version | 47.06 billion (+47%) | 14.68 billion (444,334 layouts) |
| branch, layouts remembered per route | 33.21 billion (+3.8%) | 1.15 billion |

A walk's layout depends only on its route, the roads and the junctions, so it is remembered per route
and forgotten whenever a command is applied or the junctions are refreshed. Every report line, hash and
save is identical with and without it, and debug builds check every remembered layout against a fresh
one (the T-30, T-31, contact, crossings, folk and ten-year tests all ran that way).
