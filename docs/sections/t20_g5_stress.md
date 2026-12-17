# Section 72: the stress day (T-20 at G5)

Source: T-20 (G5, SYS-24, SYS-25): "Stress rapid construction, route edits, saves, accelerated
speed, peak travel and weather; profile memory/frame/tick/queue, retain evidence."

Status: in review. Checks: `ec_headless t20g5` (10). Evidence: `evidence/t20_g5/`. Tests:
`crates/sim/src/t20g5_tests.rs` (7).

## The stress day

T-15's test regions (a market town with a village beside it, at 1,000, 3,000 and 10,000 people)
each live one weekday twice: once left alone, once under stress. Everything the stress does goes
through ordinary player commands, timed as the game would give them.

- **Rapid construction, 07:00 to 10:00:** a command every 30 game seconds, 360 in all. A new
  estate north of the town: a road up from the town's spine in 80 m pieces, five streets of 300 m
  off it, both sides zoned (terraces, semis, detached, Georgian in turn), then one plot built
  after another. 340 new homes, which households move into through the rest of the day.
- **Route edits through the morning rush, 07:00 to 10:00:** one every five minutes, 36 in all, six
  sorts in turn, each round at another place in the town: roadworks for 30 minutes on a street,
  traffic lights put on a junction (or taken off where it has them), a turn banned (or the ban
  lifted), a short new street built off the town's edge (or taken away again).
- **Weather:** heavy rain held from 06:00 to 10:00, through the morning rush; snow from 16:30 to
  19:30, through the evening's.
- **Saves:** every game hour the world is saved and loaded back, and the loaded world must be the
  same world (its state hash).
- **Accelerated speed and peak travel:** every second's simulation is timed, and the day is
  replayed at 1x, 30x, 60x and 300x frames (as T-15) to see whether each speed keeps up.
- **Watched:** every game minute the events waiting, vehicles on the road and queued, the longest
  wait in a queue, people on foot and held at a kerb, open emergency cases and households; every
  ten minutes the world's invariants; every hour save size and times and the process's memory.

Then the same stressed day again three ways: from a save made at 08:30, in the middle of it, with
the stress carrying on (must end the same); with every kind of work timed (must end the same: the
profile, and proof that timing changes nothing); and the unstressed day for comparison.

## Checks

1. Each region is laid out by ordinary commands and lived in.
2. Rapid construction: all 360 commands given on time, at least 95% taken, at least 100 homes
   built, every refusal with its reason.
3. Route edits: all 36 given on time, every sort taken at least once, every refusal with its
   reason. (A turn ban may rightly be refused: in the 3,000 town most bans tried would leave
   someone no way home by car.)
4. Weather: the rain and the snow held for every minute of their windows.
5. 24 saves, each loading back to the same world.
6. The world stays sound: 144 invariant checks, no problems.
7. The same stress gives the same world: profiled, and from the 08:30 save.
8. After each stress the day settles within two hours: no backlog. Each hour, events waiting per
   household within a quarter of the unstressed day's same hour, and the longest wait in a queue
   within a quarter (or two minutes more). Busy time is not judged here: the estate fills with
   households all day (a third more by the afternoon at 1,000), and they cost what they cost. It
   is in the report, hour by hour.
9. Memory, frames, ticks and queues profiled and kept for every size (CSV of every minute and
   every hour).
10. At 1,000 people every budget holds under stress (T-15's budgets, plus a command's response,
    every save and load under a second, memory under 2 GB). Judged only where 1,000 is run.

## Results

RESULTS

## Found and fixed by the stress day

1. **Children left at school when their grown-up was held at a crash scene.** At 1,000 people a
   collision at 17:26 held the county buses and a queue of cars for an hour; sixteen children
   waited at school for parents on those buses or in those cars, and when the school's late care
   closed at 18:30 they were counted as left with no one. The school keeps a child for a parent
   held up on the way (Section 65), but nobody held at a scene was counted as held up. Now
   everyone aboard a vehicle held at a scene, held back from a junction by it, or queued behind
   one held back, has the note "waiting for the way to open: a collision ahead on (road)". Test
   `everyone_held_by_a_collision_scene_is_held_up_on_their_way`.
2. **A street that stranded nobody could not be taken away while works closed the way out.** With
   roadworks on the town's only road out, taking away a short new street at the far end of the
   town was refused: "89 people driving to or at work in the towns would have no road home". The
   works, not the street, kept them from home. Now a removal is refused only for a way home the
   removal itself takes: for good (on the roads built) or for now (on the roads open) where they
   had one. Test `a_street_that_strands_nobody_can_go_while_works_close_the_way_out`.
3. **Every new house set every vehicle on the road off again.** Each building (and each road
   edit) rebuilt every vehicle's motion from where it was, which called off each driver's arrival
   and booked it afresh. At 3,000 people, by 10:00 the event queue held some 40,000 called-off
   arrivals (ten times the unstressed day's queue) and the day ran far slower than it should.
   Now a vehicle whose way was not split by the edit and whose junctions ahead are the same
   carries on as it was. Test `a_new_house_leaves_drivers_elsewhere_on_their_way` (261 of 271
   drivers were set off again by one house at 08:40).

## Limits

- One weekday per size; the stress is the same every time (fixed places in turn, not random).
- Busy time after the stress is reported, not judged (the town has grown).
- Timings are the cloud container's; the reference Mac is about 2.7 times faster (T-15 Mac run).
- People waiting at a kerb for a car held at a scene to move on can wait a long time (known from
  Sections 69 and 70).
