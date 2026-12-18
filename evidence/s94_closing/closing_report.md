# Section 94: demolishing shops, pubs and workshops

Build: ec_headless 0.1.0 (258ee5e, release, linux x86_64). Wall time: 62.71ms.

GP-094 "Selective demolition", part 2: premises whose business is wound down as they come down. The region of Section 42 (seed 0xec370001) in Creative, two workshops and a shop with a flat built in Thornley, a day to hire; at midnight the pub, the new shop and a workshop come down, then a week runs. Run it: `cargo run --release -p ec_headless -- closing`.

## Checks: 8 of 8

- **PASS** Refused with the reason: people living above the shop; a school (public buildings not yet): Err("2 people live at Village shop 1"); Err("Village school 1 is a public building: for now only homes, shops, pubs, workshops, carriers' yards, post offices and churches can be demolished")
- **PASS** The pub comes down: what it had in hand goes to its owner, and its staff are out of work and looking: "demolished Pub 1; its business closed: £198.00 in hand to The Pitman household, 1 person out of work; public works £15,360 (Creative: paid by the subsidy)"; £198.00 in hand, £198.00 to the owner; staff [ResidentId(1)]
- **PASS** The shop comes down: its stock is sold off, nothing stays on order, its till is emptied and its staff are out of work: "demolished Village shop 4; its business closed: 40 units of stock sold off; public works £23,040 (Creative: paid by the subsidy)"; 40 units on the shelf, 40 sold off; 0 on its staff
- **PASS** A workshop comes down: wages worked (if any) are paid there and then, nothing is left owing, and its staff are out of work: "demolished Joiner's workshop 1; its business closed: £119.00 in hand to The Whitlock household, 1 person out of work; public works £11,200 (Creative: paid by the subsidy)"; wages owed before: false; paid at closing £0.00
- **PASS** A week on: nobody is hired there or goes there: 0 hired, 0 hourly sightings of anyone there or on the way
- **PASS** A week on: no rates, wages, drawings or orders on the closed businesses' books: 0 ledger entries [], 0 orders
- **PASS** Those laid off look for work again, and some find it: 1 of 2 in work again a week on
- **PASS** Money and stock are still conserved, and every account agrees with the ledger: []

## What the game said

- demolished Pub 1; its business closed: £198.00 in hand to The Pitman household, 1 person out of work; public works £15,360 (Creative: paid by the subsidy)
- demolished Village shop 4; its business closed: 40 units of stock sold off; public works £23,040 (Creative: paid by the subsidy)
- demolished Joiner's workshop 1; its business closed: £119.00 in hand to The Whitlock household, 1 person out of work; public works £11,200 (Creative: paid by the subsidy)
