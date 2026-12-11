# T-04 G1: save, reload and replay with real people part way through a trip

- Fixture: t04-mid-trip-replay v1 on g1-paired-worlds v1 (village seed 0xEC0000220001, dense district seed 0xEC0000220002)
- Build: ec_headless 0.1.0 (2af9ec7, release, linux x86_64)
- Wall time: 5.49s
- Checks: 7 of 7 pass

In each of the paired worlds (the village and the dense district, see the T-22 report), the first person caught on the stairs, walking along the street and riding the bus to the towns; and, since nobody in a young town can afford a car, the first commuter driving to the towns in the lifecycle village (150 homes, the `life` run) once a household there has bought one. At that second the world is saved and the save loaded, and the command journal is replayed on a blank map to the same second. The three copies run on side by side: the person must stand in the same place every second until they arrive, and at the end of the day the three worlds, every event since the save and the person's record (plan, itinerary, notes) must match.

| Result | Who | Detail |
|---|---|---|
| PASS | Village: Tom Grocer on the stairs | caught Day 2 06:19:57; saved (86 KB), loaded and replayed: same world; same place every second for 215 s until they arrived at Day 2 06:23:32; same 155 trace lines and end of day 37269ec348d22939 |
| PASS | Village: Ivy Fairbairn walking along the street | caught Day 2 06:51:10; saved (88 KB), loaded and replayed: same world; same place every second for 123 s until they arrived at Day 2 06:53:13; same 136 trace lines and end of day 37269ec348d22939 |
| PASS | Village: Cyril Fairbairn on the county bus | caught Day 2 06:22:12; saved (86 KB), loaded and replayed: same world; same place every second for 1153 s until they arrived at Day 2 06:41:25; same 155 trace lines and end of day 37269ec348d22939 |
| PASS | Dense district: Clara Cotter on the stairs | caught Day 3 06:07:54; saved (3165 KB), loaded and replayed: same world; same place every second for 471 s until they arrived at Day 3 06:15:45; same 2967 trace lines and end of day 80f72a33053c8e2d |
| PASS | Dense district: Thea Kemble walking along the street | caught Day 3 06:11:41; saved (3186 KB), loaded and replayed: same world; same place every second for 234 s until they arrived at Day 3 06:15:35; same 2967 trace lines and end of day 80f72a33053c8e2d |
| PASS | Dense district: Olive Bramley on the county bus | caught Day 3 06:22:12; saved (3174 KB), loaded and replayed: same world; same place every second for 1213 s until they arrived at Day 3 06:42:25; same 2967 trace lines and end of day 80f72a33053c8e2d |
| PASS | Lifecycle village: Jack Nettleton driving to the towns | caught Day 149 07:34:23; saved (7988 KB), loaded and replayed: same world; same place every second for 1171 s until they arrived at Day 149 07:53:54; same 469 trace lines and end of day ae4f69b51ea547d2 |

## Time and distance

The trips caught, as the clock and the map have them: walking is 1.3 m/s and stairs 10 s a storey; a drive to the towns is the way to the county boundary on the map and then 15 km on to the towns in 20 minutes (the region beyond the map).

| World | Kind | Distance | Planned time | Average speed |
|---|---|---|---|---|
| Village | on the stairs | 283 m | 3 min 39 s | 1.3 m/s |
| Village | walking along the street | 316 m | 4 min 4 s | 1.3 m/s |
| Dense district | on the stairs | 617 m | 7 min 55 s | 1.3 m/s |
| Dense district | walking along the street | 604 m | 7 min 45 s | 1.3 m/s |
| Lifecycle village | driving to the towns | 15387 m | 21 min 0 s | 12.2 m/s |

## Village: Tom Grocer on the stairs

- Caught at Day 2 06:19:57: walking from Village shop 1, flat above the shop to Carrier's yard 1 (set off Day 2 06:19:52, due Day 2 06:23:31); on the stairs, going down from the first floor to the ground floor, 1.5 m up (1 flight(s) of stairs on the way)
- Their plan for the rest of the day when caught (the trip under way first):
  - Day 2 06:19 Work to Carrier's yard 1
  - Day 2 15:30 Leisure to Pub 1
  - Day 2 16:19 Home to Village shop 1, flat above the shop
- Their day as it ended (the same in all three copies):
  - Day 2 06:19 Work to Carrier's yard 1, there Day 2 06:23
  - Day 2 15:30 Leisure to Pub 1, there Day 2 15:32
  - Day 2 16:19 Home to Village shop 1, flat above the shop, there Day 2 16:20

