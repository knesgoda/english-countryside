# T-11 G1 rehearsal: the first-session playtest, scripted

- Fixture: t11-first-session-rehearsal v1 on t11-first-session v1 (seed 0xEC0000110001)
- Build: ec_headless 0.1.0 (e74a4a9, release, linux x86_64)
- Wall time: 14.26ms
- Checks: 23 of 23 pass

This is a rehearsal, not the playtest. A script issues the commands a player would (a street north off the village street, the village shop facing it, a service lane behind it, and in Management a lane round the road works), at a modelled pace: building with the game paused (one minute of thinking per command), 60x while watching, 300x (the fastest speed, a day in 4 min 48 s) while waiting for the shop's first crate, and a minute and a half to find the cause and build a way round when the delivery is held, with the game still running at 60x (so the cart waits an hour and a half). Real times below are that model. The playtest itself needs fresh players and a facilitator: see docs/playtest/T-11_G1_kit.md.

| Result | Check | Detail |
|---|---|---|
| PASS | Both presets start from the same hamlet, built on a blank map with ordinary commands, with no shop | 17 commands (2 roads, 9 buildings, 5 households, newcomers welcome); 11 people; start hash 7b6329636ca90f6e in both |
| PASS | Creative: the high street, the village shop and the lane behind it are built with the ordinary tools | build street from (150.0, 0.0) to (150.0, 60.0): built Road 3: 60 m; place ec.shop_with_flat at (156.0, 30.0) turned 3: built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; build service lane from (174.0, 0.0) to (174.0, 40.0): built Service lane 1: 40 m; Village shop 1 goods-in can now take deliveries |
| PASS | Creative: someone uses what was built within the hour, and a household moves into the flat that evening | first use Day 1 17:00:01 (3:00 in) (Frank Froome on the way to Village shop 1, flat above the shop); flat: The Froome household at Day 1 17:00:01 (3:00 in) |
| PASS | Creative: the shop gets a shopkeeper, opens and sells | shopkeeper Frank Froome from Day 1 17:03:48 (3:01 in); first sale Day 1 17:04:13 (3:01 in) |
| PASS | Creative: the shop orders when stock runs low, and the crate is at the county road when it said | ordered Day 2 20:00:01 (8:24 in) (20 units, due at the county road Day 3 06:00:00); the first crate left at the county road Day 3 06:00:00 |
| PASS | Creative: the first crate reaches the shelf exactly once | delivered Day 3 06:30:57 (10:55 in); 1 delivery entry for it in the stock ledger; shelf 0 the second before, 20 after (20 units); 4 crates ordered so far |
| PASS | Management: the high street, the village shop and the lane behind it are built with the ordinary tools | build street from (150.0, 0.0) to (150.0, 60.0): built Road 3: 60 m; place ec.shop_with_flat at (156.0, 30.0) turned 3: built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; build service lane from (174.0, 0.0) to (174.0, 40.0): built Service lane 1: 40 m; Village shop 1 goods-in can now take deliveries |
| PASS | Management: someone uses what was built within the hour, and a household moves into the flat that evening | first use Day 1 17:00:01 (3:00 in) (Frank Froome on the way to Village shop 1, flat above the shop); flat: The Froome household at Day 1 17:00:01 (3:00 in) |
| PASS | Management: the shop gets a shopkeeper, opens and sells | shopkeeper Frank Froome from Day 1 17:03:48 (3:01 in); first sale Day 1 17:04:13 (3:01 in) |
| PASS | Management: the shop orders when stock runs low, and the crate is at the county road when it said | ordered Day 2 20:00:01 (8:24 in) (20 units, due at the county road Day 3 06:00:00); the first crate left at the county road Day 3 06:00:00 |
| PASS | Management: the first crate reaches the shelf exactly once | delivered Day 3 08:02:09 (12:26 in); 1 delivery entry for it in the stock ledger; shelf 0 the second before, 20 after (20 units); 4 crates ordered so far |
| PASS | Creative: nothing goes wrong on its own; the first crate comes straight in | no road works; cart out Day 3 06:24:02 (10:48 in), crate on the shelf Day 3 06:30:57 (10:55 in) |
| PASS | Creative: the player follows someone using the new street | Frank Froome on the way to Village shop 1, flat above the shop at Day 1 17:00:01 |
| PASS | Management: road works close a street on the cart's way while the crate is on the cart | Water main repair on Service lane 1 at Day 3 06:26:45 (10:51 in) |
| PASS | Management: the cart stops with the crate still on it, and the shop's panel gives the reason | held Day 3 06:30:13 (10:54 in): "Route closed: Service lane 1 closed for water main repair until Day 3 14:26. No other cart route reaches Village shop 1 goods-in." |
| PASS | Management: the player's way round is accepted, and the same cart takes the same crate on | build service lane from (150.0, 46.0) to (174.0, 40.0) (built Service lane 2: 24 m) at Day 3 08:00:13 (12:24 in); moving again Day 3 08:00:13 (12:24 in) |
| PASS | Management: the cart's time on the road adds up: every section at 1.1 m/s, plus the wait at the works | 18 sections from the county road to the goods door; 313 s moving and 5401 s waiting = 5714 s from Day 3 06:26:44 to Day 3 08:01:58; before the hold 362 m, after it 112 m |
| PASS | Creative: saved mid-session and loaded, it ends the same; the journal replays to the same world | end 9b659d7409380039; from the save 9b659d7409380039; replayed 9b659d7409380039 |
| PASS | Creative: every check on the world holds at the end | 13 people, Day 3 07:30:57 |
| PASS | Creative: at the kit's pace the session reaches the delivered stock inside 20 minutes | 10:55 of real time (building paused, 60x watching, 300x waiting for the crate) |
| PASS | Management: saved mid-session and loaded, it ends the same; the journal replays to the same world | end bebeaeee5f0b22f4; from the save bebeaeee5f0b22f4; replayed bebeaeee5f0b22f4 |
| PASS | Management: every check on the world holds at the end | 13 people, Day 3 09:02:09 |
| PASS | Management: at the kit's pace the session reaches the delivered stock inside 20 minutes | 12:26 of real time (building paused, 60x watching, 300x waiting for the crate) |

