# Section 77: water on ground with height (ADR-0003 phase 2, "water reads the ground")

Source: ADR-0003 (water in two layers, four tiers), accepted 17 December 2026 with "terrain
first". Section 73 gave the land height; this is the next step, which Kevin approved on 18
December ("This would be awesome. Especially if people build maps stupidly").

Systems: SYS-01 (terrain), SYS-13 (water and floods), SYS-22 (persistence).

Status: merged. Checks: `ec_headless ponds` (11). Evidence: `evidence/s77_ponds/` (`report.md`,
`pit.png` from the sim, pictures from the real game, `shots.sh` that took them). Tests:
`crates/sim/src/ponds_tests.rs` (11).

## What the water reads now

Section 73 made the land so that a brook's valley is exactly the valley `water.rs` always assumed,
and so that rain falling anywhere has a way down. That left two places where the ground can change
what the water does, and this section handles both.

### Rain gathers in hollows

Dig a hole (`ShapeGround` lower), or heap a bank across a slope, and the ground has a hollow with no
way out. The hollows are found from the heights (priority flood from the valleys and the edge of the
shaped land, the same method Section 73 uses to drain it): every grid point below the level water
must reach before it can run away belongs to a hollow; hollows shallower than 5 cm (rounding
dimples) are ignored.

Every half hour, the water that drained off the land (the weather's water balance, the same water
the brooks get) runs into each hollow from all the land that drains to it (the steepest way down,
point to point). It soaks away through the floor at 10 mm a day under the water: a tuning value
between a silted pond floor (about 1 mm a day) and bare clay loam (25 mm a day or more). The water
stands level: its height comes from how much there is and the shape of the hollow, grid point by
grid point (10 by 10 m each). Once full to its lowest rim it spills over and the rest runs on.

- Saved: the water held in each hollow, keyed by the hollow's lowest grid point (chunk `ponds`,
  written only once some water has run into a hollow), and running totals of what ran in, soaked
  away, spilled over and came in from a brook. Every drop is accounted for (an invariant).
- Not saved: the hollows, worked out again from the heights after loading and after every
  earthwork. Water in a hollow that an earthwork changes moves to whichever hollow its lowest point
  is in now (no more than it holds); fill the hollow in and the water goes.

### A brook can come over the top of its valley

Inside the valley nothing changes: the ground there is the brook's own, so every flood level, way
closure and wet floor is exactly what it was on flat land (checked on ten generated regions). When
a brook rises past the top of its valley side, its water now spreads over the land beyond wherever
that land is lower than the water and joined to the valley by land also under water, point by point
from the valley's edge, so higher ground keeps it out. Before, the plain was simply never flooded. A
hollow the brook comes into fills to the brook's level and keeps that water when the brook goes down.

### Water like any other

Water from either is reported by `water_at`, so everything that already reads it works unchanged:

- a way under it closes to people on foot at 3 cm and to vehicles at 15 cm with flood harm on
  (closures record a hollow's water with `brook` = `HOLLOW`); people re-plan around it;
- floors in it get wet and are repaired (Section 51 damage);
- crops under it drown;
- the village panel lists each hollow holding water ("Hollow at (400, 300): water 1.76 m deep over
  1400 m², 1152 m³ (36% full)") and how many dry hollows there are; the ground panel says when rain
  water stands at a spot.

Shaped land with no brook now has its half-hourly water steps too, so rain gathers there as well.
Worlds whose land is not shaped are untouched (no new chunk, same hash).

## In the game

The land is still drawn flat (drawing the hills is its own later step), so standing water is drawn
as flat 2 m squares wherever it stands, one mesh made again when a level moves 5 cm.

## Numbers (`ec_headless ponds`)

- A pit 80 m across dug 4 m deep: 26 grid points, 2.78 m deep to its rim, 1.45 ha draining to it,
  holding up to 3,132 m³. A day of held heavy rain (80 mm off the land) leaves it 1.76 m deep; the
  street through it and the cottage in it go under (1.24 m over the floor).
- Working the hollows out again: about 20 ms for a generated region, 84 ms for the largest land
  allowed (8 by 8 km, no brook).

## Limits

- Nothing evaporates yet; only the 10 mm a day soak takes water out of a hollow, so a pit that fills
  in a storm becomes a pond for months. Evaporation (a few mm a day in summer) comes with the
  visual water work.
- A hollow's water and the brooks do not mix; water beyond a valley's top is only its nearest
  brook's; flood defences hold back only brook water.
- The water beyond a valley top is found on the 10 m grid; it moves with the brook, half hour by
  half hour, with no 2D flow (ADR-0003's G2 active hydraulic zones are a later phase).
- Hollows are found again over the whole map after every earthwork.

## Review

A code review (medium) found four problems; each got a failing test first, then the fix:

1. Water in a hollow did not wet floors or drown crops unless a brook was over its banks at the same
   time (the damage and farm steps only looked when a brook was high). They now also look whenever
   water stands in a hollow or beyond a valley top.
2. A save of shaped land with no brook made before this section had no water steps queued, so rain
   never gathered after loading. Loading now starts them.
3. A brook over the top of its valley spread through flood defences into the land and hollows
   behind them (the spread ignored defences). It now stops wherever a defence holds the brook.
4. With more than one brook, a hollow a brook came into was filled to the wrong level (the bed of
   the brook nearest its lowest point). It now uses the bed of the brook that came in, where it
   came in.
