# Section 28: building history and condition (heritage part 3; SYS-14 part 1)

Source: SYS-14 (Core): "Each building has construction year, age, architectural style, materials,
condition, significance, historic fabric, preservation designation, maintenance needs, history
events and current function/capacity. New structures may be historically styled without falsely
claiming ancient age." The data model's heritage record: "subject_id, construction/original date,
condition, fabric, event/repair/adaptation history". Condition runs in the weekly to yearly tier.
G2 lists heritage among the systems it integrates; T-19 runs SYS-14 through a managed hamlet's year.
Restoration of ruins and visitors (T-10) is G4, and part 2 of this system.

Status: merged (PR #31, 12a9832). Evidence: `evidence/sys14_condition/condition_report.md` (17 of 17) and
`evidence/sys14_condition_damp_cottage_panel.png` (a cottage after four years of no parish repairs:
roof, windows and boiler failing, damp and cold). Tests: `crates/sim/tests/condition.rs` (10). Run
it: `cargo run --release -p ec_headless -- condition`.

## Design

A new journaled command, `SetBuildingCondition { on, parish_repairs }` (journal tag `condition`),
off by default: every older world, fixture and save is unchanged (no `condition` chunk). A new
game village turns it on with the parish paying for repairs.

1. **A record for every building.** From the day it goes up: when, by whom (the parish for its
   public works, the diocese for the church, private builders for the rest), its style and
   materials, its parts, who keeps it up, what has been spent and its history. A building standing
   when records are turned on is "standing before the records began" and is surveyed as found: each
   part anywhere in its life, as likely early as late. A cottage built in 2031 in a Cotswold style
   says it was built in 2031; the style is a look, not a claim to age. The gateway at the edge of the
   map has no record.
2. **Parts and their lives.** Walls, roof, windows and doors, boiler, wiring, and for every home a
   kitchen and a bathroom, with the Decent Homes Standard's lifetimes (flats where they differ).
   Each part of each building lasts 85% to 115% of its standard life, fixed from the world's seed,
   so a street does not need every boiler in the same winter. Sheds and barns round a yard have
   walls, roof and wiring; a bus shelter has nothing to keep up. Years are villager years, the
   calendar's years.
3. **Upkeep, every night at 03:10.** Parts past their lives are put in hand, the key parts first
   (the standard's key components: walls, roof, windows, boiler, wiring), the longest waiting first.
   A part replaced starts a new life; a replaced part is no longer original, so the share of the
   fabric "as built" (or "as first surveyed"), by value, falls.
4. **Who pays.** A business for its own premises (a shop and its flat, the pub, a workshop, the
   farm, the carrier's yard); the parish for the homes it lets (it collects the rent, and the
   Landlord and Tenant Act 1985, section 11, puts structure, exterior, heating, water and wiring on
   the landlord) and for the school, surgery and bus stop it built; the diocese for the church; the
   owners in the towns for anything else. The parish pays as for public works: from its account in
   Management, by the explicit Creative subsidy in Creative, nothing while public works are off. With
   `parish_repairs` off (a Management choice: save money now) its jobs wait.
5. **What a job costs the village.** A villager year carries a real year's wear but only four weeks
   of rents and wages (the 28-day year), so a job is billed at a thirteenth of its real price. Billed
   in full, a cottage's upkeep would be three and a half times its rent; at a thirteenth the parish
   spends 29% of its rent and council tax on upkeep, close to a real landlord's quarter (English
   social landlords: £1,345 a home on capitalised major repairs in 2025, against a £105 weekly rent).
   The record shows both: "new roof (a £18,580.64 job; £1,429.28 from the parish)".
6. **A job nobody pays for waits**, and the record says why ("waiting for money (Carrier's yard 1
   has £148.00, the job is £347.39)" or "the parish is paying for no repairs"). It is done the first
   night the money is there, "after waiting 2 years".
7. **Living with it.** A home with a key part past its life, or two other parts, is not decent (the
   standard's criterion b). A part a villager year past its life is failing: failing walls, roof or
   windows make a home damp; a failing boiler makes it cold whenever the usual daily mean is under
   15.5 °C (22 of the year's 28 days). Damp and cold each take 15 points from the wellbeing of the
   people who live there ("damp or cold home").
8. **Floods.** Water in goes into the history ("Cottage 1 flooded, 45 cm over the floor"); the flood
   repairs leave a new kitchen and new wiring behind them, paid by the insurer. A building whose
   homes flood together (a pair of terraced houses, flats) is renewed once, when the last of its
   flooded places is repaired; each home's flooding still has its own line.
9. **Panels.** A building's panel shows its record: built when and by whom, condition (good, fair,
   poor, failing; damp; no heating), the next part due and when, the share of its fabric as built,
   who keeps it up and what they have spent, each part's age and life, listing, and its history in
   the money of each year. The village panel counts homes not decent, damp and cold, jobs waiting,
   and this year's upkeep and who paid.

## Figures and sources

| What | Figure | Source |
|---|---|---|
| Lifetimes (houses; flats) | wall structure 80; roof 50 (30); windows and doors 40 (30); gas boiler 15; electrical system 30; kitchen 30; bathroom 40 | DCLG, *A Decent Home: Definition and guidance for implementation* (2006), Annex A, table 1 |
| Not decent on disrepair | one key component, or two other components, old and needing replacement | the same, criterion b |
| Homes failing the standard | 15% of all homes, 10% of social rented (2024); damp 5% (7% social) | English Housing Survey 2024 to 2025, housing quality |
| Repairs per home | £1,345 a home capitalised major repairs (£3.9bn over 2.9 million homes), £3,382 all maintenance and major repairs | Regulator of Social Housing, 2025 Global Accounts |
| Landlord's repairs | structure, exterior, water, gas, electricity, sanitation, space and water heating | Landlord and Tenant Act 1985, section 11 |
| Reference house | 93 m², two storeys, three bedrooms, five people | Nationally Described Space Standard (2015) |
| Walls | £5,000 a whole semi, cement mortar (lime about a quarter more) | less.co.uk repointing costs, 2026 |
| Roof | £12,000 a typical three-bedroom semi; £120 to £275 a square metre | Checkatrade roof replacement, October 2026 |
| Windows and doors | £7,500 for twelve uPVC casements, three-bedroom house | Checkatrade new windows, 2026 |
| Boiler | £3,000 a combi, fitted | Checkatrade new boiler, 2026 |
| Wiring | £6,225 a three-bedroom house | Checkatrade rewiring, 2026 |
| Kitchen | £12,000 (units, worktops, appliances, fitting, plumbing, electrics, flooring: Checkatrade's item averages added up; their range is £7,000 to £50,000) | Checkatrade new kitchen, 2026 |
| Bathroom | £7,000 | Checkatrade new bathroom, 2026 |
| Listing | buildings under 30 years old are not normally listed | DCMS, *Principles of Selection for Listed Buildings* (2018) |
| Heating base | 15.5 °C daily mean | UK heating degree days |
| Prices per square metre, the yard's sheds over half the yard, a year's grace before failing, 15 points for damp and for cold, the thirteenth | | game figures |

## Results

`ec_headless condition`: 17 of 17 checks, in under two seconds. The Section 25 village (24
cottages, a shop with a flat, a carrier's yard, a school; 25 homes) with a 2026 calendar and the
parish in Management, ten villager years each way:

- **Built new:** every building on record from its first day, with the right builder; no jobs in
  ten years (the shortest life, a boiler's, is at least 12); all fabric as built.
- **As found, kept up:** 183 parts surveyed, 89 in the first half of their lives and 94 in the
  second. 61 jobs in ten years, each the night its part came due; no home ever not decent after a
  night's survey. Full price £2,138 a home a year (these cottages have 144 m² of floor); billed
  £41,112, of which the parish paid £39,041, 29% of its £132,400 rent and council tax. The shop paid
  for its own. The carrier's yard, with £148 in hand, waits for £347 of wall repairs.
- **The parish paying for no repairs for four years:** 22 jobs waited; at worst 13 of 25 homes not
  decent, 4 damp and 8 cold; 33 people had a damp or cold home and mean wellbeing was 59.5 against
  67.6 in the village kept up. Paying again from year 5, the backlog was done on the first night
  (27 jobs that year) and the village ended year 10 with no home damp, cold or not decent.
- **Creative:** the subsidy paid the same £39,041; the parish nothing. **Public works off:** the
  parish's jobs done at no charge.
- **Flood at Brookside:** the flood and the repairs are in the cottage's history, with a new kitchen
  and wiring (a £21,639 job, the insurer's).
- The ledger's upkeep payments equal the books; invariants hold; deterministic, and the same
  through a save half way.

Regression: all earlier reports and their saves are unchanged, apart from wall times.

## Limits

- Builders are not people yet: a job is done the night it is paid for. The trades, their vans and
  time on site come with construction crews.
- Only homes feel their condition: a shop or school with a failing roof stays open. Shutting unsafe
  buildings comes with the restoration workflow.
- No routine maintenance (servicing, gutters, redecorating), only parts replaced at the end of their
  lives: the landlord's capitalised major repairs.
- Listing is shown, not done. Designation, ruins and restoration (inspect, plan, stabilise, repair,
  reopen) and visitors (T-10, G4) are part 2.
- A building put up while records are off is surveyed as found when they are turned on.
- The thirteenth is applied to upkeep only. Funerals, farm inputs and harvests, and flood excesses
  are still at full price once a villager year; whether they should share it is a G2 balance
  question.
- Parts are kept per building, not per home: when one home of a pair floods, the pair's kitchens
  are renewed together.
- Styles are placeholder wording until the art.

## Next

Flood defences, then ice and snow on the roads; then heritage part 2 (ruins, restoration and
visitors) when G4 work begins.
