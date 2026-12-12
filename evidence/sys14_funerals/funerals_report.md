# Section 26: funerals and the churchyard (heritage part 1, G1 decision 6)

- Fixture: s26-funerals v1: the lifecycle town (150 homes, seed 0xEC11FE) with a parish church, funerals on, 10 villager years checked every hour; the same town without a church; the Section 25 village with funerals off
- Build: ec_headless 0.1.0 (725bf64, release, linux x86_64)
- Wall time: 22.58s
- Final state hash (church town): 754cdef610223fa0
- Checks: 12 of 12 pass

With funerals on, everyone who dies has a funeral about three weeks later, at the parish church or, with none, in the towns. Their family go, taking the time off work; one in five is buried, in the churchyard where there is room, with a grave that keeps their name; the estate pays. Sources are in `docs/sections/sys14_funerals.md`.

| Result | Check | Detail |
|---|---|---|
| PASS | Off by default: nothing changes in older worlds | a death in the Section 25 village with funerals off: no funeral arranged, no `funerals` chunk in the save |
| PASS | A church can be built, and it is the parish church for the town | one `ec.church` placed by an ordinary command beside the spine street; 27 of 27 funerals held there |
| PASS | Everyone who dies has a funeral | 27 deaths in 10 villager years, 27 funerals arranged, 26 held, 1 still to come at the end; none overdue |
| PASS | About three weeks after the death, on a weekday at 11:00 or 13:30 | every funeral at the first weekday 11:00 or 13:30 at least 38 h 39 min after the death (three weeks at a villager year every 28 days); waits 57 h to 105 h |
| PASS | The family go: the household and relatives, adults and teenagers | 43 of 44 family expected were in church when the service began (97%); every one a relative or of the household, none a young child; those who were not there, and why: 1: "no longer here" |
| PASS | Mourners take the time off work, and teenagers miss school for it | 5 mourner(s) were in church during their working hours (a day off), 1 teenager(s) on a school day |
| PASS | One in five is buried; the rest are cremated in the towns | 4035 of 20000 draws buried (20.18%; 19.75% expected from a cremation rate of 80.25%); in the town 5 of 27 funerals were burials: 5 in the churchyard, 0 in the towns' cemetery; 21 cremated |
| PASS | Each burial in the churchyard has a grave with their name, age and date | 5 grave(s) dug, numbered 1 to 5, of room for about 1125 (2500 m², 4500 graves a hectare); every churchyard burial found in its grave by resident ID |
| PASS | The estate pays for the funeral, and the ledger agrees | £80,772.36 paid from estates (ledger £80,772.36), £28,951.64 met by family beyond the village or a Funeral Expenses Payment; 16 of 27 estates paid in full; each bill a simple cremation (£3,518) or burial (£4,758), plus £244 for the service in church and £390 for a churchyard burial |
| PASS | Nobody is left alone or lost on the way, all ten years | 6697 hourly checks: 0 children found without an adult; 280 daily invariant sweeps: 0 broken |
| PASS | Deterministic, and the same through a save half way | two runs: 754cdef610223fa0 = 754cdef610223fa0; saved half way and loaded: 754cdef610223fa0 = 754cdef610223fa0 |
| PASS | With no church, the funeral is in the towns, and only family with a car or the bus can go | the same town without its church: 26 funerals, all in the towns (21 cremated, 5 buried in the towns' cemetery); 41 of 44 family there; 0 could not go (no car, no bus); the rest who were not there, and why: 2: "did not get to the funeral in the towns: could not pay the bus fare"; 1: "no longer here"; 0 children found without an adult |

## Funerals in the church town

| Who | Died | Funeral | Where | Laid to rest | Family there | From the estate |
|---|---|---|---|---|---|---|
| Ivy Dunmore (81) | Wednesday 02:00 (Day 31) | Friday 11:00 (Day 33) | Parish church 1 | cremated in the towns | 0 of 0 | £785.10 |
| Edith Gosling (75) | Saturday 02:00 (Day 76) | Monday 11:00 (Day 78) | Parish church 1 | cremated in the towns | 1 of 1 | £3,320.06 |
| Jack Heddle (76) | Saturday 02:00 (Day 97) | Monday 11:00 (Day 99) | Parish church 1 | cremated in the towns | 3 of 3 | £3,762 |
| Florence Lacey (82) | Wednesday 02:00 (Day 101) | Friday 11:00 (Day 103) | Parish church 1 | cremated in the towns | 4 of 4 | £3,762 |
| Edith Norris (72) | Friday 02:00 (Day 103) | Monday 11:00 (Day 106) | Parish church 1 | buried in the churchyard at Parish church 1 (grave 1) | 0 of 0 | £1,270.31 |
| Albert Pitman (72) | Friday 02:00 (Day 117) | Monday 11:00 (Day 120) | Parish church 1 | buried in the churchyard at Parish church 1 (grave 2) | 2 of 2 | £991.66 |
| Phyllis Lugg (78) | Friday 02:00 (Day 124) | Monday 11:00 (Day 127) | Parish church 1 | cremated in the towns | 1 of 1 | £3,762 |
| Cyril Moxey (79) | Friday 02:00 (Day 124) | Monday 11:00 (Day 127) | Parish church 1 | cremated in the towns | 0 of 0 | £1,646 |
| Sidney Tarrant (85) | Friday 02:00 (Day 131) | Monday 11:00 (Day 134) | Parish church 1 | cremated in the towns | 1 of 1 | £3,762 |
| Walter Norris (86) | Friday 02:00 (Day 131) | Monday 11:00 (Day 134) | Parish church 1 | cremated in the towns | 1 of 1 | £3,762 |
| Stanley Selwood (85) | Sunday 02:00 (Day 154) | Tuesday 11:00 (Day 156) | Parish church 1 | cremated in the towns | 1 of 1 | £3,762 |
| Hazel Selwood (77) | Monday 02:00 (Day 169) | Wednesday 11:00 (Day 171) | Parish church 1 | cremated in the towns | 3 of 3 | £3,762 |
| Arthur Selwood (83) | Friday 02:00 (Day 173) | Monday 11:00 (Day 176) | Parish church 1 | cremated in the towns | 0 of 0 | £2,320.86 |
| Beatrice Vowles (86) | Tuesday 02:00 (Day 177) | Thursday 11:00 (Day 179) | Parish church 1 | cremated in the towns | 0 of 0 | £2,068.40 |
| Leonard Pitman (91) | Saturday 02:00 (Day 181) | Monday 11:00 (Day 183) | Parish church 1 | buried in the churchyard at Parish church 1 (grave 3) | 1 of 1 | £5,392 |
| Joan Marlow (85) | Friday 02:00 (Day 201) | Monday 11:00 (Day 204) | Parish church 1 | cremated in the towns | 4 of 4 | £2,323.24 |
| Harold Lacey (89) | Sunday 02:00 (Day 210) | Tuesday 11:00 (Day 212) | Parish church 1 | buried in the churchyard at Parish church 1 (grave 4) | 3 of 3 | £1,323.10 |
| Olive Tarrant (40) | Wednesday 02:00 (Day 213) | Friday 11:00 (Day 215) | Parish church 1 | cremated in the towns | 2 of 2 | £3,762 |
| Mabel Ashby (81) | Monday 02:00 (Day 239) | Wednesday 11:00 (Day 241) | Parish church 1 | cremated in the towns | 1 of 1 | £3,762 |
| Cyril Lacey (86) | Thursday 02:00 (Day 242) | Monday 11:00 (Day 246) | Parish church 1 | cremated in the towns | 3 of 4 | £3,762 |
| Olive Kemble (54) | Monday 02:00 (Day 246) | Wednesday 11:00 (Day 248) | Parish church 1 | cremated in the towns | 1 of 1 | £289.20 |
| Olive Lacey (85) | Monday 02:00 (Day 246) | Wednesday 11:00 (Day 248) | Parish church 1 | cremated in the towns | 3 of 3 | £3,762 |
| Walter Orchard (87) | Wednesday 02:00 (Day 248) | Friday 11:00 (Day 250) | Parish church 1 | cremated in the towns | 4 of 4 | £3,762 |
| Edwin Marlow (91) | Friday 02:00 (Day 257) | Monday 11:00 (Day 260) | Parish church 1 | buried in the churchyard at Parish church 1 (grave 5) | 2 of 2 | £2,612.43 |
| Walter Cotter (85) | Thursday 02:00 (Day 263) | Monday 11:00 (Day 267) | Parish church 1 | cremated in the towns | 1 of 1 | £3,762 |
| Nell Fairbairn (96) | Thursday 02:00 (Day 263) | Monday 11:00 (Day 267) | Parish church 1 | cremated in the towns | 1 of 1 | £3,762 |

## The churchyard

- Grave 1: Edith Norris (72, RES-0070, died year 4)
- Grave 2: Albert Pitman (72, RES-0392, died year 5)
- Grave 3: Leonard Pitman (91, RES-0197, died year 7)
- Grave 4: Harold Lacey (89, RES-0161, died year 8)
- Grave 5: Edwin Marlow (91, RES-0314, died year 10)

## Saves

- `funerals_service.ecsave` (5377 KB, written by the run; not kept in the repository): ten minutes into the first funeral in church with a family of three or more
