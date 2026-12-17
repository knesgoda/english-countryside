# Section 71: accessibility (T-18 at G5)

Source: T-18 (G5, SYS-17): "Verify remapping, text scaling, contrast/color-independent overlay,
motion reduction, focus and captions." SYS-17: scalable text and UI, high contrast and
colour-independent overlays and patterns, captions and visual equivalents for audio alerts,
reduced motion, flashing and camera shake, pause, adjustable speed, input remapping and focus
order; the junction editor uses text, icons or patterns as well as colour for signal and priority
state.

Status: built on branch `g5/t18` (PR open). Game only: the simulation is unchanged.
Evidence: `evidence/t18_g5/` (`report.md`, seven pictures, `qa.sh` that takes them by pressing
the keys in the real game). Tests: the game's `settings` (8), `captions` (5) and `access_tests`
(8).

## What changed in the game

- **Settings in a file of their own.** The player's settings are kept in
  `out/settings.ecprefs` beside the saves (or the file `EC_SETTINGS` names), never in a save: a
  save is the village, these are the player's, and every game reads them. Plain text, one
  setting a line, so it can be read and mended by hand:

  ```text
  ECPREFS 1
  text larger
  reduced_motion on
  steady_lights off
  collisions standard
  high_contrast off
  captions on
  key KeyT KeyB
  key KeyB KeyT
  ```

  A line that cannot be read keeps its usual setting and the game says which (in the messages).
  A file that is not a settings file, or from a newer game, is not read: the usual settings are
  used and the file is kept as `settings.ecprefs.unreadable` before anything is written over it.
  Each change is written whole (to a file beside it, read back, then moved over the old one), so
  a failed write never leaves half a file; a failure is said once.
- **The settings panel: `Ctrl+,` (`Cmd+,` on a Mac).** The game pauses while it is open (and goes
  on as it was when it closes). It is worked by the keyboard alone, in a fixed order: `Up`/`Down`
  or `Tab`/`Shift+Tab` choose, `Enter` or `Space` change, `Left`/`Right` the text size, `Esc`
  closes. The chosen line is marked `>> <<`, not only by colour. Lines: text size; reduced
  motion; steady lights; collisions shown (standard or gentle); high contrast; captions; move a
  key's job; put every key back; close. The existing keys still work and are kept too: `Ctrl+F4`
  text size, `Ctrl+Shift+F4` reduced motion, `Ctrl+F6` collisions shown.
