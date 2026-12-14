# English Countryside: first playable village

Status: first production slice, placeholder visuals. Rust, Bevy 0.20.1 for the view only.

This workspace implements the starter brief "first playable English village": a
deterministic 100-resident village where a scheduled repair closes the shop's rear
delivery lane, the player diagnoses why the shelf is empty, places a temporary
service access, and the same pending shipment is replanned and delivered.

## Layout

| Crate | Purpose | Engine dependency |
|---|---|---|
| `crates/sim_core` | Ticks, typed stable IDs, seeded RNG, text codec, state hashing | none (std only) |
| `crates/sim` | Authoritative world: graph and routing, folk, shop, deliveries, repairs, commands, journal, save/load, diagnostics, invariants, frozen fixture, acceptance run | none (std only) |
| `crates/placeholder_view` | PLACEHOLDER view adapter (read-only) and the art seam map | none |
| `crates/headless` | `ec_headless acceptance`, `t04`, `t05`, `t07`, `t11`, `t22`, `t28`, `gp`, `t30`, `t31`, `t31g2`, `t31g2b`, `t31g2c`, `t31g2d`, `t09`, `t09b`, `t09c`, `t09d`, `t09e`, `life`, `bench` and `ladder` | none |
| `crates/game` | Bevy app: placeholder 3D view, inspector, temporary-access tool, frame benchmark | Bevy 0.20.1 |

The simulation never reads the wall clock, scene nodes or animation names. Bevy reads
state and submits validated commands; it never writes stock.

## Run on a Mac

One-time: install Rust from https://rustup.rs (this installs a toolchain; nothing else is needed for the headless crates).

