# Section 52: a seeded region of two settlements, linked by road and rail

Build: ec_headless 0.1.0 (nogit, release, linux x86_64). Wall time: 3.86s.

T-01 (G3), SYS-01 and SYS-02: create and reload a seeded region; two settlements linked by road and rail, with actual routes. Run it: `cargo run --release -p ec_headless -- region`.

## Checks: 13 of 13

- **PASS** The same seed makes the same region: hash c17226bc012b4b1d both times; plans equal: true
- **PASS** Its journal rebuilds it exactly: 102 journal entries replayed on a blank map: c17226bc012b4b1d
- **PASS** Twelve other seeds make twelve different, whole regions: 12 distinct regions of 12; each with nothing refused, every home reached by car and on foot, none at flood risk, both stations called at, the brook crossed only on a bridge; seed 3 drew 2 plan(s) (the first had two lanes too close); seed 8 drew 2 plan(s) (the first had two lanes too close)
- **PASS** Two villages, each with its own homes; the second has its own council: Brackford (180 homes) and Alderfield (127 homes, council its own); every home in the village on its side of the brook: true
- **PASS** Every home is reached from the county road and from the other settlement, the lane between them over the bridge: homes not reached: from the county road 0 by car, 0 on foot; from Alderfield's pub on foot 0, from Brackford's pub by car 0; pub to pub 1.04 km by road, over the bridge: true
- **PASS** The brook is crossed only on the bridge and the viaduct, and no home is at risk from it: 1 road bridge, 1 railway viaduct; ground crossings: none; homes at flood risk: none
- **PASS** A station in each settlement, on the timetable both ways: 2 station(s), 3 calls on each round trip; Brackford to Alderfield: true, back: true; to and from the towns: true; line 1.40 km
- **PASS** Households move in: 307 of 307 homes taken in 1 day(s), 824 residents
- **PASS** On a weekday people go from each settlement to the other: people seen at a place in the other village (every 10 minutes): from Brackford 195, from Alderfield 165; by train that day: 0 between the villages, 370 to or from the towns
- **PASS** Every invariant holds after the weekday: all checks pass
- **PASS** Saved and reloaded, it is the same and carries on the same: reloaded hash equal: true; six hours on from both: true (dba3b5d2fbd760e1)
- **PASS** Edits after it is made keep every id, and undo back to the region exactly: a street off Pump Lane and a cottage on it: built Road 19: 60 m; public works £48,714.74 (Creative: paid by the subsidy) / built Cottage 1; levy £14,163.84 paid to Brackford Parish Council by the builder (now £1,799,594.56); 1 building(s) added, every earlier building and road kept its id and name: true; two undos: Undone: built Cottage 1 / Undone: built Road 19: 60 m; hash back to c17226bc012b4b1d: true
- **PASS** What the preview names is what is built: every street in the plan, Alderfield Road and Rye Brook are on the map: true

## Seed 52: the preview

- Seed 52 (plan 2 of 12): Brackford and Alderfield, 1.0 km apart
- Brackford: Fore Street and West End, 2 lane(s); houses: terraced houses on the main street, terraced houses on the lanes
- Alderfield: Main Street and Broad Street, 2 lane(s); houses: a Georgian terrace on the main street, detached houses on the lanes
- Rye Brook between them, crossed by Alderfield Road on a bridge and by the railway on a viaduct

## What was made

- Seed 52: plan 2 of 12, 101 commands, 316 buildings, 307 homes, 16 zones; 0 frontage(s) with no room; refused: nothing
- From Brackford to the other village on the weekday, by kind of place (people): 9 home, 1 pub, 187 shop
- From Alderfield to the other village on the weekday, by kind of place (people): 13 home, 16 pub, 9 school, 146 shop
- Lived in: day 4 at Spring 2026
- Brackford: Fore Street ((300, 0) to (166, 0)), West End ((166, 0) to (16, -40)), Pump Lane ((268, 4) to (323, -149)), Well Lane ((96, -26) to (41, 127)), Station Road ((166, 0) to (166, -142)), Station Approach ((166, -142) to (166, -285))
- Alderfield: Main Street ((-685, -50) to (-814, 25)), Broad Street ((-814, 25) to (-958, 125)), Orchard Way ((-715, -37) to (-745, -147)), School Lane ((-814, 25) to (-729, 127)), Station Lane ((-814, 25) to (-814, -130)), Railway Lane ((-814, -130) to (-814, -285))
- Alderfield Road: 6 sections from (16, -40) to (-685, -50); railway at y -300 m, viaduct at x -218 m

## Twelve other seeds

| Seed | Plan | Settlements | Brook | Buildings | Homes | Frontages with no room | Homes not reached (car/foot) | Homes at flood risk | Stations called at | Refused | Hash |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | Nedcote and Coldbury | Calder Brook | 382 | 373 | 0 | 0/0 | 0 | 2 | 0 | 9daf4ce5fb233d79 |
| 2 | 1 | Stanley and Mereden | Calder Brook | 357 | 348 | 0 | 0/0 | 0 | 2 | 0 | 5c91ab22d9a43673 |
| 3 | 2 | Woldbury and Nedhurst | Linnet Brook | 318 | 309 | 0 | 0/0 | 0 | 2 | 0 | 6f845de042ff9d6f |
| 4 | 1 | Brackcote and Blyley | Ousel Brook | 303 | 294 | 0 | 0/0 | 0 | 2 | 0 | bced5c54511a8ba1 |
| 5 | 1 | Thorncote and Ferncote | Rye Brook | 375 | 366 | 0 | 0/0 | 0 | 2 | 0 | 44a938558becd8a3 |
| 6 | 1 | Woldden and Kingswick | Calder Brook | 278 | 269 | 0 | 0/0 | 0 | 2 | 0 | 558cab5c1647a6b6 |
| 7 | 1 | Sharnbury and Stanwick | Sallow Brook | 332 | 323 | 0 | 0/0 | 0 | 2 | 0 | 95d5286445fab219 |
| 8 | 2 | Alderford and Merecombe | Calder Brook | 307 | 298 | 0 | 0/0 | 0 | 2 | 0 | ee467be7bdf4d1d4 |
| 9 | 1 | Ashden and Sharnden | Linnet Brook | 323 | 314 | 0 | 0/0 | 0 | 2 | 0 | 9490e71861cf5738 |
| 10 | 1 | Sedgeby and Larkham | Withy Brook | 263 | 254 | 0 | 0/0 | 0 | 2 | 0 | 2b9d1e02309701af |
| 11 | 1 | Aldercote and Brackton | Ladle Brook | 290 | 281 | 0 | 0/0 | 0 | 2 | 0 | 9f709d0d220fdee0 |
| 12 | 1 | Larkden and Mereden | Ousel Brook | 341 | 332 | 0 | 0/0 | 0 | 2 | 0 | 8ba0f1a5851dc7ee |
