# Section 19: brooks, water levels and floods (SYS-13 part 2, T-09 part 2)

Source: PRD v0.18 SYS-13 ("Rivers/streams: directional spline ... with elevation and drainage graph.
Water level/discharge from upstream inflow, catchment rainfall, drainage and plausible outflow; never
assume full computational fluid dynamics", "Flood risk: terrain elevation, water stage and drainage
capacity; flood zones affect ... routes ... only if enabled ... player may disable disasters. No
unexplained permanent flooding after weather clears") and T-09 G2 ("rainfall affects water, travel
and field conditions").

Status: branch `water/brooks`, in review. Evidence: `evidence/sys13_water/t09b_report.md` (13 of
13) and its saves, `evidence/sys13_water_ford_in_spate.png`, `evidence/sys13_water_big_flood.png`,
`evidence/sys13_water_new_village_brook.png`. Tests: `crates/sim/tests/water.rs` (11), unit tests in
`crates/sim/src/water.rs`. Run it: `cargo run --release -p ec_headless -- t09b`.

## Design

1. **A brook** (`AddBrook`, journaled) is a line on the map with a channel (width, depth to the top
   of its banks), a meadow each side (its flood plain, rising 1 cm a metre), then the valley side
   (rising 8 cm a metre for 12.5 m up to the plain), its catchment (hectares of land that drain to
   it) and its fall. It is refused through a building ("Cottage 1 stands where the brook would
   run"); a building is refused in it ("would stand in Hazel Brook").
2. **Where its water comes from.** Every half hour (`WaterStep`, after the weather's step) the water
   that drained off the ground since the last step (the weather's own water balance, Section 18)
   falls on the whole catchment. It reaches the brook through three stores: 30% within hours (3 h),
   50% over days through the limestone (3 days) and 20% from the springs over weeks (40 days). Each
   store lets out a share of what it holds every half hour; what leaves the three is the brook's flow.
   This is a lumped catchment model, not fluid dynamics (the PRD's words). Every litre is counted:
   what it started with, plus what came in, less what flowed on downstream, is what it holds, to the
   millilitre, checked every half hour.
3. **How deep it runs** follows from the flow by Manning's rule for an open channel (integer maths),
   and over its banks the meadow carries water too. Full to the banks the test brook carries 1,362
   litres a second.
4. **Ways across.** Every road or path through the valley is looked at whenever the map changes.
   Crossing the channel at ground level it is a **ford** (its paved bed 10 cm above the brook's);
   raised over it, a **bridge**, whose ends come down onto the meadow and can flood; any other way on
   the meadow floods when the water reaches it.
5. **Flood harm** (`SetFloodHarm`, journaled, on in a new game village). With it on, a way under 3
   cm of water or more is closed to people on foot, and under 15 cm to cars, carts and every other
   vehicle, and opens again when the water goes down. Routes keep off a way closed to them (the
   graph's `under_water`, beside repairs' `closed_by`); a driver already on the road turns off before
   a flooded way ("turned off before Road 3: too deep to drive through") and goes round; a trip with
   no way round is given up, saying why ("could not go to the towns: Road 3 is under 52 cm of
   water"). Someone already on their way when the water closes a way ahead of them (after the
   piece of road they are on) takes another way, or else turns back to where they set off and tries
   again from there a quarter of an hour later: while the water is up that fails, saying why, and a
   driver turned back to the towns waits there for the road home. With neither (caught between two
   closed ways) they go on through, and it is noted on their day. Who can reach where (plans,
   newcomers finding a home) keeps off the closed ways too. With it off, the water rises and falls
   just the same and stops nobody.
6. **Saved** as an optional `water` chunk: worlds made before this section, the frozen fixtures and
   every earlier report and save are byte for byte the same. Which ways the water is over is worked
   out again on load.
7. **The game view.** The channel is a ribbon coloured by how full it is (clear when low, brown in
   spate), the meadow is covered as far as the water reaches when it floods, water is drawn over the
   part of each way it stands on, and a post marks where it has closed a way (amber: to people on
   foot; red: to vehicles too). The village panel shows each brook's depth and flow and every way the
   water has closed, since when. A new village (Blank or Families) starts with Mill Brook along the
   south of the map, below the village street, with nothing in it: the player decides where to
   cross it and whether with a ford or a bridge.

## Numbers

| What | Value | Why |
|---|---|---|
| Step | 30 min | with the weather (PRD scheduler phase 6) |
| Test brook | 2.5 m wide, banks 0.6 m, 20 m meadow each side, 12 km², fall 2 m/km | a Cotswold limestone brook |
| Stores | 30% at 3 h, 50% at 3 days, 20% at 40 days | peak a few hours to half a day after heavy rain; never dry |
| Roughness | channel 0.035, meadow 0.060 | Manning's n for a natural stream and pasture |
| Ford bed | 10 cm above the brook's | |
| Closed to walkers | 3 cm or more | gov.uk: 15 cm of flowing water can knock a person over (kept well short) |
| Closed to vehicles | 15 cm or more | Environment Agency: 30 cm can float a family car; gov.uk: 60 cm carries any vehicle |

## Evidence (`ec_headless t09b`, 13 of 13)

The brook alone, 20 villager years of the Section 18 weather (seed 0xEC0000090001): on wet days (10
mm or more) the highest flow averaged 656 l/s, after two dry days 77 l/s; peak about 8.5 hours after
the heaviest half hour of rain. Mean flow 106 l/s: spring 155, summer 82, autumn 59, winter 128; the
lowest 10 l/s (springs). Every litre of 4.74 million m³ accounted for. The ford too deep to drive 39
times in 17 years (about 2 a year, mostly winter and spring), over its banks 3 times (deepest 7 cm
over), every time back within a day. The same seed gives the same brook.

Brookside (seed 0xEC0000090002, 102 people in 40 homes either side of Hazel Brook, a ford on the
village street, a footbridge and Bridge Lane's bridge to the south, 6 drivers to the towns):

- A wet winter morning (6 h of heavy rain): the ford closed to walkers at 04:30 and to vehicles at
  06:00 (29 cm over it at its deepest). Drivers went round by Bridge Lane 8 times (about 1,239 m
  instead of 391 m), never through the ford; walkers took the footbridge 77 times, never the ford.
  Checked a minute at a time: nobody set off over, or went on to, a way the water had closed to
  them.
- A big flood (18 h of heavy rain): 0.83 m, 23 cm over the banks; the footbridge's ends under water
  from 15:00 to 18:30, so walkers went round by Bridge Lane; the bridge stood clear.
- Cut off (Bridge Lane shut for repairs too): 6 drivers' trips given up, each saying why; nobody
  crossed a closed way or appeared on the other side.
- Rain stops (weather off): back within the banks 8 hours later, every way open after 8 days.
- Flood harm off: the water the same, nothing closed, every household and car the same as in
  Brookside built without a brook at all.
- The same however the run is split (straight, 7 minutes at a time, saved and loaded): hash
  348445b961dfc553 each way.
- A world without a brook has no water: no chunk, no steps, nothing closed.

## Limits (later sections)

- One brook line each, no tributaries, ponds, lakes, rivers or weirs; one channel shape along it.
  The map is flat: the valley is in the brook's own profile, not the terrain.
- Floods close ways only: no harm yet to houses, their occupants, gardens or crops, and no drainage
  or flood defences to build (PRD: "manage or mitigate"). Nobody is caught out by rising water.
- Drivers do not slow on wet roads yet; walkers do not choose a dry way when they could.
- Someone already on the very piece of road the water closes goes on through it (a piece of road is
  not split at the brook, so there is nowhere on it to turn round).
- No water quality, fish or wildlife.
- The game view is a placeholder: flat ribbons and lines, no flow shader, ripples or reflections.