```sh
cd EnglishCountryside
cargo test                                         # unit + acceptance tests (no Bevy build)
cargo run --release -p ec_headless -- acceptance   # writes out/acceptance_report.md, trace, 3 saves
cargo run --release -p ec_headless -- bench        # headless tick + path-request p50/p95/p99, RSS, hash
cargo run --release -p ec_game                     # play the placeholder village
cargo run --release -p ec_headless -- t04          # T-04 save, reload and replay with people mid-trip (out/t04_report.md, saves)
cargo run --release -p ec_headless -- t05          # T-05 daily routine report (out/t05_report.md)
cargo run --release -p ec_headless -- t07          # T-07 village economy report (out/t07_report.md)
cargo run --release -p ec_headless -- t22          # T-22 shops with homes above, stairs and crossings (out/t22_report.md)
cargo run --release -p ec_headless -- t30          # T-30 junction controls and people on foot (out/t30_report.md)
cargo run --release -p ec_headless -- t31          # T-31 people, dogs and vehicles in the same space (out/t31_report.md, saves)
cargo run --release -p ec_headless -- t31g2        # T-31 G2 injuries and the emergency services (out/t31g2_report.md, saves)
cargo run --release -p ec_headless -- t31g2b       # T-31 G2 who was at fault, arrest and the seized car (out/t31g2b_report.md, saves)
cargo run --release -p ec_headless -- t31g2c       # T-31 G2 going round a collision, help from the next county (out/t31g2c_report.md, saves)
cargo run --release -p ec_headless -- t31g2d       # T-31 G2 red lights, zebras and people crossing as police evidence (out/t31g2d_report.md, saves)
cargo run --release -p ec_headless -- t09          # T-09 weather, seasons and the ground: 20 years of climate and a village year (out/t09_report.md, saves)
cargo run --release -p ec_headless -- t09b         # T-09 brooks and floods: 20 years of a brook, and a village either side of it in a flood (out/t09b_report.md, saves)
cargo run --release -p ec_headless -- t09c         # T-09 farms and winter wheat: a farmyard's two fields through a year, a wet autumn and a spring flood (out/t09c_report.md, saves)
cargo run --release -p ec_headless -- t09d         # T-09 pasture and sheep: two pastures and a flock of 30 ewes through a year and on five, lambing, sales and a winter flood (out/t09d_report.md, saves)
cargo run --release -p ec_headless -- t09e         # T-09 flood water into buildings: Water Lane on the meadow through a winter storm, damage, caravans, shut shop (out/t09e_report.md, saves)
cargo run --release -p ec_headless -- works        # Section 24 public works: a new village built in Management, Creative and with works off; the parish's books (out/works_report.md, a save)
cargo run --release -p ec_headless -- regional     # Section 25 regional economy: a new village fills on its own for a villager year; savings, cars, jobs, food from the towns (out/regional_report.md, saves)
cargo run --release -p ec_headless -- funerals     # Section 26 funerals and the churchyard: ten villager years in the lifecycle town with a parish church (out/funerals_report.md)
cargo run --release -p ec_headless -- eras         # Section 27 calendar years, eras and money of the day: the Section 25 village with and without a calendar, 2016 to 2027 (out/eras_report.md)
cargo run --release -p ec_headless -- defences     # Section 29 flood defences: Water Lane through the storm behind a flood wall, a wall stopping short, a low wall over-run, flood guards, and a field behind a flood bank (out/defences_report.md)
cargo run --release -p ec_headless -- winter       # Section 30 ice and snow on the roads: three winters with and without a parish gritting route, who pays, a snow day, braking on each surface (out/winter_report.md)
cargo run --release -p ec_headless -- villages     # Section 31 a second village: Netherby with its own parish council and Upcote looked after by Brookside's, who pays for what, nobody stopped at the line (out/villages_report.md)
cargo run --release -p ec_headless -- shared       # Section 32 a shared school: places kept for Netherby, a waiting list, an expansion declined and agreed (out/shared_report.md, save)
cargo run --release -p ec_headless -- fire         # Section 33 a shared fire station: one fire with the road open, shut, no agreement, cut off (out/fire_report.md, saves)
cargo run --release -p ec_headless -- medical      # Section 34 999 calls and shared first responders: one call with no scheme, shared, cut off (out/medical_report.md, saves)
cargo run --release -p ec_headless -- rail         # Section 35 a branch line and commuter trains: Brookside and Thornley, two ordinary days, cancelled and full trains, four natural weeks (out/rail_report.md, saves)
cargo run --release -p ec_headless -- t19          # Section 36 simulation QA (T-19): a blank map to its first sale, the managed hamlet's year with a burst main, four seeds over ten villager years (out/t19_report.md, save)
cargo run --release -p ec_headless -- soak         # Section 37 G2 ten-year soak: two villages, every system on, three seeds over ten villager years, interrupted halfway and resumed (out/soak_report.md, halfway save)
cargo run --release -p ec_headless -- grants       # Section 38 government grants: school places, a flood wall and guards, a bus shelter, a wall taken down early (out/grants_report.md, save)
cargo run --release -p ec_headless -- tenure       # Section 39 who owns the homes: mortgages, landlords, council homes for social rent, a sale, a home nobody can afford (out/tenure_report.md, save)
cargo run --release -p ec_headless -- gateway      # Section 40 the way in from outside: receipts for crates and grain, the county road shut two days and opened (out/gateway_report.md, save)
cargo run --release -p ec_headless -- visitors     # Section 41 visitors and livestock over the county road: two years, shut three times (out/visitors_report.md, save)
cargo run --release -p ec_headless -- watch        # Section 42 watching a distant resident: two days twice, 290 watch changes, worlds identical (out/watch_report.md, save)
cargo run --release -p ec_headless -- packs        # Section 43 content packs: the example pack used and lived in, 22 bad packs refused, bad saves left untouched (out/packs_report.md, save)
cargo run --release -p ec_headless -- checkpack packs/almshouses.ecpack   # check a content pack the way the game reads it
cargo run --release -p ec_headless -- scale        # Section 44 scaling curves (T-15 G2): a town and a village at 100, 300, 1k, 3k and 10k people, one weekday each, timed, watched, saved and edited (out/scale_report.md, out/scale_rungs/; --sizes 100,1000 for a quick look)
cargo run --release -p ec_headless -- utilities    # Section 45 water, sewers, power, gas and broadband: bursts and cable faults mended, the county road shut, a cold evening, a school shut for the day, bills, ten villager years (out/utilities_report.md)
cargo run --release -p ec_headless -- transit      # Section 46 metro and tram with changes: a test city on the dense district, a clean weekday, the metro stopped in the rush, crowded trams, save and reload (out/transit_report.md)
cargo run --release -p ec_headless -- wildlife     # Section 47 wild animals named and found again: foxes, badgers, hedgehogs and roe deer in the hamlet, named, followed through a night, saved out of sight, a cottage over a nest, a year and a half of births, deaths and leavings, and a twin with no journal (out/wildlife_report.md)
cargo run --release -p ec_headless -- housing      # Section 48 help with housing costs, possession and homelessness: benefits worked by hand, nine households followed through arrears, court, the bailiffs, temporary accommodation and the prevention service (out/housing_report.md)
cargo run --release -p ec_headless -- region      # Section 52 a seeded region: seed 52's two settlements, brook, bridge, branch railway and farm made, rebuilt from its journal, twelve other seeds, routes, a weekday, a save and edits undone (out/region_report.md, out/region_made.ecsave, out/region_lived.ecsave)
cargo run --release -p ec_headless -- junctions   # Section 53 the junction editor: plans set whole or refused with the reason, preview and estimate, undo, road edits flagged, a save mid-amber, fixed-demand safety compare, collisions inspected (out/junctions_report.md, out/junctions_edited.ecsave, out/junctions_region.ecsave)
cargo run --release -p ec_headless -- redevelop   # Section 54 building works on lived-in homes: plots divided and joined (1A), a rear extension, a shop below with their own door first or the household rehoused, paused and saved halfway, resumed and cancelled on copies, a delegate refused (out/redevelop_report.md, out/redevelop_halfway.ecsave, out/redevelop_street.ecsave)
cargo run --release -p ec_headless -- inspection  # Section 56 streets inspected (every way in the seed-52 region, Market Street closed for works and open again, clicks beside a street) and the wildlife journal at G3 (two foxes, a hedgehog and a badger named, renamed, saved and found again) (out/inspection_report.md)
cargo run --release -p ec_headless -- register    # Sections 56 and 65 the launch register: all 75 launch items in their PRD workstreams, none deferred, none leaning on a post-launch addition, every file it names there (out/register_report.md; run from the repository's top folder)
cargo run --release -p ec_headless -- recovery    # Section 55 damaged saves recovered and older saves migrated: checked writes with a .bak, three autosaves, every part damaged in turn and rebuilt from the save's own journal, a backup when the journal is damaged too, 1,000 random corruptions, saves from a newer build refused, G0 to G2 fixtures migrated (out/recovery_report.md, out/recovery_diagnostics.md)
cargo run --release -p ec_headless -- saveinfo FILE        # what a save says about itself and each part's state, read only
cargo run --release -p ec_headless -- migrate FILE --dry-run  # what migrating would convert (without --dry-run: keeps FILE.pre-migration, then saves in this build's layout)
cargo run --release -p ec_headless -- recover FILE         # writes FILE.recovered and FILE.diagnostics.md
cargo run --release -p ec_headless -- zoning      # Section 51 zoning along a street: a curved Georgian crescent of 30 houses with their own addresses, party walls shared exactly, widening gardens, raised floors in a flood, semi-detached and detached plots round what stands on a lane, a zone building as homes are wanted (out/zoning_report.md)
cargo run --release -p ec_headless -- placement   # Section 50 placing at any angle: cottages facing a street at 30 degrees, true-shape overlaps, shared walls, save and load, undo and redo, nudges (out/placement_report.md)
cargo run --release -p ec_headless -- delegation   # Section 49 delegates who run a council within limits you set: the shared school under the defaults, raised limits, no power, outside its area, over budget, both councils delegated, council homes and the prevention service (out/delegation_report.md)
cargo run --release -p ec_headless -- condition    # Section 28 building history and condition: the Section 25 village built new, kept up, and left without parish repairs, ten years each (out/condition_report.md)
cargo run --release -p ec_headless -- life         # ten villager years in a 150-home village (out/life_report.md, out/life_town.ecsave)
cargo run --release -p ec_game -- --blank          # build a village from a blank map (Management: the parish pays for public works)
cargo run --release -p ec_game -- --blank --creative  # the same, building free (an explicit subsidy pays)
cargo run --release -p ec_game -- --families       # start in a small village where four families live
cargo run --release -p ec_game -- --region 52      # start in the region a seed makes: two settlements, a brook, a bridge and a railway (Shift+F10: the next seed's, until you change anything)
cargo run --release -p ec_game -- --playtest management   # T-11 high-street session at G3 (or: creative); see docs/playtest/T-11_G3_kit.md
cargo run --release -p ec_headless -- t11          # T-11 scripted rehearsal of both presets (out/t11_report.md, records, saves)
cargo run --release -p ec_headless -- t11g3        # Section 57 T-11 at G3: both presets with the integrated tools, save and reopen, switching who pays through a preview (out/t11g3_report.md, records, saves)
cargo run --release -p ec_headless -- castles      # Section 58 T-03: a keep from pieces with its refusals, the ruined castle surveyed, a restoration previewed, paid and worked in phases, saved halfway, undone (out/castle_report.md)
cargo run --release -p ec_headless -- landmarks    # Section 59 T-10: a restored castle reopened as a museum, refusals, staff, a week of visitors paying at the door and spending at the pub, wages and upkeep, an unreachable castle and five castles sharing visitors, too dear, saved mid-visit, undone (out/landmark_report.md)
cargo run --release -p ec_headless -- wet          # Section 60 G4: rain filling the dips in the roads and drying after, snow, saving, how fast the brook runs and a rainy day hour by hour (out/wet_report.md)
cargo run --release -p ec_headless -- review       # Section 62 G4: the T-12 review scene, its shots and lights, door access, party walls, the bridge, the asset register (out/review_report.md)
cargo run --release -p ec_headless -- t31g4        # Section 63 T-31 at G4: seven collision scenes drawn every second as the case goes, without injury (out/t31g4_report.md, saves of each look)
cargo run --release -p ec_headless -- conurbation  # Section 66 T-21 at G5: seed 52's two villages grown step by step until their built-up areas touch (ONS 200 m rule), lived to day 16 with totals and invariants every hour and reopened daily, and a green-gap version that stays two places (out/conurbation_report.md)
cargo run --release -p ec_headless -- t33g4        # Section 65 T-33 at G4: the G4 region played through (castle restored and opened, a cottage placed, an extension, named animals, rain, Management) and lived in for 14 days, checked every ten minutes and reopened every day (out/t33g4_report.md, saves for pictures)
cargo run --release -p ec_headless -- t34g4        # Section 64 T-34 at G4: named wild animals drawn at every distance with their names, pins where followed ones were last seen, notices, a night watched every minute from four eyes (out/t34g4_report.md, saves for pictures)
cargo run --release -p ec_headless -- t28          # T-28 people crossing between districts in the paired worlds (out/t28_report.md)
cargo run --release -p ec_headless -- gp           # SYS-11 a doctors' surgery, four weeks in four worlds (out/gp_report.md, waiting-room save)
EC_LOAD=out/life_town.ecsave cargo run --release -p ec_game   # open the ten-year town from the life report
cargo run --release -p ec_game -- --bench-frames   # fixed camera route, 1920x1080, no vsync
```

