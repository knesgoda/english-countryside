# Section 73: ground with height (ADR-0003 phase 1, terrain first)

Build ec_headless 0.1.0 (98d7e2f, release, linux x86_64), 11.43s. 10/10 checks pass.

- [x] The same seed shapes the same land; other seeds other land: 21 regions generated twice: same heights and same world each time (yes); made again from the saved recipe alone: the same; 21 different lands
- [x] Inside the brook's valley the ground is the brook's own: 116000 points across the valleys (every 20 m along, every metre across): 0 differ from the bed, banks, meadow and valley side the water model uses; the valley top steps at most 14 mm into the land (allowed 50); land within 300 m beyond the valley stands at most 4 mm below the top (the plain the water model never floods)
- [x] Rain falling anywhere finds a way down to the brook or off the land: 820790 grid points over 21 regions: 0 end in a hollow; to the brook 73.2% to 87.9% of the land (the rest runs off the edge); hollows the noise left filled at 6002 points, by at most 0.7 m (then rising 1 mm a step)
- [x] Streets can be walked and driven: steepest 5 m of any street in 21 regions: 1 in 13 (allowed 1 in 10); 95% of streets no steeper than 1 in 14 at their steepest; at most 11.0% of a region's street length steeper than 1 in 20 (the desirable most for ground people walk on)
- [x] Homes stand on gentle ground: 6593 homes in 21 regions: the ground falls at most 0.9 m across one (allowed 1.0 m); 95% fall less than 0.7 m
- [x] The land is saved small and comes back the same: seed 52 with two edits: opened fine, same world and every height; the land's part of the save is 203 bytes (recipe, 2 edits, heights hash) of 406 KB; a save whose heights hash differently is refused; a world never shaped saves no land part and opens flat: yes
- [x] Earthworks reshape open ground and nothing else: raised 2.0 m at the middle of a 40 m circle: 3347 m³, £66940 in the works book (recorded); lowered the same: every height back as it was (yes); levelled: the ground 10 m around the middle within 0.3 m of it (yes); smoothed: made; on a home: refused, "Village shop 1 stands there: the earthworks would tilt it"; on a street: refused, "Station Approach runs there: the ground under a way stays as it is"; in the brook's valley: refused, "Rye Brook shapes its own valley: keep earthworks 65 m from its line"; on the railway: refused, "The railway runs there: the ground under a way stays as it is"; past the edge of the land: refused, "The earthworks would reach past the edge of the shaped land"; the journal played again on a blank map makes the same land and the same world (yes)
- [x] Nothing else changes yet: seed 52 built on shaped land and on flat land, both lived in for two days: every part of the world but the land and the journal is the same (bc2bae60c7d322b7 / bc2bae60c7d322b7)
- [x] The panels say how the ground lies: a home: height, fall across it and where its rain goes (2 lines); a street: climb and steepest stretch (1); open ground: height, slope and where rain goes (3); examples below
- [x] Quick and small (this container): shaping seed 52's land (1.86 by 2.1 km, 39457 points): 20 ms (budget 1000); opening its save, heights made again: 23 ms (budget 1000); one ground height: 320 ns (budget 2000); the largest land allowed (8 km square, 641601 points, 2.4 MB): 362 ms (budget 5000)

## Seed 52's ground

![seed 52 from above](ground_52.png)

Seed 52 from above, north up, 2 m a pixel (1860 by 2100 m). Tinted from 114.5 m (green) to 148.4 m above sea level (buff), shaded with light from the north-west, contour lines every 2 m. Blue: Rye Brook's channel. Dark lines: streets (pale where raised over the brook); thin brown: paths; black and white: the railway; red-brown: buildings.

## What the panels say

- A home (Village shop 1): Stands 134.4 m above sea level; the ground falls 0.33 m across it. Rain here runs 641 m downhill into Rye Brook
- The steepest piece of street (Road 18): Climbs 8.3 m from one end to the other; steepest 1 in 16
- Open ground at (-1170, -1010): Ground 140.3 m above sea level. Falls 1 in 143 to the north. Rain here runs 294 m off the land to the south-west

## Twenty-one regions (seeds 1 to 20 and 52)

