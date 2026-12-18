# Section 89: Street View photography (register L1: GP-089)

Source: PRD v0.18 SYS-28 launch register, workstream L1 (building and design tools):

- GP-089 Street View photography: "Capture and save street-level panoramic views with position
  metadata."

Systems: SYS-18 (camera), SYS-22 (files). Builds on the street-level eye (Section 61) and the
photo album (Section 88).

Status: merged (register: built). Evidence: `evidence/s89_street_photos/` (`report.md`, pictures
from the real game, `shots.sh`). Tests: `crates/game/src/photos.rs` (8), `photo_tests` (3). Game
suite 237 pass.

## Taking a panorama

At street level (`` ` ``), Alt+P takes a panorama instead of a single photo. The panels and the
clock are hidden, the walker's eye is held level and still (keys held do nothing while it is taken),
and the camera's field of view is set so one frame is exactly a quarter turn across
(`photos::pano_vfov`: about 58.7 degrees up for a 16:9 window). The eye then turns right through
four quarter turns, a picture taken at each, and the four are joined side by side into one picture
(`photos::stitch`), saved as `pano_NNNN_dayD.png` in `photos/` beside the saves. Afterwards the field
of view, the panels and the walker's facing come back.

The album line (`pano ...`) keeps where the eye stood: metres east and north (the message gives
them, e.g. "Panorama taken at 150.0 m east, 14.0 m north"), its height, which way the first quarter
faced, the pitch (level), the village seed, the tick and the game's date. The album header is now
`ec-photos 2`; Section 88's `ec-photos 1` albums still read, and a game that does not know a later
header leaves the album alone.

## Going back

Places work as for photos from above. Alt+Shift+P to a panorama's place puts the walker back where
it stood, facing the first quarter (from above, it comes down into the street), and shows the old
panorama along the bottom, wide and shallow, with its date beside today's. Ctrl+Alt+P takes another
from exactly there. Going to a photo from above while walking brings the view back up. From a seat on
a train or bus neither is done (`` ` `` to step off first).

## Review

Code review (medium) found 3, all fixed: keys held while a panorama was taken turned or moved the
eye between quarters (now held still: the picture with Q held matches the one without, RMSE 0); a
save opened mid-panorama pulled the view back into the street and filed the picture under the old
village (now dropped, with a message); with `EC_NO_PANELS` the clock stayed hidden after a photo
(now back).

## Limits

- The panorama is four flat quarter views side by side (a "strip"), not a spherical projection:
  straight lines bend at the three joins.
- The eye's height is the walker's ground level; the game still draws the ground flat.
- Level only: looking up or down is not kept in a panorama.
