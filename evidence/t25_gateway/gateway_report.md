# Section 40: the way in from outside (t25-gateway v1)

Build: ec_headless 0.1.0 (d0951ec, release, linux x86_64). Wall time: 888.77ms.

T-25 (part 1): "External road/rail gateway imports goods, carries visitors/migrants/freight, accounts for capacity and receipts; interruption/recovery no duplicate deliveries or inflow." Brookside and Thornley's second villager year runs twice from the same start: as it comes, and with the county road shut beyond the boundary for two days just after the harvest. Run it: `cargo run --release -p ec_headless -- gateway`.

## Checks: 14 of 14

- **PASS** every crate over the county road is on the books, with a receipt: a villager year: 221 crate(s), 4025 units on 24 van call(s), £16,100 paid to the wholesaler; 221 receipt(s) for 4025 units, each naming its order's one shipment; 221 signed off on the shelf (221 committed)
- **PASS** grain leaves only on the merchant's lorry, sold as it crosses: harvested 25.2 t; 1 load(s), 25.2 t over the county road for £5,163.74; 0.0 t still in the granary
- **PASS** people in and out are counted at the boundary: 5 household(s) (13 people) moved in, 0 relative(s) came, 3 villager(s) moved away (3 in the records); drives 1089 out and 1101 in, buses 336 in and 336 out
- **PASS** the county road's capacity is accounted for: busiest hour 17 vehicle(s) one way as it comes, 30 after the shut, of 1110 (DMRB TA 79/99); the van carried at most 24 of its 24 crates a call (0 crate(s) waited a day because it was full as it comes, 0 after the shut); the heaviest grain load 25.2 t of 29.5 t, at most 1 load(s) a day
- **PASS** while the county road is shut, nothing crosses it: "the county road is shut beyond the boundary until Wednesday 20:00: nothing can come in or go out by road"; over the next two days no crate, grain, mover or car crossed (ledger entries that cross: 0); 112 drive(s) refused, 2 van call(s) missed; 0 people waiting in the towns for the road home
- **PASS** the railway is another way in and keeps running: 29 journey(s) to or from the towns by train while the road was shut; the bus: "held in the towns: the road into the village is closed"
- **PASS** what cannot cross waits, and nothing is lost: just before it opened: 24 crate order(s) at the wholesaler, 25.2 t of grain in the granary; Ada Bramley: "turned back at the county boundary (the county road is shut beyond the boundary until Wednesday 20:00): waiting at home to move away"; Frank Pitman waiting at home to move away too; settlement: "the county road is shut beyond the boundary until Wednesday 20:00: nobody can move in until it opens"
- **PASS** when it opens, each held crate comes once: 24 held order(s), 464 units: each has one shipment, one receipt and went on the shelf once; the first call after the road opened was Day 46 06:00:00
- **PASS** the grain goes once, after the road opens: 25.2 t of wheat from Top Field crossed Day 46 08:00:00 after 71 hours in the granary; sold 1 time(s) for 1 load(s), 25.2 t, as much as in the year without the shut (25.2 t)
- **PASS** leavers go once, when the road opens: Amos Kemble left Day 42 06:03:18 before it shut; Ada Bramley reached the boundary just after it shut, went home and left Day 45 20:05:17 (without the shut: Day 43 20:05:17); Frank Pitman decided to go while it was shut and left Day 45 20:05:47
- **PASS** newcomers come once, after the road opens: Amos Kemble's home stood empty when the road shut; 1 household moved in once it opened, Day 45 20:00:00 (Edwin Daubeney); without the shut they came Day 44 02:40:00; every home lived in holds one household
- **PASS** the books balance: invariants with the shut [] and without []; nothing left waiting at the year's end
- **PASS** a save made while the road is shut replays the same: loaded at Day 44 20:00:00 (hash 6292f20f6590a0f5), ran to the year's end: 9486998bd7fcf59b = 9486998bd7fcf59b; gateway chunk present: true
- **PASS** off unless switched on; shut for at most three days: a world without the contract saves no gateway chunk (true), and shutting the road: REFUSED the county road keeps no books (the gateway contract is off); with it on, 73 hours: REFUSED the county road can be shut for at most 72 hours at a time; opening an open road: REFUSED the county road is open

