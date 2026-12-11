# Villagers' lifecycle (SYS-08): ten villager years

- Seed: 0xEC11FE
- Build: ec_headless 0.1.0 (bcf9516, release, linux x86_64)
- A villager year is 28 game days (founder decision 2026-12-11)
- 10 villager years after the village fills; final state hash 7b986dd395348dc9
- Run twice from scratch: identical hashes
- Saved mid-run, loaded and run on a year: identical (8e01c55fda08475f)
- Wall time (one run): 4.46s
- Village of 150 homes filled in 1 days: 337 people in 150 households
- Hourly care checks: 6696, children found without an adult: 0
- People, dogs and vehicles (SYS-27): 48 dogs came with their households; someone stepped into a road 121238 times; 0 close vehicle-body pairs swept; drivers braked for someone 0 times; crossings of a street away from a junction: 68645 (waited 0 s in all, longest 0 s); contacts: 0

## Year by year

People by age: babies (0-2) / children (3-16) / adults (17-66) / retired (67+).

| Year | People | Households | By age | Born | Died | Couples | New homes | Moved away | Left school | Retired | Invariants |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 343 | 150 | 8 / 76 / 210 / 49 | 2 | 0 | 3 | 0 | 0 | 3 | 0 | pass |
| 2 | 366 | 150 | 13 / 78 / 223 / 52 | 5 | 1 | 6 | 0 | 0 | 4 | 0 | pass |
| 3 | 381 | 150 | 12 / 81 / 237 / 51 | 3 | 1 | 8 | 1 | 0 | 6 | 0 | pass |
| 4 | 389 | 150 | 13 / 78 / 248 / 50 | 5 | 3 | 3 | 1 | 0 | 9 | 0 | pass |
| 5 | 394 | 150 | 17 / 77 / 255 / 45 | 9 | 5 | 2 | 0 | 1 | 7 | 0 | pass |
| 6 | 397 | 150 | 19 / 77 / 256 / 45 | 5 | 1 | 3 | 0 | 2 | 3 | 0 | pass |
| 7 | 403 | 150 | 23 / 76 / 262 / 42 | 9 | 4 | 0 | 0 | 3 | 7 | 1 | pass |
| 8 | 410 | 150 | 21 / 79 / 269 / 41 | 6 | 3 | 0 | 0 | 4 | 9 | 1 | pass |
| 9 | 409 | 150 | 21 / 83 / 266 / 39 | 6 | 5 | 0 | 0 | 5 | 3 | 2 | pass |
| 10 | 407 | 150 | 15 / 83 / 269 / 40 | 3 | 4 | 1 | 0 | 5 | 9 | 1 | pass |

## Cars and work in the towns (SYS-10 part 1)

Villagers with no work in the village drive to posts in the towns (one post for every four homes). Cars are never removed: sold ones stay on the books.

| Year | Posts held | Cars | Sold | Km driven | Spent on cars | Drives that could not set off |
|---|---|---|---|---|---|---|
| 1 | 38 | 0 | 0 | 0 | £0.00 | 0 |
| 2 | 38 | 0 | 0 | 0 | £0.00 | 0 |
| 3 | 38 | 0 | 0 | 0 | £0.00 | 0 |
| 4 | 38 | 0 | 0 | 0 | £0.00 | 0 |
| 5 | 38 | 0 | 0 | 0 | £0.00 | 0 |
| 6 | 38 | 1 | 0 | 461 | £3105.00 | 0 |
| 7 | 38 | 1 | 0 | 616 | £140.00 | 0 |
| 8 | 38 | 1 | 0 | 615 | £140.00 | 0 |
| 9 | 38 | 1 | 0 | 616 | £140.00 | 0 |
| 10 | 38 | 1 | 0 | 615 | £140.00 | 0 |

## The county bus (SYS-10 part 2a)

One bus stop beside the spine street. Villagers with no car who find no work in the village take the hourly bus to posts in the towns. Runs and boardings count every bus and every person getting on; duplicates are second buses put on after people were left behind.

| Year | Go to work by bus | Runs | Boardings | Fares | Left behind (bus full) | Calls missed | Gave up and missed work | Buses |
|---|---|---|---|---|---|---|---|---|
| 1 | 38 | 322 | 1480 | £4440.00 | 0 | 0 | 0 | 1 |
| 2 | 38 | 336 | 1520 | £4560.00 | 0 | 0 | 0 | 1 |
| 3 | 38 | 336 | 1516 | £4548.00 | 0 | 0 | 0 | 1 |
| 4 | 38 | 336 | 1516 | £4548.00 | 0 | 0 | 0 | 1 |
| 5 | 38 | 336 | 1520 | £4560.00 | 0 | 0 | 0 | 1 |
| 6 | 37 | 336 | 1490 | £4470.00 | 0 | 0 | 0 | 1 |
| 7 | 37 | 336 | 1472 | £4416.00 | 0 | 0 | 0 | 1 |
| 8 | 37 | 336 | 1472 | £4416.00 | 0 | 0 | 0 | 1 |
| 9 | 37 | 336 | 1472 | £4416.00 | 0 | 0 | 0 | 1 |
| 10 | 37 | 336 | 1476 | £4428.00 | 0 | 0 | 0 | 1 |

## Remembered (first twelve who died or moved away)

- Ivy Dunmore, aged 81: died (old age), Spring, year 2
- Edith Gosling, aged 75: died (old age), Autumn, year 3
- Jack Heddle, aged 76: died (old age), Summer, year 4
- Florence Lacey, aged 82: died (old age), Autumn, year 4
- Edith Norris, aged 72: died (a short illness), Autumn, year 4
- Albert Pitman, aged 72: died (a short illness), Spring, year 5
- Phyllis Lugg, aged 78: died (old age), Summer, year 5
- Cyril Moxey, aged 79: died (old age), Summer, year 5
- Sidney Tarrant, aged 85: died (old age), Autumn, year 5
- Walter Norris, aged 86: died (old age), Autumn, year 5
- Edith Lacey, aged 21: moved away (no work in the village), Winter, year 5
- Stanley Selwood, aged 85: died (old age), Summer, year 6

## The first baby born in the village: Joan Heddle

- Birthday: Winter day 5 (turns 10); born in the village, Winter, year 1
- Family: Olive Heddle (parent), Frank Heddle (parent), Lily Heddle (sibling)

## Village panel at the end

```
Spring, year 11 (day 1 of 28)
407 people in 150 households
Last year: 3 born, 4 died, 1 new couple(s), 5 moved away, 9 left school, 1 retired
The Underhill household expecting a baby (due Spring day 3)
The Hartley household expecting a baby (due Autumn day 1)
The Tarrant household expecting a baby (due Autumn day 7)
Arthur Ashby died aged 89 (old age), Winter day 5, year 10
Violet Tarrant moved away aged 22 (no work in the village), Autumn day 3, year 10
Hazel Marlow moved away aged 19 (no work in the village), Summer day 6, year 10
```
