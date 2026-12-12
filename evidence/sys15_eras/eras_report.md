# Section 27: calendar years, eras and money of the day (s27-calendar-eras v1)

Build: ec_headless 0.1.0 (37a6c03, release, linux x86_64). Wall time: 1.07s.

Heritage part 2 (SYS-15 schema, G1 decision 1). A world can be given a calendar: villager year 1 becomes a year of the common era, each year falls in one of the PRD's eras, every definition carries the first year it existed, and prices read in the money of the year by the ONS consumer prices index while the books stay in 2026 pence. Run it: `cargo run --release -p ec_headless -- eras`.

## Checks: 13 of 13

- **PASS** The PRD's eras, in order, each with where its dates come from: Norman from 1066, later medieval from 1154, Tudor from 1485, Stuart from 1603, Georgian from 1714, Victorian from 1837, Edwardian from 1901, First World War from 1914, interwar from 1918, Second World War from 1939, post-war from 1945, contemporary from 1979; 14 sample years each in the right era
- **PASS** Every definition carries era metadata, and every command that builds or switches something on names one: 46 definitions (13 buildings, 33 roads, signs, crossings, crops, stock, services and institutions), ids unique, first years 1066 to 2016; 32 commands of every kind each name a tagged definition
- **PASS** A village can start in historical mode no earlier than the newest institution it runs on: 12 institutions the village runs on; the newest began in 2016: new State Pension, National Living Wage, Flood Re; relaxed (creative) mode from 1988, the first year with prices
- **PASS** Prices follow the ONS consumer prices index from 1988; 2026 prices are unchanged and later years keep them: 39 annual values, 1988 49.6 to 2026 142.3 (January to October), never falling; £1.00 in 1988 buys what £2.87 buys in 2026; the £3.00 bus fare reads £1.42 in 1995 and the £5.20 shop price £3.68 in 2016; any price in 2026 or 2040 reads as it is
- **PASS** With no calendar nothing changes: older worlds keep their dates and 2026 pounds, and save no calendar: dates read "Spring, year 1", the £5.20 price reads £5.20, no calendar lines, no calendar chunk in the save
- **PASS** A 2026 calendar changes nothing anyone does: the village with a 2026 calendar and without one, after 29 days: taken out the calendar and its one command, the saves hash the same (dbcae248b73ddb89)
- **PASS** Dates read as calendar years: a new villager year is a new year: day 1 "Spring 2026", day 29 "Spring 2027", a time "Spring day 1, 2027, 10:30", the village panel "Spring 2027 (day 2 of 28)", a year "2027"
- **PASS** Started in 1995 (relaxed), prices read in 1995 money and the panel says it is a creative choice: the shop's price £5.20 in the books reads £2.46; panel: Spring 1995 (contemporary era); prices in 1995 money | Relaxed calendar: today's buildings and institutions in 1995, a creative choice, not history | £1.00 in 1995 buys what £2.12 buys in 2026 (ONS consumer prices index)
- **PASS** The books are kept in 2026 pence whatever the year: the 1995 village does exactly what the village with no calendar does: after 29 days every resident's place, job and household, every household's money and food and the shop's till and price are the same (392bce71a88f19f0)
- **PASS** Started in 2016, the prices people read rise with the index each year and reach 2026 money in 2026: 12 villager years, 2016 to 2027; each year the shop's price reads its books price times that year's index over 2026's (2016 £3.68, 2017 £3.89, 2018 £4.10, 2019 £4.69, 2020 £4.87, 2021 £5.00, 2022 £5.45, 2023 £6.02, 2024 £6.35, 2025 £6.76, 2026 £6.95, 2027 £6.95); in 2026 and 2027 the reading is the books price
- **PASS** The calendar is set once, and historical mode keeps to the years the village's institutions existed: historical, 2010: refused: In historical mode it can be no earlier than 2016: the village runs on new State Pension, National Living Wage and Flood Re, which began then. Relaxed mode allows 2010 as a creative choice; relaxed, 1980: refused: A village can start no earlier than 1988: prices before that need a historical price series the game does not have yet; historical, 2030: refused: A village can start no later than 2026: prices after that are not known; set to 2020, then 2021: refused: The calendar is set: this village's first year was 2020. Changing it would re-date its history; set to 2020, then era locked: accepted: Era locked at 2020; 1995 relaxed, then historical: refused: In historical mode it can be no earlier than 2016: the village runs on new State Pension, National Living Wage and Flood Re, which began then. Relaxed mode allows 1995 as a creative choice
- **PASS** Nothing is built before its time in historical mode; relaxed mode allows it: In a test year of 1940: zebra crossing: refused (zebra crossing: not until 1951 (zebra crossings came in on 31 October 1951); it is 1940, Second World War era); signal crossing: refused (signal crossing: not until 1969 (the pelican crossing came in 1969); it is 1940, Second World War era); Give Way sign: refused (Give Way: not until 1965 (the Worboys signs of the Traffic Signs Regulations 1964, in force on 1 January 1965); it is 1940, Second World War era); GP surgery (preview): Doctors' surgery: not until 1948 (an NHS GP surgery: the NHS began on 5 July 1948); it is 1940, Second World War era; zebra crossing, relaxed: built; traffic lights: built
- **PASS** Deterministic, the same through a save half way, and the calendar is saved: the 2016 village to 2027 twice from scratch, and once saved and loaded in 2021: 745506e4ff95c01a each time; the calendar chunk loads back as saved

