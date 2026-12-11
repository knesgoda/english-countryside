# Benchmark ladder after SYS-09 (cloud container, not Mac numbers)

Three consecutive runs on 2026-12-11 (after the PR #4 review fixes), release build, same machine, nothing else running. Hashes identical in every run.
The test towns now include carriers' yards (village mix: one every 40 plots; dense mix: one every 24), so shops
restock through real carters and carts. Each rung is timed on its third simulated day, which includes the 06:00
consignments, the carters' morning runs and the 20:00 stock review.

Before SYS-09 (SYS-08, same container): 10k day wall 0.19 to 0.25 s, max tick 0.85 to 1.34 ms; 30k day wall 4.6 to
5.2 s, max tick 10 to 16 ms (see ladder_sys08.md).

| target | mix | residents | households | buildings | edges | build+fill s | fill days | day wall s | sim s per wall s | busy tick p50/p95/p99 ns | max tick ms | save KB | save+load ms | RSS MB | invariants | hash |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 86736712 | 236/4357/12697 | 0.03 | 90 | 2 | 4 | 0 | ec6c9ff47989ae9c |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.04 | 2 | 0.01 | 6094018 | 567/8597/21708 | 0.11 | 1088 | 17 | 10 | 0 | 1f31c073820d051e |
| 10000 | Dense | 10892 | 5004 | 975 | 4292 | 2.19 | 2 | 0.41 | 213017 | 2041/64710/165016 | 1.26 | 10787 | 137 | 78 | 0 | c871f6e11d3f74c0 |
| 30000 | Dense | 32472 | 15004 | 2923 | 12830 | 23.96 | 2 | 6.68 | 12937 | 5027/948749/2300066 | 15.49 | 32341 | 447 | 210 | 0 | b364da6f9d3f9306 |
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 148658716 | 136/2519/6495 | 0.02 | 90 | 1 | 4 | 0 | ec6c9ff47989ae9c |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.03 | 2 | 0.01 | 10249389 | 365/5145/12809 | 0.09 | 1088 | 12 | 10 | 0 | 1f31c073820d051e |
| 10000 | Dense | 10892 | 5004 | 975 | 4292 | 1.90 | 2 | 0.34 | 252929 | 1672/54766/139812 | 1.11 | 10787 | 119 | 78 | 0 | c871f6e11d3f74c0 |
| 30000 | Dense | 32472 | 15004 | 2923 | 12830 | 24.58 | 2 | 6.40 | 13508 | 4776/924203/2262156 | 12.23 | 32341 | 495 | 210 | 0 | b364da6f9d3f9306 |
| 100 | Village | 97 | 39 | 26 | 107 | 0.00 | 1 | 0.00 | 145833861 | 147/2516/6238 | 0.01 | 90 | 1 | 4 | 0 | ec6c9ff47989ae9c |
| 1000 | Dense | 1082 | 502 | 98 | 442 | 0.02 | 2 | 0.01 | 12230490 | 300/4220/10479 | 0.06 | 1088 | 10 | 10 | 0 | 1f31c073820d051e |
| 10000 | Dense | 10892 | 5004 | 975 | 4292 | 1.63 | 2 | 0.36 | 241871 | 1809/56534/147243 | 1.20 | 10787 | 126 | 78 | 0 | c871f6e11d3f74c0 |
| 30000 | Dense | 32472 | 15004 | 2923 | 12830 | 23.76 | 2 | 7.04 | 12273 | 6019/1008790/2415253 | 18.43 | 32341 | 382 | 210 | 0 | b364da6f9d3f9306 |

## What changed and why

- 10k: day wall 0.34 to 0.41 s, max tick 1.1 to 1.3 ms. 30k: day wall 6.4 to 7.0 s, max tick 12 to 18 ms. The worst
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
