# Section 56: streets inspected, the wildlife journal at G3, the launch register (T-34, T-33)

Sources:

- G3 gate: "Integrated construction and inspection, zoning, placement, nudge, curved
  street/terrace, road/rail building, junction control editing and occupied redevelopment."
- T-34 (G2 to G6): "In a seeded village name two foxes, a hedgehog and a badger; give two animals
  the same display name, then rename one without changing its ID. Track them ... Save while an
  animal is offscreen; reload, advance time and locate the same living individual (or truthful
  last-known status), with no duplication or unexplained name transfer. ... test journal
  accessibility, optional notifications ... G2 schema/identity fixtures, G3–G6 integrated UI and
  acceptance."
- T-33 (G3 to G6): "Track each of the 75 launch GP IDs with owner, design, implementation, minimum
  acceptance, evidence, performance, save/reload and status. ... All 75 pass before G6; no silent
  deferrals."

Before this section a street could be built, named, zoned, closed for works and flooded, but not
clicked on. The wildlife journal (Section 47) was a list to read: an animal could only be opened by
clicking it while it was out, so a named animal asleep in its earth could not be reached to rename
or follow. No register tracked the 75 launch items.

Status: in review. Evidence: `evidence/sec56_inspection/inspection_report.md` (6 of 6),
`register_report.md` and `street_panel.png`. Tests: the register checker's 7 unit tests
(`crates/headless/src/register.rs`) and the game's `journal_ui_tests`. Run it:
`cargo run --release -p ec_headless -- inspection` and `-- register` (from the repository's top
folder).

## Design

### The street panel

With no tool, a click within 4 m of a street, footpath or lane (and not on a person, animal,
junction, building, field or plot) opens its panel. The cause comes first: a way closed for works
says so and until when, and a way under water or snow says which users it is closed to and why.
Then:

- its name (the road's name, or its label) and kind;
- its road and piece ("ROAD-0000, piece E-0002 of 23: 33 m long");
- what is at each end: a junction, a dead end, another piece, or the road to the region;
- who may use it now (on foot, handcarts, cars and vans), or "nobody now";
- the speed limit on a street (30 mph, the village limit);
- the addresses on a zoned street, as the plots number them ("1 to 36 Market Street (22 plots,
  19 built)").
- its surface when it is not dry (wet, icy, slush, snow, deep snow; salted or not).

The panel is built in the simulation (`World::way_lines`), so the report checks the same words the
player reads. `EC_INSPECT_WAY=n` opens it for a screenshot.

### The wildlife journal by keyboard

F4 opens the journal as before. Now `PageUp` and `PageDown` choose an animal (the chosen line is
marked `>`, in words, not colour; the arrows already move the camera) and `Enter` opens its panel,
the camera going to where it was last seen. From its panel, whether it is out or not, `Enter`
renames it, `T` stops or starts following it and `Shift+T` forgets it. Opening an animal from the
journal does not also open the name box. Notes stay optional (`Shift+F4`).

### The launch register

`docs/register/launch_register.tsv`: one row per launch item (GP-001 to GP-063, GP-010A, GP-086 to
GP-096), with the feature, related systems and minimum acceptance copied from PRD v0.18, then the
owner, design, implementation, evidence, performance, save and reload, status and next step.
Statuses are `not started`, `partial`, `built` and `passing`; there is no `deferred`.

`ec_headless register` checks it and writes `register_report.md`:

- every launch item there exactly once, and nothing post-launch (GP-064 to GP-085);
- no empty field and no deferral;
- an item past "not started" names a design, an implementation and evidence, and every file it
  names exists;
- an item marked passing has its performance measured and its save and reload tested.

A test runs the checker on the real register, so the suite fails if an evidence file goes missing.

## Results

`ec_headless inspection`: 6 of 6 in about a fifth of a second.

- All 667 ways in the seed-52 region (346 on named roads) have a whole panel.
- Market Street's panel lists "Addresses: 1 to 36 Market Street (22 plots, 19 built)".
- Closed for resurfacing, its first line is "Closed for works: Resurfacing, until Day 1 16:00" and
  it is open to nobody; after the works it says nothing of a closure.
- A click 3 m beside the street picks it; 30 m off picks nothing.
- T-34: two foxes (both named Rusty, then one renamed "Rusty the younger" keeping its id), a
  hedgehog and a badger; after a save, a reload and a day on, the journal holds the same four
  under the same names.

The game test does the same through the keys: the second Rusty chosen with `PageDown` and opened
with `Enter`, renamed from its panel, the hedgehog unfollowed and followed again, the game saved
while the hedgehog is out of sight and opened in another game, and each of the four opened from the
journal and found under its name.

The register: 75 items; 2 built (GP-040 grants, GP-044 housing policies), 12 partial, 61 not
started, none passing; no problems.

## Findings

1. **Most launch items are not started.** 61 of 75. The G2 and G3 work built the Core systems the
   launch items stand on; the register now shows what remains before G6.
2. **A named animal out of sight could not be reached.** The journal now opens any entry.
3. **Streets had no panel at all,** although they carry most of what goes wrong (works, floods,
   snow).

## Limits

- The street panel does not highlight the chosen street in the view yet.
- It does not yet show traffic counts, bus or tram lines, or the mains under the street.
- Railway track and stairs cannot be clicked; railway inspection is for a later section.
- The register's statuses are my reading of what is built, checked only for the files they name;
  "passing" needs the integrated launch tests (T-33) that come at G6.
- The journal cannot be searched by typing yet (the simulation's `journal_find` is there).