## Creative preset

| Task | Modelled real time | Game time | Detail |
|---|---|---|---|
| First placement (road or building) | 1:00 | Day 1 17:00:00 | build street from (150.0, 0.0) to (150.0, 60.0) |
| First effect: someone uses what was built | 3:00 | Day 1 17:00:01 | Frank Froome on the way to Village shop 1, flat above the shop |
| Village shop placed | 2:00 | Day 1 17:00:00 | Village shop 1 |
| Looked at the shop and the flat above it | 3:00 | Day 1 17:00:00 |  |
| A household moved into the flat | 3:00 | Day 1 17:00:01 | The Froome household |
| The shop has a shopkeeper | 3:01 | Day 1 17:03:48 | Frank Froome |
| First sale in the shop | 3:01 | Day 1 17:04:13 |  |
| Followed a resident | 3:00 | Day 1 17:00:01 | Frank Froome |
| Followed someone using the new street | 3:00 | Day 1 17:00:01 | Frank Froome on the way to Village shop 1, flat above the shop |
| The shop ordered a crate | 8:24 | Day 2 20:00:01 | 20 units, due at the county road Day 3 06:00:00 |
| The crate waits at the county road | 10:24 | Day 3 06:00:01 | 20 units for Village shop 1 |
| The carrier's handcart set out for it | 10:48 | Day 3 06:24:02 |  |
| Stock delivered to the shelf | 10:55 | Day 3 06:30:57 | 20 units on the shelf |

The scripted player's commands:

- Day 1 17:00:00 (1:00 in): build street from (150.0, 0.0) to (150.0, 60.0): built Road 3: 60 m
- Day 1 17:00:00 (2:00 in): place ec.shop_with_flat at (156.0, 30.0) turned 3: built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet
- Day 1 17:00:00 (3:00 in): build service lane from (174.0, 0.0) to (174.0, 40.0): built Service lane 1: 40 m; Village shop 1 goods-in can now take deliveries

The crate's history (SHP-0000):

- Day 3 06:00:00: 20 units for Village shop 1 left at The wider region by the regional wholesaler (ORD-0000)
- Day 3 06:24:01: Dispatched (attempt 1) with RES-0000 and CART-0000
- Day 3 06:26:14: Cart reached The wider region
- Day 3 06:26:34: approach complete (stand-in)
- Day 3 06:26:37: grip complete (stand-in)
- Day 3 06:26:40: source leaves support complete (stand-in)
- Day 3 06:26:44: receives onto cart complete (stand-in)
- Day 3 06:30:46: Arrived at the service approach
- Day 3 06:30:49: stop complete (stand-in)
- Day 3 06:30:53: crate rises from cart complete (stand-in)
- Day 3 06:30:56: Delivery committed: 20 units onto the shelf of Village shop 1
- Day 3 06:30:56: crate supported at destination complete (stand-in)
- Day 3 06:30:58: hands release complete (stand-in)
- Day 3 06:32:59: Cart back at Carrier's yard 1

Final state hash: 9b659d7409380039

## Management preset

