# T-09 part 5: flood water into buildings (SYS-13)

- Fixture: t09-flooded-buildings v1: Brookside (seed 0xEC0000090002) with Water Lane built down on the meadow beside Hazel Brook, through a winter storm of heavy rain for 36 hours, watched minute by minute until every building is repaired
- Build: ec_headless 0.1.0 (0a268b5, release, linux x86_64)
- Wall time: 274.56ms
- Checks: 14 of 14 pass

With flood harm on, water standing on the ground at a building gets in once it is deeper than the ground floor stands above the ground (150 mm, the least height of a damp-proof course). Damage follows the deepest water over the floor and the floor's area, shaped to give the ABI's average domestic claim (about £30,000) for a cottage at 60 cm. Owners pay the excess (Flood Re's £250 for a home); drying out and repairs take three months and more, on the village's clock 13 real days to its day. Families live in a caravan on the drive meanwhile; shops and workplaces are shut.

| Result | Check | Detail |
|---|---|---|
| PASS | Water Lane is built on the meadow and lived in | 6 buildings (8 places) along a new street 18 m east of Hazel Brook; all 6 homes lived in by newcomers; jobs filled: Shopkeeper (Village shop 3), Joiner (Joiner's workshop 1); the shop's shelves hold 120 units. |
| PASS | The storm puts Hazel Brook over its banks and across the meadow | Heavy rain for 36 hours from Winter day 1, year 1, 00:00: the brook peaked at 89 cm at Winter day 2, year 1, 12:00 (29 cm over its 60 cm banks); 28 cm of water stood at the lowest corner of Water Lane's buildings at worst. |
| PASS | Water gets in only once it is deeper than the floor stands above the ground | Looked at every half hour: a place is flooded from the first half hour the water at its lowest corner is over 15 cm (a damp-proof course's least height), and its record keeps the deepest. Cottage 7 in at 11:30 (11 cm deepest); Terrace pair 17, left house in at 11:30 (11 cm deepest); Terrace pair 17, right house in at 11:30 (11 cm deepest); Village shop 3 in at 10:30 (13 cm deepest); Joiner's workshop 1 in at 11:00 (12 cm deepest); Cottage 8 dry (0 mm on the ground at worst, under the 15 cm floor); Cottage 9 dry (0 mm on the ground at worst, under the 15 cm floor). The flat above the shop stays dry. |
| PASS | Damage follows the depth and the floor; owners pay the excess | £200 a square metre plus £350 per metre of depth: Village shop 3: 144 m² at 13 cm = £35452.80, paid £272.20; Joiner's workshop 1: 140 m² at 12 cm = £33978.00, paid £100.00; Cottage 7: 72 m² at 11 cm = £17222.40, paid £250.00; Terrace pair 17, left house: 54 m² at 11 cm = £12916.80, paid £250.00; Terrace pair 17, right house: 54 m² at 11 cm = £12916.80, paid £250.00. Excesses in the money ledger (£1122.20) match the records; homes pay Flood Re's £250, the businesses up to £1,000 (what they had). |
| PASS | The shop floor's stock is spoiled | 84 units on the shelves when the water came in went to waste (the stock ledger's "spoiled by flood water": 84); 36 sold before. |
| PASS | Shut places: nobody plans to go there; whoever is in goes home | 2 shut (Village shop 3, Joiner's workshop 1). No trip set off for one while it was shut; 3 people inside when the water came in re-planned their day to go home, waiting there while the way home was under water and going as soon as it cleared (RES-0102 at Village shop 3 from 10:31 to Winter day 2, year 1, 19:44; RES-0106 at Joiner's workshop 1 from 11:01 to Winter day 2, year 1, 19:35; RES-0112 at Village shop 3 from 10:31 to Winter day 2, year 1, 18:44); nobody was on the way when the water came in (turning away at the door is in tests/damage.rs). |
| PASS | Flooded families move upstairs, then live in a caravan on the drive until the repairs are done | 3 homes flooded; every household stayed (upstairs while the water was in, then in a caravan on the drive, so still at home); at 03:00 on 27 household-nights during repairs, 27 had everyone home; each moved back in when its repairs were done. |
| PASS | Drying out and repairs take months (days on the village's clock), then the place opens | Repaired by: Village shop 3 Spring day 5, year 2, 01:53 (about 120 real days); Joiner's workshop 1 Spring day 4, year 2, 19:20 (about 117 real days); Cottage 7 Spring day 4, year 2, 15:09 (about 115 real days); Terrace pair 17, left house Spring day 4, year 2, 15:09 (about 115 real days); Terrace pair 17, right house Spring day 4, year 2, 15:09 (about 115 real days). Afterwards: RES-0040 back at Village shop 3 on Spring day 5, year 2, 09:51; RES-0106 back at Joiner's workshop 1 on Spring day 5, year 2, 08:23. |
| PASS | Nobody shops at the shut shop; they come back when it opens | Day by day: Winter day 2: 0 sold, 0 came for nothing; Winter day 3: 0 sold, 0 came for nothing; Winter day 4: 0 sold, 0 came for nothing; Winter day 5: 0 sold, 0 came for nothing; Winter day 6: 0 sold, 0 came for nothing; Winter day 7: 0 sold, 0 came for nothing; Spring day 1: 0 sold, 0 came for nothing; Spring day 2: 0 sold, 0 came for nothing; Spring day 3: 0 sold, 0 came for nothing; Spring day 4: 0 sold, 0 came for nothing; Spring day 5: 0 sold, 10 came for nothing; Spring day 6: 0 sold, 11 came for nothing. While it was shut nobody came; once open again 21 came, to shelves the flood had emptied (no cart way to its goods-in). |
| PASS | With flood harm off the same water stands round the buildings and nothing gets in | The same storm with SetFloodHarm off: the water at every corner of Water Lane's buildings matched the harm-on run half hour by half hour to the second day after; no flooding was recorded and no damage chunk is saved. |
| PASS | Flooded again before the repairs are done: the drying starts over, one claim, one excess | A second storm (30 hours from Winter day 6, year 1, 00:00): 5 places took water again while drying out; each kept one record, its repairs now end later (the last Summer day 3, year 2, 22:23), and no owner paid a second excess. |
| PASS | Invariants hold | No violations at the end (people, money, stock and the flooding records: one open record a place, in order, never upstairs, excess within the bill). |
| PASS | Same seed, same flood; a run split by a save gives the same | Two runs to the end gave identical saves; so did one saved and loaded at Winter day 3, year 1, 01:30 with the repairs under way (the damage chunk in the save). |
| PASS | Buildings out of the water's reach are untouched | Brookside without Water Lane (every house built at least 46 m from the brook), through the same storm: no flooding, no damage chunk in the save; every earlier report's hashes are unchanged (checked against the main branch). |

## Water Lane

| Place | Floor | Water on the ground at worst | Over the floor at worst | Water in, out | Floor, damage | Owner paid | Repaired by |
|---|---|---|---|---|---|---|---|
| Cottage 7 | ground | 26 cm | 11 cm | Winter day 1, year 1, 11:30 to Winter day 2, year 1, 17:00 | 72 m², £17222.40 | £250.00 | Spring day 4, year 2, 15:09 |
| Terrace pair 17, left house | ground | 26 cm | 11 cm | Winter day 1, year 1, 11:30 to Winter day 2, year 1, 17:00 | 54 m², £12916.80 | £250.00 | Spring day 4, year 2, 15:09 |
| Terrace pair 17, right house | ground | 26 cm | 11 cm | Winter day 1, year 1, 11:30 to Winter day 2, year 1, 17:00 | 54 m², £12916.80 | £250.00 | Spring day 4, year 2, 15:09 |
| Village shop 3 | ground | 28 cm | 13 cm | Winter day 1, year 1, 10:30 to Winter day 2, year 1, 18:30 | 144 m², £35452.80 | £272.20 | Spring day 5, year 2, 01:53 |
| Village shop 3, flat above the shop | first | 28 cm | (upstairs) | - | - | - | - |
| Joiner's workshop 1 | ground | 27 cm | 12 cm | Winter day 1, year 1, 11:00 to Winter day 2, year 1, 17:30 | 140 m², £33978.00 | £100.00 | Spring day 4, year 2, 19:20 |
| Cottage 8 | ground | 0 mm | dry | - | - | - | - |
| Cottage 9 | ground | 0 mm | dry | - | - | - | - |

## The storm, every three hours

| When | Hazel Brook | Over its banks | Deepest at a Water Lane building | Water over floors |
|---|---|---|---|---|
| Winter day 1, year 1, 03:00 | 3 cm | in its banks | 0 mm | - |
| Winter day 1, year 1, 06:00 | 27 cm | in its banks | 0 mm | - |
| Winter day 1, year 1, 09:00 | 72 cm | 12 cm | 12 cm | - |
| Winter day 1, year 1, 12:00 | 79 cm | 19 cm | 18 cm | Cottage 7 1 cm; Terrace pair 17, left house 1 cm; Terrace pair 17, right house 1 cm; Village shop 3 3 cm; Joiner's workshop 1 2 cm |
| Winter day 1, year 1, 15:00 | 82 cm | 22 cm | 21 cm | Cottage 7 4 cm; Terrace pair 17, left house 4 cm; Terrace pair 17, right house 4 cm; Village shop 3 6 cm; Joiner's workshop 1 5 cm |
| Winter day 1, year 1, 18:00 | 83 cm | 23 cm | 23 cm | Cottage 7 6 cm; Terrace pair 17, left house 6 cm; Terrace pair 17, right house 6 cm; Village shop 3 8 cm; Joiner's workshop 1 7 cm |
| Winter day 1, year 1, 21:00 | 85 cm | 25 cm | 24 cm | Cottage 7 7 cm; Terrace pair 17, left house 7 cm; Terrace pair 17, right house 7 cm; Village shop 3 9 cm; Joiner's workshop 1 8 cm |
| Winter day 2, year 1, 00:00 | 86 cm | 26 cm | 25 cm | Cottage 7 8 cm; Terrace pair 17, left house 8 cm; Terrace pair 17, right house 8 cm; Village shop 3 10 cm; Joiner's workshop 1 9 cm |
| Winter day 2, year 1, 03:00 | 87 cm | 27 cm | 26 cm | Cottage 7 9 cm; Terrace pair 17, left house 9 cm; Terrace pair 17, right house 9 cm; Village shop 3 11 cm; Joiner's workshop 1 10 cm |
| Winter day 2, year 1, 06:00 | 87 cm | 27 cm | 27 cm | Cottage 7 10 cm; Terrace pair 17, left house 10 cm; Terrace pair 17, right house 10 cm; Village shop 3 12 cm; Joiner's workshop 1 11 cm |
| Winter day 2, year 1, 09:00 | 88 cm | 28 cm | 27 cm | Cottage 7 10 cm; Terrace pair 17, left house 10 cm; Terrace pair 17, right house 10 cm; Village shop 3 12 cm; Joiner's workshop 1 11 cm |
| Winter day 2, year 1, 12:00 | 89 cm | 29 cm | 28 cm | Cottage 7 11 cm; Terrace pair 17, left house 11 cm; Terrace pair 17, right house 11 cm; Village shop 3 13 cm; Joiner's workshop 1 12 cm |
| Winter day 2, year 1, 15:00 | 81 cm | 21 cm | 20 cm | Cottage 7 3 cm; Terrace pair 17, left house 3 cm; Terrace pair 17, right house 3 cm; Village shop 3 5 cm; Joiner's workshop 1 4 cm |
| Winter day 2, year 1, 18:00 | 76 cm | 16 cm | 15 cm | Village shop 3 2 mm |
| Winter day 2, year 1, 21:00 | 73 cm | 13 cm | 13 cm | - |
| Winter day 3, year 1, 00:00 | 71 cm | 11 cm | 11 cm | - |
| Winter day 3, year 1, 03:00 | 70 cm | 10 cm | 10 cm | - |
| Winter day 3, year 1, 06:00 | 69 cm | 9 cm | 8 cm | - |
| Winter day 3, year 1, 09:00 | 68 cm | 8 cm | 8 cm | - |
| Winter day 3, year 1, 12:00 | 67 cm | 7 cm | 7 cm | - |

## Money

| What | Amount |
|---|---|
| Damage to Water Lane (the insurers' bill) | £112486.80 |
| Of which the owners paid (excesses) | £1122.20 |
| Village shop 3 | £35452.80 damage, £272.20 paid |
| Joiner's workshop 1 | £33978.00 damage, £100.00 paid |
| Cottage 7 | £17222.40 damage, £250.00 paid |
| Terrace pair 17, left house | £12916.80 damage, £250.00 paid |
| Terrace pair 17, right house | £12916.80 damage, £250.00 paid |

## What the village saw

| When | Place | Note |
|---|---|---|
| Winter day 1, year 1, 10:30 | Village shop 3 | flood water came in, 6 mm over the floor; shut; 84 units of stock spoiled |
| Winter day 1, year 1, 11:00 | Joiner's workshop 1 | flood water came in, 6 mm over the floor; shut |
| Winter day 1, year 1, 11:30 | Cottage 7 | flood water came in, 4 mm over the floor; the family moved upstairs |
| Winter day 1, year 1, 11:30 | Terrace pair 17, left house | flood water came in, 4 mm over the floor; the family moved upstairs |
| Winter day 1, year 1, 11:30 | Terrace pair 17, right house | flood water came in, 4 mm over the floor; the family moved upstairs |
| Winter day 2, year 1, 17:00 | Cottage 7 | the water went down after 29 hours (11 cm at its deepest): damage £17222.40, the insurer pays all but £250.00; drying out and repairs until Spring day 4, year 2, 15:09; the household lives in a caravan on the drive till then |
| Winter day 2, year 1, 17:00 | Terrace pair 17, left house | the water went down after 29 hours (11 cm at its deepest): damage £12916.80, the insurer pays all but £250.00; drying out and repairs until Spring day 4, year 2, 15:09; the household lives in a caravan on the drive till then |
| Winter day 2, year 1, 17:00 | Terrace pair 17, right house | the water went down after 29 hours (11 cm at its deepest): damage £12916.80, the insurer pays all but £250.00; drying out and repairs until Spring day 4, year 2, 15:09; the household lives in a caravan on the drive till then |
| Winter day 2, year 1, 17:30 | Joiner's workshop 1 | the water went down after 30 hours (12 cm at its deepest): damage £33978.00, the insurer pays all but £1000.00; drying out and repairs until Spring day 4, year 2, 19:20; shut till then (£100.00 of the excess paid: all they had) |
| Winter day 2, year 1, 18:30 | Village shop 3 | the water went down after 32 hours (13 cm at its deepest): damage £35452.80, the insurer pays all but £1000.00; drying out and repairs until Spring day 5, year 2, 01:53; shut till then (£272.20 of the excess paid: all they had) |
| Spring day 4, year 2, 15:30 | Cottage 7 | dried out and repaired: the household is back in from the caravan |
| Spring day 4, year 2, 15:30 | Terrace pair 17, left house | dried out and repaired: the household is back in from the caravan |
| Spring day 4, year 2, 15:30 | Terrace pair 17, right house | dried out and repaired: the household is back in from the caravan |
| Spring day 4, year 2, 19:30 | Joiner's workshop 1 | dried out and repaired: open again |
| Spring day 5, year 2, 02:00 | Village shop 3 | dried out and repaired: open again |

## Limits

- Only ground floors flood, all at the same 150 mm above the ground; no cellars, no raised thresholds, no flood doors or air-brick covers yet.
- Water gets in at once when it is over the floor; there is no seepage through walls or up through the floor, and no sandbags.
- The bill is a game curve (one rate for every kind of building and contents); the insurer always pays, and there is no flood defence, so premiums and Flood Re's eligibility rules are not modelled.
- Builders come from the towns and are not seen in the village; caravans are not drawn.
- Spoiled stock is written off, not claimed; the shop is restocked only by deliveries (and Water Lane's shop has no cart way to its goods-in, so its shelves stay empty after the flood).
- Roads, crops and farm buildings take no harm yet (closed ways only, as before).
