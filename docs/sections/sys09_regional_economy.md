# Section 25: the regional economy, part 1 (SYS-08, SYS-09, SYS-10; G1 decisions 5, 7, 9)

Source: the G1 decisions (Kevin, 11 December 2026: "follow all your recs"):

- 5: "Households arrive on their own at G2 once the region has housing demand; couples separating
  comes later."
- 7: "Arrivals get a spread of savings, some with a car already, when the regional economy lands."
- 9: "Villagers looking for work stay a visible pressure; revisited with regional jobs."

Status: merged as PR #27 (6c05646). Evidence: `evidence/sys09_regional_economy/regional_report.md` (15 of 15), the
save `evidence/sys09_regional_economy/regional_evening.ecsave` (day 5, 17:21, commuters coming
home) and `evidence/sys09_regional_economy_panel.png`. Tests: `crates/sim/tests/regional.rs` (9).
Run it: `cargo run --release -p ec_headless -- regional`.

## Design

A new journaled command, `SetRegionalEconomy { on }`, off by default: every older world, fixture and
save is unchanged (no `regional` chunk). A new `--blank` or `--families` game village turns it on.

1. **Households move in on their own.** Switching it on welcomes newcomers without the player
   pressing N. `N` now closes the village to newcomers (or opens it again).
2. **Housing demand.** England is short of homes, so a new home within reach of work is taken as soon
   as it is finished (at the settlement pace: one or two households every 20 game minutes, as
   before). A home that falls empty is re-let after the usual gap between tenants, 24 days in England,
   which is 44 game hours at a villager year every 28 game days. The village panel says how many homes
   are between tenants and when the next can be let.
3. **Work within reach.** Working households come only while work is within reach of the home: a free
   job in the village they can walk to, a road to the towns for a car, or a bus stop near. Otherwise
   only retired people move in, and the panel says why ("Only retired people are moving in to
   Cottage 6: no work within reach ...").
4. **Savings.** Each newcomer household brings savings drawn from the FCA's spread (below), paid in
   through the ledger ("household arrived with savings"), instead of the flat £500 of before.
5. **Cars.** Each household brings none, one or two cars by the rural spread (below), never more than
   its drivers (adults, 17 and over). A lone adult walking in with young children brings none, since
   nobody rides as a passenger yet. Each car is a real vehicle, driven in from the towns by its driver
   along the regional road (20 minutes beyond the boundary, then the village streets) and parked at
   home; the rest of the household walks in from the county boundary. The household plans its first
   day once its drivers are home. A car that is nobody's commuter car is the household's to use: an
   adult with one to hand drives it to the towns (the towns' GP, for example) rather than taking the
   bus or being told "no car, no bus" (found in review on PR #27).
6. **Moving day.** Newcomers spend the day they arrive moving in. From the next day:
   - **Most come with a job.** A newcomer who wants work moved with a job in the towns unless drawn
     among the unemployed (4.6%). They start it the day after moving in, if they can get there (a car
     free for them, the savings for one, or the bus) and nobody is left minding a young child alone.
     If not, they look for work like anyone else.
   - **Looking for work.** There is no longer a fixed number of posts in the towns (it was one per four
     village homes). Someone looking for work with a way there applies, and finds a post on a given
     day with a chance of 4.55%: 27.8% over a villager quarter, the rate at which unemployed people in
     the UK find work. A free job in the village they can walk to still comes first.
   - **A visible pressure.** The village panel counts who is looking and why: applying in the towns,
     no car and not the savings for one and no bus, minding children, or moving in today.

## Figures and sources

| What | Figure | Source |
|---|---|---|
| Gap between tenants | 24 days (44 game hours) | Goodlord rental index, England, November 2025 |
| Savings, working-age households | 10% nothing, 19% under £1,000, 28% £1,000 to £9,999, 43% £10,000 or more | FCA Financial Lives 2024 (investible assets: cash savings and investments, not pensions or property) |
| Savings, retired households | 14% under £1,000, 18% £1,000 to £9,999, 68% £10,000 or more | FCA Financial Lives 2024, aged 65 to 74 (75 and over: 9% and 74%) |
| £10,000 or more | drawn up to £50,000 | game figure (provisional) |
| Cars a household has | 8% none, 33% one, 59% two or more | Defra, Statistical Digest of Rural England, connectivity (February 2025): households in smaller rural settlements |
| Unemployed, of working people | 4.6% | ONS, July to September 2026 (reported 17 November 2026) |
| Unemployed people finding work | 27.8% a quarter | Bank of England working paper, Gomes 2009, "Labour market flows: facts from the United Kingdom" (LFS 1996 to 2007) |
| Vacancies | 2.5 unemployed people per vacancy | ONS, Vacancies and jobs, December 2025 (context: no fixed cap on posts) |

## Results

`ec_headless regional`: 15 of 15 checks. A new village of 24 cottages, a shop with a flat, a carrier's
yard and a school, with only the build and "regional economy on" submitted, runs one villager year
minute by minute:

- 26 households (64 people) moved in. Every one came in at the county boundary: 33 on foot, 31
  driving their own cars in from the towns, nobody anywhere else. All 25 new homes were lived in
  within 7 hours (the settlement pace).
- A home emptied on purpose on day 3 at 09:00 was re-let 44 h 21 min later (the gap is 44 h 11 min,
  plus up to one 20-minute look).
- 31 cars came with their households; every one was parked at home within 40 minutes of setting off
  from the towns; no household brought more cars than drivers.
- £274,934 of savings came in, matching the ledger; the books reconcile.
- Of 37 newcomers who wanted work, 36 moved with a job: 30 started it the next day; 6 had no way to
  the towns (no car free for them, under £3,500 saved and no bus). Up to 30 posts in
  the towns were held at once (the old rule allowed 7 for 25 homes).
- At the end of the year 4 villagers were looking for work, with why.
- Hamlet Row (a street a car cannot reach, joined by a footpath, no work in walking distance): six
  retired households moved in, no cars, and the panel says why.
- 20,000 draws each of savings, cars and job searches match their sources within 1.5 points.
- Deterministic, and the same through a save half way.

Regression: all 20 earlier reports and their saves are unchanged with the regional economy off,
apart from wall times.

## Limits

- Nobody rides as a passenger: a household with more people than cars walks in from the boundary
  while its drivers drive, and lone parents with young children come without a car. No lifts or car
  sharing to work either, so a second worker with no car and little saved cannot get to the towns.
- Nobody loses a job in the towns yet (no redundancies or quitting), and no one moves away for work
  beyond what the lifecycle already does. Couples separating comes later (G1 decision 5).
- Commuters do not shop in the towns: in the report village one village shop runs out in the first
  week and people go hungry (the shop and carrier capacity predate this section). Section 25b adds a
  first shop on the way in and shopping in the towns on the way home (`sys09_towns_shopping.md`).
- Housing demand is the same everywhere a home is within reach of work; it does not yet depend on
  prices, rents, schools or the look of the place.
- Savings are drawn per household from figures per adult.
- Retired newcomers draw savings from the 65 to 74 figures whatever their age.

## Next (regional economy, part 2)

County and government grants for named projects (GP-040), recommended in Section 24 so a village can
pay for a school, and who owns the homes (owner-occupiers, private landlords, council homes), now that
households bring savings.
