# T-12 review run: the pictures

Build: ec_game 0.1.0 (release, linux x86_64). Taken by `cargo run --release -p ec_game -- --review` (the window, 1600 x 900). Every asset in them is a simulation placeholder; see the register below. The scene and its checks: `ec_headless review`. The kit: `docs/playtest/T-12_G4_kit.md`.

Level of detail: none. Every placeholder mesh is drawn at one level whatever its distance (no LOD yet), so the triangle counts below are the whole cost of each view.

| Light | Shot | Picture | Game time | Meshes in view (of all) | Triangles in view | Materials |
|---|---|---|---|---|---|---|
| overcast daylight | cottage_street | `day_cottage_street.png` | Day 1 11:27 | 22 (1365) | 13776 | 22 |
| overcast daylight | by_water_street | `day_by_water_street.png` | Day 1 11:27 | 9 (1365) | 12962 | 9 |
| overcast daylight | by_water_aerial | `day_by_water_aerial.png` | Day 1 11:27 | 9 (1365) | 12962 | 9 |
| overcast daylight | row_street | `day_row_street.png` | Day 1 11:27 | 263 (1365) | 32738 | 261 |
| overcast daylight | row_aerial | `day_row_aerial.png` | Day 1 11:27 | 151 (1365) | 22160 | 151 |
| overcast daylight | bridge_street | `day_bridge_street.png` | Day 1 11:27 | 272 (1365) | 33810 | 270 |
| overcast daylight | bridge_aerial | `day_bridge_aerial.png` | Day 1 11:27 | 13 (1365) | 16036 | 11 |
| overcast daylight | brook_street | `day_brook_street.png` | Day 1 11:27 | 7 (1365) | 12826 | 7 |
| overcast daylight | station_street | `day_station_street.png` | Day 1 11:27 | 6 (1365) | 12726 | 6 |
| overcast daylight | station_aerial | `day_station_aerial.png` | Day 1 11:27 | 7 (1365) | 12826 | 7 |
| overcast daylight | station_ride | `day_station_ride.png` | Day 1 11:27 | 167 (1365) | 23356 | 167 |
| overcast daylight | village_aerial | `day_village_aerial.png` | Day 1 11:27 | 383 (1365) | 38250 | 383 |
| wet dusk | cottage_street | `dusk_cottage_street.png` | Day 1 18:27 | 28 (1472) | 15528 | 28 |
| wet dusk | by_water_street | `dusk_by_water_street.png` | Day 1 18:27 | 11 (1472) | 14666 | 11 |
| wet dusk | by_water_aerial | `dusk_by_water_aerial.png` | Day 1 18:27 | 10 (1472) | 14654 | 10 |
| wet dusk | row_street | `dusk_row_street.png` | Day 1 18:27 | 267 (1472) | 32442 | 267 |
| wet dusk | row_aerial | `dusk_row_aerial.png` | Day 1 18:27 | 152 (1472) | 23852 | 152 |
| wet dusk | bridge_street | `dusk_bridge_street.png` | Day 1 18:27 | 275 (1472) | 33502 | 275 |
| wet dusk | bridge_aerial | `dusk_bridge_aerial.png` | Day 1 18:27 | 13 (1472) | 15692 | 13 |
| wet dusk | brook_street | `dusk_brook_street.png` | Day 1 18:27 | 10 (1472) | 14542 | 10 |
| wet dusk | station_street | `dusk_station_street.png` | Day 1 18:27 | 7 (1472) | 14418 | 7 |
| wet dusk | station_aerial | `dusk_station_aerial.png` | Day 1 18:27 | 8 (1472) | 14518 | 8 |
| wet dusk | station_ride | `dusk_station_ride.png` | Day 1 18:27 | 169 (1472) | 25060 | 169 |
| wet dusk | village_aerial | `dusk_village_aerial.png` | Day 1 18:27 | 385 (1472) | 39954 | 385 |

## For the reviewer

For each picture: compare with the references named, then write Pass, Minor or Major and the defects seen (ART-02: inspect the actual image; a picture that was taken is not a picture that passed).

### The cottage on its own, from across Waterside (overcast daylight)

- Picture: `day_cottage_street.png`
- Answers: COT-01 (first standalone cottage target)
- Look for: Proportions and material depth at street level; wall and roof thickness, recessed openings, chimneys; level door threshold and the path from the lane to the door.
- Verdict: ____
- Defects: ____