## Village: Ivy Fairbairn walking along the street

- Caught at Day 2 06:51:10: walking from Terrace pair 2, right house to Village shop 2 (set off Day 2 06:49:08, due Day 2 06:53:12)
- Their plan for the rest of the day when caught (the trip under way first):
  - Day 2 06:49 Work to Village shop 2
  - Day 2 19:00 Leisure to Pub 1
  - Day 2 19:49 Home to Terrace pair 2, right house
- Their day as it ended (the same in all three copies):
  - Day 2 06:49 Work to Village shop 2, there Day 2 06:53
  - Day 2 19:00 Leisure to Pub 1, there Day 2 19:03
  - Day 2 19:49 Home to Terrace pair 2, right house, there Day 2 19:50

## Village: Cyril Fairbairn on the county bus

- Caught at Day 2 06:22:12: riding BUS-0000 to the towns (on since Day 2 06:20:12)
- Their plan for the rest of the day when caught (the trip under way first):
  - Day 2 06:16 Work to the towns
  - Day 2 15:00 Shopping to Village shop 1
  - Day 2 16:37 Home to Terrace pair 2, left house
- Their day as it ended (the same in all three copies):
  - Day 2 06:16 Work to the towns, there Day 2 06:41
  - Day 2 15:00 Shopping to Village shop 1, there Day 2 16:21
  - Day 2 16:37 Home to Terrace pair 2, left house, there Day 2 16:37

## Dense district: Clara Cotter on the stairs

- Caught at Day 3 06:07:54: walking from Block of flats 27, first floor flat a to Bus stop 1 (set off Day 3 06:07:49, due Day 3 06:15:44); on the stairs, going down from the first floor to the ground floor, 1.5 m up (1 flight(s) of stairs on the way)
- Their plan for the rest of the day when caught (the trip under way first):
  - Day 3 06:07 Work to the towns
  - Day 3 15:00 Home to Block of flats 27, first floor flat a
- Their day as it ended (the same in all three copies):
  - Day 3 06:07 Work to the towns, there Day 3 06:42
  - Day 3 15:00 Home to Block of flats 27, first floor flat a, there Day 3 16:28

## Dense district: Thea Kemble walking along the street

- Caught at Day 3 06:11:41: walking from Block of flats 27, ground floor flat a to Bus stop 1 (set off Day 3 06:07:49, due Day 3 06:15:34)
- Their plan for the rest of the day when caught (the trip under way first):
  - Day 3 06:07 Work to the towns
  - Day 3 15:00 Shopping to Corner shop 21
  - Day 3 16:37 Home to Block of flats 27, ground floor flat a
- Their day as it ended (the same in all three copies):
  - Day 3 06:07 Work to the towns, there Day 3 06:42
  - Day 3 15:00 Shopping to Corner shop 21, there Day 3 16:21
  - Day 3 16:37 Home to Block of flats 27, ground floor flat a, there Day 3 16:46

## Dense district: Olive Bramley on the county bus

- Caught at Day 3 06:22:12: riding BUS-0000 to the towns (on since Day 3 06:20:12)
- Their plan for the rest of the day when caught (the trip under way first):
  - Day 3 06:10 Work to the towns
  - Day 3 15:00 Leisure to Pub 1
  - Day 3 17:08 Home to Block of flats 18, ground floor flat a
- Their day as it ended (the same in all three copies):
  - Day 3 06:10 Work to the towns, there Day 3 06:42
  - Day 3 15:00 Leisure to Pub 1, there Day 3 16:22
  - Day 3 17:08 Home to Block of flats 18, ground floor flat a, there Day 3 17:11

## Lifecycle village: Jack Nettleton driving to the towns

- Caught at Day 149 07:34:23: driving from Terrace pair 36, left house to the towns (set off Day 149 07:32:53, due Day 149 07:53:53)
- Their plan for the rest of the day when caught (the trip under way first):
  - Day 149 07:32 Work to the towns
  - Day 149 16:00 Home to Terrace pair 36, left house
- Their day as it ended (the same in all three copies):
  - Day 149 07:32 Work to the towns, there Day 149 07:53
  - Day 149 16:00 Home to Terrace pair 36, left house, there Day 149 16:21

## Not in this run

- Partitions: the worlds are not yet split into districts, so nobody crosses from one to another (T-28 G1 comes with partitions).
- A different machine: the Mac comparison is part of the gate run.
