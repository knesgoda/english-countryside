# Section 44: scaling curves across the Core reference sizes (T-15 G2; SYS-24)

Source: T-15 (G2, G5, G7): "G2 records scaling curves across Core reference sizes. G5 meets documented
Mac budgets at 100, 1k and 10k residents." SYS-24 names the Core reference world: "100, 1k and 10k
residents, 2 settlements, fixed-seed daily routines, 1×/accelerated time, active follow, weather, rail,
restore; target 30 fps minimum and aspiration 60 on named reference Mac", and asks that "from the first
baseline", budgets be agreed for "simulated minutes per second, P95 tick time, backlog and recovery, peak
memory, P95 route-edit response and checkpoint save/load latency". "A failed budget blocks the affected
gate until the team measures the bottleneck, changes the implementation or obtains approval for a
revised budget."

Status: in review (PR to follow). Evidence: `evidence/t15_scale/scale_report.md` (8 of 8 checks),
`evidence/t15_scale/scale_rungs/` (one record per size). Tests: `crates/sim/tests/scale.rs` (4),
`crates/sim/src/scale_tests.rs` (7), and a new crossing test in `crates/sim/tests/crossings.rs`; each fix
was checked to fail its test when undone. Run it: `cargo run --release -p ec_headless -- scale`
(about 13 minutes, nearly all of it the 10k town; `--sizes 100,1000` takes seconds).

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
3. **Profiled**: every event timed by kind, and every collision and district sweep (including those
   made while skipping quiet seconds), to name where the time goes.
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
   `at_a_t_junction_people_cross_the_mouth_of_the_arm_not_the_junction`. The one broken check in those
   runs, a five-year-old with no responsible adult, went with it: they had been hit twice (once by the
   ambulance leaving the scene), treated where they lay and left to walk on alone. That last part is
   still possible and is noted under the limits.
3. **Slow checks.** Three searches grew with the whole town rather than with what was near:
   - who might reach a street crossing: now only vehicles whose route passes that kerb;
   - where each queued vehicle stands: worked out once per queue, not once per vehicle per check
     (`QueueAhead`); test `queue_positions_worked_out_once_match_one_at_a_time`;
   - the incident a touch belongs to: an index by vehicle and person, not a search of every incident
     since the world began; test `the_incident_index_finds_what_a_search_finds`.
   - which vehicles can reach someone stepping into the road: likewise only those whose route
     passes there; test `vehicles_near_a_crossing_match_asking_every_vehicle`.
   The collision sweep also remembers each body's track and each lane position within a sweep.
4. **Taking a street away searched a route home for every commuter.** Before a road goes, the game
   checks that everyone at work in the towns can still get home and that every commuter keeps a way
   out, by car or by bus. It searched a route for each person: 6 ms at 1k, 33 ms at 3k, 0.44 s at 10k.
   It now works out who is connected to the boundary once for the whole town (`WaysOut`): 0.04 s at
   10k. Test: `ways_out_worked_out_once_match_a_search_for_each_home` (every home, every road taken
   away in turn, with a road shut for works).

All 40 earlier reports were rerun. Every check still passes. Reports with T-junction crossings (the
ten-year soak, the gateway, visitors and watching) moved slightly: hashes, and in the soak a few
payments and boardings. Saves with people part-way over such a crossing differ.

## Results

`ec_headless scale`, all five sizes on the final build, one after another on a quiet machine (cloud
container, 4 cores). 8 of 8 checks pass: every size laid out by ordinary commands with nothing
refused, people in both places, all but at most two homes filled, the world sound before and after the day,
watching and profiling changing nothing, the noon save loading and running on to the same midnight,
and all 20 road edits taken.

