# Section 48: help with housing costs, possession and homelessness (gp044-housing-support v1)

Build: ec_headless 0.1.0 (5d77ae9, release, linux x86_64). Wall time: 945.67ms.

GP-044 "Housing policies" (part 2): households out of work get Universal Credit or Pension Credit with help toward rent (Local Housing Allowance, the bedroom rules, the benefit cap), and owners a mortgage interest loan. What they still cannot pay builds arrears: landlords serve notice and go to court, lenders repossess, and the councils' homelessness duty takes over: a prevention service, temporary accommodation, a council home. Councils choose social or Affordable Rent for new lets. Run it: `cargo run --release -p ec_headless -- housing`.

## Checks: 49 of 49

- **PASS** Universal Credit: single, one spare bedroom: standard £98.05 (£424.90 a month), housing £77.40 (£90 less 14%), award £175.45
- **PASS** Universal Credit: couple, two children, £300 a week earned: award £350.71 against £350.70 worked monthly by hand (earnings take £110.80)
- **PASS** Benefit cap: couple, four children: award £423.46 (the cap, £1,835 a month), £207.17 taken off
- **PASS** Benefit cap: lifted by earnings of £881 a month: earning £204 a week: award £572.63, none capped
- **PASS** Universal Credit: savings: £10,000 saved: £16.06 a week off (16 × £4.35 a month); £16,000.01: award £0
- **PASS** Pension Credit and Housing Benefit: couple on £460: no Pension Credit, Housing Benefit £27.12 on £90 rent (65% of the £96.75 over £363.25 off); single on £230: Pension Credit £8, rent met in full (£90); £11,000 saved counts as £2 a week
- **PASS** Local Housing Allowance and bedrooms: shared rate £93.36 a week (£404.56 a month), two bedrooms £167.31 (£725); a couple with two young children need two bedrooms, with three need three
- **PASS** Court time runs on the villager year: four weeks' notice is 2 d 3 h of game time; a year is 28 days
- **PASS** Single tenant: Universal Credit while out of work; savings run down first: Universal Credit £232.05 a week on day 15 (the one-bedroom LHA toward the rent); savings gone on day 265
- **PASS** Single tenant: notice once three months' rent is owed: notice Day 278 18:00 owing £5,411.04 on £385.91 a week
- **PASS** Single tenant: notice, court and bailiffs on time: notice Day 278 18:00 owing £5,411.04 (three months is £5,016.83), runs out Day 280 21:33; claim Day 281 02:00, hearing Day 285 09:06; bailiffs booked Day 294 23:14 (claim + 25.9 weeks), came Day 295 02:00
- **PASS** Single tenant: no priority need and no family, so they leave: 1 of 1 gone; left the village Day 295 02:00
- **PASS** A single tenant out of work: invariants hold: none broken, checked every day
- **PASS** Family: notice, court and bailiffs on time: notice Day 12 18:00 owing £5,391.88 (three months is £5,016.83), runs out Day 14 21:33; claim Day 15 02:00, hearing Day 19 09:06; bailiffs booked Day 28 23:14 (claim + 25.9 weeks), came Day 29 02:00
- **PASS** Family: priority need, so temporary accommodation in an empty home here: placed at Terrace pair 3, left house Day 29 02:00
- **PASS** Family: the council pays £415.60 a week and charges the LHA rate, which Universal Credit meets: 4 payments of £415.60 by the parish; charged £167.31 a week (4 times); Universal Credit housing element £167.31
- **PASS** Housing support cannot be switched off while a household is placed: REFUSED 1 possession case(s) or temporary accommodation placement(s) are still running
- **PASS** Family: council homes are kept for households in temporary accommodation: 1 of the 2 new council homes left for anyone else while the family waited (one kept for them)
- **PASS** Family: rehoused in the first council home, at Affordable Rent on a new let: now at Terrace pair 4, left house: rent £271.75 (80% of £339.69 a week), kept after the rule went back to social rent; the other new home's rent £90
- **PASS** Saves: a world saved mid-case runs on the same, and reloads exactly: twin from day 14 saw the same 3 stages; reloaded on day 64 and ran a day: hashes 9df795448513860b / 9df795448513860b
- **PASS** A family into temporary accommodation: invariants hold: none broken, checked every day
- **PASS** Temporary accommodation: the duty ends when a household is no longer in need: Day 34 02:00: The Pennock household left temporary accommodation for a private let in the towns: with over £16,000 saved they are no longer in housing need
- **PASS** A family no longer in need: invariants hold: none broken, checked every day
- **PASS** Away: no empty home, so the towns; everyone leaves together: placed Day 29 02:00; 3 of 3 gone, all on the same night
- **PASS** Away: the council pays £415.60 a week for two years, then stops: 8 payments of £415.60, the last Day 82 18:00; two years end Day 84 22:19
- **PASS** Prevention: says once why it could not help: The prevention service could not save The Pennock household's tenancy at Cottage 5: £391.37 a week coming in against £500.71 going out, so clearing the arrears would not last, and no home they can take is free
- **PASS** A family placed in the towns: invariants hold: none broken, checked every day
- **PASS** Prevention fund: clears the arrears of a household that can keep up: £5,725.79 owed at notice; the fund paid £5,725.79; Rents Cottage 4 from a landlord: £385.91 a week
- **PASS** Prevention service: an officer one day a week: 5 weeks at £144.47 (NJC spinal point 25, a day a week)
- **PASS** A tenant saved by the prevention fund: invariants hold: none broken, checked every day
- **PASS** Prevention: moves a household that cannot keep up to a home it can take: The prevention service helped The Pennock household move from Cottage 5 to Terrace pair 3, left house before the bailiffs came; Council tenant at Terrace pair 3, left house: £90.00 a week to the parish
- **PASS** A family moved before the bailiffs: invariants hold: none broken, checked every day
- **PASS** Mortgage interest: a loan after thirteen paydays on Universal Credit: from payday 14 on Universal Credit: £140.76 a week (3.66% on up to £200,000)
- **PASS** Mortgage interest: 3.66% a year on what is owed up to £200,000: £296,592.51 still owed: £140.76 a week; the loan stands at £422.28
- **PASS** Mortgage: claim at three months owed; repossession not before claim + 49 weeks or the Charter's year: claim Day 124 18:00 owing £5,959.92; hearing Day 129 01:06; repossession booked Day 152 18:00 (claim + 49 weeks is Day 151 01:29; a year from the first missed payment is Day 152 18:00)
- **PASS** Mortgage: with the interest met they keep up, so the order is suspended: Day 131 18:00: Possession of Cottage 2 suspended: The Daubeney household are keeping up the payments again, and may stay while they do
- **PASS** An owner kept in their home: invariants hold: none broken, checked every day
- **PASS** Selling up repays the mortgage interest loan: loan £351.69 when they left; repaid £351.69 from the sale of Block of flats 1, ground floor flat a (1 sale entries)
- **PASS** An owner who sells up: invariants hold: none broken, checked every day
- **PASS** Suspended order: back on the payments before the repossession date: Day 19 18:00: Possession of Cottage 2 suspended: The Daubeney household are keeping up the payments again, and may stay while they do
- **PASS** Suspended order: a missed payment brings the bailiffs eight weeks later: missed Day 26 18:00; bailiffs booked Day 31 01:06; came Day 31 02:00
- **PASS** An owner on a suspended order: invariants hold: none broken, checked every day
- **PASS** Family: relatives take them in only with room: the other Ashby household is 4 in a home for 4: The Ashby household left the village: no home they could take and no family to stay with
- **PASS** Family: a single person with nowhere else moves in with relatives: The Ashby household moved in with their relatives, The Elsworth household, at Cottage 1: no priority need, so no temporary accommodation; now one of 3 at Cottage 1
- **PASS** A tenant who moves in with family: invariants hold: none broken, checked every day
- **PASS** Housing support needs homes with owners: REFUSED benefits for rent and mortgages need homes with owners (tenure is off)
- **PASS** Rent rules and prevention need housing support; worlds without it save as before: REFUSED a prevention service needs housing support on; REFUSED rent rules need housing support on; no housing chunk saved
- **PASS** Council tax reduction: 80% off for working-age claimants: council tax £28 a week; reduction £22.40; the family paid ["£5.60"]
- **PASS** Creative: no benefits paperwork; households fare exactly as before: housing support on; it acts in Management (in Creative state support meets housing costs in full); panel: Housing support: acts in Management only (state support meets housing costs in full)

