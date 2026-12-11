# Section 9: people on foot at junction crossings (SYS-02 with SYS-10)

Source: PRD v0.18 SYS-02 (junction crossings: unmarked, zebra, signal) and SYS-10 (vehicles and people
share the junction), with the pedestrian part of T-30 (G2). Builds on Section 2 (crossing records on every
junction arm, settable with `Z` in the junction panel but not yet obeyed), Section 3 (people walking their
day) and Section 8 (cars and buses at junction controls).

Status: branch `sys02/crossings`, in review.

## Why this slice next

Since Section 2 the player could paint a zebra or put in a signal crossing, and since Section 8 cars and
buses obeyed the junction, but people on foot walked straight through as if the cars were not there. This
slice makes a crossing mean something to both sides, and measures what each kind costs the people walking
and the people driving.

## What was built

1. **Which roads someone crosses.** A person walking through a junction keeps to the left-hand side of
   the way they are walking and goes round the junction, crossing each road in between; or they cross the
   road they came along first and go round the other way. They take whichever crosses fewer roads; on a
   tie, fewer main roads; then the left-hand way. Walking up a lane and straight on over Main Street means
   crossing Main Street once; turning the corner into the next road means crossing nothing.
2. **The kerb.** They step off 3 m before the junction and are clear 3 m after it. At the kerb they go or
   wait by the kind of crossing on each road they cross (UK Highway Code):
   - **Unmarked** (the default): they wait for a gap. Following rule H2, drivers turning into or out of
     the road give way to people crossing or waiting to cross it, so only vehicles going straight on
     within 5 s make them wait (at traffic lights, vehicles with green). After 30 s at the kerb they take
     a 2 s gap.
   - **Zebra**: they walk straight on, unless a vehicle is already over the crossing. Drivers give way to
     anyone on the zebra or about to step on (within 2 s).
   - **Signal**: they press the button and wait for the green man.
   Nobody ever steps on while a vehicle is over the crossing, and no vehicle enters the junction while
   someone is on the crossing of a road it uses. A walk with no waiting takes exactly as long as before;
   a wait makes them late by exactly the wait.
3. **Pedestrian lights without traffic lights** (one controller per junction, for all its signal
   crossings). Traffic goes until someone presses the button, and for at least 20 s after the last green
   man. Then amber for traffic (3 s), the green man with traffic held (7 s), and the red man while those
   on the crossing finish (5 s). Vehicles using a road with a signal crossing stop at the line unless
   traffic is going. With nobody waiting the lights rest with traffic going.
4. **Traffic lights with a green-man stage.** At a junction with traffic lights, someone waiting at a
   signal crossing adds a stage after the current green: amber, then every arm on red while the green man
   shows (7 s), then 5 s to clear, then the next arm's red and amber. The lights no longer rest on green
   while someone waits for the green man.
5. **Families.** A parent with children walking together, and a household walking in from the gateway,
   wait at the kerb together and cross together.
6. **Changes under foot.** Building a road onto someone's walk splits it at the new junction and they
   obey it. Someone waiting at the kerb keeps their place (and their wait so far) when the roads change
   elsewhere; taking a signal crossing away releases them under the new rule; removing the road they were
   crossing towards turns them back, released from the kerb.
7. **Invariants**, checked with all the others every second in the tests and in T-30: crossing records
   match the walks they belong to; nobody is on a crossing with a vehicle over it; nobody waits at a kerb
   for 20 minutes; anyone waiting for the green man has one coming; pedestrian lights are never stuck
   showing red to traffic with nothing pending; no junction has both pedestrian lights and traffic lights.
8. **Builder.** People waiting at the kerb have an amber ring at their feet. The man on a signal
   crossing's pole is green while people may cross, red otherwise. Junction panel: "People on foot", the
   pedestrian lights' state, and per crossing how many crossed, the mean and longest wait, how many wait
   now, how many times vehicles gave way and how many green men. Person panel: "at the kerb at JCT-0000:
   waiting for the green man to cross Road 2 from the west (1s)".
9. **Saves.** A new optional save chunk (`walkers`): people whose walk takes them over a junction
   crossing, the pedestrian lights and per-crossing counts. None of it is kept until crossings matter:
   the first car or bus on the roads, traffic lights or a signal crossing turns it on and picks up
   everyone already walking. Until then a world saves exactly as before, so the frozen G0 fixture, T-05
   and T-07 are unchanged byte for byte. Loading a save from before this section that already has
   vehicles on the roads, traffic lights or a signal crossing turns crossings on, with pedestrian lights.

## Evidence

