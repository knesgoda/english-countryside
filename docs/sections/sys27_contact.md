# Section 10: people, dogs and vehicles take up real space (SYS-27 COL-01, T-31 G1)

Source: PRD v0.18 SYS-27 (collisions and contact: COL-01 bodies and contact detection at G1, COL-02 the
incident record, injury and response at G2), the T-31 vehicle-contact fixture (G1 part), and SYS-08's
basic household animals. Builds on Section 6 (cars), Section 7 (the county bus), Section 8 (junction
controls) and Section 9 (people on foot at junction crossings).

Status: branch `sys27/contact`, in review.

## Why this slice next

Until now a car, a bus and a person were points sliding along a route. Nothing stopped two of them being
in the same place, and nothing would have noticed. The PRD's first rule (real agents, no ghosts) needs
bodies that take up room, and the G1 gate needs T-31: proof that contact between vehicles and people is
found when it happens, is never found when it does not (other lane, different levels), and does not depend
on how the run is split up or saved.

## What was built

1. **Bodies.** Cars are 4.2 m by 1.8 m and the bus 11 m by 2.5 m, each in the left-hand lane (2 m left of
   the road's centre line), turned the way they face, with heights from the network (a car on a bridge is
   above the footpath beneath). At a bend or a junction the lane follows the corner instead of cutting
   it. A car waiting at a stop line stands 6 m back from the junction, behind the people crossing. Adults
   are 0.3 m in radius, children 0.25 m, dogs 0.25 m.
2. **Pavements and sides of the road.** People walk on the pavement 4.5 m from the centre line, on one
   side of each street. Their whole walk is planned so they cross as few roads as possible, at junctions
   where that costs nothing extra, starting on the side of their own front door and ending on the side
   of the door they are going to. They cross between junctions only where they must (their door is on the
   other side, or a footpath meets the road there). At a corner they walk round it; across a road they go
   kerb to kerb. Walks still take exactly as long as before: the body is placed on the ground from the
   distance walked.
3. **Crossing away from a junction.** There is no crossing there and no right of way, so they wait until
   no vehicle could reach the spot before they are over, as if every vehicle near set off at once at full
   speed, with 2 s to spare; a vehicle standing over the spot (a queue) is waited for too.
4. **Contact checks.** Anyone whose body is in the road (crossing, or out of place in a scripted fault) is
   checked against every vehicle whose route passes there, in sub-steps short enough that nothing moves
   more than 0.25 m between them. A car at 30 mph moves 13 m a second and still cannot pass through
   someone unseen; T-31 proves a once-a-second check would have missed one. Bodies on different levels
   never touch. The checks run from where the last one stopped, before every tick's events and at the end
   of every run, so the result is the same whether the world runs a tick at a time, in one jump, or
   through a save.
5. **Drivers brake.** A driver who sees someone step into the road ahead brakes after a second: firmly
   (3.5 m/s²) to stop 1 m short if there is room, as hard as a car can (6.5 m/s²) if not, then waits
   until the road ahead is clear of anyone else in it and drives on. People crossing by the rules never
   need this; the Section 9 and 10 rules keep vehicles away from them.
6. **Incidents.** The first touch between a vehicle and a person or dog, and any more between the same two
   within 10 s, is one incident: when (to the thousandth of a second), where, the speeds, the road and
   crossing, what the body was doing, and whether it was harmless (2 m/s or less between them, about
   4.5 mph: unhurt). Nobody's state changes at G1: injury, the ambulance and the police are G2, and the
   record holds what they will need.
7. **Dogs.** One household in four that moves in brings a dog (on the dog's own seeded stream, so nothing
   else in the world changes because of it). A grown-up walking from home to the pub or to visit family
   takes the dog on its lead, just behind them, and brings it home. A dog leaves with the last of its
   household. A dog only ever goes out with someone of its own household (checked with every invariant).
8. **Builder.** Cars are drawn at their real size, turned the way they face, amber while the driver brakes
   or waits for someone in the road. Dogs are small brown markers (lighter when loose). A contact leaves a
   ring on the road with a post: yellow for harmless, red for an impact. Street kerb lines are drawn at the
   carriageway's real width. Village panel: contacts so far, how many harmless, how often drivers braked,
   crossings away from junctions, and the latest incident. Household panel: the dog and where it is. Person
   panel: "walking to the pub, with Bess the dog", and for a scripted fault "In the road: stepped into the
   road without looking".