The first `ec_game` build compiles Bevy and takes several minutes.

## First-session playtest (T-11, G1 and G3)

`--playtest management` or `--playtest creative` starts the high-street session in a small hamlet
with no shop. The player lays out a high street and places the village shop with its flat; in
Management the parish pays for its streets from a county start-up grant, and the first delivery is
held by road works: the player finds the cause and builds a way round. At G3 the player uses the
integrated tools, saves and opens the save again, and (Creative) switches who pays with `F1`, which
shows a preview first. The game writes a session record to `out/playtest_<preset>_<time>.md` (`F10`
writes it now). Running a session with fresh players: `docs/playtest/T-11_G3_kit.md` (the G1 kit,
`docs/playtest/T-11_G1_kit.md`, is kept for the record).

## Playing the original 15-20 minute delivery test (G0 slice)

The game starts on Day 1 at 07:50 at 60x. At 08:58 a handcart leaves the depot with
crate 2; at 09:00 the rear lane behind Avon & Row Stores closes for resurfacing. The
cart stops at the lane end with the crate still on it, and the shelf runs out around
noon. Customers start leaving empty-handed.

The player is expected to: notice the messages, press `I` (or click the cart) to read
the cause chain, see that the shop front and the flat door are open but the goods-in
approach is unreachable, press `T`, and join a street point to the shop's yard side
gate through the gap beside the shop. The same shipment replans and delivers.

Controls are shown on screen. Each successful recovery writes `out/playtest_<time>.txt`
with seed, build, time to first inspection, first placement attempt, first valid
placement, recovery time and rejected attempts.

## Evidence

- `evidence/acceptance/`: report (23 checks), one saved trace, saves taken mid-route, mid-repair and immediately after delivery.
- `evidence/bench_cloud_container/`: headless numbers from the Linux build container. They are not Mac numbers.
- `evidence/placeholder_blocked_delivery.png`: placeholder view with the delivery blocked.
- `evidence/sys08/t05_report.md`: T-05 daily routine (15 checks), and `evidence/sys08_families_inspector.png`.
- `evidence/sys09/t07_report.md`: T-07 village economy (14 checks), and `evidence/sys09_economy_*.png`.
- `evidence/sys08/life_report.md`: ten villager years (births, deaths, couples, moving away), and `evidence/sys08_lifecycle_*.png`.
- Cars and work in the towns (SYS-10 part 1): the "Cars and work in the towns" table in `evidence/sys08/life_report.md`, `crates/sim/tests/transport.rs`, and `evidence/sys10_*.png`.
- The county bus (SYS-10 part 2a): "The county bus" table in `evidence/sys08/life_report.md`, `crates/sim/tests/bus.rs`, and `evidence/sys10_bus_*.png`.
- Junction controls (SYS-10 part 2b): `evidence/sys10_junctions/t30_report.md` (T-30, 56 checks with people on foot), `crates/sim/tests/traffic.rs`, and `evidence/sys10_junction_lights.png`, `sys10_waiting_driver.png`, `sys10_turn_ban.png`.
- People on foot at junction crossings (Section 9): `crates/sim/tests/crossings.rs`, `evidence/sys02_crossings/` (T-30 saves), `evidence/sys02_crossings_green_man.png`, `sys02_crossings_person_waiting.png`, `sys02_crossings_zebra.png`.
- People, dogs and vehicles in the same space (Section 10, SYS-27): `evidence/sys27_contact/t31_report.md` (T-31, 12 checks) and its saves, `crates/sim/tests/contact.rs`, and `evidence/sys27_contact_room_to_stop.png`, `sys27_contact_harmless.png`, `sys27_contact_dog.png`.
- Shops with homes above, timed stairs and mid-trip replay (Section 11, T-22 and T-04 G1): `evidence/g1_paired/t22_report.md` (20 checks), `evidence/g1_paired/t04_report.md` (7 checks) and the village saves, `crates/sim/tests/structure.rs`, and `evidence/g1_paired/stairs_inspector.png`.