In the village over 12 days with one family out of work: Universal Credit £782.74, Pension Credit £0, Housing Benefit £0, council tax reduction £44.80; £782.74 in all.

## A single tenant out of work

- Day 8 06:00: The Bellamy household (ages 50), £6,278.52 saved; Rents Cottage 4 from a landlord: £385.91 a week
- Day 15 03:00: panel: Rents Cottage 4 from a landlord: £385.91 a week; Benefits a week: Universal Credit £232.05, £22.40 off council tax; Help with rent £135.00 of £385.91: £250.91 a week to find
- Day 265 03:00: savings gone: the rent is no longer paid in full
- Day 265 03:00: panel: Rents Cottage 4 from a landlord: £385.91 a week (£94.68 behind); Benefits a week: Universal Credit £233.05, £22.40 off council tax; Help with rent £135.00 of £385.91: £250.91 a week to find
- Day 275 23:59: £259.54 behind; now £5,246.18 behind (set directly: at this rate three months would take until about day 480)
- Day 278 18:00: The Bellamy household's landlord served notice on Cottage 4: £5,411.04 of rent owed, three months or more (Ground 8; four weeks)
- Day 281 02:00: The Bellamy household's landlord went to court for Cottage 4: the hearing in eight weeks
- Day 286 02:00: Possession of Cottage 4 ordered against The Bellamy household (Ground 8): the bailiffs Day 294 23:14
- Day 295 02:00: The bailiffs came to Cottage 4: The Bellamy household must leave
- Day 295 02:00: The Bellamy household left the village: no home they could take and no family to stay with

