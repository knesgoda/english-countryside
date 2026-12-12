# Section 28: building history and condition (s28-building-condition v1)

Build: ec_headless 0.1.0 (nogit, release, linux x86_64). Wall time: 1.77s.

Heritage, SYS-14 part 1. Every building has a record: when and by whom it was built (or that it stood before the records began), its style and materials, the parts of its fabric and their wear, who keeps it up, and its history. Parts wear out on the villagers' years and their owners replace them; a job nobody pays for waits, and a home left a year past a part's life goes damp or cold. Run it: `cargo run --release -p ec_headless -- condition`.

## Checks: 17 of 17

- **PASS** Every building has a record from the day it goes up, saying when and by whom: 27 buildings and the gateway at the edge of the map, 27 records; the school built by the parish, cottages and the shop by private builders; "Built Spring 2026 by private builders: a Cotswold cottage (limestone walls, stone slate roof)"
- **PASS** Parts and lives follow the Decent Homes Standard; prices scale with the floor: cottage 7 parts, shop 7, school 5, yard 3; every life within 85-115% of the standard's; the cottage's 72 m² roof £18580.64 (the standard house's 46.5 m² roof £12,000)
- **PASS** A village built new needs no replacements in its first ten years: 0 jobs in 10 years (the shortest-lived part, a boiler, lasts at least 12 years); all fabric as built
- **PASS** A village standing before the records is surveyed as found, its parts part-worn: 183 parts: 89 in the first half of their lives, 94 in the second; none past it
- **PASS** Parts are replaced the night they come due when their owner can pay; a business short of money waits: 61 jobs in 10 years; nothing the parish keeps waited and no home was ever not decent after a night's survey; waited: Carrier's yard 1: walls past its life: waiting for money (Carrier's yard 1 has £148.00, the job is £347.39); full price £2137.83 a home a year (English social landlords: £1,345 of capitalised major repairs a home in 2025; these cottages have 144 m² of floor)
- **PASS** Each job is billed at a thirteenth of its real price, a share of the parish's rents like a real landlord's: jobs £534457.92 at full price, £41112.19 paid; the parish paid £39041.22 against £132400.00 of rent and council tax in (29%)
- **PASS** Each building is kept up by its owner: the parish its homes and school, a business its premises: cottage: the parish; school: the parish; shop: Village shop 1; yard: Carrier's yard 1; paid by the parish £39041.22, by businesses £2070.97
- **PASS** Every pound of upkeep is in the ledger and the books reconcile: ledger £41112.19 paid out for upkeep = parish £39041.22 + subsidy £0.00 + businesses £2070.97; invariants hold
- **PASS** A building's history records each job and its fabric as first surveyed falls as parts are replaced: Cottage 11: 6 history lines; 23% of its fabric as first surveyed
- **PASS** With the parish paying for no repairs, homes fall out of decency and then go damp or cold: 22 jobs waited; at worst 13 of 25 homes not decent, 4 damp, 8 cold
- **PASS** A damp or cold home takes from the wellbeing of those who live there: end of year 4: 33 people with a damp or cold home; mean wellbeing 59.5 against 67.6 in the village kept up
- **PASS** Once the parish pays again the backlog is done and the homes recover: repairs again from year 5: year 10 ends with 0 damp, 0 cold, 0 not decent, nobody's wellbeing hit; 27 jobs in year 5
- **PASS** A failing boiler makes a home cold only on days that need heating: 22 of the 28 days of the year need heating (the usual daily mean under 15.5 °C)
- **PASS** Creative: the subsidy pays the parish's repairs; public works off: no charge: Creative: 61 jobs, subsidy £39041.22, parish £0.00; off: 61 jobs, 59 at no charge
- **PASS** A flood goes into a building's history and its repairs leave a new kitchen and wiring: Spring, year 1: Cottage 1 flooded, 45 cm over the floor; Autumn, year 1: flood repairs finished: new kitchen and wiring (a £21638.70 job; the insurer)
- **PASS** Off by default: no records, nothing saved, every earlier world unchanged: a world made without the command has no records and no condition chunk; the earlier reports are unchanged (regression run)
- **PASS** Deterministic, the same through a save half way, and the records are saved: state hash 741d90ea456de749 both ways; 27 records round-trip

## Parts, lives and prices

Lives are the Decent Homes Standard's (Annex A, table 1), 85% to 115% for each building; prices are 2026 trade prices for the national space standard's 93 m² three-bedroom house, put per square metre. A job is billed at a thirteenth of the full price (a villager year has four weeks of rents).

| Building | Part | Life (years) | Full price | Billed |
|---|---|---|---|---|
| Cottage 1 | walls | 89.4 | £7741.93 | £595.53 |
| Cottage 1 | roof | 54.0 | £18580.64 | £1429.28 |
| Cottage 1 | windows and doors | 39.2 | £11612.90 | £893.30 |
| Cottage 1 | boiler | 15.2 | £3000.00 | £230.77 |
| Cottage 1 | wiring | 26.2 | £9638.70 | £741.44 |
| Cottage 1 | kitchen | 31.7 | £12000.00 | £923.08 |
| Cottage 1 | bathroom | 35.7 | £7000.00 | £538.46 |
| Village shop 1 | walls | 68.0 | £15483.87 | £1191.07 |
| Village shop 1 | roof | 33.9 | £37161.29 | £2858.56 |
| Village shop 1 | windows and doors | 28.4 | £23225.80 | £1786.60 |
| Village shop 1 | boiler | 13.7 | £7645.16 | £588.09 |
| Village shop 1 | wiring | 32.1 | £19277.41 | £1482.88 |
| Village shop 1 | kitchen | 29.7 | £12000.00 | £923.08 |
| Village shop 1 | bathroom | 42.4 | £7000.00 | £538.46 |
| Village school 1 | walls | 83.2 | £20645.16 | £1588.09 |
| Village school 1 | roof | 49.0 | £99096.77 | £7622.83 |
| Village school 1 | windows and doors | 45.5 | £30967.74 | £2382.13 |
| Village school 1 | boiler | 13.3 | £12387.09 | £952.85 |
| Village school 1 | wiring | 31.8 | £25703.22 | £1977.17 |
| Carrier's yard 1 | walls | 79.0 | £4516.12 | £347.39 |
| Carrier's yard 1 | roof | 52.5 | £21677.41 | £1667.49 |
| Carrier's yard 1 | wiring | 27.5 | £5622.58 | £432.51 |

## Built new

| Year | Jobs | Full price | Paid | Parish | Businesses | Outside | Waited | Parish rent in | Homes | Not decent | Damp | Cold | Wellbeing | Housing hit |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2026 | 0 | £0.00 | £0.00 | £0.00 | £0.00 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 67.8 | 0 of 63 |
| 2027 | 0 | £0.00 | £0.00 | £0.00 | £0.00 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 67.9 | 0 of 66 |
| 2028 | 0 | £0.00 | £0.00 | £0.00 | £0.00 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 67.2 | 0 of 67 |
| 2029 | 0 | £0.00 | £0.00 | £0.00 | £0.00 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 67.6 | 0 of 68 |
| 2030 | 0 | £0.00 | £0.00 | £0.00 | £0.00 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 67.3 | 0 of 68 |
| 2031 | 0 | £0.00 | £0.00 | £0.00 | £0.00 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 67.8 | 0 of 68 |
| 2032 | 0 | £0.00 | £0.00 | £0.00 | £0.00 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 68.1 | 0 of 68 |
| 2033 | 0 | £0.00 | £0.00 | £0.00 | £0.00 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 68.2 | 0 of 69 |
| 2034 | 0 | £0.00 | £0.00 | £0.00 | £0.00 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 68.3 | 0 of 67 |
| 2035 | 0 | £0.00 | £0.00 | £0.00 | £0.00 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 68.5 | 0 of 67 |

## As found, kept up

| Year | Jobs | Full price | Paid | Parish | Businesses | Outside | Waited | Parish rent in | Homes | Not decent | Damp | Cold | Wellbeing | Housing hit |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2026 | 11 | £78864.50 | £6066.51 | £6066.51 | £0.00 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 67.8 | 0 of 63 |
| 2027 | 7 | £74083.85 | £5698.76 | £4215.88 | £1482.88 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 67.8 | 0 of 66 |
| 2028 | 2 | £10000.00 | £769.23 | £769.23 | £0.00 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 67.1 | 0 of 67 |
| 2029 | 3 | £23032.25 | £1771.71 | £1183.62 | £588.09 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 67.6 | 0 of 68 |
| 2030 | 6 | £45019.33 | £3463.03 | £3463.03 | £0.00 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 67.5 | 0 of 68 |
| 2031 | 8 | £72574.17 | £5582.63 | £5582.63 | £0.00 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 67.7 | 0 of 68 |
| 2032 | 5 | £46219.34 | £3555.34 | £3555.34 | £0.00 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 68.0 | 0 of 68 |
| 2033 | 9 | £77193.54 | £5937.97 | £5937.97 | £0.00 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 68.1 | 0 of 69 |
| 2034 | 5 | £59612.90 | £4585.62 | £4585.62 | £0.00 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 68.1 | 0 of 67 |
| 2035 | 5 | £47858.04 | £3681.39 | £3681.39 | £0.00 | £0.00 | 1 | £13240.00 | 25 | 0 | 0 | 0 | 68.4 | 0 of 67 |

## As found, the parish paying for no repairs in years 1 to 4

| Year | Jobs | Full price | Paid | Parish | Businesses | Outside | Waited | Parish rent in | Homes | Not decent | Damp | Cold | Wellbeing | Housing hit |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2026 | 0 | £0.00 | £0.00 | £0.00 | £0.00 | £0.00 | 11 | £13240.00 | 25 | 8 | 0 | 0 | 67.8 | 0 of 63 |
| 2027 | 1 | £19277.41 | £1482.88 | £0.00 | £1482.88 | £0.00 | 6 | £13240.00 | 25 | 11 | 2 | 5 | 62.4 | 25 of 66 |
| 2028 | 0 | £0.00 | £0.00 | £0.00 | £0.00 | £0.00 | 2 | £13240.00 | 25 | 12 | 4 | 7 | 59.2 | 32 of 67 |
| 2029 | 1 | £7645.16 | £588.09 | £0.00 | £588.09 | £0.00 | 2 | £13240.00 | 25 | 13 | 4 | 8 | 59.5 | 33 of 68 |
| 2030 | 27 | £204077.36 | £15698.27 | £15698.27 | £0.00 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 67.5 | 0 of 68 |
| 2031 | 8 | £72574.17 | £5582.63 | £5582.63 | £0.00 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 67.7 | 0 of 68 |
| 2032 | 5 | £46219.34 | £3555.34 | £3555.34 | £0.00 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 67.9 | 0 of 68 |
| 2033 | 9 | £77193.54 | £5937.97 | £5937.97 | £0.00 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 68.0 | 0 of 69 |
| 2034 | 5 | £59612.90 | £4585.62 | £4585.62 | £0.00 | £0.00 | 0 | £13240.00 | 25 | 0 | 0 | 0 | 68.1 | 0 of 67 |
| 2035 | 5 | £47858.04 | £3681.39 | £3681.39 | £0.00 | £0.00 | 1 | £13240.00 | 25 | 0 | 0 | 0 | 68.4 | 0 of 67 |

## Records as the panels show them

### Cottage 11

```
Standing before the records began: a Cotswold cottage (limestone walls, stone slate roof)
Condition: fair. Next due: bathroom in 2041. 23% of its fabric (by value) as first surveyed
Kept up by the parish; £4,071.96 spent so far
Parts (years old / expected life): walls 4/69, roof 8/49, windows and doors 8/46, boiler 8/15, wiring 19/34, kitchen 2/31, bathroom 40/45
Not listed (its age is not on record)
History:
  Spring 2026: standing when the records began: surveyed as found
  Autumn 2027: new boiler (a £3000.00 job; £230.77 from the parish)
  Winter 2027: new windows and doors (a £11612.90 job; £893.30 from the parish)
  Winter 2027: new roof (a £18580.64 job; £1429.28 from the parish)
  Autumn 2031: walls repointed and repaired (a £7741.93 job; £595.53 from the parish)
  Autumn 2033: new kitchen (a £12000.00 job; £923.08 from the parish)
```

### Village school 1

```
Standing before the records began: a village school in the board-school manner (brick with stone dressings, slate roof)
Condition: good. Next due: boiler in 2043. 93% of its fabric (by value) as first surveyed
Kept up by the parish; £952.85 spent so far
Parts (years old / expected life): walls 40/83, roof 15/49, windows and doors 11/45, boiler 6/14, wiring 23/32
Not listed (its age is not on record)
History:
  Spring 2026: standing when the records began: surveyed as found
  Summer 2029: new boiler (a £12387.09 job; £952.85 from the parish)
```

### Village shop 1

```
Standing before the records began: a village shop with a flat over (limestone walls, stone slate roof)
Condition: fair. Next due: kitchen in 2038. 77% of its fabric (by value) as first surveyed
Kept up by Village shop 1; £2,070.97 spent so far
Parts (years old / expected life): walls 21/68, roof 14/34, windows and doors 18/28, boiler 6/14, wiring 8/34, kitchen 27/30, bathroom 16/42
Not listed (its age is not on record)
History:
  Spring 2026: standing when the records began: surveyed as found
  Winter 2027: rewired (a £19277.41 job; £1482.88 from Village shop 1)
  Autumn 2029: new boiler (a £7645.16 job; £588.09 from Village shop 1)
```

### Cottage 11 at the end of 2029, after 4 years of no parish repairs

```
Standing before the records began: a Cotswold cottage (limestone walls, stone slate roof)
Condition: failing (roof, windows and doors, boiler); damp; no heating. Next due: walls in 2031. 100% of its fabric (by value) as first surveyed
Kept up by the parish; £0 spent so far
Parts (years old / expected life): walls 89/91, roof 58/57, windows and doors 42/40, boiler 19/17, wiring 13/34, kitchen 27/31, bathroom 34/45
Not listed (its age is not on record)
History:
  Spring 2026: standing when the records began: surveyed as found
  Autumn 2027: boiler past its life: waiting: the parish is paying for no repairs
  Winter 2027: windows and doors past their life: waiting: the parish is paying for no repairs
  Winter 2027: roof past its life: waiting: the parish is paying for no repairs
```

### Cottage 11 at the end of 2035, the parish paying again

```
Standing before the records began: a Cotswold cottage (limestone walls, stone slate roof)
Condition: fair. Next due: bathroom in 2041. 23% of its fabric (by value) as first surveyed
Kept up by the parish; £4,071.96 spent so far
Parts (years old / expected life): walls 4/69, roof 5/49, windows and doors 5/46, boiler 5/15, wiring 19/34, kitchen 2/31, bathroom 40/45
Not listed (its age is not on record)
History:
  Spring 2026: standing when the records began: surveyed as found
  Autumn 2027: boiler past its life: waiting: the parish is paying for no repairs
  Winter 2027: windows and doors past their life: waiting: the parish is paying for no repairs
  Winter 2027: roof past its life: waiting: the parish is paying for no repairs
  Spring 2030: new boiler after waiting 2 years (a £3000.00 job; £230.77 from the parish)
  Spring 2030: new windows and doors after waiting 2 years (a £11612.90 job; £893.30 from the parish)
  Spring 2030: new roof after waiting 2 years (a £18580.64 job; £1429.28 from the parish)
  Autumn 2031: walls repointed and repaired (a £7741.93 job; £595.53 from the parish)
  Autumn 2033: new kitchen (a £12000.00 job; £923.08 from the parish)
```

### A flooded home at Brookside

```
Standing before the records began: a Cotswold cottage (limestone walls, stone slate roof)
Condition: fair. Next due: roof in year 6. 68% of its fabric (by value) as first surveyed
Kept up by the parish; £0 spent so far
Parts (years old / expected life): walls 58/86, roof 44/49, windows and doors 2/37, boiler 3/14, wiring 0/29, kitchen 0/30, bathroom 5/39
Not listed (its age is not on record)
History:
  Spring, year 1: standing when the records began: surveyed as found
  Spring, year 1: Cottage 1 flooded, 45 cm over the floor
  Autumn, year 1: flood repairs finished: new kitchen and wiring (a £21638.70 job; the insurer)
```

## Not in this run

- Builders are not people yet: a job is done the night it is paid for. The trades, their vans and time on site come with the construction crews.
- Only homes feel their condition. A shop or school with a failing roof stays open; shutting unsafe buildings comes with the restoration workflow.
- No routine maintenance (servicing, gutters, redecorating) is charged: only parts replaced at the end of their lives, the landlord's capitalised major repairs.
- Listing is shown, not done: a building under 30 years old is not normally considered (DCMS, 2018), and the oldest here is 10. Designation, ruins and restoration (inspect, plan, stabilise, repair, reopen) and visitors (T-10) are part 2.
- A building put up while records are off is surveyed as found when they are turned on.
- Styles are placeholder wording until the art.

State hash (as found, kept up, year 10): 741d90ea456de749.
