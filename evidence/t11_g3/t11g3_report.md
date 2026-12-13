# T-11 at G3: the high-street session with the integrated tools (rehearsal)

Fixture: t11-g3-high-street-session v1 on t11-first-session v1, seed 0xEC0000110001. Build ec_headless 0.1.0 (7958af2, release, linux x86_64). Ran in 36.45ms.

This is the script's run, not the playtest: fresh players need the kit (`docs/playtest/T-11_G3_kit.md`).

27 of 27 checks pass.

- [x] Both presets start from the same G1 hamlet; Creative's public works are paid by the subsidy, Management's by the parish: hamlet hash 7b6329636ca90f6e in both; parish account at the start: Creative £0.00, Management £3000000.00
- [x] Creative: a curved high street, named, with the shop placed exactly facing it and a lane behind: build curved street from (150.0, 0.0) to (150.0, 60.0): built Road 3: 61 m, curved; public works £49,404.79 (Creative: paid by the subsidy); name street ROAD-0002 High Street: Road 3 is now High Street; place ec.shop_with_flat at (151.0, 29.0) facing (-1, 0): built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £24,786.72); nudge the shop 1000 mm: built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £24,786.72); nudge the shop -500 mm: built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £24,786.72); shop front at Some((151000, 29500)) facing Some((-1, 0))
- [x] Creative: the shop is nudged after placing, and undo and redo put the world back exactly: nudge the shop 1000 mm: built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £24,786.72); nudge the shop -500 mm: built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £24,786.72); undo: Undone: built Village shop 1; redo: Redone: built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £24,786.72)
- [x] Creative: the high street's panel names it, its length, its ends and who may use it: High Street (a street) | ROAD-0002 has 9 pieces; this one (E-0032) is 9 m long | One end: junction JCT-0000 | The other end: carries on into one more piece | Open to: on foot, handcarts, cars and vans | Speed limit: 30 mph
- [x] Creative: the shop and the flat above it are looked at, the flat taken, the shop staffed and selling: looked Day 1 17:00:00 (5:00 in); flat Day 1 17:00:01 (5:00 in) (The Froome household); shopkeeper Day 1 17:03:47 (5:01 in); first sale Day 1 17:04:12 (5:01 in)
- [x] Creative: a resident is followed using the new street: Day 1 17:00:01 (5:00 in) Frank Froome on the way to Village shop 1, flat above the shop
- [x] Creative: the first crate reaches the shelf exactly once: delivered Day 3 06:31:03 (12:55 in); 1 delivery entry; shelf 0 then 20 (20 units)
- [x] Creative: the player's street and lanes are priced and paid by the Creative subsidy: Road 3, 61 m of street: £49404.79 by the Creative subsidy; Service lane 1, 40 m of service lane: £14560.00 by the Creative subsidy; parish account £0.00 at the start, £24786.72 at the end (the builders' levy on the shop and flat is paid in)
- [x] Creative: saved as a checked file and opened again, the same world; played on from it, the same end: Saved session.ecsave (Spring day 3, year 1, 07:31, hash e8d35857eb0aa259); Loaded session.ecsave (Spring day 3, year 1, 07:31); end hash e8d35857eb0aa259, from the reopened file e8d35857eb0aa259
- [x] Creative: the session replays from its journal to the same state, with no invariant broken: replayed e8d35857eb0aa259, played e8d35857eb0aa259; 0 invariant problems
- [x] Creative: the session fits 20 minutes at the kit's pace: 14:55 of real time, ending Day 3 07:31:03
- [x] Management: a curved high street, named, with the shop placed exactly facing it and a lane behind: build curved street from (150.0, 0.0) to (150.0, 60.0): built Road 3: 61 m, curved; public works £49,404.79 from the parish (parish now £2,950,595.21); name street ROAD-0002 High Street: Road 3 is now High Street; place ec.shop_with_flat at (151.0, 29.0) facing (-1, 0): built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £2,975,381.93); nudge the shop 1000 mm: built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £2,975,381.93); nudge the shop -500 mm: built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £2,975,381.93); shop front at Some((151000, 29500)) facing Some((-1, 0))
- [x] Management: the shop is nudged after placing, and undo and redo put the world back exactly: nudge the shop 1000 mm: built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £2,975,381.93); nudge the shop -500 mm: built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £2,975,381.93); undo: Undone: built Village shop 1; redo: Redone: built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £2,975,381.93)
- [x] Management: the high street's panel names it, its length, its ends and who may use it: High Street (a street) | ROAD-0002 has 9 pieces; this one (E-0032) is 9 m long | One end: junction JCT-0000 | The other end: carries on into one more piece | Open to: on foot, handcarts, cars and vans | Speed limit: 30 mph
- [x] Management: the shop and the flat above it are looked at, the flat taken, the shop staffed and selling: looked Day 1 17:00:00 (5:00 in); flat Day 1 17:00:01 (5:00 in) (The Froome household); shopkeeper Day 1 17:03:47 (5:01 in); first sale Day 1 17:04:12 (5:01 in)
- [x] Management: a resident is followed using the new street: Day 1 17:00:01 (5:00 in) Frank Froome on the way to Village shop 1, flat above the shop
- [x] Management: the first crate reaches the shelf exactly once: delivered Day 3 08:02:13 (14:46 in); 1 delivery entry; shelf 0 then 20 (20 units)
- [x] Management: the player's street and lanes are priced and paid by the parish: Road 3, 61 m of street: £49404.79 by the parish; Service lane 1, 40 m of service lane: £14560.00 by the parish; Service lane 2, 23 m of service lane: £8472.82 by the parish; parish account £3000000.00 at the start, £2952349.11 at the end (the builders' levy on the shop and flat is paid in)
- [x] Management: saved as a checked file and opened again, the same world; played on from it, the same end: Saved session.ecsave (Spring day 3, year 1, 06:30, hash a9cc5718e1fd466d); Loaded session.ecsave (Spring day 3, year 1, 06:30); end hash 0e0a14b4dfefff31, from the reopened file 0e0a14b4dfefff31
- [x] Management: the session replays from its journal to the same state, with no invariant broken: replayed 0e0a14b4dfefff31, played 0e0a14b4dfefff31; 0 invariant problems
- [x] Management: the session fits 20 minutes at the kit's pace: 15:46 of real time, ending Day 3 09:02:13
- [x] Management: when the crate is held, the closed street's panel says why first, and the crate stays on the cart: held Day 3 06:30:20 (12:54 in); street panel: Closed for works: Water main repair, until Day 3 14:26 | Service lane 1 (a service lane) | ROAD-0003 has 2 pieces; this one (E-0049) is 30 m long | One end: junction JCT-0001 | The other end: meets 2 other ways | Open to: nobody now
- [x] Management: a way round is built, and the same cart takes the same crate on: change Day 3 08:00:20 (14:44 in) (build service lane from (147.0, 46.0) to (169.0, 40.0) (built Service lane 2: 23 m; public works £8,472.82 from the parish (parish now £2,952,349.11))); moving again Day 3 08:00:20 (14:44 in); delivered Day 3 08:02:13 (14:46 in)
- [x] Creative to Management: a preview first, showing the one-off grant, what starts applying and each account before and after: Who pays for public works: Creative to Management (the councils pay) | Once only: the parish gets the county's start-up grant of £3,000,000 now; switching back does not repay it, and switching again does not pay it twice | From now: a public work a council cannot pay for is refused before anything is built (no borrowing yet) | Only council homes can be redeveloped by you; other homes are their owners' to change | The parish's account: £24,786.72 now, £3,024,786.72 after | Nothing else changes: 13 people, 11 buildings, every shop's stock and every journey as they are
- [x] Creative to Management: the switch does exactly what the preview showed, changing only the works book, the ledger, the councils' books and the journal: public works: Management; the parish pays, or the work waits; county start-up grant £3,000,000; parish account £3,024,786.72; hash as previewed: true; accounts as previewed: true; parts changed: ledger, journal, council books, works; 0 invariant problems
- [x] Back to Creative and to Management again: the preview says the grant is not taken back, and no second grant is paid: back: Who pays for public works: Management to Creative (the subsidy pays) | From now: the Creative subsidy pays for public works and repairs; nothing is refused for want of money | The councils keep their accounts as they are; a start-up grant already paid is not taken back | The parish's account: £3,024,786.72 (unchanged) | Nothing else changes: 13 people, 11 buildings, every shop's stock and every journey as they are; again: Who pays for public works: Creative to Management (the councils pay) | From now: a public work a council cannot pay for is refused before anything is built (no borrowing yet) | Only council homes can be redeveloped by you; other homes are their owners' to change | The parish's account: £3,024,786.72 (unchanged) | Nothing else changes: 13 people, 11 buildings, every shop's stock and every journey as they are
- [x] After the switch the parish pays: a footpath costs it exactly its price: built Footpath 1: 27 m; public works £3,420.78 from the parish (parish now £3,021,365.94); price £3420.78, the parish paid £3420.78

