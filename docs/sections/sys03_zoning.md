# Section 51: zone a street's frontage, a curved Georgian crescent with its own addresses, raised floors (G3, T-02 part 2)

Source: SYS-03 "Building, zoning and editing" (Core), method 1, Zone: "paint residential,
commercial, industrial, agricultural, civic or mixed-use areas; the game subdivides frontage into
plots"; method 3, frontage: "draw a street, then zone along it; plots follow its line". SYS-04
(Organic English places) asks for "curved terraces and crescents, irregular plots, backland and
gardens" and its test: "build a curved Georgian residential crescent; each house has its own
address, plot and access". T-02 (G3): "Place and nudge a building freely, rotate, undo/redo; zone
irregular frontage; create valid curved Georgian residential crescent with separate addresses."
KD-13 #4 (organic English places): no mandatory grid; curved frontage and irregular plots.

Section 50 did the first part of T-02 (placing at any angle, nudges, undo and redo). This section
does the rest: zoning along any street, the crescent and its addresses, and raised floors (the
"elevation" SYS-03 lists for plopped buildings).

Status: in review. Evidence: `evidence/sec51_zoning/zoning_report.md` (11 of 11) and
`crescent.png`. Tests: `crates/sim/tests/zoning.rs` (20) and the game's `zoning_tests`. Run it:
`cargo run --release -p ec_headless -- zoning`.

## Design

### Plots along a street

**`ZoneFrontage { a, b, left, kind }`** (tag `zone`) lays plots along one side of a street from
`a` to `b` (both within 40 m of its middle line): straight, bent or curved, whatever the street
does, and on the left of the way from `a` to `b` or its right. The street both points are nearest
is the one zoned (at a corner either street is near the start).

The plots' fronts stand back from the street's middle by the kind's setback. Along that front
line the frontage is divided into plots of the kind's width. Each plot's side lines run square to
the street where they meet it (at a bend, along the bisector of the two directions), so:

- behind the outside of a curve the side lines fan out and the gardens widen, as behind the Royal
  Crescent;
- inside a curve they close in; a plot that would come to a point or fold over, or with a side
  under 2 m, is left out ("the street bends too sharply there").

Each boundary between two plots is worked out once and used by both, so neighbouring plots, and
the houses built on them, meet on exactly the same line: a party wall with no gap and no overlap
(a test checks every pair, corner for corner). Plots where something already stands (a building,
a road or path, a field, a brook, the railway, a flood defence, another plot) are left out and the
message says why, each reason once with a count ("3 left out (Cottage 1 stands there: 2, Mill
Lane runs through it: 1)").

**Kinds** (`ZoneKind`):

| Kind | Plot width | House depth | Plot depth | Front from street middle | Side gap | Ground floor |
|---|---|---|---|---|---|---|
| Terraced houses | 5.0 m | 10 m | 22 m | 6.5 m | none | at ground |
| A Georgian terrace | 5.0 m | 12 m | 32 m | 8.5 m | none | 0.9 m up |
| Semi-detached houses (pairs) | 7.5 m each half | 9 m | 23 m | 10 m | 1.25 m outside each pair | at ground |
| Detached houses | 12 m | 9 m | 21 m | 12 m | 1.5 m each side | at ground |

The Royal Crescent's front of about 150 m holds 30 houses (Historic England list entry 1394736),
5 m each, used for both terraces. Gardens are at least the Essex Design Guide's 50 m² for smaller
houses and 100 m² for larger ones. Semi-detached and detached widths are design calls, and their
plots vary in width by up to 10% and 15% (seeded, so the same every time); terraces keep an even
rhythm. Four new houses join the catalogue (terraced house from 1700, Georgian town house from
1714, semi-detached from 1830, detached from 1700); the era rules (Section 31) apply to them.

### Addresses

