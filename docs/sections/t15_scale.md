# Section 44: scaling curves across the Core reference sizes (T-15 G2; SYS-24)

Source: T-15 (G2, G5, G7): "G2 records scaling curves across Core reference sizes. G5 meets documented
Mac budgets at 100, 1k and 10k residents." SYS-24 names the Core reference world: "100, 1k and 10k
residents, 2 settlements, fixed-seed daily routines, 1×/accelerated time, active follow, weather, rail,
restore; target 30 fps minimum and aspiration 60 on named reference Mac", and asks that "from the first
baseline", budgets be agreed for "simulated minutes per second, P95 tick time, backlog and recovery, peak
memory, P95 route-edit response and checkpoint save/load latency". "A failed budget blocks the affected
gate until the team measures the bottleneck, changes the implementation or obtains approval for a
revised budget."

Status: in review (PR to follow). Evidence: `evidence/t15_scale/scale_report.md` (RESULTS_CHECKS),
`evidence/t15_scale/scale_rungs/` (one record per size). Tests: `crates/sim/tests/scale.rs` (4),
`crates/sim/src/scale_tests.rs` (4), and a new crossing test in `crates/sim/tests/crossings.rs`; each fix
was checked to fail its test when undone. Run it: `cargo run --release -p ec_headless -- scale`
(about RUN_TIME; `--sizes 100,1000` for a quick look).

## What is measured

**One region per size, built from a blank map** with the commands a player uses, and every system a
new game turns on (health, harm, 999 calls, weather, winter roads, works, the regional economy, funerals,
grants, tenure, gateways, visitors, the calendar, building condition):

- a market town (Hollowmere, three people in four) along a north-south spine with side streets; up to
  300 people it is a village street of cottages, above that a dense town of flats over shops;
- a village (Fernley) with its own parish council, a lane's walk west, laid out the same way;
- a branch railway with a station at each, and a bus stop at each;
- households move in until every home but one in a hundred is taken (at most 12 days).

Sizes: 100, 300, 1,000, 3,000 and 10,000 people (100, 1k and 10k are the Core reference sizes; 300 and
3k fill in the curve). Seed `0xEC44_0001`.

**Then one ordinary weekday**, midnight to midnight, is run from the same start five ways:

1. **Timed**, with eight residents watched (the game's follow): every second with anything in it is
   timed on its own.
2. **Unwatched**: what watching costs, and that it changes nothing else.
3. **Profiled**: every event timed by kind, to name where the time goes.
4. **Restored**: run to noon, saved, loaded, run on to midnight; it must end exactly as the timed run.
5. **Edited**: at 08:00, twenty road edits (ten closures for works, five new streets, five new streets
   taken away again), each on its own copy, timed from the command to the end of the next game minute.

**At the game's speeds.** The game runs the simulation inside its frames (each frame runs the seconds
its speed owes; a slow frame slows the game, it never builds a backlog). From the timed seconds the
report works out, for 1x, 30x, 60x and 300x at 30 frames a second with half of each frame (16.7 ms)
for the simulation, how many frames run over, the longest slow stretch, and how much of the chosen
speed the game keeps over the day. That is the "backlog and recovery" measure for a game with no
backlog.

**Memory**: each size runs in its own process; one world's resident memory, and the process's peak
(several copies of the world are alive at once for the comparisons).

## What the bigger towns found, and the fixes

The first run at 3,000 people did not finish a day in over two minutes. What it found:

1. **Cars waited for ever for someone hurt in the road.** After a collision at the town's main
   junction, turning cars gave way to the casualty, and to whoever stayed with them, as if they were
   waiting at the kerb to cross. The ambulance queued behind them never arrived. Someone down in the
   road is now left to the scene's own cordon (`walkers_block`). Test:
   `someone_down_at_a_kerb_is_not_given_way_to_as_if_waiting_to_cross`.
2. **People crossing at T-junctions walked slant through the middle of the junction.** On the side of
   a T-junction with no road, the pavement goes straight on; someone crossing an arm from there was
   laid out from a point level with the junction's centre to the far corner, cutting through the
   junction where cars turning between the other two arms go. Neither gave way: the walker looks for
   vehicles using the arm they cross, and a car turning between the other two arms does not use it. The
   town is mostly T-junctions off its spine, so in four days at 3,000 people 63 people were hit (some
   killed), and 398,000 harmless bumps with queued cars were logged (a 57 MB save). Crossings now go
   square over the arm's mouth, level with the far corner (`crossing_points` in `bodies.rs`). After the
   fix: nobody hit, 78 bumps, a 6 MB save, and a day at 3k in 3 s instead of 15 s. Test:
   `at_a_t_junction_people_cross_the_mouth_of_the_arm_not_the_junction`. A five-year-old left on their
   own after being hit twice (once by the ambulance leaving the scene) is gone with it.
3. **Slow checks.** Three searches grew with the whole town rather than with what was near:
   - who might reach a street crossing: now only vehicles whose route passes that kerb;
   - where each queued vehicle stands: worked out once per queue, not once per vehicle per check
     (`QueueAhead`); test `queue_positions_worked_out_once_match_one_at_a_time`;
   - the incident a touch belongs to: an index by vehicle and person, not a search of every incident
     since the world began; test `the_incident_index_finds_what_a_search_finds`.
   The collision sweep also remembers each body's track and each lane position within a sweep.

All 40 earlier reports were rerun. Every check still passes. Reports with T-junction crossings (the
ten-year soak, the gateway, visitors and watching) moved slightly: hashes, and in the soak a few
payments and boardings. Saves with people part-way over such a crossing differ.

RESULTS

## Limits

- **Cloud container, not the reference Mac.** The shapes of the curves and the ratios between sizes
  carry over; the times do not. The G5 numbers come from the Mac.
- **Headless only.** No rendered frames: the frame figures model the game's loop with half of each frame
  kept for drawing. Rendered benchmarks wait for the art and scale gates (T-28).
- **One layout per size, one seed, one weekday.** No weather events, works season or flood in the
  measured day (the systems are on; nothing happened to fall that day).
- **The game's loop runs the simulation in the frame.** A busy second at 1x shows as one slow frame.
  Moving the simulation to its own thread (as SYS-24 suggests, "independent simulation backlog") would
  hide that; it is noted, not done.
- **Budgets are proposals** for Kevin to agree at G2 review; none is a gate yet.