## Creative session

| Real time | Game time | Action | Result |
|---|---|---|---|
| 1:00 | Day 1 17:00:00 | build curved street from (150.0, 0.0) to (150.0, 60.0) | built Road 3: 61 m, curved; public works £49,404.79 (Creative: paid by the subsidy) |
| 1:20 | Day 1 17:00:00 | name street ROAD-0002 High Street | Road 3 is now High Street |
| 2:20 | Day 1 17:00:00 | place ec.shop_with_flat at (151.0, 29.0) facing (-1, 0) | built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £24,786.72) |
| 2:40 | Day 1 17:00:00 | nudge the shop 1000 mm | built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £24,786.72) |
| 3:00 | Day 1 17:00:00 | nudge the shop -500 mm | built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £24,786.72) |
| 3:20 | Day 1 17:00:00 | undo | Undone: built Village shop 1 |
| 3:40 | Day 1 17:00:00 | redo | Redone: built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £24,786.72) |
| 4:40 | Day 1 17:00:00 | build service lane from (169.0, 0.0) to (169.0, 40.0) | built Service lane 1: 40 m; Village shop 1 goods-in can now take deliveries; public works £14,560 (Creative: paid by the subsidy) |

The preview before switching to Management:

> Who pays for public works: Creative to Management (the councils pay)
>
> Once only: the parish gets the county's start-up grant of £3,000,000 now; switching back does not repay it, and switching again does not pay it twice
>
> From now: a public work a council cannot pay for is refused before anything is built (no borrowing yet)
>
> Only council homes can be redeveloped by you; other homes are their owners' to change
>
> The parish's account: £24,786.72 now, £3,024,786.72 after
>
> Nothing else changes: 13 people, 11 buildings, every shop's stock and every journey as they are
>

