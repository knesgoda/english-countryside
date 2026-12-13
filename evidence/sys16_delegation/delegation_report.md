# Section 49: delegates who run a council within limits you set (g2-delegation v1)

Build: ec_headless 0.1.0 (0d2ebee, release, linux x86_64). Wall time: 303.64ms.

SYS-16 "Modes and automation": a council can be handed to a delegate with powers (school places, council homes, the prevention service), a limit for one decision and a budget for a villager year. Decisions over the limit come to you as requests; decisions outside its powers, its area, its budget or its council's money are not taken, and it says why. Run it: `cargo run --release -p ec_headless -- delegation`.

## Checks: 14 of 14

- **PASS** Delegation is off in older worlds and refuses what makes no sense: no `delegation` chunk in the shared-school world's save; refused: REFUSED there is no village 7; REFUSED there is no power 8; REFUSED a spending limit cannot be less than nothing; REFUSED there is no request 0; REFUSED the village keeps no parish accounts (its economy is off)
- **PASS** The preview shows who would decide, the budget, the policies and the next meeting: Brookside Parish Council proposes Village school 1: 30 more places (6 for Netherby Parish Council) for £686,926.50: its share £549,541.20, Netherby Parish Council's £137,385.30; waiting for Netherby Parish Council to agree. Then: Netherby Parish Council: now run by you / Would be run by a delegate under the region's defaults: school places, council homes and the prevention service, up to £100,000 a decision, £500,000 a villager year / Budget: £2,996,208.12 in hand; last week £3,158 in, £11.40 out; its delegate has spent £0 this villager year / Policies: rent rules and council tax stay yours / It would ask you to agree to 30 more places at Village school 1 (6 of them its own; its share £137,385.30) (10 of its children are waiting for a place; £137,385.30 is over its limit of £100,000 for one decision)
- **PASS** Over its limit for one decision, the delegate asks you; you approve and the places open: Netherby Parish Council is run by a delegate under the region's defaults: school places, council homes and the prevention service, up to £100,000 a decision and £500,000 a villager year; it meets each payday. Netherby's share is £137,385.30, over the defaults' £100,000 a decision: request 0: agree to 30 more places at Village school 1 (6 of them its own; its share £137,385.30) (10 of its children are waiting for a place; £137,385.30 is over its limit of £100,000 for one decision); nothing was decided or paid while it waited. You approved request 0: Netherby Parish Council agrees: 30 more places at Village school 1; public works £549,541.20 from Brookside Parish Council (now £2,319,348.63); public works £137,385.30 from Netherby Parish Council (now £2,861,916.56); Village school 1 now has 150 places and 3 teachers' posts
- **PASS** You decline the request: Netherby's council says no; places, the waiting list and the agreement stay as they were: You declined request 0: Netherby Parish Council declines 30 more places at Village school 1: nothing is built or paid; Village school 1 keeps its 120 places and its waiting list (10), and the agreement goes on as before. Eight days on: 120 places, the same 10 children waiting, Netherby still paying for its 6 kept places (1 payday(s)); its delegate did not ask again
- **PASS** Raised regional defaults: the delegate agrees on its own, as the preview said; its own assignment overrides the defaults: the region's delegates: school places, council homes and the prevention service, up to £250,000 a decision and £1,000,000 a villager year. At the meeting: Netherby Parish Council's delegate decided: Netherby Parish Council agrees: 30 more places at Village school 1; public works £549,541.20 from Brookside Parish Council (now £2,319,348.63); public works £137,385.30 from Netherby Parish Council (now £2,861,916.56); Village school 1 now has 150 places and 3 teachers' posts (10 of its children are waiting for a place). Netherby paid £137,385.30 (its share; balance £2,996,208.12 to £2,861,916.56), £137,385.30 spent this villager year. With its own limit of £50,000 a decision it asked instead
- **PASS** With no need, the delegate declines: nothing is built or paid: Netherby Parish Council's delegate decided: Netherby Parish Council declines 30 more places at Village school 1: nothing is built or paid; Village school 1 keeps its 120 places and its waiting list (0), and the agreement goes on as before (none of its children are waiting and 24 of its 40 places are free)
- **PASS** A delegate without the power does nothing and says why; the proposal and the ledger are as if it never met: Netherby Parish Council's delegate did not agree to 30 more places at Village school 1 (6 of them its own; its share £137,385.30): school places is not one of its powers (it has council homes and the prevention service). Nothing was paid or changed. The same world run without a delegate has the same ledger (4785 entries), balances, proposal and places
- **PASS** Outside its council's area: refused with the reason, once, and nothing changes: Netherby Parish Council's delegate did not propose more places at Village school 1 for its 10 waiting children: Village school 1 is run by Brookside Parish Council: only that council can propose more places there. Nothing was paid or changed
- **PASS** Over its budget for the villager year: not done, and nothing paid: Netherby Parish Council's delegate did not agree to 30 more places at Village school 1 (6 of them its own; its share £137,385.30): £137,385.30 is more than the £100,000 left of its £100,000 for this villager year. Nothing was paid or changed
- **PASS** Both councils delegated: Brookside's delegate proposes places for the waiting children and Netherby's agrees at the same meeting: 10 children waiting; 30 places at Village school 1 (10 for Netherby), Built; a week on 10 of them have places. Brookside's delegate spent £457,951, Netherby's £228,975.50
- **PASS** Creative: the delegates do not meet; the subsidy covers it: 0 meetings, 0 decisions
- **PASS** Saves: a request waiting reloads exactly and runs on the same; taking the council back lapses it: hashes f348ba6d6ed9f721 / f348ba6d6ed9f721 nine days on; Netherby Parish Council is run by you again; 1 request(s) from its delegate lapse
- **PASS** Council homes: a family in temporary accommodation; the delegate asks to buy the cheapest empty home that fits, you approve, they move in: request 0: buy 1 empty home at Terrace pair 3 for social rent (£117,371) (The Pennock household are in temporary accommodation at Terrace pair 3, left house (£415.60 a week to the council) and no council home fits them; £117,371 is over its limit of £100,000 for one decision); You approved request 0: the parish bought 1 home at Terrace pair 3 to let at social rent; social rent grant £130,000 from Homes England (1 home let at social rent, £130,000 each); public works £247,371 from the parish (parish now £853,098.93); now at Terrace pair 3, right house
- **PASS** Prevention: the delegate starts the service when a family faces losing its home; after you close it, it leaves it to you for a villager year: the parish's delegate decided: the parish council runs a homelessness prevention service: an officer a day a week (£144.47 a week) and a fund for arrears (a household in its area faces losing its home); then the parish council closes its prevention service: it meets only the statutory duties; a week later the service is still closed

