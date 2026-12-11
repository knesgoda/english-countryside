# T-09 part 2: brooks, water levels and floods (SYS-13)

- Fixture: t09-brooks v1: the brook alone with the climate from seed 0xEC0000090001; Brookside (seed 0xEC0000090002)
- Build: ec_headless 0.1.0 (bd292be, release, linux x86_64)
- Wall time: 302.64ms
- Checks: 13 of 13 pass

Every half hour, the water that drained off the ground (the weather's own water balance) reaches the brook from its 12 km² of land: some within hours, most over days through the limestone, some over weeks from the springs. How much flows sets how deep it runs, by Manning's rule for the channel and, over its banks, the meadow. A road or path crossing the brook at ground level is a ford; one raised over it is a bridge, whose ends come down onto the meadow. With flood harm on, a way under 3 cm of water or more closes to people on foot and under 15 cm to cars, carts and every other vehicle (gov.uk: 15 cm of flowing water can knock a person over; the Environment Agency: 30 cm can float a family car), and opens again when the water goes down. With it off, the water rises and falls the same but stops nobody.

| Result | Check | Detail |
|---|---|---|
| PASS | The brook follows the rain | Over 503 settled days: on the 29 days with 10 mm of rain or more, the brook's highest flow (that day or the next) averaged 656 litres a second; on the 80 days after two dry days, 77. From the heaviest half hour of rain to the brook's peak took 510 minutes on a typical wet day: a few hours to half a day, as for 12 km² of limestone land, where much of the water comes through the ground. |
| PASS | Higher in winter and spring, never dry | Mean flow by season: Spring 155, Summer 82, Autumn 59, Winter 128 litres a second (the year's 106). The lowest it ran was 10 litres a second (0.03 m deep): the springs keep it going through dry summers. Like a limestone stream, it is fullest after the winter rain and lowest at the end of summer. |
| PASS | Every litre of water accounted for | Over the 20 years: 4741824 m³ drained off its 12 km² (the weather's 395 mm, every drop of it), 4782671 m³ flowed on downstream, and 37128 m³ is on its way now; it started with 77976 m³. Start, plus what came in, less what flowed out, is what it holds, to the millilitre (checked every half hour by the invariants too). |
| PASS | Floods come and go | In 17 villager years: the water over the ford was too deep to drive through 39 times (about 2 a year, mostly winter and spring), the longest for 105 hours; the brook went over its banks 3 times, the longest for 7 hours, the deepest 0.67 m (0.07 m over the banks). Every time it went back within its banks within a day. Full to the banks it carries 1362 litres a second, 12 times its usual flow. |
| PASS | The same seed gives the same brook | Two villager years run again from the same seed: every half hour's flow and depth the same (2688 half hours). Another seed gives other weather and so another brook. |
| PASS | A road across the brook is a ford or a bridge; nothing is built in it | The village street crosses at ground level, so it is a ford (its paved bed 0.10 m above the brook's); the footbridge is raised, and only its ends, on the meadow, can flood (0.78 m above the bed, the banks being 0.60 m); Bridge Lane's bridge is longer, its ends higher up the valley side (1.50 m). A cottage placed on the brook was refused ("would stand in Hazel Brook"), and so was a brook laid through a cottage ("Cottage 1 stands where the brook would run"). |
| PASS | A wet winter morning: the ford closes and people go round | Six hours of heavy rain from midnight (24 mm) on the first day of winter. From 04:30 the water over the ford was too deep for people on foot (3 cm or more), and from 06:00 too deep to drive through (15 cm); at its deepest it had 29 cm over it, the brook 0.39 m deep (its banks are 0.60 m). From 06:00 to 23:00, 203 trips were made: drivers to and from the towns went round by Bridge Lane 8 times (about 1239 m each way instead of about 391 m through the ford) and through the ford 0 times; people on foot crossed by the footbridge 77 times and through the ford 0. Nobody set off over a way the water had closed to them, or went on to one on the way. |
| PASS | A big flood: the footbridge is cut and people on foot go round too | Eighteen hours of heavy rain from midnight (72 mm, far more than the brook saw in twenty years of weather). The brook rose to 0.83 m (0.23 m over its banks); from 15:00 to 18:30 the water was over the footbridge's ends on the meadow, so people on foot went round by Bridge Lane (2 trips), and nobody crossed by the footbridge meanwhile. Bridge Lane's bridge stood clear. Nobody set off over a way the water had closed to them, or went on to one on the way. See the hours below. |
| PASS | Cut off: trips across fail, saying why, and nobody crosses | The same flood with Bridge Lane's bridge shut for repairs from 18:00 for a day: for vehicles the village is cut in two until the works end, the ford staying too deep to drive through. 6 trips across were given up, 6 of them drivers bound for the towns, each saying why (for example "could not go to the towns: Road 3 is under 52 cm of water"); people on foot had the footbridge again once the water was off its ends (from 18:30). Nobody crossed a way the water had closed to them, setting off or on the way, and nobody appeared on the other side without going there. |
| PASS | When the rain stops, the water goes down | The big flood with the weather turned off at 18:00, so no more rain: the brook was back within its banks 8 hours later and every way was open again after 8 days (the limestone drains slowly, so the ford stays deep for a while). No water is left standing without a cause. |
| PASS | Flood harm off: the water rises just the same and stops nobody | The big flood again with flood harm turned off (a journaled command): the brook rose and fell exactly as with it on (every store, flow and depth the same), no way was closed, and everyone's day to noon the next day, every household and every car, was the same as in Brookside built without a brook at all. With harm on, it was not (people went round). |
| PASS | The same water and the same village however the run is split | The wet morning from 06:00 to 14:00 (the ford closed, people going round), run straight through, seven minutes at a time, and saved and loaded every two hours: state hashes 348445b961dfc553, 348445b961dfc553, 348445b961dfc553. |
| PASS | A world without a brook has no water | A blank map with the weather on for two days: no water save chunk, no water steps, nothing closed. Every earlier report and save is the same as before this section (checked against main). |

## The brook alone: 20 villager years (the first two let settle)

| Season | Mean flow | Lowest | Highest | Mean depth | Too deep to drive the ford | Half hours over its banks |
|---|---|---|---|---|---|---|
| Spring | 155 l/s | 12 l/s | 2016 l/s | 0.14 m | 11.9% of the time | 18 |
| Summer | 82 l/s | 11 l/s | 778 l/s | 0.09 m | 5.2% of the time | 0 |
| Autumn | 59 l/s | 10 l/s | 873 l/s | 0.07 m | 4.8% of the time | 0 |
| Winter | 128 l/s | 10 l/s | 1846 l/s | 0.12 m | 11.6% of the time | 8 |

Mean flow 106 litres a second; full to the banks 1362.

## Brookside, a wet winter morning: trips over or round the brook

| Set off | Who | How | From | To | Way | Length |
|---|---|---|---|---|---|---|
| 06:19 | Florence Quarrie | on foot | Terrace pair 1, left house | Carrier's yard 1 | the footbridge | 299 m |
| 06:32 | Frank Bellamy | by car | Terrace pair 6, left house | the towns | round by Bridge Lane | 1262 m |
| 06:32 | Amos Bramley | by car | Terrace pair 8, left house | the towns | round by Bridge Lane | 1221 m |
| 06:49 | Thea Quarrie | on foot | Terrace pair 1, left house | Village shop 2 | the footbridge | 331 m |
| 07:47 | Florence Marlow | on foot | Terrace pair 2, left house | Village school 1 | the footbridge | 417 m |
| 07:47 | Ralph Nettleton | on foot | Terrace pair 2, right house | Village school 1 | the footbridge | 423 m |
| 08:22 | Ivy Bramley | on foot | Cottage 1 | Village school 1 | the footbridge | 448 m |
| 08:22 | Nell Bramley | on foot | Cottage 1 | Village school 1 | the footbridge | 448 m |
| 08:22 | Ernest Bramley | on foot | Cottage 1 | Village school 1 | the footbridge | 448 m |
| 08:22 | Edwin Marlow | on foot | Terrace pair 1, right house | Village school 1 | the footbridge | 438 m |
| 08:22 | Albert Marlow | on foot | Terrace pair 1, right house | Village school 1 | the footbridge | 438 m |
| 08:22 | Violet Marlow | on foot | Terrace pair 2, left house | Village school 1 | the footbridge | 417 m |
| 08:22 | Leonard Marlow | on foot | Terrace pair 2, left house | Village school 1 | the footbridge | 417 m |
| 08:22 | Harold Marlow | on foot | Terrace pair 2, left house | Village school 1 | the footbridge | 417 m |
| 08:22 | Winifred Nettleton | on foot | Terrace pair 2, right house | Village school 1 | the footbridge | 423 m |
| 08:22 | Daisy Nettleton | on foot | Terrace pair 2, right house | Village school 1 | the footbridge | 423 m |
| 08:22 | Nell Nettleton | on foot | Terrace pair 2, right house | Village school 1 | the footbridge | 423 m |
| 08:23 | Wilf Heddle | on foot | Terrace pair 4, right house | Village school 1 | the footbridge | 378 m |
| 08:23 | Imogen Heddle | on foot | Terrace pair 4, right house | Village school 1 | the footbridge | 378 m |
| 08:32 | Ivy Bramley | on foot | Village school 1 | Cottage 1 | the footbridge | 448 m |
| 08:32 | Ernest Bramley | on foot | Village school 1 | Cottage 1 | the footbridge | 448 m |
| 08:32 | Ada Bramley | on foot | Cottage 1 | Village school 1 | the footbridge | 448 m |
| 08:32 | Edwin Marlow | on foot | Village school 1 | Terrace pair 1, right house | the footbridge | 438 m |
| 08:32 | Thea Marlow | on foot | Terrace pair 1, right house | Village school 1 | the footbridge | 438 m |
| 08:32 | Violet Marlow | on foot | Village school 1 | Terrace pair 2, left house | the footbridge | 417 m |
| 08:32 | Winifred Nettleton | on foot | Village school 1 | Terrace pair 2, right house | the footbridge | 423 m |
| 08:32 | Daisy Nettleton | on foot | Village school 1 | Terrace pair 2, right house | the footbridge | 423 m |
| 08:32 | Frank Pitman | on foot | Village shop 1, flat above the shop | Village school 1 | the footbridge | 423 m |
| 08:32 | Ada Marlow | by car | Terrace pair 7, left house | the towns | round by Bridge Lane | 1247 m |
| 08:32 | Rose Bellamy | by car | Terrace pair 8, right house | the towns | round by Bridge Lane | 1227 m |
| 08:33 | Wilf Heddle | on foot | Village school 1 | Terrace pair 4, right house | the footbridge | 378 m |
| 08:33 | Clara Heddle | on foot | Terrace pair 4, right house | Village school 1 | the footbridge | 378 m |
| 14:07 | Neville Nettleton | on foot | Terrace pair 10, right house | Terrace pair 2, right house | the footbridge | 302 m |
| 14:10 | Olive Nettleton | on foot | Terrace pair 10, right house | Terrace pair 2, right house | the footbridge | 302 m |
| 14:18 | Clara Marlow | on foot | Cottage 3 | Terrace pair 1, right house | the footbridge | 221 m |
| 14:20 | Thea Pitman | on foot | Cottage 5 | Village shop 1, flat above the shop | the footbridge | 333 m |
| 14:23 | Mabel Pitman | on foot | Cottage 5 | Village shop 1, flat above the shop | the footbridge | 333 m |
| 15:00 | Frank Bellamy | by car | the towns | Terrace pair 6, left house | round by Bridge Lane | 1262 m |
| 15:00 | Amos Bramley | by car | the towns | Terrace pair 8, left house | round by Bridge Lane | 1221 m |
| 15:07 | Ivy Bramley | on foot | Cottage 1 | Village school 1 | the footbridge | 448 m |
| 15:07 | Ernest Bramley | on foot | Cottage 1 | Village school 1 | the footbridge | 448 m |
| 15:07 | Violet Marlow | on foot | Terrace pair 2, left house | Village school 1 | the footbridge | 417 m |
| 15:07 | Winifred Nettleton | on foot | Terrace pair 2, right house | Village school 1 | the footbridge | 423 m |
| 15:07 | Daisy Nettleton | on foot | Terrace pair 2, right house | Village school 1 | the footbridge | 423 m |
| 15:08 | Wilf Heddle | on foot | Terrace pair 4, right house | Village school 1 | the footbridge | 378 m |
| 15:12 | Neville Nettleton | on foot | Terrace pair 2, right house | Terrace pair 10, right house | the footbridge | 302 m |
| 15:15 | Ada Bramley | on foot | Village school 1 | Cottage 1 | the footbridge | 448 m |
| 15:15 | Thea Marlow | on foot | Village school 1 | Terrace pair 1, right house | the footbridge | 438 m |
| 15:15 | Frank Pitman | on foot | Village school 1 | Village shop 1, flat above the shop | the footbridge | 423 m |
| 15:15 | Clara Heddle | on foot | Village school 1 | Terrace pair 4, right house | the footbridge | 378 m |
| 15:15 | Olive Nettleton | on foot | Terrace pair 2, right house | Terrace pair 10, right house | the footbridge | 302 m |
| 15:20 | Ivy Bramley | on foot | Village school 1 | Cottage 1 | the footbridge | 448 m |
| 15:20 | Nell Bramley | on foot | Village school 1 | Cottage 1 | the footbridge | 448 m |
| 15:20 | Ernest Bramley | on foot | Village school 1 | Cottage 1 | the footbridge | 448 m |
| 15:20 | Violet Marlow | on foot | Village school 1 | Terrace pair 2, left house | the footbridge | 417 m |
| 15:20 | Leonard Marlow | on foot | Village school 1 | Terrace pair 2, left house | the footbridge | 417 m |
| 15:20 | Harold Marlow | on foot | Village school 1 | Terrace pair 2, left house | the footbridge | 417 m |
| 15:20 | Winifred Nettleton | on foot | Village school 1 | Terrace pair 2, right house | the footbridge | 423 m |
| 15:20 | Daisy Nettleton | on foot | Village school 1 | Terrace pair 2, right house | the footbridge | 423 m |
| 15:20 | Nell Nettleton | on foot | Village school 1 | Terrace pair 2, right house | the footbridge | 423 m |
| 15:20 | Wilf Heddle | on foot | Village school 1 | Terrace pair 4, right house | the footbridge | 378 m |
| 15:20 | Imogen Heddle | on foot | Village school 1 | Terrace pair 4, right house | the footbridge | 378 m |
| 15:22 | Clara Marlow | on foot | Terrace pair 1, right house | Cottage 3 | the footbridge | 221 m |
| 15:25 | Thea Pitman | on foot | Village shop 1, flat above the shop | Cottage 5 | the footbridge | 333 m |
| 15:27 | Frank Bellamy | on foot | Terrace pair 6, left house | Village shop 1 | the footbridge | 202 m |
| 15:28 | Mabel Pitman | on foot | Village shop 1, flat above the shop | Cottage 5 | the footbridge | 333 m |
| 15:46 | Florence Quarrie | on foot | Village shop 2 | Terrace pair 1, left house | the footbridge | 331 m |
| 15:46 | Frank Bellamy | on foot | Village shop 1 | Terrace pair 6, left house | the footbridge | 202 m |
| 16:00 | Florence Marlow | on foot | Village school 1 | Terrace pair 2, left house | the footbridge | 417 m |
| 16:00 | Ralph Nettleton | on foot | Village school 1 | Terrace pair 2, right house | the footbridge | 423 m |
| 17:00 | Ada Marlow | by car | the towns | Terrace pair 7, left house | round by Bridge Lane | 1247 m |
| 17:00 | Rose Bellamy | by car | the towns | Terrace pair 8, right house | round by Bridge Lane | 1227 m |
| 17:27 | Ada Marlow | on foot | Terrace pair 7, left house | Village shop 1 | the footbridge | 217 m |
| 17:27 | Rose Bellamy | on foot | Terrace pair 8, right house | Village shop 1 | the footbridge | 237 m |
| 17:46 | Ada Marlow | on foot | Village shop 1 | Terrace pair 7, left house | the footbridge | 217 m |
| 17:46 | Rose Bellamy | on foot | Village shop 1 | Terrace pair 8, right house | the footbridge | 237 m |
| 19:00 | Thea Quarrie | on foot | Village shop 2 | Pub 1 | the footbridge | 246 m |
| 19:31 | Mabel Pitman | on foot | Cottage 5 | Pub 1 | the footbridge | 257 m |
| 19:38 | Amos Bramley | on foot | Terrace pair 8, left house | Pub 1 | the footbridge | 187 m |
| 19:38 | Neville Nettleton | on foot | Terrace pair 10, right house | Pub 1 | the footbridge | 226 m |
| 19:59 | Rose Bellamy | on foot | Terrace pair 8, right house | Pub 1 | the footbridge | 181 m |
| 21:47 | Neville Nettleton | on foot | Pub 1 | Terrace pair 10, right house | the footbridge | 226 m |
| 21:51 | Mabel Pitman | on foot | Pub 1 | Cottage 5 | the footbridge | 257 m |
| 22:09 | Rose Bellamy | on foot | Pub 1 | Terrace pair 8, right house | the footbridge | 181 m |
| 22:11 | Amos Bramley | on foot | Pub 1 | Terrace pair 8, left house | the footbridge | 187 m |

## Brookside, the big flood, every three hours

| Time | Depth | Flow (l/s) | Brook | Closed |
|---|---|---|---|---|
| Day 22 00:00 | 0.03 m | 11 | within its banks | nothing |
| Day 22 03:00 | 0.03 m | 11 | within its banks | nothing |
| Day 22 06:00 | 0.22 m | 265 | within its banks | Service lane 1: 12 cm of water, closed to people on foot since Day 22 04:30; Service lane 4: 12 cm of water, closed to people on foot since Day 22 04:30; Road 3: 12 cm of water, closed to people on foot since Day 22 04:30 |
| Day 22 09:00 | 0.70 m | 2481 | over its banks | Service lane 1: 60 cm of water, closed to everyone since Day 22 04:30; Service lane 4: 60 cm of water, closed to everyone since Day 22 04:30; Road 3: 60 cm of water, closed to everyone since Day 22 04:30 |
| Day 22 12:00 | 0.78 m | 3826 | over its banks | Service lane 1: 68 cm of water, closed to everyone since Day 22 04:30; Service lane 4: 68 cm of water, closed to everyone since Day 22 04:30; Road 3: 68 cm of water, closed to everyone since Day 22 04:30 |
| Day 22 15:00 | 0.81 m | 4511 | over its banks | Service lane 1: 71 cm of water, closed to everyone since Day 22 04:30; Service lane 4: 71 cm of water, closed to everyone since Day 22 04:30; Road 3: 71 cm of water, closed to everyone since Day 22 04:30 |
| Day 22 18:00 | 0.83 m | 4929 | over its banks | Service lane 1: 73 cm of water, closed to everyone since Day 22 04:30; Service lane 2: 4 cm of water, closed to people on foot since Day 22 15:00; Service lane 4: 73 cm of water, closed to everyone since Day 22 04:30; Service lane 5: 4 cm of water, closed to people on foot since Day 22 15:00; Road 4: 4 cm of water, closed to people on foot since Day 22 15:00; Footpath 1: 4 cm of water, closed to people on foot since Day 22 15:00; Footpath 2: 4 cm of water, closed to people on foot since Day 22 15:00; Road 3: 73 cm of water, closed to everyone since Day 22 04:30; Footpath 3: 4 cm of water, closed to people on foot since Day 22 15:00 |
| Day 22 21:00 | 0.75 m | 3303 | over its banks | Service lane 1: 65 cm of water, closed to everyone since Day 22 04:30; Service lane 4: 65 cm of water, closed to everyone since Day 22 04:30; Road 3: 65 cm of water, closed to everyone since Day 22 04:30 |
| Day 23 00:00 | 0.69 m | 2326 | over its banks | Service lane 1: 59 cm of water, closed to everyone since Day 22 04:30; Service lane 4: 59 cm of water, closed to everyone since Day 22 04:30; Road 3: 59 cm of water, closed to everyone since Day 22 04:30 |
| Day 23 03:00 | 0.65 m | 1849 | over its banks | Service lane 1: 55 cm of water, closed to everyone since Day 22 04:30; Service lane 4: 55 cm of water, closed to everyone since Day 22 04:30; Road 3: 55 cm of water, closed to everyone since Day 22 04:30 |
| Day 23 06:00 | 0.63 m | 1584 | over its banks | Service lane 1: 53 cm of water, closed to everyone since Day 22 04:30; Service lane 4: 53 cm of water, closed to everyone since Day 22 04:30; Road 3: 53 cm of water, closed to everyone since Day 22 04:30 |
| Day 23 09:00 | 0.61 m | 1415 | over its banks | Service lane 1: 51 cm of water, closed to everyone since Day 22 04:30; Service lane 4: 51 cm of water, closed to everyone since Day 22 04:30; Road 3: 51 cm of water, closed to everyone since Day 22 04:30 |
| Day 23 12:00 | 0.58 m | 1291 | within its banks | Service lane 1: 48 cm of water, closed to everyone since Day 22 04:30; Service lane 4: 48 cm of water, closed to everyone since Day 22 04:30; Road 3: 48 cm of water, closed to everyone since Day 22 04:30 |

## Cut off (Bridge Lane shut as well): trips given up, the first twelve

- Day 23 06:32 Amos Bramley: could not go to the towns: Road 3 is under 52 cm of water
- Day 23 06:32 Frank Bellamy: could not go to the towns: Road 3 is under 52 cm of water
- Day 23 07:32 Albert Vowles: could not go to the towns: Road 3 is under 51 cm of water
- Day 23 08:32 Rose Bellamy: could not go to the towns: Road 3 is under 51 cm of water
- Day 23 08:32 Ada Marlow: could not go to the towns: Road 3 is under 51 cm of water
- Day 23 09:32 Frank Moxey: could not go to the towns: Road 3 is under 50 cm of water

## Notes

- Brookside: 102 people in 40 homes (27 west of the brook, 13 east), the school and a shop west, the pub and the other shop east, 6 households on the west side driving to work in the towns. Built with ordinary commands; the brook was added before the newcomers came. Seed 0xEC0000090002.
- The brook: 2.50 m wide, banks 0.60 m high, a meadow 20 m wide either side rising 1 in 100, then the valley side 1 in 12 up to the village's ground; its bed falls 2 m a kilometre. Of the water that drains off the ground, 30% reaches it within hours, 50% over days through the limestone and the rest through the springs over weeks. Full to the banks it carries 1362 litres a second.
- Not yet (later sections): water in houses and people moving out, crops and fields under water, drains, culverts and flood defences, brooks joining, the flood plain holding back water, someone already on the very piece of road the water closes turning round before it (they go on through), thunderstorms.
