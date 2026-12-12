# Section 25: the regional economy, part 1 (G1 decisions 5, 7, 9)

- Fixture: s25-regional-economy v1: a new village of 24 cottages, a shop with a flat, a carrier's yard and a school on the blank map (seed 0xEC0000250001), run minute by minute for one villager year (28 game days); a hamlet a car cannot reach; samples of 20,000 draws
- Build: ec_headless 0.1.0 (d450d62, release, linux x86_64)
- Wall time: 192.27ms
- Checks: 17 of 17 pass

With the regional economy on, households move in on their own while the region wants homes: new homes within reach of work are taken as soon as they are finished, a home that falls empty is re-let after the usual gap between tenants, and where no work is within reach only retired people come. Newcomers bring a spread of savings and, often, their own cars, which they drive in from the towns. Most working newcomers move with a job in the towns; villagers looking for work find posts there at the rate people really do, with no fixed number of posts. Sources are in `docs/sections/sys09_regional_economy.md`.

| Result | Check | Detail |
|---|---|---|
| PASS | Off by default: nothing changes in older worlds | the same village without it: 0 residents after two days (newcomers still wait for the player to welcome them), no `regional` chunk in its save or in a blank map's |
| PASS | Households move in on their own once the regional economy is on | only the build and "regional economy on" were submitted (no welcome): 26 households, 64 people moved in over the villager year; 0 babies were born |
| PASS | Every newcomer comes in at the county boundary: on foot, or driving their own car from the towns | 33 on foot from the boundary, 31 driving in from the towns, 0 anything else |
| PASS | New homes within reach of work are taken as soon as they are finished | 25 of 25 new homes lived in, one or two households every 20 minutes (the settlement pace); the last 7 h 1 min after the village was built |
| PASS | A home that falls empty is re-let after the usual gap between tenants | Cottage 5 fell empty on day 3 at 09:00; new tenants moved in 44 h 21 min later (the gap is 44 h 11 min: 24 days in England, at a villager year every 28 days) |
| PASS | Cars come with their households, driven in from the towns and parked at home | 31 cars brought by 26 households; 31 of them were parked at home within 40 minutes of setting off from the towns; no household brought more cars than drivers |
| PASS | Savings come in through the ledger and the books reconcile | £274,934 brought by 26 households (ledger £274,934); invariants hold |
| PASS | Most working newcomers move with a job in the towns and start it the next day | of 37 newcomers who wanted work, 36 moved with a job (97%; 4.6% of working people are unemployed): 30 started it the day after moving in, 0 could not because a young child had nobody else to mind them, 6 because they had no way to the towns; those look for work like anyone else |
| PASS | No fixed cap on posts in the towns, and those without one find them by looking | up to 30 posts held at once (the old rule allowed 7 for 25 homes); 1 post(s) found in 33 days of looking (3.0% a day; 4.55% expected) |
| PASS | Households moving in do a first shop on the way from the towns, as far as their savings go | 22 of 26 households bought 106 units on the way in for £466.40 (three days' food, less the day's provisions they bring); the rest arrived with no savings |
| PASS | Drivers coming home from the towns buy the household's food there when the village shop could not | 198 stops at a supermarket in the towns on the way home, 468 units for £2,059.20 (ledger, with the first shops: 574 units, £2,525.60); the village shop sold 1201 units; 55 person-days of going hungry (of about 1764) |
| PASS | Villagers looking for work stay visible, with why | Looking for work: 4 (1 applying in the towns, where about 28% find a post a villager quarter; 3 with no car, not the savings for one and no bus) |
| PASS | Deterministic, and the same through a save half way | two runs: 28 daily hashes equal (last ded2a80204aa73f1); saved on day 15 and loaded: ded2a80204aa73f1 = ded2a80204aa73f1 |
| PASS | With no work within reach, only retired people move in, and the panel says why | Hamlet Row (a street a car cannot reach, a footpath to the main road, no work in walking distance): 6 retired household(s) in 3 days, 0 car(s); panel: "Only retired people are moving in to Cottage 6: no work within reach (no free job in the village, no road to the towns, no bus stop near)" |
| PASS | Arrivals' savings follow the FCA spread | 20000 draws each: working-age 9.9%, 19.2%, 27.8%, 43.1%; retired 14.2%, 17.4%, 68.4% (each within 1.5 points of its source) |
| PASS | Arrivals' cars follow the rural spread | 20000 draws: none, one, two: 8.2%, 32.2%, 59.6% (8%, 33%, 59%) |
| PASS | Villagers looking for work find posts in the towns at the usual rate | 20000 searchers: 28.0% within a villager quarter (27.8%); mean 21.9 game days |

