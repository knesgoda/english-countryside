# T-09 part 1: weather, seasons and the ground (SYS-13)

- Fixture: t09-weather v1: the climate from seed 0xEC0000090001; the village is g1-paired-worlds v1 (seed 0xEC0000220001)
- Build: ec_headless 0.1.0 (a57ceab, release, linux x86_64)
- Wall time: 80.84ms
- Checks: 16 of 16 pass

The weather is worked out every half hour from the seed and what came before it: spells of one to twelve hours, each drawn from what usually follows the last in that season; temperatures from the season's usual highs and lows through the day, with each spell's air a little warmer or colder; rain falls as snow at 1 °C or below; mist on calm, damp autumn and winter nights; sunrise and sunset for each of the villager year's 28 days (each standing for about 13 days of the real year, spring day 1 in early March, summer time from spring day 3 to autumn day 4). The top of the ground holds up to 40 mm of water: rain soaks in, the sun and wind dry it in daylight, the surplus drains away to the brooks. Someone setting off from home for an outing for pleasure decides at the door whether the weather puts them off; nothing they must do waits for the weather.

| Result | Check | Detail |
|---|---|---|
| PASS | The seasons are as warm as an English year's | Over 20 villager years, the mean of each day's high and low: Spring 9.4°C (usual 9.4°C), Summer 16.8°C (usual 16.4°C), Autumn 10.8°C (usual 10.8°C), Winter 4.6°C (usual 4.8°C). Each within 1.5 °C of the usual (Oxford 1991-2020, a little cooler for the hills), summer warmest, winter coldest. |
| PASS | Frost comes in winter and warm days in summer | Nights at or below 0 °C: 38 of 140 winter days, 5 in spring, 1 in autumn, 0 in summer. Days reaching 25 °C: 17 in summer, 0 in winter. Coldest night -4.3°C; warmest afternoon 29.3°C. |
| PASS | Rain comes in spells, never at random from one moment to the next | 2563 spells, the shortest 60 minutes; every change of spell is one the season's table allows (none otherwise). The sky changed 2571 times in 26881 half hours (spells, plus rain turning to snow and mist forming and lifting). Rain, drizzle or snow falling: Spring 9.4%, Summer 6.4%, Autumn 11.6%, Winter 12.3%. About 856 mm a year (Oxford averages about 660 mm; the Cotswold hills are wetter). |
| PASS | Snow falls only in the cold, and melts in a thaw | Snow fell in 80 half hours, in 11 of 20 years, always at 1 °C or below; snow lay on 5 days, and only grew while snow fell; after twelve hours above 3 °C none was left. |
| PASS | Long summer days, short winter ones, and the clocks change | Longest day Summer day 2 (16 h 40 min, sunrise 04:49, sunset 21:29); shortest Winter day 2 (7 h 48 min). Clocks go forward on Spring day 3 and back on Autumn day 5. Light at noon and dark at 3 in the morning every day. |
| PASS | Coldest around sunrise, warmest in the afternoon | For every day of the year under clear, fair and overcast skies, the coldest half hour is within an hour of sunrise and the warmest between 13:30 and 15:30. Clear skies widen the day's range and cloud narrows it: on Autumn day 1 the usual 10.4°C to 20.1°C becomes 9.5°C to 20.9°C under a clear sky and 12.8°C to 17.6°C overcast. |
| PASS | Every drop of rain is accounted for | Each of 561 days: the water in the ground and lying snow changed by exactly what fell, less what the sun and wind took and what drained away. Over the 20 years: 1316.2 mm fell, 926.1 mm dried off, 395.1 mm drained to the brooks. The top of the ground held between 0 and 40 mm throughout. |
| PASS | The ground wets in rain and dries in the sun | Water in the ground at the end of the day, on average: Spring 26.0 mm (moist), Summer 17.8 mm (firm), Autumn 16.9 mm (firm), Winter 26.2 mm (moist). Waterlogged (36 mm or more of the 40 the top of the ground holds) for 268 half hours, each within a day of at least 6 mm of rain. Every summer dry spell of three days or more ended drier than it began. |
| PASS | The same seed gives the same weather; another seed, other weather | Two villager years from seed 0xEC0000090001 run again match the first run day for day (identical); seed 0xEC0000090002 gives different weather (56 of 56 days differ). |
| PASS | A villager year in the village with weather | The paired G1 village (90 people) with the weather turned on at midnight (a journaled command), 28 days from Spring, year 1: every day's checks pass; 336 outings to the pub or church were made and 10 put off for the weather (see the table). State hash at the end 1eb2f7b0d608bcf3. |
| PASS | Same weather and same village however the run is split | A day and a half from the start, run straight through, seven minutes at a time, and saved and loaded every five hours: state hashes 37d037f522a70bb6, 37d037f522a70bb6, 37d037f522a70bb6. |
| PASS | Deciding at the door: an evening at the pub | The same weekday evening from 17:00 under five held skies. 16 people set off from home for the pub under a clear sky. In drizzle all of them still went; in steady rain those who would rather be at home (homebody 5 or more of 9) stayed in and the rest went; in heavy rain and in snow everyone stayed in. Each stay-in is noted on the person's day with the reason and they never set off. Regulars who go straight from work went in every sky (clear 3, drizzle 3, rain 3, heavy rain 3, snow 3). Checks broken: 0. |
| PASS | Work, school, the shopping and the children go ahead in any weather | Every trip to work, school, the shop and the GP, and every taking and fetching of children that day (63 trips), is the same under all five skies, arrived or not, person for person. |
| PASS | Deciding at the door: an afternoon with family | On day 2 (Spring, year 1) under a clear sky, retired people spent the afternoon with family: Stanley Lacey (setting off at 14:24 for Terrace pair 4, left house). The same day in heavy rain they all stayed in, noted "stayed in: heavy rain", and everything else they and everyone else had to do that day was the same. |
| PASS | Holding the sky (creative), and letting go | Snow held from Day 11 12:00:00 for six hours on a summer afternoon: snow fell every half hour (the held air at 0 °C at most; up to 44 mm lying) while the spells waited; let go, the weather carried on from the same spell, and the snow was gone by Day 11 20:00:00 (new spells since). Holding a sky in a village without weather is refused. Checks broken: 0. |
| PASS | A world without weather is as it was | The paired village as the G1 checks run it (weather never turned on): no weather in its save, nothing scheduled, nothing on its panel; every earlier report is byte for byte the same (compared against main). |

