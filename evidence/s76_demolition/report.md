# Section 76: demolition and selective clearing (GP-094)

Build ec_headless 0.1.0 (5a6c431, release, linux x86_64), 12.33ms. 10/10 checks pass.

- [x] Management: the council takes down one of its empty homes, at £80 a m² of floor: "demolished 18 Market Street; public works £8,000 from the parish (parish now £3,184,982.32)"; £8,000 paid by the council (100 m² at £80); its plot is free and the council has one home fewer
- [x] Refused with the reason: lived in, someone else's, protected, not only homes, the road to the region: "4 people live at 2 Market Street"; "the owners of its homes keep 28 Market Street: in Management only they could pull it down"; "20 Market Street is protected: lift its protection first (Shift+End)"; "Village shop 1 is not only homes: for now only empty homes can be demolished"; "the road to the wider region stays"
- [x] Creative: the subsidy pays, and the cleared plot takes a new house: "demolished 22 Market Street; public works £8,000 (Creative: paid by the subsidy)"; then "built 22 Market Street (Terraced house); levy £9,836 paid to the parish by the builder (parish now £3,202,818.32)"
- [x] Clearing buildings in a box: the 5 empty houses come down, the 2 lived in stay and say why: preview "would demolish 5 buildings, £40,000; 2 left: 12 Market Street (4 people live at 12 Market Street); 14 Market Street (4 people live at 14 Market Street)"; "cleared buildings: demolish 5 buildings, £40,000; 2 left: 12 Market Street (4 people live at 12 Market Street); 14 Market Street (4 people live at 14 Market Street); public works £40,000 (Creative: paid by the subsidy)"
- [x] Clearing roads: a lane nobody needs goes; Market Street, with homes on it, stays: lane: "would remove 1 road"; street: "nothing to clear; 1 left: Market Street (19 doors open onto it)"
- [x] Buildings and roads together: the close and its two cottages go in one step: roads alone: "nothing to clear; 1 left: Road 2 (2 doors open onto it)"; both: "cleared buildings and roads: demolish 2 buildings and remove 1 road, £23,040"
- [x] Undo puts the houses back exactly; redo clears them again: before 7475ab53a96a3b0e, cleared d4becaeeb3417a5a, undone 7475ab53a96a3b0e, redone d4becaeeb3417a5a
- [x] The ground is clear: no road joins the old door, and a cottage is built on the spot: a road end beside the old door stays where it is; "built Cottage 2"
- [x] Saved, loaded and replayed the same three days on; newcomers took other homes, none a gone one: hash dedec15f7fb0cb68 (loaded dedec15f7fb0cb68, replayed dedec15f7fb0cb68); 13 households; 0 problems
- [x] Its building record keeps the day it came down:   Spring 2026: demolished

## What the game says

- 18 Market Street: demolished 18 Market Street; public works £8,000 from the parish (parish now £3,184,982.32)
- Refused: 4 people live at 2 Market Street
- Refused: the owners of its homes keep 28 Market Street: in Management only they could pull it down
- Refused: 20 Market Street is protected: lift its protection first (Shift+End)
- Refused: Village shop 1 is not only homes: for now only empty homes can be demolished
- Preview: would demolish 5 buildings, £40,000; 2 left: 12 Market Street (4 people live at 12 Market Street); 14 Market Street (4 people live at 14 Market Street)
- Preview: nothing to clear; 1 left: Market Street (19 doors open onto it)
