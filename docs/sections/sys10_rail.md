# Section 35: a branch line and commuter trains between two villages (SYS-10 rail; T-06)

Source: T-06 (G2): "Two-settlement commuter train; overload or cancel service, passengers
queue/replan, no duplication or impossible boarding." SYS-10 (Core) covers walking, cars, buses
and rail. Section 31 gave the map a second village with its own council; this section joins the two
with a railway: a branch line built a section at a time from the main line, a station in each
village, an hourly train from the towns that calls at both, and villagers who walk to the platform,
wait in the order they came, board while there is room, pay their fare and ride. Cancelled and full
trains leave people on the platform, and each of them decides again from where they stand.

Status: merged as PR #38 (5000e77) after 3 Codex findings fixed (a section of line ending exactly where a road
bends, or a road ending exactly where the line bends, is a level crossing too; someone who can pay
the bus fare but not the train's goes by bus; people a full train leaves behind in the towns decide
again at once). Evidence: `evidence/sys10_rail/rail_report.md` (16 of 16),
`evidence/sys10_rail/platform.png` (Brookside station before the first train back to the towns:
Bertie Fairbairn on the platform, the train coming in from Thornley) and
`evidence/sys10_rail/thornley.png` (the 07:10 standing at Thornley, the end of the line, with Sam
aboard; the station panel says which train is in and who is on it). Tests:
`crates/sim/tests/rail.rs` (13) and `crates/sim/src/rail_tests.rs` (11). Run it:
`cargo run --release -p ec_headless -- rail`.

## Design

Two new journaled commands, `BuildRailway { to, bend, raised }` (tag `railway`) and
`DisruptTrain { leaves, cancel }` (tag `disrupt`), and a new building, `ec.station`. Nothing
changes until a railway is built (no `rail` chunk), so every older world, fixture and save is
unchanged.

1. **The line.** The branch leaves the main line to the towns at the map's edge, 230 m south of
   where the county road comes in, and is built from its end a section at a time (20 m to 1 km,
   straight or curved). Where it meets a road, a footpath or a brook it must go over on a bridge
   (4.5 m clearance), or the road must go over it: level crossings are refused for now, including
   where a section of line and a road only touch end to end or run along one another. It cannot
   run under a building or through a field, and a building or field cannot be put on it.