## The climate: 20 villager years

| Season | Mean | Usual | Low | High | Coldest | Warmest | Frost nights | Wet half hours | Rain a day | Snow falling | Snow lying (days) | Mist | Ground | Drained a day |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Spring | 9.4°C | 9.4°C | 5.1°C | 13.8°C | -3.5°C | 21.8°C | 5 of 141 | 9.4% | 2.2 mm | 1 half hours | 1 | 2.7% | 26.0 mm (moist) | 1.0 mm |
| Summer | 16.8°C | 16.4°C | 11.4°C | 22.3°C | 3.1°C | 29.3°C | 0 of 140 | 6.4% | 1.7 mm | 0 half hours | 0 | 0.8% | 17.8 mm (firm) | 0.3 mm |
| Autumn | 10.8°C | 10.8°C | 7.1°C | 14.5°C | -1.3°C | 22.2°C | 1 of 140 | 11.6% | 2.9 mm | 0 half hours | 0 | 7.4% | 16.9 mm (firm) | 0.4 mm |
| Winter | 4.6°C | 4.8°C | 1.2°C | 8.0°C | -4.3°C | 12.8°C | 38 of 140 | 12.3% | 2.3 mm | 79 half hours | 4 | 9.1% | 26.2 mm (moist) | 1.0 mm |

About 856 mm of rain a year (each villager year standing for a real one).

## The village's year