## A family into temporary accommodation

- Day 8 06:00: The Pennock household (ages 38, 37, 3), £5,436 saved; Rents Cottage 5 from a landlord: £385.91 a week
- Day 8 06:00: starts £10,645.78 behind (set directly)
- Day 12 18:00: The Pennock household's landlord served notice on Cottage 5: £5,391.88 of rent owed, three months or more (Ground 8; four weeks)
- Day 15 02:00: The Pennock household's landlord went to court for Cottage 5: the hearing in eight weeks
- Day 20 02:00: Possession of Cottage 5 ordered against The Pennock household (Ground 8): the bailiffs Day 28 23:14
- Day 29 02:00: The bailiffs came to Cottage 5: The Pennock household must leave
- Day 29 02:00: The Pennock household were placed in temporary accommodation at Terrace pair 3, left house: the council pays £415.60 a week, and keeps the next council home that fits for them
- Day 40 03:00: panel: In temporary accommodation at Terrace pair 3, left house: £167.31 a week to the parish; Benefits a week: Universal Credit £391.37, £22.40 off council tax; In temporary accommodation since Day 29 02:00 (charged £167.31 a week; the council pays £415.60), waiting for a council home
- Day 50 03:00: the parish council lets its homes at Affordable Rent (80% of the market rent) from the next new let; tenancies keep their rent
- Day 60 03:00: the parish bought 2 homes at Terrace pair 4 to let at social rent; social rent grant £260,000 from Homes England (2 homes let at social rent, £130,000 each); public works £494,742 from the parish (parish now £736,346.02)
- Day 61 02:00: The Pennock household moved from temporary accommodation to Terrace pair 4, left house: the council's duty ends
- Day 62 03:00: the parish council lets its homes at social rent from the next new let; tenancies keep their rent
- Day 62 03:00: panel: Council tenant at Terrace pair 4, left house: £271.75 a week to the parish; Benefits a week: Universal Credit £423.46, £22.40 off council tax; The benefit cap takes £72.35 a week

## A family no longer in need

