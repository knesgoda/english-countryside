# Section 85: hedgehog highways (register L1: GP-010A)

Source: PRD v0.18 SYS-28 launch register, workstream L1 (building and design tools):

- GP-010A Hedgehog highways for houses: "Residential houses with private gardens should support
  optional hedgehog highways: small pass-through gaps or routes in fences, walls or garden
  boundaries so hedgehogs can move between neighboring gardens and nearby green space. Residential
  boundary assets, garden-layout tools and wildlife pathing should recognize these as valid
  traversal links."

Systems: SYS-03 (buildings and gardens), SYS-11 (props), SYS-12 (wildlife), SYS-22 (persistence).

Status: merged (register: built). Checks: `ec_headless hogs` (7). Evidence: `evidence/s85_hogs/`
(`report.md`, pictures from the real game, `shots.sh` that took them). Tests:
`crates/sim/src/hog_ways_tests.rs` (8), the report's own test, and the game's
`alt_shift_h_fences_the_gardens_and_alt_h_fills_a_gap`.

## Boundaries

| Boundary | To a hedgehog |
| --- | --- |
| Fence panel (the "fence" prop, close-board) | a barrier |
| Fence panel with a hedgehog gap | a way through, within 1 m of the gap |
| Hedge | no barrier (they go under) |
| Building | a barrier, as before (Section 47) |

Nothing changes for foxes, badgers or deer: they get over or under a garden fence.

## The gap

`HedgehogGap` (journal `hoggap`, Alt+H on a fence panel's panel) cuts a 13 cm by 13 cm hole at the
foot of the panel, the size Hedgehog Street (PTES and the British Hedgehog Preservation Society)
asks for; again, it is filled in. £15 a gap in Management (2026 tuning: a ready-made highway plate
fitted). Gaps are saved in the `hoggaps` chunk (only when there are some); a panel taken away takes
its gap with it.

## Fencing gardens

`FenceGardens` (journal `gardenfence`, Alt+Shift+H on a house) is the garden-layout tool: for every
built plot on the house's frontage it fences the back garden, each side from the back of the house
and the back, skipping lines already fenced (a shared side is fenced once). From the game it cuts a
gap in the middle panel of each new line, so every garden is linked to its neighbours and to the
ground behind; the command can also fence without gaps. Panels are £120 each in Management, as
placed one at a time.

## Pathing

A hedgehog's night out (Section 47) is planned leg by leg. A leg may not cross a fence except within
a metre of a gap, and a leg that crosses by a gap bends through it, so its round passes through the
hole. The planner also offers each gap nearby, a step either side, as somewhere to make for, so
hedgehogs find the highways rather than stumbling on them. Rounds are planned for each night, so a
new fence or gap counts from the next night.

On Market Street over six nights (`ec_headless hogs`): with the gardens fenced shut, 0 of 579
hedgehog legs cross a fence; with a gap in each boundary, 252 of 631 legs go through a gap and none
crosses a fence anywhere else.

Review (/code-review medium): 2 found and fixed. Where two lines of panels met at a garden's back
corner, the second line's corner panel was left out, leaving a way round every fence: lines now stop
6 cm short of a corner and a panel closes 13 cm (a gap's width) beyond each end, and anything left
out is reported (tested at every corner of both frontages). A hedgehog's way out of a building put
up round it ignored fences: it now keeps to them too (tested with a den built over and fenced round).

## Limits

- Walls are not in the game as boundaries yet (only buildings, fences and hedges); when they are,
  they take gaps the same way.
- The number of hedgehogs the gardens hold (Section 47's room) does not yet fall when gardens are
  shut in; shut-in hedgehogs keep to their own garden.
- Gaps are drawn as a dark arch at the panel's foot with a green ring to find them from above;
  placeholder art.
