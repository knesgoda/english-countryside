# Section 51: zoning along a street, a crescent with its own addresses, raised floors

Build: ec_headless 0.1.0 (cae4341, release, linux x86_64). Wall time: 90.76ms.

T-02 (G3, part 2), SYS-03 zoning and SYS-04's crescent test: plots laid along any street's frontage, a curved Georgian terrace with individually addressed houses, connected walls and widening rear gardens, and raised ground floors. Run it: `cargo run --release -p ec_headless -- zoning`.

## Checks: 11 of 11

- **PASS** A Georgian terrace is zoned along the outside of a curved street: 30 plots, numbered 1 to 59 (odd: the left of the street's way); fronts 5.09 m to 5.10 m; Georgian houses 0.9 m up, plots 32.00 m deep with the house 12.00 m of it
- **PASS** Neighbours share their party walls exactly, with no gap and no overlap: 30 houses; 29 of 29 party walls shared corner for corner (plot lines and house walls); 0 pairs overlap; every house stands on its plot's own lines: true
- **PASS** The rear gardens widen behind the crescent, each at least 100 m²: fronts 5.09 m to 5.10 m, backs 5.60 m to 7.90 m; gardens 108 to 140 m² (the Essex Design Guide asks 100 m² for larger houses)
- **PASS** Every house has its own address, home and front door: Road 2 named Royal Crescent: 30 of 30 houses called by their address ("1 Royal Crescent" to "59 Royal Crescent"), places too; 30 homes; 30 front doors walk to the county road; levy paid by the builder £354,096
- **PASS** Raised floors keep a flood out, and are set before anyone moves in: 30 of 30 Georgian houses 0.9 m up; a cottage in Water Lane's valley: at risk at ground level true, raised 1.2 m false; the storm's worst over its floor 11 cm at ground level, none raised; lived in two days on: true, raising then: Cottage 10 is in use: its floor can be raised only before anyone moves in
- **PASS** An irregular frontage: plots fit round what stands there, and vary: east (semi-detached, even numbers true): 26 plots, 4 left out (High Street runs through it: 1, Mill Lane runs through it: 1, Cottage 1 stands there: 2), widths 6.82 m to 8.17 m, 11 pairs sharing a wall, pairs at least 2.50 m apart; west (detached, odd true): 17 plots, widths 10.10 m to 13.30 m
- **PASS** Left to itself, a zone builds a plot a day while homes are wanted: 12 days with newcomers welcome: 24 houses built, at most 2 in a morning, none on a morning with 2 or more empty homes; 24 lived in; invariants: clean
- **PASS** Zoned land is kept for its houses until it is unzoned: a cottage on a free plot: refused: it is zoned for 7 Road 2; a footpath across free plots' gardens: allowed, then building one: refused: 9 Road 2: Footpath 1 runs through it; across built gardens: refused: would run through 5 Royal Crescent's garden; a field over the gardens: refused: it overlaps the plot of 15 Royal Crescent; unzoned: Unzoned 30 free plots; 0 built stay, then the cottage: built Cottage 1; levy £14,163.84 paid to the parish by the builder (parish now £14,163.84)
- **PASS** The crescent survives a save and runs on as an unsaved twin: plots and true shapes the same after loading: true; hash 4d28bdaf3d23c302 both: true; two days on with newcomers: loaded 2afb50311e46fbfc, twin 2afb50311e46fbfc; 30 houses lived in; invariants: clean
- **PASS** Undo takes back naming, building and zoning exactly; redo repeats: three steps undone to the hashes before each: true; redo of the zoning gives the same world: true
- **PASS** Zoning that cannot be done is refused with the reason, and changes nothing: ends on two streets: refused: both ends of a frontage must be on the same street: the end is not on High Street; too short: refused: too short: 4.0 m of frontage, and detached houses need 12.0 m; nowhere near a street: refused: start the frontage on a street (within 40 m of its middle); the same plots again: refused: no plot fits along Road 2: it is zoned for 1 Road 2; built twice: refused: 1 Road 2 is built already; a floor raised 1.55 m: refused: a ground floor is raised 0 to 1.5 m, in 5 cm steps; a floor raised 33 mm: refused: a ground floor is raised 0 to 1.5 m, in 5 cm steps; a street named twice: refused: there is already a Road 2

## What was zoned and built

- Zone the crescent: Zoned 30 plots for a Georgian terrace along Road 2: numbers 1 to 59 (odd)
- Build them all: Built 30 houses from 1 Road 2
- Name it: Road 2 is now Royal Crescent
- Water Lane: built Cottage 10; raised: Cottage 10's ground floor is 1.20 m up (7 steps to the door)
- Church Lane, east: Zoned 26 plots for semi-detached houses along Church Lane: numbers 2 to 52 (even); 4 left out (High Street runs through it: 1, Mill Lane runs through it: 1, Cottage 1 stands there: 2)
- Church Lane, west: Zoned 17 plots for detached houses along Church Lane: numbers 1 to 33 (odd)
- Cottage on free plot 9: refused: it is zoned for 7 Road 2
- Footpath across free gardens 5 to 13: built Footpath 1: 30 m; public works £3,730.29 (Creative: paid by the subsidy)
- Then build 9: refused: 9 Road 2: Footpath 1 runs through it
- Footpath through a built garden: refused: would run through 5 Royal Crescent's garden
- Unzone: Unzoned 30 free plots; 0 built stay
- Cottage once unzoned: built Cottage 1; levy £14,163.84 paid to the parish by the builder (parish now £14,163.84)

## Church Lane, morning by morning

- Day 2: 0 empty home(s) at 06:59, 2 built at 07:00 (4 in all), 4 households
- Day 3: 0 empty home(s) at 06:59, 2 built at 07:00 (6 in all), 6 households
- Day 4: 0 empty home(s) at 06:59, 2 built at 07:00 (8 in all), 8 households
- Day 5: 0 empty home(s) at 06:59, 2 built at 07:00 (10 in all), 10 households
- Day 6: 0 empty home(s) at 06:59, 2 built at 07:00 (12 in all), 12 households
- Day 7: 1 empty home(s) at 06:59, 1 built at 07:00 (13 in all), 13 households
- Day 8: 1 empty home(s) at 06:59, 1 built at 07:00 (14 in all), 14 households
- Day 9: 0 empty home(s) at 06:59, 2 built at 07:00 (16 in all), 16 households
- Day 10: 0 empty home(s) at 06:59, 2 built at 07:00 (18 in all), 18 households
- Day 11: 0 empty home(s) at 06:59, 2 built at 07:00 (20 in all), 20 households
- Day 12: 0 empty home(s) at 06:59, 2 built at 07:00 (22 in all), 22 households
- Day 13: 0 empty home(s) at 06:59, 2 built at 07:00 (24 in all), 24 households