2. **Who pays.** Nobody in the villages. New lines and stations in England are paid for by the
   Department for Transport and built by Network Rail (the Restoring Your Railway reopenings, such
   as the Dartmoor line to Okehampton), so the parish pays nothing for the line or a station (a
   design call; a council's share is a G2 balance question). A footbridge over the line is a road
   like any other and the parish pays for it.
3. **Stations.** `ec.station` is a 45 m platform with a shelter, entered from a street like a bus
   stop and named after its village ("Thornley station"). It is served once the line passes within
   12 m of the platform; the train company starts running trains as soon as the first one is.
4. **The timetable.** An hourly train leaves the towns at ten past, 06:10 to 21:10 Monday to
   Saturday and 09:10 to 18:10 on Sunday (a design call: many branch lines run hourly). It takes 15
   minutes to reach the branch, runs at 50 mph to each station in turn, a minute at each and four to
   change ends at the last, then calls at each again on the way back and returns to the towns. A
   station panel lists the next four calls, which train is in the platform now and who is waiting.
5. **The train.** A two-car Class 150: 124 seats (Northern's figure) and room for 42 standing. The
   DfT counts standing room only on trips of 20 minutes or less, and where it has no measure for a
   train it takes 35% of the seats; a car has 62 seats and 21 standing places, 166 a train. Trains
   are real records: a unit of cars with its runs and kilometres, each run with its calls, when it
   arrived and left each, and who is aboard.
6. **Cancellations.** 3.5% of Great Britain's trains were cancelled in the year to March 2026
   (ORR). Each departure is drawn at that rate (stream `railcancel`) and the cancellation is known
   only when it is due to leave the towns, so people already on a platform find out there.
   `DisruptTrain` cancels a train still to come, or short-forms it to one car (83 places).
7. **The fare.** £5.09 a journey, the regional operators' average fare per journey in 2024-25
   (ORR), held for 2026 by the fare freeze. Children 5 to 15 pay half (£2.54), under-fives travel
   free. It is paid from the household purse on boarding; someone who cannot pay walks instead
   within the villages, or takes the bus to or from the towns if they can pay its fare (and sets
   off for the bus in the first place if they can pay only that).
8. **Who takes it.** Anyone with no car going to or from the towns takes the bus or the train,
   whichever gets them there first (from a bus stop, the bus). An adult on their own going between
   places in the villages (home, work, shopping, leisure, a visit, an appointment, a funeral; never
   with the dog) takes the train when it gets them there at least 5 minutes sooner than walking, and,
   when they must be somewhere by a time, no more than 30 minutes early. So an apprentice in
   Thornley takes the 07:28 to his 09:00 start in Brookside, and his father, starting at 08:30, walks:
   the same train would get him there 54 minutes early.
9. **On the platform.** People walk to the station nearest them, arrive about three minutes before
   the train is due, and wait in the order they came. At each call those getting off get off first,
   then those waiting get on in order while there is room; nobody boards a train going the wrong way
   or past the end of the line.
10. **Deciding again.** When a train is cancelled or full, everyone it left behind decides again
    from the platform (or in the towns) at that moment: the next train, the bus, or, within the
    villages, walking, whichever gets them there first. Someone going to the towns with no way
    there within 75 minutes of reaching the platform gives up and goes home. Someone in the towns
    never gives up: they take the next train home, or the bus if it gets them there first. Nobody
    is moved anywhere a train did not take them.
11. **People aboard** are in a new state, on a given run to a given station. Their position is the
    train's, second by second; a save made aboard loads to the same hash and runs on the same.

## In the game

- **Shift+R** selects the railway tool: click where the line goes next from its end (C for a
  curve, V to take it over what it crosses on a bridge). The preview says how long the section is,
  or why it would be refused. **B** places a station like any building.
- The track is drawn as two rails on a brown bed, a station as a low platform people stand on, and
  each train as its cars (blue boxes) moving along the line, standing at each platform.
- The village panel says how long the railway is, how many stations it serves, the trains out now,
  how many ran and were cancelled, the journeys and fares. A station panel lists its next trains,
  the train in the platform now and who is waiting. Someone's panel says which train they are on or
  waiting for.

## Results (`ec_headless rail`, 16 of 16)

Brookside (in Management) gets a neighbour, Thornley, 2.25 km west along a new lane, with its own
council. Brookside's station is at the south end of a short street off the main street; Thornley's
the same. The line is built in four sections, 2,900 m from the main line to the end of the line
beyond Thornley, passing both platforms. A joiner and his apprentice son move to Thornley to work
at Brookside's new joiner's workshop; two neighbours with no car and £150 each take posts in the
towns.

- **The line:** across the lane on the level, refused; a cottage on the line, refused; a footpath
  across it on the level, refused, then built on a 63 m footbridge (£59,871.09, from Brookside's
  council). Trains start when the first section passes Brookside's platform.
- **The timetable:** each train calls at Brookside 15 minutes after leaving the towns, at Thornley
  three minutes later, then at Brookside again on the way back, and is back in the towns 40 minutes
  after it left. 16 trains a weekday, 10 on Sunday.
- **Commuting:** Sam (19) walks to Thornley station at 07:19, boards the 07:28, gets off at
  Brookside at 07:34 and is at work at 07:36, £5.09 paid. His father Tom walks (07:50 to 08:21).
  Ruth and Owen go to the towns and back by train. 19 of Brookside's commuters to the towns have
  no car of their own and now ride the train too; three board the first train on Monday.
- **Aboard:** Sam's position matched the train's for all 236 seconds he was on the map; the save
  made with him aboard at Thornley loads to the same hash and stays the same to 09:00.
- **Two ordinary days:** 119 trains, 257 journeys, every check holding every minute.
- **Cancelled** (Tuesday's 07:10 and 16:10): both carried nobody. Sam, at his door at 07:20,
  walks and is on time; Ruth, going to the towns where nothing else runs, waits for the 08:10 and is
  late. 7 people who go by train are late that morning against 3 on an ordinary Tuesday (the 3 are
  parents with children to take to school first). Waiting in the towns for the cancelled 16:10, Ruth
  takes the 17:10 home.
- **Full** (a stress setting: one place a car, since the villages cannot fill 166): at each call
  those waiting board in the order they came until it is full; 12 are left on platforms that
  morning and each decides again (next train, or giving up after 75 minutes); no train is ever over
  its places.
- **Short of a car:** the 08:10 runs with one car and 83 places.
- **Four natural weeks:** 424 trains due, 411 ran, 13 cancelled (3.0%); over 20,000 drawn
  departures 3.6% are cancelled against the ORR's 3.5%. 849 journeys, fares £5,629.54, matching
  the ledger to the penny; every train back in the towns and nobody waiting on a platform at 03:00
  each night. After a cancelled train 20 waited for the next and 3 gave up.
- **Nothing changes** without a railway: no chunk, and every earlier report is unchanged against
  main except the building list in the eras report (one new building) and the GP report's
  wall-clock time.

## Limits (for later sections)

- **No level crossings.** Every road, path and brook goes over or under the line on a bridge.
- **Children** travel with an adult of their household, paying half, but within the villages only
  adults on their own take the train; a parent taking a child from one village to the other walks.
- **One branch, one service.** One line from one main-line junction, an hourly fixed timetable, one
  unit, no freight; the timetable cannot yet be changed by the player.
- **The company decides.** Cancellations are known only when a train is due to leave the towns;
  there are no delays, only cancellations and short-formed trains.
- **The parish pays nothing** for the line or its stations (see Design 2).
- **No bikes** to the station, and nobody drives to it to park.
