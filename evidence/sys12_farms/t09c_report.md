# T-09 part 3: fields and winter wheat (SYS-12)

- Fixture: t09-farms v1: Brookside (seed 0xEC0000090002) with a farmyard and two fields, watched minute by minute for a villager year and a half
- Build: ec_headless 0.1.0 (84beaaa, release, linux x86_64)
- Wall time: 508.00ms
- Checks: 12 of 12 pass

Every field grows winter wheat. The villager year's 28 days stand for the real year's 365, so the crop lives about 13 days for each of the village's, by thermal time from the village's own weather. Sowing opens in mid September and runs to the end of February (sown after early November costs 3% of the yield a village day). The wheat comes up after 150 °C days (AHDB), flowers and ripens by thermal time weighted by daylength. The farm's hands walk out to sow and harvest when it is light, dry overhead and the ground is not wet, two to a field, and walk back when it stops. Seed, fertiliser and sprays cost £600/ha (AHDB); the grain sells to the towns at £205/t (AHDB, October 2026). With flood harm on, water standing on the crop for four days of its life (two when warm) kills it where it stands (UMN Extension).

| Result | Check | Detail |
|---|---|---|
| PASS | Fields drawn from the farmyard, refused where they cannot go | Top Field added: 3.4 ha of arable worked from Farmyard 1, its gate onto Road 10; sowing opens in autumn (day 2) Brook Piece added: 2.3 ha of arable worked from Farmyard 1, its gate onto Road 7; sowing opens in autumn (day 2) The track from each gate to its road: Top Field's 12 m, Brook Piece's 12 m. Refused: across Bridge Lane: Road 9 runs through it; over the farmyard: Farmyard 1 stands there; over Top Field: it overlaps Top Field; across the brook: Hazel Brook runs through it; with its sides crossing: its sides cross; with no road in reach: no road, lane or yard within 25 m of it for a gate; with the weather off: crops grow by the weather: turn the weather on first. |
| PASS | Sown in autumn, on the first day the farm could | Sowing opens on autumn day 2 (mid September). Top Field: sowing started Autumn day 2 07:03 and was done Autumn day 2 08:30; before that, 14 half hours: it is dark. Brook Piece: sowing started Autumn day 2 09:04 and was done Autumn day 2 10:00; before that, 14 half hours: it is dark, 4 half hours: nobody free yet. |
| PASS | Up in autumn, flowering in early summer, ripe and cut in high summer | Top Field: up Autumn day 3 04:30 (in 0.8 village days, two weeks of the crop's life), flowering Summer day 1 22:30, ripe Summer day 5 21:30, harvested Summer day 6 08:00; Brook Piece: up Autumn day 3 08:00 (in 0.9 village days, two weeks of the crop's life), flowering Summer day 1 23:30, ripe Summer day 5 22:30, harvested Summer day 6 09:30. In the real year: up in October, flowering in June, ripe and cut from late July into August. |
| PASS | Work only when the ground and sky allow it | 19 bits of work, every one in a half hour the field could be worked. Over the watch, the half hours a field could not have been worked: it is dark 1782, it is drizzling 52, it is pouring 6, it is raining 68, it is snowing 8, snow is lying 4. |
| PASS | Every square metre worked by someone who walked out and was there | The farm's hands (Martha Kittow and Stanley Kittow) made 16 walks out to the fields and back. Checked minute by minute: every bit of work was done while its worker stood in the field, and each stint began with a walk out from the farmyard. Top Field: 3.4 ha sown in 2.4 hours of work, 3.4 ha cut in 2.9; Brook Piece: 2.3 ha sown in 1.9, 2.3 ha cut in 1.9 (one drill each; the combine with a second to cart the grain). They went home from the field when their shift ended. |
| PASS | A plausible harvest | Top Field gave 25.7 t from 3.4 ha (7.7 t/ha), after losses of 10%; Brook Piece gave 17.7 t from 2.3 ha (7.6 t/ha), after losses of 10%. Without losses it could give 8.5 t/ha (UK wheat: 7 to 9 t/ha in recent years, DEFRA; 7.2 in 2025). Losses: sown late, ground waterlogged while it grew, ground dry while the grain filled, rain on the ripe crop. |
| PASS | Every kilo and every penny accounted for | Grain ledger: 43.4 t harvested into the farm's store, 43.4 t sold to the merchant in the towns, 0 kg left in store. Money: £8889.82 for the grain (£205 a tonne), £3401.28 on seed, fertiliser and sprays for one sowing of 5.7 ha (£600/ha); the farm ends £1167.14 at the bank (it runs on an overdraft of up to £20,000 between harvests, and pays no business rates). The invariants (grain held equals grain harvested less sold, each store as its ledger says) held every day. |
| PASS | A wet autumn puts the sowing back | Rain held for 4 days from the opening of sowing, then the weather let go. Top Field: sowing started Winter day 1 13:33 (in the usual year Autumn day 2 07:03); what held it, half hour by half hour: 179 half hours: it is dark, 5 half hours: it is drizzling, 99 half hours: it is raining, 32 half hours: the ground is too wet to work; Brook Piece: sowing started Winter day 1 15:34 (in the usual year Autumn day 2 09:04); what held it, half hour by half hour: 179 half hours: it is dark, 5 half hours: it is drizzling, 99 half hours: it is raining, 4 half hours: nobody free yet, 32 half hours: the ground is too wet to work. Each half hour the farm looked, and said why it could not go out. |
| PASS | A long flood drowns the low end of Brook Piece (flood harm on) | Heavy rain held for 14 hours on spring day 3 of year 2, the wheat growing: Hazel Brook rose to 0.80 m (its banks are 0.60 m), over the meadow at Brook Piece's east end. 30 of its 10 m squares (all of them low enough for the water: within the meadow) were under water for more than four days of the crop's life and the wheat there died: 0.3 ha lost. Top Field, up on the plain, lost nothing. Brook Piece gave 14.6 t from the 2.0 ha left, against 16.7 t with flood harm off. What happened: Spring day 3 08:00 Brook Piece: flood water standing on 0.1 ha; Spring day 3 14:30 Brook Piece: standing water killed the crop on 0.1 ha more (0.1 ha lost in all); Spring day 3 16:00 Brook Piece: standing water killed the crop on 0.1 ha more (0.3 ha lost in all). |
| PASS | With flood harm off, the flood harms no crop | The same flood with flood harm off: no square drowned on either field, and the work was not held up by the water. Brook Piece gave 16.7 t (7.2 t/ha); Top Field 24.3 t, the same as with harm on. |
| PASS | Same seed, same farm; a run split by a save gives the same | Two runs to the end of summer gave identical saves; so did one saved and loaded at Summer day 6 09:15 (2 of the hands out in the field mid-harvest) and run on. |
| PASS | Worlds without fields are unchanged | A village with a farmyard but no fields has no farm record in its save and nothing scheduled for the fields; every earlier report's hashes are unchanged (checked against the main branch). |

