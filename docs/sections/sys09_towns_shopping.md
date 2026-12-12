# Section 25b: food from the towns (SYS-09, SYS-10)

Follows Section 25 (`sys09_regional_economy.md`), whose report village showed the gap: 63 newcomers
and one village shop that opens with 40 units on the shelf, so people went hungry in the first week
(232 person-days in the villager year). Households in a real English village do most of their food
shopping at a supermarket in town, often on the way home from work, and a household moving house
arrives with a first shop. This section adds both, with the regional economy on.

Status: merged as PR #28 (097f084). Evidence: `evidence/sys09_towns_shopping/regional_report.md` (17 of 17), the save
`evidence/sys09_towns_shopping/regional_evening.ecsave` (day 5, 17:21) and
`evidence/sys09_towns_shopping_panel.png`. Tests: `crates/sim/tests/regional.rs` (12, 3 new). Run it:
`cargo run --release -p ec_headless -- regional`.

## Design

1. **A first shop on the way in.** A household moving in has done a shop in the towns on the way: up
   to the three days' food a household keeps in (the shopping list the daily round sets), less the
   day's provisions it brings anyway, as far as its savings go. It is paid through the ledger ("bought
   in the towns", "shopping in the towns") and counts in the household's weekly food spending.
2. **Shopping on the way home.** Someone leaving the towns for the village in a household car, with
   the household's shopping still to get (the village shop had none, or nobody went), stops at a
   supermarket there first: 20 minutes, then home. They buy the whole list, or as much as the
   household's cash covers; if it covers none, the person panel says "could not afford the shopping in
   the towns". People on the bus and people on foot do not stop.
3. **The village panel** shows both: "First shop on the way in: N household(s), U units, £P" and
   "Shopping in the towns on the way home from work: N stop(s), U units, £P".
4. **Saves.** The shopping record is saved after the rest of the regional chunk and is optional on
   load, so a save from Section 25 part 1 loads and runs on (fixture `v8_s25_regional.ecsave`).
   Everything is off with the regional economy off: every older report and save is unchanged.

## Figures

| What | Figure | Source |
|---|---|---|
| Supermarket price | £4.40 a unit (a person's food for a day) | game figure (provisional): between the village shop's wholesale (£4.00) and its shelf price (£5.20), since a supermarket is cheaper than a village shop |
| Stop at the supermarket | 20 minutes | game figure (provisional) |
| Households with no cash savings | one in ten | FCA Financial Lives 2024, press release, May 2025 ("one in ten have no cash savings"); Section 25 already draws 10% of working households with none |

## Results

`ec_headless regional`: 17 of 17 checks (the 15 of part 1, unchanged, and 2 new). In the report village
over one villager year:

- 22 of 26 households did a first shop on the way in: 106 units for £466.40. The other 4 arrived with
  no savings, exactly the households whose savings drew under the price of one unit.
- 198 stops at a supermarket on the way home from work: 468 units for £2,059.20. The ledger matches
  the two kinds of shopping together to the unit and the penny (574 units, £2,525.60).
- The village shop sold 1,201 units.
- Going hungry fell from 232 person-days (no food from the towns) to 110 (shopping on the way home
  only) and now to 55 (both). All 55 are the 11 people in the 4 households with no savings, on days
  2 to 6: they have nothing to spend until the first payday (Friday, day 5, 18:00), and the village
  shop is empty on day 6. From day 7 nobody goes hungry.

Regression: all 20 earlier reports and their saves are unchanged, apart from wall times.

## Limits

- A household with no savings has no money at all until its first pay: money in a current account,
  help from family, crisis payments and food banks are not modelled, so in a village whose shop is
  empty such a household goes hungry for its first days.
- Only drivers coming home from work shop in the towns. Nobody drives to the towns just to shop, on a
  day off or at the weekend, and people on the bus do not shop there.
- The supermarket has no opening hours or stock: it is beyond the map, like the rest of the towns.
- Money spent in the towns leaves the village economy (it goes to the region through the ledger),
  which is the real cost of a village shop that runs short.