## The eras

| Era | From | Source |
|---|---|---|
| Norman | 1066 | the Norman kings, William I to Stephen (1066 to 1154) |
| later medieval | 1154 | Henry II to Bosworth (1154 to 1485) |
| Tudor | 1485 | Historic England periods list (FISH chronology) |
| Stuart | 1603 | Historic England periods list (FISH chronology) |
| Georgian | 1714 | Historic England periods list: Hanoverian, 1714 to 1837 |
| Victorian | 1837 | Historic England periods list (FISH chronology) |
| Edwardian | 1901 | Edward VII's reign from 1901, run on to the First World War |
| First World War | 1914 | Historic England periods list (FISH chronology) |
| interwar | 1918 | Historic England periods list: interwar, 1919 to 1939 |
| Second World War | 1939 | Historic England periods list (FISH chronology) |
| post-war | 1945 | the post-war consensus, 1945 to 1979 |
| contemporary | 1979 | after the post-war consensus (1979 on) |

## Definitions and the first year of each

| Id | Name | From | Runs the village | Why |
|---|---|---|---|---|
| `ec.cottage` | Cottage | 1066 |  | village cottages, from the Middle Ages |
| `ec.terrace_pair` | Terrace pair | 1700 |  | terraced houses spread from the late 1600s (provisional) |
| `ec.shop_with_flat` | Village shop | 1154 |  | medieval shops had living rooms over them |
| `ec.pub` | Pub | 1154 |  | alehouses and inns, from the Middle Ages |
| `ec.workshop` | Joiner's workshop | 1066 |  | craft workshops, from the Middle Ages |
| `ec.school` | Village school | 1870 |  | a school place for every child: the Elementary Education Act 1870 |
| `ec.flats_block` | Block of flats | 1864 |  | blocks of flats: Peabody's first, Spitalfields, 1864 |
| `ec.shop_with_flats` | Corner shop | 1864 |  | shops under flats, from the Victorian blocks of the 1860s (provisional) |
| `ec.yard` | Carrier's yard | 1066 |  | carriers' and service yards |
| `ec.bus_stop` | Bus stop | 1919 |  | country motor buses spread after the First World War (provisional) |
| `ec.farmyard` | Farmyard | 1066 |  | farmyards |
| `ec.surgery` | Doctors' surgery | 1948 |  | an NHS GP surgery: the NHS began on 5 July 1948 |
| `ec.church` | Parish church | 1066 |  | parish churches stood before 1066 |
| `road.street` | street | 1066 |  | streets and lanes |
| `flood.wall` | flood wall | 1066 |  | walls against the water |
| `flood.bank` | flood bank | 1066 |  | earth banks against floods (the Commissions of Sewers kept them from 1427) |
| `flood.guards` | flood guards | 2003 |  | door guards and airbrick covers to a tested standard (BSI PAS 1188, 2003) |
| `road.footpath` | footpath | 1066 |  | paths on foot |
| `road.service_lane` | service lane | 1066 |  | back lanes |
| `road.yard` | yard surface | 1066 |  | yards |
| `road.temporary_access` | temporary service access | 1066 |  | a way laid for works |
| `road.stair` | stair | 1066 |  | stairs |
| `sign.none` | priority (no sign) | 1066 |  | priority by custom |
| `sign.give_way` | Give Way | 1965 |  | the Worboys signs of the Traffic Signs Regulations 1964, in force on 1 January 1965 |
| `sign.stop` | Stop | 1965 |  | the octagonal STOP sign came with the Worboys signs in 1965 (HALT signs before) |
| `crossing.unmarked` | unmarked crossing | 1066 |  | crossing where there are no markings |
| `crossing.zebra` | zebra crossing | 1951 |  | zebra crossings came in on 31 October 1951 |
| `crossing.signal` | signal crossing | 1969 |  | the pelican crossing came in 1969 |
| `junction.lights` | traffic lights | 1927 |  | the first automatic traffic signals in Britain, Wolverhampton, 1927 |
| `crop.winter_wheat` | winter wheat | 1066 |  | wheat has been grown in England since long before 1066 |
| `land.grass` | grazing grass | 1066 |  | grazing |
| `stock.sheep` | sheep | 1066 |  | sheep have been kept since long before 1066 |
| `vehicle.car` | private car | 1896 |  | the Locomotives on Highways Act 1896 let cars use the roads |
| `vehicle.bus` | county bus | 1919 |  | country motor buses spread after the First World War (provisional) |
| `service.gp` | NHS GP surgery | 1948 | yes | the NHS began on 5 July 1948 |
| `service.emergency` | ambulance, police car, recovery and animal rescue | 1948 | yes | NHS ambulance services from 5 July 1948 |
| `inst.council_tax` | council tax | 1993 | yes | council tax from 1 April 1993 |
| `inst.business_rates` | business rates | 1990 | yes | the uniform business rate from 1 April 1990 |
| `inst.state_pension` | new State Pension | 2016 | yes | the new State Pension from 6 April 2016 (its weekly rate is the game's pension) |
| `inst.national_living_wage` | National Living Wage | 2016 | yes | the National Living Wage from 1 April 2016 (the game's wages) |
| `inst.flood_re` | Flood Re | 2016 | yes | Flood Re, which sets a home's flood excess, from 4 April 2016 |
| `inst.funeral_payment` | Funeral Expenses Payment | 1988 | yes | Social Fund funeral payments from April 1988 |
| `inst.cremation` | cremation | 1885 | yes | the first legal cremation in Britain, at Woking, 26 March 1885 |
| `inst.parish_church` | parish and diocese | 1066 | yes | the parish system predates 1066 |
| `inst.school_places` | a school place for every child | 1870 | yes | the Elementary Education Act 1870 |
| `inst.towns_jobs` | work and shops in the towns | 1066 | yes | market towns |

## The 2016 village, year by year

Noon on the first day of each villager year. The books keep the shop's price in 2026 pence; the panel shows it in the money of the year.

| Date | Era | CPI (2015=100) | Price in the books | Price shown |
|---|---|---|---|---|
| Spring 2016 | contemporary | 100.7 | £5.20 | £3.68 |
| Spring 2017 | contemporary | 103.4 | £5.35 | £3.89 |
| Spring 2018 | contemporary | 105.9 | £5.51 | £4.10 |
| Spring 2019 | contemporary | 107.8 | £6.19 | £4.69 |
| Spring 2020 | contemporary | 108.7 | £6.37 | £4.87 |
| Spring 2021 | contemporary | 111.6 | £6.37 | £5.00 |
| Spring 2022 | contemporary | 121.7 | £6.37 | £5.45 |
| Spring 2023 | contemporary | 130.5 | £6.56 | £6.02 |
| Spring 2024 | contemporary | 133.9 | £6.75 | £6.35 |
| Spring 2025 | contemporary | 138.4 | £6.95 | £6.76 |
| Spring 2026 | contemporary | 142.3 | £6.95 | £6.95 |
| Spring 2027 | contemporary | 142.3 | £6.95 | £6.95 |

## The 1995 village's calendar panel

> Spring 1995 (contemporary era); prices in 1995 money
>
> Relaxed calendar: today's buildings and institutions in 1995, a creative choice, not history
>
> £1.00 in 1995 buys what £2.12 buys in 2026 (ONS consumer prices index)
>

## Setting the calendar

- historical, 2010: refused: In historical mode it can be no earlier than 2016: the village runs on new State Pension, National Living Wage and Flood Re, which began then. Relaxed mode allows 2010 as a creative choice
- relaxed, 1980: refused: A village can start no earlier than 1988: prices before that need a historical price series the game does not have yet
- historical, 2030: refused: A village can start no later than 2026: prices after that are not known
- set to 2020, then 2021: refused: The calendar is set: this village's first year was 2020. Changing it would re-date its history
- set to 2020, then era locked: accepted: Era locked at 2020
- 1995 relaxed, then historical: refused: In historical mode it can be no earlier than 2016: the village runs on new State Pension, National Living Wage and Flood Re, which began then. Relaxed mode allows 1995 as a creative choice

State hash of the 2016 village in 2027: `745506e4ff95c01a`.

## Limits

- One index for everything: wages, rents, fares and prices all move with the consumer prices index, so a 2016 wage buys what a 2026 wage buys. Real wages, house prices and the relative prices of an era come with historical content.
- Savings keep their value: the books are in 2026 pence, so money held from year to year never loses value to inflation.
- No prices before 1988 (the ONS consumer prices index starts then), so no earlier start, and no pounds, shillings and pence yet.
- Every building and institution is today's, even in a relaxed 1995 village; the panel says so.
- Era lock holds what can be built at the year it was locked; with today's content nothing new has arrived since 2016, so it does not change anything yet.
