# Section 45: water, sewers, power, gas and broadband (T-22 G2 part 1; SYS-07)

Source: T-22 (G2) and SYS-07. Until now buildings had no supply at all: nothing could break,
nobody paid a bill, and a hard winter evening was cold only if the house was in poor repair. This
section lays the five networks under every street, feeds them from the county, breaks them at the
industry's own rates, mends them with crews that come in over the county road, pays the
Guaranteed Standards when they are slow, and bills every household weekly. Part 2 of T-22 G2
(underground and surface transit with transfers) is a later section.

Status: merged as PR #48 (4c214f1) after 3 Codex findings fixed (below). Evidence: `evidence/t22_utilities/utilities_report.md` (17 of 17). Tests:
`crates/sim/tests/utilities.rs` (18); each was checked to fail when the rule it covers is taken
out. A game test checks the panels (`builder.rs`, `utilities_tests`). Run it:
`cargo run --release -p ec_headless -- utilities`.

Regression: all 41 earlier reports give the same results (only timings differ). The scale region
turns utilities on with the other new-game systems, so its hashes change; a 1k weekday takes the
same time with them (0.13 s either way, run alone).

## Design

Two new journaled commands:

- **`SetUtilities { on }`** (tag `utilities`). On in a new game (and in the scale region), off in
  every world made before this section, so nothing in them changes and no `utilities` chunk is
  saved. It cannot be switched off while a fault is being mended.
- **`BreakMain { utility, edge }`** (tag `breakmain`). Breaks a water main or power cable under a
  street on purpose, for scenarios and tests. Refused when utilities are off, for gas, sewers and
  broadband (only water mains and power cables break here), under a footpath or lane with no
  mains, and when that main is already broken.

**The networks.** Every street carries a water main, a sewer, a low-voltage cable, a gas main and
fibre. They are fed from the county at the boundary (where the county road comes in). A building
takes its supply from the nearest street to its door, along paths, yards and lanes up to 500 m; a
shop and the flat over it share one connection. A building no street links back to the boundary
has no supply. Mains stay where they are when a road is stopped up (the companies keep their rights
to apparatus under a former highway), so taking a road away cuts nobody off. Turning utilities on
adds no junctions and changes no way.

**Demand and supply.** Peak power after diversity (a home in a house 1.4 kW, in a building of
several 1.0 kW, other buildings by kind) against the county supply's rating: one 5 MW feeder, with
another added each night that peak demand passes 80% of the rating. The network has a duty to
connect, so reinforcing costs the village nothing; each reinforcement is recorded. Water a day is
136.9 litres a person plus everyone else's share; sewage is 95% of it.

**Faults.** Each night at 00:00:30 the day's faults are drawn:

- Water mains burst at 150 repairs a year per 1,000 km of main, spread by length.
- Power cables fail so that each customer sees 0.376 interruptions a year. The power network runs
  radially (each section feeds what lies beyond it, with open points between), so a fault cuts
  everything fed through it, and a fault on a section that feeds nobody cuts nobody. Water mains
  are meshed: a burst cuts the section's own buildings (valves shut either side) and any that then
  have no other way back. Where streets loop, water comes round the other way; where they branch
  like a tree (as in both reference worlds), a burst cuts everything beyond it.

A street split to take a new junction leaves its old edge as a tombstone; its mains are the two new
halves, so building a road onto a street adds only the new road's length. A stopped-up road's edges
keep their mains.

A villager year is 28 days, so these yearly rates are drawn a villager year's worth each villager
year, the same as every other yearly risk.

**Repair.** The water company is told 30 minutes after a burst (water in the street, then a call);
the power network's control room knows in 5. The crew gets going (an hour for water, 30 minutes for
power), drives the county road to the boundary, then the village roads to the fault. A crew that
cannot get in (the county road shut, or no open road to the fault) waits at the boundary, says why,
and tries again every 15 minutes. A burst is dug up with the street closed ("Water main repair",
three to six hours, one in ten eight to sixteen); a cable fault is mended at the pillar in 10 to 30
minutes without closing the street.