## The crop's year

| Field | What | When |
|---|---|---|
| Top Field | sowing started | Autumn day 2 07:03 |
| Top Field | sown | Autumn day 2 08:30 |
| Brook Piece | sowing started | Autumn day 2 09:04 |
| Brook Piece | sown | Autumn day 2 10:00 |
| Top Field | came up | Autumn day 3 04:30 |
| Top Field | flowering | Summer day 1 22:30 |
| Top Field | ripe | Summer day 5 21:30 |
| Top Field | harvested | Summer day 6 08:00 |
| Brook Piece | came up | Autumn day 3 08:00 |
| Brook Piece | flowering | Summer day 1 23:30 |
| Brook Piece | ripe | Summer day 5 22:30 |
| Brook Piece | harvested | Summer day 6 09:30 |

## Harvests

| Year | Field | Sown | Done | Area | Grain | Yield | Losses: late / waterlogged / dry / rain | Sold for |
|---|---|---|---|---|---|---|---|---|
| usual year | Top Field | Autumn day 2 08:30 | Summer day 6 08:00 | 3.4 ha | 25.7 t | 7.7 t/ha | 0% / 0% / 10% / 0% | £5269.32 |
| usual year | Brook Piece | Autumn day 2 10:00 | Summer day 6 09:30 | 2.3 ha | 17.7 t | 7.6 t/ha | 0% / 0% / 10% / 0% | £3620.50 |
| spring flood, harm on | Top Field | Autumn day 2 08:30 | Summer day 5 12:00 | 3.4 ha | 24.3 t | 7.2 t/ha | 0% / 12% / 3% / 0% | £4976.58 |
| spring flood, harm on | Brook Piece | Autumn day 2 10:00 | Summer day 5 13:30 | 2.0 ha | 14.6 t | 7.2 t/ha | 0% / 12% / 3.1% / 0% | £2988.49 |
| spring flood, harm off | Top Field | Autumn day 2 08:30 | Summer day 5 12:00 | 3.4 ha | 24.3 t | 7.2 t/ha | 0% / 12% / 3% / 0% | £4976.58 |
| spring flood, harm off | Brook Piece | Autumn day 2 10:00 | Summer day 5 13:30 | 2.3 ha | 16.7 t | 7.2 t/ha | 0% / 12% / 3.1% / 0% | £3415.30 |

