# G2 ten-year soak (g2-ten-year-soak v1)

Build: ec_headless 0.1.0 (aab547a, release, linux x86_64). Wall time: 132.84s.

G2 exit evidence: "Ten-year soak, scale and fidelity evidence, behavioral T-28, and successful blank start, shared service and small-hamlet recovery fixtures (T-08/T-19)." T-28 at G2: "verifies reconciled transfers and ledger, consistent time and access, and recovery after interruption." Two villages, Brookside and Thornley two kilometres west, with every G2 system on, run for ten villager years (28 game days each) with nobody touching them. Run it: `cargo run --release -p ec_headless -- soak`.

## Checks: 19 of 19

- **PASS** setup: both villages, the lane, the shared school and fire station, the railway and the spring flock built with nothing refused: 74 commands per seed accepted
- **PASS** 3 seeds each ran 10 villager years: 0xec370001: 10 years in 39.7 s; 0xec370002: 10 years in 34.6 s; 0xec370003: 10 years in 36.1 s
- **PASS** every home stays lived in and both villages keep their people: 0xec370001: Brookside 104 -> 118, Thornley 93 -> 100 people; households 74..74 of 74 homes; 0xec370002: Brookside 94 -> 112, Thornley 87 -> 94 people; households 73..74 of 74 homes; 0xec370003: Brookside 96 -> 110, Thornley 83 -> 87 people; households 74..74 of 74 homes
- **PASS** every hour: nobody on the move for more than 5 hours (12 with a handcart): 0 of 4066872 looks
- **PASS** every hour: nobody away from home for more than 36 hours, outside hospital: 0 found
- **PASS** every hour: everyone counted in the district they are in (250 m districts, T-28): 0 wrong of 4066872
- **PASS** every week: no invariant broken (people, stock, money, places): 120 weekly checks
- **PASS** every year: the save loads back to the same world: 0xec370001: 10 of 10 years, save 12.6 MB at the end; 0xec370002: 10 of 10 years, save 12.0 MB at the end; 0xec370003: 10 of 10 years, save 11.9 MB at the end
- **PASS** interrupted halfway: year 7's save, loaded and run on, ends in the same world: from Day 169 00:00:00 to Day 309 00:00:00: 19910671511cf9aa, uninterrupted 19910671511cf9aa
- **PASS** the districts change nothing: a twin without them ends in the same world: 086e46daed5f5ef2 and 086e46daed5f5ef2 (state hash without the districts' own bookkeeping)
- **PASS** a crash while saving leaves the last good save: the halfway world saved to disk: yes; a crash left a half-written temp file (6280961 bytes): yes; the last good save still loads, to the same world: yes; the half-written file does not load: yes; the next save goes through over it and loads: yes; and the one before is kept as .bak: yes; no temp file left behind: yes
- **PASS** deaths match the life table: 37 deaths against 41.716 expected from the residents' ages (within two standard deviations)
- **PASS** births match England and Wales's fertility since 2016: 64 births in 3009 person-years aged 15-44: 70.714 expected at 1.41 children per woman, 90.775 at 1.81 (implied rate 1.27)
- **PASS** unemployment averages within 1-10% after the first year (ONS 4.6%): 0xec370001: 3.5%; 0xec370002: 4.6%; 0xec370003: 3.6%
- **PASS** each village under 2 hungry person-days per 1,000 (UK: 5% of households went a whole day without food in a month): 0xec370001: Brookside 0.38, Thornley 1.16; 0xec370002: Brookside 0.06, Thornley 0.42; 0xec370003: Brookside 0.50, Thornley 0.32
- **PASS** each council's ordinary income covers its ordinary bills every year: 0xec370001: Brookside Parish Council worst year £9,663.90, Thornley Parish Council worst year £3,601.08; 0xec370002: Brookside Parish Council worst year £12,129.09, Thornley Parish Council worst year £534.75; 0xec370003: Brookside Parish Council worst year £7,999.16, Thornley Parish Council worst year £2,750.28
- **PASS** wheat yields sit in Defra's range: 30 field-years, mean 8.15 t/ha (7-9), lowest 7.22, highest 8.50
- **PASS** the villages trade: wages, shopping, carriage and the shared school's places are paid between them every run: 0xec370001: 10728 payments, £321,782.22; 0xec370002: 10134 payments, £223,546.42; 0xec370003: 10160 payments, £212,033.67
- **PASS** speed: no villager year takes more than 15 s with the hourly checks: slowest 4.1 s; about 218 people

## How it was set up (seed 0xec370001)

- public works: public works: Management; the parish pays, or the work waits; county start-up grant £3,000,000; parish account £3,000,000
- newcomers paused: no new households for now
- Thornley founded: Thornley is founded, with its own parish council (county start-up grant £3,000,000): new buildings and roads nearer its centre than any other village's belong to it
- Brookside named: the first village is now called Brookside
- lane: built Road 13: 295 m; public works £238,655 from Brookside Parish Council (now £2,761,345)
- lane: built Road 14: 295 m; public works £238,655 from Brookside Parish Council (now £2,522,690)
- lane: built Road 15: 295 m; public works £238,655 from Brookside Parish Council (now £2,284,035)
- lane: built Road 16: 295 m; public works £238,655 from Thornley Parish Council (now £2,761,345)
- lane: built Road 17: 295 m; public works £238,655 from Thornley Parish Council (now £2,522,690)
- lane: built Road 18: 295 m; public works £238,655 from Thornley Parish Council (now £2,284,035)
- lane: built Road 19: 100 m; public works £80,900 from Thornley Parish Council (now £2,203,135)
- Thornley street: built Road 20: 150 m; public works £121,350 from Thornley Parish Council (now £2,081,785)
- Thornley street: built Road 21: 150 m; public works £121,350 from Thornley Parish Council (now £1,960,435)
- Thornley home: ec.cottage
- Thornley home: ec.terrace_pair
- Thornley home: ec.terrace_pair
- Thornley home: ec.cottage
- Thornley home: ec.terrace_pair
- Thornley home: ec.terrace_pair
- Thornley home: ec.cottage
- Thornley home: ec.terrace_pair
- Thornley home: ec.terrace_pair
- Thornley home: ec.cottage
- Thornley home: ec.terrace_pair
- Thornley home: ec.terrace_pair
- Thornley home: ec.cottage
- Thornley home: ec.terrace_pair
- Thornley home: ec.terrace_pair
- Thornley home: ec.cottage
- Thornley home: ec.terrace_pair
- Thornley home: ec.terrace_pair
- Thornley home: ec.cottage
- Thornley home: ec.terrace_pair
- Thornley shop: the shop
- Thornley shop's service lane: built Service lane 7: 24 m; Village shop 3 goods-in can now take deliveries; public works £8,736 from Thornley Parish Council (now £2,351,827.48)
- Thornley shop's service lane: built Service lane 8: 18 m; public works £6,552 from Thornley Parish Council (now £2,345,275.48)
- second carrier's yard: built
- Thornley bus stop: bus stop
- Brookside bus stop: bus stop
- weather: The weather is on: Overcast, 6.6°C, wind 21 km/h; ground moist
- winter roads: Winter roads are on: ice and snow slow people down and deep snow closes roads; the roads are dry now
- regional economy: the regional economy is on: households move in on their own while the region wants homes, with their own savings and cars; work in the towns is found at the usual rate; newcomers welcome, up to 4294967295 households
- building condition: Building records kept: 51 buildings surveyed as found
- healthcare: People now see a GP when they need to
- 999 calls: Villagers can now be taken ill and call 999; the county's ambulances answer
- fires: Homes can now catch fire; the county's fire engine (and any village station) answers
- funerals: Those who die now have a funeral, and a grave if they are buried
- collision harm: People and dogs can now be hurt in collisions; the county's ambulance, police and animal rescue answer 999 calls
- Brookside first responders: Brookside First Responders set up by Brookside Parish Council: 4 volunteers, kit £3507.02 each
- Thornley first responders: Thornley First Responders set up by Thornley Parish Council: 0 volunteers, kit £3507.02 each
- farmyard: farmyard
- Top Field: Top Field added: 3.4 ha of arable worked from Farmyard 1, its gate onto Road 10; sowing opens in autumn (day 2)
- fire station: built
- surgery: built
- church: built
- Brookside station road: built Road 22: 205 m; public works £165,845 from Brookside Parish Council (now £447,481.92)
- Thornley station road: built Road 23: 185 m; public works £149,665 from Thornley Parish Council (now £2,180,610.48)
- Brookside station: built
- Thornley station: built
- railway: railway built: 70 m (the line is now 70 m from the main line)
- railway: railway built: 200 m (the line is now 270 m from the main line)
- railway: railway built: 140 m on a bridge (the line is now 410 m from the main line)
- railway: railway built: 560 m (the line is now 970 m from the main line); the train company starts running trains to the villages
- railway: railway built: 900 m (the line is now 1870 m from the main line)
- railway: railway built: 900 m (the line is now 2770 m from the main line)
- railway: railway built: 200 m (the line is now 2970 m from the main line)
- school shared: Village school 1 keeps 32 of its 120 places for Thornley's children; Thornley Parish Council pays Brookside Parish Council £8.81 a place a week (£281.92 a week)
- fire station shared: Fire station 1 covers Thornley Parish Council's villages from now; Thornley Parish Council pays 40% of the station's pay each week
- gritting route: 23 of 23 streets
- districts: Districts 250 m across: 3 with people in them
- newcomers: newcomers welcome, up to 74 households
- spring: Brook Piece added: 2.3 ha of arable worked from Farmyard 1, its gate onto Road 7; sowing opens in autumn (day 2)
- spring: Brook Piece put down to grass: 2.3 ha of new ley for £865.80
- spring: Farmyard 1 bought 30 shearling ewes and a ram for £7942.00, onto Brook Piece

## Seed 0xec370001: year by year

| Year | People (B / T) | Households | Births | Deaths | Moved away | Hungry days (B / T) | Seeking work | Councils' ordinary surplus | Wheat t/ha | Save | Wall |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 | 106 / 96 | 40 / 34 | 2 | 3 | 0 | 9 / 6 | 4.9% | £15,508.02 / £4,024.57 | 7.49 | 2.3 MB | 3.1 s |
| 3 | 107 / 97 | 40 / 34 | 2 | 0 | 0 | 0 / 0 | 3.2% | £12,384.10 / £5,897.20 | 8.39 | 3.4 MB | 3.2 s |
| 4 | 109 / 97 | 40 / 34 | 4 | 2 | 0 | 0 / 0 | 2.2% | £10,018.58 / £8,364.01 | 8.44 | 4.4 MB | 3.7 s |
| 5 | 112 / 96 | 40 / 34 | 2 | 3 | 0 | 0 / 10 | 1.7% | £13,745.09 / £9,380.90 | 8.50 | 5.6 MB | 3.7 s |
| 6 | 113 / 98 | 40 / 34 | 4 | 0 | 1 | 0 / 0 | 3.2% | £12,244 / £5,633.34 | 8.06 | 6.7 MB | 3.7 s |
| 7 | 113 / 101 | 40 / 34 | 4 | 1 | 0 | 3 / 4 | 3.4% | £12,363.49 / £10,537.71 | 7.35 | 7.9 MB | 3.8 s |
| 8 | 114 / 100 | 40 / 34 | 2 | 1 | 1 | 0 / 0 | 4.9% | £13,771.20 / £6,340.06 | 8.50 | 9.0 MB | 3.8 s |
| 9 | 117 / 102 | 40 / 34 | 5 | 0 | 0 | 0 / 0 | 4.0% | £10,964.60 / £7,868.57 | 7.22 | 10.2 MB | 4.1 s |
| 10 | 117 / 101 | 40 / 34 | 3 | 1 | 3 | 0 / 8 | 4.4% | £15,101.76 / £5,374.12 | 8.21 | 11.4 MB | 4.0 s |
| 11 | 118 / 100 | 40 / 34 | 1 | 0 | 1 | 0 / 4 | 4.3% | £9,663.90 / £3,601.08 | 8.20 | 12.6 MB | 3.9 s |

What happened:

- 30 births, 12 deaths, 6 moved away, 3 new households
- 12 funerals held (12 in church, 0 in the towns); 2 buried in the churchyard, 10 cremated
- 1 fires: 0 answered by the village station, 1 by the county
- 205 999 calls: 48 dealt with by phone, 94 taken to hospital, 40 admitted; first responders sent 19 times, first there 19
- 0 collisions (0 minor, 0 serious, 0 fatal)
- 186 ways closed by flood water; 0 buildings flooded
- gritting runs: Thornley Parish Council 57 (3 in snow), the parish 57 (3 in snow)
- 4486 trains ran, 162 cancelled; 9201 boardings, £46,822.91 fares; 166 took the bus instead, 4 gave up
- 10 wheat harvests; £55,825.02 of lambs sold; 578 sheep on the farm at the end
- 162822 ledger entries

Money between the villages over the ten years:

| From and to: what for | Payments | Total |
|---|---|---|
| Brookside to Thornley: moved out with a share of the savings | 3 | £29,517 |
| Brookside to Thornley: owner's investment | 2 | £15.79 |
| Brookside to Thornley: retail sale | 186 | £3,394.11 |
| Brookside to Thornley: wages | 113 | £122,580.79 |
| Thornley to Brookside: carriage | 749 | £5,992 |
| Thornley to Brookside: fire cover from Fire station | 40 | £14,759.60 |
| Thornley to Brookside: inheritance | 1 | £30,720.90 |
| Thornley to Brookside: moved in together | 2 | £34,153.11 |
| Thornley to Brookside: owner's drawings | 14 | £5,548.20 |
| Thornley to Brookside: places kept at Village school | 40 | £11,276.80 |
| Thornley to Brookside: pub round | 5960 | £26,820 |
| Thornley to Brookside: retail sale | 3618 | £37,003.92 |

Each council's books in the last year:

| Council | Ordinary income | Ordinary bills | One-off | Balance |
|---|---|---|---|---|
| Brookside Parish Council | £41,766.24 | £32,102.34 | £0 | £585,115.97 |
| Thornley Parish Council | £16,528 | £12,926.92 | £0 | £2,239,638.24 |

## Seed 0xec370002: year by year

| Year | People (B / T) | Households | Births | Deaths | Moved away | Hungry days (B / T) | Seeking work | Councils' ordinary surplus | Wheat t/ha | Save | Wall |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 | 102 / 92 | 40 / 34 | 2 | 1 | 0 | 0 / 0 | 8.7% | £12,129.09 / £13,698.64 | 8.23 | 2.1 MB | 2.8 s |
| 3 | 107 / 91 | 39 / 34 | 2 | 2 | 0 | 0 / 3 | 6.1% | £12,902.65 / £12,099.47 | 8.50 | 3.2 MB | 2.9 s |
| 4 | 109 / 90 | 40 / 34 | 0 | 1 | 0 | 0 / 4 | 4.0% | £19,300.66 / £9,868.71 | 8.37 | 4.2 MB | 3.1 s |
| 5 | 109 / 90 | 40 / 33 | 1 | 1 | 0 | 0 / 0 | 2.8% | £14,170.05 / £10,345.65 | 8.42 | 5.3 MB | 3.0 s |
| 6 | 110 / 95 | 40 / 34 | 4 | 0 | 0 | 0 / 3 | 6.2% | £17,337.34 / £534.75 | 8.38 | 6.4 MB | 3.1 s |
| 7 | 111 / 94 | 40 / 34 | 2 | 2 | 0 | 0 / 0 | 3.7% | £14,142.35 / £7,503.44 | 8.46 | 7.5 MB | 3.2 s |
| 8 | 115 / 93 | 40 / 34 | 2 | 1 | 2 | 0 / 0 | 3.9% | £15,472.33 / £10,220.23 | 8.50 | 8.5 MB | 3.4 s |
| 9 | 114 / 95 | 40 / 34 | 1 | 0 | 0 | 0 / 0 | 5.6% | £14,779.44 / £9,550.91 | 7.82 | 9.7 MB | 3.3 s |
| 10 | 112 / 96 | 40 / 34 | 1 | 1 | 1 | 2 / 0 | 4.4% | £15,692.18 / £12,014.12 | 8.38 | 10.8 MB | 3.6 s |
| 11 | 112 / 94 | 40 / 34 | 2 | 3 | 1 | 0 / 1 | 4.7% | £15,948.41 / £12,730.09 | 7.65 | 12.0 MB | 3.7 s |

What happened:

- 17 births, 13 deaths, 4 moved away, 3 new households
- 13 funerals held (13 in church, 0 in the towns); 2 buried in the churchyard, 11 cremated
- 1 fires: 0 answered by the village station, 1 by the county
- 196 999 calls: 44 dealt with by phone, 89 taken to hospital, 42 admitted; first responders sent 18 times, first there 18
- 0 collisions (0 minor, 0 serious, 0 fatal)
- 93 ways closed by flood water; 0 buildings flooded
- gritting runs: Thornley Parish Council 70 (4 in snow), the parish 70 (4 in snow)
- 4494 trains ran, 154 cancelled; 6788 boardings, £34,530.56 fares; 87 took the bus instead, 2 gave up
- 10 wheat harvests; £56,755.78 of lambs sold; 575 sheep on the farm at the end
- 153217 ledger entries

Money between the villages over the ten years:

| From and to: what for | Payments | Total |
|---|---|---|
| Brookside to Thornley: moved out with a share of the savings | 3 | £44,806.41 |
| Brookside to Thornley: owner's drawings | 20 | £13,477 |
| Brookside to Thornley: owner's investment | 2 | £30 |
| Brookside to Thornley: retail sale | 233 | £5,125.60 |
| Brookside to Thornley: wages | 4 | £1,224.41 |
| Thornley to Brookside: carriage | 729 | £5,832 |
| Thornley to Brookside: fire cover from Fire station | 40 | £3,689.60 |
| Thornley to Brookside: moved in together | 3 | £52,610.86 |
| Thornley to Brookside: moved out with a share of the savings | 2 | £8,450.28 |
| Thornley to Brookside: owner's drawings | 8 | £2,067.57 |
| Thornley to Brookside: places kept at Village school | 40 | £11,276.80 |
| Thornley to Brookside: pub round | 5664 | £25,488 |
| Thornley to Brookside: retail sale | 3353 | £32,651.43 |
| Thornley to Brookside: wages | 33 | £16,816.46 |

Each council's books in the last year:

| Council | Ordinary income | Ordinary bills | One-off | Balance |
|---|---|---|---|---|
| Brookside Parish Council | £40,657.59 | £24,709.18 | £0 | £610,353.32 |
| Thornley Parish Council | £16,528 | £3,797.91 | £0 | £2,277,348.64 |

## Seed 0xec370003: year by year

| Year | People (B / T) | Households | Births | Deaths | Moved away | Hungry days (B / T) | Seeking work | Councils' ordinary surplus | Wheat t/ha | Save | Wall |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 | 96 / 86 | 40 / 34 | 1 | 0 | 0 | 3 / 2 | 10.1% | £15,695.77 / £2,750.28 | 7.94 | 2.1 MB | 2.7 s |
| 3 | 101 / 86 | 40 / 34 | 1 | 1 | 0 | 9 / 4 | 4.3% | £10,202.30 / £4,514.38 | 8.34 | 3.1 MB | 3.1 s |
| 4 | 105 / 88 | 40 / 34 | 4 | 1 | 0 | 1 / 0 | 4.5% | £7,999.16 / £3,118.67 | 8.14 | 4.2 MB | 3.4 s |
| 5 | 106 / 87 | 40 / 34 | 2 | 2 | 0 | 0 / 0 | 4.5% | £13,754.74 / £10,172.27 | 8.32 | 5.2 MB | 3.3 s |
| 6 | 105 / 88 | 40 / 34 | 3 | 1 | 2 | 2 / 0 | 3.0% | £12,755.82 / £8,588.14 | 8.34 | 6.3 MB | 3.3 s |
| 7 | 106 / 88 | 40 / 34 | 1 | 3 | 0 | 0 / 2 | 4.1% | £11,710.83 / £12,009.12 | 8.16 | 7.4 MB | 3.4 s |
| 8 | 108 / 90 | 40 / 34 | 2 | 1 | 1 | 0 / 0 | 2.6% | £9,804.39 / £6,324.61 | 8.22 | 8.5 MB | 3.7 s |
| 9 | 110 / 89 | 40 / 34 | 3 | 2 | 0 | 0 / 0 | 3.4% | £14,685.77 / £9,474.31 | 8.50 | 9.6 MB | 3.5 s |
| 10 | 111 / 87 | 40 / 34 | 1 | 2 | 0 | 0 / 0 | 3.3% | £11,366.51 / £10,738.49 | 8.09 | 10.8 MB | 3.7 s |
| 11 | 110 / 87 | 40 / 34 | 0 | 1 | 0 | 0 / 0 | 2.9% | £12,747.35 / £5,462.89 | 7.65 | 11.9 MB | 3.4 s |

What happened:

- 20 births, 16 deaths, 3 moved away, 5 new households
- 15 funerals held (15 in church, 0 in the towns); 3 buried in the churchyard, 12 cremated
- 0 fires: 0 answered by the village station, 0 by the county
- 227 999 calls: 41 dealt with by phone, 126 taken to hospital, 63 admitted; first responders sent 25 times, first there 25
- 0 collisions (0 minor, 0 serious, 0 fatal)
- 141 ways closed by flood water; 0 buildings flooded
- gritting runs: Thornley Parish Council 78 (8 in snow), the parish 78 (8 in snow)
- 4498 trains ran, 150 cancelled; 7139 boardings, £36,322.24 fares; 130 took the bus instead, 0 gave up
- 10 wheat harvests; £55,792.67 of lambs sold; 572 sheep on the farm at the end
- 152478 ledger entries

Money between the villages over the ten years:

| From and to: what for | Payments | Total |
|---|---|---|
| Brookside to Thornley: moved in together | 2 | £6,673.25 |
| Brookside to Thornley: moved out with a share of the savings | 4 | £18,467.15 |
| Brookside to Thornley: owner's drawings | 11 | £6,683.29 |
| Brookside to Thornley: owner's investment | 3 | £19.73 |
| Brookside to Thornley: retail sale | 308 | £4,198.13 |
| Brookside to Thornley: wages | 28 | £17,332.25 |
| Thornley to Brookside: carriage | 633 | £5,064 |
| Thornley to Brookside: fire cover from Fire station | 40 | £10,147.20 |
| Thornley to Brookside: moved in together | 1 | £37,373.24 |
| Thornley to Brookside: moved out with a share of the savings | 3 | £30,821.11 |
| Thornley to Brookside: owner's drawings | 8 | £1,729.17 |
| Thornley to Brookside: owner's investment | 1 | £276.51 |
| Thornley to Brookside: places kept at Village school | 40 | £11,276.80 |
| Thornley to Brookside: pub round | 5632 | £25,344 |
| Thornley to Brookside: retail sale | 3440 | £33,770.19 |
| Thornley to Brookside: wages | 6 | £2,857.65 |

Each council's books in the last year:

| Council | Ordinary income | Ordinary bills | One-off | Balance |
|---|---|---|---|---|
| Brookside Parish Council | £41,396.79 | £28,649.44 | £0 | £582,108.62 |
| Thornley Parish Council | £16,528 | £11,065.11 | £0 | £2,248,890.11 |

## Interruption and recovery (seed 0xec370001)

The save at the start of year 7 (Day 169 00:00:00) was loaded into a fresh world and run on to Day 309 00:00:00: state hash 19910671511cf9aa, against 19910671511cf9aa for the run that was never stopped. A twin built without districts and run the same ten years ends at 086e46daed5f5ef2 without the districts' bookkeeping, against 086e46daed5f5ef2.

The crash-safe save:

- the halfway world saved to disk: yes
- a crash left a half-written temp file (6280961 bytes): yes
- the last good save still loads, to the same world: yes
- the half-written file does not load: yes
- the next save goes through over it and loads: yes
- and the one before is kept as .bak: yes
- no temp file left behind: yes

## Found and fixed on the way (Section 37)

- **A shopkeeper in hospital still counted as serving.** Staff in hospital or in an ambulance's care no longer staff their shop, so shoppers go to one that is open.
- **Shoppers turned away from an empty or closed shop went home with nothing.** They walk on to the next shop if it is no more than 30 minutes away, open and staffed when they would get there, and what they planned next still fits; after three turn-aways in a day they go home (in the dense district a mother walked on past 30 corner shops and missed fetching her children).
- **A parent alone at home with children aged 3 to 10 never left to shop.** With nobody else free to mind them, the children come along.
- **A boy of four was left at Thornley's shop for days after his father was taken ill there.** A child stranded where their carer fell ill is fetched home at once (the household plans again straight away): by an adult already there, else one who is free, else the one who finishes work first.
- **A shop that sold out every Monday reordered only what it had sold.** What shoppers wanted from an empty shelf now counts towards the next order.
- **Thornley's council could not grit its own roads (the gritting route was the parish's only).** Each council grits its own roads at its own cost, on its own route; the save keeps when each route was last salted.
- **A carter ran rounds until nine at night while crates kept coming.** A carter back after their shift ends goes home; crates wait for the next shift.
- **Shoppers turned away from a full shop stood inside until they were due to leave, keeping it full for everyone after them.** They leave at once, try another shop within 30 minutes if there is one, or come back in half an hour (up to three tries a day).
- **A shop worker who could not pay the train fare home was left in the towns for three days.** From the towns the bus takes everyone home, as it always did at its own stop there: the fare is a return, checked on the way out.
- **A mother stranded at Thornley's shop with two children took only one home at a time, and could not leave the other: she was there for years.** Brothers and sisters in the same place are fetched together.
- **A GP who fetched the children from a relative's at half past six was given the household's shopping every day, after the shops had shut.** The shopping goes to whoever is free today, else to whoever finishes work first.
- **When one carrier's carter was in hospital, crates for two shops sat at the county road for a week while the other yard's carter had half of each day free.** A crate whose yard has no carter fit to work goes to the least busy other yard that can reach it; the first carrier passes the carriage on.
- **Run again after these fixes, T-19's hamlet lost its only carter to hospital for eleven days, and both shops ran out for six: with one yard there was no other carter to hand the crates to.** A relief carter's post opens at the yard while its carter is away. Someone looking for work takes it at their next day's planning, the owner tops up the wages from savings where the carriage does not cover them, and the post is given up when the carter is back.
- **Run again, the condition report found the flat above a shop without new wiring for a year: the shop was £61 short of the job while its owner had savings.** The owner puts in what the business is short of a repair, as they already did for a restock, if their household can spare all of it; otherwise the job waits as before.
- **Thornley's 22 to 28 children shared 12 school places for ten years, keeping parents at home and unemployment near 10%.** A set-up choice, not a game fault: the shared school now keeps 32 places (an English council must find every child a place); unemployment fell to 3-5%.

## Limits

- A shared school with fewer places than the partner village has children leaves the rest at home all day: nothing yet makes a council find them places elsewhere.
- Saves grow by about a megabyte a villager year, most of it the ledger: a city run for decades will need the old ledger folded into yearly totals.
- Children aged 3 to 10 with no school that day (weekends, no school place) only come along shopping; nobody else minds them, so a working parent at home with them stays in.
- One lane joins the villages; nothing here closes it for long.
- The twin without districts is compared without the districts' own bookkeeping (T-28), as everything else in the world must match.
- A relief carter is found only among people already looking for work in reach of the yard; with nobody looking, or an owner with no savings to pay one, the crates still wait.
