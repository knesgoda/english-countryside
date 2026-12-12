# T-19: simulation QA (g2-t19-simulation-qa v1)

Build: ec_headless 0.1.0 (d1e1106, release, linux x86_64). Wall time: 4.22s.

T-19 (G2; SYS-09, SYS-12, SYS-14, SYS-25): "Run multi-seed, long-run economy, population and farm simulations within calibrated ranges. Run the full-year managed hamlet through winter and a freight interruption. Verify the capped size, essential service recovery and ordinary ledger funding. From a blank map, trace the first occupants, delivered stock and local purchase, including a blocked case with an actionable reason." O-11: the recovery window is measured. Run it: `cargo run --release -p ec_headless -- t19`.

## Checks: 26 of 26

- **PASS** blank map: newcomers turned away while there are no homes, saying so: "no empty homes"
- **PASS** blank map: homes no one can reach turn newcomers away with an actionable reason: "2 empty home(s), but none can be reached on foot from the main road"; households 0
- **PASS** blank map: a shop with no cart way to its goods-in is built with a warning, and the lane clears it: shop: "built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £2,430,184.40)"; lane: "built Service lane 2: 18 m; public works £6,552 from the parish (parish now £2,414,896.40)"
- **PASS** blank map: the first household walks in from the regional road: Day 1 08:01:00 Day 1 08:00:00 HH-0000 (4) arrived from the region, moving in to Cottage 1
- **PASS** blank map: first occupants, then a shop worker, then a crate on the shelves, then a sale from them: arrived Day 1 08:01:00; staff Day 1 08:09:00; crate Day 2 06:32:16; sale Day 2 06:54:29
- **PASS** blank map: the books balance: 6 households, 16 people; 0 invariant violations
- **PASS** hamlet: every system on, gritting route, bus stop and farm set up: 
- **PASS** hamlet: the capped size holds all year (never above the cap, full at the end): cap 40; most at any hour 40; at the end 40 households, 106 people
- **PASS** hamlet: winter comes, and the parish grits its roads: 2 of 7 winter days with frost; 5 gritting runs, £139.45 from the parish
- **PASS** freight: the burst main shuts the junction for two days: Road 2: Burst water main at the junction: Road 2 closed until Day 52 06:00; Road 2: Burst water main at the junction (day 2): Road 2 closed until Day 53 06:00
- **PASS** freight: no crate gets through while it is shut, and the held ones say why: 0 crates onto shelves while shut; reasons: "Route closed: Road 2 closed for burst water main at the junction until Day 52 06:00. No other cart route reaches The wider region."; "Route closed: Road 2 closed for burst water main at the junction (day 2) until Day 53 06:00. No other cart route reaches The wider region."
- **PASS** freight: deliveries resume within a day of reopening and the shelves recover within two: first crate 0 h 34 min after reopening; shelves back to 90% of the twin's 27 h after
- **PASS** services: school and work in the towns are back the first weekday after reopening: day 53: school 30 (twin 30), in the towns 38 (twin 39); day 54: school 30 (twin 30), in the towns 39 (twin 39)
- **PASS** services: no more hunger than the twin from a day after reopening: hungry person-days 0 (twin 0); empty-shelf visits while shut 57 (twin 6)
- **PASS** parish: its books replay from the ledger, and ordinary income pays the ordinary bills: £2,999,264.70 + in - out = £3,011,666.48; ordinary income £25,560 against £13,158.22 out; Management kept: true
- **PASS** hamlet: no invariant broken (checked every six hours): 
- **PASS** long runs: every hamlet set up: 0xec191001: cap 40; 0xec191002: cap 40; 0xec191003: cap 40; 0xec191004: cap 40
- **PASS** long runs: the capped size holds every year: 0xec191001: households 40..40 (cap 40), people 99 -> 119; 0xec191002: households 40..40 (cap 40), people 106 -> 111; 0xec191003: households 40..40 (cap 40), people 102 -> 111; 0xec191004: households 40..40 (cap 40), people 82 -> 94
- **PASS** long runs: deaths match the life table: 44 deaths against 33.843 expected from the residents' ages (within two standard deviations)
- **PASS** long runs: births match England and Wales's fertility since 2016: 59 births in 2083 person-years aged 15-44: 48.950 expected at 1.41 children per woman, 62.837 at 1.81 (implied rate 1.69)
- **PASS** long runs: unemployment averages within 1-10% after the first two years (ONS 4.6%): 0xec191001: 4.1%; 0xec191002: 4.8%; 0xec191003: 3.8%; 0xec191004: 3.6%
- **PASS** long runs: under 2 hungry person-days per 1,000 (UK: 5% of households went a whole day without food in a month): 0xec191001: 1.01 per 1,000 person-days; 0xec191002: 0.92 per 1,000 person-days; 0xec191003: 0.87 per 1,000 person-days; 0xec191004: 0.95 per 1,000 person-days
- **PASS** long runs: the parish's ordinary income covers its ordinary bills every year: 0xec191001: worst year £9,306.29; 0xec191002: worst year £6,949.48; 0xec191003: worst year £9,676.50; 0xec191004: worst year £10,353.05
- **PASS** long runs: wheat yields sit in Defra's range: 80 field-years, mean 8.05 t/ha (7-9), lowest 6.99, highest 8.50
- **PASS** long runs: no invariant broken: 
- **PASS** long runs: deterministic (one seed run twice): 10d161936c15d1b4 and 10d161936c15d1b4

