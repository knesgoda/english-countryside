# T-28 G1: real travel between districts, with exact resident state

- Fixture: t28-districts v1 on g1-paired-worlds v1 (village seed 0xEC0000220001, dense district seed 0xEC0000220002, lifecycle village seed 0xEC11FE)
- Build: ec_headless 0.1.0 (27388b1, release, linux x86_64)
- Wall time: 8.53s
- Checks: 37 of 37 pass

Each world is split into square districts 250 m across at midnight before an ordinary weekday (a journaled command, `SetDistricts`), plus one for the region beyond the map, and watched second by second to the next midnight. A person belongs to the district they are standing, walking, driving or riding in. When they cross into another, the district they leave packs their record and the one they enter unpacks it, on that second, and the world runs on the unpacked copy. Nothing in the simulation reads the districts: they are where work and saves will be split as worlds grow.

| Result | Check | Detail |
|---|---|---|
| PASS | Village: split into districts 250 m across, everyone in exactly one | 88 people in 3 districts at midnight before Day 2 |
| PASS | Village: every second, everyone belongs to the district they are in, or to the region beyond the map | 86400 seconds; 51167 checks of people on the move (every second), 128507 of people at rest (every minute); none wrong |
| PASS | Village: people really cross between districts and to and from the region | 149 handoffs by 30 people: 63 on foot (30 people), 64 with a handcart (1 person), 22 by bus (11 people); 22 into or out of the region |
| PASS | Village: each handoff happens on the second the person crosses, from where they were the second before | 149 handoffs checked against the second before and the second of |
| PASS | Village: nobody jumps: no handoff without travel, nobody faster than a car between two seconds | fastest move between two seconds 13.4 m (a car at the margin: 16.2 m, plus 15 m stepping off a bus or out of a door) |
| PASS | Village: the record each district packs is the record the next unpacks, field for field | 149 records packed and unpacked; 0 differed; the world ran on the unpacked copies |
| PASS | Village: the day comes out the same with no districts, or districts 100 m, 250 m or 1 km across | everything but the districts and the command journal: 250 m 7639ff2f84992aca, no districts 7639ff2f84992aca, 100 m 7639ff2f84992aca, 1000 m 7639ff2f84992aca |
| PASS | Village: watched second by second or run in one go, the day ends the same, districts included | c45ae124207e9b76 and c45ae124207e9b76 |
| PASS | Village: saved on the second someone crosses, loaded and replayed: the same handoffs and the same world | saved at Day 2 08:16:22 (Frank Norris crossing from district 0:0 into district 1:0 on foot); end c45ae124207e9b76, from the save c45ae124207e9b76, replayed from a blank map c45ae124207e9b76; handoff log the same |
| PASS | Village: a handoff delivered twice is applied once | the day's last handoff delivered again: nothing changed |
| PASS | Village: every check on the world holds at the end | no violations |
| PASS | Dense district: split into districts 250 m across, everyone in exactly one | 3241 people in 8 districts at midnight before Day 3 |
| PASS | Dense district: every second, everyone belongs to the district they are in, or to the region beyond the map | 86400 seconds; 2861559 checks of people on the move (every second), 4631729 of people at rest (every minute); none wrong |
| PASS | Dense district: people really cross between districts and to and from the region | 13606 handoffs by 1499 people: 11854 on foot (1499 people), 1014 with a handcart (12 people), 738 by bus (369 people); 738 into or out of the region |
| PASS | Dense district: each handoff happens on the second the person crosses, from where they were the second before | 13606 handoffs checked against the second before and the second of |
| PASS | Dense district: nobody jumps: no handoff without travel, nobody faster than a car between two seconds | fastest move between two seconds 28.0 m (a car at the margin: 16.2 m, plus 15 m stepping off a bus or out of a door) |
| PASS | Dense district: the record each district packs is the record the next unpacks, field for field | 13606 records packed and unpacked; 0 differed; the world ran on the unpacked copies |
| PASS | Dense district: the day comes out the same with no districts, or districts 100 m, 250 m or 1 km across | everything but the districts and the command journal: 250 m 7b84979d6b34495e, no districts 7b84979d6b34495e, 100 m 7b84979d6b34495e, 1000 m 7b84979d6b34495e |
| PASS | Dense district: watched second by second or run in one go, the day ends the same, districts included | 8412797dfc1fb560 and 8412797dfc1fb560 |
| PASS | Dense district: saved on the second someone crosses, loaded and replayed: the same handoffs and the same world | saved at Day 3 08:00:03 (Thea Elsworth crossing from district 0:0 into district -1:0 on foot); end 8412797dfc1fb560, from the save 8412797dfc1fb560, replayed from a blank map 8412797dfc1fb560; handoff log the same |
| PASS | Dense district: a handoff delivered twice is applied once | the day's last handoff delivered again: nothing changed |
| PASS | Dense district: every check on the world holds at the end | no violations |
| PASS | Lifecycle village: split into districts 250 m across, everyone in exactly one | 398 people in 8 districts at midnight before Day 149 |
| PASS | Lifecycle village: every second, everyone belongs to the district they are in, or to the region beyond the map | 86400 seconds; 257755 checks of people on the move (every second), 584867 of people at rest (every minute); none wrong |
| PASS | Lifecycle village: people really cross between districts and to and from the region | 1440 handoffs by 239 people: 1062 on foot (237 people), 298 with a handcart (2 people), 6 driving (1 person), 74 by bus (37 people); 76 into or out of the region |
| PASS | Lifecycle village: each handoff happens on the second the person crosses, from where they were the second before | 1440 handoffs checked against the second before and the second of |
| PASS | Lifecycle village: nobody jumps: no handoff without travel, nobody faster than a car between two seconds | fastest move between two seconds 25.0 m (a car at the margin: 16.2 m, plus 15 m stepping off a bus or out of a door) |
| PASS | Lifecycle village: the record each district packs is the record the next unpacks, field for field | 1440 records packed and unpacked; 0 differed; the world ran on the unpacked copies |
| PASS | Lifecycle village: the day comes out the same with no districts, or districts 100 m, 250 m or 1 km across | everything but the districts and the command journal: 250 m 855f9d57c47dd80f, no districts 855f9d57c47dd80f, 100 m 855f9d57c47dd80f, 1000 m 855f9d57c47dd80f |
| PASS | Lifecycle village: watched second by second or run in one go, the day ends the same, districts included | 5a6619e5c577d2bc and 5a6619e5c577d2bc |
| PASS | Lifecycle village: saved on the second someone crosses, loaded and replayed: the same handoffs and the same world | saved at Day 149 08:10:17 (Joan Elsworth crossing from district -1:-1 into district -1:0 on foot); end 5a6619e5c577d2bc, from the save 5a6619e5c577d2bc, replayed from a blank map 5a6619e5c577d2bc; handoff log the same |
| PASS | Lifecycle village: a handoff delivered twice is applied once | the day's last handoff delivered again: nothing changed |
| PASS | Lifecycle village: every check on the world holds at the end | no violations |
| PASS | Drivers cross districts and leave and enter the map | 6 handoffs driving, in the lifecycle village |
| PASS | Village: a short walk stays in its district and takes as long as its length at walking pace (or longer, with waits) | Phyllis Coombe: 108 m on foot in district 0:0 from 09:31:00 to 09:32:25, 85 s (1.27 m/s; walking pace 1.30 m/s), no handoffs |
| PASS | Village: a regional commute crosses into the region and spends the full regional leg beyond the map, however far from view | Cyril Fairbairn: 4 handoffs today; 00:00:01-06:16:23 at Terrace pair 2, left house (district 0:0), 06:16:24-06:16:40 on foot (district 0:0), 06:16:41-06:17:17 on foot (district 1:0), 06:17:18-06:20:12 at Bus stop 1 (district 1:0), 06:20:13-06:21:24 on the bus (district 1:0), 06:21:25-06:41:24 on the bus (the region beyond the map), 06:41:25-06:41:25 at the towns (the region beyond the map); 1200 s travelling beyond the map (the regional leg is 1200 s) |
| PASS | Finding crossings is cheap: a person is looked at only when they could have reached a district edge | 1922842 looks for 15195 handoffs over 3727 person-days (515 looks per person-day; a look every second would be 86,400); day wall time Village 1 ms without, 4 ms with; Dense district 94 ms without, 539 ms with; Lifecycle village 18 ms without, 81 ms with |

## Districts at the end of the day

**Village** (Day 2): busiest crossings district 1:0 to district 0:0: 35; district 0:0 to district 1:0: 33; district 0:0 to district -1:0: 30; district -1:0 to district 0:0: 29; district 1:0 to the region beyond the map: 11.

**Dense district** (Day 3): busiest crossings district 1:0 to district 0:0: 2253; district 0:0 to district 1:0: 2247; district 0:0 to district -1:0: 1488; district -1:0 to district 0:0: 1483; district 1:-1 to district 1:0: 739.

**Lifecycle village** (Day 149): busiest crossings district 0:0 to district 1:0: 183; district 1:0 to district 0:0: 183; district -1:0 to district 0:0: 173; district 0:0 to district -1:0: 173; district -1:-1 to district -1:0: 131.

## Not in this run (G2 and later)

- Vehicles, dogs, handcarts and the crates on them are not handed over themselves yet: they go where their person goes. Shipments and money moving between districts are T-28 G2 (reconciled transfers and ledger).
- The districts do not run on their own threads yet: the handoff is the boundary that will make that possible, and its cost is measured above.
- Saves still hold one chunk per system; each district's checkpoint is a hash over its people, checked on load.
- Recovery after an interrupted handoff is G2.
