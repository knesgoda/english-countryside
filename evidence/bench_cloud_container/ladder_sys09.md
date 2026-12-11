# Benchmark ladder after SYS-09 (cloud container, not Mac numbers)

Three consecutive runs on 2026-12-11, release build, same machine, nothing else running. Hashes identical in every run.
The test towns now include carriers' yards (village mix: one every 40 plots; dense mix: one every 24), so shops
restock through real carters and carts. Each rung is timed on its third simulated day, which includes the 06:00
consignments, the carters' morning runs and the 20:00 stock review.

Before SYS-09 (SYS-08, same container): 10k day wall 0.19 to 0.25 s, max tick 0.85 to 1.34 ms; 30k day wall 4.6 to
5.2 s, max tick 10 to 16 ms (see ladder_sys08.md).

| target | mix | residents | households | buildings | edges | build+fill s | fill days | day wall s | sim s per wall s | busy tick p50/p95/p99 ns | max tick ms | save KB | save+load ms | RSS MB | invariants | hash |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 140360681 | 144/2609/6441 | 0.03 | 90 | 1 | 4 | 0 | 9be4cf27d8772578 |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.03 | 2 | 0.01 | 11108578 | 333/4590/11443 | 0.08 | 1087 | 11 | 10 | 0 | 8de452760c65a2e3 |
| 10000 | Dense | 10892 | 5004 | 975 | 4292 | 1.85 | 2 | 0.32 | 266975 | 1592/49926/131849 | 2.31 | 10783 | 117 | 65 | 0 | dae30eadbabf9c68 |
| 30000 | Dense | 32472 | 15004 | 2923 | 12830 | 23.73 | 2 | 6.35 | 13597 | 4915/862534/2177643 | 15.71 | 32327 | 368 | 209 | 0 | a7e30904f0a43ef0 |
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 96398662 | 180/4088/10649 | 0.03 | 90 | 1 | 4 | 0 | 9be4cf27d8772578 |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.04 | 2 | 0.01 | 7486631 | 456/7687/19104 | 0.09 | 1087 | 15 | 10 | 0 | 8de452760c65a2e3 |
| 10000 | Dense | 10892 | 5004 | 975 | 4292 | 1.85 | 2 | 0.36 | 241068 | 1774/57555/149075 | 1.20 | 10783 | 123 | 65 | 0 | dae30eadbabf9c68 |
| 30000 | Dense | 32472 | 15004 | 2923 | 12830 | 24.30 | 2 | 6.62 | 13044 | 4919/956156/2320745 | 17.98 | 32327 | 424 | 210 | 0 | a7e30904f0a43ef0 |
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 93151429 | 201/3836/11808 | 0.04 | 90 | 2 | 4 | 0 | 9be4cf27d8772578 |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.04 | 2 | 0.01 | 6917660 | 496/7636/18539 | 0.10 | 1087 | 16 | 10 | 0 | 8de452760c65a2e3 |
| 10000 | Dense | 10892 | 5004 | 975 | 4292 | 1.66 | 2 | 0.35 | 246512 | 1719/55838/145297 | 1.93 | 10783 | 128 | 65 | 0 | dae30eadbabf9c68 |
| 30000 | Dense | 32472 | 15004 | 2923 | 12830 | 22.41 | 2 | 6.58 | 13135 | 5242/942307/2285941 | 15.46 | 32327 | 420 | 209 | 0 | a7e30904f0a43ef0 |

## What changed and why

- 10k: day wall 0.32 to 0.36 s, max tick 1.2 to 2.3 ms. 30k: day wall 6.4 to 6.6 s, max tick 15.5 to 18 ms. The worst
  30k tick is still the 15:15 school pick-up (many arrivals in one second), as before SYS-09.
- The extra day wall is real work: carts moving (308 crates fetched on the timed day at 10k, roughly three times that
  at 30k) and more shopping trips now
  that shops stay stocked.
- Three hotspots were found and fixed while adding yards to the ladder:
  1. A crate waiting for a busy handcart re-checked two full routes every 5 minutes, and every cart return re-checked
     every waiting crate in town. The first ladder run with yards did not finish the 10k rung in 10 minutes. Crates
     now check the cheap things first (is the cart in, is the carter there) and are woken by their own cart's return
     or their carter's arrival.
  2. Each household's "week of essentials" rebuilt the whole building catalogue to look up its home's size. The 20:00
     tick at 10k went from 6.3 ms to 0.75 ms once the catalogue is built once.
  3. Every crate for a yard was re-checked at 06:35. At 30k that one tick took 22 ms. Carters' arrivals now wake their
     own yard's crates, which spreads the work across the morning.
- The frozen G0 acceptance fixture is unchanged (hash 9dbdd319df11ba21).
