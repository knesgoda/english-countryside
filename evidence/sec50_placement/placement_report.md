# Section 50: place a building at any angle, nudge it, undo and redo

Build: ec_headless 0.1.0 (786ccfa, release, linux x86_64). Wall time: 6.67ms.

T-02 (G3, part 1) and SYS-03 "Plop": a building can be placed at any angle and nudged precisely, its true shape is checked (not a box), and builds can be undone and redone while time stands still. Run it: `cargo run --release -p ec_headless -- placement`.

## Checks: 10 of 10

- **PASS** A cottage stands at thirty degrees facing its street, its door joined to it: turned (true shape kept); its front corners stand 6.000 m and 6.000 m from the middle of the side street, its back corners 15.000 m and 15.000 m (front 6 m, depth 9 m); its front path is 6.000 m long and the door has a walk to the county road (405.999 m)
- **PASS** Turned neighbours half a metre apart are both built (exact shapes, not boxes): built (built Cottage 2; levy £14,163.84 paid to the parish by the builder (parish now £28,327.68)); their boxes overlap by 30.7 m², which the old box test would have refused, but their walls are 0.500 m apart
- **PASS** A turned cottage can share a wall with its neighbour: built (built Cottage 3; levy £14,163.84 paid to the parish by the builder (parish now £42,491.52)); the walls meet with -0.001 m between them (corners are whole millimetres; up to 5 mm counts as one shared wall)
- **PASS** Overlaps, a cottage across the high street and nonsense facings are refused, and nothing is built: half over the first cottage: "overlaps Cottage 1" (the preview said "overlaps Cottage 1"); across the high street: "would sit on Road 1"; facing nowhere: "a building must face some way (its facing was nil)"; facing with huge numbers: "its facing is given with numbers too large (at most 1000000000 each)"; buildings before 4, after 4
- **PASS** A cottage facing along an axis placed the new way is the same as the old quarter turn: old: built Cottage 1; levy £14,163.84 paid to the parish by the builder (parish now £14,163.84); new: built Cottage 1; levy £14,163.84 paid to the parish by the builder (parish now £14,163.84); graph, buildings, doors and places identical; the new one keeps its facing on record (1 placement)
- **PASS** Turned cottages keep their shape through a save, are lived in, and run on exactly as an unsaved twin: true shapes the same after loading; hash 9fd829c5d050c61f both; two days on with newcomers: loaded eca0d718c1124e4f, unsaved twin eca0d718c1124e4f; 3 of 3 turned cottages lived in; invariants: clean
- **PASS** Undo takes builds back one by one to exactly the world before; redo builds them again exactly: a cottage, a road (and a refused cottage), a cottage: undo three times gives hashes ea4d0aae95de3c5f, 3356266fcd6eba16, b1a30d38e7a80a2f (expected the world after the road with its refusal, after the first cottage, before anything); a fourth undo says "Nothing to undo"; redo twice gives the world after the cottage (same) and after the road (same); one undo step here keeps 7 KB
- **PASS** A cottage just placed can be nudged by 10 cm and turned by a degree, and stays one cottage: every corner moved by (100, 0) mm; then turned 1.000 degrees; still 2 buildings, and the journal holds one placing of it (the last)
- **PASS** Undo never rewinds the clock or reaches past another change: one second after building: "Nothing to undo now: time has moved on or something else has changed since the last build (pause before building to keep undo)" (the world untouched); after turning settlement on: "Nothing to undo now: time has moved on or something else has changed since the last build (pause before building to keep undo)"
- **PASS** Invariants hold in every world here (each turned footprint matches its record): clean

## What was placed

- Cottage at (16.398 m, 55.196 m) facing (-100000, -173205): built Cottage 1; levy £14,163.84 paid to the parish by the builder (parish now £14,163.84)
- Second cottage 8.500 m along the street: built Cottage 2; levy £14,163.84 paid to the parish by the builder (parish now £28,327.68)
- Third cottage wall to wall with the first: built Cottage 3; levy £14,163.84 paid to the parish by the builder (parish now £42,491.52)

## Undo, redo and nudges, as the player sees them

- Undone: built Cottage 2
- Undone: built Road 3: 60 m
- Undone: built Cottage 1
- Undo again: Nothing to undo
- Redone: built Cottage 1; levy £14,163.84 paid to the parish by the builder (parish now £14,163.84)
- Redone: built Road 3: 60 m; public works £48,540 (Creative: paid by the subsidy)
- Nudged 10 cm east: built Cottage 1; levy £14,163.84 paid to the parish by the builder (parish now £14,163.84)
- Turned a degree: built Cottage 1; levy £14,163.84 paid to the parish by the builder (parish now £14,163.84)
- Undo after a second of time: Nothing to undo now: time has moved on or something else has changed since the last build (pause before building to keep undo)
