# T-22 G1: shops with homes above them, in both reference worlds

- Fixture: t22-mixed-use v1 on g1-paired-worlds v1 (village seed 0xEC0000220001, dense district seed 0xEC0000220002)
- Build: ec_headless 0.1.0 (5481966, release, linux x86_64)
- Wall time: 684.46ms
- Checks: 20 of 20 pass

Two towns laid out on a blank map with ordinary build commands and filled by arriving households: a village of cottages and terraces with two village shops (a flat over each), and a dense district of blocks of flats and corner shops (two flats over each). Each world is audited as built, then watched through one weekday. Stairs take 10 s a storey (13 m of level walking each; provisional).

| Result | Check | Detail |
|---|---|---|
| PASS | Village: built from a blank map with ordinary commands, every home filled | 90 people in 41 households, 28 buildings, filled in 1 days; 0 commands refused, 0 homes empty |
| PASS | Village: ways cross only at a junction, or pass at least 4.5 m apart in height | 122 ways; 1 pairs meet in plan away from a shared node, 1 of them one over the other; 3 road junctions all with records |
| PASS | Village: upstairs homes are reached only by stairs, 10 s a storey | 2 upstairs units up to floor 1, 2 flights of stairs |
| PASS | Village: shops and the homes above them keep separate occupants and doors | 2 buildings with a shop and homes; 2 households live over a shop (1 people work in the shop below their home); shop front, home door and goods door are all different, and home to shop is by the street |
| PASS | Village: only sales, wages and an owner's money pass between a shop's books and a household's | every entry between the two since the town was founded: owner's investment x2 (25380), retail sale x88 (118788) |
| PASS | Village: everyone walking down from upstairs reaches each landing, and the street door, 10 s a storey after setting off | 2 walks down watched with 4 position checks; 4 walks used stairs, 4 flights in all |
| PASS | Village: nobody walks through a shop or a goods door to get somewhere else | 143 walks |
| PASS | Village: shops with homes above trade, and their deliveries come in at the goods door | 148 units sold in 31 sales (2 units to people living over that shop); 9 deliveries, 9 at the goods door |
| PASS | Village: every check on the world holds at the end of the day | 0 problems |
| PASS | Dense district: built from a blank map with ordinary commands, every home filled | 3244 people in 1504 households, 295 buildings, filled in 2 days; 0 commands refused, 0 homes empty |
| PASS | Dense district: ways cross only at a junction, or pass at least 4.5 m apart in height | 774 ways; 1 pairs meet in plan away from a shared node, 1 of them one over the other; 11 road junctions all with records |
| PASS | Dense district: upstairs homes are reached only by stairs, 10 s a storey | 1026 upstairs units up to floor 2, 548 flights of stairs |
| PASS | Dense district: shops and the homes above them keep separate occupants and doors | 35 buildings with a shop and homes; 70 households live over a shop (1 people work in the shop below their home); shop front, home door and goods door are all different, and home to shop is by the street |
| PASS | Dense district: only sales, wages and an owner's money pass between a shop's books and a household's | every entry between the two since the town was founded: owner's investment x29 (277390), retail sale x2132 (2782140) |
| PASS | Dense district: everyone walking down from upstairs reaches each landing, and the street door, 10 s a storey after setting off | 2192 walks down watched with 5471 position checks; 4272 walks used stairs, 6568 flights in all |
| PASS | Dense district: nobody walks through a shop or a goods door to get somewhere else | 6553 walks |
| PASS | Dense district: shops with homes above trade, and their deliveries come in at the goods door | 2079 units sold in 473 sales (77 units to people living over that shop); 136 deliveries, 136 at the goods door |
| PASS | Dense district: every check on the world holds at the end of the day | 0 problems |
| PASS | The same audits pass on every other fixture world | G0 acceptance village (100 people): 65 ways, 0 one over another, 1 flights of stairs; T-05 village (daily routine): 31 ways, 0 one over another, 1 flights of stairs; T-30 crossroads: 230 ways, 0 one over another, 0 flights of stairs; T-31 street with a road bridge and a footbridge: 109 ways, 3 one over another, 0 flights of stairs |
| PASS | The audits catch faults put in by hand | 6 of 6 caught |

## Village

- 90 people in 41 households, 28 buildings; watched day: Day 2 (day 2)
- Final state hash: 37269ec348d22939

The followed shop:

