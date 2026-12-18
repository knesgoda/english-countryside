# Section 74: each building its own (register L1: colours, mirroring, protection)

Source: PRD v0.18 SYS-28 launch register, workstream L1 (building and design tools):

- GP-005 Custom building colors: "Change supported door, window, roof, brick and facade palettes per
  instance without changing building identity."
- GP-006 Building mirroring: "Mirror supported asymmetrical assets, including connectors, collisions
  and entrances; validate handed components."
- GP-007 Building protection: "Lock chosen buildings against automated demolition, upgrades or
  visual changes; explicit owner override."

Systems: SYS-03 (placement), SYS-04 (buildings), SYS-09 (economy), SYS-14 (heritage records),
SYS-16 (who pays for works), SYS-20 (UI).

Status: merged (PR #82, 3bd1f7d). Checks: `ec_headless looks` (10). Evidence: `evidence/s74_looks/`
(`report.md`, six pictures from the real game, `shots.sh` that took them). Tests:
`crates/sim/src/looks_tests.rs` (11), `crates/game/src/looks_view.rs` (7) and the game's
`looks_tests` (5).

## What a player can do

On any building's panel:

- **Insert** picks the part: front door, window frames, walls, roof.
- **Home** (Shift+Home: back) goes round the colours that part could be. The panel shows the colour
  chosen, what painting it costs, and who pays.
- **End** paints it. **Ctrl+End** paints over the building's protection.
- **Shift+End** protects the building, or lifts the protection.

With the building tool out, **Shift+Insert** builds the next buildings mirrored (again: as drawn). A
building that is the same both ways round is built as drawn, and the tool line says so.

Painting and protecting are builds like any other: while paused, Ctrl+Z takes them back.

The panel shows the look ("Look: front door Oxford blue; window frames white; walls red brick; roof
blue-grey slate"), "Protected: kept as it is, changed only by you", "Built mirrored", and the last
change with its date and price. The building's record gets one line for every change.

## Colours

Every building has four parts, each in a colour from a palette that suits what it is made of. The
materials come from the building's style (the same ones its record names): brick, render, stone or
timber walls; slate, stone slate, clay tile, concrete tile or thatch roofs.

- **As built**, nobody has chosen: the walls and roof show their material's usual shade (red,
  orange-red or brown brick; white or cream render; Bath stone, Cotswold limestone or grey stone;
  blue-grey slate, buff stone slate, red clay tile, grey concrete tile, golden thatch). The front
  door is one of six usual colours (black, white, Oxford blue, deep green, pillar-box red, natural
  oak), with white window frames. The pick comes from the world's seed, so a street is not all one
  colour and the same seed paints the same street. Over seed 52's 316 buildings, 307 homes' doors
  are in 6 colours, the most common on 19%.
- **31 colours** in all (`COLOURS`, which only grows, so a save or a journal always means the same
  colour): 13 heritage paint colours for doors and frames, 6 render shades (4 of them shared with
  the doors), 5 brick tints, 3 shades of slate, 2 of stone slate, 3 of clay tile and 3 of concrete
  tile.
- **Refused with the reason:** a colour that does not suit ("cream is not a colour for 2 Market
  Street's walls: it can be red brick, ..."), stone and timber walls ("stone keeps its own
  colour"), thatch ("thatch has no shades to choose"), a building with no front door, and painting
  while works are under way.

The building keeps its id, name, people and history. Only its look changes.

## Prices (2026)

| Job | Price | Source |
|---|---|---|
| A front door painted | £225 a door | Checkatrade, cost of painting a door, November 2026 |
| Window frames painted | £150 a window; 9 windows to a 93 m² house, in proportion to the floor, at least 2 | Checkatrade, uPVC window spraying, July 2026; national space standard 93 m² |
| Rendered walls repainted | £30 a m² of wall (£20 to £40) | Checkatrade, exterior painting, November 2026 |
| Brick tinted (brick is not painted) | £16 a m² (£13.50 to £18.50) | Checkatrade, brick tinting (page last revised 2022) |
| A roof in another shade | the price the building's record uses for a new roof; with records on, the roof is renewed | Section 37 |

Wall area is the way round the building, every storey (3 m), less a fifth for doors and windows.

## Who may paint

The works rules (Section 57) decide:

- **Management:** a council paints only the buildings it keeps (the parish's own: council homes,
  public buildings), paid from its account. A home someone owns, a business's premises or the
  church are refused with the reason ("the owners of its homes keep 26 Market Street: in
  Management only they could repaint it").
- **Creative:** paints anything, under the Creative subsidy.

## Protection

`ProtectBuilding` locks a building against anything done to it without the player:

- **Upkeep** (Section 37) still keeps it standing. When the windows and doors or the roof of an
  unprotected building wear out, it gets new ones in the usual colours (white frames, the door it
  was built with, the roof's own shade). A protected one gets them like for like, in its own.
- **Works:** a delegate cannot start works on it ("only you can change it, not a delegate"). Nor can
  the player while it is protected ("lift its protection to start works there").
- **Painting** is refused unless the player overrides the protection (Ctrl+End). The override is
  written into its history.
- **Demolition:** nothing in the simulation demolishes or upgrades a building on its own. Anything
  that ever does must ask `World::automation_may_change` first.

64 protected buildings on seed 52, against a twin with none, lived in for two days: every part of the
world but the looks, the journal and the records is the same.

## Mirroring

A building whose doors are not the same on both sides (the shop with a flat over, the pub, the shop
with flats) can be built mirrored. Its definition is placed with `~mirrored` after its id. Every
door, stair and yard goes on the other side, and "left" and "right" in their names are swapped. The
footprint is the same, so its collisions are the same. Its doors are checked to reach a street, and
its yard a cart way, like any building's. 18 catalogue buildings are the same both ways round. Each
is refused with "nothing to mirror", in the preview as well as when built.

Mirroring is chosen when building. A building standing with people inside and paths to its doors
is not turned round (they would jump to the new doors).

## In the game

- **Walls** are drawn in the look's colour, a shade off for houses in a row on their plots so the
  party walls show. Flooded buildings are tinted as before.
- **A pitched roof** (about 35 degrees, at most 4.5 m high) sits on every building with a roof on
  record, in the roof's colour, its gable ends in the walls'.
- **Doors** are drawn where the building's doors are, so a mirrored building shows them on the
  other side.
- **Window frames and glass** go on the front and back of every storey, about every 3 m, none
  beside a door downstairs.

Everything but the walls is merged into one mesh per colour, and drawn again when a look, a
building or the world changes. The access markers are now low discs on the step (they were 2 m
posts standing in front of the doors).

## Saved small

Only buildings someone has painted, protected or built mirrored are in the `looks` part of a save.
A world without any has no `looks` part, so every earlier save and fixture is unchanged. Seed 52
with 100 doors painted: 11.7 KB. A damaged part (an unknown colour, buildings out of order) is
refused when opening.

## Checks (`ec_headless looks`, 10/10)

1. Every building's colours as built come from its own part's palette, from the seed.
2. Painting a council home in Management: priced, paid by the council, written into its record.
3. Colours that do not suit, and buildings the council does not keep, are refused.
4. A protected building keeps its look through upkeep, delegates and works, and is changed only by
   the player.
5. Asymmetrical buildings are built mirrored and lived in for two days; symmetrical ones are refused.
6. Saves: small, the same when opened, a damaged one refused.
7. The journal paints, protects and mirrors the same again on a blank map.
8. Protection changes nothing else (twin run).
9. The panels.
10. Speed: reading one building's look takes well under a microsecond.

## Review

`/code-review medium` found 2 important issues. Each got a failing test first, then the fix:

1. After a nudge or turn of a building just placed, its roof, doors and windows stayed where it
   had stood: the drawing was redone only when a count or a look changed. Where each building
   stands (its footprint) and its storeys are now in what decides a redraw, and any change of
   world (undo, a nudge, opening a save) redraws.
2. With a historical calendar, the preview of a mirrored building was refused ("has no era
   metadata") while building it worked: the era check was asked about the id with `~mirrored` on
   it. The era check now asks about the building itself.

## Limits

- Buildings already standing cannot be mirrored (see above).
- Stone, timber and thatch keep their own colour. No limewash over stone, no painted timber.
- No conservation-area or Article 4 rules on paint colours yet. Heritage protection in law is not
  modelled. Protection here is the player's own lock.
- In Management a council paints only buildings it keeps. Owners never repaint their own homes.
- Upkeep resets colours only for windows and doors, and for the roof. Walls keep their paint.
- Windows are priced in proportion to the floor, so a large shop with a flat is priced for 28
  windows. The view draws fewer.
- The view's pieces are placeholders (flat panels, one roof shape). Production art comes with T-12.
- The whole looks mesh is rebuilt when anything changes, and every footprint is read each frame
  to know when: fine for a village, to be split into pieces for a city.