## The preview before handing Netherby's council to a delegate

- Netherby Parish Council: now run by you
- Would be run by a delegate under the region's defaults: school places, council homes and the prevention service, up to £100,000 a decision, £500,000 a villager year
- Budget: £2,996,208.12 in hand; last week £3,158 in, £11.40 out; its delegate has spent £0 this villager year
- Policies: rent rules and council tax stay yours
- It would ask you to agree to 30 more places at Village school 1 (6 of them its own; its share £137,385.30) (10 of its children are waiting for a place; £137,385.30 is over its limit of £100,000 for one decision)

## Netherby's delegate under the region's defaults

- Day 19 18:00: Netherby Parish Council's delegate asks you (request 0): agree to 30 more places at Village school 1 (6 of them its own; its share £137,385.30) (10 of its children are waiting for a place; £137,385.30 is over its limit of £100,000 for one decision)
- Day 19 19:00: You approved request 0: Netherby Parish Council agrees: 30 more places at Village school 1; public works £549,541.20 from Brookside Parish Council (now £2,319,348.63); public works £137,385.30 from Netherby Parish Council (now £2,861,916.56); Village school 1 now has 150 places and 3 teachers' posts

## Netherby's delegate under raised defaults

- Day 19 18:00: Netherby Parish Council's delegate decided: Netherby Parish Council agrees: 30 more places at Village school 1; public works £549,541.20 from Brookside Parish Council (now £2,319,348.63); public works £137,385.30 from Netherby Parish Council (now £2,861,916.56); Village school 1 now has 150 places and 3 teachers' posts (10 of its children are waiting for a place)

