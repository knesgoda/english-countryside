# Section 52: a seeded region of two settlements, linked by road and rail (G3, T-01)

Source: T-01 (G3, world engineering): "Create and reload seeded region; two settlements linked by
road/rail, actual routes exist." SYS-01 (Geography and maps): "seeded procedural maps for reuse";
"Map generator requires reproducibility, playable access, drainage, gradients, reachable boundary
nodes, meaningful resource geography. Allow preview and regeneration, then local edits." SYS-01's
organic conurbation: a second settlement is a SettlementID with optional local administration on
the same map, and "Core proves contiguous growth and preserved IDs with two settlements". SYS-02:
"Multiple settlements share the network and actual trips/services".

Before this section a region came from the player's own building, or from fixtures written by
hand. This section makes one from a number.

Status: in review. Evidence: `evidence/sec52_region/region_report.md` (13 of 13) and `region.png`.
Tests: `crates/sim/tests/regiongen.rs` (12) and the game's `region_tests` (4). Run it:
`cargo run --release -p ec_headless -- region`; play one: `cargo run --release -p ec_game --
--region 52`.

## Design

### One number, one region

`regiongen::plan(seed)` works out the whole region from the seed before anything is built, in
whole numbers only (no floating point, so a seed makes the same region on every machine):

- **A brook** running north to south across the land, meandering up to 35 m either way, with its
  own width (2.5 to 4 m), a 20 m meadow and a catchment of 600 to 2,000 ha.
- **The first settlement** east of it, its main street leaving the county road westwards in two
  curving sections at an angle of up to 25 degrees, with two or three curving lanes off it on
  either side and a station road south.
- **The second settlement** west of the brook, 300 to 600 m beyond it, laid out the same way with
  its own angle, lengths and lanes. It is founded as a village of its own with its own parish
  council (Section 37's `FoundVillage`).
- **The lane between them**, from the end of one main street to the start of the other, in
  sections of up to 180 m kinked a little where they meet, over the brook on a 90 m bridge.
- **A branch railway** from the main line south of both settlements, west past both, over the
  brook on a 140 m viaduct, with a station at the foot of each station road. A station road
  longer than a road section may be is built in two (Station Road and Station Approach).
- **Names**: each settlement's from a seeded pair of English place-name parts (invented
  combinations such as Brackford or Alderfield), streets from lists of ordinary English street
  names (High Street, Church Lane, Pound Lane), the brook from another list. No two streets share
  a name.
- **What stands there**: a school, a shop with a flat, a pub and a church in the first
  settlement; a shop with a flat, a pub and a church in the second; a farmyard on the lane between
  with a field of up to 90 by 70 m beside it towards the brook. Then every main street and lane is
  zoned on both sides (Section 51) for a kind of house chosen for each settlement's main street
  and for its lanes (terraced houses, a Georgian terrace, semi-detached pairs or detached houses),
  and built.

### Checked before it is built, drawn again if it fails

`plan_check` refuses a plan where:

- a street comes within 100 m of the brook's line (its valley stays empty: no home at flood
  risk);
- a settlement's street reaches across the brook;
- two lanes cross, a lane crosses the main street, or a lane does not start on the main street;
- two lanes come within 55 m of each other beyond their first 40 m (room for houses back to back
  between them);
- the lane between them or the railway crosses a street;
- a street runs over the farm, the field has under 40 m of width, or the field reaches the brook;
- the settlements' centres are under 300 m apart, a station road is under 40 m, the stations are
  under 300 m apart, or a station stands on the viaduct.

A plan that fails is drawn again from the same seed (attempt 2, 3, up to 12), so a seed always
makes the same region. Over 40 seeds and 12 attempts each, about two plans in three pass at the
first attempt; every seed from 1 to 60 has a plan.

### Built through the ordinary commands

`regiongen::build(plan)` builds the plan on a blank map through the same commands a player
issues: the systems a new game turns on, the brook, the streets and their names, the buildings
placed facing their streets (Section 50's `PlaceBuildingAt`), the second village founded, the
lane and its bridge, the farm and its field, the stations, the railway, the zones and their
houses; newcomers held back until it is all built, then welcome. So the region is an ordinary
world: its journal rebuilds it on a blank map, it saves and loads, and every edit after it is
made works and undoes as anywhere else. Commands refused while building are kept and reported;
none are refused for any seed tested (a zone may leave plots out, which is not a failure).

The public works are laid out in Creative (paid by the subsidy), as the scale regions are; the
player may switch the parish to Management afterwards.

`regiongen::preview(plan)` gives four lines about a plan before it is built: the settlements and
how far apart, each one's streets and houses, and the brook and how it is crossed.
`GEN_VERSION` is bumped whenever the same seed would make a different region (a test pins seed
52's plan).

### In the game

- `--region [SEED]` starts from the region a seed makes (52 if no seed is given). The messages
  show its preview.
- **Shift+F10** makes the region from the next seed in place of this one, while nothing in this
  one has been changed (the journal is as it was made). After a change it stays, and says how to
  start the next one.
- The camera now zooms out to 1.5 km, far enough to see both settlements.

## Results

`ec_headless region` on seed 52 (Brackford and Alderfield, 1.0 km apart; plan 2, the first had two
lanes too close): 99 commands, 316 buildings, 307 homes, nothing refused. See the report for the
whole table; in short:

- Same seed, same region; its journal rebuilds it exactly; twelve other seeds make twelve
  different whole regions (254 to 373 homes), each with every home reached by car and on foot
  from the county road, none at flood risk, both stations called at, the brook crossed only on a
  bridge.
- Two villages, 180 and 127 homes, the second with its own council.
- Every home reached from the county road and from the other settlement's pub; pub to pub 1.04
  km by road over the bridge.
- 307 of 307 homes taken in a day (824 residents). On the weekday after, 195 people from
  Brackford and 263 from Alderfield were seen at a place in the other village (children at
  Brackford's school, shoppers, workers); 370 train journeys to or from the towns, none between
  the two villages (the walk is shorter than the wait).
- Saved and reloaded it is the same and carries on the same; a street and a cottage added
  afterwards keep every earlier id and name, and two undos put the region back exactly.

## Limits

- **No terrain heights.** SYS-01 asks for gradients; the sim has no heights yet, so the ground is
  flat apart from the brook's channel and meadow. Drainage is the brook and its catchment only.
- **One brook, two settlements, one farm.** "Meaningful resource geography" is a farm with one
  field; there is no woodland, quarry or soil map yet.
- **The shops have no carrier's yard**, so nothing is delivered to them yet (they open with their
  opening stock).
- **One kind of layout**: a main street of two sections with lanes off it. No greens, crossroads,
  backland or squares; the crescent and the irregular plots of Section 51 are not used.
- **Regeneration is all or nothing**: the next seed's region replaces this one only while nothing
  has been changed. There is no "keep these streets, redraw the rest".
