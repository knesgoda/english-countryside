# T-09 part 4: pasture and sheep (SYS-12)

- Fixture: t09-sheep v1: Brookside (seed 0xEC0000090002), its farm with a third field, two of the three put down to grass and a flock of 30 ewes, watched minute by minute from the flock's arrival to the second winter
- Build: ec_headless 0.1.0 (c0eb635, release, linux x86_64)
- Wall time: 424.04ms
- Checks: 16 of 16 pass

Grass grows by AHDB's growth curve for England, day by day, with the village's own weather on top: nothing below 5 °C or under snow, half on dry or waterlogged ground. Every sheep is its own animal. Each eats its allowance of dry matter for its stage of the year (AHDB), grazing down to 1,200 kg DM/ha, then hay. Farm workers look round the flock every day and move it on foot between pastures. The rams go in in October, the ewes lamb 145 days after conceiving (NSA), the lambs grow and are sold at 40 kg live.

| Result | Check | Detail |
|---|---|---|
| PASS | Bare fields go down to grass, at £375/ha, in April to September; what cannot be done is refused with the reason | New leys on Brook Piece (2.3 ha, £865.80) and Home Close (1.3 ha, £499.50) (AHDB: a full reseed with ploughing, £375/ha). add Home Close: done: "Home Close added: 1.3 ha of arable worked from Farmyard 1, its gate onto Road 9; sowing opens in autumn (day 2)"; grass on Brook Piece in March: refused, "grass is sown from April to September (Spring day 3 to Autumn day 2)"; grass on Brook Piece: done: "Brook Piece put down to grass: 2.3 ha of new ley for £865.80"; grass on Home Close: done: "Home Close put down to grass: 1.3 ha of new ley for £499.50"; buy the flock: done: "Farmyard 1 bought 30 shearling ewes and a ram for £7942.00, onto Brook Piece"; grass on Home Close again: refused, "Home Close is already pasture"; plough up the pasture the flock is on: refused, "the flock is on Brook Piece"; buy 25 more ewes: refused, "its pastures (3.6 ha) carry 50 ewes at most; it keeps 30"; move the flock to Top Field: refused, "Top Field is not one of the farm's pastures"; plough up the empty pasture: done: "Home Close ploughed up for arable: 2,589 kg DM/ha of grass (3,449 kg in all) ploughed in"; grass on Top Field, sown with wheat: refused, "Top Field has a crop in the ground (winter wheat, growing)". |
| PASS | The grass grows by AHDB's curve for England and the village's own weather, half hour by half hour | 3516 pasture half hours checked against the rule: 1338 grew in full by the curve, 654 grew nothing (below 5 °C or under snow), 1524 grew half (dry ground), 0 grew half (waterlogged), 0 had flood water on part of the field (that part grew nothing). Month by month in the table below. |
| PASS | Every gram of grass is accounted for: what grew, less what was eaten and what died back, is what stands | Checked every half hour of the watch (1758 of them) and in total since sowing (dry matter): Brook Piece: grew 21,825 kg, eaten 12,537 kg, died back 5,771 kg, standing 3,516 kg; Home Close: grew 12,591 kg, eaten 7,087 kg, died back 3,905 kg, standing 1,598 kg. |
| PASS | The flock is bought: 30 shearling ewes and a ram, each its own animal, at market prices | 30 shearling ewes at £226.00 (FWI, September 2025) and 1 ram at £1162.00 (FWI: NSA Builth Wells ram sale, 21 September 2026), £7942.00 in all, put onto Brook Piece (the pasture with the most grass). Each has its own number (0000 to 0030), is 18 months old and is in the sheep ledger (31 head in). The pastures carry 14 ewes a hectare at most: 50 for 3.6 ha of pasture. |
| PASS | Each sheep eats its allowance for its stage of the year (AHDB) | Ewe 0001's year, sampled from the watch, in the table below: 1.5% of her weight a day when dry or early in lamb, 3% when flushed for the ram, 2% in the last six weeks, 3% suckling twins for six weeks, 2.5% to weaning. Lambs eat grass from three weeks old at 4% of their weight, the ram 1.5%. |
| PASS | They graze down to 1,200 kg DM/ha and no lower; hay, bought by the tonne, makes up the rest | In 1536 half hours of grazing the pasture was never taken below 1,200 kg DM/ha (AHDB's residual for ewes with low needs); in the 704 it ran out, they ate hay. Since bought they ate 27 t of dry matter: 71% grass, 29% hay (39 bales, 10 t of hay bought at £105/t, BHSMA: £1050.00), 0.0% short (0 half hours). |
| PASS | The flock is moved by a farm worker on foot, and is never anywhere it was not driven to | 9 moves, each by a worker who walked out from the farmyard, gathered the flock and drove it along the roads to the other pasture's gate (36 minutes on the road in all, the flock going with the worker minute by minute), then walked back. Every change of the flock's place in 52741 minutes watched was such a drive. They moved when the grass fell below 1,500 kg DM/ha and the other pasture had 2,000 or more, or when it was grazed out and the other had more. |
| PASS | The flock is looked at every day: on Sundays by the farmer from home, at lambing every three hours | 51 visits to the flock in 36 days, none missed; 8 of them on days nobody works, the farmer walking out from home; on each of the 4 days lambs were born, three or more visits. |
| PASS | The rams go in in October; scanning 80 days later; barren ewes are sold | The ram went in with 30 ewes at Autumn day 4, year 1, 08:00 (October) for two cycles, 34 days; 30 conceived, on days spread over those 34. Scanned at Winter day 3, year 1, 12:00: "scanned: 30 ewes carrying 58 lambs (193%); none barren" (193% carried, near AHDB's figures for lowland flocks); the 0 barren sold at £143.00 a head (FAS, April 2026). |
| PASS | Lambing comes 145 days after conception, in March and April, with losses and lambs reared per ewe as real flocks | Every one of the 58 lambs was born exactly 145 days after its mother conceived (NSA: about 145 days), from Spring day 1, year 2, 11:48 to Spring day 4, year 2, 01:26 (March and April). 6 died at birth (10%; AHDB: 10 to 12% lost from scanning to rearing), 52 reared: 173% of the 30 ewes put to the ram (AHDB: 155 to 170% for outdoor flocks doing well). |
| PASS | Lambs grow at 300 g a day on milk and 200 on grass, and are sold at 40 kg, five to eight months old | 52 lambs sold fit at 40 kg or more (52 in all, 41.1 kg on average, £6940.99), at 325p/kg live (FWI, October 2026), 5.3 to 5.7 months old (NSA: about 40 kg at five to eight months). Each weighed what 2.5 kg at birth, 300 g a day to weaning at eight weeks and 200 after gives, within 0.5%. |
| PASS | No sheep appears or vanishes: bought and born, less sold and died, is the flock, minute by minute | 31 bought + 58 born - 52 sold - 6 died = 31 alive, every minute of the watch and in the sheep ledger; every sheep gone has its day and reason (6 died at birth, 52 sold fit). Invariants held every day. |
| PASS | Five years on: ewes culled at five after four crops of lambs, shearlings bought in to keep the flock at 30 | Run on to Autumn day 2, year 5, 00:00: 23 ewes sold as culls in the September round at £143.00 a head, all five years old or more, ewe 0000 having had 4 crops of lambs; 31 shearlings bought in over the years for culls, the barren and the dead, the flock at 30 ewes. All told: 62 bought, 208 born, 203 sold, 19 died; 164 visits to the flock, 29 moves. |
| PASS | Told to move the flock, the farm sends a worker to drive it; with flood water on its pasture it is moved to dry ground | MoveFlock to where it was: "the flock is already on Brook Piece"; to Home Close: "the flock is to go to Home Close", and Martha Kittow drove them there (Winter day 1, year 1, 09:30 to Winter day 1, year 1, 09:34). Heavy rain through a winter night (14 hours) while the flock wintered on Brook Piece: flood water stood on it from Winter day 1, year 1, 08:01, and Martha Kittow moved the flock to Home Close (Winter day 1, year 1, 08:30 to Winter day 1, year 1, 08:34). |
| PASS | Same seed, same flock; a run split by a save gives the same | Two runs to the end gave identical saves; so did one saved and loaded at Autumn day 4, year 1, 15:33 with the flock on the road, and run on. |
| PASS | Worlds without pasture are unchanged | A farm with fields but no pasture (the T-09 part 3 farm) has no sheep record in its save; every earlier report's hashes are unchanged (checked against the main branch). |

## The grass, month by month

What grew on each pasture in the months watched (kg DM/ha/day; a month watched in both years counts both), against AHDB's curve (the curve's figure is each month's middle; the weather took off the rest).

| Pasture | Month | Half hours | Grew | AHDB |
|---|---|---|---|---|
| Brook Piece | March | 115 | 10.1 | 10 |
| Brook Piece | April | 111 | 23.6 | 25 |
| Brook Piece | May | 110 | 40.0 | 45 |
| Brook Piece | June | 115 | 24.3 | 30 |
| Brook Piece | July | 111 | 11.2 | 20 |
| Brook Piece | August | 140 | 13.6 | 30 |
| Brook Piece | September | 230 | 10.3 | 20 |
| Brook Piece | October | 222 | 9.2 | 15 |
| Brook Piece | November | 220 | 5.8 | 10 |
| Brook Piece | December | 163 | 2.6 | 5 |
| Brook Piece | January | 111 | 0.2 | 0 |
| Brook Piece | February | 110 | 2.6 | 5 |
| Home Close | March | 115 | 10.1 | 10 |
| Home Close | April | 111 | 23.6 | 25 |
| Home Close | May | 110 | 39.9 | 45 |
| Home Close | June | 115 | 24.3 | 30 |
| Home Close | July | 111 | 11.2 | 20 |
| Home Close | August | 140 | 13.6 | 30 |
| Home Close | September | 230 | 10.3 | 20 |
| Home Close | October | 222 | 9.2 | 15 |
| Home Close | November | 220 | 5.8 | 10 |
| Home Close | December | 163 | 2.6 | 5 |
| Home Close | January | 111 | 0.2 | 0 |
| Home Close | February | 110 | 2.6 | 5 |

## A ewe's year

| Stage | When | Allowance (of her weight a day) | Dry matter a day | |
|---|---|---|---|---|
| flushed, before the ram goes in | Autumn day 4, year 1, 02:00 | 3.0% | 2.10 kg | as AHDB |
| in lamb (early and mid pregnancy) | Autumn day 7, year 1, 17:39 | 1.5% | 1.05 kg | as AHDB |
| the last six weeks before lambing | Spring day 1, year 2, 01:02 | 2.0% | 1.40 kg | as AHDB |
| suckling twins, first six weeks | Spring day 4, year 2, 02:53 | 3.0% | 2.10 kg | as AHDB |
| suckling, six weeks to weaning | Spring day 6, year 2, 08:25 | 2.5% | 1.75 kg | as AHDB |
| weaned, dry | Spring day 7, year 2, 23:11 | 1.5% | 1.05 kg | as AHDB |

## Moving the flock (the first twelve)

| Job | Worker | Set off | With the flock | From, to | On the road | Why |
|---|---|---|---|---|---|---|
| move | Martha Kittow | Autumn day 4, year 1, 15:00 | Autumn day 4, year 1, 15:30 | Brook Piece to Home Close | 4 min | grazed down to 1,494 kg DM/ha; Home Close has 2,206 |
| move | Martha Kittow | Autumn day 7, year 1, 11:30 | Autumn day 7, year 1, 12:00 | Home Close to Brook Piece | 4 min | grazed out; Brook Piece has 1,732 |
| move | Martha Kittow | Spring day 2, year 2, 11:00 | Spring day 2, year 2, 11:30 | Brook Piece to Home Close | 4 min | grazed out; Home Close has 1,603 |
| move | Martha Kittow | Spring day 4, year 2, 06:30 | Spring day 4, year 2, 07:00 | Home Close to Brook Piece | 4 min | grazed out; Brook Piece has 1,608 |
| move | Martha Kittow | Spring day 6, year 2, 13:30 | Spring day 6, year 2, 14:00 | Brook Piece to Home Close | 4 min | grazed down to 1,396 kg DM/ha; Home Close has 2,004 |
| move | Martha Kittow | Summer day 1, year 2, 06:00 | Summer day 1, year 2, 06:30 | Home Close to Brook Piece | 4 min | grazed down to 1,464 kg DM/ha; Brook Piece has 2,146 |
| move | Martha Kittow | Summer day 4, year 2, 06:00 | Summer day 4, year 2, 06:30 | Brook Piece to Home Close | 4 min | grazed out; Home Close has 1,955 |
| move | Martha Kittow | Summer day 7, year 2, 08:00 | Summer day 7, year 2, 08:30 | Home Close to Brook Piece | 4 min | grazed out; Brook Piece has 1,677 |
| move | Martha Kittow | Autumn day 3, year 2, 07:30 | Autumn day 3, year 2, 08:00 | Brook Piece to Home Close | 4 min | grazed out; Home Close has 1,605 |

## Lamb sales

| When | What |
|---|---|
| Summer day 7, year 2, 08:00 | 13 lambs sold fit (average 40.7 kg live) for £1720.76 |
| Autumn day 1, year 2, 08:00 | 25 lambs sold fit (average 41.2 kg live) for £3349.29 |
| Autumn day 2, year 2, 08:00 | 13 lambs sold fit (average 41.0 kg live) for £1732.86 |
| Autumn day 3, year 2, 08:00 | 1 lamb sold fit (average 42.5 kg live) for £138.08 |

## The flock's money

| What | In (out) |
|---|---|
| hay | -£1050.00 |
| lambs sold | £6940.99 |
| sheep bought | -£7942.00 |

## The flock's year

| When | What |
|---|---|
| Spring day 4, year 1, 09:00 | Brook Piece: put down to grass: ploughed and a new ley drilled (£865.80) |
| Spring day 4, year 1, 09:00 | Home Close: put down to grass: ploughed and a new ley drilled (£499.50) |
| Summer day 7, year 1, 09:00 | bought 30 shearling ewes and a ram for £7942.00, onto Brook Piece |
| Autumn day 4, year 1, 08:00 | the ram went in with 30 ewes |
| Autumn day 4, year 1, 15:34 | Martha Kittow moved the flock from Brook Piece to Home Close (grazed down to 1,494 kg DM/ha; Home Close has 2,206) |
| Autumn day 7, year 1, 12:04 | Martha Kittow moved the flock from Home Close to Brook Piece (grazed out; Brook Piece has 1,732) |
| Winter day 3, year 1, 12:00 | scanned: 30 ewes carrying 58 lambs (193%); none barren |
| Spring day 2, year 2, 08:00 | lambing: 10 ewes lambed since yesterday morning, 21 lambs born, 3 died |
| Spring day 2, year 2, 11:34 | Martha Kittow moved the flock from Brook Piece to Home Close (grazed out; Home Close has 1,603) |
| Spring day 3, year 2, 08:00 | lambing: 13 ewes lambed since yesterday morning, 25 lambs born, 2 died |
| Spring day 4, year 2, 07:04 | Martha Kittow moved the flock from Home Close to Brook Piece (grazed out; Brook Piece has 1,608) |
| Spring day 4, year 2, 08:00 | lambing: 7 ewes lambed since yesterday morning, 12 lambs born, 1 died |
| Spring day 6, year 2, 14:04 | Martha Kittow moved the flock from Brook Piece to Home Close (grazed down to 1,396 kg DM/ha; Home Close has 2,004) |
| Summer day 1, year 2, 06:34 | Martha Kittow moved the flock from Home Close to Brook Piece (grazed down to 1,464 kg DM/ha; Brook Piece has 2,146) |
| Summer day 4, year 2, 06:34 | Martha Kittow moved the flock from Brook Piece to Home Close (grazed out; Home Close has 1,955) |
| Summer day 7, year 2, 08:00 | 13 lambs sold fit (average 40.7 kg live) for £1720.76 |
| Summer day 7, year 2, 08:34 | Martha Kittow moved the flock from Home Close to Brook Piece (grazed out; Brook Piece has 1,677) |
| Autumn day 1, year 2, 08:00 | 25 lambs sold fit (average 41.2 kg live) for £3349.29 |
| Autumn day 2, year 2, 08:00 | 13 lambs sold fit (average 41.0 kg live) for £1732.86 |
| Autumn day 3, year 2, 08:00 | 1 lamb sold fit (average 42.5 kg live) for £138.08 |
| Autumn day 3, year 2, 08:04 | Martha Kittow moved the flock from Brook Piece to Home Close (grazed out; Home Close has 1,605) |
| Autumn day 4, year 2, 08:00 | the ram went in with 30 ewes |

## The winter flood

- Winter day 1, year 1, 08:34: Martha Kittow moved the flock from Brook Piece to Home Close (flood water on the pasture)

## Limits

- One breed of ewe (a Mule type, 70 kg) and one of ram (90 kg); ewes keep one weight all year (no body condition).
- Rams are kept with the ewes all year but only work in October.
- Water troughs and shelter are taken as there; lambs born in cold rain or snow die more often, but nothing else follows from shelter.
- Hay, bought sheep and sold lambs come and go without lorries on the roads; dead sheep are not collected.
- A flock on the road is not yet seen by drivers (no sheep in the traffic) and does not graze the verges.
- The flock eats as one: a short flock is short for every sheep alike.
- Lambs are sold to the towns, not yet to the village butcher or shop.