## Netherby's delegate with places to spare

- Day 19 18:00: Netherby Parish Council's delegate decided: Netherby Parish Council declines 30 more places at Village school 1: nothing is built or paid; Village school 1 keeps its 120 places and its waiting list (0), and the agreement goes on as before (none of its children are waiting and 24 of its 40 places are free)

## Netherby's delegate without the school power

- Day 19 18:00: Netherby Parish Council's delegate did not agree to 30 more places at Village school 1 (6 of them its own; its share £137,385.30): school places is not one of its powers (it has council homes and the prevention service). Nothing was paid or changed

## Netherby's delegate and Brookside's school

- Day 19 18:00: Netherby Parish Council's delegate did not propose more places at Village school 1 for its 10 waiting children: Village school 1 is run by Brookside Parish Council: only that council can propose more places there. Nothing was paid or changed

## Both councils run by delegates

- Day 19 18:00: Brookside Parish Council's delegate decided: Brookside Parish Council proposes Village school 1: 30 more places (10 for Netherby Parish Council) for £686,926.50: its share £457,951, Netherby Parish Council's £228,975.50; waiting for Netherby Parish Council to agree (10 children are waiting for a place there)
- Day 19 18:00: Netherby Parish Council's delegate decided: Netherby Parish Council agrees: 30 more places at Village school 1; public works £457,951 from Brookside Parish Council (now £2,410,938.83); public works £228,975.50 from Netherby Parish Council (now £2,770,326.36); Village school 1 now has 150 places and 3 teachers' posts (10 of its children are waiting for a place)

## The parish council's delegate and a family in temporary accommodation

- Day 33 18:00: the parish's delegate asks you (request 0): buy 1 empty home at Terrace pair 3 for social rent (£117,371) (The Pennock household are in temporary accommodation at Terrace pair 3, left house (£415.60 a week to the council) and no council home fits them; £117,371 is over its limit of £100,000 for one decision)
- Day 33 23:59: You approved request 0: the parish bought 1 home at Terrace pair 3 to let at social rent; social rent grant £130,000 from Homes England (1 home let at social rent, £130,000 each); public works £247,371 from the parish (parish now £853,098.93)

## The parish council's delegate and the prevention service

- Day 12 18:00: the parish's delegate decided: the parish council runs a homelessness prevention service: an officer a day a week (£144.47 a week) and a fund for arrears (a household in its area faces losing its home)
- Day 19 18:00: the parish's delegate did not start the homelessness prevention service (an officer a day a week, £144.47 a week, £288.94 to the end of the villager year): you made that decision for the parish yourself: it leaves the prevention service to you until day 41. Nothing was paid or changed

## Village panel (a request waiting)

- Brookside Parish Council: run by you
- Netherby Parish Council: run by its delegate (school places, council homes and the prevention service, up to £100,000 a decision; £0 of £500,000 spent this villager year)
- Waiting for you, request 0: agree to 30 more places at Village school 1 (6 of them its own; its share £137,385.30) (10 of its children are waiting for a place; £137,385.30 is over its limit of £100,000 for one decision)
- Day 19 18:00: Netherby Parish Council's delegate asks you (request 0): agree to 30 more places at Village school 1 (6 of them its own; its share £137,385.30) (10 of its children are waiting for a place; £137,385.30 is over its limit of £100,000 for one decision)