## Management session

| Real time | Game time | Action | Result |
|---|---|---|---|
| 1:00 | Day 1 17:00:00 | build curved street from (150.0, 0.0) to (150.0, 60.0) | built Road 3: 61 m, curved; public works £49,404.79 from the parish (parish now £2,950,595.21) |
| 1:20 | Day 1 17:00:00 | name street ROAD-0002 High Street | Road 3 is now High Street |
| 2:20 | Day 1 17:00:00 | place ec.shop_with_flat at (151.0, 29.0) facing (-1, 0) | built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £2,975,381.93) |
| 2:40 | Day 1 17:00:00 | nudge the shop 1000 mm | built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £2,975,381.93) |
| 3:00 | Day 1 17:00:00 | nudge the shop -500 mm | built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £2,975,381.93) |
| 3:20 | Day 1 17:00:00 | undo | Undone: built Village shop 1 |
| 3:40 | Day 1 17:00:00 | redo | Redone: built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £2,975,381.93) |
| 4:40 | Day 1 17:00:00 | build service lane from (169.0, 0.0) to (169.0, 40.0) | built Service lane 1: 40 m; Village shop 1 goods-in can now take deliveries; public works £14,560 from the parish (parish now £2,960,821.93) |
| 12:51 | Day 3 06:26:45 | Water main repair: close E-0049 for 480 minutes | Water main repair: Service lane 1 closed until Day 3 14:26 |
| 14:44 | Day 3 08:00:20 | build service lane from (147.0, 46.0) to (169.0, 40.0) | built Service lane 2: 23 m; public works £8,472.82 from the parish (parish now £2,952,349.11) |