## A blank map (seed 0xec190001)

Before anything is built, at 07:00: "no empty homes"

| What the player did | What the game said |
|---|---|
| Management, with the county's start-up grant | public works: Management; the parish pays, or the work waits; county start-up grant £3,000,000; parish account £3,000,000 |
| Newcomers on (up to 8 households) | newcomers welcome, up to 8 households |
| A street on its own, north of where the village will be | built Road 1: 200 m; public works £161,800 from the parish (parish now £2,838,200) |
| A cottage on it at x -150 | built Cottage 1; levy £14,163.84 paid to the parish by the builder (parish now £2,852,363.84) |
| A cottage on it at x -250 | built Cottage 2; levy £14,163.84 paid to the parish by the builder (parish now £2,866,527.68) |
| Street (300, 0) to (280, 0) | built Road 2: 20 m; public works £16,180 from the parish (parish now £2,850,347.68) |
| Street (280, 0) to (20, 0) | built Road 3: 260 m; public works £210,340 from the parish (parish now £2,640,007.68) |
| Street (20, 0) to (-150, 0) | built Road 4: 170 m; public works £137,530 from the parish (parish now £2,502,477.68) |
| Street (-150, 0) to (-150, 120) | built Road 5: 120 m; public works £97,080 from the parish (parish now £2,405,397.68) |
| A shop with a flat over it | built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £2,430,184.40) |
| A service lane behind the shop | built Service lane 1: 24 m; Village shop 1 goods-in can now take deliveries; public works £8,736 from the parish (parish now £2,421,448.40) |
| ... round to its goods-in | built Service lane 2: 18 m; public works £6,552 from the parish (parish now £2,414,896.40) |
| A carrier's yard | built Carrier's yard 1 |
| A cottage on the main street at x -90 | built Cottage 3; levy £14,163.84 paid to the parish by the builder (parish now £2,429,060.24) |
| A cottage on the main street at x -40 | built Cottage 4; levy £14,163.84 paid to the parish by the builder (parish now £2,443,224.08) |
| A cottage on the main street at x 160 | built Cottage 5; levy £14,163.84 paid to the parish by the builder (parish now £2,457,387.92) |

With only the street on its own, at 08:00: "2 empty home(s), but none can be reached on foot from the main road"

- First household: Day 1 08:01:00: Day 1 08:00:00 HH-0000 (4) arrived from the region, moving in to Cottage 1
- First shop worker: Day 1 08:09:00: Amos Daubeney (RES-0000) at Village shop 1
- Shop's opening stock: 40 units
- First crate on the shelves: Day 2 06:32:16: 20 units onto Village shop 1's shelves (SHP-0000; 20 units for Village shop 1 left at The wider region by the regional wholesaler (ORD-0000))
- First sale: Day 1 08:13:25: 12 unit(s) to The Daubeney household
- First sale after the first crate: Day 2 06:54:29: 3 unit(s) to The Daubeney household
- After four days: 6 households, 16 people.

