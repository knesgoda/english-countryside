# Section 58: a keep built from pieces, and a ruined castle restored (T-03)

Build ec_headless 0.1.0 (5d5bb29, release, linux x86_64), 33.31ms. 13/13 checks pass.

- [x] A keep is built from pieces, and a tower and its battlements added to it, each paid as public works: Ok("built Mill Hill Keep: 2 pieces; public works £1,147,920 (Creative: paid by the subsidy)"); Ok("added the tower to Mill Hill Keep; public works £301,113.39 (Creative: paid by the subsidy)"); Ok("added battlements on the tower to Mill Hill Keep; public works £15,267.69 (Creative: paid by the subsidy)"); pieces ["the keep", "battlements on the keep", "the tower", "battlements on the tower"]
- [x] A new keep's record says when it was really built: the style is a look, not a claim to age: Spring, year 1: built new, in a medieval style (the style is a look, not a claim to age) | Spring, year 1: the tower added (new work) | Spring, year 1: battlements on the tower added (new work)
- [x] Invalid pieces are refused with the rule they break, and nothing changes: 11 refusals, each naming the piece and its rule
- [x] The ruin's survey gives each piece's condition, what survives, the way in, the uses it could take and what each kind of work would cost and take: 65% of the design stands, all original; 3 pieces unsafe
- [x] A street through the castle is refused; a footpath may enter by the gatehouse: street: Err("would run through the west curtain wall of Ashendell Castle"); footpath: Ok("built Footpath 1: 40 m; public works £4,973.88 from the parish (parish now £2,995,026.12)")
- [x] A preview changes nothing; restoring it all is refused in Management because the parish cannot pay, and says so with the figures: Some("the parish cannot afford it: the plan costs £5,695,534.46 and the parish has £2,995,026.12"); chosen plan £2,937,512.30
- [x] The works run phase by phase (making safe, repairs, restoring), each paid from the parish as it begins, exactly as the preview said: Ok("began works on Ashendell Castle: making safe (20 days), repairs (18 days), restoring (20 days); £2,937,512.30 in all; public works £988,232.30 from the parish (parish now £2,006,793.82)"); phases [0, 1, 2]; paid public works: Ashendell Castle: making safe £988,232.30, public works: Ashendell Castle: repairs £926,000, public works: Ashendell Castle: restoring £1,023,280
- [x] Restoration keeps the castle's history and original fabric: built about 1280, slighted 1646, each phase dated; the keep keeps its 15.4 m of old stone under 4.6 m of new: 86% of what stands is original (preview said 86%)
- [x] Saved during the repairs and reopened, the works go on exactly as they would have: final hash 507e955aa6d804b3
- [x] A phase the parish can no longer pay for waits and says why; once it can be paid, the works go on: Ok("built Second Keep: 1 piece; public works £1,508,200 from the parish (parish now £503,567.70)"); parish £2,011,767.70 after the first phase, £503,567.70 after the new keep; repairs need £926,000; waited: true; then finished: true
- [x] In Creative the works may be done at once, paid by the subsidy; in Management they may not: Ok("Ashendell Castle: the works are done at once, £2,937,512.30"); Management: only in Creative can the works be done at once
- [x] Determinism and invariants: two runs give the same castle; every invariant holds: 3eada88948dfc1ec / 3eada88948dfc1ec; 0 violations
- [x] Undo takes a castle back exactly, and a world with no castle saves as it did before: Ok("built Mill Hill Keep: 2 pieces; public works £1,147,920 (Creative: paid by the subsidy)"); Ok("Undone: built Mill Hill Keep: 2 pieces"); no castle part in other saves: true

## Mill Hill Keep (built new)

```
Mill Hill Keep: built year 1; 100% of the design stands; 0% of what stands is original fabric
Each piece, and what it would take (each figure includes the work before it):
The keep: whole, 18 m of 18 m standing (18 m new); made safe
Battlements on the keep: whole, 1.8 m of 1.8 m standing (1.8 m new); made safe
The tower: whole, 15 m of 15 m standing (15 m new); made safe
Battlements on the tower: whole, 1.8 m of 1.8 m standing (1.8 m new); made safe
Way in: the keep, reached from Regional road
Uses: a museum, a heritage attraction or a community venue in the keep, the tower
```

