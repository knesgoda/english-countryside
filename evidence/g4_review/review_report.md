# Section 62: the T-12 visual review scene

Build: ec_headless 0.1.0 (2dcb68d, release, linux x86_64). Wall time: 920.22ms.

T-12 (G4): review rain and the river, a train ride and dusk at street and aerial scales; the cottage, the curved row and the bridge against COT-01, COT-05 and COT-09 in overcast daylight and wet dusk. This report checks what can be checked without eyes. The pictures come from `cargo run --release -p ec_game -- --review`; the kit is `docs/playtest/T-12_G4_kit.md`.

## Checks: 11 of 11

- **PASS** The review scene is built through the ordinary commands, the same every time: seed 52 region and the lane Waterside: 107 commands in the journal, refused: nothing; built twice: f74caa3c76cc3b24 both times: true; 318 buildings
- **PASS** The cottage beside the brook stands above its meadow, with a path from the lane to its door: path from Waterside to the door 15.0 m; nearest corner 34.2 m from the brook's line (its water meadow reaches 22.6 m); at flood risk: false
- **PASS** The cottage on its own stands clear of every other building, with a path to its door: path from Waterside to the door 7.0 m; the nearest other building 22.4 m away
- **PASS** Every home's door has a usable path: all are reached on foot from Alderfield's platform: 309 homes; not reached on foot: none; buildings without a door: 0
- **PASS** West End's row curves and its houses meet wall to wall, door sills level: West End curved: true; neighbouring houses 45: sharing a party wall exactly (within 5 mm front and back) 44, apart where the row breaks (3 m or more) 1, near but not meeting none; ground floors raised by {0} mm (one height: level sills)
- **PASS** Alderfield Road crosses Rye Brook on its bridge, the water passing under: ways crossing the brook's line on the bridge: 1, the deck 5.0 m above the ground there at its lowest; on the ground: none
- **PASS** A walking route from the road to Alderfield's platform: the camera stands 0.0 m from Railway Lane; from it to the station's door on foot: 5.0 m; from Waterside to the platform on foot: 1028.2 m
- **PASS** Two lights: overcast daylight with dry roads, and wet dusk after sunset with the roads wet: overcast daylight at Day 1 11:27: sky Overcast, daylight (sunset 17:57), the roads dry (0 µm of water); wet dusk at Day 1 18:27: sky Rain, after sunset (sunset 17:57), the roads puddles (1000 µm of water); each saved and reopened the same
- **PASS** A train stands at Alderfield's platform at the shots' time in both lights, for the ride: overcast daylight: run 5; wet dusk: run 12
- **PASS** Every shot's camera stands on open ground near what it shows, at street and aerial scale and on the train: 12 shots (6 at street level, 5 from above, 1 from the train), each taken in 2 lights: 24 pictures; cameras inside a building or too far off: none
- **PASS** The asset register lists everything the shots show, with its readiness and provenance; nothing unapproved is called production: 14 assets: 14 simulation placeholders, 0 production; T-12 itself waits for production assets

## The lights

- overcast daylight at Day 1 11:27: sky Overcast, daylight (sunset 17:57), the roads dry (0 µm of water)
- wet dusk at Day 1 18:27: sky Rain, after sunset (sunset 17:57), the roads puddles (1000 µm of water)

## The shots (each in both lights)

