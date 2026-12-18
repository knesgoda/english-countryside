# Section 80: props placed one at a time (GP-003)

Build ec_headless 0.1.0 (da92891, release, linux x86_64), 6.20ms. 8/8 checks pass.

- [x] A lane dressed with every kind of prop: 2 × Bench, 2 × Litter bin, 2 × Planter, 1 × Fingerpost, 20 × Fence panel, 5 × Street lamp, 3 × Bollard, 1 × Picnic table, 5 × Tree, 10 × Hedge (2 m); 1.1 ms for all
- [x] A prop keeps out of the road, buildings and front paths: in the road: "a bench cannot stand in the road (Road 1)"; in a cottage: "a planter cannot stand in Cottage 3"; across a front path: "it would block the footpath (Cottage path)"
- [x] Props keep out of each other; fence panels meet end to end: a bin on the bench: "Bench 1 is in the way"; five fence panels in a run, each over the last one's post
- [x] Buildings and roads keep off props, naming the one in the way: a cottage: "would stand on Street lamp 1: move or remove it first"; a footpath: "would run through Street lamp 1: move or remove it first"
- [x] Moved, turned to any angle and taken away, each keeping its number: moved Bench 1; took away Bench 1; then Litter bin 2
- [x] The bulldozer clears the props in an area, and nothing else: would take away 27 props
- [x] Undo, redo, a save and the journal all give the same world: loaded true, replayed true, undone true, redone true
- [x] In Management the council pays for each prop: Street lamp put in: £2,500

## What the game says

- in the road: "a bench cannot stand in the road (Road 1)"
- in a cottage: "a planter cannot stand in Cottage 3"
- across a front path: "it would block the footpath (Cottage path)"
- would take away 27 props
