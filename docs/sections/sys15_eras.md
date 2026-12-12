# Section 27: calendar years, eras and money of the day (heritage part 2; SYS-15 schema; G1 decision 1)

Source: G1 decision 1 (Kevin, 11 December 2026: "follow all your recs"): "Prices stay in 2026
pounds until eras exist, then scale by era." SYS-15 is Vision with its schema in Core: "maintain
historical / era metadata in every data definition now so no retrofit requires rewriting the
simulation", with four era modes (historically bounded, relaxed creative, era lock, advance
historical time) and continuity tests for "currency/price semantics and conversion".

Status: merged as PR #30 (ce40229, 12 December 2026) after two review findings fixed (the bus
stop fare and a past harvest now read in the money of their year). Evidence: `evidence/sys15_eras/eras_report.md` (13 of 13) and
`evidence/sys15_eras_1995_panel.png` (a relaxed 1995 village's panel). Tests:
`crates/sim/tests/eras.rs` (8). Run it: `cargo run --release -p ec_headless -- eras`.

## Design

A new journaled command, `SetCalendar { start_year, mode }` (journal tag `calendar`), off by
default: every older world, fixture and save is unchanged (no `calendar` chunk) and keeps
"Spring, year 1" dates. A new game village starts in 2026; `--year 2019` picks another year and
`--relaxed` allows years before 2016.

1. **Calendar years.** Villager year 1 is the start year, so a new villager year (every 28 game
   days) is a new calendar year. Dates read "Spring 2026", times "Autumn day 3, 2027, 10:30",
   graves "died 2029", the archive "died aged 81, Summer day 2, 2031". The start year is set once:
   changing it would re-date the village's history.
2. **Eras.** The PRD's twelve eras, Norman (1066) to contemporary (1979 on), with Historic England's
   periods where it has one; the year's era is on the village panel.
3. **Every definition has an era.** Each building in the catalogue carries the first year a building
   like it stood in England and why; so do the road kinds, signs, crossings, traffic lights, crops,
   stock, services and the institutions the village runs on (council tax, business rates, the new
   State Pension, the National Living Wage, Flood Re, the Funeral Expenses Payment, cremation, the
   NHS, a school place for every child). 43 definitions in all.
4. **Era modes.** Historical: nothing is built before its time ("zebra crossing: not until 1951
   (zebra crossings came in on 31 October 1951); it is 1940, Second World War era"); a village can
   start no earlier than the newest institution it runs on, which is 2016 (the new State Pension,
   the National Living Wage and Flood Re all began that April). Relaxed: anything in any year from
   1988, and the panel says plainly that it is today's village in an earlier year, a creative
   choice, not history. Era locked: what can be built stays at the year it was locked while time
   and seasons go on. Advancing historical time faster is for later.
5. **Money of the day.** The books stay in 2026 pence, so nothing anyone does changes. Every amount
   a person reads (shop prices, wages, the parish account, works quotes, flood bills, harvests) is
   in the money of the year on the calendar, by the ONS consumer prices index: the shop's £5.20
   reads £3.68 in 2016 and the £3.00 bus fare £1.42 in 1995. A record of something paid (a harvest
   sold, a flood bill, the parish's last public job) reads in the money of the year it was paid;
   running totals over several years read in this year's money. From 2026 on prices stay in 2026
   pounds (no forecast), which keeps a 2026 village exactly as it was.

## Figures and sources

| What | Figure | Source |
|---|---|---|
| Price index | CPI INDEX 00: ALL ITEMS, 2015=100, annual averages 1988 to 2025; 2026 is the January to October average (142.3) | ONS series D7BT, released 18 November 2026 |
| Eras | Tudor 1485, Stuart 1603, Georgian (Hanoverian) 1714, Victorian 1837, First World War 1914, interwar 1918, Second World War 1939 | Historic England periods list (FISH chronology) |
| Eras | Norman 1066 to 1154, later medieval to 1485, Edwardian 1901 run on to 1914, post-war 1945 to 1979, contemporary 1979 on | reigns and the post-war consensus (illustrative; historians to validate, as the PRD asks) |
| Give Way and Stop signs | 1 January 1965 | Traffic Signs Regulations 1964 (the Worboys signs) |
| Zebra crossing | 31 October 1951 | |
| Pelican (signal) crossing | 1969 | |
| Traffic lights | 1927 | first automatic signals in Britain, Wolverhampton |
| NHS GP surgery, ambulances | 5 July 1948 | |
| Council tax; business rates | 1 April 1993; 1 April 1990 | |
| New State Pension; National Living Wage; Flood Re | 6, 1 and 4 April 2016 | |
| Funeral Expenses Payment | April 1988 | Social Fund |
| Cremation | 26 March 1885 | first legal cremation in Britain, Woking |
| A school place for every child | 1870 | Elementary Education Act 1870 |
| Blocks of flats | 1864 | Peabody's first block, Spitalfields |
| Country bus, terraces, shops under flats | 1919, 1700, 1864 | game figures (provisional) |

## Results

`ec_headless eras`: 13 of 13 checks, in about a second.

- With a 2026 calendar the Section 25 village does exactly what it does without one: after 29 days,
  with the calendar and its one command taken out, the saves hash the same.
- Started in 1995 (relaxed) it also does exactly what it does with no calendar (same people, places,
  jobs, household money and food, shop till and price); only the words differ.
- Started in 2016 it runs to 2027: each year the shop's price reads its books price scaled by that
  year's index (£3.68 in 2016 to £6.95 in 2026, by way of a price the shop itself raised); in 2026 and
  2027 the reading is the books price. The same through a save made in 2021, and the same run twice.
- Setting the calendar: 2010 historical refused (naming the three 2016 institutions), 1980 refused
  (no prices before 1988), 2030 refused, re-dating refused, locking accepted, switching a 1995
  relaxed village to historical refused.
- In a test year of 1940 (put in directly; the calendar cannot start that early yet) zebra and
  signal crossings, Give Way signs and a GP surgery are refused with their years; traffic lights
  (1927) are built; relaxed mode builds the zebra.

Regression: all 20 earlier reports and their saves are unchanged, apart from wall times.

## Limits

- One index for everything: wages, rents, fares and prices all move with the consumer prices index,
  so a 2016 wage buys what a 2026 wage buys. Real wages, house prices and an era's relative prices
  come with historical content.
- Savings keep their value: the books are in 2026 pence, so money held from year to year never loses
  value to inflation.
- No prices before 1988 (the index starts then): no earlier start, and no pounds, shillings and pence
  yet.
- A relaxed village before 2016 is today's village in an earlier year; the panel says so.
- With today's content nothing new has arrived since 2016, so era lock does not change anything yet.
- Amounts typed in commands (a works grant) are in 2026 pence.

## Next

Building history and condition (SYS-14): every building's construction year, style, fabric,
condition and repairs, recorded in calendar years, as the ground for restoration (T-10, G4).
