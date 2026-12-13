# Section 62: the T-12 visual review kit (G4)

Source: T-12 (G4, art direction; SYS-18, 19, 20): "Review approved assets, rain/river, a train
ride and dusk at street and aerial scales. Verify correct LOD and approved production assets.
Check the Cotswold cottage, curved row and bridge composition against COT-01, COT-05 and COT-09,
including door access, roof joins and a coherent material palette in overcast daylight and wet
dusk. Apply ART-01 to 05." The cottage, station and pub notes add COT-19, the platform "from the
passenger's viewpoint as well as from above" and PUB-02's wet dusk.

Status: merged (PR #66, 7274e07). The kit: `docs/playtest/T-12_G4_kit.md`. Evidence: `evidence/g4_review/`
(`review_report.md` 11 of 11, the 24 pictures, `contact_sheet.png`, `manifest.md`). Tests:
`crates/sim/tests/review.rs` (7), the game's `review_run` tests (6), `wet_view` (a path under the
street, the flat layers 5 mm apart) and `builder` (junction rings off the street view, the run
taking no keys and hiding the clock).

T-12 itself cannot pass yet: every asset is a simulation placeholder (ART-05 allows them before
the production art gates). This section builds what the review needs so that it can be run the
day production assets arrive, and records the placeholders' state honestly.

## Design

- **`ec_sim::review`**: the scene (the seed-52 region plus the lane Waterside with a cottage on
  its own and one beside the brook, built through the ordinary commands, the sky held
  overcast), the two lights (overcast daylight at 11:27:30 and wet dusk at 18:27:30 with rain
  from 15:30, both with a train at Alderfield's platform), the twelve shots (where the camera
  stands and what it looks at, in millimetres, with the references each answers and what to
  look for) and the asset register (`ASSETS`, with ART-05's readiness: placeholder, draft,
  technically validated, visually validated, founder approved; only the last is production).
- **`ec_sim::review_report`** (`ec_headless review`): 11 checks of what can be checked without
  eyes: built the same every time with nothing refused; the cottage beside the brook above its
  meadow (not at flood risk) with a 15 m path from the lane; the cottage on its own 22 m from
  any other building; every home reached on foot from Alderfield's platform; West End curved,
  44 of 45 neighbouring houses sharing a party wall within 5 mm (one break where a lane joins),
  level sills; the bridge 5 m over the brook with no ground crossing; the station camera standing
  on Railway Lane, a 5 m walk from it to the station's door and the platform reached on foot from
  Waterside; each light's sky, darkness and roads, saved and reopened the same; the train
  at the platform in both; every street camera on open ground near its subject; no asset called
  production.
- **`ec_game --review`** (`review_run.rs` and two systems in `builder.rs`): opens the scene
  paused, takes no keys, clicks or scrolling while it runs, hides the panels, the clock and the
  pointer, puts the camera where each shot says (above, at street
  level, or in the window seat of the train at the platform), waits for the view to settle,
  saves the picture (Bevy's screenshot; the `png` feature added to Bevy, no new crates) and notes
  the meshes, triangles and materials in view; daylight's shots, then dusk's world and its
  shots; then writes `manifest.md` with a blank verdict for each picture and closes, with an
  error (and a failing exit) if the manifest or any picture was not saved.

## Fixed from looking at the pictures

- Gravel paths were drawn at the street's height and flickered through it in shards where a
  doorstep path met a street: paths now lie 5 mm under the street (`wet_view::PATH_Y`).
- Junction rings (a planning mark) stood across street-level views like hoops: at street level
  and from a seat only the junction being inspected keeps its ring.

## Independent review

`/code-review medium 66` (Codex out of credit) found 8 nits, none blocking:

1. A key pressed during the run reached the game (Space started the clock, so the train could
   leave before its ride shot). Failing test first, then fixed: `review_quiet` clears keys,
   clicks and scrolling while the run is on, and `review_drive` keeps the world paused.
2. The reviewer's list named a picture file even where none was taken. Failing test, fixed:
   "Picture: none (why)".
3. A run that could not save its pictures or manifest still ended as a success. Failing test,
   fixed: `review_run::finish` fails the run, naming what is missing; the run waits up to 600
   frames for the last pictures before deciding.
4. Dusk's world was swapped in without resetting the view (the old train seat was kept).
   Failing test, fixed: `review_run::aim` resets the view on a new world, as opening a save does.
5. The clock was in every picture. Failing test, fixed: hidden with the panels; the pictures
   retaken.
6. Paths only 5 mm over the ground might flicker from far up. Checked rather than changed: the
   depth buffer (32-bit float, reverse Z, near 0.1 m) resolves about 0.03 mm at 320 m, and no
   flicker shows in `village_aerial`; a test now keeps every flat layer in order 5 mm apart.
7. Check 7 (the walk to the platform) measured from whichever street corner was nearest, so a
   station street cut off from everything still passed. Failing test (the station street made
   an island), fixed: it now measures from the street the station camera stands on and needs
   the platform reached on foot from Waterside.
8. A test's comment said 25 m and its assertion 40 m (straight line). Tightened: the walk along
   the path from the lane, within 25 m.

## Design calls

- The scene is the seed-52 region rather than a hand-made village: it already has the curved
  row, the lane and bridge, the brook and the stations, all made by the game's own commands.
- The cottage beside the brook stands just above its water meadow (about 34 m from the brook's
  line) rather than at the water's edge, so it is not at flood risk.
- Dusk is 30 minutes after sunset, the train's time at Alderfield.
- Pictures in the repository are reduced to 256 colours (about 3 MB for all 24).

## Limits

- No production assets, so no LOD, no roof joins to see and no material palette to judge.
- The run draws at the window's 1600 x 900; no higher resolution option.
- One region and one time of year; no frost or snow review (COT-14), which is a later pass.
