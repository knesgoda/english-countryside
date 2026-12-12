# Section 39: who owns the homes (GP-044 part 1; SYS-08, SYS-09, SYS-16)

Source: GP-044 (G2): "Configure affordability, social housing, rent rules and
homelessness-prevention services; households respond to eligibility and supply." It is also the
second half of G1 decision 5 (the regional economy): households bring their own savings and work,
so they can now be priced out of a home as well as into one. Until this section every home was let
by the parish at one game rent, whoever built it.

Status: merged as PR #42 (fc08e11) after 2 Codex findings fixed (newcomers who rent keep the money from a home sold
elsewhere; villagers who sell up to move count the sale). Evidence: `evidence/gp044_tenure/tenure_report.md` (19 of 19). Tests:
`crates/sim/tests/tenure.rs` (13; ten rules each checked to fail its test when taken out). Run it:
`cargo run --release -p ec_headless -- tenure`.

## Design

Two new journaled commands:

- **`SetTenure { on }`** (tag `tenure`). It needs the regional economy (households with their own
  savings and work). It is off in every world made before this section, so nothing in them changes
  and no `tenure` chunk is saved; a new game turns it on. Switching it on makes every home already
  standing a **council home** of its village's council, so a village carries on exactly as it was
  (its rent to the parish is the same to the penny). It cannot be switched off once homes have
  owners.
- **`BuyCouncilHomes { building }`** (tag `councilhomes`; Shift+U on a building in the game). A
  council buys every home in a building for social rent. All its homes must be empty and on the
  market. In Management it is a public work at the homes' market price; with grants on, Homes
  England pays £130,000 a home toward it.

Every home built after tenure is on is built by others and goes on the **market**. When a home is
empty and households are drawn to move in (Section 25), each is checked against it:

1. **Buy outright** if the equity from a home they sold elsewhere covers the price and stamp duty,
   or that plus their savings does (keeping £2,000 back for the move and the first weeks).
2. **Buy with a mortgage** if someone in the household has work, the loan is at most 4.5 times
   their yearly income, and their own money pays at least 10% of the price.
3. **Rent from a landlord** if their yearly income is at least 30 times the monthly rent.
4. **A council home** only if they can do none of those and have less than £16,000 in savings and
   equity: they are in housing need. A council home is offered to nobody else.

A household that does not fit is not placed; another is drawn, up to 8 for each home. If none fits,
the home stays empty for 44 game hours (one re-let gap) before it is offered again, and the village
panel says who was priced out of what. Other empty homes are offered meanwhile. A villager setting
up a home of their own, or a couple setting up together, takes only a home they can afford the same
way, and waits ("would like a home of their own; none is free") if there is none.

**Payday.** Each household pays its housing with its other bills: a mortgage to the bank, rent to the
landlord (both outside the village), or social rent to the council. Council tax still goes to the
council for every home. A household that cannot pay in full owes the rest and pays it off at later
paydays first; missed council rent is arrears as before.

**Selling.** When the last of an owning household leaves, dies or moves in with someone else, the
home is sold at its price. A household moving out whole to another home in the village counts
that sale toward the next one, as a home mover (it is not a first-time buyer, and it is not in
housing need while the sale leaves it £16,000 or more). The household (or its estate) gets the price less what is still owed on
the mortgage and any housing money it owed. The home goes back on the market. A tenancy just ends.

**Repairs.** A building whose homes are all owned or let privately is kept up by "the owners of its
homes", paid outside the village like a business's repairs (Section 28). A building with any council
home is kept up by the parish.

**The panels.** The village panel shows the homes owned (with a mortgage or outright), let
privately and let by the council, how many stand empty and for sale or to let, today's prices and
rents, what has been bought, let and sold, mortgages, private rent and stamp duty paid, who was last
priced out, and the latest move. Each household's panel says what it pays: "Owns Cottage 2 with a
mortgage: £433.20 a week, £327,252.55 still owed", "Rents Cottage 1 from a landlord: £385.91 a
week" or "Council tenant at Block of flats 1: £75 a week to the parish".

## Sources

| Figure | Value | Source |
|---|---|---|
| Price of a cottage (detached) | £472,671 | UK House Price Index, England, August 2026, detached |
| Price of a terrace house | £247,371 | the same, terraced |
| Price of a flat | £218,563 | the same, flats and maisonettes |
| Average English home | £293,525 | the same, all types |
| Rent of a terrace house | £1,472 a month | ONS Price Index of Private Rents, October 2026, England average |
| Rent of a cottage | £1,672.30 a month | the same, UK detached (£1,603) raised by England's lead over the UK (£1,472 against £1,411) |
| Rent of a flat | £1,436.53 a month | the same, UK flats (£1,377) raised the same way |
| Mortgage rate | 4.70% | Bank of England, effective rate on new secured lending to households, October 2026 |
| Most a household may borrow | 4.5 times yearly income | Bank of England Financial Policy Committee loan-to-income limit |
| Least deposit | 10% | the usual high loan-to-value lending threshold (90% mortgages) |
| Tenants' income | 30 times the monthly rent | the usual tenant referencing rule |
| Stamp duty | rates from 1 April 2025 | HMRC: 0% to £125,000, 2% to £250,000, 5% to £925,000, 10% to £1.5m, 12% above; first-time buyers 0% to £300,000 and 5% to £500,000 on homes up to £500,000 |
| Owners among movers | 42% / 64% / 79% | English Housing Survey 2024-25, owner occupation by age of household reference person (16-34, 35-64, 65 and over); 74% of those 65 and over own outright |
| A working-age mover's equity | £154,818 | UK Finance, England, 2026 Q3: home movers' average loan £305,949 at 66.4% loan to value |
| A retired mover's equity | £293,525 | the average English home (they mostly own outright) |
| Housing need | under £16,000 saved | the Universal Credit capital limit, which many English allocation schemes use to judge whether a household can meet its own need |
| Social rent grant | £130,000 a home | Social and Affordable Homes Programme 2026-2036: £39bn for about 300,000 homes |
| Pay in the towns | tenths of a lognormal | ASHE 2026: full-time median £20.81 an hour excluding overtime; 28.0% of full-time jobs paid £28.50 or more; at least the National Living Wage (£12.71) |

