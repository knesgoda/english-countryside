# Section 89 evidence: street-level panoramas (GP-089)

Pictures from the real game (`shots.sh`: xvfb, real key presses, the looks lane from
`ec_headless looks`). Checks are the game's tests: `crates/game/src/photos.rs` (8) and
`photo_tests` in `crates/game/src/builder.rs` (3).

- `street_taking.png`: at street level after Alt+P. The message gives where the eye stood
  ("Panorama taken at 150.0 m east, 14.0 m north") and the panels are back.
- `game_pano_before.png`: the game's own panorama, 6400 x 900 (four 1600 x 900 quarters).
- `street_compare.png`: later, from above, the semi demolished; Alt+Shift+P brings the walker back
  to the spot and shows the panorama along the bottom, BEFORE and NOW dated.
- `street_turning.png` and the RMSE line: Q held while the panorama is taken; the picture is the
  same as without (RMSE 0).

Album line written:

```
ec-photos 2
pano 0 0 52 0 150 -14 0 3.1415927 0 pano_0000_day1.png Day 1 00:00:00  Spring, year 1
```
