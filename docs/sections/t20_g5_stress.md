# Section 72: the stress day (T-20 at G5)

Source: T-20 (G5, SYS-24, SYS-25): "Stress rapid construction, route edits, saves, accelerated
speed, peak travel and weather; profile memory/frame/tick/queue, retain evidence."

Status: merged (PR #79, 81c14be). Checks: `ec_headless t20g5` (10). Evidence: `evidence/t20_g5/`. Tests:
`crates/sim/src/t20g5_tests.rs` (8), `folk.rs` `section72` and `section72_kin` (2).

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

`ec_headless t20g5` in the cloud container (4 cores), 12.5 minutes: **10 of 10 checks pass** at 1,000, 3,000 and 10,000 people (`evidence/t20_g5/report.md`, with every minute and every hour of each size as CSV).

| | 1,000 | 3,000 | 10,000 |
|---|---|---|---|
| building commands taken | 360 of 360 | 360 of 360 | 360 of 360 |
| homes built (households move in all day) | 340 | 340 | 340 |
| road edits taken (every sort at least once) | 36 of 36 | 28 of 36 (8 turn bans rightly refused: someone would have no way home by car) | 36 of 36 |
| hourly saves loading back the same | 24 of 24 | 24 of 24 | 24 of 24 |
| worst save / load | 27 / 15 ms | 69 / 31 ms | 210 / 115 ms |
| invariant checks, problems | 144, 0 | 144, 0 | 144, 0 |
| long waits at checks (unstressed / stressed) | 0 / 0 | 0 / 0 | queues 54 / 53, kerbs 8 / 8 |
| from the 08:30 save, and profiled: same world | yes | yes | yes |
| settled after the morning / evening stress | 10:00 / 20:00 | 10:00 / 20:00 | 10:00 / 20:00 |
| the day's simulation, unstressed / stressed | 0.12 / 0.54 s | 2.18 / 3.60 s | 96.9 / 113.7 s |
| P95 command response (the command and the game minute after) | 4.1 ms | 36.8 ms | 324 ms |
| peak memory | 46 MB | 112 MB | 288 MB |

At 1,000 people every budget holds under stress (worst 1x second 4.8 ms, P95 busy second 58 µs). 3,000 holds every budget too. 10,000 is over six: the five frame and speed budgets it also misses unstressed (T-15: the contact sweep and walking steps; the town jams at the peaks), and command response (324 ms against 100 ms). Its saves stay well under a second and its memory under 300 MB.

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

4. **A parent on the way was not waited for.** On the unstressed weekday at 3,000 people (main
   has this too), a parent who left work in the towns early to collect their daughter rode the
   county bus home through the evening rush, stepped off at 18:25 and reached the school at
   18:32, two minutes after late care closed: she was counted as left with no one (42 children so
   at 18:30). At 10,000 the town's roads jam at the evening peak (Section 69) and parents drove
   home for up to four hours before walking over. The school kept such a child only for a parent
   held up by a way shut for now (Section 65). Now it keeps a child for a grown-up on the way:
   the fetch in hand and travelling, travelling home with the fetch next (a commuter drives home,
   then walks over), or home from that drive for the short stop before walking over; set out
   before late care ended. Test `the_school_keeps_a_child_for_a_grown_up_on_the_way`.
5. **A step-grandmother did not count.** Two families moved in together in the night; after
   school one child's grandmother walked both children to her flat, as the day planner had asked
   her to, and her step-grandson was counted as walking with no grown-up (she is kin of the other
   child, not his). A relative walking a household's children together now counts for all of them,
   as the planner means. Test `a_relative_walking_the_household_children_looks_after_them_all`.

Fixes 4 and 5 change only who is counted as looking after a child; nothing anyone does changes.

## Review

`/code-review medium 79`: 1 finding, fixed after a test that fails on the old code. Only the
vehicles already queued when the head of a queue was first held at a scene were noted as held up;
a car that joined the back of the queue after that never was (so its driver's child could still
be counted as left alone). Now joining a queue whose head is held for a scene notes those aboard.
Test `a_car_joining_a_queue_held_for_a_scene_is_held_up_too`.

## Limits

- One weekday per size; the stress is the same every time (fixed places in turn, not random).
- Busy time after the stress is reported, not judged (the town has grown).
- Timings are the cloud container's; the reference Mac is about 2.7 times faster (T-15 Mac run).
- People waiting at a kerb for a car held at a scene to move on can wait a long time (known from
  Sections 69 and 70).