| Task | Modelled real time | Game time | Detail |
|---|---|---|---|
| First placement (road or building) | 1:00 | Day 1 17:00:00 | build street from (150.0, 0.0) to (150.0, 60.0) |
| First effect: someone uses what was built | 3:00 | Day 1 17:00:01 | Frank Froome on the way to Village shop 1, flat above the shop |
| Village shop placed | 2:00 | Day 1 17:00:00 | Village shop 1 |
| Looked at the shop and the flat above it | 3:00 | Day 1 17:00:00 |  |
| A household moved into the flat | 3:00 | Day 1 17:00:01 | The Froome household |
| The shop has a shopkeeper | 3:01 | Day 1 17:03:48 | Frank Froome |
| First sale in the shop | 3:01 | Day 1 17:04:13 |  |
| Followed a resident | 3:00 | Day 1 17:00:01 | Frank Froome |
| Followed someone using the new street | 3:00 | Day 1 17:00:01 | Frank Froome on the way to Village shop 1, flat above the shop |
| The shop ordered a crate | 8:24 | Day 2 20:00:01 | 20 units, due at the county road Day 3 06:00:00 |
| The crate waits at the county road | 10:24 | Day 3 06:00:01 | 20 units for Village shop 1 |
| The carrier's handcart set out for it | 10:48 | Day 3 06:24:02 |  |
| Road works began on the cart's way | 10:51 | Day 3 06:26:45 | Water main repair on Service lane 1 |
| The delivery is held, with a reason | 10:54 | Day 3 06:30:13 | Route closed: Service lane 1 closed for water main repair until Day 3 14:26. No other cart route reaches Village shop 1 goods-in. |
| The player had the reason on screen | 10:54 | Day 3 06:30:13 | Route closed: Service lane 1 closed for water main repair until Day 3 14:26. No other cart route reaches Village shop 1 goods-in. |
| The player's change after the hold | 12:24 | Day 3 08:00:13 | build service lane from (150.0, 46.0) to (174.0, 40.0) (built Service lane 2: 24 m) |
| The cart moves again | 12:24 | Day 3 08:00:13 |  |
| Stock delivered to the shelf | 12:26 | Day 3 08:02:09 | 20 units on the shelf |

The scripted player's commands:

- Day 1 17:00:00 (1:00 in): build street from (150.0, 0.0) to (150.0, 60.0): built Road 3: 60 m
- Day 1 17:00:00 (2:00 in): place ec.shop_with_flat at (156.0, 30.0) turned 3: built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet
- Day 1 17:00:00 (3:00 in): build service lane from (174.0, 0.0) to (174.0, 40.0): built Service lane 1: 40 m; Village shop 1 goods-in can now take deliveries
- Day 3 06:26:45 (10:51 in): Water main repair: close E-0041 for 480 minutes: Water main repair: Service lane 1 closed until Day 3 14:26
- Day 3 08:00:13 (12:24 in): build service lane from (150.0, 46.0) to (174.0, 40.0): built Service lane 2: 24 m

The shop's panel while the delivery was held:

```
Village shop 1 (shop), run by Frank Froome
Account: £3.60
Stock: 0 on the shelf, 62 on the way, 0 reserved with the wholesaler
Price £5.20 a unit (wholesale £4.00)
Shelf empty: the delivery is held: Route closed: Service lane 1 closed for water main repair until Day 3 14:26. No other cart route reaches Village shop 1 goods-in.
Staff: nobody is working right now
This week so far: took £208.00, stock £248.00, carriage £32.00, owner put in £75.60
the delivery is held: Route closed: Service lane 1 closed for water main repair until Day 3 14:26. No other cart route reaches Village shop 1 goods-in.
```

The crate's history (SHP-0000):

- Day 3 06:00:00: 20 units for Village shop 1 left at The wider region by the regional wholesaler (ORD-0000)
- Day 3 06:24:01: Dispatched (attempt 1) with RES-0000 and CART-0000
- Day 3 06:26:14: Cart reached The wider region
- Day 3 06:26:34: approach complete (stand-in)
- Day 3 06:26:37: grip complete (stand-in)
- Day 3 06:26:40: source leaves support complete (stand-in)
- Day 3 06:26:44: receives onto cart complete (stand-in)
- Day 3 06:30:12: Cart stopped where Road 2 meets Service lane 1; crate stays on the cart. Route closed: Service lane 1 closed for water main repair until Day 3 14:26. No other cart route reaches Village shop 1 goods-in.
- Day 3 08:00:13: Replanned same shipment via Road 2 > Road 3 > Service lane 2 > Service lane 1 > Village shop 1 yard
- Day 3 08:01:58: Arrived at the service approach
- Day 3 08:02:01: stop complete (stand-in)
- Day 3 08:02:05: crate rises from cart complete (stand-in)
- Day 3 08:02:08: Delivery committed: 20 units onto the shelf of Village shop 1
- Day 3 08:02:08: crate supported at destination complete (stand-in)
- Day 3 08:02:10: hands release complete (stand-in)
- Day 3 08:05:22: Cart back at Carrier's yard 1

Final state hash: bebeaeee5f0b22f4
