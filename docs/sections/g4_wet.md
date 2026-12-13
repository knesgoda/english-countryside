# Section 60: flowing water and rain you can see (G4)

Source: G4 vertical slice ("flowing water, rain"); FD-11 (flowing rivers, rain, weather); SYS-13:
"Visible flow shader, ripples, reflections, foam and waterfalls must align to modeled flow" and
"Visual wetness, puddles, rain impact ripples ... Particle budgets, shaders and distance
degradation; not every raindrop simulated." Also "No unexplained permanent flooding after weather
clears": puddles that never dried would be the small version of that.

Before this section rain fell in the view (Section 15) and the brooks rose and flooded (Section
16), but the roads were gizmo lines that never changed and the water was a still ribbon.

Status: merged (PR #64, fd6add9). Evidence: `evidence/g4_wet/wet_report.md` (7 of 7) and five screenshots:
`street_dry.png`, `street_heavy_rain.png` (the same street after hours of heavy rain: dark, glossy,
puddles with rain rings), `street_drying_after_rain.png` (two and a half hours of sun after the
rain: still wet, puddles shrinking), `brook_drizzle_moving.png` (the Mill Brook's water moving
downstream, rings from drizzle) and `brook_flood_rings.png` (heavy rain on the flooded meadow).
Tests: `crates/sim/tests/wet.rs` (7), the game's `wet_view` tests (12) and a ribbon test in
`water_view`. Run it: `cargo run --release -p ec_headless -- wet`.

## Design

### Water on the roads (simulation)

`World.surface.paving_um` is the water held in the dips of the village's paved ways, in
micrometres, one figure for the village (`crates/sim/src/surface.rs`).

- **How much the dips hold:** 1,000 µm (1 mm). Depression storage on paving is 0.071 mm divided
  by the square root of the slope (the Wallingford figure used by InfoWorks); a village street at
  a 1 in 200 fall gives 1.0 mm. Rain beyond that runs off to the drains, so the store is the
  ceiling.
- **Filling:** every half hour of the weather, the rain or snow that fell that half hour is added
  (the same rainfall the soil gets, `fall_um`). Heavy rain fills the dips in an hour; drizzle
  takes five and a half.
- **Drying:** evaporation is the only way out of paving storage. In daylight without rain the
  roads lose twice what the ground's top layer loses (the weather's own warmth, sun and wind
  figure); at night a little for the wind only (`wind/2 + 1` µm a half hour). A wet afternoon
  dries by evening; rain that stops at dusk leaves the roads wet until morning.
- **Snow:** snow lies rather than filling the dips (the weather keeps it as snow), but while it
  falls or lies the roads stay at least wet underneath; rain on lying snow still fills them. No
  puddles are drawn while snow lies or falls.
- **In words:** dry (under 50 µm), damp, wet (300 µm and over), puddles (full).
- **Worked out with the weather:** every place that moved the weather on now calls
  `World::weather_to`, which works out the roads for the span first. Turning the weather off
  clears it.
- **Saving:** a `surface` part, written only while the village has weather and the roads hold
  water (dry roads and worlds without weather save exactly what they did before). A part that
  says the roads hold more than 1,000 µm is refused. Invariant: 0 to 1,000.
- **What it changes:** the look and the panel only. Nobody drives, walks or crashes differently
  on a wet road yet.

### How fast the brook runs (simulation)

`Brook::channel_speed_mm_s()` is the channel's flow by Manning's rule (the same as Section 16's
depth) over its wetted section: 0.17 m/s at 5 cm deep, 0.36 at 15 cm, 0.57 at 30 cm, 0.91 at 60
cm for the Mill Brook (2.5 m wide, a fall of 2 m a km, n 0.035), and 1.19 m/s at 0.89 m after a
day and a half of heavy rain. `World::water_speed_lines()` gives "Mill Brook runs at 0.6 m/s" for
the panel.

### The game

`crates/game/src/wet_view.rs`, with two systems in `builder.rs`:

- **Road surfaces:** streets (7 m between the kerbs), service lanes (1.2 m) and yards (3 m) as
  tarmac, footpaths (1.5 m) as gravel, each one mesh with a disc at every end to fill bends and
  junctions; bridges keep their height. Rebuilt only when a way is built, moved or removed.
- **Wet look:** from `paving_wet_pm()`; tarmac goes from mid grey and rough (roughness 0.92) to
  nearly black and glossy (0.2); gravel darkens but stays rougher. The change comes in over the
  first part of the filling, so damp roads already look darker.
- **Puddles:** one dip every 9 m or so of street or yard, placed by a hash of the way's number
  (most by the kerb, some in the wheel tracks), so a street keeps its puddles. They appear once
  the roads are wet, at a third of their size, and grow to full size as the dips fill; they
  shrink again as the roads dry.