9. **Saves.** Two new optional chunks: `contact` (people in the road, faults, incidents, counts) and
   `dogs`. Crossing and vehicle records gained their body fields (tagged `Kerb2` and `Mover2`); saves from
   before this section load, and people who were waiting at a kerb keep their place and their wait (a
   Section 9 save is a test fixture). Nothing is kept until there are vehicles on the roads, so the frozen
   G0 fixture is unchanged byte for byte.
10. **Test hooks for T-31** (SYS-10 allows explicit, bounded fault injection in fixtures): someone steps
    into the road without looking, a dog gets out of its garden, and a watched area where everyone is
    checked. None of these happen in normal play.

## Evidence

- `evidence/sys27_contact/t31_report.md` (`ec_headless t31`): 12 of 12 checks, in about 0.2 s. A village
  street with cottages on both sides, a road bridge over a footpath and a footbridge over the road, built
  from a blank map with player commands; a driver sets off at 30 mph and one thing happens in front of the
  car in each scenario:

  | Scenario | Result |
  |---|---|
  | No time to stop | Impact at 29.2 mph, found between two ticks (a once-a-second check misses it) |
  | Room to stop (stepping out 5 s ahead) | The driver brakes, stops short, waits and arrives 16 s later than with nobody in the road |
  | Braking hard (4 s ahead) | Impact at 21.8 mph instead of 29 |
  | A dog out of its garden | Impact at 29.0 mph |
  | Walking into the side of a standing car | Harmless contact at 2.2 mph |
  | Someone in the near lane as the car passes in the far lane | No contact, no braking |
  | Under the road bridge, and on the footbridge | Same spot on the map at different heights: no contact |

  Each scenario twice, once through a save in the middle of the braking, and once a tick at a time: the
  same contacts and the same world hash every time. Nobody and nothing disappears.
- `evidence/sys27_contact/t31_*.ecsave`: each scenario at the moment that shows it (open with
  `EC_LOAD=... cargo run --release -p ec_game`).
- Screenshots (from those saves): `evidence/sys27_contact_room_to_stop.png` (the car amber, stopped short
  of Robin North 2, whose panel says why they are in the road), `evidence/sys27_contact_harmless.png` (Kit
  South 2 against the side of the standing car, the yellow ring, the village panel's contact line),
  `evidence/sys27_contact_dog.png` (the red ring where Nell the dog was hit).
- `evidence/sys10_junctions/t30_report.md`: 60 of 60 checks (four new: at each crossroads set-up with
  people on foot, nobody and no dog touched a vehicle and no driver had to brake). The driver-only rows are
  unchanged from Section 9. The people-on-foot rows changed; see below.
- `crates/sim/tests/contact.rs` (11 tests): T-31 passes; walkers keep to their door's side (an underpass
  walk crosses the little streets twice between junctions and stays at ground level; the footbridge walk
  is at least 4.5 m up); a car waiting at the stop line stands 6 m back in its lane; a driver waits for
  someone else still in the road; a dog goes out with its person and stays home without them; a contact
  survives a save; a Section 9 save loads with people still waiting at the kerb; nothing is kept until
  vehicles matter. Three more from the review, each comparing one jump with a tick at a time: a walk over
  the footbridge keeps nothing once it is past the road; stepping the world (as the game does) checks as
  far as running to the next tick; a watched area finds a car that passes right through it between two
  events. A unit test in `sim_logistics` holds a braking car on its curve until it has really stopped. `crates/sim/tests/crossings.rs` (11) still passes, with one expectation updated for
  door sides.
- `evidence/sys08/life_report.md`: every year's line is unchanged; 48 dogs came with their households; people
  stepped into a road 121,238 times (68,645 of them between junctions), and there were no contacts and no
  braking. The hash moved (f8cfc522bb4bc555 to 7b986dd395348dc9) because of the dogs and the new records.
- T-05 15 of 15 and T-07 14 of 14 with every line unchanged except the final hash (dogs; with the dog chance
  at 0 they match main byte for byte). Frozen G0 fixture unchanged (9dbdd319df11ba21).
- `evidence/bench_cloud_container/ladder_sys27_contact.md`: ladder hashes changed (dogs); the 10k ladder run
  does 0.6% more work than main, and the ten-year town 3.8% more.

## What changed at the T-30 crossroads, and why (for Kevin)

In Section 9 a person on foot was a point on the road's centre line who could pick whichever side of the
road suited them at every junction. Now they walk on a pavement and start and finish at real front doors,
so some of them must cross a road their Section 9 self never crossed. Same 24 people, same crossroads:

| Crossings | Roads crossed at the junction | Whole walk: time lost (s, mean / worst) | Vehicles gave way | Drivers' delay (s, mean / worst) |
|---|---|---|---|---|
| Unmarked | 16 then, 30 now | 1.2 / 8 then, 5.4 / 26 now | 6 then, 23 now | 2.8 / 15 then, 5.3 / 49 now |
| Zebra | 16 then, 30 now | 0.0 / 0 then, 1.9 / 38 now | 13 then, 23 now | 3.2 / 25 then, 5.6 / 36 now |
| Pedestrian lights | 16 then, 30 now | 2.9 / 22 then, 7.4 / 38 now | 0 then, 15 now | 5.4 / 39 then, 6.3 / 49 now |
| Lights with a green-man stage | 16 then, 30 now | 4.8 / 15 then, 22.4 / 222 now | 0 then, 1 now | 25.0 / 77 then, 24.3 / 64 now |

Two Section 9 checks were reworded because they had been measuring the whole walk, and the whole walk now
includes two crossings between junctions (from a door on the far side) that no junction control can help
with. They now measure waiting at the junction's own kerbs, which is what a zebra or the lights change:
- Zebras: people waited 2 s in all at the junction's kerbs against 163 s at unmarked crossings (the old
  check compared give-ways, which are now equal at 23 each, because those turning drivers give way under
  rule H2 either way).
- Pedestrian lights: nobody waits at them more than a cycle (worst 25 s, a cycle being 28 s). Their worst
  whole walk is 38 s because of a wait between junctions.

The 222 s worst at the traffic lights is one person whose door is on the far side of Main Street, waiting
between junctions behind the queue at the lights for a gap that the rule in item 3 above judges safe.
Real people would walk to the lights and cross on the green man. See G1 notes.

## Provisional numbers (for G1 review)

| What | Value | Why |
|---|---|---|
| Car, bus | 4.2 x 1.8 m, 11 x 2.5 m | A family hatchback; a rural single-decker |
| Lane | 2 m left of the centre line | The middle of a 3.5 m lane, a little towards the kerb |
| Pavement | 4.5 m from the centre line | A 2 m footway beside a 7 m carriageway |
| People and dogs | 0.3 m adults, 0.25 m children and dogs | Shoulder width |
| Stop line | 6 m back from the junction | Behind the crossing |
| Gap to cross between junctions | No vehicle can reach them before they are over, plus 2 s | Deliberately cautious: no right of way there |
| Driver's reaction | 1 s | Highway Code stopping distances use about 0.7 s; rounded up to the tick |
| Braking | 3.5 m/s² firm, 6.5 m/s² hardest | Typical firm stop; emergency stop on a dry road |
| Harmless | 2 m/s or less between them | A walking-pace bump |
| One incident | Touches within 10 s | A single event, not a list of frames |
| Dogs | One household in four | Roughly in line with UK dog ownership (a quarter to a third of households) |

## G1 notes and known limits (honest list)

- **People never re-plan to the lights.** Someone who must cross between junctions waits there however
  long it takes, even when a signal crossing is 50 m away (the 222 s above). Re-planning a walk to cross
  at the junction instead once a wait passes some limit is the obvious next step. *Done in Section 23
  (G1 decision 8): after 60 s they walk round to the nearest junction; see `sys27_walk_round.md`.*
- **The gap rule between junctions is cautious.** It assumes every vehicle near could set off at once at
  full speed. Fine at village traffic; at the lights it holds people while the queue stands.
- **Contacts only come from the T-31 fault hooks.** In normal play everyone crosses by the rules and the
  rules keep vehicles away, so the ten-year town has no contacts and no braking. That is the intended
  result, but it means the ten-year town is a weak test of the contact checks themselves (and its few cars
  rarely meet anyone: no close pairs at all over ten years). T-31 tests them directly.
- **What a contact does is G2.** No injury, no fall, nobody stops; the driver drives on. The incident record
  is ready for G2's response.
- **Vehicles do not touch each other.** They queue behind each other and never overlap; car-to-car contact
  is not checked.
- **No parking yet.** Cars stand by their own door; kerbside parking and car parks come later.
- **Dogs change hashes.** T-05, T-07, the ladder and the ten-year town all have new final hashes because
  households now bring dogs. Every other line of those reports is unchanged.
- **Placeholder look.** The kerb lines now show the real carriageway; pavements, corners and crossings
  have no surface of their own yet.
- **Speed.** The ten-year town does 3.8% more work than main (walks are laid out once per route and
  remembered), the 10k ladder run 0.6%. A ladder rung with traffic on the roads is still a G1 task.