### The cottage beside the brook, its path from the lane (overcast daylight)

- Picture: `day_by_water_street.png`
- Answers: COT-19 (cottage beside water, usable path from the lane to the door)
- Look for: The path from the lane reaches the door; the cottage sits above the water meadow; the brook reads beyond it.
- Verdict: ____
- Defects: ____

### Waterside from above: the lane, both cottages and Rye Brook (overcast daylight)

- Picture: `day_by_water_aerial.png`
- Answers: COT-19, COT-01 (from above)
- Look for: Silhouettes readable; the two cottages feel like one place with the villages; the brook's channel and meadow.
- Verdict: ____
- Defects: ____

### West End's terrace curving away, from the pavement (overcast daylight)

- Picture: `day_row_street.png`
- Answers: COT-05 (close-set row); SYS-04 curved frontage
- Look for: Party walls and roof joins along the curve with no gaps or overlaps; a coherent palette with some variation; door thresholds level.
- Verdict: ____
- Defects: ____

### West End from above (overcast daylight)

- Picture: `day_row_aerial.png`
- Answers: COT-05 (from above)
- Look for: Silhouettes stay readable along the curve; variation feels like one place, not a uniform grid.
- Verdict: ____
- Defects: ____

### Alderfield Road coming to the bridge over Rye Brook (overcast daylight)

- Picture: `day_bridge_street.png`
- Answers: COT-09 (how the lane and bridge fit the village)
- Look for: The bridge's profile, approaches and parapets; how its joins meet the lane; the brook below.
- Verdict: ____
- Defects: ____

### The lane, the bridge and the brook from above (overcast daylight)

- Picture: `day_bridge_aerial.png`
- Answers: COT-09 (from above)
- Look for: The bridge sits in the lane's line; approaches graded; the brook passes under; silhouettes readable.
- Verdict: ____
- Defects: ____

### Rye Brook from its bank, looking down to the bridge (overcast daylight)

- Picture: `day_brook_street.png`
- Answers: T-12 rain/river; COT-09
- Look for: The water moves; in the rain, rings on it; the meadow and banks; the bridge above.
- Verdict: ____
- Defects: ____

### Alderfield station from the end of Railway Lane (overcast daylight)

- Picture: `day_station_street.png`
- Answers: RAIL-04, RAIL-02/03 (walking route from the road to the platform)
- Look for: A legible walk from the road to the platform; platform edges, lamps and furniture (none yet).
- Verdict: ____
- Defects: ____

### Alderfield station and the line from above (overcast daylight)

- Picture: `day_station_aerial.png`
- Answers: RAIL-04 (from above)
- Look for: Platform and line composition; the station's approach; the train at the platform.
- Verdict: ____
- Defects: ____

### From a window seat of the train at Alderfield (overcast daylight)

