# Section 79: designing a street's cross-section (register L1: GP-002)

Source: PRD v0.18 SYS-28 launch register, workstream L1 (building and design tools):

- GP-002 Custom road designer: "Edit lane and verge cross-sections, sidewalks, cycleways, parking,
  trees, medians, surfacing and markings; connected graph regenerates safely."

Systems: SYS-03 (placement), SYS-05 (transport), SYS-22 (persistence).

Status: merged. Checks: `ec_headless roads` (9). Evidence: `evidence/s79_roads/` (`report.md`,
pictures from the real game, `shots.sh` that took them). Tests: `crates/sim/src/road_design_tests.rs`
(11), the report's own test, and the game's `road_design_ui_tests` (1).

## A street's cross-section

Every street has one. From the middle outward: its lanes (1, single track, to 4, each 2.5 m to
3.65 m) and a median (none, or 1 m to 5 m, with a lane each way); then on each side (left and right
of the way from the street's first end to its second) a cycle lane (1.5 m), parking at the kerb
(2 m, a bay every 6 m), a grass verge (up to 6 m) and a pavement (none, or 1.2 m to 4 m). Trees stand
in any verge at least 1.5 m wide, every 8 m to 30 m. The carriageway is tarmac, setts (cobbles),
gravel or concrete, marked with a centre line, no lines, or double yellow lines.

A street nobody has designed is standard: two 3.5 m lanes and 2 m pavements, tarmac, a centre line,
11 m wall to wall, as every street was drawn before. Only designed streets are saved (chunk
`roaddesign`).

Refused anywhere, saying why: a median on a single track, trees with no verge to stand in, parking
bays under double yellow lines, sizes out of range. Only streets have a cross-section (footpaths,
service lanes and yards are as built), and a bridge deck is as wide as it was built.

## The graph regenerates safely

`DesignRoad` ("roaddesign") changes no node or way: the street keeps its pieces, their lengths, its
junctions, the doors and paths joined to it. Routes, traffic and everything else carry on exactly as
before (the report runs a lived-in lane for a day with and without a design and finds them the
same in every other respect).

What a new cross-section may not do is grow into something. A side widened so that it would run
into a building ("it would run into Cottage 1 (8 m from the middle of the street)") or into another
street alongside is refused, and so is any widening toward a building the side already reaches.
Narrowing is always allowed, so a street that was already tight can still be slimmed. Once a street
is designed, a new building may not stand inside its width ("would stand in Road 1 as it is
designed"); standard streets are checked by their middle line, as always.

## Price

In Management the street's council pays for what changes (2026 tuning values inside the ranges UK
councils publish for highway works): the carriageway resurfaced when its surface, lanes or median
change (tarmac £45, setts £250, gravel £30, concrete £60 a m²), pavements laid £100 a m², verges
turfed £10 a m², cycle lanes £60 a m², parking bays marked £50 each, street trees planted £1,500
each (pit, stake, guard and three years' watering), lines painted £3 a metre. The village lane as a
setts boulevard with 20 trees and 33 bays: £423,650. Creative pays nothing. Undoable like any build.

## In the game

- Click beside a street: its panel shows the cross-section in words ("2 lanes of 3.5 m; left:
  cycle lane, parking, 3 m verge, 2 m pavement; ...; 20 trees") and the designer's line.
- **Tab** (Shift+Tab back) steps through the parts: lanes, lane width, left and right pavement,
  left and right verge, cycle lanes, parking, trees, median, surface, markings.
- **PageUp / PageDown** change the part, as one build (undoable while paused). A choice that cannot
  stand on its own is stepped past; one that would reach a building or street says so.
- The street is drawn as designed: kerbs, cycle lanes in green, parking bays ticked, verges with
  their trees, pavement edges, a median, dashed centre line or double yellow lines.

## Limits

- People and vehicles still keep to the standard street's lines (`bodies::LANE_MM`,
  `bodies::PAVE_MM`); per-street lines and lane counts in traffic come with lane management
  (GP-013). Parking bays are counted, not yet used: cars park at home (realistic parking is GP-011).
- The street's paved surface in the view is still the standard width; the design is drawn in lines
  over it until there is art for it.
- The check looks at buildings and other streets; fields, brooks and flood walls beside a street are
  not checked yet, and a new street built alongside a designed one is checked by its middle line.

## Independent review

/code-review (medium) found 5 problems, each fixed with a test written first:

1. A bridge narrowed could never be put back: the deck limit was compared with the street as it
   was, not as built. It now compares with the standard deck.
2. A building the street already reached never stopped it growing further toward it (placement
   checks only the middle line, so buildings inside the standard 5.5 m side happen). Any widening
   toward a building inside the new side is now refused.
3. On a hairpin, pieces were turned by the straight line between the street's ends, so left and
   right swapped part way round. The pieces are now walked as a chain from the first end.
4. Drawing scanned the whole network once per street every frame. One pass now groups every
   street's pieces, and a street's design is found by binary search.
5. The designed width was enforced only when redesigning: a cottage could then be placed in a wide
   verge. Placement now refuses a building inside a designed street's width.
