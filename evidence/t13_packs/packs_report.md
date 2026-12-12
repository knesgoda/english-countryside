# Section 43: content packs and their checks

Build: ec_headless 0.1.0 (a91b8f0, release, linux x86_64). Wall time: 149.99ms. Final hash 84651e3593f7e1b3.

T-13 (G2): "rejects invalid definitions, duplicate IDs, missing references and unsupported versions without damaging the originating save." A village of 40 homes (with a shop, a pub and a carrier's yard) is laid out on a blank map; before newcomers arrive it uses the example pack (`packs/almshouses.ecpack`) and builds its almshouse row, bakery and stone cottage. After a week every kind of bad pack is offered to it. Run it: `cargo run --release -p ec_headless -- packs`. Check a pack: `cargo run --release -p ec_headless -- checkpack FILE.ecpack`.

## Checks: 9 of 9

- **PASS** The example pack is read and used: using custom.almshouses version 1 (Almshouses and a bakery): 3 buildings; the building tool now offers 18 buildings (15 the game's own)
- **PASS** The pack's buildings are built and lived in: all three built before newcomers came; after 7 days every pack home is lived in, the almshouses count as terraced, the cottage as detached and the bakery's flat as a flat (for price and rent), and the bakery has its baker (1 of 2 posts filled) and sold 177 crate(s)
- **PASS** Every bad pack is refused, naming the line, record and field, and nothing changes: 22 of 22 refused with the problem named where it is; the world was the same after each (all but the journal, which records the refusal)
- **PASS** A newer version is taken up; buildings keep the definitions they were built from: version 2 added the forge and it was built; versions that widen the standing almshouse row or leave it out were refused: "refused: 1 building stands from custom.almshouses.building.almshouse_row, which the new version changes: give the changed building a new id and keep the old one"
- **PASS** A pack goes only when nothing stands from it or needs it: refused: 4 buildings stand from custom.almshouses: it stays while they do; refused: custom.more needs custom.sheds: drop it first
- **PASS** After the refusals the world runs on as if they never happened: the next day at noon the world and a twin offered none of the bad packs are identical (all but the journal), Day 9 12:00:00
- **PASS** A save carries its packs and loads and runs on the same: the save holds a `packs` chunk with each pack's text; it loads to the same hash (84651e3593f7e1b3) and runs on half a day to the same hash as the world it came from; a world that never used a pack saves no such chunk
- **PASS** Saves a build cannot read are refused and left untouched: a save holding a pack in a newer format, one with a building whose definition nothing defines, and one whose pack text was changed on disk are each refused with the reason, and each file is byte for byte as it was, with no backup or temporary file made; the village's own save loads
- **PASS** A pack's buildings keep to their era: in a historical village begun in 2016 a pack house dated 2017 is refused until its time, and the almshouse row (from 1600) may be built

## The pack's buildings

- Almshouse row 1 (custom.almshouses.building.almshouse_row): 4 unit(s), 4 door(s); homes 4 of 4 lived in (Terraced, Terraced, Terraced, Terraced); levy £33048.96; looks like a row of almshouses under one long roof, limestone walls, stone slate roof
- Bakery 1 (custom.almshouses.building.bakery): 2 unit(s), 4 door(s); homes 1 of 1 lived in (Flat); levy £18934.30; looks like a bakery with a flat over, bow window to the street, brick walls, clay tile roof
- Stone cottage 1 (custom.almshouses.building.stone_cottage): 1 unit(s), 1 door(s); homes 1 of 1 lived in (Detached); levy £15049.08; looks like a two-up two-down stone cottage, limestone walls, stone slate roof
- Bakery 1: open 05:00 to 17:00, 1 of 2 posts filled, 48 crates on the shelves, 177 sold in the week

## Bad packs offered to the village

| Pack | Kind | Refused | Named where | World unchanged | What the refusal said |
|---|---|---|---|---|---|
| a pack in a newer format | unsupported version | yes | yes | yes | refused: the pack was not used (1 problem): line 1: pack: ecpack: format 2 is newer than this build reads (1): use a newer build of the game for this pack |
| a file that is not a pack | invalid definition | yes | yes | yes | refused: the pack was not used (1 problem): line 1: pack: ecpack: the first line must be `ecpack 1` |
| an unknown manifest field | invalid definition | yes | yes | yes | refused: the pack was not used (1 problem): line 7: pack: colour: unknown field (expected pack, version, title, author, licence, requires or building) |
| a width in feet | unsupported unit | yes | yes | yes | refused: the pack was not used (1 problem): line 10: custom.t.building.a: width: unsupported unit `ft`: use m, cm or mm |
| a shop opening with negative stock | invalid definition | yes | yes | yes | refused: the pack was not used (1 problem): line 15: custom.t.building.a: stock: negative stock: a shop opens with 0 or more crates |
| a home for nine | invalid definition | yes | yes | yes | refused: the pack was not used (1 problem): line 13: custom.t.building.a: unit people: 9 is out of range: a home is for 1 to 8 people |
| a pack over 64 KB | oversized | yes | yes | yes | refused: the pack was not used (1 problem): pack: size: 65778 bytes is too big: a pack holds at most 65536 |
| a pack of 65 buildings | oversized | yes | yes | yes | refused: the pack was not used (1 problem): line 520: custom.many: building: too many buildings: a pack holds at most 64 |
| the same id twice in one pack | duplicate id | yes | yes | yes | refused: the pack was not used (1 problem): line 16: custom.t.building.a: id: duplicate id: already defined on line 8 |
| the example pack again at the version in use | duplicate id | yes | yes | yes | refused: custom.almshouses version 2 is in use: only a newer version can replace it (this is version 2) |
| the example pack at an older version | unsupported version | yes | yes | yes | refused: custom.almshouses version 2 is in use: only a newer version can replace it (this is version 1) |
| a building outside its pack's namespace | invalid definition | yes | yes | yes | refused: the pack was not used (1 problem): line 8: custom.other.building.a: id: must be custom.t.building.<name> (lowercase letters, digits and _) |
| a pack in the game's own namespace | invalid definition | yes | yes | yes | refused: the pack was not used (1 problem): line 2: pack: pack: the ec namespace is the game's own: packs use custom.<name> |
| a copy of a building that does not exist | missing reference | yes | yes | yes | refused: the pack was not used (1 problem): line 9: custom.t.building.a: like: missing reference: no building `ec.manor_house` in the game or the packs this one requires |
| a copy of a pack building without requiring its pack | missing reference | yes | yes | yes | refused: the pack was not used (1 problem): line 9: custom.t.building.a: like: custom.almshouses.building.bakery is in pack custom.almshouses, which this pack does not require |
| a pack that requires one not in use | missing reference | yes | yes | yes | refused: the pack was not used (1 problem): line 7: custom.t: requires: needs custom.inns version 1 or later, which this world does not use (use it first) |
| a pack that requires a newer version than in use | unsupported version | yes | yes | yes | refused: the pack was not used (1 problem): line 7: custom.t: requires: needs custom.almshouses version 5 or later; this world uses version 2 |
| a door to a unit that is not there | missing reference | yes | yes | yes | refused: the pack was not used (2 problems): line 13: custom.t.building.a: unit: unit 1 has no door: give it one; line 14: custom.t.building.a: door unit: missing reference: unit 2, but the building has 1 unit(s), numbered from 1 |
| an upper door with no stair below it | missing reference | yes | yes | yes | refused: the pack was not used (1 problem): line 14: custom.t.building.flat: door floor: missing reference: an upper door needs a ground-floor door at the same x and y, listed before it, for its stair |
| a school, which packs cannot define | invalid definition | yes | yes | yes | refused: the pack was not used (1 problem): line 13: custom.t.building.a: unit: `school` is not a unit packs can define (home, shop, workshop or pub) |
| a newer version that widens the standing almshouse row | changes a standing building | yes | yes | yes | refused: 1 building stands from custom.almshouses.building.almshouse_row, which the new version changes: give the changed building a new id and keep the old one |
| a newer version without the standing almshouse row | drops a standing building | yes | yes | yes | refused: 1 building stands from custom.almshouses.building.almshouse_row, which the new version no longer defines: keep it in the pack |

## Versions, dropping and eras

- version 2 (adds a forge): now using custom.almshouses version 2 (was 1): 4 buildings
- build the forge: built Forge 1
- drop custom.almshouses: refused: 4 buildings stand from custom.almshouses: it stays while they do
- use custom.sheds: using custom.sheds version 1 (Test pack): 1 building
- use custom.more (requires custom.sheds, copies its shed): using custom.more version 1 (Test pack): 1 building
- drop custom.sheds: refused: custom.more needs custom.sheds: drop it first
- drop custom.more: stopped using custom.more version 1
- drop custom.sheds again: stopped using custom.sheds version 1
- In a historical village begun in 2016: a pack house from 2017: Hut eco_house: not until 2017 (from a content pack); it is 2016, contemporary era; the almshouse row (from 1600): may be built

## Saves

- future_pack.ecsave: refused (file untouched): decode error: this save uses content pack custom.almshouses version 2, which this build cannot read: line 4: pack: ecpack: format 2 is newer than this build reads (1): use a newer build of the game for this pack
- unknown_definition.ecsave: refused (file untouched): decode error: building 29 (Bakery 1) was built from `custom.bakeries.building.bakery`, which neither the game nor this save's content packs define
- damaged_pack.ecsave: refused (file untouched): decode error: chunk `packs` is damaged (hash mismatch)
- packs_village.ecsave (written after every refusal): loads to the same hash

## The village panel

    Content packs:
      custom.almshouses v2 (Almshouses and a bakery): 4 building types, 4 standing
