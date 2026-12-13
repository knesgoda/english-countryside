# Section 50: place a building at any angle, nudge it, undo and redo (G3, T-02 part 1)

Source: SYS-03 "Building, zoning and editing" (Core), method 2, Plop: "select a specific
structure; drag, rotate/nudge precisely, switch snap on/off, adjust setback and elevation,
validate footprint and access before commit." It asks the sim to "store BuildingID, footprint,
transform, address, access points, parcel IDs and function independent of mesh", to give "clear
overlap warnings, but support validated shared walls", and to "undo/redo reversible build
commands; after simulation advances, do not pretend moving a house rewinds years of decisions."
KD-13 #2 (native precision): every placement is an exact transform and snapping is optional. T-02
(G3): "Place and nudge a building freely, rotate, undo/redo; zone irregular frontage; create valid
curved Georgian residential crescent with separate addresses."

This section is T-02's first part: placing, nudging and turning freely, with undo and redo.
Raised floors (elevation), irregular frontage zoning and the crescent are Section 51.

Status: merged (PR #54, 43d5135). Evidence: `evidence/sec50_placement/placement_report.md` (10 of 10) and
`turned_cottages.png`. Tests: `crates/sim/tests/placement.rs` (20) and the game's
`placing_tests` (10). Run it: `cargo run --release -p ec_headless -- placement`.

## Design

### Where a building stands

A building's **pose** is its front centre and the way its front faces. Until now a building could
face only south, east, north or west (`PlaceBuilding`'s quarter turns). A new journaled command:

- **`PlaceBuildingAt { def, front, face_x, face_y }`** (tag `buildingat`). The facing is a
  direction on the ground given as whole numbers, of any length (only its direction counts), each
  at most 1,000,000,000. The sim never uses angles or floating point: a corner is
  `front + (x across, y back)` turned by the facing, worked out in whole numbers and rounded to the
  nearest millimetre. Facing along an axis it is exact and gives exactly what `PlaceBuilding` gives
  (the report and tests compare the two worlds field by field). The game sends `PlaceBuilding` for
  a quarter turn, so such builds replay as before.

A building placed this way keeps its record: front, facing and its four corners, in a `placement`
chunk saved only once something has been placed this way, so every older world is unchanged
(regression: all 45 reports byte-identical apart from timings). A building placed with
`PlaceBuilding` keeps no record; its quarter turn is its box.

### Its true shape

Every footprint still has its box (`min`, `max`), which everything that only needs a rough extent
keeps using. A turned building also carries its true corners on its footprint (`turn`), put back
from the placement record when a save is loaded (a record that does not match its footprint's box
refuses the save). The checks that decide whether something can be built, or where a way can go,
use the true shape:

- **Other buildings.** Two boxes must not overlap at all, as before (touching is fine). Where
  either is turned, the separating-axis test on the two shapes decides; they may share up to 5 mm
  of wall (`TOUCH_MM`), because corners are rounded to the millimetre and two houses built wall to
  wall at an angle meet within a millimetre or two. In the report two cottages at 30 degrees half
  a metre apart are built although their boxes overlap by 30.7 m² (the old test would have refused
  them), and a third shares a wall with the first.
- **Ways through buildings**: roads, railways, temporary service accesses, defences and the paths
  from doors to streets. A way may run along a turned wall (up to 5 mm inside it, the same
  rounding) but not through it.
- **Fields, the railway, brooks and defences**: a turned building's true corners (fields), and its
  true shape grown by the clearance (brooks, defences).
- Flood depth and floor area use its true corners and area; picking a building in the game uses
  its true shape.

### Facing the street

`street_pose(graph, near, setback, reach)` gives the pose facing the street nearest a point, on
the side the point is, its front `setback` from the street's middle line and opposite the point.
The game uses it for the ghost; Section 51's frontage zoning will use it too. Roads have no width
in the sim, so the setback is measured from the middle of the street.

### Undo and redo

`EditHistory` is the player's undo, not part of the world: nothing in it changes how the world
runs, and it is not saved (a loaded game starts with no history). Before each build submitted
through it, it keeps the world as it was (the canonical save); undo loads that back, so the world
is exactly as it was before the build, journal included (the build is gone, not reversed). Redo
submits the same command again, and because the sim is deterministic the result is exactly the
world after it (the report compares hashes at each step). It remembers 30 builds.

The builds it takes back: placing a building (either command), building or removing a road,
building a railway or a flood defence, removing a flood defence, adding a field, placing or
removing a temporary service access.

The rule from SYS-03: undo works **only while nothing else has happened since**. The history knows
the world's hash after its last step; if the world has changed in any other way (the clock moved
on by a second, a setting changed, a non-build command), the history ends and undo says why. A
build refused through the history changes only the journal, which undo takes back with the build
before it. So moving a house never rewinds anyone's day. In the game this means undo works while
the clock is paused; a build made while it runs goes straight in, with no history and no copy of
the world kept, and Ctrl+Z says to pause first.

**Nudging and turning a building just placed** (`EditHistory::amend`): the history takes the last
build back and places it again moved or turned, as one step, all in a copy; if the changed build
is refused, the world is left exactly as it was and the refusal is said. It is still one building
with the same id, and the journal holds one placing of it.

### The game

- `X` turns the ghost a quarter; `,` and `.` a degree left or right (Shift: 15 degrees). The panel
  shows the heading ("front 30.0 degrees from south").
- `Alt`+arrows nudge the ghost 10 cm north, south, west or east (Shift: 1 m) and hold it there (a
  ring marks it; Esc lets go). The camera ignores the arrows while Alt is held, and they do not
  stop it following someone. A ghost facing the street is let go of the street's line by a nudge:
  it is held where it stood, facing the same way, and moves on from there.
- `/` turns the ghost to face the nearest street within 40 m; `;` and `'` bring its front nearer
  or further from the street's middle (3 to 20 m, 6 m to start). Turning by hand leaves the
  street's line.
- Backslash turns the 1 m grid off: the cursor moves in 10 cm steps (counted in whole
  millimetres, so a point 20 km out snaps as exactly as one at the centre).
- Just after a click places a building while paused, until the cursor moves 3 m away,
  `Alt`+arrows and `,` `.` move and turn that building (an amend).
- `Ctrl+Z` (or `Cmd+Z`) undoes, `Ctrl+Shift+Z` or `Ctrl+Y` redoes; roads, the railway, fields and
  defences drawn in the game go through the history too. After an undo the scenery is drawn
  afresh, as after loading.
- Turned buildings are drawn turned.

## Results

From `evidence/sec50_placement/placement_report.md`:

- A cottage facing a side street at 30 degrees: its front corners stand 6.000 m from the street's
  middle, its back corners 15.000 m; its front path is 6.000 m; its door has a walk to the county
  road.
- Its neighbour half a metre along: built, walls 0.500 m apart, boxes overlapping by 30.7 m².
  Another wall to wall: walls meeting 1 mm apart, within the shared-wall allowance.
- Refused, building nothing: half over the first cottage ("overlaps Cottage 1"), across the high
  street ("would sit on Road 1"), facing nowhere, facing with numbers too large.
- After a save the true shapes are the same, the hash is the same, and two days on with newcomers
  the loaded world and an unsaved twin have the same hash; all three turned cottages are lived in.
- Undo three times after a cottage, a road (and a refused cottage) and another cottage gives
  exactly the worlds before each; redo gives exactly the worlds after. One undo step here keeps
  7 KB.
- Nudged 10 cm: every corner moved exactly (100, 0) mm. Turned by a facing of 87 in 5,000: 1.000
  degrees.
- One second after a build, or after a setting changed, undo says no and the world is untouched.

## Independent review

`/code-review medium` on the pull request found eight things; each was reproduced by a failing
test, then fixed:

1. `X` on a building just placed and turned by hand went from the ghost's heading, not the
   building's (310 degrees became 910).
2. A field was checked against each building's box, so a field could not reach into the empty
   corner of a turned building's box.
3. Flood risk and the defences' protection counted a turned building's box corners.
4. A ghost facing the street could not be nudged towards or away from it.
5. Alt+arrows stopped the camera following someone.
6. The cursor's snap went through `f32` metres, so far from the centre it was off by a few
   millimetres.
7. The ghost could face a street shut for works, where no front door can be placed.
8. A comment gave the largest facing as a kilometre (it is a thousand).

## Limits and design calls

- **Facing as whole numbers.** The sim takes a direction, not an angle; the game turns degrees into
  a facing (a million times the sine and cosine, rounded). Corners are rounded to the millimetre.
- **The shared-wall allowance (5 mm)** is a design call for millimetre rounding. Plain boxes keep
  the old rule exactly.
- **Rough extents stay boxes**: wild animals' cover and garden cells, a building's region and
  village (by its centre, which is exact for a rectangle), the damage caravan's spot. A turned
  building's box is larger than it, so these are cautious, not wrong.
- **Undo needs time to stand still** (SYS-03's rule). Each step keeps a copy of the world: 7 KB in
  the report's village, a few megabytes in a town of thousands; 30 steps at most.
- **Moving a building after time moves on** is not undo: relocating standing (and occupied)
  buildings is G3 part 5 (T-23).
- **Not yet**: raised floors and front steps, frontage zoning and the crescent (Section 51);
  multi-select, align and group nudges (SYS-03 masterplanning, later).
