# Section 43: content packs and their checks (T-13; SYS-21, SYS-23)

Source: T-13 (G2): "G2 rejects invalid definitions, duplicate IDs, missing references and unsupported
versions without damaging the originating save." SYS-21 asks for a content pack schema with stable
namespaced definitions (examples: `base.building.georgian.terrace`, `custom.mypack.building.cottage01`),
each with a schema version, id, category, era tags, units, ranges, valid links and provenance; content
authors changing definitions without recompiling core; and refusal of "duplicate IDs, broken references,
negative stock, invalid geometry, unsupported source units, oversized definitions and unknown required
versions", with diagnostics that "point to record and field". SYS-23 asks for data-only mods with a
version, namespace and manifest, no executable code, and "missing mods should surface diagnostic and
protect saves". SYS-22 adds: "Explicit warning for unsupported saves/mod dependencies; safe read-only or
recovery path, not silent deletion."

Status: merged to main (PR #46, d3180ca) after one Codex finding was fixed (a tab after `pack` hid the id from the update check; the checker and the lookup now read lines the same way). Evidence: `evidence/t13_packs/packs_report.md` (9 of 9),
`evidence/t13_packs/pack_buildings.png`. Tests: `crates/sim/tests/packs.rs` (15); each rule was checked
to fail its test when broken. Run it: `cargo run --release -p ec_headless -- packs`. Check a pack:
`cargo run --release -p ec_headless -- checkpack packs/almshouses.ecpack`.

## Design

**A pack is a text file** (`.ecpack`) of building definitions, read by the game without recompiling
anything. Nothing in it runs. The example, `packs/almshouses.ecpack`, defines a row of four almshouses,
a stone cottage copied from the game's own cottage, and a bakery with a flat over it.

```
ecpack 1                                   the format (schema) version
pack custom.almshouses                     the pack's namespace: custom.<name>
version 1                                  the pack's own version
title Almshouses and a bakery
author English Countryside example         provenance: who made it
licence CC0, free to copy and change       and on what terms

building custom.almshouses.building.almshouse_row
name Almshouse row
width 24 m                                 lengths in m, cm or mm
depth 7 m
from 1600                                  the first year it can be built (eras)
era almshouses were endowed for the poor of a parish from the 1500s
style a row of almshouses under one long roof
materials limestone walls, stone slate roof
unit home floor=0 people=2 label="First almshouse"
door residential unit=1 x=-9m y=0m label="first door"
```

Units are homes, shops, workshops and pubs, numbered from 1 in the order listed; doors open a unit
(residential for homes, public or service for the rest); jobs say who works in a unit and when
(`job unit=1 title="Baker" from=05:00 to=13:00 days=mon-sat`). `like <id>` copies a building (the
game's, one above it in the pack, or one in a pack it `requires`) and changes what follows; a copy
that lists any unit, door or job lists them all. `requires <pack> <version>` names a pack it needs.

**The checks.** A pack is read whole and used whole or not at all. Every problem is listed with its
line, the record (the pack or the building id) and the field:

- **Unsupported versions**: a format newer than this build reads (`ecpack 2`), a pack required at a
  newer version than the world uses, or an older or equal version of a pack already in use.
- **Invalid definitions**: missing or unknown fields, values out of range (3 m to 60 m wide, 3 m to
  40 m deep, floors 0 to 5, homes for 1 to 8 people, years 1066 to 2026, times of day, working days),
  negative stock, units of measure the game does not take (feet), names over 80 characters, a unit
  with no door, a shop with no service door, a trade with nobody working in it, a home with a public
  door, a door off the building or inside it, a ground-floor door people use anywhere but the front,
  and unit kinds a pack cannot define yet (schools, surgeries, stations and the like need seats, staff
  and services a pack cannot describe).
- **Duplicate ids**: the same building twice in a pack, an id the game's catalogue or another pack
  has, an id outside the pack's own namespace, or a pack in the game's `ec` namespace.
- **Missing references**: a copy of a building that is not there, or one in a pack not required; a
  required pack the world does not use; a door or job for a unit that is not there; an upper door
  with no ground-floor door below it for its stair.
- **Oversized**: a pack over 64 KB, more than 64 buildings, or a building with more than 16 units,
  32 doors or 32 jobs.

`ec_headless checkpack FILE...` runs the same checks for authors, each pack against the ones before it.

**Using a pack** (`UsePack { text }`, journal tag `usepack`) adds its buildings to the world; the
building tool (B) then offers them after the game's own. The pack's whole text travels with the
command and is kept in the save (an optional `packs` chunk), so a save carries every definition its
buildings came from and replays the same on any machine. A world that never used a pack saves no
such chunk, so every older save is byte for byte as before.

**Newer versions.** `UsePack` with a higher version of a pack in use replaces it only if every
definition a standing building was built from is still there and unchanged (a changed building
needs a new id, leaving the old one as a tombstone in effect), and every pack used after it still
reads. **Dropping** (`DropPack { pack }`, `droppack`) is refused while a building stands from the
pack or another pack needs it.

**Saves are protected.** Loading re-reads every pack in the save. A save holding a pack this build
cannot read (made by a newer build), or with a building whose definition neither the game nor its
packs define, is refused with the reason, and the file is not touched: no backup or temporary file
is made, and in the game the village on screen stays as it was (F9 says "Load failed: ..."). A save
whose pack text was changed on disk fails its chunk check as any damaged save does.

**How pack buildings behave.** Exactly as the game's: their price or levy comes from their size and
use (works, Section 23), their homes count as detached, terraced or flats by how they stand (one home
on the ground, several side by side, any above the ground) for price and rent (Section 39), their
heritage record uses the pack's style and materials, and they keep to their era in historical games.

**In the game.** Shift+B uses every `.ecpack` in the `packs` folder (or the folder `EC_PACKS` names),
saying for each what it did or why it was refused; their buildings join the B list. The village panel
lists the packs in use and how many buildings stand from each, and a building's panel names the pack,
its version, author and licence.

## Results

From `evidence/t13_packs/packs_report.md`: a village of 40 homes with a shop, a pub and a carrier's
yard, laid out on a blank map, used the example pack and built its almshouse row, bakery and stone
cottage before newcomers came.

- After a week every pack home was lived in; the almshouses counted as terraced, the cottage as
  detached and the bakery's flat as a flat; the bakery had its baker, was restocked by the carrier
  and sold 177 crates.
- Version 2 added a forge, which was built.
- 22 bad packs were offered (every kind above, plus versions that widen or leave out the standing
  almshouse row): each was refused naming the line, record and field, and the world was the same
  after each. The next day at noon it was identical to a twin never offered them.
- Dropping the example pack was refused (4 buildings stand from it); a pack another needed could
  not be dropped until that one was.
- The save carried the packs, loaded to the same hash and ran on the same. Saves with a newer-format
  pack, an unknown definition, or changed pack text were refused and left byte for byte as they were.
- In a historical village a pack house dated after its start year was refused until its time.

## Design calls

- **The ids keep the game's `ec.` namespace** for its own catalogue rather than the PRD's `base.`
  example: saves since Section 1 hold `ec.` ids, and renaming them would need a migration for no gain.
  Packs must use `custom.<name>`.
- **Packs define homes, shops, workshops and pubs only**, for now.
- **The pack text lives in the save** rather than being looked up by name at load: a save then never
  depends on a file that may have changed or gone. The PRD's "missing mod" case becomes a save whose
  building has no definition anywhere, which is refused.
- **A pack sees the packs used before it**, so `requires` and `like` point backwards and a save
  re-reads its packs in order.

## Limits

- No packed mods with a manifest file, load order screen, conflicts view or uninstall (G7 packaged
  mods); no pack overrides of the game's own definitions.
- Pack buildings use the placeholder boxes like everything else until the art (G4).
- A newer version of a pack cannot require a pack first used after it.
- Strings from packs are kept for the life of the program (each distinct string once).