- Real travel between districts (Section 12, T-28 G1): `evidence/t28/t28_report.md` (37 checks), `crates/sim/tests/districts.rs`, `docs/sections/t28_districts.md`.
- A village GP surgery (Section 13, SYS-11 part 1): `evidence/sys11/gp_report.md` (22 checks), `crates/sim/tests/health.rs`, `docs/sections/sys11_surgery.md`, `evidence/sys11_surgery_panel.png`, `evidence/sys11_patient_waiting.png`.
- What a collision does, and the emergency services (Section 14, SYS-27 COL-02/03): `evidence/sys27_emergency/t31g2_report.md` (T-31 G2 part 1, 23 checks) and its saves, `crates/sim/tests/emergency.rs`, `docs/sections/sys27_emergency.md`, `evidence/sys27_emergency_person_down.png`, `sys27_emergency_village_panel.png`, `sys27_emergency_dog_van.png`.
- Who was at fault, arrest and the seized car (Section 15, SYS-27 COL-04): `evidence/sys27_accountability/t31g2b_report.md` (T-31 G2 part 2, 14 checks) and its saves, `crates/sim/tests/police.rs`, `docs/sections/sys27_accountability.md`, `evidence/sys27_accountability_recovery_truck.png`, `sys27_accountability_custody.png`.
- Going round a collision and help from the next county (Section 16, SYS-27 COL-03): `evidence/sys27_diversions/t31g2c_report.md` (T-31 G2 part 3, 10 checks) and its saves, `crates/sim/tests/diversions.rs`, `docs/sections/sys27_diversions.md`, `evidence/sys27_diversions_going_round.png`, `sys27_diversions_next_county.png`.
- Red lights, zebras and people crossing as police evidence (Section 17, SYS-27 COL-04): `evidence/sys27_controls/t31g2d_report.md` (T-31 G2 part 4, 8 checks) and its saves, `crates/sim/tests/controls.rs`, `docs/sections/sys27_controls.md`, `evidence/sys27_controls_red_light.png`, `sys27_controls_zebra.png`.
- Weather, seasons and the ground (Section 18, SYS-13 part 1): `evidence/sys13_weather/t09_report.md` (T-09 part 1, 16 checks) and its saves, `crates/sim/tests/weather.rs`, `docs/sections/sys13_weather.md`, `evidence/sys13_weather_heavy_rain_dusk.png`, `sys13_weather_morning_mist.png`, `sys13_weather_held_snow.png`.
- Brooks, water levels and floods (Section 19, SYS-13 part 2): `evidence/sys13_water/t09b_report.md` (T-09 part 2, 13 checks) and its saves, `crates/sim/tests/water.rs`, `docs/sections/sys13_water.md`, `evidence/sys13_water_ford_in_spate.png`, `sys13_water_big_flood.png`, `sys13_water_new_village_brook.png`.
- Farms, fields and winter wheat (Section 20, SYS-12 part 1): `evidence/sys12_farms/t09c_report.md` (T-09 part 3, 12 checks) and its saves, `crates/sim/tests/farm.rs`, `docs/sections/sys12_farms.md`, `evidence/sys12_farms_sowing.png`, `sys12_farms_spring_flood.png`, `sys12_farms_harvest.png`.
- Pasture and sheep (Section 21, SYS-12 part 2): `evidence/sys12_sheep/t09d_report.md` (T-09 part 4, 16 checks) and its saves, `crates/sim/tests/sheep.rs`, `docs/sections/sys12_sheep.md`, `evidence/sys12_sheep_on_the_road.png`, `sys12_sheep_lambing.png`, `sys12_sheep_flood_move.png`.
- Walking round to cross at the junction (Section 23, G1 decision 8): `evidence/sys27_walk_round/t30_report.md` (T-30, 64 checks), `evidence/sys27_walk_round/t30_walk_round.ecsave`, `crates/sim/tests/replan.rs`, `docs/sections/sys27_walk_round.md`, `evidence/sys27_walk_round_panel.png`.
- Public works and the parish's budget (Section 24, G1 decision 3): `evidence/sys09_public_works/works_report.md` (12 checks), `evidence/sys09_public_works/works_management.ecsave`, `crates/sim/tests/works.rs`, `docs/sections/sys09_public_works.md`, `evidence/sys09_public_works_panel.png`, `sys09_public_works_junction.png`.
- The regional economy, part 1 (Section 25, G1 decisions 5, 7, 9): `evidence/sys09_regional_economy/regional_report.md` (15 checks), `evidence/sys09_regional_economy/regional_evening.ecsave`, `crates/sim/tests/regional.rs`, `docs/sections/sys09_regional_economy.md`, `evidence/sys09_regional_economy_panel.png`.
- Food from the towns (Section 25b): `evidence/sys09_towns_shopping/regional_report.md` (17 checks), `evidence/sys09_towns_shopping/regional_evening.ecsave`, `docs/sections/sys09_towns_shopping.md`, `evidence/sys09_towns_shopping_panel.png`.
- Funerals and the churchyard (Section 26, G1 decision 6): `evidence/sys14_funerals/funerals_report.md` (12 checks), `crates/sim/tests/funerals.rs`, `docs/sections/sys14_funerals.md`, `evidence/sys14_funerals_church.png`.
- Calendar years, eras and money of the day (Section 27, G1 decision 1): `evidence/sys15_eras/eras_report.md` (13 checks), `crates/sim/tests/eras.rs`, `docs/sections/sys15_eras.md`, `evidence/sys15_eras_1995_panel.png`.
- Flood defences (Section 29, SYS-13 part 4): `evidence/sys13_defences/defences_report.md` (13 checks), `crates/sim/tests/defences.rs`, `docs/sections/sys13_defences.md`, `evidence/sys13_defences_wall_holds.png`.
- Ice and snow on the roads (Section 30, SYS-13 part 5): `evidence/sys13_winter/winter_report.md` (12 checks), `crates/sim/tests/winter.rs`, `docs/sections/sys13_winter.md`, `evidence/sys13_winter_icy_morning.png`.
- A second village with its own council (Section 31, SYS-01 two settlements): `evidence/sys01_villages/villages_report.md` (10 checks), `crates/sim/tests/villages.rs`, `docs/sections/sys01_villages.md`, `evidence/sys01_villages/three_villages.png`.
- A school shared between two villages (Section 32, SYS-11, T-08 part 1): `evidence/sys11_shared_school/shared_report.md` (9 checks), `crates/sim/tests/shared.rs`, `docs/sections/sys11_shared_school.md`, `evidence/sys11_shared_school/school_panel.png`.
- A shared fire station after a road closure (Section 33, SYS-11, T-08 part 2): `evidence/sys11_fire/fire_report.md` (10 checks), `crates/sim/tests/fire.rs`, `docs/sections/sys11_fire.md`, `evidence/sys11_fire/burning_home.png`, `evidence/sys11_fire/station_panel.png`.
- 999 calls, the county's ambulances and shared first responders (Section 34, SYS-11, T-08 part 3): `evidence/sys11_ambulance/medical_report.md` (11 checks), `crates/sim/tests/medical.rs`, `docs/sections/sys11_ambulance.md`, `evidence/sys11_ambulance/cut_off_patient.png`, `evidence/sys11_ambulance/village_panel.png`.
- A branch line and commuter trains between two villages (Section 35, SYS-10 rail, T-06): `evidence/sys10_rail/rail_report.md` (16 checks), `crates/sim/tests/rail.rs`, `docs/sections/sys10_rail.md`, `evidence/sys10_rail/platform.png`, `evidence/sys10_rail/thornley.png`.
- Simulation QA (Section 36, T-19, O-11): `evidence/t19/t19_report.md` (26 checks), `crates/sim/tests/t19.rs`, `docs/sections/t19_simulation_qa.md`, `evidence/t19/burst_main.png`.
- G2 ten-year soak (Section 37, T-28 G2): `evidence/soak/soak_report.md` (19 checks), `crates/sim/src/soak_tests.rs`, `docs/sections/g2_soak.md`, `evidence/soak/two_villages.png`.
- Government grants (Section 38, GP-040): `evidence/gp040_grants/grants_report.md` (13 checks), `crates/sim/tests/grants.rs`, `docs/sections/gp040_grants.md`, `evidence/gp040_grants/village_panel.png`.
- Who owns the homes (Section 39, GP-044 part 1): `evidence/gp044_tenure/tenure_report.md` (19 checks), `crates/sim/tests/tenure.rs`, `docs/sections/gp044_tenure.md`, `evidence/gp044_tenure/village_panel.png`, `evidence/gp044_tenure/home_panel.png`.
- The way in from outside (Section 40, T-25 part 1): `evidence/t25_gateway/gateway_report.md` (14 checks), `crates/sim/tests/gateway.rs`, `docs/sections/t25_gateway.md`, `evidence/t25_gateway/village_panel.png`.
- Visitors and livestock over the county road (Section 41, T-25 part 2): `evidence/t25_visitors/visitors_report.md` (11 checks), `crates/sim/tests/visitors.rs`, `docs/sections/t25_visitors.md`, `evidence/t25_visitors/village_panel.png`.
- Watching a distant resident (Section 42, T-16): `evidence/t16_watch/watch_report.md` (8 checks), `crates/sim/tests/fidelity.rs`, `docs/sections/t16_watch.md`, `evidence/t16_watch/watched_person.png`.
- Content packs (Section 43, T-13): `evidence/t13_packs/packs_report.md` (9 checks), `crates/sim/tests/packs.rs`, `docs/sections/t13_packs.md`, `evidence/t13_packs/pack_buildings.png`.
- Scaling curves (Section 44, T-15 G2): `evidence/t15_scale/scale_report.md` (8 checks, proposed budgets), `evidence/t15_scale/scale_rungs/`, `crates/sim/tests/scale.rs`, `crates/sim/src/scale_tests.rs`, `docs/sections/t15_scale.md`.
- Water, sewers, power, gas and broadband (Section 45, T-22 G2 part 1): `evidence/t22_utilities/utilities_report.md` (17 checks), `crates/sim/tests/utilities.rs`, `docs/sections/t22_utilities.md`.
- Metro and tram with changes between them (Section 46, T-22 G2 part 2): `evidence/t22_transit/transit_report.md` (22 checks), `crates/sim/tests/lines.rs`, `docs/sections/t22_transit.md`.
- Wild animals named and found again (Section 47, T-34 G2): `evidence/t34_wildlife/wildlife_report.md` (23 checks), `crates/sim/tests/wildlife.rs`, `docs/sections/t34_wildlife.md`.
- Help with housing costs, possession and homelessness (Section 48, GP-044 part 2): `evidence/gp044_housing2/housing_report.md` (49 checks), `crates/sim/tests/housing.rs`, `docs/sections/gp044_housing2.md`.
- A seeded region of two settlements linked by road and rail (Section 52, T-01): `evidence/sec52_region/region_report.md` (13 checks), `crates/sim/tests/regiongen.rs`, `docs/sections/t01_region.md`, `evidence/sec52_region/region.png`.
- The junction editor (Section 53, T-30 G3 and T-31 G3): `evidence/sec53_junctions/junctions_report.md` (15 checks), `crates/sim/tests/jedit.rs`, `docs/sections/t30_junction_editor.md`, `evidence/sec53_junctions/junction_draft.png`.
- Streets inspected, the wildlife journal at G3, the launch register (Section 56, T-34 and T-33): `evidence/sec56_inspection/inspection_report.md` (6 checks), `evidence/sec56_inspection/register_report.md`, `docs/register/launch_register.tsv`, `docs/sections/g3_inspection.md`, `evidence/sec56_inspection/street_panel.png`.
- Damaged saves recovered, older saves migrated (Section 55, T-14 G3): `evidence/sec55_recovery/recovery_report.md` (19 checks), `crates/sim/tests/recovery.rs`, `docs/sections/t14_recovery.md`, `evidence/sec55_recovery/recovered_load.png`.
- Building works on lived-in homes (Section 54, T-23 G3): `evidence/sec54_redevelop/redevelop_report.md` (20 checks), `crates/sim/tests/redevelop.rs`, `docs/sections/t23_redevelopment.md`, `evidence/sec54_redevelop/works_paused.png`.
- Zoning along a street, a curved Georgian crescent with its own addresses, raised floors (Section 51, T-02 part 2): `evidence/sec51_zoning/zoning_report.md` (11 checks), `crates/sim/tests/zoning.rs`, `docs/sections/sys03_zoning.md`, `evidence/sec51_zoning/crescent.png`.
- Placing a building at any angle, nudging it, undo and redo (Section 50, T-02 part 1): `evidence/sec50_placement/placement_report.md` (10 checks), `crates/sim/tests/placement.rs`, `docs/sections/sys03_placement.md`, `evidence/sec50_placement/turned_cottages.png`.
- Delegates who run a council within limits you set (Section 49, SYS-16): `evidence/sys16_delegation/delegation_report.md` (14 checks), `crates/sim/tests/delegation.rs`, `docs/sections/sys16_delegation.md`, `evidence/sys16_delegation/village_panel.png`.
- Building history and condition (Section 28, SYS-14 part 1): `evidence/sys14_condition/condition_report.md` (17 checks), `crates/sim/tests/condition.rs`, `docs/sections/sys14_condition.md`, `evidence/sys14_condition_damp_cottage_panel.png`.
- Flood water into buildings (Section 22, SYS-13 part 3): `evidence/sys13_flood_harm/t09e_report.md` (T-09 part 5, 14 checks) and its saves, `crates/sim/tests/damage.rs`, `docs/sections/sys13_flood_harm.md`, `evidence/sys13_flood_harm_water_in.png`, `sys13_flood_harm_caravans.png`, `sys13_flood_harm_shop_shut.png`.
- High-street session at G3 and switching who pays (Section 57, T-11): `evidence/t11_g3/t11g3_report.md` (27 checks), the session records and saves, `switch_preview.png`, `docs/sections/t11_g3_session.md`, `docs/playtest/T-11_G3_kit.md`; G3 review pack `docs/decisions/G3_review.md`.
- Castles from pieces and a ruin restored (Section 58, T-03): `evidence/t03_castle/castle_report.md` (13 checks), `ruin_plan.png`, `restored.png`, `crates/sim/tests/castle.rs`, `docs/sections/t03_castle.md`.
- A restored castle reopened to visitors (Section 59, T-10): `evidence/t10_landmarks/landmark_report.md` (14 checks), `reopen_preview.png`, `museum_open.png`, `crates/sim/tests/landmark.rs`, `docs/sections/t10_landmarks.md`.
- Wet roads, puddles, moving water and rain rings (Section 60, G4): `evidence/g4_wet/wet_report.md` (7 checks), `street_dry.png`, `street_heavy_rain.png`, `street_drying_after_rain.png`, `brook_drizzle_moving.png`, `brook_flood_rings.png`, `crates/sim/tests/wet.rs`, `docs/sections/g4_wet.md`.
- Street level and riding the train (Section 61, G4): `evidence/g4_street/` `street_level_heavy_rain.png`, `street_level_wet_dusk.png`, `train_window_alderfield.png`, `train_window_brackford.png`, the game's `street_view` tests, `docs/sections/g4_street.md`.
- T-12 visual review kit (Section 62, G4): `docs/playtest/T-12_G4_kit.md`, `evidence/g4_review/` (`review_report.md` 11 checks, 24 pictures, `contact_sheet.png`, `manifest.md`), `crates/sim/tests/review.rs`, `docs/sections/g4_review.md`. Take the pictures again with `cargo run --release -p ec_game -- --review` (written to `out/review/`).
- Collisions shown without injury (Section 63, T-31 at G4): `evidence/t31_g4/` (`report.md` 19 checks, seven pictures, `contact_sheet.png`), `crates/placeholder_view/tests/t31g4.rs` (7), the game's `scene_view` tests (12), `docs/sections/t31_g4_scene.md`.
- Wild animals at every distance, with their names (Section 64, T-34 at G4): `evidence/t34_g4/` (`report.md` 14 checks, six pictures, `contact_sheet.png`), `crates/placeholder_view/tests/t34g4.rs` (4), the game's `wildlife_view` tests (8), `docs/sections/t34_g4_journal.md`.
- The G4 region played through, and the launch register (Section 65, T-33 at G4): `evidence/t33_g4/` (`t33g4_report.md` 13 checks, `register_report.md`, `slice_end_castle_aerial.png`, `slice_end_castle_path_street.png`), `crates/placeholder_view/tests/t33g4.rs`, `crates/sim/tests/integrated.rs` (3), `docs/sections/t33_g4_register.md`; G4 review pack `docs/decisions/G4_review.md`.
- Two settlements grow until they touch (Section 66, T-21 at G5): `evidence/t21_g5/` (`report.md` 14 checks), `crates/sim/src/conurbation_tests.rs` (15), the game's `metro_tests` (2), `docs/sections/t21_g5_conurbation.md`.
- First-session playtest (T-11 G1): `evidence/t11/` (rehearsal report, 23 checks; the session records both presets would write; `playtest_start.png`, `playtest_delivery_held.png`, `playtest_follow_cart.png`), `crates/sim/tests/playtest.rs`.

