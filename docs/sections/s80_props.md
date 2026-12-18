# Section 80: props placed one at a time (register L1: GP-003)

Source: PRD v0.18 SYS-28 launch register, workstream L1 (building and design tools):

- GP-003 Individual prop placement: "Place, rotate, move and delete benches, bins, pots, signs,
  fences, lights and furniture independently."

Also GP-094 (selective demolition): the bulldozer's area clearing can now pick props.

Systems: SYS-03 (placement), SYS-16 (works), SYS-22 (persistence).

Status: merged. Checks: `ec_headless props` (8). Evidence: `evidence/s80_props/` (`report.md`,
pictures from the real game, `shots.sh` that took them). Tests: `crates/sim/src/props_tests.rs`
(12), the report's own test, and the game's `prop_ui_tests` (2).

## Props

Ten kinds, append-only: bench, litter bin, planter, fingerpost, fence panel (1.83 m), street lamp,
bollard, picnic table, tree and hedge (2 m). Each has a size, a height for drawing and a price (2026
tuning values in UK supplier and council ranges: a bench £600, a lamp column £2,500, a street tree
£1,500 with its pit, guard and watering).

A prop has a middle and a facing. The facing is a whole-number direction like a building's, so any
angle is kept exactly and every machine turns it the same way. `PlaceProp` ("prop"), `MoveProp`
("moveprop": a new spot and facing in one) and `RemoveProp` ("unprop") are builds like any other:
undoable while paused, in the journal, and paid for by the council in Management (moving or taking
one away: a quarter of its price, by hand or with the bulldozer). A removed prop keeps its number, so "Bench 3" always means the
same bench.

Saved in the chunk `props`, only once a prop has been placed.

## Where a prop may stand

Not in a building, brook, field, flood defence, on the railway or a castle's walls (as for
buildings); not in a street's carriageway (as designed, Section 79); not across a footpath, lane or
yard (within 75 cm of its line: it would block the way); not on another prop. Fence panels and
hedges of a run may overlap end to end (by a post), never through the middle. Under a bridge is
fine. Each refusal says why ("a bench cannot stand in the road (Road 1)", "it would block the
footpath (Cottage path)", "Bench 1 is in the way").

Buildings, roads, castles, flood walls, fields and the railway keep off props in turn, naming the
one in the way ("would stand on Street lamp 1: move or remove it first"); a street widened by
design may not take its carriageway over one. A bridge passes over them.

## In the game

- **Ctrl+B** is the props tool (again: the next kind). **[ ]** turn the next one 15 degrees. The
  prop is drawn under the cursor, green where it may stand and red where not. Click to place.
- Click a prop (no tool) for its panel. **Alt+arrows** move it 50 cm (Shift: 10 cm), **[ ]** turn
  it 15 degrees, **Ctrl+Backspace** takes it away.
- **Backspace** again and again: the bulldozer now clears an area of buildings, roads, both, props,
  or everything.
- Props are drawn as stand-in shapes at their size and facing until there is art.

## Limits

- Props are street furniture, counted and drawn. Lamps lighting the way at night, benches for
  walkers to rest on and bins for litter come with the systems that use them.
- No panel by number for QA pictures yet (pictures show the props from above).

## Independent review

/code-review (medium) found 6 problems, each fixed with a test written first:

1. A street redesigned wider could take its carriageway over a prop. It is now refused, naming it.
2. Castles, flood walls, fields and the railway could be built over props. They now keep off them.
3. Clearing props in an area was free in Management while taking one away by hand cost a quarter
   of its price. The area clear now costs the same.
4. With a prop's panel open, [ ] and Alt+arrows also moved the prop while another tool (flood wall,
   castle, building) was in use. They now act on the prop only with no tool taken up.
5. Two fence panels could lie along each other (only their middles were checked). Panels of a run
   now meet only end to end, overlapping by at most a post (20 cm).
6. A huge facing or position from a damaged journal or save could overflow. Facings are limited to
   1,000,000 each way and such props are refused (or have no footprint).
