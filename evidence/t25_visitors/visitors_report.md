# Section 41: visitors and livestock over the county road (t25-visitors v1)

Build: ec_headless 0.1.0 (2ff235e, release, linux x86_64). Wall time: 1.83s.

T-25 (part 2): "External road/rail gateway imports goods, carries visitors/migrants/freight, accounts for capacity and receipts; interruption/recovery no duplicate deliveries or inflow." Brookside and Thornley's second and third villager years run twice from the same start, with the county road's books and visitors on and a flock of 30 ewes bought in the spring: as they come, and with the county road shut three times. Run it: `cargo run --release -p ec_headless -- visitors`.

## Checks: 11 of 11

- **PASS** friends and relatives come as often as the survey says: 74 parties of 2 drawn over two villager years (56 days); the survey's rate (4.36 a person a year: 293.80 million visits by 67.35 million people) expects 67.5 for these households (3 SD 24.6)
- **PASS** each party crosses in once and out once, the same day: 74 parties (148 people) crossed in and 74 (148 people) crossed out; all came between 11:00 and 15:00; boundary to boundary 3.1 to 5.0 hours; 26 of 74 at weekends; 27 found nobody in at first
- **PASS** every sheep bought or sold and every load of hay crosses the county road, with a receipt: 33 sheep in on the livestock haulier's lorry (£8,394), 53 out to market (£7,114.44), in 8 trip(s); 19.0 t of hay in 19 load(s) (£1,995); the sheep and hay ledgers agree head for head and kilo for kilo
- **PASS** while the county road is shut, no sheep, hay or visitor crosses it: three shuts (Day 53 07:00:00 to Day 56 07:00:00; Day 70 12:30:00 to Day 73 12:30:00; Day 80 10:00:00 to Day 81 10:00:00); crossings while shut: 0
- **PASS** no hay comes over a shut road: the flock eats what is in store, then goes short: 0.2 t in store when it shut, 0.0 t just before it opened; the flock is going short: no grass left and no hay can come: the county road is shut beyond the boundary until Sunday 07:00; the next load came Day 56 07:00:00
- **PASS** visitors in the village when it shuts stay with their hosts and go once it opens; those due while it is shut never come: 1 party (2 people) were here when it shut (Day 70 12:30:00), still here just before it opened, and crossed out Day 73 12:46:26; 4 visits due while it was shut were called off ("called off: the county road is shut beyond the boundary until Wednesday 12:30")
- **PASS** fat lambs and the September sale wait for the haulier, and go once it opens: 31 lamb(s) fit for sale were waiting just before it opened; then 31 lambs sold fit (1405 kg live) Day 74 08:00:00; the September purchase: 2 shearling ewes (140 kg live) Day 73 12:30:00 (as it comes: 2 shearling ewes (140 kg live) Day 71 08:00:00); buying 2 more ewes while it was shut: REFUSED the livestock haulier cannot bring them: the county road is shut beyond the boundary until Wednesday 12:30; as it comes the first sale was 19 lambs sold fit (774 kg live)
- **PASS** scanning waits for the contractor and the barren ewes for the haulier: not scanned while it was shut; Day 81 10:00:00: scanned: 30 ewes carrying 53 lambs (176%); 2 barren sold for £286.00 (as it comes: Day 80 12:00:00: scanned: 30 ewes carrying 53 lambs (176%); 2 barren sold for £286.00)
- **PASS** the books balance: invariants as it comes [] and with the shuts []; every sheep that left (sold or died) left the ledger once
- **PASS** a save made while visitors wait for the road replays the same: loaded at Day 71 18:30:00 with 2 visitor(s) staying on, the later shut put in again at the same moment, ran to the end: 172e73a794391113 = 172e73a794391113
- **PASS** off unless switched on, and not switched off with visitors here: a world without visitors saves no visitors chunk (true); visitors without the county road's books: REFUSED visitors need the county road's books (the gateway contract is off); switching them off with visitors in the village: REFUSED 4 visitor(s) are in the village: let them go home first

## The flock (as it comes)

- spring: Brook Piece added: 2.3 ha of arable worked from Farmyard 1, its gate onto Road 7; sowing opens in autumn (day 2)
- spring: Brook Piece put down to grass: 2.3 ha of new ley for £865.80
- spring: Farmyard 1 bought 30 shearling ewes and a ram for £7942.00, onto Brook Piece

## Livestock receipts (as it comes)

| No. | What | From | To | Crossed | Carried by |
|---|---|---|---|---|---|
| 35 | 30 shearling ewes and a ram (2190 kg live) | the livestock market | Farmyard 1 | Day 31 08:00:00 | the livestock haulier's lorry, trip 1 |
| 204 | 1 barren ewe (70 kg live) | Farmyard 1 | the livestock market | Day 52 12:00:00 | the livestock haulier's lorry, trip 2 |
| 351 | 19 lambs sold fit (774 kg live) | Farmyard 1 | the livestock market | Day 70 08:00:00 | the livestock haulier's lorry, trip 3 |
| 358 | 20 lambs sold fit (824 kg live) | Farmyard 1 | the livestock market | Day 71 08:00:00 | the livestock haulier's lorry, trip 4 |
| 359 | 2 shearling ewes (140 kg live) | the livestock market | Farmyard 1 | Day 71 08:00:00 | the livestock haulier's lorry, trip 5 |
| 381 | 10 lambs sold fit (417 kg live) | Farmyard 1 | the livestock market | Day 72 08:00:00 | the livestock haulier's lorry, trip 6 |
| 382 | 1 lamb sold fit (42 kg live) | Farmyard 1 | the livestock market | Day 73 08:00:00 | the livestock haulier's lorry, trip 7 |
| 443 | 2 barren ewes (140 kg live) | Farmyard 1 | the livestock market | Day 80 12:00:00 | the livestock haulier's lorry, trip 8 |