- Day 8 06:00: The Pennock household (ages 38, 37, 3), £5,436 saved; Rents Cottage 5 from a landlord: £385.91 a week
- Day 12 18:00: The Pennock household's landlord served notice on Cottage 5: £5,391.88 of rent owed, three months or more (Ground 8; four weeks)
- Day 15 02:00: The Pennock household's landlord went to court for Cottage 5: the hearing in eight weeks
- Day 20 02:00: Possession of Cottage 5 ordered against The Pennock household (Ground 8): the bailiffs Day 28 23:14
- Day 29 02:00: The bailiffs came to Cottage 5: The Pennock household must leave
- Day 29 02:00: The Pennock household were placed in temporary accommodation at Terrace pair 3, left house: the council pays £415.60 a week, and keeps the next council home that fits for them
- Day 33 03:00: they inherit £20,000 (set directly)
- Day 34 02:00: The Pennock household left temporary accommodation for a private let in the towns: with over £16,000 saved they are no longer in housing need

## A family placed in the towns

- Day 8 06:00: The Pennock household (ages 38, 37, 3), £5,436 saved; Rents Cottage 5 from a landlord: £385.91 a week
- Day 8 06:00: the parish council runs a homelessness prevention service: an officer a day a week (£144.47 a week) and a fund for arrears
- Day 8 06:00: starts £10,645.78 behind (set directly)
- Day 12 18:00: The Pennock household's landlord served notice on Cottage 5: £5,391.88 of rent owed, three months or more (Ground 8; four weeks)
- Day 13 02:00: The prevention service could not save The Pennock household's tenancy at Cottage 5: £391.37 a week coming in against £500.71 going out, so clearing the arrears would not last, and no home they can take is free
- Day 15 02:00: The Pennock household's landlord went to court for Cottage 5: the hearing in eight weeks
- Day 20 02:00: Possession of Cottage 5 ordered against The Pennock household (Ground 8): the bailiffs Day 28 23:14
- Day 29 02:00: The bailiffs came to Cottage 5: The Pennock household must leave
- Day 29 02:00: The Pennock household were placed in temporary accommodation in the towns: no empty home in the village; the council pays £415.60 a week

## A tenant saved by the prevention fund

- Day 8 06:00: The Bellamy household (ages 50), £6,278.52 saved; Rents Cottage 4 from a landlord: £385.91 a week
- Day 8 06:00: in work at £1,024.80 a week; starts £12,513.10 behind from a spell out of work (set directly)
- Day 12 18:00: The Bellamy household's landlord served notice on Cottage 4: £5,725.79 of rent owed, three months or more (Ground 8; four weeks)
- Day 13 02:00: The prevention service cleared The Bellamy household's arrears on Cottage 4 (£5,725.79): they keep their home

## A family moved before the bailiffs

- Day 8 06:00: The Pennock household (ages 38, 37, 3), £5,436 saved; Rents Cottage 5 from a landlord: £385.91 a week
- Day 8 06:00: starts £10,645.78 behind (set directly)
- Day 12 18:00: The Pennock household's landlord served notice on Cottage 5: £5,391.88 of rent owed, three months or more (Ground 8; four weeks)
- Day 13 02:00: The prevention service helped The Pennock household move from Cottage 5 to Terrace pair 3, left house before the bailiffs came

## An owner kept in their home

- Day 8 06:00: The Daubeney household (ages 43, 45, 12, 14, 13), £2,610.75 saved; Owns Cottage 2 with a mortgage: £433.20 a week, £327,252.55 still owed of £327,252.55
- Day 104 03:00: panel: Owns Cottage 2 with a mortgage: £433.20 a week, £304,793.39 still owed of £327,252.55; Benefits a week: Universal Credit £372.33, mortgage interest £140.76 (a loan, paid to the lender), £22.40 off council tax; Owes £140.76 for mortgage interest support, repaid when the home is sold
- Day 120 23:59: now £7,394.82 behind (set directly)
- Day 124 18:00: The Daubeney household's lender went to court for Cottage 2: £5,959.92 of payments owed
- Day 129 02:00: Possession of Cottage 2 ordered against The Daubeney household: repossession Day 152 18:00
- Day 131 18:00: Possession of Cottage 2 suspended: The Daubeney household are keeping up the payments again, and may stay while they do

