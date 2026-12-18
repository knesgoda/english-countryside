# Section 87: eyedropper (GP-087)

The eyedropper is a game tool, so the checks are the game's tests (`eyedrop_tests` in
`crates/game/src/builder.rs`, 5):

- [x] Alt+I on the mirrored shop with two chosen colours takes up the shop, mirrored, at its heading, with its colours
- [x] Placed, the new shop is the same type, mirrored, faces the same way and is painted the same (door, windows, walls, roof)
- [x] Alt+I on a bench takes up the bench at its turn; pointing at gravel takes up the gravel paint
- [x] With nothing picked, it says how to use it and leaves the tool as it was

Picture (`shots.sh`, real game under xvfb, the Section 74 looks street): `eyedrop_shop.png`, building 6
(the mirrored shop, red door, black window frames) inspected, Alt+I: the message says "Village shop
(mirrored) facing 0.0 degrees, in its 2 chosen colours" and the ghost is in hand (red where it would
overlap another shop).
