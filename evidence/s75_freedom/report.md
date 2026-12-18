# Section 75: construction freedom mode (GP-001)

Build ec_headless 0.1.0 (46bdd41, release, linux x86_64), 1.54ms. 10/10 checks pass.

- [x] Half a metre into a neighbour: refused as usual, built in freedom mode: as usual: "overlaps Cottage 1"; freely: "built Cottage 2; warning: walls run 0.5 m into Cottage 1 (freedom mode)"; panels: "Walls run 0.5 m into Cottage 1 (freedom mode)", "Walls run 0.5 m into Cottage 2 (freedom mode)"
- [x] Up to 1.0 m (eaves, a porch, a bay) and no further: 1.0 m: built; 1.5 m: "runs 1.5 m into Cottage 1: even in freedom mode walls may run into a neighbour's by 1.0 m at most"
- [x] Ways in still checked: a covered door and a door opening into a neighbour are refused: "would block Cottage 1's front door"; "its front door would open into Cottage 1"
- [x] Structure and land still checked: not on the street, and a door needs a street: "would sit on Road 1"; "front door needs a street within 25 m"
- [x] At any angle: a cottage turned 15 degrees tucks its corner in: as usual: overlaps Cottage 1; freely: "built Cottage 2; warning: walls run 0.6 m into Cottage 1 (freedom mode)", 593 mm in
- [x] The preview says what the build will do: preview: ["walls run 0.6 m into Cottage 1 (freedom mode)"]; build: "built Cottage 2; warning: walls run 0.6 m into Cottage 1 (freedom mode)"
- [x] Undo restores the street exactly; redo builds it again: before 31a738d414b93bc6, built 7d889bbb3f81bf29, undone 31a738d414b93bc6, redone 7d889bbb3f81bf29
- [x] Nudging keeps freedom mode and its limit: nudged 0.3 m in: 800 mm; again: "runs 1.1 m into Cottage 1: even in freedom mode walls may run into a neighbour's by 1.0 m at most", the street untouched
- [x] Saved, loaded and replayed from the journal the same, two days on: hash 577429a4a17495c0 (loaded 577429a4a17495c0, replayed 577429a4a17495c0); 0 problems
- [x] Outside freedom mode the usual rules stand, next to a free pair too: 0.1 m in: "overlaps Cottage 2"; wall to wall: built

## What the game says

- Refused as usual: overlaps Cottage 1
- Built freely: built Cottage 2; warning: walls run 0.5 m into Cottage 1 (freedom mode)
- Cottage 2's panel: Walls run 0.5 m into Cottage 1 (freedom mode)
- Refused: runs 1.5 m into Cottage 1: even in freedom mode walls may run into a neighbour's by 1.0 m at most
- Refused: would block Cottage 1's front door
- Refused: its front door would open into Cottage 1