| people | a weekday takes | game minutes a second | P95 busy second | worst second | save (size, save / load) | road edit P95 | memory (one world / peak) |
|---|---|---|---|---|---|---|---|
| 84 | 2 ms | 632,000 | 7 us | 0.0 ms | 163 KB, 1 / 1 ms | 0.1 ms | 9 / 12 MB |
| 260 | 19 ms | 77,000 | 14 us | 1.0 ms | 476 KB, 3 / 2 ms | 0.3 ms | 10 / 16 MB |
| 1,062 | 0.13 s | 11,100 | 29 us | 1.6 ms | 1.9 MB, 12 / 9 ms | 1 ms | 12 / 35 MB |
| 3,225 | 1.95 s | 737 | 274 us | 21 ms | 6.2 MB, 41 / 28 ms | 5 ms | 27 / 101 MB |
| 10,604 | 109 s | 13 | 7.0 ms | 779 ms | 20 MB, 138 / 87 ms | 59 ms | 83 / 347 MB |

**At the game's speeds**, up to 3,000 people every speed keeps 100% of its pace; at 3k a handful of
frames in the day (1 at 1x, 4 at 300x) run over their share, none for long. At 10,000 people 60x keeps
99.7% of its pace but 300x keeps 89%, with one slow stretch of 42 s, and 1x has 269
frames a day over 30 fps (the worst 0.8 s, at 17:00).

**The curve bends between 3k and 10k.** Three times the people cost fifty times the time. The town
has one road out to the county, so its 5,438 cars meet in one rush: 3,091 vehicles on the roads at
the peak, against 657 at 3k. Two thirds of the 10k day is the collision sweep (checking everyone
crossing a road against the vehicles that could reach them, and in a jam that is hundreds), and a
quarter is people's steps on foot (each step onto a crossing asks which vehicles are near). Below 1k
nothing stands out: departures, planning and the sweep share the little time there is.

**One person was hurt in the 10k day** (none at 3k, over the measured day or the four days before
it). Replayed with the log on: at 06:54 a car on Road 19 touched someone crossing between junctions at
4.7 mph (just over the 4.5 mph below which a touch is harmless); a minor injury, treated at the scene
by the ambulance 16 minutes after the call. The same day logged 4,245 harmless touches (in the 3k
probes every one was someone walking into a car standing still). Each is kept in the collision record
as an incident, so at 10k that record grows by about 4,000 a day; worth thinning (people stepping round
a standing car) when the jam work is done.

**Proposed budgets** (for Kevin at G2 review; G5 judges them on the reference Mac). At 100 and 1,000
people everything is well within. At 10,000 people:

| budget (proposed) | 10k here | |
|---|---|---|
| Save and load each within 1 s | 138 / 87 ms | within |
| Peak memory within 2 GB | 347 MB | within |
| Road-edit response P95 within 100 ms | 59 ms | within |
| 60x keeps 99% of its pace | 99.7% | within |
| 300x keeps 95% of its pace | 89.4% | over |
| P95 frame under 33.3 ms at every speed (SYS-24) | 35.7 ms of simulation at 300x | over |
| 1x never under 30 fps | 269 frames a day | over |
| At least 60 game minutes a second flat out | 13 | over |
| P95 busy second within 1 ms | 7.0 ms | over |

On the G0 ladder (the same fixtures, ending in the same hashes) the reference Mac ran 2.3 to 3.2
times as fast as this container (`evidence/bench_mac/ladder_g0.md` against
`evidence/bench_cloud_container/ladder_runs.md`). At that ratio the 10k town would make about 30 to 42
game minutes a second and its P95 busy second would be 2 to 3 ms: closer, not there (the frame figures
do not scale so simply; G5 measures them). What would close it: the collision sweep and the crossing checks finding nearby vehicles from an
index of who is on each road piece, rather than looking at every vehicle on the move, which is where
the remaining time is; and a town layout with more than one road out (the jam is partly the test
town's own). Both are G5 work.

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
- **A child treated at the scene walks on alone.** Found in the first 3k runs (now gone with the
  crossing fix): a five-year-old, unhurt enough to be treated where they lay, carried on by themselves.
  A child should be taken on by the crew or a parent sent for; left for the harm and emergency work.
- **One test town shape.** A spine with side streets and one county road. Other shapes (a crossroads
  town, several roads out, a high street of shops) will move the curve; G5 should measure two.
