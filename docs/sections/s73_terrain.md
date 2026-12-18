# Section 73: ground with height (ADR-0003 phase 1, terrain first)

Source: ADR-0003 (accepted 17 December 2026, Kevin chose "Approve, terrain first"): "a minimal
terrain heightfield comes before any water integration". Water report roadmap phase 1, "Ground and
proof": "Minimal terrain heightfield in the sim". PRD SYS-01: "Terrain height/slope ... streams/
rivers, floodplains"; "Editor can raise/lower/smooth terrain ... MVP can begin with a subset of
editor operations"; "Map generator requires reproducibility, playable access, drainage, gradients".
SYS-13: "Flood risk: terrain elevation, water stage and drainage capacity".

Status: merged (PR #81, bba365a). Checks: `ec_headless terrain` (10). Evidence: `evidence/s73_terrain/`.
Tests: `crates/sim/src/terrain_tests.rs` (13).

## Why now, and why this small

The world was flat. The only ground with a shape was a brook's own valley, worked out from the
brook in `water.rs` (bed, banks, a meadow rising 1 in 100, a valley side rising 1 in 12 for a
metre, then "the plain", never flooded). Water that runs downhill needs ground with height, so the
water plan put a heightfield first. This section builds the smallest one that the next water step
can stand on, and changes nothing else: ways, houses and people still stand at heights measured
from the ground, and nothing in the simulation reads the ground's height yet apart from the panels.

## The land

- **A grid of heights every 10 m** over a rectangle of the map, in millimetres above sea level
  (`ShapeLand`, journal tag `land`). Between grid points the height is read off the four around it
  (bilinear, whole numbers). Beyond the rectangle the land carries on level from its edge. Sides of
  200 m to 8 km.
- **The brook's valley is the brook's.** Inside a brook's valley, the ground is exactly the valley
  `water.rs` already assumes: the bed falls downstream at the brook's own rate (2 m a km in the
  region generator), reaching the datum at the last point of its line, then banks, meadow and
  valley side. The valley carries on straight beyond both ends of the brook's line (it comes from
  land upstream and flows on out of the map). So when the water model starts reading the ground
  (the next water step), no flood level moves. Outside the valley, the land never starts lower
  than the valley top. With more than one brook, every brook is asked, not just the nearest (a
  farther brook can have the wider valley): the land is the lowest any of them leaves, and where
  valleys meet the ground is the lowest valley's.
