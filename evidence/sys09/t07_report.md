# T-07 village economy

- Fixture: t07-village-economy v1
- Seed: 0xEC0007EC0001
- Build: ec_headless 0.1.0 (7cec017, release, linux x86_64)
- 14 days; the county road is closed at 05:30 on the first day from 8 with a crate due, and reopened at 12:00
- Final state hash: 4f9e18cef58a026d
- Hourly invariant checks: 336
- Wall time: 20.20ms

| Result | Check | Detail |
|---|---|---|
| PASS | a village built from a blank map trades | businesses: [Pub, Shop, Workshop, Carrier]; the school is run by the parish |
| PASS | the closed road holds the crate at the county road, with a reason | Some(ShipmentId(5)): the delivery is held: Destination inaccessible: no cart route of any kind reaches The wider region. |
| PASS | after the road reopens the same crate is delivered exactly once | SHP-0005: 1 delivery commit(s), committed Day 9 12:08 |
| PASS | shop stock arrives only by delivery, fetched from the county road by the carter | 9 crates delivered by Sam Webb; shelf stock came from ["delivery", "opening stock"] |
| PASS | every crate is bought once, carried once and shelved once | 9 orders, 9 arrived, mismatched [], older orders still undelivered 0 |
| PASS | money and stock reconcile with the ledger every hour | 336 hourly checks, no violations |
| PASS | wages match the time each employee was seen at work | day 5 The Shah household: paid £760.00 for Dev Shah 2400 min (expected £760.00±£4.45); day 5 The Webb household: paid £340.00 for Ruth Webb 2550 min (expected £340.00±£1.88); day 12 The Shah household: paid £760.00 for Dev Shah 2400 min (expected £760.00±£4.45); day 12 The Webb household: paid £340.00 for Ruth Webb 2550 min (expected £340.00±£1.88) |
| PASS | the parish ledger reconciles with its weekly books | parish account £1364.08; day 5 rent: books 51000 ledger 51000; day 5 council tax: books 14000 ledger 14000; day 5 business rates: books 6000 ledger 6000; day 5 education grant: books 76000 ledger 76000; day 5 school wages: books 76000 ledger 76000; day 5 road upkeep: books 2796 ledger 2796; day 12 rent: books 51000 ledger 51000; day 12 council tax: books 14000 ledger 14000; day 12 business rates: books 6000 ledger 6000; day 12 education grant: books 76000 ledger 76000; day 12 school wages: books 76000 ledger 76000; day 12 road upkeep: books 2796 ledger 2796 |
| PASS | owners take profit as drawings, not wages | drawings paid to ["The Hartwell household", "The Webb household", "The Dawes household", "The Shah household"] |
| PASS | the shop only sells while someone who works there is in | 60 sales, 0 while unstaffed []; 0 visits found nobody behind the counter |
| PASS | every household eats every day, including through the closure | 5 households x 13 days |
| PASS | shop prices stay within bounds and move in small steps | price 510 within 460-720; changes [(12, (510, "trimmed, as last week left a comfortable margin"))] |
| PASS | a save taken while the crate waits continues identically | 4f9e18cef58a026d vs 4f9e18cef58a026d |
| PASS | two runs from the same seed end identically | 4f9e18cef58a026d vs 4f9e18cef58a026d |

## Player actions

- Day 9 05:30 remove the county road junction: Ok("removed Road 1; 10 place(s) can no longer be reached on foot; 2 goods-in(s) lost cart access")
- Day 9 12:00 rebuild the county road junction: Ok("built Road 7: 20 m")

## The held crate

```
Day 9 06:00 20 units for Village shop 1 left at The wider region by the regional wholesaler (ORD-0005)
Day 9 06:23 Held at the county road. Destination inaccessible: no cart route of any kind reaches The wider region.
Day 9 12:00 Dispatched (attempt 1) with RES-0008 and CART-0000
Day 9 12:02 Cart reached The wider region
Day 9 12:03 approach complete (stand-in)
Day 9 12:03 grip complete (stand-in)
Day 9 12:03 source leaves support complete (stand-in)
Day 9 12:03 receives onto cart complete (stand-in)
Day 9 12:08 Arrived at the service approach
Day 9 12:08 stop complete (stand-in)
Day 9 12:08 crate rises from cart complete (stand-in)
Day 9 12:08 Delivery committed: 20 units onto the shelf of Village shop 1
Day 9 12:08 crate supported at destination complete (stand-in)
Day 9 12:08 hands release complete (stand-in)
Day 9 12:10 Cart back at Carrier's yard 1
```

## Wages for time worked

| Payday | Employee | Minutes at work in shift | Paid | Expected |
|---|---|---|---|---|
| day 5 | Dev Shah | 2400 | £760.00 | £760.00 |
| day 5 | Ruth Webb | 2550 | £340.00 | £340.00 |
| day 12 | Dev Shah | 2400 | £760.00 | £760.00 |
| day 12 | Ruth Webb | 2550 | £340.00 | £340.00 |

## Books at the end

```
Two weeks on, Day 15 00:00:
  Pub 1 (pub), run by Frank Dawes
  Account: £104.50
  Staff: nobody is working right now
  Last week: took £90.00, rates £15.00, owner took £9.50
  Village shop 1 (shop), run by Priya Shah
  Account: £185.20
  Stock: 25 on the shelf, 0 on the way, 0 reserved with the wholesaler
  Price £5.10 a unit (wholesale £4.00)
  Last night: stock is enough for now: 25 on the shelf, 0 coming
  Price changed to £5.10 on day 12: trimmed, as last week left a comfortable margin
  Staff: nobody is working right now
  Last week: took £364.00, stock £188.00, carriage £24.00, rates £15.00, owner took £134.60, owner put in £183.00
  Joiner's workshop 1 (workshop), run by Tom Hartwell
  Account: £340.00
  Staff: nobody is working right now
  Last week: took £1190.00, wages £340.00, rates £15.00, owner took £835.00
  Carrier's yard 1 (carrier), run by Sam Webb
  Account: £108.00
  Handcart in the yard
  Staff: nobody is working right now
  Last week: took £510.00, rates £15.00, owner took £495.00
  Parish account: £1364.08
  Last week in: rent £510.00, council tax £140.00, business rates £60.00, education grant £760.00
  Last week out: school wages £760.00, road upkeep £27.96
  The Hartwell household: £1373.60 in hand
    Last week: income £835.00 (wages £0.00, pension £0.00, business £835.00, state support £0.00), spent £228.30 (rent £105.00, council tax £28.00, food £72.80, pub £22.50)
  The Pryor household: £953.20 in hand
    Last week: income £460.00 (wages £0.00, pension £460.00, business £0.00, state support £0.00), spent £237.30 (rent £105.00, council tax £28.00, food £72.80, pub £31.50)
  The Shah household: £1482.70 in hand
    Last week: income £894.60 (wages £760.00, pension £0.00, business £134.60, state support £0.00), spent £231.70 (rent £90.00, council tax £28.00, food £109.20, pub £4.50), put £183.00 into the business
  The Dawes household: £325.50 in hand
    Last week: income £169.40 (wages £0.00, pension £0.00, business £9.50, state support £159.90), spent £169.40 (rent £105.00, council tax £28.00, food £36.40, pub £0.00)
    Cutting back: getting by on state support
  The Webb household: £1538.20 in hand
    Last week: income £835.00 (wages £340.00, pension £0.00, business £495.00, state support £0.00), spent £237.30 (rent £105.00, council tax £28.00, food £72.80, pub £31.50)
```
