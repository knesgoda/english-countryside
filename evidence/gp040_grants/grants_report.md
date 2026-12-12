# Section 38: government grants (gp040-grants v1)

Build: ec_headless 0.1.0 (a95c9c8, release, linux x86_64). Wall time: 251.72ms.

GP-040: "Offer eligible project funding for restoration, transport, housing or environment with tracked conditions and transfers." With grants on and public works in Management, a public work a scheme covers is offered its grant with its price; the grant is paid into the council's account when the work goes ahead, and its conditions are kept until its term is up. Run it: `cargo run --release -p ec_headless -- grants`.

## Checks: 13 of 13

- **PASS** A grant is offered with the price, before anything is built: Netherby's school, previewed: "would cost £1,492,608, less a basic need grant for school places of £228,975.50 from the Department for Education (10 places short: 16 children, 10 expected from 26 homes, for 6 places): Netherby Parish Council pays £1,263,632.50 and has £2,996,208.12". Netherby Parish Council: 26 homes (expected to yield 10 pupils), 16 children of school age living there, 6 places: 10 short. The grant is the places short at what a new place costs (£22,897.55 each)
- **PASS** A council short of school places gets the Department for Education's basic need grant: built Village school 2; basic need grant for school places £228,975.50 from the Department for Education (10 places short: 16 children, 10 expected from 26 homes, for 6 places); public works £1,492,608 from Netherby Parish Council (now £1,732,575.62). Netherby Parish Council was paid £228,975.50 and paid the full £1,492,608: the school cost it £1,263,632.50 (84% of its price); without grants it cost £1,492,608. The grant's conditions: conditions until year 51
- **PASS** A council with places to spare gets no grant: Brookside Parish Council: 40 homes (expected to yield 16 pupils), 26 children of school age living there, 114 places: 0 short. A second school for Brookside, on the road north: no grant offered ("would cost £1,492,608 (Brookside Parish Council has £2,864,053.22)")
- **PASS** Growing a shared school: each council's share less its own basic need grant: Netherby Parish Council agrees: 30 more places at Village school 1; public works £549,541.20 from Brookside Parish Council (now £2,314,512.02); basic need grant for school places £137,385.30 from the Department for Education (10 places short: 16 children, 10 expected from 26 homes, for 6 places); public works £137,385.30 from Netherby Parish Council (now £2,996,208.12); Village school 1 now has 150 places and 3 teachers' posts. Netherby's share of £137,385.30 for its 6 places came back as a grant of £137,385.30 (it is short of places); Brookside paid £549,541.20 for its 24 with none (it is not)
- **PASS** A new bus stop gets the county's shelter grant: built Bus stop 1; bus shelter grant £15,000 from the county (a new shelter); public works £15,000 from Netherby Parish Council (now £1,732,575.62): the county paid £15,000 of its £15,000 (up to £15,000 a site; the council owns and looks after it)
- **PASS** The village panel shows the grants, what they are for and their conditions: County start-up grant: £6,000,000 | Government grants: £243,975.50 on 2 job(s), £243,975.50 still under conditions | School places for Brookside Parish Council: 114 for 26 children (26 living there, 16 expected from 40 homes): none short | School places for Netherby Parish Council: 126 for 16 children (16 living there, 10 expected from 26 homes): none short | Last grant: £15,000 from the county for Bus stop (a new shelter): conditions until year 16
- **PASS** Same run, same result; a save holds the grants: Saved after the school and bus stop; the run on from the save and a fresh run both end with hash 432a848e8dfe43c1. Grants are one-off money in the councils' books, like the start-up grant (T-19)
- **PASS** Grants off: nothing is offered, paid or saved; every earlier world is unchanged: With grants off (every world made before this section) the same school is offered nothing and paid in full, no grants chunk is saved and no capital grant reaches the ledger; every earlier report's hashes are checked against the main branch
- **PASS** Invariants hold (two villages): No violations: people, money, stock and grant records
- **PASS** A council that can afford the rest builds with the grant; without it, the work waits: Section 24's new village (7 homes, 3 pupils expected, no school yet) has £1,458,261.68 and a school costs £1,492,608. Without grants: "the parish cannot afford it: Village school costs £1,492,608 and the parish has £1,458,261.68". With them: "built Village school 1; basic need grant for school places £68,692.65 from the Department for Education (3 places short: 0 children, 3 expected from 7 homes, for 0 places); public works £1,492,608 from the parish (parish now £34,346.33)"
- **PASS** A flood wall that better protects homes gets Defra's grant, up to the national cost a property: Flood wall 1, 159 m, 1.00 m high built; holds Hazel Brook to 1.60 m above its bed; flood gates where it crosses Footpath 3, Road 3, Service lane 4; flood defence grant £65,835 from Defra (7 properties better protected, at most £9,405 each); public works £360,932.97 from the parish (parish now £2,721,610.74). Behind it 7 ground floors are better protected (Cottage 7, Terrace pair 17, left house, Terrace pair 17, right house, Village shop 3, Joiner's workshop 1, Cottage 8, Cottage 9): Defra pays all of the first £3m of a new defence, here up to £9,405 a property, £65,835 in all; the parish paid £295,097.97 of £360,932.97. The same wall stopping short on the meadow protects none and is offered nothing: "would build Flood wall 1, 93 m, 1.00 m high; holds Hazel Brook to 0.60 m (its open ends stand on low ground: tie them into higher ground to hold it to 1.60 m); flood gates on Road 3, Service lane 4; would cost £210,054.86 (the parish has £3,016,708.71)"
- **PASS** Flood guards for a home at risk are paid in full; up on the plain, or behind the wall, they are not: flood guards fitted to Cottage 7 (1 door and airbricks): they keep out water to 0.60 m against the walls; property flood resilience grant £3,292.89 from Defra (its ground floor is at risk of flooding); public works £3,292.89 from the parish (parish now £3,016,708.71) before the wall: Defra's property flood resilience grant paid £3,292.89 of £3,292.89. Cottage 1 stands up on the plain: "would cost £3,292.89 (the parish has £2,721,610.74)". Behind the new wall Cottage 7 is held safe to its floor and is offered nothing
- **PASS** Taking a grant-funded wall down early repays the rest of the grant, or waits: 2 days after it was built: "Flood wall 1 taken down; the parish repaid £65,740.95 of its flood defence grant to Defra (it was to stand until year 51)" (£65,740.95 of the £65,835 grant: its 50 villager years less the 2 days it stood). A parish with £10 left after building it: "the parish cannot take Flood wall 1 down: it would repay £65,835 of its flood defence grant (it was to stand until year 51) and the parish has £10"

