# Section 58: a keep built from pieces, and a ruined castle restored (G4, T-03)

Source: T-03 (SYS-04, SYS-14, G4): "Construct modular keep/monument, restore ruined castle,
preserve historic identity; invalid components explain rejection." The PRD's preservation note:
retain old fabric and make additions and repairs readable through their materials and junctions;
at G4 compare the ruin with its restored state at street and aerial scales (with T-10, which is
the next section).

Before this section the map had no castles, and no building could be made of parts.

Status: merged (PR #62, 70af0e2). Evidence: `evidence/t03_castle/castle_report.md` (13 of 13), `ruin_plan.png`
(the ruin with a plan's preview on its panel) and `restored.png` (after that plan, in Creative).
Tests: `crates/sim/tests/castle.rs` (14), the game's `castle_view` (2) and `castle_tests` (3). Run it:
`cargo run --release -p ec_headless -- castles`.

## Design

### Pieces

A castle is a list of pieces, each an exact shape on the ground (`Spec`: kind, name, two points,
width, height, and for battlements the piece they sit on):

| Kind | Length | Width (or across) | Height | Rule |
|---|---|---|---|---|
| Keep | 10 to 46 m | 10 to 34 m | 8 to 40 m | at most twice its shorter side high |
| Tower (round) | | 5 to 16 m across | 6 to 30 m | at most three times its width high |
| Curtain wall | 3 to 80 m | 1.5 to 4 m thick | 3 to 14 m | at most six times its thickness high; each end in a tower, the keep, a gatehouse or another wall's end |
| Gatehouse | 8 to 20 m | 8 to 25 m | 6 to 20 m | stands in a curtain wall, facing out |
| Hall | 10 to 40 m | 6 to 15 m | 5 to 15 m | pitched roof, so no battlements |
| Battlements | (their piece) | (their piece) | 1.2 to 2.4 m | one set on a wall, tower, keep or gatehouse |

Sizes come from real keeps: Colchester (the largest, about 46 by 33.5 m), Middleham (about 32 by
24 m, 15 m high), Rochester (38 m high) and Dover (25.3 m high, walls to 6.4 m thick). The
height-to-thickness rules for walls and the tower rule are design calls: no source with figures
was found.

Each refusal names the piece and the rule, and nothing changes: battlements on a hall, a wall end
standing free, a wall or keep too tall, a gatehouse in no wall, walls with no gatehouse, two
pieces running into each other (a wall may end inside a tower, the keep or a gatehouse), a piece
out of size, battlements with nothing under them, a castle nobody could reach (the entrance needs
a street or footpath within 25 m, like a front door), and anything on a house, road, brook,
field, flood wall, rail line or plot.

`BuildCastle { design }` (journal tag `castle`) builds a whole new castle at once, paid as public
works. `AddCastlePiece { castle, piece }` (`castlepiece`) adds one piece to a castle, checked
against all the others; battlements need their piece standing at full height. A new castle's
record says it was built new "in a medieval style (the style is a look, not a claim to age)".

### The ruin

`FoundRuin { at }` (`ruin`) puts the map's one ruined castle down: Ashendell Castle (a fictional
name; no real castle by that name was found), fourteen pieces round a courtyard: a keep, four
towers, four curtain walls, a gatehouse, a hall and three sets of battlements. Its record starts
"about 1280: built of local stone" and "1646: slighted after a siege", then the day the records
began. What stands: the keep 15.4 of 20 m (roofless), the south-east tower to its footings, the
north-east tower, east wall and gatehouse unsafe, the hall to 0.9 m, two of the three sets of
battlements gone. 65% of the design stands, all of it original.

Roads, rail, buildings, fields and plots treat each piece as an obstacle ("would run through the
west curtain wall of Ashendell Castle"); a footpath may pass through the gatehouse. Invariants
check every piece (standing never above its height, new never above standing, works phase in
range).

### The survey and the plan

Clicking a piece opens the castle's survey: each piece's state (whole, roofless, ruined, footings,
lost), how much stands and how much of that is new, whether it is unsafe, and what each kind of
work would cost and take; the way in; the uses it could take (an open ruin to walk round once
made safe; a museum, heritage attraction or venue needs a roofed piece); the works under way.

A plan gives each piece one kind of work, and each kind includes the ones before it:

1. **Make safe** (consolidate): cap the wall tops and secure loose stone (£450/m² of top), and
   repoint the standing face (£60/m²);
2. **Repair**: repair the standing face (£250/m²) and renew 5% of it;
3. **Restore**: rebuild what is missing in new stone (£450/m²), put the roof back on a keep,
   gatehouse or hall (£350/m²) and its floors (£400/m²).

The prices are from 2026 UK stonemason and roofing guides (day rates £250 to £350; repointing
£40 to £80/m²; repairs £150 to £350/m²; heritage restoration £300 to £600/m²; slate roofs £80 to
£130/m² before heritage work); the roof and floor rates for a castle are design calls. A crew is
eight masons at £300 a day; the days come from that. Restoring the whole ruin comes to about
£5.7 million, near Pontefract's £5 million; one reroofed keep near Colchester's £1.3 million.

`RestoreCastle { plan }` (`restore`) shows a preview first (the game draws it on the panel; the
API is `World::restoration_preview`): the cost and days of each phase, the stone, lime and masons'
days, who pays, how much of the design will stand and how much will be original, which pieces get
roofs, the upkeep once it reopens, and notes: battlements that are mostly new work, unsafe pieces
left unsafe, an only way in left unsafe. Refused, with the reason: work a piece cannot take
(nothing to make safe on a lost piece; already repaired), a piece twice, battlements restored on a
piece that will not stand at full height, a plan that does nothing, works already under way, at
once outside Creative, or (in Management) a payer that cannot afford the whole plan.

The works go in three phases (making safe, repairs, restoring), each paid when it begins, by the
parish in Management or the subsidy in Creative. A phase the payer cannot meet waits and says why
once; it goes on when it can be paid. Each phase ends at 16:00 on its last day and adds a dated
line to the record naming the pieces it touched. New stone stands on old: a restored keep keeps
its 15.4 m of old stone under 4.6 m of new, and the survey shows both. In Creative a plan may be
done at once.

### Saving, undo and determinism

The castles are saved in a new `castles` part, written only once a castle exists, so every save
without a castle is byte for byte as before (the regression run confirms it). A damaged works
phase is refused on load. The four commands are undoable through the edit history. Two runs give
the same castle hash.

### The game

`5` picks the castle tool; again cycles keep, tower, wall, gatehouse, hall, battlements. `[` `]`
change the height and `Shift+[` `Shift+]` the width; click two points for a piece (a tower needs
one; battlements, a click on their piece), and the draft is drawn in yellow. `Enter` builds the draft as a new castle, or, if one of its
pieces ends in a castle's piece (a wall from an old tower to a new one), adds it to that castle,
all of it or none. On a castle's panel, `5` drafts a plan (make it safe; make it safe and
restore the keep and gatehouse with their battlements; restore it whole), `Shift+5` begins it,
`Ctrl+Shift+5` does it at once in Creative; `Esc` puts it away. Old stone is drawn grey, new stone
pale, roofs dark slate, unsafe pieces outlined in orange. `--castle` (or `EC_CASTLE=ruin|plan|restored`
for screenshots) puts the ruin on the map.

## Sources

- World History Encyclopedia, "Castle Keep" (worldhistory.org): Colchester 46 by 33.5 m, Dover
  25.3 m high with walls to 6.4 m.
- English Heritage, Middleham Castle and Rochester Castle history pages
  (english-heritage.org.uk): Middleham about 32 by 24 m and 15 m high; Rochester 38 m.
- MyBuilder stonemason cost guide, 2026 (mybuilder.com): day rates, repointing, repair and heritage
  restoration per m².
- trade2base roofing cost guide (trade2base.co.uk): slate per m².
- Country Life (countrylife.co.uk): Pontefract Castle's £5 million restoration; other published
  figures: Tamworth about £1.9 million, Colchester's roof about £1.3 million, Newark's gatehouse a
  £1.4 million grant.

## Limits

- No moats, earthworks, ditches or bridges into a castle; no pieces taken away again.
- Nobody visits, works at or reopens a castle yet; the uses are listed but not opened. That is
  Section 59 (T-10, landmark visitors), which will also bill the upkeep.
- The masons are contractors, not villagers; stone and lime are counted but not carried.
- No heritage grants or listed-building consent.
- One ruin a map; a new castle's name is "New Castle N" in the game (scripts can name it).
- Works cannot be paused or cancelled once begun.
- Pieces are boxes and cylinders in the placeholder view; the art is G4's visual review.

## Independent review

`/code-review medium 62` (standing in for Codex) gave seven findings. Each was reproduced by a
failing test, then fixed:

1. A castle panel left open when its castle was undone or a world without it was loaded made `5`
   fail. The panel now closes and the plan is dropped (`castle_tests` in the game).
2. Pieces laid out against a castle could not be added to it: Enter always built a new castle. A
   draft whose piece ends in a castle's piece (or a castle's piece ends in it) is now added to
   that castle.
3. If one piece of such a draft was refused, the pieces before it were already added. The draft is
   now tried whole on a copy first: added whole or not at all.
4. Fields and flood walls could be laid over a castle. Both are now refused ("it covers the tower
   of Mote Tower", "would run through the tower of Mote Tower").
5. A save with battlements on a piece the castle has not (or on other battlements) loaded, then
   failed later. It is now refused on load.
6. Battlements on battlements were refused as if those had a pitched roof; the reason now says
   what it is.
7. The stone counted for battlements was half what they need (the gaps were allowed for twice).
   The preview's tonnes for the report's plan went from 2,686 t to 2,753 t; costs are unchanged.

Tests after the fixes: `crates/sim/tests/castle.rs` 14, the game's `castle_tests` 3 and
`castle_view` tests 2; the full sim suite 742 passed, 0 failed; game 75 passed.