## Refusals

```
battlements on a hall: battlements on the hall: battlements need a wall, tower, keep or gatehouse under them; the hall has a pitched roof
a curtain wall with a free end: The curtain wall's east end stands free: a curtain wall ends at a tower, the keep, a gatehouse or another wall
a curtain wall too tall for its thickness: the curtain wall: a curtain wall 1.5 m thick stands at most 9 m high; this one is 12 m
a keep taller than twice its width: the keep: a keep 12 m across stands at most 24 m high; this one is 30 m
a gatehouse in no wall: The gatehouse stands in no curtain wall: a gatehouse is the way through a wall
walls with no gatehouse: the walls have no way in: add a gatehouse
a hall that runs into the keep: The keep runs into the hall
a tower too wide: the tower: a tower is 5 m to 16 m across; this one is 20 m
a keep nobody could get into: nobody could get in: the keep needs a street or footpath within 25 m
battlements on a tower that is not there: battlements on nothing: battlements need a piece under them
a keep on a house: The keep would stand on Joiner's workshop 1
```

## Ashendell Castle: the survey

```
Ashendell Castle: built about 1280; 65% of the design stands; 100% of what stands is original fabric
Each piece, and what it would take (each figure includes the work before it):
The keep: ruined, 15.4 m of 20 m standing: make safe £191,880 (4 days), repair £653,880 (13 days), restore £1,330,480 (27 days)
The south-west tower: roofless, 14 m of 14 m standing: make safe £76,149.96 (2 days), repair £252,073.96 (6 days), restore £289,773.07 (7 days)
The south-east tower: footings only, 1.6 m of 14 m standing: make safe £38,753.54 (1 day), repair £58,859.14 (2 days), restore £410,959.57 (9 days)
The north-east tower: ruined, 10.5 m of 14 m standing; unsafe: loose masonry, fenced off: make safe £65,594.52 (2 days), repair £197,537.52 (5 days), restore £348,330.63 (8 days)
The north-west tower: ruined, 12 m of 14 m standing: make safe £70,118.28 (2 days), repair £220,910.28 (5 days), restore £337,775.19 (8 days)
The south curtain wall: ruined, 6.5 m of 9 m standing: make safe £95,250 (2 days), repair £257,750 (6 days), restore £426,500 (10 days)
The east curtain wall: ruined, 3.2 m of 9 m standing; unsafe: loose masonry, fenced off: make safe £60,360 (2 days), repair £124,360 (4 days), restore £378,160 (9 days)
The north curtain wall: ruined, 8 m of 9 m standing: make safe £104,250 (3 days), repair £304,250 (7 days), restore £405,500 (9 days)
The west curtain wall: ruined, 7 m of 9 m standing: make safe £78,600 (2 days), repair £218,600 (5 days), restore £335,600 (8 days)
The gatehouse: ruined, 11 m of 13 m standing; unsafe: loose masonry, fenced off: make safe £128,160 (3 days), repair £392,160 (9 days), restore £651,360 (14 days)
The hall: footings only, 0.9 m of 10 m standing: make safe £75,816 (2 days), repair £99,216 (3 days), restore £660,816 (14 days)
Battlements on the keep: lost, 0 m of 1.8 m standing: restore £48,600 (1 day)
Battlements on the gatehouse: lost, 0 m of 1.8 m standing: restore £38,880 (1 day)
Battlements on the south curtain wall: ruined, 1.1 m of 1.8 m standing: make safe £3,300 (1 day), repair £17,050 (2 days), restore £32,800 (3 days)
Way in: the gatehouse, reached from Joiner's workshop path (but unsafe: nobody can be let in until it is made safe)
Uses: an open ruin to walk round once made safe; a museum or a venue needs a roofed piece (the keep, the gatehouse or the hall restored)
```

## The plan's preview