## Visits around the weekend shut

| Visit | Hosts | People | Due | Crossed in | Crossed out | Now | Note |
|---|---|---|---|---|---|---|---|
| 57 | HH-0072 | 2 | Day 70 12:21:03 | Day 70 12:21:03 | Day 73 12:46:26 | Gone | staying until the county road opens: the county road is shut beyond the boundary until Wednesday 12:30 |
| 58 | HH-0075 | 2 | Day 70 13:35:31 | - | - | CalledOff | called off: the county road is shut beyond the boundary until Wednesday 12:30 |
| 59 | HH-0050 | 2 | Day 71 13:35:52 | - | - | CalledOff | called off: the county road is shut beyond the boundary until Wednesday 12:30 |
| 60 | HH-0025 | 2 | Day 72 11:44:59 | - | - | CalledOff | called off: the county road is shut beyond the boundary until Wednesday 12:30 |
| 61 | HH-0009 | 2 | Day 73 13:41:46 | Day 73 13:41:46 | Day 73 18:18:55 | Gone | found nobody in when they came |
| 62 | HH-0035 | 2 | Day 73 11:27:59 | - | - | CalledOff | called off: the county road is shut beyond the boundary until Wednesday 12:30 |

## The village panel just before the weekend shut ended

- The county road: SHUT beyond the boundary until Wednesday 12:30 (since Sunday 12:30); waiting: 32 crate(s) at the wholesaler, 28.2 t of grain, 0 to move away, 0 relative(s)
- In by road: 332 crate(s) (6073 units, £24,292) on 33 van call(s); 2 household(s) (6 people), 0 relative(s)
- Out by road: 1 load(s) of grain (25.2 t, £5,163.74); 0 moved away; drives 1484 out, 1488 in (2729 refused); buses 504 in, 504 out
- Livestock by road: 31 sheep in (£7,942), 20 out to market (£2,658.21); 12.0 t of hay in (£1,260)
- Latest at the county road (Wednesday 08:00): the merchant's lorries could not come: the county road is shut beyond the boundary until Wednesday 12:30
- Visitors from the towns: 2 here now (1 party); 55 parties came (110 people), 54 went home, 7 called off
- 2 visitor(s) cannot go home until the county road opens
- Latest visit 62: called off: the county road is shut beyond the boundary until Wednesday 12:30

## And at the end

- The county road: open to the towns; busiest hour 48 vehicle(s) one way of 1110
- In by road: 426 crate(s) (7871 units, £31,484) on 38 van call(s); 2 household(s) (6 people), 0 relative(s)
- Out by road: 2 load(s) of grain (53.4 t, £10,948.22); 0 moved away; drives 1851 out, 1855 in (5505 refused); buses 672 in, 672 out
- Livestock by road: 33 sheep in (£8,394), 53 out to market (£7,510.54); 18.0 t of hay in (£1,890)
- Latest at the county road (Thursday 10:00): the livestock haulier took 2 barren ewes from Farmyard 1 to market (£286)
- Visitors from the towns: 0 here now (0 parties); 67 parties came (134 people), 67 went home, 7 called off
- Latest visit 69: found nobody in when they came

## At the county road (with the shuts, latest)

- Day 73 06:00:00: 32 crate(s) for the shops wait at the wholesaler for the van on Thursday 06:00: the county road is shut beyond the boundary until Wednesday 12:30
- Day 73 08:00:00: the merchant's lorries could not come: the county road is shut beyond the boundary until Wednesday 12:30
- Day 73 12:30:00: the county road is open again after 72 hours
- Day 73 12:30:00: the livestock haulier brought 2 shearling ewes to Farmyard 1 (£452)
- Day 74 06:00:00: 16 crate(s) for the shops wait at the wholesaler for the van on Friday 06:00: the van was full (24 crates)
- Day 74 08:00:00: the merchant's lorry took 28.2 t of wheat from Top Field for £5,784.48
- Day 74 08:00:00: the livestock haulier took 31 lambs sold fit from Farmyard 1 to market (£4,566.33)
- Day 75 06:00:00: 10 crate(s) for the shops wait at the wholesaler for the van on Saturday 06:00: the van was full (24 crates)
- Day 79 06:00:00: 12 crate(s) for the shops wait at the wholesaler for the van on Wednesday 06:00: the van was full (24 crates)
- Day 80 10:00:00: the county road is shut beyond the boundary until Thursday 10:00: nothing can come in or go out by road
- Day 81 10:00:00: the county road is open again after 24 hours
- Day 81 10:00:00: the livestock haulier took 2 barren ewes from Farmyard 1 to market (£286)