## The managed hamlet's year (Brookside, villager year 2)

- weather: The weather is on: Overcast, 7.9°C, wind 12 km/h; ground moist
- winter roads: Winter roads are on: ice and snow slow people down and deep snow closes roads; the roads are dry now
- regional economy: the regional economy is on: households move in on their own while the region wants homes, with their own savings and cars; work in the towns is found at the usual rate
- building condition: Building records kept: 27 buildings surveyed as found
- 999 calls: Villagers can now be taken ill and call 999; the county's ambulances answer
- fires: Homes can now catch fire; the county's fire engine (and any village station) answers
- funerals: Those who die now have a funeral, and a grave if they are buried
- newcomers: newcomers welcome, up to 40 households
- gritting route: all 12 streets
- bus stop: built Bus stop 1; public works £15,000 from the parish (parish now £2,985,000)
- farmyard: built Farmyard 1
- Top Field: Top Field added: 3.4 ha of arable worked from Farmyard 1, its gate onto Road 10; sowing opens in autumn (day 2)
- Brook Piece: Brook Piece added: 2.3 ha of arable worked from Farmyard 1, its gate onto Road 7; sowing opens in autumn (day 2)

At Day 51 06:00:00 (a Tuesday) a burst water main shuts the village's road from the junction with the regional road, for a day and then, the repair overrunning, another:

- Road 2: Burst water main at the junction: Road 2 closed until Day 52 06:00
- Road 2: Burst water main at the junction (day 2): Road 2 closed until Day 53 06:00

Why held shipments waited (first time each reason was seen):

- Day 51 07:00:00: Route closed: Road 2 closed for burst water main at the junction until Day 52 06:00. No other cart route reaches The wider region.
- Day 52 07:00:00: Route closed: Road 2 closed for burst water main at the junction (day 2) until Day 53 06:00. No other cart route reaches The wider region.

### Recovery (O-11)

Reopened Day 53 06:00:00. First crate on a shelf after that: Day 53 06:34:16. Shelves back to 90% of the twin's: Day 54 09:00:00.

| Day | Weekday | Min/max C | Hungry | At school 11:00 | In the towns 11:00 | Crates | Shelf units 23:00 |
|---|---|---|---|---|---|---|---|
| 51 | Tuesday | 2.9/7.3 | 2 (2) | 30 (30) | 0 (38) | 0 (11) | 0 (185) |
| 52 | Wednesday | 4.3/10.1 | 6 (0) | 30 (30) | 0 (38) | 0 (0) | 0 (111) |
| 53 | Thursday | 2.6/7.6 | 6 (0) | 30 (30) | 38 (39) | 11 (8) | 53 (189) |
| 54 | Friday | 0.9/4.7 | 0 (0) | 30 (30) | 39 (39) | 10 (0) | 186 (123) |
| 55 | Saturday | -1.4/4.8 | 0 (0) | 0 (0) | 15 (15) | 0 (8) | 119 (185) |
| 56 | Sunday | -1.8/6.3 | 0 (0) | 0 (0) | 0 (0) | 0 (0) | 119 (185) |

In brackets: the twin with no burst main.

### The year, day by day