```
Restoring Ashendell Castle (built about 1280): £2,937,512.30 in all, 58 days
Making safe: £988,232.30, 20 days: the keep, the south-west tower, the south-east tower, the north-east tower, the north-west tower, the south curtain wall, the east curtain wall, the north curtain wall, the west curtain wall, the gatehouse, the hall, battlements on the south curtain wall
Repairs: £926,000, 18 days: the keep, the north curtain wall, the gatehouse
Restoring: £1,023,280, 20 days: the keep, the gatehouse, battlements on the keep, battlements on the gatehouse
Needs about 2753 t of stone, 537 t of lime mortar and 5876 masons' days (a crew of 8)
Paid by the parish, each phase as it begins
Afterwards 74% of the design stands (now 65%), and 86% of what stands is original fabric (now 100%); new work is in new stone and is shown as new
Roofed again: the keep, the gatehouse
Its record keeps: built about 1280; the works and their dates are added
Upkeep once it reopens: about £1,571.54 a villager year
Note: Battlements on the keep are mostly new work: 100% of their height will be new stone, and the record will say so
Note: Battlements on the gatehouse are mostly new work: 100% of their height will be new stone, and the record will say so
```

## Ashendell Castle: its record

```
about 1280: built of local stone: a keep, four towers, curtain walls, a gatehouse and a hall
1646: slighted after a siege: walls pulled down, the roofs stripped and the floors taken out
Spring, year 1: surveyed when the records began: a ruin, 65% of it still standing, all of it original fabric
Spring, year 1: works began: £2,937,512.30 in all, 58 days
Autumn, year 1: made safe: the keep, the south-west tower, the south-east tower, the north-east tower, the north-west tower, the south curtain wall, the east curtain wall, the north curtain wall, the west curtain wall, the gatehouse, the hall, battlements on the south curtain wall
Summer, year 2: repaired: the keep, the north curtain wall, the gatehouse
Spring, year 3: restored: the keep, the gatehouse, battlements on the keep, battlements on the gatehouse
Spring, year 3: works finished: restored; 86% of what stands is original fabric
```

## Ashendell Castle: restored

```
Ashendell Castle: built about 1280; 74% of the design stands; 86% of what stands is original fabric
Each piece, and what it would take (each figure includes the work before it):
The keep: whole, 20 m of 20 m standing (4.6 m new)
The south-west tower: roofless, 14 m of 14 m standing; made safe: repair £175,924 (4 days), restore £213,623.11 (5 days)
The south-east tower: footings only, 1.6 m of 14 m standing; made safe: repair £20,105.60 (1 day), restore £372,206.03 (8 days)
The north-east tower: ruined, 10.5 m of 14 m standing; made safe: repair £131,943 (3 days), restore £282,736.11 (6 days)
The north-west tower: ruined, 12 m of 14 m standing; made safe: repair £150,792 (3 days), restore £267,656.91 (6 days)
The south curtain wall: ruined, 6.5 m of 9 m standing; made safe: repair £162,500 (4 days), restore £331,250 (8 days)
The east curtain wall: ruined, 3.2 m of 9 m standing; made safe: repair £64,000 (2 days), restore £317,800 (7 days)
The north curtain wall: ruined, 8 m of 9 m standing; repaired: restore £101,250 (2 days)
The west curtain wall: ruined, 7 m of 9 m standing; made safe: repair £140,000 (3 days), restore £257,000 (6 days)
The gatehouse: whole, 13 m of 13 m standing (2 m new)
The hall: footings only, 0.9 m of 10 m standing; made safe: repair £23,400 (1 day), restore £585,000 (12 days)
Battlements on the keep: whole, 1.8 m of 1.8 m standing (1.8 m new)
Battlements on the gatehouse: whole, 1.8 m of 1.8 m standing (1.8 m new)
Battlements on the south curtain wall: ruined, 1.1 m of 1.8 m standing; made safe: repair £13,750 (1 day), restore £29,500 (2 days)
Way in: the gatehouse, reached from Footpath 1
Uses: a museum, a heritage attraction or a community venue in the keep, the gatehouse
```
