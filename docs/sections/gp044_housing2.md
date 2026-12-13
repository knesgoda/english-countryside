# Section 48: help with housing costs, possession and homelessness (GP-044 part 2; SYS-08, SYS-09, SYS-16)

Source: GP-044 (G2): "Configure affordability, social housing, rent rules and
homelessness-prevention services; households respond to eligibility and supply." Section 39 gave
homes owners, landlords and council tenants. This section adds what happens when a household cannot
pay: the benefits it would claim, the landlord or lender going to court, and the council's
homelessness duty. The PRD also says to "avoid forcing ownership/legal paperwork in creative mode"
and that "affordability, displacement/rehousing and vacancy must remain explainable and
recoverable", so all of it acts only in Management.

Status: merged (PR #51, 57c13e7, 13 December 2026) after an independent review in place of Codex (7 findings, each reproduced by a failing test and fixed). Evidence: `evidence/gp044_housing2/housing_report.md` (49 of 49). Tests:
`crates/sim/tests/housing.rs` (21) and the game's `housing_tests`. Run it:
`cargo run --release -p ec_headless -- housing`.

## Design

Three new journaled commands:

- **`SetHousingSupport { on }`** (tag `housingsupport`). It needs tenure (homes with owners). Off in
  every world made before this section, so nothing in them changes and no `housing` chunk is saved;
  a new game turns it on. It acts only in Management: in Creative the old state support still meets
  housing costs in full and nobody is taken to court. It cannot be switched off while a possession
  case or a temporary accommodation placement is running; mortgage interest loans stay on their
  homes, on or off, and are repaid when the home is sold.
- **`SetRentRule { village, affordable }`** (tag `rentrule`; Ctrl+U on a building in the game). The
  village's council lets its homes at social rent (the game's figure, as before) or at Affordable
  Rent, 80% of the home's market rent, on new lets only: a tenancy keeps the rent it started on.
- **`SetPrevention { village, on }`** (tag `prevention`; Ctrl+Shift+U). The council runs a
  homelessness prevention service: a housing options officer one day a week and a fund for arrears.

**Benefits.** Each payday, for every benefit unit in a household (a single adult or a couple, with
the children they bring up; a grown-up child or lodger is a unit of their own):

- **Universal Credit** at working age: the standard allowance, £303.94 a month for each child (no
  two-child limit since April 2026), and a housing element for the household's own unit; less 55% of
  earnings above the work allowance (only with children), all of any pension, and £4.35 a month for
  each £250 of savings over £6,000 (nothing above £16,000). The benefit cap outside London applies
  unless the unit earns £881 a month. Monthly amounts are paid weekly as twelve fifty-seconds.
- The **housing element**: a council home's rent, less 14% for one spare bedroom and 25% for two or
  more; a private let's rent up to the Local Housing Allowance for the bedrooms the household needs
  (single people under 35 alone: the shared rate). £96.55 a month comes off for each other adult of
  21 to 66 at home.
- **Pension Credit** when every adult in the unit is 67 or over, with **Housing Benefit** for the
  rent (in full on Pension Credit, otherwise less 65% of income above the guarantee).
- **Support for Mortgage Interest**: a loan, from the fourteenth payday in a row on Universal Credit
  (three assessment periods, the rules since 3 April 2023: work no longer stops it) or at once on
  Pension Credit, of 3.66% a year on what is owed up to £200,000 (£100,000 on Pension Credit), paid
  to the lender and repaid from the price when the home is sold.
- **Council tax reduction**: 80% off for working-age claimants (a design call; schemes are local),
  the national scheme for pensioners.

**Possession.** What a household still cannot pay is owed (Section 39). Money runs in weeks (a
payday is a week), but limits in law run on the villager year: a real year is 28 game days, so four
weeks' notice is 2 days 3 hours.

- A **landlord** serves notice on Ground 8 once three months' rent is owed (four weeks' notice under
  the Renters' Rights Act 2025), claims when it runs out if as much is still owed, and the hearing
  comes 8 weeks after the claim. Still three months behind then: possession is ordered and the
  bailiffs come 25.9 weeks after the claim. Under the threshold, the notice lapses or the claim is
  dismissed.
- A **lender** claims once three months' payments are owed, and the hearing 8 weeks later makes an
  outright order: repossession 49 weeks after the claim and never within a year of the first missed
  payment (the Mortgage Charter). A household that pays a payday in full before then gets the order
  **suspended**; missing a payday after that brings the bailiffs 8 weeks later, and clearing the
  arrears ends the case. Repossessed, the home is sold; the mortgage, arrears and any interest loan
  come out of the price.