**Pay in the towns.** Under tenure each villager who works in the towns falls in a tenth of the pay
spread for good, drawn when they arrive or first look for work. Each tenth pays its midpoint of a
lognormal fitted to ASHE 2026 (median £20.81, spread 0.54), and never below the living wage: from
£12.71 an hour (shop worker, care assistant) to £50.55 (senior manager). The job titles only
illustrate each tenth. 95.4% of arriving working-age adults have work (ONS unemployment 4.6%, as
Section 25).

## Design calls

- **Prices and rents stay at 2026 values.** The books are in 2026 money (Section 27), and the
  housing market does not move yet.
- **A mortgage runs 25 villager years,** and the weekly payment is a 52nd of a real year's. Each
  villager year takes a year off the loan. This is the time compression Section 28 uses for
  repairs: a 25-year mortgage repaid in 25 game years at real weekly prices.
- **Buyers keep £2,000 back** for the move and the first weeks.
- **Movers who owned bring equity.** A working-age owner brings the average home mover's deposit; a
  retired one the price of an average English home. Others bring only savings.
- **Housing need is under £16,000 saved,** and only those the market prices out qualify. Without
  that cap a single 47-year-old with £154,000 of equity from a sold home took a council flat.
- **Homes England pays £130,000 a council home** it buys, as for a new social rent home.
- **Up to 8 households are drawn for each home,** and a priced-out home waits 44 game hours before
  it is offered again.
- **A household placed by a command** (`MoveIn`, used by fixtures) takes a council home if it is one,
  otherwise it rents privately.
- **Council rent stays the game's rent,** below the 2026 local authority average of £107.11 a week
  (Regulator of Social Housing), as before this section.

## Results

From `evidence/gp044_tenure/tenure_report.md`:

- £200,000 at 4.70% over 25 years costs £13,766.83 a year (£264.75 a week); £131,687.53 is still
  owed after 12 years and nothing after 25.
- A new village of 17 homes after 14 days: 6 bought (2 outright, both by retired households who sold
  up), 11 rented from landlords, no council lets, 10 households drawn again. Every loan is within
  4.5 times income with at least 10% down; every tenant earns 30 times the rent. Stamp duty
  £22,270.91; equity brought £1,361,140 (two of the households renting
  had sold homes elsewhere and keep the money).
- Two paydays: mortgages £1,760.40 to the banks, rent £7,869.86 to landlords, nothing to the parish,
  which owns no homes; council tax still to the parish.
- The parish buys a block of 6 flats: £1,311,378 less £780,000 from Homes England, £531,378 of its
  own. All 6 go to households in housing need at £75 a week; none of them could buy or rent a flat.
- A village that was there before tenure carries on: its 17 homes become council homes and its rent
  to the parish is £1,530 on Friday with tenure and without.
- On a street no car can reach, with no work in it, only retired households can come. None can
  afford a cottage, so all three stand empty and the panel says "Priced out: nobody drawn to move in
  could buy Cottage 3 (detached, £472,671) or rent it (£1,672.30 a month)". Two terrace houses are
  bought outright by retired households who sold up.
- The Juby household's flat is sold when they are gone: £218,563, less £180,458 still owed, leaves
  £38,105 to the estate. The Pennock household buys it.
- Stanley Daubeney (19, no work) waits for a home they can afford. When the parish buys a terrace
  pair for social rent (£260,000 from Homes England), they move into one the next night.

**For the player.** Homes others build sell or let at real prices, so who comes depends on what
is built: cottages bring well-off workers and retired owners, flats and terraces bring younger
households, and a street no car can reach brings only retired people. A council that wants homes for
those the market prices out buys them, mostly with Homes England's money.

## Limits

- No repossessions or evictions: missed payments are owed and taken from the sale.
- State support (housing benefit and Universal Credit) is not modelled; a household on a low income
  in a council home simply pays the council rent.
- No income tax or National Insurance on wages, as before.
- Owners' and landlords' repairs are paid outside the village.
- No selling costs, shared ownership, Right to Buy, housing associations, homelessness duty or
  temporary accommodation yet (GP-044 part 2). Councils cannot build council homes directly or
  sell them.
- Prices and rents do not move with supply, demand or the year.
- Homes standing when tenure is switched on all become council homes, whoever built them.
