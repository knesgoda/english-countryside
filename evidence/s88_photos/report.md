# Section 88: before-and-after photos (GP-088)

Photos are the player's, kept beside the saves, so the checks are the game's tests:
`crates/game/src/photos.rs` (6) and `photo_tests` in `crates/game/src/builder.rs` (2).

- [x] The album reads back as written; damaged lines, and file names reaching out of the photos folder, are passed over
- [x] Places go by village (seed); a place's photos go by the game's date
- [x] Kept in `photos/photos.ecphotos` beside the saves (EC_OUT), read back in a new game
- [x] Alt+P asks for a photo; Alt+Shift+P goes through this village's places and then stops; Ctrl+Alt+P retakes at the place compared
- [x] Ctrl+P (planning) and P (people) are not taken by Alt+P

Pictures (`shots.sh`, real game under xvfb, the Section 74 looks street):
- `before_taking.png`: Alt+P on the street as saved (the photo itself is `game_photo_before.png`, taken by the game with its panels hidden).
- `after_compare.png`: a later run of the same village with the semi-detached house demolished; Alt+Shift+P put the camera back where it stood and shows the photo from before (the house still there) in the corner, dated, beside the view now (the house gone).
