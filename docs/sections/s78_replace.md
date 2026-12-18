# Section 78: replacing buildings like for like (register L1: GP-095)

Source: PRD v0.18 SYS-28 launch register, workstream L1 (building and design tools):

- GP-095 Replace asset tool: "Replace selected compatible instances in bulk; preserve
  transforms/identity as applicable and report exceptions."

Systems: SYS-03 (placement), SYS-20 (content packs), SYS-22 (persistence).

Status: merged. Checks: `ec_headless replace` (9). Evidence: `evidence/s78_replace/`
(`report.md`, pictures from the real game, `shots.sh` that took them). Tests:
`crates/sim/src/replace_tests.rs` (11) and the game's `replace_tests` (1).

## What a replace does

`ReplaceBuildings` ("replace" in the journal) takes a box, the definition to replace and the one to
put in its place. Every standing building of the first kind whose front lies in the box is swapped.

A swap keeps what makes the building itself:

- its id and name, its homes, shops and workplaces, so the households, tenancies, jobs,
  businesses and history stay with them;
- where its front stands and which way it faces (a zoned plot keeps its corners).

What changes is the definition: size, shape, where the doors are, the look, era and style. The doors
are laid out again with new paths to the street. The building's record notes the day ("rebuilt as a
Stone cottage (was a Cottage)").

## Compatible means like for like inside

The same homes, shops and workplaces on the same floors with as many people each, the same doors to
them on the same floors, and the same jobs. A cottage can become the stone cottage from a content
pack, a terraced or semi-detached house (one home each), or itself built mirrored. It cannot become
a terrace pair (two homes for one) or a bakery. An unlike pair is refused before anything is looked
at, saying how the two differ ("Cottage has 1 home, 1 door; Terrace pair has 2 homes, 2 doors: not
like for like"). A definition not available in the current era is refused too.

## Exceptions

Buildings of the right kind in the box that cannot be swapped now are left as they are and named
with the reason. It is all or nothing for each building; the command fails only if nothing could be
swapped.

| Left as it was | Says |
|---|---|
| Protected (GP-007) | "protected: lift its protection first (Shift+End)" |
| A stop, station, the road to the region or a landmark | named |
| A road joined to its door | named |
| Works, repairs or redevelopment under way | named |
| Someone on their way there or back, or a cart | "someone on their way" |
| In Management, not the parish's | "the owners of its homes keep it: in Management only they could rebuild it" |
| The new one would not fit | "overlaps Cottage 7", on a way, too far from a street, on a field ... |

## Price

In Management each swap is paid as rebuilding: taking the old one down (Section 76's £80 a m² of
floor) and building the new one (its catalogue price, or £2,200 a m² of floor for a home, which has
none: a tuning value inside the 2026 UK new-build range of roughly £1,800 to £3,000 a m²). Two
parish cottages rebuilt in stone cost £691,840. Creative pays nothing. Undoable like any build.

Nothing new is saved: the building's definition (already in the save) changes.

## In the game

On a building's panel:

- **Ctrl+Insert** offers what it could be rebuilt as, one at a time ("Rebuild Cottage 6 as Stone
  cottage (3 of 3)"); a mirrored offer is marked "(mirrored)".
- **Ctrl+Shift+Insert** rebuilds this one as the offer shown.
- **Alt+Insert** rebuilds every one like it within 100 m, and says which were left and why.

Both go through the undo history while paused, and the scenery is redrawn afterwards.

## Limits

- Only buildings: props and trees arrive with GP-003 and GP-004.
- Doors move with the new shape, so a building whose door a road is joined to is left as it was.
- The box picks buildings by definition; a selection of hand-picked buildings comes with GP-086
  favourites and selections.

## Independent review

/code-review (medium) found 5 problems, each fixed with a test written first:

1. Pressing Ctrl+Shift+Insert (or Alt+Insert) twice before choosing rebuilt the building as the
   first offer, which the player never saw. Now only an offer shown on the panel is used.
2. "This one" used a box round the footprint, which could catch a close neighbour's front (narrow
   terraced houses, streets at an angle). It now uses a box of just the building's own front.
3. In Management a box over two councils' villages billed one council for both. Like a clear, a
   replace now leaves what stands in another council's village ("rebuild it on its own").
4. A building could be swapped while a fire there was being dealt with or a crew drove to its
   door. Both now hold the swap back.
5. Colours chosen for the old building stayed on a new one that cannot take them (painted brick
   rebuilt as stone). They now go with the old fabric, and the record says so.