- Village shop 1: the shop (Village shop 1) on the ground floor, its goods door at the back (Village shop 1 goods-in)
- Village shop 1, flat above the shop (floor 1, door 3 m up, 10 s of stairs from the street door): The Grocer household: Ann Grocer (41, shopkeeper here), Tom Grocer (44, carter at Carrier's yard 1)
- Staff: Shopkeeper Ann Grocer (lives upstairs); Shop assistant (vacant)

The shopkeeper living upstairs, on the watched day:

- Day 2 06:53:54 sets off from Village shop 1, flat above the shop for Village shop 1: 1 flight(s) of stairs (10 s), 12 m of paths, 6 m of street; due Day 2 06:54:19
- Day 2 19:00:00 sets off from Village shop 1 for Village shop 1, flat above the shop: 1 flight(s) of stairs (10 s), 12 m of paths, 6 m of street; due Day 2 19:00:25

Deliveries to the followed shop:

- Day 2 06:34:38 20 units onto the shelf, the cart standing at the goods door
- Day 2 06:52:34 20 units onto the shelf, the cart standing at the goods door
- Day 2 07:10:30 20 units onto the shelf, the cart standing at the goods door
- Day 2 07:28:26 4 units onto the shelf, the cart standing at the goods door

## Dense district

- 3244 people in 1504 households, 295 buildings; watched day: Day 3 (day 3)
- Final state hash: 80f72a33053c8e2d

The followed shop:

- Corner shop 1: the shop (Corner shop 1) on the ground floor, its goods door at the back (Corner shop 1 goods-in)
- Corner shop 1, first floor flat (floor 1, door 3 m up, 10 s of stairs from the street door): The Patel household: Ravi Patel (45, shopkeeper here), Meera Patel (44, teacher at Village school 2)
- Corner shop 1, second floor flat (floor 2, door 6 m up, 20 s of stairs from the street door): The Hughes household: Owen Hughes (30, shopkeeper at Corner shop 35), Cerys Hughes (29, carter at Carrier's yard 8)
- Staff: Shopkeeper Ravi Patel (lives upstairs)

The shopkeeper living upstairs, on the watched day:

- Day 3 06:53:54 sets off from Corner shop 1, first floor flat for Corner shop 1: 1 flight(s) of stairs (10 s), 12 m of paths, 6 m of street; due Day 3 06:54:19
- Day 3 19:00:00 sets off from Corner shop 1 for Pub 1: 12 m of paths, 66 m of street; due Day 3 19:01:00
- Day 3 19:47:03 sets off from Pub 1 for Corner shop 1, first floor flat: 1 flight(s) of stairs (10 s), 12 m of paths, 72 m of street; due Day 3 19:48:18

Deliveries to the followed shop:

- Day 3 06:32:16 20 units onto the shelf, the cart standing at the goods door
- Day 3 06:33:02 20 units onto the shelf, the cart standing at the goods door
- Day 3 06:35:22 20 units onto the shelf, the cart standing at the goods door
- Day 3 06:36:56 2 units onto the shelf, the cart standing at the goods door
- Day 3 06:40:31 20 units onto the shelf, the cart standing at the goods door

## The same audits on the other fixture worlds

| World | Ways | Meet in plan away from a node | One over another | Road junctions | Flights of stairs | Problems |
|---|---|---|---|---|---|---|
| G0 acceptance village (100 people) | 65 | 0 | 0 | 2 | 1 | 0 |
| T-05 village (daily routine) | 31 | 0 | 0 | 2 | 1 | 0 |
| T-30 crossroads | 230 | 0 | 0 | 2 | 0 | 0 |
| T-31 street with a road bridge and a footbridge | 109 | 3 | 3 | 0 | 0 | 0 |

## Faults put in by hand

Each is something the build commands refuse, written straight into a copy of the village to show the audit catches it.

| Result | Fault | What the audit said |
|---|---|---|
| CAUGHT | A street across another with no junction is caught | Regional road and a street across with no junction meet at (350, 0) without a junction (0 m apart in height) |
| CAUGHT | An upstairs landing joined straight to the street is caught | floor 1 landing at (225, 6) is a landing joined to something other than stairs |
| CAUGHT | Stairs that take only 2 s are caught | Village shop stair takes 2 s, not 10 s |
| CAUGHT | Stock taken from a shop unpaid is caught | The Grocer household took 3 from Village shop 1 for 0p at tick 86400 |
| CAUGHT | Takings moved into a household for no stated reason are caught | Money 500 from ShopTill(ShopId(0)) to Household(HouseholdId(0)) (help yourself) at tick 86400 |
| CAUGHT | A household living in the shop is caught | The Grocer household lives in Village shop 1, which is not a home |

## Not in this run

- Lifts, and stairs that are quicker down than up: every storey takes 10 s either way for now.
- Utilities, underground and surface transit with transfers (T-22 G2).
- Building work while people live upstairs (T-23, G3).
