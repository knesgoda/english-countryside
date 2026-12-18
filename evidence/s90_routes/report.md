# Section 90 evidence: cinematic camera routes (GP-090)

Pictures from the real game (`shots.sh`: xvfb, real key presses incl. Ctrl+Alt+Shift, the looks
lane from `ec_headless looks`). Checks are the game's tests: `crates/game/src/routes.rs` (7) and
`route_tests` in `crates/game/src/builder.rs` (4).

- `route_kept.png`: three keys added with Alt+V (turned with Q held between), kept with Ctrl+Alt+V;
  the messages give each key's time.
- `route_playing.png`: a new game, Ctrl+Alt+Shift+V plays Route 1; panels and clock hidden.
- `route_ended.png`: waited out: "Route 1 ended", panels back.

File written:

```
ec-routes 1
route 0 52 Route 1
key 0 0 150 -14 120 3.1415927
key 0 2.9802465 150 -14 120 5.607172
key 0 4.2374525 150 -14 120 5.607172
```