As it comes: 221 crate(s), 25.2 t of grain out, 5 household(s) in, 3 moved away, busiest hour 17. With the road shut two days: 221 crate(s), 25.2 t, 5 household(s) in, 3 moved away, 112 drive(s) refused.

## Receipts (as it comes: the first two crates and the grain)

| No. | What | From | To | Ready | Crossed | Received | Carried by | Hours held |
|---|---|---|---|---|---|---|---|---|
| 0 | 20 units of groceries | the regional wholesaler | Village shop 1 | Day 27 20:00:00 | Day 29 06:00:00 | Day 29 06:34:15 | the wholesaler's van, call 1 | 0 |
| 1 | 20 units of groceries | the regional wholesaler | Village shop 1 | Day 27 20:00:00 | Day 29 06:00:00 | Day 29 06:32:37 | the wholesaler's van, call 1 | 0 |
| 138 | 25.2 t of wheat from Top Field | Farmyard 1 | the grain merchant in the towns | Day 43 09:00:00 | Day 44 08:00:00 | Day 44 08:00:00 | the merchant's lorry, load 1 | 23 |

## The village panel while the road was shut

- The county road: SHUT beyond the boundary until Wednesday 20:00 (since Monday 20:00); waiting: 24 crate(s) at the wholesaler, 25.2 t of grain, 2 to move away, 0 relative(s)
- In by road: 123 crate(s) (2233 units, £8,932) on 13 van call(s); 1 household(s) (4 people), 0 relative(s)
- Out by road: 0 load(s) of grain (0.0 t, £0); 1 moved away; drives 561 out, 563 in (112 refused); buses 182 in, 182 out
- Latest at the county road (Wednesday 08:00): the merchant's lorries could not come: the county road is shut beyond the boundary until Wednesday 20:00

## And at the year's end

- The county road: open to the towns; busiest hour 30 vehicle(s) one way of 1110
- In by road: 221 crate(s) (4068 units, £16,272) on 20 van call(s); 5 household(s) (13 people), 0 relative(s)
- Out by road: 1 load(s) of grain (25.2 t, £5,163.74); 3 moved away; drives 974 out, 986 in (112 refused); buses 336 in, 336 out
- Latest at the county road (Thursday 08:00): the merchant's lorry took 25.2 t of wheat from Top Field for £5,163.74

## At the county road (with the shut)

- Day 29 00:00:00: the county road keeps its books: what crosses, when, and receipts for goods and grain
- Day 43 09:00:00: 25.2 t of wheat from Top Field waits in the granary for the merchant's lorry
- Day 43 20:00:00: the county road is shut beyond the boundary until Wednesday 20:00: nothing can come in or go out by road
- Day 43 20:05:17: Ada Bramley turned back at the boundary to wait at home
- Day 44 06:00:00: 15 crate(s) for the shops wait at the wholesaler for the van on Wednesday 06:00: the county road is shut beyond the boundary until Wednesday 20:00
- Day 44 08:00:00: the merchant's lorries could not come: the county road is shut beyond the boundary until Wednesday 20:00
- Day 45 06:00:00: 24 crate(s) for the shops wait at the wholesaler for the van on Thursday 06:00: the county road is shut beyond the boundary until Wednesday 20:00
- Day 45 08:00:00: the merchant's lorries could not come: the county road is shut beyond the boundary until Wednesday 20:00
- Day 45 20:00:00: the county road is open again after 48 hours
- Day 46 08:00:00: the merchant's lorry took 25.2 t of wheat from Top Field for £5,163.74