## School places before Netherby builds its school

- Netherby Parish Council: 26 homes (expected to yield 10 pupils), 16 children of school age living there, 6 places: 10 short
- Brookside Parish Council: 40 homes (expected to yield 16 pupils), 26 children of school age living there, 114 places: 0 short

## Grants paid (2026 money)

| What | Scheme | Why | Price | Grant | The council paid | Conditions |
|---|---|---|---|---|---|---|
| Village school | basic need grant for school places (the Department for Education) | 10 places short: 16 children, 10 expected from 26 homes, for 6 places | £1,492,608 | £228,975.50 | £1,263,632.50 | conditions until year 51 |
| Village school 1: 30 more places (Netherby Parish Council's share) | basic need grant for school places (the Department for Education) | 10 places short: 16 children, 10 expected from 26 homes, for 6 places | £137,385.30 | £137,385.30 | £0 | conditions until year 51 |
| Bus stop | bus shelter grant (the county) | a new shelter | £15,000 | £15,000 | £0 | conditions until year 16 |
| Flood wall 1, 159 m, 1.00 m high | flood defence grant (Defra) | 7 properties better protected, at most £9,405 each | £360,932.97 | £65,835 | £295,097.97 | conditions until year 51 |
| flood guards for Cottage 7 | property flood resilience grant (Defra) | its ground floor is at risk of flooding | £3,292.89 | £3,292.89 | £0 | conditions until year 21 |

## Village panel (Netherby built)

- Public works (Management): this week £1,507,608, last week £0, in all £1,960,648 on 5 job(s)
- Infrastructure levy from new homes and shops: this week £0, in all £297,440.64
- County start-up grant: £6,000,000
- Last job: Bus stop for £15,000
- The parish can afford about 3540 m of street now
- Government grants: £243,975.50 on 2 job(s), £243,975.50 still under conditions
- School places for Brookside Parish Council: 114 for 26 children (26 living there, 16 expected from 40 homes): none short
- School places for Netherby Parish Council: 126 for 16 children (16 living there, 10 expected from 26 homes): none short
- Last grant: £15,000 from the county for Bus stop (a new shelter): conditions until year 16

## Messages

- built Village school 2; basic need grant for school places £228,975.50 from the Department for Education (10 places short: 16 children, 10 expected from 26 homes, for 6 places); public works £1,492,608 from Netherby Parish Council (now £1,732,575.62)
- Netherby Parish Council agrees: 30 more places at Village school 1; public works £549,541.20 from Brookside Parish Council (now £2,314,512.02); basic need grant for school places £137,385.30 from the Department for Education (10 places short: 16 children, 10 expected from 26 homes, for 6 places); public works £137,385.30 from Netherby Parish Council (now £2,996,208.12); Village school 1 now has 150 places and 3 teachers' posts
- built Bus stop 1; bus shelter grant £15,000 from the county (a new shelter); public works £15,000 from Netherby Parish Council (now £1,732,575.62)
- built Village school 1; basic need grant for school places £68,692.65 from the Department for Education (3 places short: 0 children, 3 expected from 7 homes, for 0 places); public works £1,492,608 from the parish (parish now £34,346.33)
- Flood wall 1, 159 m, 1.00 m high built; holds Hazel Brook to 1.60 m above its bed; flood gates where it crosses Footpath 3, Road 3, Service lane 4; flood defence grant £65,835 from Defra (7 properties better protected, at most £9,405 each); public works £360,932.97 from the parish (parish now £2,721,610.74)
- flood guards fitted to Cottage 7 (1 door and airbricks): they keep out water to 0.60 m against the walls; property flood resilience grant £3,292.89 from Defra (its ground floor is at risk of flooding); public works £3,292.89 from the parish (parish now £3,016,708.71)
- Flood wall 1 taken down; the parish repaid £65,740.95 of its flood defence grant to Defra (it was to stand until year 51)

State hash (two villages): 432a848e8dfe43c1