See `docs/STATUS.md` for what is done, what is not and the open questions.

## Build a village from scratch (`--blank`)

Starts on open country with one road to the wider region (white ball, east).

- Money: in Management the parish pays for roads, bridges, crossings, lights, the school, the surgery and bus stops from its account (a £3,000,000 county start-up grant, then the levy builders pay on new homes and shops). The road and building previews show the price and what the parish has; a work it cannot afford is refused with the reason. The village panel shows the books; the junction panel shows what crossings and lights cost. `--creative` builds free.

- `R` road tool. Press again to switch street / footpath / service lane. Click to start, click to finish a section; drawing continues from the end. Right-click or Esc stops.
- `C` curved roads: click the start, then where the road should bend, then the end.
- `V` bridge: the road rises 5 m on 20 m ramps and passes over what it crosses instead of making junctions.
- `Backspace` bulldozer: point at a road you built to see what removing it would do (places cut off, deliveries lost, walkers rerouted or turned back), click to remove. Refused if anyone walking on it would be stranded.
- Click a junction (no tool) to inspect it: `Tab` picks an arm, `G` cycles priority / Give Way / Stop, `Z` cycles unmarked / zebra / signal crossing, `T` puts it back on automatic controls. `L` turns traffic lights on or off, `K` steps through signal plans (shortest and longest green), `M` picks a turn from the arm and `Y` bans or allows it. These keys make a draft (Section 53): nothing changes until `Enter` applies the whole draft as one change. The panel previews the draft (what changes, the movements affected, crossing on foot, longer drives, the cost, and why it would be refused); `Shift+Enter` runs the next half hour of the village's own traffic both ways on copies and shows the estimate beside what the junction has now; `Esc` drops the draft; `Ctrl+Z` / `Ctrl+Shift+Z` undo and redo junction edits. After a road edit the panel flags what needs a look; `Enter` with no draft marks it looked at. The panel also shows what was seen before and after the last edit (waits, queues, tight gaps) and any collisions here with what the police made of them. Cars and the bus queue at the stop line and obey the signs, lights and bans; the panel shows how many went through each arm, the waits and who is waiting now. People on foot wait at the kerb (amber ring) for a gap, walk straight over a zebra while drivers give way, or press for the green man at a signal crossing; the panel shows the crossings' counts and the pedestrian lights.
- `B` building tool. Press again for the next type (cottage, terrace pair, village shop with flat, pub, workshop, school, flats, corner shop, carrier's yard, bus stop, farmyard, doctors' surgery). `X` turns it a quarter, `,` and `.` turn it a degree (Shift: 15 degrees), `/` turns it to face the nearest street with its front `;` `'` nearer or further back (6 m to start), `Alt`+arrows nudge it 10 cm (Shift: 1 m) and hold it there, Backslash turns the 1 m grid off (10 cm steps). Green outline fits, red explains why not. Just after placing, `Alt`+arrows and `,` `.` move and turn the building you placed. `Ctrl+Z` (or `Cmd+Z`) undoes a build and `Ctrl+Shift+Z` redoes it, while time stands still (pause first: once the clock moves on, the undo history ends).
- A region from a seed (`--region SEED`, Section 52): the messages preview it (its settlements, streets, houses, brook and crossings). `Shift+F10` makes the region from the next seed in its place, until you change anything in this one. The camera zooms out to 1.5 km to see it whole.
- `Shift+Z` zoning tool. Press again for the next kind (terraced houses, a Georgian terrace, semi-detached, detached). Click beside a street on the side the plots should go, then where they should end: the plots are drawn in yellow first, with their numbers and any left out. Click a plot to see its zone: `Enter` builds its house, `Shift+Enter` every free plot, `Tab` lets it build a plot a day while homes are wanted (on to start), `F2` names the street (its houses take the new addresses), `Shift+Backspace` unzones its free plots. On a building, `PageUp` and `PageDown` raise or lower its ground floor 15 cm (Shift: 5 cm) before anyone moves in.
- Building works (Section 54): click a council house on a plot. `6` drafts a rear extension (3 m; again: half a metre deeper), `7` a shop below with rooms above, the household's own door and stair built first (again: move them to a spare council home instead). The building panel previews each phase: what stays open, what closes, the access or the move, the cost and who pays, or why it cannot be done. `8` begins it (`Ctrl+8`: the delegate decides, if it has the building works power; `Alt+8` gives the council's delegate that power, or takes it away), `9` pauses or resumes the works (`Shift+9` cancels them; `Ctrl` as the delegate). One builders' crew works one project at a time. `0` divides a plot in half beside its house, `Shift+0` joins it with the plot beside it; the new plot takes a letter (1A) and the plot panel shows its history. Works on homes that are owned, let or for sale are refused in Management (Creative can override).
- `H` field: click its corners near a farmyard, then Enter (or click the first corner). The preview gives its size and where its gate will be, or why it cannot be. The farm's hands sow winter wheat in the autumn when the ground allows and harvest it the next summer; click a field to see its crop, who is out in it and its year.
- With a field inspected: `G` puts it down to grass (April to September, £375/ha) or ploughs a pasture up; `K` buys shearling ewes for its farm (up to 10 at a time, 14 a hectare of pasture at most, with a ram for every 50); `M` sends a worker to move the flock onto it. Pastures are coloured by their grass; every sheep is drawn, lambs at their mothers' sides, and a flock being moved follows the worker along the road.
- Newcomers move in on their own (the regional economy): a new home within reach of work is taken as soon as it is finished (one or two households every 20 game minutes), a home that falls empty is re-let after about 44 game hours (the usual 24 days between tenants), and where no work is within reach only retired people come. They bring their own savings and often a car or two, which they drive in from the towns; the rest walk in from the regional road. `N` closes the village to newcomers, or opens it again. Villagers looking for work apply in the towns if they can get there and about 28% find a post each villager quarter; the village panel shows who is looking and what keeps the rest from it. Newcomers arrive with a first shop from the towns, and people driving home from work there stop at a supermarket when the household still needs food (the village panel counts both).
- Funerals: build a parish church (B) and everyone who dies has a funeral there about three weeks later (in the towns if there is no church); their family go, taking the day off work. One in five is buried in the churchyard, with a grave that keeps their name; click the church to see it.
- Calendar: a new village starts in Spring 2026 and each villager year is a new calendar year; the village panel shows the era and the money prices are in. `--year 2019` starts in another year; `--relaxed` allows 1988 to 2015 (today's village in an earlier year, a creative choice), with every price read in that year's money.
- Flood defences: J draws a flood wall (J again: a flood bank) along a line, [ and ] set its height, Enter builds it; tie its ends into the valley side or close it into a ring. U fits flood guards to the building you are looking at.
- Winter roads: roads are drawn by their surface (wet darker, ice pale blue, slush grey-brown, snow white; red bars where snow has closed a road). With no tool, point at a road to see its surface; F6 puts it on the parish gritting route (amber dashes) or takes it off.
- Collisions: a scene is drawn from the case (sitting up, lying, on the stretcher, covered once a crew has seen them; crews beside the person they came for, tape while the police are there, ambulance doors open, blue lights). `Ctrl+F6` switches to gentle: no falls and anyone lying under a blanket.
- Villages: F7 founds a new village at the cursor with its own parish council (Shift+F7: looked after by the first village's council). New homes and roads belong to the village whose centre is nearest, for good, and its council collects their rent, council tax and rates and pays for the works there. The village panel lists each village and council; a building's panel says which village it is in. People cross between villages freely.
- Sharing a school: click a school and press F8 to keep 10 of its places for another village with its own council, which pays for them weekly; F8 again proposes 30 more places (10 for that village), which its council answers with Shift+F8 (yes) or Ctrl+F8 (no). The school panel shows the places, the waiting list and the proposal.
- Who owns the homes: in a new game the homes others build are for sale or to let at real 2026 prices, and households take only what they can afford: they buy outright or with a mortgage, rent from a landlord, or, if the market prices them out, take a council home. A home nobody drawn to move in can afford stands empty, and the village panel says who was priced out of what. Shift+U on a building of empty homes has the council buy them for social rent, with a Homes England grant toward each. Households' panels say what they pay and to whom; when an owner's household is gone its home is sold.
- Help with housing costs (Management only): households out of work get Universal Credit or Pension Credit with help toward the rent, owners a mortgage interest loan. Those who still cannot pay fall behind; at three months' arrears the landlord serves notice and goes to court, or the lender claims, and the bailiffs come on the law's dates. Families evicted go into temporary accommodation in an empty home, which the council pays for, until a council home is free; others stay with relatives or leave. Ctrl+U on a building switches its council between social and Affordable Rent for new lets; Ctrl+Shift+U starts or stops its homelessness prevention service, which pays off arrears for those who can keep up from now on or finds them a home before the bailiffs come. The village panel shows the benefits paid, the cases and where the homeless went.
- The way in from outside: the village panel shows what crosses the county road (crates, grain, newcomers, leavers, drives, buses) and its busiest hour against its capacity, and every crate and load of grain has a receipt. In a new game the harvest waits in the granary for the merchant's lorry. Shift+N shuts the county road for a day: deliveries, grain, movers and drives wait, the bus waits in the towns and only the railway still runs; Shift+N again (or the day passing) opens it and everything that waited comes through once.
- Visitors from the towns: in a new game friends and relatives drive in for the day, counted in and out at the county road; a household's panel shows who is visiting. The farm's sheep and hay come and go on the livestock haulier's and hay merchant's lorries, each with a receipt. Shut the county road (Shift+N) and visits are called off, visitors in the village stay until it opens, lambs and the market wait, and the flock eats its hay store.
- Watching: F on a person follows and watches them; Shift+F watches without following, so you can keep a villager in the other village, or one at work in the towns, in view from anywhere. A watched person's panel gives where they are to the millimetre (or beyond the map), how far along their road or path, and every step of their day; the village panel lists who is watched. Watching never changes what they do.
- Content packs: buildings defined in plain text files in the `packs` folder (see `packs/almshouses.ecpack`). Shift+B uses them and their buildings join the B list. A pack with anything wrong in it is refused whole, naming the line and field, and never touches your village or its save; a save carries the packs it was built with.
- Building records: click a building to see when and by whom it was built, its condition, each part's age and life, who keeps it up and its history. Parts wear out over the villager years and their owners replace them; the village panel counts homes not decent, damp or cold.
- Front doors need a street within 25 m. A shop's goods-in (orange) needs a cart way (street, service lane) that does not run through the building.
- Street level (Section 61): `` ` `` (the key left of 1) drops to eye height where the camera is looking; WASD or the arrows walk (Shift hurries), Q/E turn, + and - look up and down; walls stop you, platforms do not. `` ` `` again goes back up. `` Shift+` `` rides the nearest train or county bus from a window seat (the clock line says which train and its next stop); `` ` `` steps off beside it, `` Shift+` `` goes back up over it. Watching from a seat never changes the timetable.
- Click with no tool to inspect the village, a building, a person or a junction. Click a street, footpath or lane to see why it is closed (works, water, snow), what it joins, who may use it and its addresses. F4 opens the wildlife journal: `PageUp`/`PageDown` choose an animal and `Enter` opens it, out or not. Wild animals are drawn as themselves close up, as markers from further up and counted by district from far up; named ones always carry their name, followed ones out of sight have a pin where they were last seen, and at street level the clock says where each followed animal is. `Shift+F4` shows each journal note as it comes. `Ctrl+F4` makes all the text larger (normal, larger, largest); `Ctrl+Shift+F4` is reduced motion (the camera following something holds still and moves in one cut). F5/F9 save and load `out/village.ecsave`: a save is checked before it replaces the last one (kept as `village.ecsave.bak`), and a damaged save is rebuilt from its own journal or the newest backup of the same game opens, saying how much game time that loses. `Shift+F9` opens the newest of three autosaves (one a game day, after 03:00).
- Money: click a shop, pub, workshop or carrier's yard to see its account, stock, price and why, who is on shift, and last week's books. Homes show each household's income and spending. The village panel shows the parish. A shop restocks only through a carrier's yard: the carter fetches crates from the regional road at 06:00.
- People: the inspector shows who they are, their family, today's plan (planned and actual times), their wellbeing and why, and anything that went wrong. `P` steps through the people in a building, or through a person's household.
- Life: a villager year passes every 28 game days (the clock shows the season). People have birthdays, leave school at 17 and retire at 67. Couples meet and set up home, babies are born, young adults leave home or move away to find work, and the old die. The person panel shows birthdays and family history; the village panel shows the year so far and who has gone. Nobody vanishes: those who leave walk out by the regional road.
- Doctors: in a new game people need a GP now and then. Build a doctors' surgery and villagers take the GP and receptionist posts; the receptionist books each patient a slot that fits their day, and they walk there for it. Click the surgery for today's list and who is waiting; the person panel shows their GP and any appointment. Without a surgery within half an hour's walk, adults go to the practice in the towns by bus or car.
- Transport: villagers with no work in the village take posts in the towns beyond the map if they have a car (or the savings for one) or a bus stop near home. Build a bus stop beside a street and the county bus calls every hour, Monday to Saturday; click the stop to see the next buses and who is waiting. A full bus leaves people waiting and a second bus follows. Removing a road the bus or its passengers need is refused with the reason.

## A village with families (`--families`)

The same builder, starting in the T-05 village: Tom (a joiner) and his daughter Lily on Main Street, his
parents Joan and Arthur up Mill Lane, the Shahs above the shop and Frank the landlord. Tom walks Lily to
breakfast club, works, has a pint, fetches Lily from her grandparents, and they shop on the way home.
Try removing Mill Lane (Backspace, click it) in the early afternoon: the grandparents can no longer
reach the school and the family replans, with the reasons in the inspector.
