# Villagers' lifecycle (SYS-08): ten villager years

- Seed: 0xEC11FE
- Build: ec_headless 0.1.0 (6ee19b6, release, linux x86_64)
- A villager year is 28 game days (founder decision 2026-12-11)
- 10 villager years after the village fills; final state hash 8eefdf882eb138f4
- Run twice from scratch: identical hashes
- Saved mid-run, loaded and run on a year: identical (41bc8d618694e803)
- Wall time (one run): 3.05s
- Village of 150 homes filled in 1 days: 337 people in 150 households
- Hourly care checks: 6696, children found without an adult: 0

## Year by year

People by age: babies (0-2) / children (3-16) / adults (17-66) / retired (67+).

| Year | People | Households | By age | Born | Died | Couples | New homes | Moved away | Left school | Retired | Invariants |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 343 | 150 | 8 / 76 / 210 / 49 | 2 | 0 | 3 | 0 | 0 | 3 | 0 | pass |
| 2 | 366 | 150 | 13 / 78 / 223 / 52 | 5 | 1 | 6 | 0 | 0 | 4 | 0 | pass |
| 3 | 381 | 150 | 12 / 81 / 237 / 51 | 3 | 1 | 8 | 1 | 0 | 6 | 0 | pass |
| 4 | 389 | 150 | 13 / 78 / 248 / 50 | 5 | 3 | 3 | 1 | 0 | 9 | 0 | pass |
| 5 | 394 | 150 | 17 / 77 / 255 / 45 | 9 | 5 | 2 | 0 | 1 | 7 | 0 | pass |
| 6 | 396 | 150 | 19 / 77 / 256 / 44 | 5 | 1 | 3 | 1 | 2 | 3 | 0 | pass |
| 7 | 402 | 150 | 23 / 76 / 261 / 42 | 9 | 4 | 0 | 0 | 3 | 7 | 1 | pass |
| 8 | 405 | 150 | 20 / 77 / 267 / 41 | 5 | 3 | 1 | 0 | 4 | 9 | 1 | pass |
| 9 | 406 | 150 | 21 / 81 / 265 / 39 | 6 | 5 | 0 | 0 | 4 | 3 | 2 | pass |
| 10 | 409 | 150 | 15 / 83 / 272 / 39 | 4 | 5 | 1 | 0 | 3 | 9 | 1 | pass |

## Cars and work in the towns (SYS-10 part 1)

Villagers with no work in the village drive to posts in the towns (one post for every four homes). Cars are never removed: sold ones stay on the books.

| Year | Posts held | Cars | Sold | Km driven | Spent on cars | Drives that could not set off |
|---|---|---|---|---|---|---|
| 1 | 0 | 0 | 0 | 0 | £0.00 | 0 |
| 2 | 1 | 1 | 0 | 577 | £3134.64 | 0 |
| 3 | 3 | 3 | 0 | 857 | £6200.38 | 0 |
| 4 | 5 | 5 | 0 | 2040 | £6461.24 | 0 |
| 5 | 7 | 7 | 0 | 3184 | £6728.52 | 0 |
| 6 | 7 | 7 | 0 | 4313 | £981.36 | 0 |
| 7 | 7 | 7 | 0 | 4296 | £978.80 | 0 |
| 8 | 10 | 10 | 0 | 5272 | £10208.92 | 0 |
| 9 | 14 | 14 | 0 | 6778 | £13542.28 | 0 |
| 10 | 17 | 18 | 0 | 9264 | £14154.26 | 0 |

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
- Family: Olive Heddle (parent), Frank Heddle (parent), Winifred Heddle (sibling)

## Village panel at the end

```
Spring, year 11 (day 1 of 28)
409 people in 150 households
Last year: 4 born, 5 died, 1 new couple(s), 3 moved away, 9 left school, 1 retired
The Underhill household expecting a baby (due Spring day 3)
The Hartley household expecting a baby (due Autumn day 1)
The Tarrant household expecting a baby (due Autumn day 2)
Arthur Ashby died aged 89 (old age), Winter day 5, year 10
Violet Tarrant moved away aged 22 (no work in the village), Autumn day 3, year 10
Mabel Ellery died aged 75 (old age), Autumn day 1, year 10
```
