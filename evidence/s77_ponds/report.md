# Section 77: water on ground with height (ADR-0003 phase 2)

Build ec_headless 0.1.0 (12490ff, release, linux x86_64), 6.13s. 11/11 checks pass.

- [x] Untouched land has no hollows and floods exactly as flat land did: 10 regions, the brooks 0.1 m below the top of their valleys: 0 hollows, 0 of 25000 points with different water, 0 points flooded beyond a valley top
- [x] Seed 52 and its flat twin run a week of weather the same: hash without the land and the journal equal; no water held in hollows: true
- [x] A day of heavy rain gathers in a pit dug 4 m deep: 26 grid points, 2.78 m deep to its rim, 14500 m² of land draining to it, holding up to 3132 m³; dry before, 1.76 m deep at the bottom after a day of heavy rain (1152 m³ held), the water level wherever it stands
- [x] The street through the pit closes and the cottage in it floods: Road 1 is under 176 cm of water; closed to everyone; 1.24 m of water over the cottage's floor
- [x] Full to its rim it spills over and rises no higher: after 3 more days: level at the rim (2.78 m above its floor), 2126 m³ spilled on downhill
- [x] Dry weather lets it soak away through its floor: 10 dry days: down 0.09 m (10 mm a day under the water: no evaporation yet)
- [x] Every drop accounted for: ran in 5472 m³, soaked away 337 m³, spilled 2239 m³, held 2895 m³; 0 invariant breaches
- [x] A brook over the top of its valley spreads onto low land, not past higher ground: 0.20 m over the valley top: 989 grid points beyond it under water, 0.18 m just past the top; a pit 8 m deep behind 60 m of higher land stays dry, one dug at the valley's edge fills (7.48 m deep)
- [x] The flood leaves its water in the pit when the brook goes down: back inside its valley: 7.28 m left standing in the pit (6633 m³ from the brook)
- [x] The water held comes back from a save, and the journal makes it again: same hash after loading and after replaying 10 commands; the ponds chunk is 65 bytes
- [x] Fast enough to work out again after every earthwork: seed 52: 18 ms, slowest region 20 ms (budget 1000); 8 by 8 km: 80 ms (budget 15000)

## Timings (this container)

- Working the hollows out again: seed 52 18 ms (slowest of 10 regions 20 ms); the largest land (801 x 801 points) 80 ms
- A week of the pit street, heavy rain held: 1 ms

## What the game says

- 1 dry hollow with no way out: rain will gather there
- Hollow at (400, 300): water 1.76 m deep over 1400 m², 1152 m³ (36% full)
- Road 1 is under 176 cm of water
- Road 1: 176 cm of water, closed to everyone since Day 1 02:00
- Cottage path: 176 cm of water, closed to everyone since Day 1 02:00
- Day 1 00:00:00 Mill Brook has come over the top of its valley: 2.10 m deep, its water spreading onto the land beyond

## Picture

![The pit after a day of heavy rain](pit.png)

240 m square round (400, 300), half a metre a pixel; ground 109.74 m to 116.75 m above sea level (darker is lower); water blue, darker deeper; ways grey; buildings red