## Draws against their sources

| Draw | Got | Source figure | Source |
|---|---|---|---|
| Savings, working-age households | 9.9%, 19.2%, 27.8%, 43.1% | 10%, 19%, 28%, 43% (nothing, under £1,000, £1,000 to £9,999, £10,000 or more) | FCA Financial Lives 2024 |
| Savings, retired households | 14.2%, 17.4%, 68.4% | 14%, 18%, 68% (under £1,000, £1,000 to £9,999, £10,000 or more) | FCA Financial Lives 2024 (aged 65 to 74) |
| Cars a household brings | 8.2%, 32.2%, 59.6% | 8%, 33%, 59% (none, one, two or more) | Defra, Statistical Digest of Rural England, smaller rural settlements |
| Found a post in the towns within a villager quarter (7 game days) | 28.0% (mean 21.9 game days looking) | 27.8% a quarter | Bank of England, Gomes 2009, Labour market flows |

## Every household that moved in (the villager year)

| Arrived | Household | Home | Ages | Savings | Cars | Work at the end |
|---|---|---|---|---|---|---|
| day 1 08:01 | The Abbott household | Cottage 1 | 30, 34, 4, 3, 1 | £1,038 | 1 | Warehouse operative (the towns) |
| day 1 08:01 | The Rudd household | Cottage 2 | 37, 36 | £48,824 | 1 | Care assistant (the towns); Shop worker (the towns) |
| day 1 08:21 | The Cotter household | Cottage 3 | 29, 5 | £45,115 | 0 | Care assistant (the towns) |
| day 1 08:21 | The Selwood household | Cottage 4 | 41, 42, 14, 15, 11 | £0 | 1 | Office clerk (the towns); Shopkeeper (Village shop 1) |
| day 1 08:41 | The Juby household | Cottage 5 | 46 | £1,233 | 0 | - |
| day 1 08:41 | The Abbott household | Cottage 6 | 82 | £7,955 | 1 | - |
| day 1 09:01 | The Pennock household | Cottage 7 | 34, 33 | £10,991 | 2 | Warehouse operative (the towns); Office clerk (the towns) |
| day 1 09:21 | The Lacey household | Cottage 8 | 32, 32 | £2,078 | 2 | Warehouse operative (the towns); Office clerk (the towns) |
| day 1 09:41 | The Rudd household | Cottage 9 | 45, 44, 5 | £390 | 1 | Office clerk (the towns); Carter (Carrier's yard 1) |
| day 1 10:01 | The Gaunt household | Cottage 10 | 44, 44, 1 | £11,668 | 1 | Shop worker (the towns) |
| day 1 10:21 | The Ivey household | Cottage 11 | 33, 33, 9, 8 | £646 | 1 | Warehouse operative (the towns) |
| day 1 10:41 | The Selwood household | Cottage 12 | 38 | £23,799 | 1 | Shop worker (the towns) |
| day 1 11:01 | The Gosling household | Cottage 13 | 45, 42, 7 | £1,657 | 1 | Shop worker (the towns); Teacher (Village school 1) |
| day 1 11:21 | The Ellery household | Cottage 14 | 27, 16, 15 | £39,363 | 1 | Warehouse operative (the towns) |
| day 1 11:41 | The Whitlock household | Cottage 15 | 31, 30 | £0 | 1 | Care assistant (the towns) |
| day 1 12:01 | The Whitlock household | Cottage 16 | 40, 44 | £354 | 2 | Office clerk (the towns); Shop worker (the towns) |
| day 1 12:21 | The Cotter household | Cottage 17 | 75 | £784 | 1 | - |
| day 1 12:41 | The Froome household | Cottage 18 | 49 | £9,080 | 1 | Care assistant (the towns) |
| day 1 13:01 | The Abbott household | Cottage 19 | 31, 29, 3, 3, 13 | £856 | 1 | Shop worker (the towns) |
| day 1 13:21 | The Moxey household | Cottage 20 | 26, 23 | £12,335 | 2 | Warehouse operative (the towns); Office clerk (the towns) |
| day 1 13:41 | The Whitlock household | Village shop 1, flat above the shop | 31, 28 | £40,643 | 2 | Office clerk (the towns); Care assistant (the towns) |
| day 1 14:01 | The Selwood household | Cottage 21 | 82, 80 | £6,084 | 1 | - |
| day 1 14:21 | The Dunmore household | Cottage 22 | 33, 33 | £0 | 2 | Warehouse operative (the towns); Office clerk (the towns) |
| day 1 14:41 | The Ashby household | Cottage 23 | 40, 39 | £0 | 1 | Care assistant (the towns); Teacher (Village school 1) |
| day 1 15:01 | The Juby household | Cottage 24 | 40, 38, 10, 17, 8 | £7,014 | 1 | Care assistant (the towns); Shop worker (the towns) |
| day 5 05:21 | The Lacey household | Cottage 5 | 47 | £3,027 | 1 | Warehouse operative (the towns) |

## Day by day (at 23:00)

| Day | People | Households | Posts held in the towns | Looking for work | Went hungry today | Village shop shelf |
|---|---|---|---|---|---|---|
| 1 | 63 | 25 | 0 | 36 | 0 | 40 |
| 2 | 63 | 25 | 29 | 3 | 11 | 0 |
| 3 | 62 | 24 | 28 | 3 | 11 | 4 |
| 4 | 62 | 24 | 28 | 3 | 11 | 20 |
| 5 | 63 | 25 | 28 | 4 | 11 | 24 |
| 6 | 63 | 25 | 29 | 3 | 11 | 0 |
| 7 | 63 | 25 | 29 | 3 | 0 | 0 |
| 8 | 63 | 25 | 29 | 3 | 0 | 0 |
| 9 | 63 | 25 | 29 | 3 | 0 | 14 |
| 10 | 63 | 25 | 29 | 3 | 0 | 49 |
| 11 | 63 | 25 | 29 | 3 | 0 | 50 |
| 12 | 63 | 25 | 29 | 3 | 0 | 63 |
| 13 | 63 | 25 | 29 | 3 | 0 | 79 |
| 14 | 63 | 25 | 29 | 4 | 0 | 79 |
| 15 | 63 | 25 | 29 | 4 | 0 | 12 |
| 16 | 63 | 25 | 29 | 4 | 0 | 82 |
| 17 | 63 | 25 | 29 | 5 | 0 | 105 |
| 18 | 63 | 25 | 29 | 5 | 0 | 49 |
| 19 | 63 | 25 | 30 | 4 | 0 | 122 |
| 20 | 63 | 25 | 30 | 4 | 0 | 83 |
| 21 | 63 | 25 | 30 | 4 | 0 | 83 |
| 22 | 63 | 25 | 30 | 4 | 0 | 59 |
| 23 | 63 | 25 | 30 | 4 | 0 | 129 |
| 24 | 63 | 25 | 30 | 4 | 0 | 79 |
| 25 | 63 | 25 | 30 | 4 | 0 | 124 |
| 26 | 63 | 25 | 30 | 4 | 0 | 72 |
| 27 | 63 | 25 | 30 | 4 | 0 | 147 |
| 28 | 63 | 25 | 30 | 4 | 0 | 147 |

## The village panel at the end of the year

- Newcomers from the region: 26 household(s), 31 car(s), £274,934 in savings; 1 home(s) re-let
- Housing demand: homes within reach of work are taken as soon as they are ready
- First shop on the way in: 22 household(s), 106 units, £466.40
- Shopping in the towns on the way home from work: 198 stop(s), 468 units, £2,059.20
- Looking for work: 4 (1 applying in the towns, where about 28% find a post a villager quarter; 3 with no car, not the savings for one and no bus)
- Cars: 33 (0 on the road)   work in the region: 30 post(s) held

## The hamlet's panel

- Newcomers from the region: 6 household(s), 0 car(s), £113,104 in savings; 0 home(s) re-let
- Only retired people are moving in to Cottage 6: no work within reach (no free job in the village, no road to the towns, no bus stop near)
- First shop on the way in: 6 household(s), 22 units, £96.80