- **Moving keys.** "Move a key's job to another key": press the key whose job moves, then the
  key to put it on. The two swap, so every job keeps exactly one key and no key does two ("T now
  does what B did, and B what T did"). The help panel lists every moved key at its top ("T does
  what B did"); the rest of the help names keys by their usual jobs. Esc and the Shift, Ctrl, Alt
  and Cmd keys keep their jobs. How: the game's code keeps asking for the keys it always did;
  just after the keyboard is read each key pressed becomes the key whose job it does, and just
  before the next read it is turned back, so Bevy's own record of the keyboard never sees a swap
  and a held key cannot stick. The panel reads the keys themselves, never moved, so a key moved
  badly can always be put back. Typing a name is unaffected (it reads the letters typed).
- **Text and UI scaling.** Text size (normal, larger, largest: 1, 1.3, 1.6 times) now also sizes
  the settings panel and the captions, which grow with it and stay centred.
- **High contrast.** Solid black panels with a white border (the clock, the inspector, the
  help, the settings, the captions; name tags solid too) and heavier lines in the world (gizmo
  lines 3.5 px instead of 2).
- **Shapes beside colours.** Nothing in the junction view is told by colour alone now. Each
  traffic light head has a white shape above it: a cross for red, a cross over a bar for red and
  amber, a bar for amber, an arrow into the junction for green (and the lit lamp's place on the
  head, red at the top, green at the foot, as on a real one). A Give Way sign has a triangle and
  a Stop sign an octagon (their own shapes). A signal crossing's pole has an arrow across the road
  while people may cross and a cross while they wait. A closed road is crossed out every 10 m
  as well as red. Kept land shows its pattern (green belt, kept, conservation) always in high
  contrast, not only while planning. The junction panel says it in words too: "lights red now",
  "people may cross now" or "people wait now" beside each arm.
- **Reduced motion** (until now only the camera following something): the falling rain and snow,
  the rings where rain lands on water and the moving pattern on the brook all stand still.
- **Steady lights.** Blue lights shine steadily instead of flashing twice a second.
- **Captions for sounds.** The game has no sound yet, so these are the only way to know of a
  siren behind the houses. Shown low in the middle, newest last, at most four: a siren on blue
  lights (within 600 m: which service, how far, which way, coming closer or going away), a train
  (within 400 m, standing at the platform or on the move), a collision in the last game minute
  (within 250 m: "Brakes and a thud", or "Sudden braking" when collisions are shown gently or no
  one was hurt), the church bell in the quarter hour before a funeral (within 1 km). Heard from
  the eye: where the walker stands, or what the aerial camera looks at. A caption stays five
  seconds after its sound stops ("stopped"). Coming closer or going away is judged once it has
  done so by a metre, however many frames that takes, and a siren that has not moved a metre in
  three seconds is said to be neither. The bell only tolls for a funeral in the church (one held
  in the towns tolls nothing here). On by default; off in the settings.
- Pause and the four speeds were already there (`Space`, `1` to `4`).

QA only: `EC_SETTINGS` (the settings file), and over the file's settings without writing them
unless something is changed: `EC_TEXT=0..2`, `EC_PRESENT=gentle`, `EC_MOTION=1`, `EC_STEADY=1`,
`EC_CONTRAST=1`, `EC_CAPTIONS=0|1`, `EC_KEYS=KeyR:KeyT,...` (each moves the first key's job
onto the second).

## Checks

`evidence/t18_g5/qa.sh` drives the real game on an X server with real key presses (xdotool),
reads the settings file and takes the pictures; `evidence/t18_g5/report.md` has the results.
The tests:

- `settings`: the file round trip (and written twice, the same bytes); a bad line keeps its
  default and says so; keys that would leave a job without a key are not used; an unreadable or
  newer file is kept aside; moving a job swaps two keys, is always a permutation and undoes in
  reverse, and Esc and the modifiers refuse; the keyboard record moves whole and back; the panel
  is worked by keyboard alone in its fixed order; moving a key in the panel asks for both keys.
- `captions`: a siren heard near with its distance and way, not far off, nor a van without blue
  lights; closer, going away and lingering after it stops; only the newest four, and close by;
  a train by its nearest carriage.
- `access_tests` (with Bevy's own keyboard systems in an app): a moved key does the other key's
  job and never sticks; the panel opens on Ctrl+, pauses, swallows the comma (it does not also
  turn a building), and what is changed is written and read back, and the moved key works after;
  a setting changed by its own key is kept too; every signal, sign and crossing state has its own
  shape; high contrast panels are solid; the junction panel says what the lights and crossing
  show; captions hear a collision close by (gently worded when asked) and the bell before a
  funeral, near the church only.

## Review

`/code-review medium 77`: 2 findings, both fixed after a test that fails on the old code. At 1x
the siren captions almost never said which way a siren was going: each frame was compared with
the last, and positions are drawn between ticks, so an ambulance moves a quarter of a metre a
frame, under the metre needed (now judged from where it was when it last came or went a metre).
A funeral held in the towns (a village with no church) tolled a church bell at the county
boundary (now only funerals in the church).

## Limits

- The help panel names keys by their usual jobs, with the moved keys listed at its top; other
  text that names a key ("F1 again to switch") still names the usual key.
- Keys only: the mouse buttons and wheel cannot be moved; placing still needs a mouse.
- No screen reader, and no colour-blind palettes (the shapes and words stand in).
- The captions are for sounds the game will have; nothing plays yet. One caption a source
  (each siren, each train); no captions for weather or crowds.
- The settings file is beside the saves (`out/`), as the saves are, not in the system's
  settings folder.
- How often people on foot step out without looking (Section 70's lapses) is the village's, a
  journalled command (`lapses`), not the player's, so it is not in this file; there is still no
  in-game control for it.
- The first-playable view (no flags) is unchanged; all of this is in the main game
  (`--blank`, `--region`, `--families`, `--playtest`).
