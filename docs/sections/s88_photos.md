# Section 88: before-and-after photos (register L1: GP-088)

Source: PRD v0.18 SYS-28 launch register, workstream L1 (building and design tools):

- GP-088 Before-and-after photography: "Save dated views and compare same-location photos; no full
  historical reconstruction required."

Systems: SYS-22 (files), SYS-23 (presentation).

Status: merged (register: built). Evidence: `evidence/s88_photos/` (`report.md`, pictures from the
real game, `shots.sh`). Tests: `crates/game/src/photos.rs` (6), `photo_tests` (2). Game suite 234 pass.

## Taking and comparing

| Key | Does |
| --- | --- |
| Alt+P | take a photo of the view, panels hidden while it is taken (the clock line stays: the date is in the picture) |
| Alt+Shift+P | go to the next place photographed in this village: the camera goes back exactly where it stood and the first photo from there is shown in the corner, dated, beside the village as it is now; past the last place, comparing ends |
| Ctrl+Alt+P | while comparing, take another photo from exactly that spot (it joins the place) |

A photo is a PNG in `photos/` beside the saves (`EC_OUT`, else `out`), with a line in
`photos/photos.ecphotos`: its number, its place (the first photo from that spot), the village's
seed, the game's tick and date, and the camera (what it looked at, how far out, which way). Places
are per village: another village's photos are not offered. Nothing old is rebuilt: the "before" is
the picture, as the PRD allows.

## Limits

- Photos are taken from the aerial camera; street-level panoramas are GP-089.
- The comparison shows the first photo from a place; the caption gives the latest one's date too.
  Stepping through every photo of a place is for later.
- Two games writing the same photos folder at once would each write their own index.

## Review

Code review (medium) found 5, all fixed: panels stayed hidden after a photo; a retake used the current view
instead of the photo's; an unreadable index was overwritten and ids could clash with files on disk; "Photo taken"
was said before the file existed; the aerial-only rule was not enforced. The album fixes have tests (red first);
the camera and panel fixes were checked in the picture run (`before_taking.png` shows panels back).
