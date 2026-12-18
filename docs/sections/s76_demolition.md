# Section 76: demolition and selective clearing (register L1: GP-094)

Source: PRD v0.18 SYS-28 launch register, workstream L1 (building and design tools):

- GP-094 Selective demolition: "Filter region selection to trees, props, buildings, roads or
  utilities; preview and respect locks/access; undo."

Also SYS-03 masterplanning: "selective demolition with preview and undo".

Systems: SYS-03 (placement), SYS-16 (works), SYS-22 (persistence).

Status: merged (PR #84). Checks: `ec_headless demolition` (10). Evidence: `evidence/s76_demolition/`
(`report.md`, pictures from the real game, `shots.sh` that took them). Tests:
`crates/sim/src/demolition_tests.rs` (4) and the game's `placing_tests` (1 new).

## The foundation: taking a building down

Until now nothing in the game could take a building down. Buildings, their units, doors and places
are kept by id and every system finds them by id, so a demolished building keeps its id and its
record, and what made it a building goes:

- its footprint leaves the map (it is no longer drawn, and the ground is free to build on);
- its door paths and stairs are taken up, and its doors are marked so no road snaps onto them;
- its places become `Gone`: no household moves in, nobody goes there, nothing counts it;
- its placement record goes, a zoned plot it stood on is free again (and can take a new house), a
  council home leaves the council's stock;
- its building record notes the day it came down and keeps no upkeep after.

## What may come down (for now)

Only **empty homes**. Refused with the reason:

| Refused | Says |
|---|---|
| Someone lives there | "4 people live at 2 Market Street" |
| Someone is in it or on the way there | "someone is at ... or on the way there" |
| Protected (GP-007) | "20 Market Street is protected: lift its protection first (Shift+End)" |
| Works under way | "works are under way at ..." |
| Not only homes (shops, workplaces, public buildings) | "... is not only homes: for now only empty homes can be demolished" |
| In Management, someone else's | "the owners of its homes keep 28 Market Street: in Management only they could pull it down" |
| The road to the region | "the road to the wider region stays" |

Shops, workplaces and public buildings need their businesses, staff and services wound down first;
that comes with the replace tool and later sections.

## Selective clearing

`ClearArea` takes a box and a filter (buildings, roads or both). Everything wholly inside the box
that the filter names and that may go, goes, in one step and one undo; the rest stays and the
preview says why ("would demolish 5 buildings; 2 left: 12 Market Street (4 people live at 12
Market Street); 14 Market Street (...)").

A road goes only if no standing building's door opens onto it ("Market Street (19 doors open onto
it)") and removing it cuts nobody off from the region, judged after the buildings in the box are
gone. So clearing buildings and roads together takes a close and its empty cottages in one step,
where roads alone would leave the close.

Trees, props and utilities are not things a player places yet: props arrive with GP-003 and
GP-004, and utilities run under the streets and go with them. The filter has nothing of theirs to
pick until then.

## Price

£80 a square metre of floor (footprint by storeys), from Checkatrade's demolition guide
(September 2026): a small house of 80 to 120 m² £7,500 on average, a large one of 200 to 250 m²
£20,000. A terraced house (50 m² footprint, two storeys) costs £8,000. In Management the council
pays and may take down only what it keeps (its own homes); in Creative the subsidy pays, as for all
works.

## In the game

- **Backspace** (or Delete) is the bulldozer, removing one road as before. **Again**: clear an area
  of buildings; again: roads; again: both; again: back to one road. Click one corner, then the
  other. The box is drawn while choosing, and the tool line previews what would go and what stays.
- **Ctrl+Backspace** on a building's panel demolishes it, or says why not.
- Both go through the undo history while paused (Ctrl+Z puts everything back exactly), and the
  scenery is redrawn afterwards. The village panel counts only buildings still standing.

## Independent review

`/code-review medium` on the pull request found five things; each was reproduced by a failing test,
then fixed:

1. A footpath the player joined to a house's door lost its last stretch when the house came down.
   Now the house is refused until that road is removed ("Footpath 2 joins its door").
2. A clear whose road removal failed halfway left the buildings down, unpaid and not undoable. Now a
   clear is done on a copy and kept only whole.
3. The area preview was redone every tick and copied the whole world each time. Now it is redone
   only when the box changes, and the world is copied only when a road in the box needs judging.
4. In Management a box over two councils' villages billed one council for both. Now the first
   council's homes are cleared and the other's are left ("in another council's village: clear it on
   its own").
5. A demolished building's panel could stay open and still be painted or protected. Now the panel
   closes, and any work on a demolished building is refused ("20 Market Street was demolished").

## Limits

- Empty homes only (see above).
- No rubble, no demolition time: it is gone at once.
- Ids stay used: a demolished building's id is never given to a new one.