**Guaranteed Standards.** Counted from when the company is told. Water: £50 to a household and £100
to a business when supply is not back within 12 hours, and the same again for each further 12
hours. Power: £100 to a household and £180 to a business after 12 hours, then £45 and £40 for each
further 12 hours. Paid into the household's or business's account with its own ledger line ("water
supply guarantee", "power supply guarantee").

**What a cut does.**

- A shop, pub, post office, school, surgery or workshop without power or water shuts (no tills,
  lights, toilets or hand-washing). People are turned away at the door saying why ("Village shop 1
  is shut: no water (burst water main on Road 3)") and re-plan from there.
- Schools: the head decides at 03:59:59, before families plan (04:00 to 05:00). A school without
  power or water then stays shut all that day, even if the supply comes back before anyone would
  leave, and says so ("shut today: no power (power cable fault on Road 6) this morning"). While
  families plan, the head's call stands either way; after that, losing power shuts it until it
  comes back, as for any other place.
- A home without power for two hours or more on a heating day is cold (its boiler needs power): the
  same Housing score as a home with no working heating. A home without water for two hours or more
  takes 100 from Housing. Both count in the household's wellbeing the next day.

**Bills.** Each payday, after rent, council tax and arrears, every household pays a week of water
and sewerage, electricity, gas and broadband at this winter's prices and the regulator's typical
use for its size (one person low, two or three medium, four or more high): £41.39, £51.29 or £64.73
a week. What it cannot pay is owed, and the debt is paid first when it can be. Nobody is cut off for
debt (a water company cannot by law; energy suppliers are not modelled cutting off either). Owing
money to the companies takes 40 from the household's Money wellbeing. Bills go to the companies
outside the village (`External`).

**Inspector.** The building panel says where its supply comes from, or which fault has cut it and
where the mending has got to ("the crew waits at the boundary: the county road is shut beyond the
boundary until …"). The village panel adds the networks (buildings served, kilometres of main, power
peak against rating, water and sewage a day), each open fault, and the bills (billed, paid,
households owing, guarantee payments).

## Sources

| figure | value | source |
|---|---|---|
| Mains repairs | 150 a year per 1,000 km | Wessex Water 147.1 (2021/22), South East Water 168.6 (2025/26) |
| Power interruptions | 37.6 per 100 customers a year; 29.0 minutes lost | UK Power Networks, 2023/24, three areas weighted, exceptional events excluded |
| Water guarantee | £50 household, £100 business, per 12 h | Guaranteed Standards Scheme as amended from 2 July 2025 (Defra) |
| Power guarantee | £100 + £45 household, £180 + £40 business, per 12 h | Ofgem Guaranteed Standards, normal weather (UK Power Networks' published amounts) |
| Water and sewerage bill | £639 a year | Water UK, average household bill 2026-27, England and Wales |
| Energy prices | electricity 26.32 p/kWh + 54.83 p/day; gas 7.97 p/kWh + 29.68 p/day | Ofgem price cap, 1 October to 31 December 2026, direct debit |
| Typical use | electricity 1,600 / 2,500 / 3,800 kWh; gas 6,000 / 9,500 / 14,000 kWh | Ofgem typical domestic consumption values, 2026 |
| Broadband | £26 a month | MoneySavingExpert, June 2026 tariff survey (500 Mbps) |
| Peak demand after diversity | 1.4 kW detached, 1.0 kW small non-detached | Electricity North West EPD283 (non-electric heating) |
| Water use | 136.9 l a person a day; non-household 2,715 Ml/d against 8,283 | Environment Agency, England 2025-26 |

Design calls: when the company is told; how long crews take to get going and to mend; one 5 MW
feeder reinforced at 80%; sewage 95% of water; household size bands; the 03:59:59 school call.

## Results

`ec_headless utilities` (1.6 s) in both reference worlds:

- Village: 27 of 29 buildings need a supply and all 27 are served from 0.8 km of mains; power peak
  84 kW of 5,000; 16.0 m3 of water a day for 88 people. Dense district: 294 of 296 served from
  3.4 km; 2,169 kW; 589.1 m3 for 3,241 people.
- A burst at 09:00 on the shop's street, near where the main comes in, cuts the 24 buildings beyond
  it, shuts the shop ("no water"), turns 33 people away and cuts nobody else. The crew is told at
  09:30, is at the boundary at 10:50, digs the street up and mends it by 16:16; the shop trades
  again (26 sold after). Within 12 hours: no payments.
- With the county road shut for 24 hours the crew waits at the boundary saying why ("the county
  road is shut beyond the boundary until Wednesday 09:00"), comes in when it opens and mends it the
  next afternoon: 29 hours off, 40 payments (£4,400 to the households and businesses cut), all in
  the books.
- Saved 45 minutes into a burst and reloaded: the same world twelve hours on.
- A power cut on a winter evening with the county road shut for three hours: 20 homes cut for
  206 minutes; all 20 households cold the next morning; none in the twin.
- A school whose feeder fails at 03:30 and comes back at 04:38: no pupils at school at 11:00 (120 in
  the twin), all 120 the next school day.
- A week of bills: all 41 households billed £2,064.73, all paid, all in the books.
- Ten villager years: 1 burst (1.2 expected on 0.8 km), 12 power faults (9.3 expected); power back
  in 76 minutes on average (UK Power Networks: about 77); the one burst was a long repair (1,035
  minutes, within the 1,100 the longest repair and the crew's journey allow); nothing open at the
  end.

## Review

Codex found three things, each reproduced by a failing test first:

1. A street split to take a junction kept its old edge as a tombstone, and the mains counted it as
   well as the two new halves. The reference worlds were built that way, so their mains were five
   or six times too long (village 4.4 km, really 0.8; dense 25.5, really 3.4) and bursts came that
   much too often; the tombstones also made loops that let water come round a burst. Now a removed
   edge replaced by two later edges of the same road meeting between its ends carries no main.
2. A home no main reaches is without water and power all day, and now counts as such for cold and
   for water (it counted nothing before).
3. Two faults cutting one home at once counted their overlap twice toward the two hours; now the
   time off is the union of the cuts.

## Findings

- Households with no work and no benefits run up utility debt. Over ten villager years in the paired
  village £85,940 was billed and £52,401 paid; 22 of 41 households owe at the end. They are the
  households of working age with nobody in work: the sim has no Universal Credit yet, so they have
  nothing coming in. They already fall behind on rent the same way. This is the benefits gap, not a
  billing fault; it needs welfare (GP-044 part 2 or later).
- Turning utilities on in new games makes winter power cuts felt: a cut of two hours or more on a
  heating day makes the homes it cut cold for a day.

## Limits

- Substations and local capacity: the supply's rating is the county's feeders, reinforced at no cost.
- Gas leaks, sewer blockages and flooding, broadband faults (and their payments): only water mains
  and power cables break.
- Businesses' own bills, connection charges for new buildings, prepayment meters, cut-offs.
- Crews are timed over the real roads, not driven as vehicles. No bottled water stations, no storms
  (and so no storm-category guarantees or the £400 cap for very large events).
- Underground and surface transit with transfers (T-22 G2 part 2).
