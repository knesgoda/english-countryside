# Section 64: wild animals at every distance, with their names (T-34 at G4)

Source: T-34 (G2 to G6): "Track them as they travel ... through multiple rendering/simulation
fidelity tiers ... test journal accessibility, optional notifications and compact tracked-record
overhead ... G3–G6 integrated UI and acceptance". The wildlife journal line of the UI section:
"Journal navigation and map markers must work with keyboard alternatives, readable status labels
and reduced-motion camera behavior; do not force notifications." GP-096, FD-29.

Status: merged (PR #68, 3072c76). Checks: `ec_headless t34g4` (14 of 14: a night watched every minute from
four eyes, 3,364 views). Evidence: `evidence/t34_g4/` (`report.md`, six pictures and
`contact_sheet.png`). Tests: `crates/placeholder_view/tests/t34g4.rs` (4) and the game's
`wildlife_view` tests (8), plus marker picking added to the game's animal test.

The simulation is unchanged. The G2 sections (47 and 56) already keep the animals, the journal
(names, follows, first and last sightings, notes) and the truthful "where is it" status. This
section is the view of them: what is drawn from each distance, the names written beside them,
and the settings that make it readable. Nothing drawn is written back; the report compares the
world's hash before and after drawing every ten minutes.

## Design

- **`ec_placeholder_view::wildview`** works out, for an eye (the aerial camera's distance, or
  standing in the street), what is drawn of the wild animals. Pure and deterministic.
  - Up close (street level, or the camera 150 m out or nearer): each animal out in the open is
    drawn as itself. Further up, to 700 m: a marker each, the same size on the screen at any
    distance. Further still: animals not in the journal are counted by 250 m district ("3
    hedgehogs, 1 badger"); journal animals keep their marker. An animal in its earth, nest or
    lying-up place, past the map edge, dead or gone is not drawn as if out.
  - Name tags for every journal animal: the name and kind in words ("Ember (fox)"), or "a
    followed fox" if not named. Two journal animals with the same name and kind are told
    apart by their numbers ("Bramble (hedgehog ANI-0018)"). A rename shows from the next frame.
  - A pin for each followed animal that cannot be seen, where it was last seen, with its tag
    and the time ("Bramble (hedgehog ANI-0020): last seen here Day 3 06:16"), and the status
    the journal already gives (why it cannot be seen).
  - In words from the street: "Ember (fox): 40 m north-east; out hunting at ...", or when it
    cannot be seen, its status and "(that is 130 m west from here)".
  - Notices: each journal note (births, deaths, leavings, hibernation, seen again) once, as
    "Wildlife journal: ...". The simulation keeps notes only when the player asked for them
    (Shift+F4), so nothing is forced.
- **`ec_game` `wildlife_view`** and the builder draw it:
  - Bodies are the placeholder boxes; from above each has a ring (white for journal animals,
    the species colour otherwise), at street level only the one being inspected. Markers are a
    post and two rings sized by the camera's distance. Pins are grey. Counts have a grey ring at
    the district's middle.
  - Tags, pins and counts are written beside their place (up to 40 at once, journal animals
    first): never for something off the screen, moved down a line when two would overlap,
    to the left when the right would be under a panel, and left out rather than written over
    a panel.
  - At street level (walking or riding) the clock box lists where the first three followed
    animals are, in words.
  - A click picks an animal within 4 m up close; from further up only a drawn marker can be
    clicked (on its ring or at the foot of its post), so an animal only counted cannot be.
  - **Larger text** (Ctrl+F4): normal, larger (1.3x), largest (1.6x). The clock, panels, help
    and tags all grow; the panels widen with it.
  - **Reduced motion** (Ctrl+Shift+F4): the camera following an animal (or a person or a
    handcart) holds still and recentres in one cut when what it follows gets more than 35% of
    the camera's distance from the middle, instead of gliding after it.
  - The journal itself is reached by keyboard as before (Section 56): F4 opens it,
    PageUp/PageDown choose, Enter goes to where the animal is or was last seen, F follows.
- **`ec_placeholder_view::t34g4`** (`ec_headless t34g4`): Section 47's hamlet with wildlife on.
  Six animals are named as each is first seen out on the first evening (two foxes, Ember and
  Rusty; two hedgehogs both called Bramble; a badger, Old Grey; a roe deer, Willow); three are
  followed and notes are asked for. The next night, 17:00 to 07:00, is watched every minute
  from four eyes (the street, and the aerial camera at 100 m, 400 m and 1.5 km) in the middle
  of the map, and Ember is renamed Cinders at 23:00. Every minute, from every eye: every animal
  out is drawn once (itself, a marker or in its district's count) where it is, and nothing is
  drawn where no animal is; drawn as the distance says; journal animals tagged, the same tag
  from every eye, no two alike; each followed animal out of sight pinned where last seen; each
  followed animal placed in words from the street. Every ten minutes the hash is compared;
  every hour a save is reopened and drawn the same. Then ten days with notes on, three off and
  three on again: each note is told once while asked for and never while not. The view costs
  about 13 to 18 µs (the limit is 2 ms).

## Do the checks catch faults?

Nine faults were put into `wildview` by hand, one at a time, and the report run each time:

- Caught by the report (six): journal animals only counted from far up; markers 1 m from the
  animal; no number on two journal animals with the same name; notes told from the start of
  the journal; pins for every journal animal, followed or not; hedgehogs left out of the
  counts.
- Could not make a difference in this village (two): the pin at the animal's current place
  rather than where it was last seen (an animal out of sight is at its home, which is where it
  was last seen here); foxes left out of the counts (no unfollowed fox was out while counted).
- Missed (one): a wrong compass (directions turned a point). The report checked that words
  were given, not which way. A unit test (`the_compass_points`) now checks all eight points.

## Fixed from looking at the pictures

Each fix has a test (`labels_close_together_are_written_one_under_another`):

1. A tag for something off the screen was written partly off its edge. Labels are now written
   only for places on the screen.
2. The two hedgehogs called Bramble had their tags on top of each other. The second is now
   moved down a line.
3. Tags were written over the panels' text at larger text sizes. Tags now go under the panels
   and are left out where they would be covered (after trying the left side).

The first counts picture was taken from a save the report wrote while a fault was put in by
hand (the hedgehogs were missing from it). The report was run again and the pictures retaken.

## Independent review

`/code-review medium 68` (Codex out of credit) found 5: one important, three nits and one older
problem. All are fixed; three were shown by a failing test first:

1. Important: from far up, a click picked any animal within up to 27 m, even one only counted
   in its district (not drawn on its own), and took clicks meant for junctions and buildings
   (failing test: a counted hedgehog picked by a click on it). Now from further up only a drawn
   marker can be clicked: on its ring (worked out where the ring, up its post, is seen on the
   ground from the camera) or at the foot of its post. Up close each animal is still picked
   within 4 m.
2. When the last note told had been trimmed from the journal (only the newest 200 are kept), a
   note made in the same minute was never told (failing test). Every note still kept is now new.
3. The street view listed the first three followed animals even if they had died or left,
   leaving out living ones (failing test). The living now come first.
4. Each frame worked out every journal animal's tag once per followed animal named in the clock
   box; the view now works the tags out once and passes them on (no behaviour change, no test).
5. Older than this section: "seen again" notes were added to the journal without the 200 limit
   the other notes keep. Both now go through one place that keeps the limit (a unit test; the
   path itself needs more than 200 animals seen again to show).

## Design calls

- The distances (150 m bodies, 700 m markers, 250 m districts) are design calls: at 150 m a
  placeholder hedgehog is a few pixels, at 700 m a marker is still easy to click, and 250 m
  districts are about a hamlet's street.
- Journal animals are never only counted: the point of naming one is being able to find it.
- Text size and reduced motion are view settings: not saved with the world, back to normal
  when the game restarts. They belong in the settings menu at G5 with the collision
  presentation.
- Notices follow the journal's own "notes" switch (Shift+F4, off unless asked for), so there is
  one switch for notes and notices.
- The street view names up to three followed animals so the clock box stays short.

## Limits

- Placeholder bodies and markers; no animal art, no animation of the animals (G4's art is
  still placeholders, G3 pack recommendation 2).
- Counts are by square district, not by named places (fields, woods).
- No screen-reader output, colour-blind palette or settings menu yet (G5); the markers do
  not rely on colour alone (journal animals have tags).
- The overhead was measured here (13 to 18 µs a view on the cloud machine); the reference Mac
  measurement waits for the end-of-G4 Mac performance pass (G3 pack recommendation 3).

## Try it

```
cargo run --release -p ec_headless -- t34g4
EC_LOAD=out/t34g4_street_named.ecsave EC_PAUSED=1 EC_CAM=-100,-40,250 cargo run --release -p ec_game -- --blank
EC_LOAD=out/t34g4_counts.ecsave EC_PAUSED=1 EC_CAM=35,-26,1500 cargo run --release -p ec_game -- --blank
EC_LOAD=out/t34g4_street_named.ecsave EC_PAUSED=1 EC_CAM=-76,-45,16 EC_YAW=0 EC_VIEW=street \
  cargo run --release -p ec_game -- --blank
```

`EC_TEXT=1` or `2` starts with larger text (as Ctrl+F4); `EC_NO_PANELS=1` hides the panels for
screenshots. The animals are out at night, so the pictures are dark.