- **Seeded, whole numbers only.** The land rises from the valley top over about 600 m (540 to
  780 m, varying along the valley so its sides have spurs and bays) to between 35% and all of its
  relief, smoothly. On top of that is rolling value noise in four sizes (800, 400, 200 and 100 m)
  and a gentle 1 in 200 rise away from the brook. A map with no brook gets rolling land on a gentle
  dome. The datum (sea level of the brook's line end) comes from the seed, 60 to 140 m. The same
  seed makes the same ground on every machine.
- **It drains.** Hollows the noise leaves are filled with a priority flood (Barnes, Lehman and
  Mulla 2014), rising 1 mm a step. That way every grid point has a neighbour lower than itself, and
  rain anywhere runs down to a brook or off the edge. No pond is made by accident; ponds come with
  the water step.
- **Order.** `ShapeLand` runs once, before anything stands on the map: no building, castle or
  field. Brooks come first. Once the land is shaped, `AddBrook` is refused, because a new brook's
  valley would cut land already shaped.

## Reshaping

`ShapeGround` (journal tag `ground`) raises, lowers, levels or smooths a circle 10 to 150 m across,
fading smoothly to nothing at its rim. Raise and lower take 0.1 to 10 m; level and smooth take no
height. It is public works, priced at £20 a cubic metre of earth moved, which is the middle of 2026
UK machine excavation prices (£15 to £25 a m³, trade2base groundworks guide, June 2026). It is
paid like any other works: Creative records it, Management pays from the council where it is. It
is refused in these cases. Grid points move only inside the circle, but the ground between grid
points is read off the four around it, so it moves up to a cell's diagonal (14.1 m) past the rim.
The clearances are measured from that reach, not from the rim:

- where a building, castle piece, field or flood defence is within 14.1 m of the circle;
- where a way or the railway is within 19.1 m of it (they would tilt or sink with it);
- in or within 10 m of any brook's valley (the brook shapes that);
- where any point it moves would end higher than 1,000 m (higher than any hill in England) or more
  than 10 m below the sea;
- past the edge of the shaped land.

Raising and lowering by the same amount in the same place undo one another exactly.

## Saved small

The `terrain` chunk holds the recipe (generator version, seed, rectangle, relief, datum), the edits
in order and a hash of every height: 105 bytes for a region, plus about 50 bytes an edit. Loading
makes the heights again (about 25 ms for a region) and refuses the save if they hash differently,
if an edit moves a different amount of earth, or if the land was shaped by another generator
version. A world never shaped has no `terrain` chunk and opens flat.

## The region generator

`GEN_VERSION` is now 2 (the same seed makes a different region: its land has height). After the
brook, the region shapes the land around everything planned with 250 m to spare, 18 to 32 m of
relief from the seed. Then it builds as before. The plan itself (names, streets, brook, railway)
is unchanged.

## Panels

- A way on the ground: "Climbs 8.3 m from one end to the other; steepest 1 in 16" (or "Lies
  level").
- A building: "Stands 134.4 m above sea level; the ground falls 0.33 m across it" and "Rain here
  runs 641 m downhill into Rye Brook".
- `World::ground_lines(p)` for any point: height, slope and where the rain goes, including "gathers
  in a hollow" where someone has dug one.

## Checks (`ec_headless terrain`, 21 regions: seeds 1 to 20 and 52)

1. The same seed shapes the same land; other seeds shape other land; the recipe alone makes the
   heights again.
2. Inside the brook's valley the ground is the brook's own: 116,000 points across the valleys, 0
   differ. The valley top steps at most 14 mm into the land (allowed 50). Land beyond the valley is
   at most 4 mm below the valley top.
3. Rain falling anywhere finds a way down: 820,790 grid points, 0 end in a hollow. 73 to 88% of
   the land drains to the brook.
4. Streets can be walked and driven: the steepest 5 m of any street is 1 in 13 (allowed 1 in 10:
   Kirklees highways guidance says 8 to 10% "can be incorporated successfully" into a carriageway,
   and Active Travel England says short slopes on foot should "not exceed 1 in 10"). At most 11% of
   a region's street length is steeper than 1 in 20, the desirable most for walked ground.
5. Homes stand on gentle ground: 6,593 homes, at most 0.93 m of fall across one (allowed 1 m).
6. The land is saved small and comes back the same; a damaged one is refused; a flat world has no
   land part.
7. Earthworks: raise, lower back exactly, level, smooth, priced in the works book. They are refused
   on a home, a street, the brook's valley, the railway and past the edge. The journal replays the
   same land.
8. Nothing else changes yet: seed 52 is built on shaped land and on flat land and both are lived
   in for two days. Everything but the land and the journal hashes the same.
9. The panels say how the ground lies.
10. Quick and small in this container: shaping a region takes 20 ms, opening its save 25 ms, one
   ground height 300 ns, and the largest land (8 km square, 641,601 points, 2.4 MB) 351 ms.

## Found for later steps

- The branch railway lies on the land as shaped, up to 1 in 14. A real branch line is held to
  about 1 in 100 by cuttings and embankments. Seed 52's station platforms fall up to 2.4 m along their
  length. Cuttings, embankments and level platforms come when ways read the ground.
- Larger buildings (farmyard, church, school, stations) stand on up to 2.4 m of fall. Levelling
  under buildings comes with building on slopes.

## Review

`/code-review` found 3 important issues, each fixed test-first:

1. Clearances were measured from the rim, but the ground between grid points moves up to 14.1 m
   beyond it, so an accepted earthwork could move the ground under a house or street. Now
   measured from the reach (`REACH_MM`).
2. Only the nearest brook was asked, so a point inside the wider valley of a farther brook was
   treated as open land. Now every brook is asked (`near_each`).
3. The height limits were checked only at the middle; a ring of lower ground could be dug below
   them. Now every point the edit moves is checked.

## Limits

- Nothing reads the ground's height yet. Walking and driving speeds, building on slopes, water on
  the ground and drawing the hills in the game are later steps, each its own section. The game
  still draws flat ground. Only the building and way panels show the land.
- One grid over one rectangle, no streaming chunks. 8 km square at most (2.4 MB).
- Where two brooks' valleys meet, the ground takes the lower valley; there is no confluence shape.
- A brook cannot be added once the land is shaped. Old worlds and the frozen fixtures stay flat.
- Earthworks keep clear of anything built, and under ways. No undo beyond the opposite edit.
- Digging below the brook's flood level near it floods nothing until the water step.
