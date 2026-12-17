# T-18 at G5: accessibility, checked in the real game

Build ec_game 0.1.0 (branch g5/t18, release, linux x86_64), in an X server (xvfb, 1600x900
window, software rendering). `evidence/t18_g5/qa.sh` starts the game for each check, presses
the keys with xdotool (real key events through the window system, not test calls), reads the
settings file and takes the pictures. Run twice on 17 December 2026 (once by hand, once by the
script); every check passed both times. Cloud container, not the reference Mac.

**10 of 10 checks pass.**

- **PASS Ctrl+, opens the settings, worked by keyboard alone.** `Ctrl+,`, six `Down`, `Enter`,
  `B`, `T`: the panel opens over the game (paused), the chosen line marked `>> <<`, and says
  "T now does what B did, and B what T did"; the help lists the moved keys at its top
  (`1_settings_panel.png`).
- **PASS The settings are kept in their own file.** After that run `settings.ecprefs` holds
  `key KeyB KeyT` and `key KeyT KeyB` under the `ECPREFS 1` header with the other six settings.
- **PASS A moved key works in the next game.** A new game with the same file: the help still
  lists the moved keys, and pressing `T` takes up the building tool ("TOOL: Cottage")
  (`2_moved_key_kept_after_restart.png`).
- **PASS A caption for a collision close by.** The Section 63 save with a collision just
  happened, at 1x: "[Brakes and a thud] close by" (`3_caption_collision.png`).
- **PASS High contrast with the largest text.** Solid black panels with white borders, text at
  1.6 times, the caption over the panels where they meet (`4_high_contrast_largest_text.png`).
- **PASS A caption for a siren.** The same save at 30x, a picture every six seconds: the
  ambulance coming to the scene is captioned "[Siren: ambulance] close by, coming closer"
  (`5_caption_siren.png`; at 30x it is near for only a moment, so earlier pictures had none).
- **PASS Traffic lights show a shape as well as a colour.** Lights applied with `Enter` at the
  test crossroads: a cross above each red head, an arrow into the junction above the green one;
  the panel says "lights green now" and "lights red now" for each arm
  (`6_junction_lights_shapes.png`).
- **PASS Stop signs show their octagon, in high contrast.** Stop on two arms, paused, high
  contrast: an octagon above each Stop sign, heavier lines (`7_stop_signs_high_contrast.png`).
- **PASS Reduced motion stills the rain.** Heavy rain over the brook, two pictures one second
  apart, panels hidden, 1x: 175,208 of 1,440,000 pixels changed with the rain moving, 71 with
  reduced motion (the people walking); 176,561 and 69 in the first run.
- **PASS Steady lights do not flash.** An ambulance's blue light at a scene, paused, six
  pictures about half a second apart: as usual two of them differ from the first by 577 pixels
  (the light going off); with steady lights none differ.

## What the tests cover

The game's tests: `settings` (8), `captions` (5), `access_tests` (8); see
`docs/sections/t18_g5_access.md`. They include Bevy's own keyboard systems in an app: a moved
key does the other's job and never sticks, the panel opens on Ctrl+, without the comma also
turning a building, and what is changed is written, read back and used.

## Pictures

`contact_sheet.png` has all seven. Kevin's Mac was not used for these.