## The work, bit by bit (the first forty)

| Field | Work | Who | When | Done |
|---|---|---|---|---|
| Top Field | sowing | Martha Kittow | Autumn day 2 07:03 to 07:30 | 0.7 ha |
| Top Field | sowing | Stanley Kittow | Autumn day 2 07:03 to 07:30 | 0.7 ha |
| Top Field | sowing | Martha Kittow | Autumn day 2 07:30 to 08:00 | 0.8 ha |
| Top Field | sowing | Stanley Kittow | Autumn day 2 07:30 to 08:00 | 0.8 ha |
| Top Field | sowing | Martha Kittow | Autumn day 2 08:00 to 08:30 | 0.5 ha |
| Brook Piece | sowing | Martha Kittow | Autumn day 2 09:04 to 09:30 | 0.6 ha |
| Brook Piece | sowing | Stanley Kittow | Autumn day 2 09:04 to 09:30 | 0.6 ha |
| Brook Piece | sowing | Martha Kittow | Autumn day 2 09:30 to 10:00 | 0.8 ha |
| Brook Piece | sowing | Stanley Kittow | Autumn day 2 09:30 to 10:00 | 0.3 ha |
| Top Field | harvest | Martha Kittow | Summer day 6 06:03 to 06:30 | 0.6 ha |
| Top Field | harvest | Martha Kittow | Summer day 6 06:30 to 07:00 | 0.6 ha |
| Top Field | harvest | Stanley Kittow | Summer day 6 06:33 to 07:00 | 0.6 ha |
| Top Field | harvest | Martha Kittow | Summer day 6 07:00 to 07:30 | 0.6 ha |
| Top Field | harvest | Stanley Kittow | Summer day 6 07:00 to 07:30 | 0.6 ha |
| Top Field | harvest | Martha Kittow | Summer day 6 07:30 to 08:00 | 0.4 ha |
| Brook Piece | harvest | Martha Kittow | Summer day 6 08:34 to 09:00 | 0.5 ha |
| Brook Piece | harvest | Stanley Kittow | Summer day 6 08:34 to 09:00 | 0.5 ha |
| Brook Piece | harvest | Martha Kittow | Summer day 6 09:00 to 09:30 | 0.6 ha |
| Brook Piece | harvest | Stanley Kittow | Summer day 6 09:00 to 09:30 | 0.6 ha |

## The spring flood (harm on)

- Spring day 3 08:00 Brook Piece: flood water standing on 0.1 ha
- Spring day 3 14:30 Brook Piece: standing water killed the crop on 0.1 ha more (0.1 ha lost in all)
- Spring day 3 16:00 Brook Piece: standing water killed the crop on 0.1 ha more (0.3 ha lost in all)

## Limits

- One crop: winter wheat on every field (pasture and sheep come next; no spring crops, rotations, straw or fertiliser timing).
- The farm's machines go out with the workers but are not drawn or tracked on the roads, and the grain goes to the merchant without a lorry on the roads yet.
- The ground is the village's (one topsoil for every field); flood water is the only thing a field has of its own.
- A villager year of crops pays for four weeks of wages: farms look richer than real ones.