Each plot has a number on its street: odd on the left of the street's own direction (from the end
it was first drawn from), even on the right, carrying on from the highest number on that side. A
house built on a plot is named by its address ("7 Royal Crescent"), and so are its home, its
places and its doors. **`NameStreet { at, name }`** (tag `namestreet`) names the street nearest
`at` (1 to 40 letters, no two streets alike); the houses on its plots take their new addresses.

### Building on the plots

- **`DevelopPlot { zone, plot }`** (tag `developplot`) builds the plot's house, fitted to the plot:
  its walls on the plot's side lines (or in from them by the gap), its door in the middle of its
  front. A house on a curved plot is not a rectangle; its true four corners are its footprint and
  its placement record (Section 50), and every check uses them.
- **`DevelopZone { zone }`** (tag `developzone`) builds every free plot at once, as a speculative
  builder put up a whole crescent.
- **`SetZoneAuto { zone, on }`** (tag `zoneauto`): a zone left to itself (on by default) builds one
  plot a day at 07:00 while newcomers are welcome and its council's area has fewer than two empty
  homes.
- **`Unzone { zone }`** (tag `unzone`) frees the zone's unbuilt plots; built ones stay.

Zoned land is kept: a building, field or defence may not be put on a plot, and a road may cross a
free plot but not a built one's garden. The builder pays the council's levy on each house, as for
any other building. Undo and redo (Section 50) take back zoning, building, naming and raising.

### Raised floors

**`SetFloorRaise { building, mm }`** (tag `floorraise`) lifts a building's ground floor 0 to 1.5 m
above the ground, in 5 cm steps, while nobody lives or works there. Water must then rise that much
higher before it is over the floor: flood damage, the flood-risk count and the defences'
protection all use the raised floor. A Georgian house is built with its ground floor 0.9 m up over
its basement area (a design call). The Environment Agency's standing advice for new homes is a
floor at least 600 mm above the expected flood level.

### Saves

All of it is kept in a `zoning` chunk, saved only once something is zoned or raised, so every
older world is unchanged. On load each plot must have four corners and four house corners. The
invariants check that each built plot's house is where its plot says, plots do not overlap, numbers
are unique and on the right side's parity, and raised floors are in range.

### The game

- **Shift+Z** takes the zoning tool (again: terraced, Georgian, semi-detached, detached). Click
  beside a street on the side where the plots go, then where they should end: the plots it would
  make are drawn in yellow as the cursor moves, and the panel says how many, their numbers and
  any left out. Esc starts again.
- Every zoned plot is outlined on the ground (free plots bright, with their house's outline;
  built ones faint).
- **Click a plot** to see its zone: its address, its size, how many are built, whether it is
  building as homes are wanted. **Enter** builds its house, **Shift+Enter** every free plot,
  **Tab** turns building as wanted on or off, **F2** names the street (the village waits while
  the name box is open), **Shift+Backspace** unzones the free plots.
- A building's panel gives its address and raised floor; **PageUp** and **PageDown** raise and
  lower its ground floor 15 cm (Shift: 5 cm).
- Houses on plots that are not rectangles are drawn on their own four corners.

## Results

From `evidence/sec51_zoning/zoning_report.md` (filled in from the report).

## Independent review

To come.

## Limits and design calls

- **Numbers are odd and even** even on a street built on one side only. The real Royal Crescent
  is numbered 1 to 30 in a row; consecutive numbering is not offered yet.
- **A zone follows one street**: it does not turn a corner onto the next.
- **Numbers carry on from the highest on that side**, so plots zoned later between earlier ones
  are numbered out of order (no "7A").
- **The levy is the house's nominal size**, not its plot's true area.
- **A semi-detached half can stand alone** where its partner's plot was left out.
- **Plopped buildings have no numbers**; only houses on plots have addresses.
- **Raised floors do not change the way in**: no steps are modelled, and people walk in as before.
- **Paths from the doors of plopped buildings** may cross a neighbour's garden.
- **Not yet**: commercial, industrial and mixed-use zones (SYS-03's other zone types), backland
  plots behind the gardens, mews, painting zones by area rather than along a street.