## An owner who sells up

- Day 8 06:00: The Juby household (ages 29, 33), £2,859.92 saved; Owns Block of flats 1, ground floor flat a with a mortgage: £238.88 a week, £180,458 still owed of £180,458
- Day 120 23:59: panel: Owns Block of flats 1, ground floor flat a with a mortgage: £238.88 a week, £163,551.03 still owed of £180,458; Benefits a week: Universal Credit £153.92, mortgage interest £115.11 (a loan, paid to the lender), £22.40 off council tax; Owes £351.69 for mortgage interest support, repaid when the home is sold
- Day 121 03:00: they decide to move away for work (set directly): true

## An owner on a suspended order

- Day 8 06:00: The Daubeney household (ages 43, 45, 12, 14, 13), £2,610.75 saved; Owns Cottage 2 with a mortgage: £433.20 a week, £327,252.55 still owed of £327,252.55
- Day 8 06:00: starts £8,458.95 behind (set directly)
- Day 12 18:00: The Daubeney household's lender went to court for Cottage 2: £6,187.24 of payments owed
- Day 17 02:00: Possession of Cottage 2 ordered against The Daubeney household: repossession Day 40 18:00
- Day 17 03:00: back looking for work; built Joiner's workshop 1
- Day 19 18:00: Possession of Cottage 2 suspended: The Daubeney household are keeping up the payments again, and may stay while they do
- Day 21 03:00: out of work again
- Day 26 18:00: The Daubeney household missed a payment under a suspended order: the bailiffs are booked for Day 31 01:06
- Day 31 02:00: The bailiffs came to Cottage 2: The Daubeney household must leave (repossessed; the home is to be sold)
- Day 31 02:00: The Daubeney household were placed in temporary accommodation in the towns: no empty home in the village; the council pays £415.60 a week

## A tenant who moves in with family

- Day 8 06:00: The Ashby household (ages 57), £8,281.02 saved; Rents Block of flats 1, first floor flat b from a landlord: £331.50 a week
- Day 8 06:00: parent of the 37-year-old at Cottage 1, 2 in a home for 5 (set directly)
- Day 8 06:00: starts £12,756.27 behind (set directly)
- Day 12 18:00: The Ashby household's landlord served notice on Block of flats 1, first floor flat b: £4,655.50 of rent owed, three months or more (Ground 8; four weeks)
- Day 15 02:00: The Ashby household's landlord went to court for Block of flats 1, first floor flat b: the hearing in eight weeks
- Day 20 02:00: Possession of Block of flats 1, first floor flat b ordered against The Ashby household (Ground 8): the bailiffs Day 28 23:14
- Day 29 02:00: The bailiffs came to Block of flats 1, first floor flat b: The Ashby household must leave
- Day 29 02:00: The Ashby household moved in with their relatives, The Elsworth household, at Cottage 1: no priority need, so no temporary accommodation

## Village panel (the family's village, day 64)

- Benefits last week: Universal Credit to 1 household(s) (£423.46), Pension Credit or Housing Benefit to 0 (£0.00), council tax reduction £22.40
- Possession: 0 open; so far 1 notice(s), 1 claim(s), 1 order(s), 0 suspended, 0 dropped; 1 evicted (0 repossessed)
- Homelessness: 0 kept their home (prevention fund), 0 moved before the bailiffs, 0 rehoused on the day, 1 placed in temporary accommodation here, 0 in the towns, 0 with family, 0 left the village
- the parish council: social rent on new lets; statutory duties only
- Day 61 02:00: The Pennock household moved from temporary accommodation to Terrace pair 4, left house: the council's duty ends
- Day 29 02:00: The Pennock household were placed in temporary accommodation at Terrace pair 3, left house: the council pays £415.60 a week, and keeps the next council home that fits for them
- Day 29 02:00: The bailiffs came to Cottage 5: The Pennock household must leave

State hash (the family's village, day 64): 9df795448513860b
