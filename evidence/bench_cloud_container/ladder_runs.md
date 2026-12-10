# Benchmark ladder
build: ec_headless 0.1.0 (6410fa6, release, linux x86_64)
host_os: linux x86_64
Each rung: blank map -> town_commands (BuildRoad/PlaceBuilding) -> newcomers until every home is taken -> 1 simulated day timed.
RSS is the whole process after the rung (rungs run in order in one process).

| target | mix | residents | households | buildings | edges | build+fill s | fill days | day wall s | sim s per wall s | busy tick p50/p95/p99 ns | max tick ms | save KB | save+load ms | RSS MB | invariants | hash |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 100 | Village | 104 | 38 | 25 | 103 | 0.00 | 1 | 0.00 | 320918779 | 419/1785/3642 | 0.02 | 41 | 1 | 3 | 0 | 95e9a4f76ad6b50b |
| 1000 | Dense | 997 | 502 | 94 | 435 | 0.02 | 2 | 0.01 | 15248909 | 483/7361/27308 | 0.66 | 405 | 4 | 5 | 0 | e74a9ee385a01cf4 |
# Benchmark ladder
build: ec_headless 0.1.0 (6410fa6, release, linux x86_64)
host_os: linux x86_64
Each rung: blank map -> town_commands (BuildRoad/PlaceBuilding) -> newcomers until every home is taken -> 1 simulated day timed.
RSS is the whole process after the rung (rungs run in order in one process).

| target | mix | residents | households | buildings | edges | build+fill s | fill days | day wall s | sim s per wall s | busy tick p50/p95/p99 ns | max tick ms | save KB | save+load ms | RSS MB | invariants | hash |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10000 | Dense | 10049 | 5004 | 930 | 4153 | 1.44 | 2 | 0.34 | 251518 | 1046/75672/276351 | 43.74 | 4233 | 41 | 24 | 0 | 8f348f33fe5b6041 |
| 30000 | Dense | 29970 | 15002 | 2787 | 12476 | 11.69 | 2 | 1.48 | 58575 | 1237/9119/626957 | 224.44 | 13000 | 124 | 68 | 0 | 8849f00bf5db1f75 |
# Benchmark ladder
build: ec_headless 0.1.0 (6410fa6, release, linux x86_64)
host_os: linux x86_64
Each rung: blank map -> town_commands (BuildRoad/PlaceBuilding) -> newcomers until every home is taken -> 1 simulated day timed.
RSS is the whole process after the rung (rungs run in order in one process).

| target | mix | residents | households | buildings | edges | build+fill s | fill days | day wall s | sim s per wall s | busy tick p50/p95/p99 ns | max tick ms | save KB | save+load ms | RSS MB | invariants | hash |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1000 | Dense | 997 | 502 | 94 | 435 | 0.02 | 2 | 0.01 | 13472566 | 540/9148/39065 | 0.69 | 405 | 4 | 5 | 0 | e74a9ee385a01cf4 |