| Day | Min/max C | Snow mm | Gritting | People | Households | Hungry | At school | In the towns | Crates | Shelf |
|---|---|---|---|---|---|---|---|---|---|---|
| 29 | 6.6/12.0 | 0 | 1 (£27.89) | 103 | 40 | 0 | 28 | 14 | 0 | 57 |
| 30 | 3.4/14.7 | 0 |  | 103 | 40 | 0 | 28 | 29 | 14 | 231 |
| 31 | 7.0/13.9 | 0 |  | 103 | 40 | 0 | 28 | 30 | 0 | 141 |
| 32 | 5.4/13.5 | 0 |  | 103 | 40 | 0 | 28 | 30 | 9 | 234 |
| 33 | 4.3/15.1 | 0 |  | 103 | 40 | 0 | 28 | 31 | 0 | 155 |
| 34 | 4.6/14.8 | 0 |  | 103 | 40 | 0 | 2 | 14 | 9 | 231 |
| 35 | 8.2/17.4 | 0 |  | 103 | 40 | 0 | 2 | 0 | 0 | 231 |
| 36 | 8.9/20.5 | 0 |  | 103 | 39 | 0 | 28 | 17 | 0 | 42 |
| 37 | 4.4/21.1 | 0 |  | 104 | 40 | 0 | 28 | 35 | 14 | 239 |
| 38 | 11.3/24.3 | 0 |  | 104 | 40 | 1 | 28 | 36 | 0 | 161 |
| 39 | 10.2/22.2 | 0 |  | 104 | 40 | 1 | 28 | 36 | 3 | 149 |
| 40 | 5.4/15.7 | 0 |  | 104 | 40 | 1 | 29 | 36 | 6 | 185 |
| 41 | 10.9/24.0 | 0 |  | 104 | 40 | 1 | 0 | 14 | 3 | 166 |
| 42 | 12.2/22.3 | 0 |  | 104 | 40 | 0 | 0 | 0 | 0 | 166 |
| 43 | 7.3/17.5 | 0 |  | 105 | 40 | 0 | 29 | 20 | 4 | 48 |
| 44 | 9.0/17.6 | 0 |  | 106 | 40 | 0 | 29 | 36 | 12 | 199 |
| 45 | 8.8/16.7 | 0 |  | 106 | 40 | 0 | 29 | 37 | 0 | 124 |
| 46 | 5.5/13.8 | 0 |  | 106 | 40 | 0 | 29 | 38 | 9 | 218 |
| 47 | 8.5/12.9 | 0 |  | 106 | 40 | 0 | 29 | 39 | 0 | 150 |
| 48 | 3.7/10.2 | 0 |  | 106 | 40 | 0 | 0 | 15 | 8 | 238 |
| 49 | 0.7/7.8 | 0 | 1 (£27.89) | 106 | 40 | 0 | 0 | 0 | 0 | 238 |
| 50 | 0.1/6.7 | 0 |  | 106 | 40 | 0 | 30 | 20 | 0 | 67 |
| 51 | 2.9/7.3 | 0 |  | 106 | 40 | 2 | 30 | 0 | 0 | 0 |
| 52 | 4.3/10.1 | 0 |  | 106 | 40 | 6 | 30 | 0 | 0 | 0 |
| 53 | 2.6/7.6 | 0 | 1 (£27.89) | 106 | 40 | 6 | 30 | 38 | 11 | 53 |
| 54 | 0.9/4.7 | 0 | 1 (£27.89) | 106 | 40 | 0 | 30 | 39 | 10 | 186 |
| 55 | -1.4/4.8 | 0 | 1 (£27.89) | 106 | 40 | 0 | 0 | 15 | 0 | 119 |
| 56 | -1.8/6.3 | 0 |  | 106 | 40 | 0 | 0 | 0 | 0 | 119 |

### The parish's year

Start £2,999,264.70, end £3,011,666.48.

| In/out | What for | Amount | Entries |
|---|---|---|---|
| out | gritting run | £139.45 | 5 |
| out | road upkeep | £323.40 | 4 |
| out | upkeep | £6,615.37 | 5 |
| out | wages | £6,080 | 8 |
| in | business rates | £240 | 16 |
| in | council tax | £4,480 | 160 |
| in | county education grant | £6,080 | 4 |
| in | rent | £14,760 | 160 |

## Ten villager years, four seeds

Each is Brookside grown from its own seed (the same streets and buildings, different newcomers), set up as the hamlet above, then watched from villager year 2 to year 11.

### Seed 0xec191001 (cap 40 households, 99 people at the start of year 2)

