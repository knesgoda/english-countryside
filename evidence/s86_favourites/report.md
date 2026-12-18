# Section 86: favourites and asset collections (GP-086)

Favourites live in the game (they are the player's, not the village's), so the checks are the game's
tests: `crates/game/src/favourites.rs` (6) and `fav_ui_tests` in `crates/game/src/builder.rs` (3).

- [x] A favourites file reads back as written, keeping lines it does not know; a later or damaged file is reported and not written over
- [x] Alt+F adds the tool in hand to the group (again: takes it out); groups are made as needed
- [x] Named with Ctrl+Alt+Shift+F; kept in `favourites.ecfav` beside the settings, read back in a new session
- [x] Alt+Shift+F takes up the next favourite; one from a pack not installed is passed over, said so, and kept in the file
- [x] Ctrl+Alt+F moves between groups (from an empty last group back to the first)

Pictures (`shots.sh`, real game under xvfb): a favourites file from an earlier session with
`building pack.tea_room` (not installed). `fav_first.png`: the first Alt+Shift+F takes up the bench.
`fav_cottage.png`: the third takes up the cottage, the tea room passed over and shown as missing.
