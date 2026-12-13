# Section 61: walk the village at street level and ride the train (G4)

Source: G4 vertical slice ("street-level exploration"; gate check "visual review at aerial and
street level"). PRD UI and camera: "Aerial camera orbit/zoom/pan, smooth transitions ...
street-level exploration, follow resident/vehicle and passenger train view. No camera-radius
dependence in authoritative simulation. Player exploration is observer mode, not required
avatar/survival gameplay." SYS-10: "Ride/follow train or bus and observe correct route; camera
does not affect schedule." The art section asks for the platform to be reviewed "from the
passenger's viewpoint as well as from above", and the cottages "at street level" in overcast
daylight and wet dusk (T-12, which comes next).

Before this section the only camera looked down on the village from above at 45 degrees (from 12
m to 1.5 km out), and could follow a person, an animal or a handcart.

Status: merged (PR #65, ed61f85). Evidence: `evidence/g4_street/`: `street_level_heavy_rain.png` (Main Street at eye
height in heavy rain: wet road, puddles, rain), `street_level_wet_dusk.png` (the same street at
18:50 in rain), `train_window_alderfield.png` and `train_window_brackford.png` (from a window
seat on the 07:10 from the towns, standing at each station: the platform and the terraces
beyond). Tests: the game's `street_view` tests (14) and one in `builder` (a new world for the view). Nothing in the simulation changed.

## Design

All of it is in `crates/game/src/street_view.rs` and the game's camera system. It reads the
world and moves only the camera.

### Street level

- **`** (the key left of 1) drops from the aerial view to eye height (1.65 m) where the camera
  was looking, facing the same way, in a 0.9 s eased move. ` again goes back up over where one
  is standing, at the height one left.
- **Walking:** WASD or the arrows walk at 1.4 m/s (Shift hurries at 4.5), Q/E turn, + and - (or
  the wheel) look up and down (to about 70 degrees).
- **Walls:** a step into a building is refused; one slides along its wall if one can. Station
  platforms are walked on. Coming down over a building puts one on the nearest open ground just
  outside it; one inside a building raised where one stood may walk, to get out. Nothing else stops a walker (it is an observer, not a villager:
  fields, gardens and roads are all open).
- **Rain round the eye:** while walking, the rain, the rings and the mist are drawn round the
  walker (the camera distance they use is set to 25 m), so heavy rain closes in to about 20 to
  100 m, as it would.
- Clicking still inspects what is under the pointer.

### Riding

- **Shift+`** rides the train or county bus nearest where one is looking (or standing), from a
  window seat: on a train 2.3 m above the rail and 0.8 m right of the middle of the front car; on
  the bus 2.0 m up, 0.6 m right. One looks out of the right-hand window, a little ahead; Q/E look
  round, + and - up and down.
- **Where the seat is** comes from the same positions the map draws (`rail_visuals` and
  `bus_visuals`, now shared from `placeholder_view`), between ticks, so the view moves smoothly
  and is where the train is on the timetable, on bridges at their height.
- **The clock line** says what one is riding: "RIDING the 07:10 from the towns: next Alderfield
  station at 07:26; 3 on board", or "standing at Brackford station since 07:31".
- **` steps off** beside the train or bus (2.5 m out on the window side, or across on the other
  side if a building stands there, else the nearest open ground), facing where one was looking,
  at street level. **Shift+` from a seat** goes back up over it.
- **When it leaves the map** (to the towns) the view comes back up over where it left: "The train
  has gone on beyond the map; back above the line."
- **Nothing to ride:** "No train or bus is on the map now; the next train leaves the towns at
  08:10." (after the last train: "tomorrow at 06:10").
- **A new world** (F9 opens a save, Shift+F10 makes another region): the view goes back up, as
  the walk or ride was in the old world.
- The walking and riding line sits above the tool's own line, which stays (clicks still use the
  tool).

### The simulation is untouched

The view only reads the world. A test rides a train for twenty minutes and runs the same world
alongside without riding: the state hashes and every train run are identical. Another rides a
whole trip and checks the seat stays on the line and the train stands at each call in timetable
order (Alderfield, the far end, Alderfield again).

### QA settings

`EC_VIEW=street` starts at street level where `EC_CAM` looks (with `EC_YAW` degrees, 0 north, 90
west); `EC_VIEW=ride` rides the nearest train or bus once one is on the map (`EC_LOOK` degrees
right of ahead).

## Design calls for Kevin

- The keys: ` for street level and Shift+` to ride (every letter and F key was taken; ` is easy
  on a Mac keyboard).
- Walking speed 1.4 m/s, hurrying 4.5; eye height 1.65 m.
- Walls stop the walker; nothing else does.
- A window seat on the right, front car; looking out a little ahead.
- Leaving a seat puts one beside the train, even between stations (it is an observer, so no
  harm), rather than only at a platform.

## Limits

- Placeholder look: buildings are boxes, trains and buses wire boxes seen from inside, so a ride
  shows the land and buildings but no carriage interior or window frame.
- No mouse look (the right button stops a tool); keys only.
- The walker is not on the ground's height (the map is flat; bridges are not walked up).
- Following a person (F) and the rides are separate: one cannot ride in someone's car or along
  with a villager on the train.
- No head bob, footstep sound or collision with people, animals or vehicles.
- The bus can be ridden only while it is on the map; its route beyond the boundary is not shown.

## Independent review

`/code-review medium 65` (Codex is out of credit) gave six findings, three important. Each one
that could be shown was reproduced by a failing test first, then fixed.

1. Important: a walker put down inside a building (coming down from above over one, or the QA
   start) could never move, as every step was refused. Test
   `a_walker_inside_a_building_can_walk_out` failed ("stuck"); now a walker already inside may
   walk, to get out, and `walker_from_aerial` puts one on the nearest open ground (`clear_of`;
   test `coming_down_onto_a_building_lands_just_outside_it`).
2. Important: the view was not reset when a save was opened (F9) or another region made
   (Shift+F10), so a ride could jump to another train of the same number or a walker stand in the
   old world's place. Tests `a_new_world_brings_the_view_back_up` and
   `another_region_or_an_opened_save_is_a_new_world_for_the_view`: the game counts worlds and the
   view goes back up when the count changes.
3. Important: stepping off never checked for a building beside the train. Test
   `stepping_off_beside_a_building_lands_clear_of_it`: the window side, then the other side,
   then the nearest open ground.
4. Minor: doc comments the refactor left on the wrong functions in `placeholder_view` (one stale
   already on main). Put back. No test (docs only).
5. Minor: after the last train the message gave tomorrow's first train as if it were today's.
   Test `after_the_last_train_the_next_is_tomorrow` failed; it now says "tomorrow".
6. Minor: the walking help replaced the tool's line, and in the aerial view + and - held together
   cancelled out. The tool's line now stays under the walking line; + and - each apply again as
   before. No test (look only).

After the fixes: game tests 110 passed, both clippies clean, formatting clean. The simulation
suite (765) passed before; since then only doc comments changed outside the game.
