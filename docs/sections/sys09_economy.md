# Section 4: SYS-09 village economy (core slice for G1 / T-07)

Source: PRD v0.18 SYS-09 (economy), T-07 (G1). Builds on SYS-08 folk and the G0 delivery chain.

## In this slice

1. Businesses are separate from premises. Each shop, pub, workshop and carrier's yard is a business with
   its own account, a proprietor (the first job listed for the premises) and employees. The school is run
   by the parish. A shop's account is its till.
2. Wages for time actually worked. Clocking on and off happens when a worker arrives at and leaves the
   workplace; only time inside the shift window counts. Wages are paid on Friday at 18:00 from the
   employer's account. Proprietors take drawings from profit instead of a wage.
3. A business only hires when it can afford two weeks of the wage on top of its stock money. One that
   cannot pay lets the worker go with the reason recorded, and the post reopens when it can afford it.
4. Shop stock comes only by delivery. Every evening at 20:00 each shop reviews its stock against recent
   sales and, if low, reserves crates (20 units each) with the regional wholesaler. The crates are left
   at the county road at 06:00 (Monday to Saturday). The shop pays wholesale plus carriage to the yard.
5. A real carter fetches each crate: the cart leaves the yard, collects at the county road, delivers to
   the shop's goods-in through the existing delivery chain, and returns. If the road is closed the crate
   waits at the county road with the reason, and goes once the road reopens. It is never lost or doubled.
6. A shop sells only while someone who works there is in. Otherwise customers are turned away with
   "no one behind the counter", and an empty shelf says why ("a crate is due Tuesday 06:00", "no
   carrier's yard: build one", "the goods-in has no cart way").
7. Prices adapt weekly in small bounded steps: raised 3% after a losing week, trimmed 2% after a week
   with a comfortable margin and nobody turned away. Always between 115% and 180% of wholesale.
8. Households: income (wages, pension, business drawings, state support) and spending (rent, council
   tax, food, the pub). A week of food, at the dearest shop's current price, is protected before rent.
   Short of money, a household cuts back (no pub, lower wellbeing with the reason) and falls into arrears
   rather than going hungry. A state support floor tops up any household, pensioners included, whose
   income falls short of a week of essentials.
9. The parish collects rent, council tax and business rates, pays the school's wages (matched by a
   county education grant) and road upkeep.
10. Every number on screen comes from weekly books (`business_lines`, `parish_lines`, `budget_lines`),
    and every pound moves through the double-entry ledger, which is checked against the balances.

## Provisional calibration (2026 pounds, easy to change)

| Item | Value |
|---|---|
| Wages per hour | £12.71 (most jobs), teacher £19.00, apprentice £8.00 |
| Wholesale / opening shop price | £4.00 / £5.20 a unit |
| Crate / carriage | 20 units / £8.00 a crate |
| Rent per week | £30 + £15 per bed space |
| Council tax / business rates per week | £28 / £15 |
| State pension per week | £230 |
| Haulage / joinery earned from the region | £9 / £14 per hour worked |
| Pub round | £4.50 |
| Road upkeep | £30 per km per week |

## Evidence

- `ec_headless t07` writes `t07_report.md` (copy in `evidence/sys09/`): 14 of 14 checks pass. Fourteen days
  in a village built from a blank map. On day 9 the county road junction is removed at 05:30 with a crate
  due; the crate is held at the county road with "no cart route of any kind reaches The wider region",
  the road is rebuilt at 12:00, and the same crate is delivered once at 12:08. Wages match minutes seen at
  work (Dev £760, Ruth £340 a week). The parish books match the ledger. 336 hourly invariant checks pass.
  A save taken while the crate waits continues to the same hash, and two runs from the seed match.
- `crates/sim/tests/economy.rs` (11 tests): T-07; no carrier (the shop says to build a yard, then restocks
  once one exists); a goods-in with no cart way; a shop with nobody working; hardship (cutting back and
  support, never hunger); half a year without swings or hunger; saves; the frozen fixture untouched;
  and from the PR review: a yard with no cart way never takes the orders, support buys a week of food at
  the highest allowed price, and a pensioner bringing up grandchildren is topped up.
- The frozen G0 acceptance fixture keeps its own economy: hash `9dbdd319df11ba21`, 23 of 23 checks.
- Placeholder view (`--families`): the building panel shows each business's account, stock, price and
  why, who is on shift, and last week's books; households show income and spending; the village panel
  shows the parish. Carts and crates are drawn. Screenshots: `evidence/sys09_economy_shop_panel.png`,
  `evidence/sys09_economy_village_panel.png`.
- Scale: `evidence/bench_cloud_container/ladder_sys09.md`. The test towns now include carriers' yards.

## Known limits (honest list)

- One kind of goods ("groceries") and one regional wholesaler with unlimited supply.
- Each yard has one handcart carrying one crate per trip. Each crate goes to the least busy yard that
  can reach the county road, not the nearest one.
- The pub sells rounds without stock. In a very small village it is not viable on its own: in T-07
  the landlord's household gets by on state support.
- Wages are fixed by job title. Construction is free: there is no player treasury or building cost yet.
- Savings grow without limit (nothing to spend them on yet).
- Regional consignments cannot be cancelled by the player.
- A brand-new town empties its shops for a day or two while the first crates arrive.

## Questions for the G1 gate (nothing waits on these)

1. Era and money: amounts are 2026 pounds. Should the economy follow the game's era instead?
2. The state support floor means nobody starves. Keep it, or let hardship bite harder?
3. When should building start to cost money, and whose money (the player's or the parish's)?