- **Moving water:** the brook's ribbon has texture coordinates along its length, and a small
  repeating pattern of light streaks moves downstream at the brook's own speed each frame (in
  real seconds, like the rain; held still when paused). A faster brook visibly runs faster.
- **Rain rings:** growing, fading rings where rain lands on the brook (on the flooded meadow
  when it is out of its banks) and in the puddles, more in heavier rain, only near the camera's
  focus and only within 260 m (a ring a few centimetres across cannot be seen from further).
- **Text:** the clock line adds "roads wet" or "puddles on the roads"; the village panel adds the
  water held and each brook's speed.
- **Sky preview (O):** the cosmetic preview shows rain-wet roads for a rainy sky without changing
  the village's roads.
- **QA:** `EC_RAIN=heavy|rain|drizzle|after|dry` holds a sky for screenshots (`after` rains hard
  for six hours then holds a clear sky).

## Sources

- Innovyze InfoWorks ICM help, Depression Storage / Initial Losses: Wallingford procedure depth
  0.071 mm / sqrt(slope) for paved surfaces.
- TU Delft OpenCourseWare, Urban hydrology, urban processes: depression storage on impervious
  surfaces is emptied only by evaporation.
- Manning's equation and roughness as in Section 16 (`docs/sections/sys13_water.md`).

## Design calls for Kevin

- The 1 mm store at a 1 in 200 fall for every paved way in the village.
- Daylight drying at twice the ground's top layer; night drying for the wind only.
- Snow keeps the roads wet underneath.
- Wet roads change the look and panel only (no effect on driving, walking or collisions yet).
- Puddles show from "wet" at a third of their size; one per 9 m of street.
- The water's pattern moves in real time, not game time.

## Limits

- Placeholder looks: puddles and roads are flat shapes with no reflections of the sky or
  buildings (no reflection pass yet), no normal maps, no foam.
- One wetness for the whole village: no drier roads under trees or in the lee of buildings.
- Snow and grit on the roads are still shown by Section 30's coloured lines, not on the new
  surfaces.
- The flooded meadow has rings but no moving pattern; no weirs or waterfalls exist to foam.
- No wet roofs or walls; the map is flat, so no water running downhill along the gutters.
- Stairs, temporary and closed ways stay lines only.
- The street-level camera to see it all from the pavement is the next section.

## Regression

Worlds with weather now save one more part while their roads are wet. Every save that differed
from main was the same once that part was taken out (heavy rain at dusk and held snow, the big
flood and closed ford, flood moves, water in, the defences storm and wall peak, the snow day, the
burst main, the soak halfway, the gateway shut, the weekend visitors). Every other report is the
same apart from timings and hashes, and the scale checks are unchanged.

## Independent review

`/code-review medium 64` (standing in for Codex, which is out of credit) gave eight findings: one
important, seven small. Seven were reproduced by a failing test first, then fixed:

1. **Falling snow filled the road dips as if it were rain** (important), so a few hours of snow
   read "puddles on the roads". Snow now only keeps the roads wet underneath; rain on top still
   fills them. Test `falling_snow_keeps_the_roads_wet_but_does_not_fill_the_dips`; the report's
   snow check now asks that the roads are wet but not full. With it, puddles are hidden while snow
   lies or falls and in the snow preview (`no_puddles_under_snow`).
2. **The water pattern jumped back once an hour** because the seconds were wrapped at an hour
   before the speed was applied. Worked out in f64 and wrapped only at the end
   (`the_water_pattern_does_not_jump_on_the_hour`).
3. **Each brook's material was sent to the GPU every frame**, even when paused. It now changes
   only when the pattern has moved a 1/1024 step or the colour changes. No test (it needs the
   renderer); checked by reading.
4. **Joining road ends compared each end with every other.** Now a set. The test
   (`the_road_mesh_is_quick_for_a_big_town`, 40,000 streets under a second) passed before the
   change as well, so this one was not reproduced; the test stays as a guard.
5. **Puddles in a yard's wheel tracks could reach past the yard** onto the grass. Clamped inside
   (`puddles_in_a_yard_stay_in_the_yard`, 400 yards).
6. **With no street long enough for a dip, the dips were looked for every frame.** Found once
   per change of the streets (`dips_are_found_once_until_the_streets_change`).
7. **On a flood, rings fell on ground a bank keeps dry, up to 400 for each stretch.** A ring on
   the flood now needs the simulation's water there (`water_from`), and a frame draws at most
   1,500 (`rings_on_a_flood_fall_only_on_water_and_are_capped`: 21 of 400 were on dry ground
   before).
8. **The report's "saved while wet" check matched the word anywhere.** It now reads the save's
   list of parts (`has_part`), and a test checks the part is there while wet and not when dry.