| Day | Season | Low | High | Rain | Mostly | Ground at midnight | Outings | Stayed in |
|---|---|---|---|---|---|---|---|---|
| 2 | Spring day 2 | 3.6°C | 10.0°C | 0.0 mm | clear | moist | 19 | 0 |
| 3 | Spring day 3 | 2.4°C | 10.5°C | 0.0 mm | overcast | moist | 16 | 0 |
| 4 | Spring day 4 | 5.9°C | 12.5°C | 0.0 mm | overcast | moist | 19 | 0 |
| 5 | Spring day 5 | 5.2°C | 16.5°C | 0.0 mm | clear | moist | 14 | 0 |
| 6 | Spring day 6 | 10.4°C | 17.3°C | 0.5 mm | overcast | moist | 7 | 0 |
| 7 | Spring day 7 | 10.8°C | 18.4°C | 0.0 mm | clear | firm | 15 | 0 |
| 8 | Summer day 1 | 6.5°C | 18.9°C | 0.0 mm | fair with cloud | firm | 17 | 0 |
| 9 | Summer day 2 | 6.3°C | 24.3°C | 0.8 mm | fair with cloud | dry | 13 | 0 |
| 10 | Summer day 3 | 14.9°C | 26.0°C | 0.0 mm | clear | dry | 11 | 0 |
| 11 | Summer day 4 | 15.9°C | 23.4°C | 10.0 mm | overcast | firm | 13 | 1 |
| 12 | Summer day 5 | 11.7°C | 23.1°C | 0.0 mm | clear | dry | 14 | 0 |
| 13 | Summer day 6 | 13.1°C | 20.2°C | 0.0 mm | overcast | dry | 10 | 0 |
| 14 | Summer day 7 | 12.8°C | 26.2°C | 0.0 mm | clear | dry | 12 | 0 |
| 15 | Autumn day 1 | 16.1°C | 23.3°C | 0.0 mm | clear | dry | 5 | 0 |
| 16 | Autumn day 2 | 10.5°C | 17.6°C | 4.8 mm | fair with cloud | dry | 14 | 1 |
| 17 | Autumn day 3 | 11.6°C | 17.5°C | 0.0 mm | overcast | dry | 10 | 0 |
| 18 | Autumn day 4 | 9.1°C | 18.3°C | 0.0 mm | clear | dry | 15 | 0 |
| 19 | Autumn day 5 | 7.5°C | 14.7°C | 0.8 mm | fair with cloud | dry | 8 | 0 |
| 20 | Autumn day 6 | 4.9°C | 10.5°C | 3.4 mm | clear | dry | 5 | 7 |
| 21 | Autumn day 7 | 3.2°C | 10.8°C | 0.0 mm | clear | dry | 8 | 0 |
| 22 | Winter day 1 | 2.6°C | 8.7°C | 0.0 mm | fair with cloud | dry | 12 | 0 |
| 23 | Winter day 2 | 1.5°C | 7.0°C | 0.3 mm | overcast | dry | 12 | 0 |
| 24 | Winter day 3 | -0.9°C | 5.6°C | 2.4 mm | fair with cloud | dry | 7 | 0 |
| 25 | Winter day 4 | -4.1°C | 7.0°C | 0.0 mm | overcast | dry | 12 | 0 |
| 26 | Winter day 5 | -1.8°C | 5.8°C | 0.0 mm | clear | dry | 10 | 0 |
| 27 | Winter day 6 | 2.6°C | 9.5°C | 19.5 mm | overcast | moist | 14 | 1 |
| 28 | Winter day 7 | -0.9°C | 7.3°C | 1.2 mm | fair with cloud | moist | 12 | 0 |
| 29 | Spring day 1 | 3.3°C | 11.1°C | 0.5 mm | fair with cloud | moist | 12 | 0 |

## Deciding at the door: one weekday evening, five skies

| Person | Homebody (0-9) | Clear | Drizzle | Rain | Heavy rain | Snow |
|---|---|---|---|---|---|---|
| Jack Bellamy (the pub) | 0 | went | went | went | stayed in: heavy rain | stayed in: snow |
| Bertie Coombe (the pub) | 6 | went | went | stayed in: rain | stayed in: heavy rain | stayed in: snow |
| Jack Froome (the pub) | 3 | went | went | went | stayed in: heavy rain | stayed in: snow |
| Leonard Norris (the pub) | 3 | went | went | went | stayed in: heavy rain | stayed in: snow |
| Stanley Lacey (the pub) | 8 | went | went | stayed in: rain | stayed in: heavy rain | stayed in: snow |
| Rose Ivey (the pub) | 0 | went | went | went | stayed in: heavy rain | stayed in: snow |
| Walter Coombe (the pub) | 5 | went | went | stayed in: rain | stayed in: heavy rain | stayed in: snow |
| Phyllis Nettleton (the pub) | 7 | went | went | stayed in: rain | stayed in: heavy rain | stayed in: snow |
| Alice Nettleton (the pub) | 5 | went | went | stayed in: rain | stayed in: heavy rain | stayed in: snow |
| Harold Tarrant (the pub) | 5 | went | went | stayed in: rain | stayed in: heavy rain | stayed in: snow |
| Nell Moxey (the pub) | 0 | went | went | went | stayed in: heavy rain | stayed in: snow |
| Imogen Daubeney (the pub) | 8 | went | went | stayed in: rain | stayed in: heavy rain | stayed in: snow |
| Harold Dunmore (the pub) | 0 | went | went | went | stayed in: heavy rain | stayed in: snow |
| Martha Selwood (the pub) | 4 | went | went | went | stayed in: heavy rain | stayed in: snow |
| Alice Whitlock (the pub) | 1 | went | went | went | stayed in: heavy rain | stayed in: snow |
| Percy Nettleton (the pub) | 0 | went | went | went | stayed in: heavy rain | stayed in: snow |

## Notes

- The climate run: weather alone from seed 0xEC0000090001, 20 villager years (561 days), worked out every half hour exactly as in a village.
- Not yet (later sections): wet roads and fog for drivers, winter heating, brooks and floods, crops and grazing.
