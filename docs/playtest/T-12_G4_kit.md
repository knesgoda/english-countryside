# T-12 visual review kit (G4)

T-12 (G4, art direction): "Review approved assets, rain/river, a train ride and dusk at street
and aerial scales. Verify correct LOD and approved production assets. Check the Cotswold
cottage, curved row and bridge composition against COT-01, COT-05 and COT-09, including door
access, roof joins and a coherent material palette in overcast daylight and wet dusk. Apply
ART-01 to 05 ... no major visible defects or unverified production assets."

**Status: the kit is ready; T-12 cannot pass yet.** Every asset in the game is still a
simulation placeholder (boxes, capsules and wire shapes drawn by the game's code). The G3 pack's
question 2 (production art from the Wren/Rowan asset work, or procedural stand-ins) decides what
replaces them. When it does, this kit is run again unchanged and reviewed against the references.

## Run it

1. `cargo run --release -p ec_headless -- review` builds the scene and checks what can be
   checked without eyes (11 checks: door access, party walls on the curve, the bridge, the
   station's walk, the two lights, the train at the platform, every camera on open ground, the
   asset register). Writes `out/review_report.md`.
2. `cargo run --release -p ec_game -- --review` opens the same scene, takes every shot in
   overcast daylight and then in wet dusk (24 pictures, 1600 x 900), writes them to
   `out/review/` with `manifest.md` (each picture's game time, the meshes, triangles and
   materials in view, and a blank verdict for each), and closes. About two and a half minutes;
   the world stays paused, only the camera moves, and keys and the mouse do nothing until it
   closes. It exits with an error if the manifest or any picture was not saved.
3. Review each picture as below, filling in `manifest.md`.

The last run is in `evidence/g4_review/` (the pictures reduced to 256 colours to keep the
repository small; `contact_sheet.png` shows all 24).

## The scene

The seed-52 region (Section 52): Brackford and Alderfield, Rye Brook between them, Alderfield
Road over it on a bridge, the branch railway with a station at each. One lane is added through
the ordinary commands, **Waterside**, off Alderfield Road toward the brook, with a cottage
standing on its own (COT-01) and a cottage beside the water with its path from the lane
(COT-19). West End, Brackford's curving main street of terraced houses, is the close-set row
(COT-05); Alderfield Road and its bridge are the lane and bridge (COT-09). The sky is held
overcast from the start.

| Light | When | Sky | Roads |
|---|---|---|---|
| Overcast daylight | Day 1 11:27:30 | overcast (held) | dry |
| Wet dusk | Day 1 18:27:30 (sunset 17:57) | rain from 15:30 (held) | puddles |

A train stands at Alderfield's platform at both times.

## The shots

| Shot | What | Answers |
|---|---|---|
| cottage_street | The cottage on its own, from across Waterside | COT-01 |
| by_water_street | The cottage beside the brook, its path from the lane | COT-19 |
| by_water_aerial | Waterside from above: the lane, both cottages, Rye Brook | COT-19, COT-01 |
| row_street | West End's terrace curving away, from the pavement | COT-05; SYS-04 |
| row_aerial | West End from above | COT-05 |
| bridge_street | Alderfield Road coming to the bridge | COT-09 |
| bridge_aerial | The lane, the bridge and the brook from above | COT-09 |
| brook_street | Rye Brook from its bank, looking down to the bridge | rain/river; COT-09 |
| station_street | Alderfield station from the end of Railway Lane | RAIL-04, RAIL-02/03 |
| station_aerial | Alderfield station and the line from above | RAIL-04 |
| station_ride | From a window seat of the train at Alderfield | RAIL-04 (passenger's view); train ride |
| village_aerial | Brackford from above | aerial scale; COT-05, COT-09 |

Each shot's "look for" list is in the manifest and in `out/review_report.md`.

## How to review a picture (ART-02, ART-03)

- Open the picture itself and its reference photographs side by side. A picture that was taken
  is not a picture that passed.
- Buildings: wall and roof thickness, recessed openings, chimneys, coherent structure, level
  door thresholds, a path from the lane to the door, clean roof joins along a row, one palette
  with variation. Bridges: profile, approaches, parapets, joins. Station: platform edges,
  lamps, furniture, a legible walk from the road. Water: it moves, rain rings on it, banks.
  Dusk: warm window light and restrained reflections on wet paving (PUB-02).
- Write **Pass**, **Minor** (visible but does not spoil the view) or **Major** (spoils it, or is
  wrong) and name each defect.
- T-12 passes only with no Major defect and every asset in view founder approved (ART-05).

## What a production asset must bring (ART-04, ART-05)

Editable source and a reproducible recipe, a runtime glTF/GLB, previews from front, rear, side
and three-quarter plus game distance, metres, orientation, origin, normals, UVs, portable
materials, collision and placement anchors, triangle counts by LOD, material surfaces, texture
sizes and export size, and a provenance line (tool, version, licence, references and their
licences; see the asset playbook's licence gate). The PRD says to check the export in Godot; on
this project's engine (ADR-0001) that check is loading it in the game and taking this kit's
shots. Readiness moves from draft, needs review to technically validated, visually validated
and founder approved, recorded in the register (`ec_sim::review::ASSETS`).

## The asset register (ART-05)

Every asset the shots show is a **simulation placeholder** (provenance: drawn by the game's own
code, original, the project's): the cottages and houses; the shop, pub, school, church and
farmyard; the station and platform; streets, lanes and paths; the road bridge; the railway and
viaduct; the train; the brook and meadow; rain, puddles and rings; people; cars and the bus;
fields, sheep and wildlife; ground, sky and sun. None is production.

## Level of detail and cost (from the last run)

No LOD: every placeholder mesh is drawn at one level at any distance. In view: 6 to 385 meshes
of about 1,400 to 1,500; 12,700 to 40,000 triangles; and as many materials as meshes, because
each building gets its own material (a cost to fix when real assets come: shared, instanced
materials).

## My review of the placeholder pictures (13 December)

Reviewed by Claude, looking at each of the 24 pictures. This is the honest state of the
placeholders, for the record; it is not the T-12 review, which needs production assets and a
reviewer other than the author.

**Works already**

- West End's houses meet wall to wall round the curve, one even rhythm (`row_street`,
  `row_aerial`), and every door has its path to the street.
- Wet dusk: the roads go dark with puddles and rain rings, rain falls round the viewer, and the
  brook carries rings (`dusk_brook_street`, `dusk_bridge_street`).
- The train ride sits at passenger eye height beside the platform in both lights
  (`station_ride`), and the curved terraces read clearly from above (`village_aerial`).

**Major (all of them placeholder art, for the production assets to answer)**

1. Buildings are flat-roofed boxes: no roofs, so no roof joins to judge; no openings, chimneys,
   wall thickness or material depth (COT-01, COT-05).
2. Doors are tall green (homes) or blue (other buildings) capsules standing in front of the
   wall, far larger than a door.
3. The road bridge is a flat ribbon on ramps with wire railings: no parapets, profile or
   abutments (COT-09).
4. The station is a low box with a wire canopy: no platform edge, lamps or furniture (RAIL-04).
5. The train and cars are wire boxes: from a window seat there is no carriage at all.
6. Dusk has no window light and no street lamps (PUB-02), and the sky is near black 30
   minutes after sunset, which should still be civil twilight.
7. On a flat map the brook is hard to see from eye height: no banks, no fall of the ground
   (COT-19, COT-09); the cottage beside the water does not read as beside it.
8. One material per building: no shared palette, and as many materials as meshes.

**Fixed in this section (the renderer, not art)**

- Doorstep and garden paths flickered through the street surface in shards where they met it
  (drawn at the same height): paths now lie just under the street.
- Junction rings, a planning mark, stood across street-level and window-seat views like hoops:
  they now show only from above (or on the junction being inspected).
- The pointer's marks and the clock no longer appear in the review pictures, and the bridge
  shot no longer stands beside a road sign.

**Minor**

- Cars parked along West End are red wire boxes that cross the pavement.
- The bridge's raised ramps meet the lane with a visible kink at each end.
- Road centre and edge lines are drawn as thin lines that float above the surface at a
  distance.