- Picture: `day_station_ride.png`
- Answers: RAIL-04 (from the passenger's viewpoint); T-12 train ride
- Look for: The platform and the village beyond at passenger eye height; nothing floating or clipping.
- Verdict: ____
- Defects: ____

### Brackford from above (overcast daylight)

- Picture: `day_village_aerial.png`
- Answers: T-12 aerial scale; COT-05, COT-09
- Look for: The whole village reads as one English place: streets, rows, the green spaces and the lane out to the bridge.
- Verdict: ____
- Defects: ____

### The cottage on its own, from across Waterside (wet dusk)

- Picture: `dusk_cottage_street.png`
- Answers: COT-01 (first standalone cottage target)
- Look for: Proportions and material depth at street level; wall and roof thickness, recessed openings, chimneys; level door threshold and the path from the lane to the door.
- Verdict: ____
- Defects: ____

### The cottage beside the brook, its path from the lane (wet dusk)

- Picture: `dusk_by_water_street.png`
- Answers: COT-19 (cottage beside water, usable path from the lane to the door)
- Look for: The path from the lane reaches the door; the cottage sits above the water meadow; the brook reads beyond it.
- Verdict: ____
- Defects: ____

### Waterside from above: the lane, both cottages and Rye Brook (wet dusk)

- Picture: `dusk_by_water_aerial.png`
- Answers: COT-19, COT-01 (from above)
- Look for: Silhouettes readable; the two cottages feel like one place with the villages; the brook's channel and meadow.
- Verdict: ____
- Defects: ____

### West End's terrace curving away, from the pavement (wet dusk)

- Picture: `dusk_row_street.png`
- Answers: COT-05 (close-set row); SYS-04 curved frontage
- Look for: Party walls and roof joins along the curve with no gaps or overlaps; a coherent palette with some variation; door thresholds level.
- Verdict: ____
- Defects: ____

### West End from above (wet dusk)

- Picture: `dusk_row_aerial.png`
- Answers: COT-05 (from above)
- Look for: Silhouettes stay readable along the curve; variation feels like one place, not a uniform grid.
- Verdict: ____
- Defects: ____

### Alderfield Road coming to the bridge over Rye Brook (wet dusk)

- Picture: `dusk_bridge_street.png`
- Answers: COT-09 (how the lane and bridge fit the village)
- Look for: The bridge's profile, approaches and parapets; how its joins meet the lane; the brook below.
- Verdict: ____
- Defects: ____

### The lane, the bridge and the brook from above (wet dusk)

- Picture: `dusk_bridge_aerial.png`
- Answers: COT-09 (from above)
- Look for: The bridge sits in the lane's line; approaches graded; the brook passes under; silhouettes readable.
- Verdict: ____
- Defects: ____

### Rye Brook from its bank, looking down to the bridge (wet dusk)

- Picture: `dusk_brook_street.png`
- Answers: T-12 rain/river; COT-09
- Look for: The water moves; in the rain, rings on it; the meadow and banks; the bridge above.
- Verdict: ____
- Defects: ____

### Alderfield station from the end of Railway Lane (wet dusk)

- Picture: `dusk_station_street.png`
- Answers: RAIL-04, RAIL-02/03 (walking route from the road to the platform)
- Look for: A legible walk from the road to the platform; platform edges, lamps and furniture (none yet).
- Verdict: ____
- Defects: ____

### Alderfield station and the line from above (wet dusk)

- Picture: `dusk_station_aerial.png`
- Answers: RAIL-04 (from above)
- Look for: Platform and line composition; the station's approach; the train at the platform.
- Verdict: ____
- Defects: ____

### From a window seat of the train at Alderfield (wet dusk)

- Picture: `dusk_station_ride.png`
- Answers: RAIL-04 (from the passenger's viewpoint); T-12 train ride
- Look for: The platform and the village beyond at passenger eye height; nothing floating or clipping.
- Verdict: ____
- Defects: ____

### Brackford from above (wet dusk)

- Picture: `dusk_village_aerial.png`
- Answers: T-12 aerial scale; COT-05, COT-09
- Look for: The whole village reads as one English place: streets, rows, the green spaces and the lane out to the bridge.
- Verdict: ____
- Defects: ____

## The asset register (ART-05)

| Asset | Category | Readiness | Judged against |
|---|---|---|---|
| cottage (detached, ec.cottage) | building | simulation placeholder | COT-01 standalone cottage; Cotswold kit direction |
| terraced, Georgian, semi-detached and detached houses | building | simulation placeholder | COT-05 close-set row; party walls and roof joins |
| shop with flat, pub, school, church, farmyard | building | simulation placeholder | PUB-02/05 pub; church and churchyard kit |
| station building and platform | building (station kit) | simulation placeholder | RAIL-02 to RAIL-05 station kit |
| streets, lanes and footpaths (tarmac and gravel ribbons) | road surface | simulation placeholder | COT-09 lane; wet paving (PUB-02) |
| road bridge (raised ribbon on ramps) | bridge | simulation placeholder | COT-09 bridge: profile, approaches, parapets, joins |
| railway line and viaduct | bridge / rail | simulation placeholder | RAIL-04 terrain and platform composition |
| train (wire boxes per car) | vehicle | simulation placeholder | two-car unit; seen from a window seat |
| brook water (flowing ribbon) and meadow | water | simulation placeholder | COT-09, COT-19; rain rings |
| rain, puddles and rain rings | weather effect | simulation placeholder | wet dusk (PUB-02) |
| people (capsules) | person | simulation placeholder | crowd citizens (asset playbook workflow A) |
| cars and the county bus (boxes) | vehicle | simulation placeholder | vehicle kit |
| fields, sheep and wildlife (simple shapes) | animal / field | simulation placeholder | asset playbook workflow C (fox, hedgehog, badger) |
| ground, sky and sun | lighting | simulation placeholder | overcast daylight and wet dusk |
