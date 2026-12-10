# Benchmark ladder on the reference Mac (G0)

Apple M5, 10 CPU / 10 GPU, 16 GB. Build ec_headless 0.1.0 (8a72325, release, macos aarch64), 2026-12-10.
Fresh clone of g0/blank-start. `cargo test --release`: 27 passed, 0 failed. Acceptance: 23/23 PASS.
Raw files on the Mac: EnglishCountryside-g0/out/mac/bench_ladder_1796944667.txt and bench_ladder_1796944672.txt.
Every rung's final hash matches the Linux cloud container run of the same commit.

| target | mix | residents | households | buildings | edges | build+fill s | fill days | day wall s | sim s per wall s | busy tick p50/p95/p99 ns | max tick ms | save KB | save+load ms | RSS MB | invariants | hash |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 100 | Village | 104 | 38 | 25 | 103 | 0.00 | 1 | 0.00 | 562562263 | 291/1084/1875 | 0.01 | 41 | 0 | 4 | 0 | 95e9a4f76ad6b50b |
| 1000 | Dense | 997 | 502 | 94 | 435 | 0.01 | 2 | 0.00 | 34724943 | 292/3333/11750 | 0.25 | 405 | 2 | 8 | 0 | e74a9ee385a01cf4 |
| 10000 | Dense | 10049 | 5004 | 930 | 4153 | 0.59 | 2 | 0.11 | 812898 | 292/27542/75667 | 17.80 | 4233 | 23 | 40 | 0 | 8f348f33fe5b6041 |
| 30000 | Dense | 29970 | 15002 | 2787 | 12476 | 4.15 | 2 | 0.61 | 142464 | 458/2416/299625 | 86.33 | 13000 | 72 | 99 | 0 | 8849f00bf5db1f75 |

The 30000 row is a separate run. Max tick is the midnight day-planning tick (all residents plan at once).
ec_game release build on the Mac: 2 m 41 s.