- Paid up in full before the bailiffs come, the landlord or lender stops. Councils do not seek
  possession of their own homes (a design call).

**The homelessness duty.** A household under notice or a claim is threatened with homelessness. With
a prevention service, each night the officer clears arrears of up to £6,000 from the fund if the
household can now keep up (pay, pensions and benefits against rent, council tax, food and bills), or
else moves it to a home it can take before the bailiffs come, or says once why neither is possible.
A household that has paid up, or is keeping to a suspended order, is left alone.
On the day the bailiffs come, the council looks for a home the household can take (a council home
if it is in housing need). Failing that:

- **Priority need** (a child at home or a baby on the way): **temporary accommodation** in an empty
  home in the village (in the council's own area; anywhere else is out of area), which the council
  pays £415.60 a week for and charges the household the LHA
  rate for (Universal Credit meets it). The next council home that fits is theirs, and while any
  household waits, the first vacant council home that would fit it is kept for it (one home per
  waiting household; the rest can be let to anyone). A household that comes into more than
  £16,000 while placed is no longer in housing need: it leaves for a private let in the towns and
  the duty ends. With no empty home at all, the council places it **in the towns**: the whole
  household walks out together, and the council pays for two years.
- Anyone else **moves in with relatives** in the village (a parent or grown-up child first) whose
  home has room for them and who are not themselves in temporary accommodation, or leaves the
  village.

Arrears only ever come from what a household could not pay, so nobody is found intentionally
homeless.

**Panels.** The village panel (with the books) shows last week's benefits, households whose help
with rent is less than their rent, possession cases, where the homeless went, temporary
accommodation and its cost, each council's policies and the last three events. A household's panel
shows its benefits, help with rent, the cap, its case and dates, its placement and any interest loan.

## Sources

| Figure | Value | Source |
|---|---|---|
| Universal Credit standard allowance | £338.58 / £424.90 single (under 25 / 25+), £528.34 / £666.97 couple, a month | DWP benefit and pension rates 2026 to 2027 |
| Child element | £303.94 a month (two-child limit removed April 2026) | the same |
| Work allowance | £427 with housing costs, £710 without, a month | the same |
| Taper | 55% | Universal Credit Regulations 2013 |
| Non-dependant deduction | £96.55 a month | DWP benefit rates 2026 to 2027 |
| Capital | £6,000 lower, £16,000 upper, £4.35 a month per £250 | Universal Credit Regulations 2013 |
| Benefit cap outside London | £1,835 a month couples and families, £1,229.42 single; earnings £881 a month lift it | DWP |
| Pension Credit guarantee | £238.00 single, £363.25 couple, a week | DWP benefit rates 2026 to 2027 |
| Local Housing Allowance | £404.56 shared, £585 / £725 / £850 / £1,200 one to four bedrooms, a month | VOA LHA rates 2026 to 2027, median of England's 152 broad rental market areas |
| Removal of the spare room subsidy | 14% one bedroom, 25% two or more | Housing Benefit Regulations; UC Regulations Schedule 4 |
| Support for Mortgage Interest | 3.66%, £200,000 (£100,000 Pension Credit), three assessment periods, no zero-earnings rule | DWP; GOV.UK "Government extends mortgage support for benefit claimants", 3 April 2023 |
| Ground 8 | three months' rent, four weeks' notice | Renters' Rights Act 2025, in force 1 May 2026 |
| Claim to hearing | 8 weeks at most | Civil Procedure Rules 55.5(3) |
| Landlord claim to repossession | 25.9 weeks (median) | MoJ Mortgage and landlord possession statistics, July to September 2026 |
| Mortgage outright order to repossession | 49.0 weeks after the claim (suspended orders 109.9) | the same |
| Mortgage Charter | no repossession within a year of the first missed payment without consent | HM Treasury Mortgage Charter |
| Temporary accommodation cost | £415.60 a week | £2.93bn spent by English councils in 2025-26 over 135,580 households in temporary accommodation |
| Homelessness | 136,280 households in temporary accommodation, 31% out of area; prevention duty ended with accommodation secured in 55.7% of cases | MHCLG H-CLIC, April to June 2026 |
| Housing options officer | £37,563 a year (a day a week: £144.47) | NJC pay spine point 25, 2025-26 |
| Discretionary Housing Payments | about £760 average award | DWP DHP statistics 2025-26 |
| Affordable Rent | up to 80% of market rent | Homes England Affordable Rent model |

## Design calls

- Council tax reduction for working-age claimants: 80% off (most schemes ask the poorest for
  something; the national pensioner scheme is used for those 67 and over).
- A lender claims at three months owed (lenders follow the pre-action protocol first, which in
  practice takes about that long).
- Courts look for about four weeks of payments kept up before suspending an order; four real weeks
  is less than one payday in villager time, so the last payday paid in full counts.
- A broken suspended order brings the bailiffs eight weeks later.
- The prevention fund clears up to £6,000 for one household (about eight average DHP awards).
- Temporary accommodation in the towns is paid for two years (families' commonest stay is two to
  five years); the household does not come back.
- Councils never seek possession of their own homes for arrears.
- Priority need is a child at home or a baby on the way; vulnerability is not modelled.

## Results

`ec_headless housing`, 49 of 49, in the Section 39 village (newcomers stopped so the stories are
clean). Stories that would take ninety game days to reach three months' arrears start the
household three and a half months behind (set directly), and say so.

| Story | What happened |
|---|---|
| A single tenant out of work | Universal Credit £232.05 a week (the one-bedroom LHA of £135 toward a £385.91 cottage); savings gone on day 265; set behind on day 275; notice day 278, claim day 281, bailiffs day 295; no family: left the village |
| A family into temporary accommodation | notice day 12, claim day 15, bailiffs day 29 (exactly the law's dates); placed in an empty terrace, the parish paying £415.60 a week and charging £167.31 (met by Universal Credit); the parish buys two new terraces on day 60: one is kept for them, the other left free for anyone; they move in the next night at Affordable Rent (£271.75, 80% of £339.69), kept when the rule goes back to social rent |
| A placed family that inherits | £20,000 comes to them on day 33 while in temporary accommodation; the next night they leave for a private let in the towns and the duty ends |
| A family placed in the towns | no empty home: all three walk out on the same night; 8 weekly payments of £415.60 until two years are up; the prevention service said once why it could not help (£391.37 coming in against £500.71 going out) |
| A tenant saved by the prevention fund | in work, £5,725.79 behind: notice day 12, the fund clears it the next night |
| A family moved before the bailiffs | the officer moves them to an empty council home the night after notice |
| An owner kept in their home | mortgage interest support from the fourteenth payday (£140.76 a week); set behind on day 120: claim day 124, repossession booked on the Charter's date (day 152, after claim + 49 weeks); with the interest met they keep up and the order is suspended |
| An owner who sells up | an interest loan of £351.69 repaid in full from the sale |
| An owner on a suspended order | back in work after the order: suspended; out of work again: a missed payment on day 26, the bailiffs day 31, repossessed, placed in the towns |
| A tenant who moves in with family | evicted with no priority need: moves in with their grown-up child's household, which has room; with the relatives' home full (four in a home for four) they leave the village instead |

Also: a world saved with a case open and reloaded runs the same to the hash; Creative worlds with
housing support on are identical to those without; council tax reduction takes £22.40 off £28.

**Honest notes for Kevin.**

1. Households on benefits rarely fall behind on their own in this village. A family on Universal
   Credit in a private cottage covers its rent and saves, because the only living costs the
   simulation charges are rent, council tax, food at shop prices and bills. A single person in a
   cottage far above the housing allowance takes 265 days to spend their savings and would need
   until about day 480 to owe three months. Fuller living costs would make arrears more common.
2. Money runs in weekly paydays but court time runs on the villager year, so three months' arrears
   take 13 paydays (over three villager years) while notice to bailiffs takes about 17 days.
3. With the 2023 mortgage interest rules most owners on Universal Credit keep up, so lenders get
   suspended orders, not repossessions.
4. Affordable Rent on a family's new home pushed them to the benefit cap (£72.35 a week taken off).

## Limits

- Benefits are worked out on contracted pay; no five-week wait, sanctions, disability or carer
  elements, child benefit, childcare or the higher first-child rate.
- Savings count for the household's own unit only; the non-dependant deduction is not applied to
  Housing Benefit.
- Arrears owed to a landlord are written off when the tenancy ends.
- Households placed in the towns do not come back; there is no rough sleeping, intentionality,
  local connection, vulnerability, or social landlords other than councils.
- Living costs are thin (above), so arrears come mostly from rents well above the housing allowance.