| Shot | What | Answers | Camera | Look for |
|---|---|---|---|---|
| cottage_street | The cottage on its own, from across Waterside | COT-01 (first standalone cottage target) | street level, 18.5 m from what it looks at | Proportions and material depth at street level; wall and roof thickness, recessed openings, chimneys; level door threshold and the path from the lane to the door. |
| by_water_street | The cottage beside the brook, its path from the lane | COT-19 (cottage beside water, usable path from the lane to the door) | street level, 66.4 m from what it looks at | The path from the lane reaches the door; the cottage sits above the water meadow; the brook reads beyond it. |
| by_water_aerial | Waterside from above: the lane, both cottages and Rye Brook | COT-19, COT-01 (from above) | from above, 70 m out | Silhouettes readable; the two cottages feel like one place with the villages; the brook's channel and meadow. |
| row_street | West End's terrace curving away, from the pavement | COT-05 (close-set row); SYS-04 curved frontage | street level, 50.1 m from what it looks at | Party walls and roof joins along the curve with no gaps or overlaps; a coherent palette with some variation; door thresholds level. |
| row_aerial | West End from above | COT-05 (from above) | from above, 110 m out | Silhouettes stay readable along the curve; variation feels like one place, not a uniform grid. |
| bridge_street | Alderfield Road coming to the bridge over Rye Brook | COT-09 (how the lane and bridge fit the village) | street level, 67.1 m from what it looks at | The bridge's profile, approaches and parapets; how its joins meet the lane; the brook below. |
| bridge_aerial | The lane, the bridge and the brook from above | COT-09 (from above) | from above, 130 m out | The bridge sits in the lane's line; approaches graded; the brook passes under; silhouettes readable. |
| brook_street | Rye Brook from its bank, looking down to the bridge | T-12 rain/river; COT-09 | street level, 45.7 m from what it looks at | The water moves; in the rain, rings on it; the meadow and banks; the bridge above. |
| station_street | Alderfield station from the end of Railway Lane | RAIL-04, RAIL-02/03 (walking route from the road to the platform) | street level, 18.5 m from what it looks at | A legible walk from the road to the platform; platform edges, lamps and furniture (none yet). |
| station_aerial | Alderfield station and the line from above | RAIL-04 (from above) | from above, 90 m out | Platform and line composition; the station's approach; the train at the platform. |
| station_ride | From a window seat of the train at Alderfield | RAIL-04 (from the passenger's viewpoint); T-12 train ride | from a window seat, 63 degrees right of ahead | The platform and the village beyond at passenger eye height; nothing floating or clipping. |
| village_aerial | Brackford from above | T-12 aerial scale; COT-05, COT-09 | from above, 320 m out | The whole village reads as one English place: streets, rows, the green spaces and the lane out to the bridge. |

## The asset register (ART-05)

| Asset | Category | Readiness | Provenance | Judged against |
|---|---|---|---|---|
| cottage (detached, ec.cottage) | building | simulation placeholder | drawn by the game's own code (crates/game, crates/placeholder_view); original, the project's | COT-01 standalone cottage; Cotswold kit direction |
| terraced, Georgian, semi-detached and detached houses | building | simulation placeholder | drawn by the game's own code (crates/game, crates/placeholder_view); original, the project's | COT-05 close-set row; party walls and roof joins |
| shop with flat, pub, school, church, farmyard | building | simulation placeholder | drawn by the game's own code (crates/game, crates/placeholder_view); original, the project's | PUB-02/05 pub; church and churchyard kit |
| station building and platform | building (station kit) | simulation placeholder | drawn by the game's own code (crates/game, crates/placeholder_view); original, the project's | RAIL-02 to RAIL-05 station kit |
| streets, lanes and footpaths (tarmac and gravel ribbons) | road surface | simulation placeholder | drawn by the game's own code (crates/game, crates/placeholder_view); original, the project's | COT-09 lane; wet paving (PUB-02) |
| road bridge (raised ribbon on ramps) | bridge | simulation placeholder | drawn by the game's own code (crates/game, crates/placeholder_view); original, the project's | COT-09 bridge: profile, approaches, parapets, joins |
| railway line and viaduct | bridge / rail | simulation placeholder | drawn by the game's own code (crates/game, crates/placeholder_view); original, the project's | RAIL-04 terrain and platform composition |
| train (wire boxes per car) | vehicle | simulation placeholder | drawn by the game's own code (crates/game, crates/placeholder_view); original, the project's | two-car unit; seen from a window seat |
| brook water (flowing ribbon) and meadow | water | simulation placeholder | drawn by the game's own code (crates/game, crates/placeholder_view); original, the project's | COT-09, COT-19; rain rings |
| rain, puddles and rain rings | weather effect | simulation placeholder | drawn by the game's own code (crates/game, crates/placeholder_view); original, the project's | wet dusk (PUB-02) |
| people (capsules) | person | simulation placeholder | drawn by the game's own code (crates/game, crates/placeholder_view); original, the project's | crowd citizens (asset playbook workflow A) |
| cars and the county bus (boxes) | vehicle | simulation placeholder | drawn by the game's own code (crates/game, crates/placeholder_view); original, the project's | vehicle kit |
| fields, sheep and wildlife (simple shapes) | animal / field | simulation placeholder | drawn by the game's own code (crates/game, crates/placeholder_view); original, the project's | asset playbook workflow C (fox, hedgehog, badger) |
| ground, sky and sun | lighting | simulation placeholder | drawn by the game's own code (crates/game, crates/placeholder_view); original, the project's | overcast daylight and wet dusk |

T-12 cannot pass on these: every asset is still a simulation placeholder (ART-05 allows them before the production art gates). The scene, the shots and the checks are ready for when production assets come.
