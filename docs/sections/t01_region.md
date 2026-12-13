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

Status: merged (PR #56, daeaf0b). Evidence: `evidence/sec52_region/region_report.md` (13 of 13) and `region.png`.
Tests: `crates/sim/tests/regiongen.rs` (17), the game's `region_tests` (10) and its `--region` argument test. Run it:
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
- a street runs over the farm, or the field would be under 40 m wide;
- a station road is under 40 m, or a station stands on the viaduct.

The field is drawn clear of the brook: its west side moves in, 2 m at a time, until the brook's
line is at least 12 m beyond the bank (`field_water_gap`), however the brook bends. Two rules a
plan might be expected to have are not checks but consequences, and the tests check them over 60
seeds: the settlements' centres and their stations are at least 400 m apart (each street keeps
100 m from the brook on its own side; `FoundVillage` needs 150 m).

A plan that fails is drawn again from the same seed (attempt 2, 3, up to 12), so a seed always
makes the same region. Over 40 seeds and 12 attempts each, about two plans in three pass at the
first attempt (the commonest reason for drawing again is two lanes too close); every seed from
1 to 60 has a plan.

### Built through the ordinary commands

`regiongen::build(plan)` builds the plan on a blank map through the same commands a player
issues: the systems a new game turns on, the brook, the streets and their names, the buildings
placed facing their streets (Section 50's `PlaceBuildingAt`), the second village founded, the
lane and its bridge, the farm and its field, the stations, the railway, the zones and their
houses; then wild animals where the ground has room for them and help with housing costs (as a new
game in `ec_game` turns on), and newcomers, held back until it is all built, welcome. So the region is an ordinary
world: its journal rebuilds it on a blank map, it saves and loads, and every edit after it is
made works and undoes as anywhere else. Commands refused while building are kept and reported;
none are refused for any seed tested (a zone may leave plots out, which is not a failure).

The public works are laid out in Creative (paid by the subsidy), as the scale regions are.
`generate_in` and `build_in` take the village's first year and era rules (`--year`, `--relaxed`);
seed 52 builds the same 307 homes in 2016 and, relaxed, in 1995.

`regiongen::preview(plan)` gives four lines about a plan before it is built: the settlements and
how far apart, each one's streets and houses, and the brook and how it is crossed.
`GEN_VERSION` is bumped whenever the same seed would make a different region (a test pins seed
52's plan).

### In the game

- `--region [SEED]` starts from the region a seed makes (52 if no seed is given; a seed that is
  not a whole number is refused, as is one with no plan, rather than opening something else). The
  messages show its preview. As with `--blank`, the parish then pays for public works
  (Management) unless `--creative`, and `--year` and `--relaxed` choose its calendar.
- **Shift+F10** makes the region from the next seed in place of this one, the same way, while
  nothing in this one has been changed (no command taken since it was made; a refused click
  changes nothing). After a change it stays, and says how to start the next one. Loading a save
  (F9) ends it: a save is not the region made from the seed. Nothing half drawn (a field's
  corners, a flood wall's line, a building held to place, a name being typed) carries over. In a
  playtest Shift+F10 is still F10.
- The camera now zooms out to 1.5 km, far enough to see both settlements.

## Results

`ec_headless region` on seed 52 (Brackford and Alderfield, 1.0 km apart; plan 2, the first had two
lanes too close): 101 commands, 316 buildings, 307 homes, nothing refused, about 4 s for the whole
report. See the report for the
whole table; in short:

- Same seed, same region; its journal rebuilds it exactly; twelve other seeds make twelve
  different whole regions (254 to 373 homes), each with every home reached by car and on foot
  from the county road, none at flood risk, both stations called at, the brook crossed only on a
  bridge.
- Two villages, 180 and 127 homes, the second with its own council.
- Every home reached from the county road and from the other settlement's pub; pub to pub 1.04
  km by road over the bridge.
- 307 of 307 homes taken in a day (824 residents). On the weekday after, sampled every 10
  minutes, 195 people from Brackford and 165 from Alderfield were seen at a place in the other
  village: from Brackford 187 at Alderfield's shop, 9 at homes there and 1 at its pub; from
  Alderfield 146 at Brackford's shop, 16 at its pub, 13 at homes and 9 children at its school (the
  only school). Work in the towns is not counted, though those places stand at the first
  village's edge. 370 train journeys to or from the towns that day, none between the two
  villages.
- Saved and reloaded it is the same and carries on the same; a street and a cottage added
  afterwards keep every earlier id and name, and two undos put the region back exactly.

## Checking the tests

Each rule of `plan_check`, the field's drawing, the station road's split, the naming, the
spots tried for the shop, pub and church, the railway's first leg, the seeded numbers and the
zones' ends were each broken on purpose and the tests run. The first round showed real gaps:

- **A straight lane could cross a curved main street again** without being caught: the check only
  looked at a lane's curve after its first point, and a straight lane has none. Now any meeting
  more than 3 m from where the lane leaves counts (`lane_crosses_main`), with a test of a straight
  chord under an arching street.
- **The field's check could pass a brook bending in diagonally**; the field is now drawn clear of
  it instead, and a test bends the brook under the field.
- The checks that the settlements and the stations are far enough apart could never fail (the
  brook's valley sees to it); they became tests over 60 seeds instead.
- Tests were added for a lane across the brook from the second settlement, a lane across the lane
  between, and a field without room.

The second round found three more: the railway's first leg (south from the main line) was never
crossed in a test, nor was a brook slanting past the field's corner, and nothing noticed if the
zones ran the full length of each street (seed 52's buildings and homes are now pinned, with every
frontage zoned). Tests were added for each, and each of those faults is now caught.

One is not caught: dropping one group of the spots tried for the shop, pub and church (the other
section of the main street, same side). No seed tried needs that group, so the region built is
the same.

## Independent review

`/code-review medium 56` found 8 issues, all in the game's start and Shift+F10, each reproduced by
a failing test before it was fixed:

1. A refused click counted as a change (the journal keeps refused commands too), so Shift+F10
   would not make the next region. Now only commands taken count.
2. After F9 loaded a save (or the game started from `EC_LOAD`), Shift+F10 still measured it
   against the region and could replace it. Loading now ends the region.
3. A seed with no plan opened a blank map with none of a new game's systems on. It now stops
   with a message.
4. A region game ignored `--creative`, `--year` and `--relaxed` and always ran in Creative in
   2026. Now it honours them, and the next seed's region is made the same way.
5. Half-drawn fields, flood walls, a held building and name boxes carried into the next region.
   Now cleared.
6. Shift+F10 took F10 from the playtest record. Now only in a region game.
7. `--region 5x` quietly opened seed 52. Now refused with the usage.
8. A world shorter than the region made said it had "0 changes". Now it says it is not that
   region.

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
