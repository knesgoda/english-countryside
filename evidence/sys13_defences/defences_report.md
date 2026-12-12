# Section 29: flood defences (t09-flood-defences v1)

Build: ec_headless 0.1.0 (cc28b37, release, linux x86_64). Wall time: 422.27ms.

SYS-13 part 4, T-09 part 6: "manage or mitigate with drainage and flood defenses". Flood walls and banks drawn on the ground hold a brook back to their top (or to the ground at an open end, where the water goes round); flood guards keep shallow water out of a ground floor. Run it: `cargo run --release -p ec_headless -- defences`.

## Checks: 13 of 13

- **PASS** Prices follow the Environment Agency's unit costs, in 2026 money: 2010 prices brought to 2026 by the CPI (x1.592): a wall under 1.2 m £1,419 a metre in 2010 = £225,865.44 for 100 m; 1.2 to 2.1 m £2,905 = £462,395.41; a bank £188 a m³ for its first 500 m³, £94 for the next 4,500: 1.0 m high, 100 m long holds 600 m³ = £164,584.12 (a 2 m bank holds 18 m³ a metre, the guide's average); taken band by band, a longer bank never costs less (checked 5 m to 2 km at four heights); flood guards £1,960 a home in 2008 = £3,292.89 now
- **PASS** Defences stand on the ground, clear of the brook, buildings and fields: across the brook: "would cross Hazel Brook"; a bank on the bank top by the shop: "too close to Hazel Brook: a flood bank 1.00 m high needs 5.00 m clear of the water's edge"; a wall through the shop: "would run through Village shop 3"; a wall up on the plain: "too far from any brook to hold its water back (up on the plain)"; a wall 2.5 m high: "a flood wall stands 0.30 m to 2.10 m high"; the wall on the bank top, tied in: Flood wall 1, 159 m, 1.00 m high built; holds Hazel Brook to 1.60 m above its bed; flood gates where it crosses Footpath 3, Road 3, Service lane 4; a cottage on the wall: "would stand on Flood wall 1"; a bank through the field: "would run through Long Meadow"
- **PASS** Built as public works: the parish pays, or it is refused before anything is built: Flood wall 1, 159 m, 1.00 m high: £360,932.97. Management with £16,708.71 in the parish account: "the parish cannot afford it: Flood wall 1, 159 m, 1.00 m high costs £360,932.97 and the parish has £16,708.71"; nothing built, nothing paid. With the county's start-up grant (£3,016,708.71): built, the parish paid £360,932.97. Creative: the subsidy paid £360,932.97. Works off: built free
- **PASS** Behind a wall tied into the valley side, Water Lane stays dry through the storm: Without it the storm (Hazel Brook to 0.88 m) stood 28 cm deep at the lane's buildings and flooded 5: Village shop 3 in at Winter day 1, year 1, 10:30 (13 cm over the floor); Joiner's workshop 1 in at Winter day 1, year 1, 11:00 (12 cm over the floor); Cottage 7 in at Winter day 1, year 1, 11:30 (11 cm over the floor); Terrace pair 17, left house in at Winter day 1, year 1, 11:30 (11 cm over the floor); Terrace pair 17, right house in at Winter day 1, year 1, 11:30 (11 cm over the floor). Flood wall 1, 159 m, 1.00 m high built; holds Hazel Brook to 1.60 m above its bed; flood gates where it crosses Footpath 3, Road 3, Service lane 4. With it the brook rose the same and stood against the wall up to 28 cm deep; no water on the ground at any of the lane's buildings, nothing flooded
- **PASS** Water Lane stays open behind the wall; the ford outside it still closes: Water Lane (the road) closed for 53 half hours without the wall, none with it; the village street through the ford, on the brook's side of the wall, closed for 279 half hours either way (279 without)
- **PASS** A wall that stops short on the meadow holds nothing once the water is round its ends: The same wall along the bank only, its ends on the meadow: its top stands at 1.60 m but its ends on ground at 0.60 m, so it holds the brook to 0.60 m. "Flood wall 1, 93 m, 1.00 m high built; holds Hazel Brook to 0.60 m above its bed (water goes round its open ends at 0.60 m: tie them into higher ground to hold it to its top, 1.60 m); flood gates where it crosses Road 3, Service lane 4". The brook came round its end at Winter day 1, year 1, 07:30 and 5 places flooded, as without it
- **PASS** A bigger storm comes over a low wall: the land behind floods later, drains as the brook falls, and nothing is left standing: 120 hours of heavy rain took Hazel Brook to 0.99 m. A wall 0.30 m high holds it to 0.90 m: the brook came over from Winter day 2, year 1, 19:00 to Winter day 6, year 1, 05:00 (at most 9 cm over) and 5 places flooded behind it, the first at Winter day 2, year 1, 19:00 (with no wall: Winter day 1, year 1, 10:30), the water out by Winter day 6, year 1, 05:00 (with no wall: still in at the end of the watch). Whenever the brook stood below the wall's top no water stood behind it; at the end the brook was 0.80 m deep and the ground behind the wall dry (20 cm at the lane's buildings with no wall)
- **PASS** Flood guards keep shallow water out of the lane's ground floors: Door guards and airbrick covers on all 7 ground floors of Water Lane (£23,050.23 in all, £3,292.89 each, paid by the Creative subsidy): the same 28 cm of water stood against the walls and none got in (the guards keep out 0.60 m; deeper, water comes over them: tests/defences.rs). flood guards fitted to Cottage 7 (1 door and airbricks): they keep out water to 0.60 m against the walls; public works £3,292.89 (Creative: paid by the subsidy)
- **PASS** A flood bank keeps a spring flood off a field of wheat: Long Meadow (wheat, 0.95 ha, its west end on the meadow) through T-09's spring flood (Hazel Brook to 0.80 m): with no bank 11 of its 10 m squares drowned (0.11 ha lost); behind Flood bank 1, 188 m, 0.60 m high, 541 m³ of earth (£155,822.26, holds the brook to 1.24 m) none, the water held back up to 15 cm deep
- **PASS** The village panel says what each defence holds and what it is doing: At the storm's peak: "Flood wall 1, 159 m, 1.00 m high: holds Hazel Brook to 1.60 m; holding back 28 cm of water"
- **PASS** Same storm, same result; a run split by a save mid-storm gives the same: Saved at Winter day 3, year 1, 12:00 with the brook over the low wall's top: the defences chunk holds the walls, their reaches and the overtopping; three runs end with hash c5c691bdcd26f34e
- **PASS** No defences, nothing saved: every earlier world is unchanged: A world with no defence and no flood guards saves no defences chunk and runs as before (every earlier report's hashes are checked against the main branch)
- **PASS** Invariants hold: No violations at the end of any run (people, money, stock, flooding and defence records)

## Prices (2026 money)

| What | Price |
|---|---|
| flood wall, 1.0 m high, 100 m | £225,865.44 |
| flood wall, 1.5 m high, 100 m | £462,395.41 |
| flood bank, 1.0 m high, 100 m (600 m³) | £164,584.12 |
| flood bank, 2.0 m high, 100 m (1800 m³) | £344,130.43 |
| flood guards, one ground floor | £3,292.89 |

## Water Lane's storms

| Run | Brook's peak | Deepest at the lane's buildings | Places flooded | Water Lane closed (half hours) | Ford closed (half hours) |
|---|---|---|---|---|---|
| no defence | 0.88 m | 28 cm | 5 | 53 | 279 |
| wall 1.0 m, tied in | 0.88 m | 0 mm | 0 | 0 | 279 |
| wall 1.0 m, stopping short | 0.88 m | 28 cm | 5 | 53 | 279 |
| flood guards | 0.88 m | 28 cm | 0 | 53 | 279 |
| no defence, 120 h storm | 0.99 m | 39 cm | 5 | 262 | 279 |
| wall 0.3 m, tied in, 120 h storm | 0.99 m | 39 cm | 5 | 164 | 279 |

State hash (low wall, big storm): c5c691bdcd26f34e
