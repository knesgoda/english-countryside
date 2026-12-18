# Section 79: designing a street's cross-section (GP-002)

Build ec_headless 0.1.0 (b701947, release, linux x86_64), 4.42ms. 9/9 checks pass.

- [x] Every street starts as streets were drawn before: Cross-section: 2 lanes of 3.5 m; left: 2 m pavement; right: 2 m pavement; 11 m wall to wall; tarmac, a centre line
- [x] A street gets setts, cycle lanes, parking and a tree-lined verge: Road 1: 2 lanes of 3.5 m; left: cycle lane, parking, 3 m verge, 2 m pavement; right: cycle lane, 2 m pavement; 19 m wall to wall; setts (cobbles), a centre line; trees every 10 m; 33 parking bays; 20 trees; 0.0 ms
- [x] The network regenerates safely: nothing joined to the street changes: 15 nodes and 20 ways before and after; a day of life the same in every other respect
- [x] A wider side may not reach a building it did not; narrowing is always safe: 4 m pavement on the cottages' side: fits; with a 1 m verge too: "it would run into Cottage 1 (8 m from the middle of the street)"
- [x] Nor another street alongside: a street 12 m away; a 2 m verge toward it: "it would run into Road 2"
- [x] What cannot be built anywhere is refused, saying why: a median needs a lane each way; trees need a verge at least 1.5 m wide to stand in; double yellow lines mean no parking: take the bays out first; a lane is 2.5 m to 3.65 m wide
- [x] A country lane: single track, verges, no pavements, no lines: Cross-section: single track 3 m; left: 1 m verge, no pavement; right: 1 m verge, no pavement; 5 m wall to wall; tarmac, no lines; people walk in the road
- [x] Undo, redo, a save and the journal all give the same world: loaded true, replayed true, undone true, redone true
- [x] In Management the street's council pays for what changes: Road 1 redesigned: £423,650

## What the game says

- Cross-section: 2 lanes of 3.5 m; left: 2 m pavement; right: 2 m pavement; 11 m wall to wall; tarmac, a centre line
- Road 1: 2 lanes of 3.5 m; left: cycle lane, parking, 3 m verge, 2 m pavement; right: cycle lane, 2 m pavement; 19 m wall to wall; setts (cobbles), a centre line; trees every 10 m; 33 parking bays; 20 trees
- it would run into Cottage 1 (8 m from the middle of the street)
- Cross-section: single track 3 m; left: 1 m verge, no pavement; right: 1 m verge, no pavement; 5 m wall to wall; tarmac, no lines; people walk in the road