| Year | People | Households | Children/retired | Births | Deaths (expected) | Moved away | Unemployed | Hungry | Parish ordinary in | Out | Wheat t/ha |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 | 103 | 40 | 27/9 | 1 | 1 (0.58) | 0 | 9.9% | 19 | £25,560 | £16,253.71 | 8.47, 8.47 |
| 3 | 107 | 40 | 29/9 | 4 | 0 (0.60) | 0 | 6.2% | 0 | £25,560 | £10,530.05 | 8.43, 8.43 |
| 4 | 109 | 40 | 29/9 | 2 | 0 (0.70) | 0 | 4.6% | 3 | £25,560 | £11,484.39 | 7.98, 7.98 |
| 5 | 114 | 40 | 34/8 | 6 | 1 (0.81) | 0 | 2.7% | 0 | £25,411.81 | £7,940.47 | 8.50, 8.49 |
| 6 | 115 | 40 | 34/8 | 1 | 0 (0.78) | 0 | 1.2% | 2 | £25,560 | £8,794.76 | 8.47, 8.47 |
| 7 | 113 | 40 | 33/7 | 0 | 2 (0.68) | 0 | 1.3% | 3 | £25,560 | £12,972.72 | 8.50, 8.32 |
| 8 | 119 | 40 | 36/5 | 4 | 2 (0.65) | 0 | 5.5% | 3 | £25,442 | £9,444.78 | 7.65, 7.64 |
| 9 | 119 | 40 | 34/6 | 0 | 0 (0.55) | 0 | 7.8% | 0 | £24,768.95 | £9,599.64 | 8.50, 8.49 |
| 10 | 119 | 40 | 36/5 | 2 | 1 (0.48) | 1 | 2.4% | 2 | £25,050.09 | £7,606.64 | 7.65, 7.64 |
| 11 | 119 | 40 | 36/5 | 2 | 1 (0.49) | 1 | 4.5% | 0 | £25,560 | £11,554.76 | 8.50, 8.49 |

State hash at the end: 10d161936c15d1b4

### Seed 0xec191002 (cap 40 households, 106 people at the start of year 2)

| Year | People | Households | Children/retired | Births | Deaths (expected) | Moved away | Unemployed | Hungry | Parish ordinary in | Out | Wheat t/ha |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 | 105 | 40 | 32/17 | 0 | 1 (0.94) | 0 | 9.4% | 8 | £25,560 | £14,354.76 | 6.99, 6.99 |
| 3 | 107 | 40 | 34/17 | 2 | 0 (1.08) | 0 | 6.6% | 0 | £25,560 | £16,794.85 | 8.37, 8.37 |
| 4 | 107 | 40 | 33/15 | 0 | 2 (1.20) | 0 | 4.5% | 10 | £25,560 | £11,400.81 | 7.63, 7.64 |
| 5 | 111 | 40 | 35/16 | 2 | 0 (1.22) | 0 | 1.6% | 7 | £25,442 | £18,492.52 | 7.76, 7.75 |
| 6 | 109 | 40 | 33/15 | 0 | 2 (1.36) | 0 | 1.9% | 3 | £25,560 | £7,710.79 | 7.65, 7.64 |
| 7 | 109 | 40 | 35/13 | 3 | 2 (1.36) | 1 | 6.6% | 0 | £25,560 | £10,612.72 | 8.25, 8.25 |
| 8 | 109 | 40 | 34/12 | 1 | 1 (1.27) | 0 | 4.1% | 0 | £25,560 | £10,366.57 | 7.65, 7.64 |
| 9 | 110 | 40 | 32/11 | 2 | 1 (1.25) | 0 | 6.5% | 0 | £25,457.20 | £10,638.86 | 7.83, 7.82 |
| 10 | 108 | 40 | 28/11 | 0 | 2 (1.22) | 0 | 8.4% | 0 | £25,560 | £12,887.17 | 7.70, 7.70 |
| 11 | 111 | 40 | 30/9 | 1 | 2 (1.19) | 0 | 2.8% | 0 | £25,560 | £7,962.10 | 8.44, 8.44 |

State hash at the end: e784c41e57acabca

### Seed 0xec191003 (cap 40 households, 102 people at the start of year 2)