| Seed | Hills | Land (m above sea level) | Street steepest (95% / all) | Street length steeper than 1 in 20 | Homes: fall across (95% / most) | Railway steepest | Filled points | To the brook |
|---|---|---|---|---|---|---|---|---|
| 1 | 24 m | 96.4 m to 126.3 m | 1 in 20 / 1 in 19 | 3.3% | 0.5 m / 0.6 m | 1 in 17 | 473 | 78.6% |
| 2 | 25 m | 85.4 m to 113.6 m | 1 in 22 / 1 in 16 | 8.6% | 0.7 m / 0.9 m | 1 in 19 | 132 | 76.3% |
| 3 | 26 m | 79.4 m to 108.1 m | 1 in 20 / 1 in 19 | 0.4% | 0.5 m / 0.6 m | 1 in 19 | 126 | 84.3% |
| 4 | 22 m | 91.4 m to 117.4 m | 1 in 23 / 1 in 18 | 2.1% | 0.4 m / 0.7 m | 1 in 22 | 96 | 79.5% |
| 5 | 25 m | 64.4 m to 91.1 m | 1 in 15 / 1 in 14 | 5.8% | 0.6 m / 0.8 m | 1 in 16 | 838 | 80.2% |
| 6 | 28 m | 79.4 m to 109.3 m | 1 in 25 / 1 in 17 | 11.0% | 0.6 m / 0.8 m | 1 in 16 | 226 | 75.7% |
| 7 | 31 m | 126.4 m to 160.2 m | 1 in 22 / 1 in 19 | 1.7% | 0.5 m / 0.7 m | 1 in 17 | 232 | 86.8% |
| 8 | 21 m | 75.4 m to 101.7 m | 1 in 30 / 1 in 24 | 0.0% | 0.4 m / 0.5 m | 1 in 22 | 374 | 79.0% |
| 9 | 29 m | 61.4 m to 95.2 m | 1 in 18 / 1 in 18 | 4.4% | 0.6 m / 0.8 m | 1 in 14 | 68 | 86.3% |
| 10 | 19 m | 89.4 m to 112.8 m | 1 in 25 / 1 in 23 | 0.0% | 0.5 m / 0.7 m | 1 in 25 | 410 | 87.0% |
| 11 | 22 m | 123.4 m to 148.3 m | 1 in 20 / 1 in 18 | 0.8% | 0.5 m / 0.8 m | 1 in 20 | 120 | 87.9% |
| 12 | 18 m | 71.4 m to 93.8 m | 1 in 26 / 1 in 25 | 0.0% | 0.4 m / 0.6 m | 1 in 25 | 245 | 84.2% |
| 13 | 28 m | 89.4 m to 121.4 m | 1 in 14 / 1 in 13 | 8.6% | 0.5 m / 0.6 m | 1 in 14 | 236 | 73.2% |
| 14 | 29 m | 98.4 m to 125.3 m | 1 in 20 / 1 in 18 | 2.2% | 0.6 m / 0.8 m | 1 in 16 | 329 | 80.8% |
| 15 | 27 m | 85.4 m to 112.1 m | 1 in 21 / 1 in 19 | 0.5% | 0.6 m / 0.6 m | 1 in 16 | 542 | 77.8% |
| 16 | 29 m | 127.4 m to 157.0 m | 1 in 24 / 1 in 22 | 0.0% | 0.5 m / 0.7 m | 1 in 16 | 314 | 83.1% |
| 17 | 20 m | 94.4 m to 117.1 m | 1 in 22 / 1 in 20 | 0.0% | 0.4 m / 0.6 m | 1 in 21 | 169 | 74.2% |
| 18 | 21 m | 73.4 m to 98.3 m | 1 in 29 / 1 in 26 | 0.0% | 0.4 m / 0.5 m | 1 in 24 | 216 | 75.1% |
| 19 | 18 m | 78.4 m to 101.2 m | 1 in 25 / 1 in 24 | 0.0% | 0.5 m / 0.6 m | 1 in 26 | 13 | 87.2% |
| 20 | 19 m | 61.4 m to 87.3 m | 1 in 32 / 1 in 29 | 0.0% | 0.4 m / 0.4 m | 1 in 21 | 432 | 80.9% |
| 52 | 31 m | 116.4 m to 148.4 m | 1 in 20 / 1 in 16 | 6.9% | 0.6 m / 0.8 m | 1 in 18 | 411 | 79.3% |

## Found for later steps

- The branch railway lies on the land as shaped: its steepest stretch over 21 regions is 1 in 14 (seed 52: 1 in 18), where a real branch line is held to about 1 in 100 or gentler by cuttings and embankments. Seed 52's station platforms fall up to 2.4 m along their length. Cuttings, embankments and level platforms come when ways read the ground.
- Larger buildings (farmyard, church, school, stations) stand on up to a metre or more of fall: real ones step their floors or sit on a levelled platform. Levelling under buildings comes with building on slopes.
