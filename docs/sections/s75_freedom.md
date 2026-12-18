# Section 75: construction freedom mode (register L1: GP-001)

Source: PRD v0.18 SYS-28 launch register, workstream L1 (building and design tools):

- GP-001 Construction freedom mode: "Override decorative snapping and overlap; structural/access
  constraints still validated; undo restores state."

Also SYS-03: "Clear overlap warnings, but support validated shared walls. Design around roads and
landscapes, not a forced grid."

Systems: SYS-03 (placement), SYS-16 (works), SYS-22 (persistence).

Status: merged (PR #83, 7046474). Checks: `ec_headless freedom` (10). Evidence: `evidence/s75_freedom/`
(`report.md`, pictures from the real game, `shots.sh` that took them). Tests:
`crates/sim/src/freedom_tests.rs` (5) and the game's `placing_tests` (1 new).

## What a player can do

With the building tool out, **Shift+Backslash** turns freedom mode on (again: off). The tool line
says "freedom mode", and the decorative snapping goes off with it: the grid (the cursor moves in
10 cm steps) and facing the street (`/` turns that back on by choice). Turning the mode off brings
the grid back.

In freedom mode a building's walls may run **up to 1.0 m into a neighbour's**: the eaves, a porch,
a bay window tucked under the next roof, the crooked joins of an old street. The preview and the
build both say how far ("walls run 0.5 m into Cottage 1 (freedom mode)"), and both buildings'
panels show it afterwards.

Every build in freedom mode is a build like any other: while paused, Ctrl+Z takes it back exactly,
Ctrl+Shift+Z puts it back, and Alt+arrows and `,` `.` nudge and turn the building just placed
(still in freedom mode, still within the limit).

## What stays checked

Decoration may overlap; structure and ways in may not:

| Refused | Says |
|---|---|
| More than 1.0 m into a neighbour (they would share rooms) | "runs 1.5 m into Cottage 1: even in freedom mode walls may run into a neighbour's by 1.0 m at most" |
| Over a neighbour's door, or with a wall through it | "would block Cottage 1's front door" |
| Its own door inside a neighbour | "its front door would open into Cottage 1" |
| On a road, path, brook, field, railway, flood defence, castle or someone's plot | as usual ("would sit on Road 1", ...) |
| A door with no street within 25 m | as usual |

Outside freedom mode nothing changes: buildings stand clear of one another, wall to wall at most,
even next to a pair built freely.

## Design

- **Freedom is part of the build, not a world setting.** The command is `PlaceBuildingFree` (the
  same fields as `PlaceBuildingAt`). So the journal records which buildings were placed freely,
  replaying it builds the same street, and undo needs no special case: turning the mode on or off
  changes nothing in the world and never ends the undo history. The masterplan, works prices,
  grants, eras and the playtest log treat it as any other building.
- **How far in** is measured exactly (`Footprint::overlap_depth_mm`): the least distance one
  building would have to move to stand clear, by the same separating axes as the overlap test, for
  square and turned buildings alike. The limit is `FREE_OVERLAP_MM` = 1,000 mm. English eaves
  overhang 300 to 600 mm; a porch or a shallow bay is about a metre deep. Further than that, the
  two would share rooms.
- **Nothing is saved for it.** The overlap is on the footprints the save already keeps, and the
  panel line is worked out from them.
- **Roads keep their snapping.** A road end within 3 m of a road joins it: that is how the network
  connects, not decoration, so freedom mode does not change it.
- **Gardens, fields and plots stay refused.** They are someone's land, not decoration. When props
  arrive (GP-003, GP-004), they are the next thing freedom mode lets buildings overlap.

## Independent review

`/code-review medium` on the pull request found two things; each was reproduced by a failing test,
then fixed:

1. Turning freedom mode on left facing the street on, so the ghost still snapped to the street's
   line. Now the mode turns it off.
2. A neighbour's door exactly on the new building's wall line passed the door check (only doors
   strictly inside were caught). Doors on the wall line now count as blocked.

## Limits

- Overlapping walls are drawn as they are: two roofs meet where they meet; nothing is trimmed.
- Only buildings placed with the building tool can be placed freely; houses built on zoned plots
  keep to their plots.