| Year | People | Households | Children/retired | Births | Deaths (expected) | Moved away | Unemployed | Hungry | Parish ordinary in | Out | Wheat t/ha |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 | 102 | 40 | 28/11 | 0 | 0 (0.67) | 0 | 17.5% | 0 | £25,560 | £8,400.12 | 8.32, 8.32 |
| 3 | 103 | 40 | 27/11 | 1 | 0 (0.88) | 0 | 4.8% | 5 | £25,560 | £12,959.72 | 8.21, 8.21 |
| 4 | 104 | 40 | 29/9 | 2 | 2 (0.83) | 1 | 4.5% | 15 | £25,411.83 | £10,752 | 8.13, 8.15 |
| 5 | 103 | 40 | 28/8 | 0 | 1 (0.80) | 0 | 1.8% | 0 | £25,560 | £10,883.99 | 8.43, 8.44 |
| 6 | 107 | 40 | 30/6 | 2 | 2 (0.55) | 0 | 3.1% | 0 | £25,560 | £10,605.97 | 8.50, 8.49 |
| 7 | 109 | 40 | 28/6 | 2 | 0 (0.55) | 0 | 2.9% | 0 | £25,560 | £12,378.98 | 7.22, 7.08 |
| 8 | 110 | 40 | 26/6 | 2 | 0 (0.56) | 1 | 5.5% | 0 | £25,560 | £15,883.50 | 8.50, 8.49 |
| 9 | 110 | 40 | 25/5 | 1 | 1 (0.57) | 0 | 3.9% | 4 | £25,560 | £9,917.54 | 8.04, 8.04 |
| 10 | 109 | 40 | 22/5 | 0 | 1 (0.51) | 0 | 4.2% | 0 | £25,560 | £8,548.31 | 8.37, 8.37 |
| 11 | 111 | 40 | 24/4 | 3 | 1 (0.53) | 0 | 3.9% | 2 | £25,560 | £7,885.78 | 8.50, 8.22 |

State hash at the end: 8f1e069ec2dd811c

### Seed 0xec191004 (cap 40 households, 82 people at the start of year 2)

| Year | People | Households | Children/retired | Births | Deaths (expected) | Moved away | Unemployed | Hungry | Parish ordinary in | Out | Wheat t/ha |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 | 82 | 40 | 23/19 | 2 | 2 (0.93) | 0 | 11.4% | 9 | £24,800 | £9,982.55 | 7.65, 7.64 |
| 3 | 83 | 40 | 25/16 | 0 | 3 (0.81) | 0 | 4.8% | 7 | £25,560 | £14,258.28 | 7.59, 7.59 |
| 4 | 85 | 40 | 24/15 | 1 | 1 (0.90) | 0 | 2.9% | 0 | £25,442 | £13,331.93 | 8.44, 8.43 |
| 5 | 85 | 40 | 23/14 | 1 | 3 (0.91) | 0 | 4.0% | 7 | £25,442 | £13,799.62 | 8.47, 8.47 |
| 6 | 85 | 40 | 23/14 | 0 | 1 (0.82) | 0 | 2.4% | 0 | £25,560 | £11,826.82 | 7.54, 7.54 |
| 7 | 85 | 40 | 18/14 | 1 | 1 (0.96) | 0 | 3.6% | 0 | £25,560 | £12,915.46 | 8.24, 8.24 |
| 8 | 89 | 40 | 20/13 | 2 | 1 (1.05) | 0 | 5.2% | 0 | £25,560 | £9,773.62 | 7.76, 7.64 |
| 9 | 89 | 40 | 19/11 | 0 | 3 (0.88) | 0 | 2.5% | 0 | £25,560 | £9,932.93 | 8.27, 8.26 |
| 10 | 93 | 40 | 22/11 | 5 | 0 (0.68) | 1 | 3.3% | 0 | £25,560 | £15,206.95 | 7.66, 7.69 |
| 11 | 94 | 40 | 23/11 | 1 | 0 (0.84) | 0 | 3.6% | 0 | £25,560 | £11,071.48 | 7.65, 7.64 |

State hash at the end: 64c298d622fa384e

Hamlet year state hash: 0df69e75851ac0a4 (twin 183cc235b5ae1982)