- `evidence/sys10_junctions/t30_report.md` (`ec_headless t30`): 56 of 56 checks. The 33 driver checks from
  Section 8 have the same numbers (only their hashes moved, because the saves now carry the `walkers`
  chunk). New: the busy crossroads with the same 196 drivers and 24 people on foot, 8 from each arm,
  walking to another arm through the junction in the peak, under four set-ups, each run twice and once
  through a save:

  | Crossings | People on foot: wait (s, mean / worst) | Vehicles gave way | Green men | Drivers: delay (s, mean / worst) |
  |---|---|---|---|---|
  | Unmarked (defaults) | 1.2 / 8 | 6 | - | 2.8 / 15 |
  | A zebra on every arm | 0.0 / 0 | 13 | - | 3.2 / 25 |
  | Pedestrian lights on every arm | 2.9 / 22 | - | 12 | 5.4 / 39 |
  | Traffic lights with a green-man stage | 4.8 / 15 | - | 14 | 25.0 / 77 |

  For comparison, the same drivers with no one on foot: 2.6 / 14 s with Give Way, 17.5 / 42 s with the
  lights. Each run checks everyone arrives (drivers and walkers), no conflicting admissions, every road
  crossed on foot counted at its crossing (16 of 16), and identical hashes three ways.
- `evidence/sys02_crossings/t30_on_foot_*.txt` and `.ecsave` (written by `ec_headless t30`): the moment
  most people waited for the green man, and the moment most drivers were held for people at the zebras.
- `crates/sim/tests/crossings.rs` (11 tests): which roads a walk crosses; nothing kept until crossings
  matter, then everyone walking picked up (a parent and child as one party); an unmarked crossing waits for
  a straight-on car and arrives late by exactly the wait; a driver turning out of the lane waits for
  someone about to cross it (H2) and the walker is not held up; a zebra stops a straight-on car instead;
  pedestrian lights go amber, green man, red man and back, holding the car until traffic goes; traffic
  lights add an all-red green-man stage; a wait at the kerb survives a save with the same hash after; a
  parent and child wait and cross together; a road built elsewhere keeps someone's place at the kerb,
  removing the signal crossing releases them, and removing the road ahead turns them back. One more from
  the review: a save from before this section with a signal crossing (or a car on the road) turns
  crossings on when loaded, with pedestrian lights, so people there are not left waiting for a green man
  that never comes.
- Screenshots (from the T-30 saves): `evidence/sys02_crossings_green_man.png` (two people waiting at the
  kerb, red men on the poles, pedestrian lights amber for traffic, the junction panel),
  `evidence/sys02_crossings_person_waiting.png` (Robin Walker 3's panel), `evidence/sys02_crossings_zebra.png`
  (drivers giving way at the zebras; counts in the panel).
- T-05 15 of 15, T-07 14 of 14, frozen G0 fixture unchanged (9dbdd319df11ba21); their reports match the
  committed ones apart from the build line and wall time.
- `evidence/sys08/life_report.md`: every line of the ten-year run is unchanged; the hash moved
  (ca86b7edeaf34a1b to f8cfc522bb4bc555) because the town has cars, so crossings are tracked and saved.
- `evidence/bench_cloud_container/ladder_sys02_crossings.md`: ladder hashes unchanged at every rung, wall
  times within noise of main.

## Provisional numbers (for G1 review)

| What | Value | Why |
|---|---|---|
| Kerb | 3 m before the junction, clear 3 m after | A narrow village junction mouth |
| Gap at an unmarked crossing | 5 s, 2 s after waiting 30 s | Crossing 6 m at walking pace takes about 5 s |
| Drivers see someone about to step on | 2 s | A zebra's approach |
| Pedestrian lights | Traffic at least 20 s, amber 3 s, green man 7 s, red man 5 s | Typical UK pelican and puffin timings |
| Green-man stage at traffic lights | 7 s, then 5 s clearance | As above |
| Stranded at a kerb | 20 min | Never expected |

## What the numbers say (for Kevin)

At village traffic a zebra is the cheapest way to help people across: nobody on foot waited at all, and
drivers lost 0.6 s each on average over unmarked crossings. Pedestrian lights cost drivers about twice as
much as a zebra and make people wait longer (2.9 s on average, up to 22 s), because the lights hold
traffic for a fixed time even when one person crosses. Traffic lights with a green-man stage are the
dearest for everyone: people waited 4.8 s and drivers 25 s on average, against 17.5 s at the same lights
with nobody on foot. That matches real quiet junctions, where signals mostly pay off for safety and for
heavy traffic, not for delay.

## Known limits (honest list)

- People cross only at a junction's legs. Crossings away from junctions (a zebra outside the school),
  pavements, footways beside roads and which side of the road someone walks on come later.
- A walker is a point on the road's centre line, so in the placeholder view someone at the kerb stands on
  the road 3 m from the junction. Kerb positions in the art come with the pavements.
- Everyone walks at the same pace; nobody runs for the green man or crosses on red.
- The green-man stage at traffic lights holds every arm (all-red). Stages that let some traffic go with
  the green man come with lane-level junctions.
- The pedestrian lights' timings are one plan for every junction; no per-crossing plan yet.
- The ten-year town runs about 5 to 10% slower than main (3.7 to 3.8 s against 3.4 to 3.6 s) now that
  walks through junctions are tracked once there are cars. The ladder has no cars, so it does not show
  this; a ladder rung with traffic is a G1 task.
