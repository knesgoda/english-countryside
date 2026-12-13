# Section 53: the junction editor

Build: ec_headless 0.1.0 (eb700bd, release, linux x86_64). Wall time: 1.05s.

T-30 G3 (edit individual approaches and crossings without rebuilding roads; invalid combinations; preview, commit, cancel, reset and undo; road edits; saved overrides, including a save during a transition) and T-31 G3 (inspect the cause; compare junction safety under fixed demand after edits; harm off keeps outcomes). Run it: `cargo run --release -p ec_headless -- junctions`.

## Checks: 15 of 15

- **PASS** Each arm set on its own in one change (rural T and crossroads): crossroads: Stop on the south lane, Give Way on the north lane, zebras across both lanes and no right turn out of the south lane, all in one command (every control as planned); rural T: Stop on the lane and a zebra across the main road to the towns (as planned); every arm, turn and crossing kept its ID
- **PASS** Crossings put in and taken away without rebuilding roads: the zebra across the south lane taken out (back to an unmarked crossing, still lawful) and a signal crossing put in across the main road east; every node, edge and address the same as before any edit: true
- **PASS** Unsafe or contradictory plans refused with the reason, changing nothing: 8 plans tried, 8 refused, each with its reason (listed below); the junction, its lights, the bans and the books exactly as before: true
- **PASS** A preview changes nothing; cancelling is not applying: the lights with a green man on every arm previewed at Day 1 04:04:48 with 90 drivers on the road: 5 changes, 1 movement lines, 2 crossing lines; the world's hash the same before and after (ea7cc7d23d8968eb)
- **PASS** The estimate is what then happens when nothing else changes: estimated with the change: 47 through, mean wait 3.4 s, longest 28 s, longest queue 3; 0 crossed on foot, mean wait 0.0 s, longest 0 s; tight gaps: 0 between vehicles, 0 with people on foot; seen after applying it: 47 through, mean wait 3.4 s, longest 28 s, longest queue 3; 0 crossed on foot, mean wait 0.0 s, longest 0 s; tight gaps: 0 between vehicles, 0 with people on foot; as it was: 47 through, mean wait 0.8 s, longest 11 s, longest queue 2; 0 crossed on foot, mean wait 0.0 s, longest 0 s; tight gaps: 4 between vehicles, 0 with people on foot
- **PASS** Undo and redo put back exactly what was there, paid for once: lights (green 10 to 45 s) and a signal crossing: preview said "traffic lights and a signal-controlled crossing at the junction of Road 1, Road 2, Road 3 and Road 4 would cost £341,150 (the parish has £1,000,000)"; paid £341,150 once; undone ten minutes later to the automatic defaults exactly (automatic again: true); redone to the same plan (true); the parish paid £341,150 in all (fitted stays fitted)
- **PASS** Reset to the automatic defaults: JCT-0000 changed: Road 3 from the south: from Stop to Give Way; crossing Road 1 from the east: from signal crossing to unmarked crossing; crossing Road 4 from the north: from zebra crossing to unmarked crossing; the right turn from Road 3 from the south into Road 1 allowed again (back on automatic controls)
- **PASS** Road edits keep what still applies and flag what needs a look: a side road splitting the east arm: same arm, same signal crossing, nothing flagged (true); the north lane taken away: flagged "the arm Road 4 from the north has gone, with its zebra crossing"; a new arm built: flagged "a new arm, Road 8 from the west, has Give Way (the automatic default): check it"; the Stop sign and the signal crossing kept throughout (true); applied unchanged: "JCT-0000 looked at: its controls stay as they are". A junction taken down to two arms and brought back gets a main road again (2 arms with priority; it used to come back with none)
- **PASS** Saved manual overrides, and a save during an amber with people waiting for the green man: lights with a green man on every arm, applied as one plan at 03:30; saved and loaded at Day 1 04:05:23 (amber, people at the kerb); the run to 06:00 ends with the same hash as the unbroken run (0bad1e5b64bba52a); the plan and the watch the same after loading
- **PASS** Fixed demand under five set-ups: everyone arrives, every control obeyed (T-30 G3): 196 drivers and 24 people on foot under each; vehicles through the junction [196, 196, 196, 196, 196]; every check held every minute; table below
- **PASS** Junction safety compared after edits under the same demand (T-31 G3): tight gaps between vehicles: defaults 80, Stop and zebras 88, lights 2, lights with green man 1; with people on foot: defaults 8, Stop and zebras 8, lights with green man 6. Lights separate conflicting movements by 5 s between greens; under signs a driver takes the box a second after a conflicting one has cleared it
- **PASS** A collision at the edited junction can be inspected for its cause (T-31 G3): the junction panel's collision lines: INC-0000 Day 1 04:04:42.000 Robin Walker 11 and VEH-0151 on Road 1, at JCT-0000: 29.2 mph between them (impact: serious injury), crossing (signal, signal); police: reported for an offence (Alex Dunmore 76 went through a red light at JCT-0000 from Road 4 from the north and hit Robin Walker 11, who was crossing (signal, signal): the car should have stopped at the line)
- **PASS** Turning harm off keeps what has happened (T-31 G3): harm turned off at Day 1 04:10:08 with 1 collision(s) on record and the case open (Harm turned off: contacts from now on hurt nobody): three hours later the collisions, the injuries and the police outcome are the same as with harm left on (identical)
- **PASS** In a real village, the estimate is what its own traffic then does: the junction of Fore Street and Pump Lane (JCT-0000), the busiest junction in the busiest half hour of day 2's morning (140 vehicles from Day 2 08:30:00), given traffic lights then: estimated 140 through, mean wait 72.1 s, longest 93 s, longest queue 47; 24 crossed on foot, mean wait 5.3 s, longest 117 s; tight gaps: 2 between vehicles, 1 with people on foot; seen 140 through, mean wait 72.1 s, longest 93 s, longest queue 47; 24 crossed on foot, mean wait 5.3 s, longest 117 s; tight gaps: 2 between vehicles, 1 with people on foot; as it was 140 through, mean wait 53.0 s, longest 251 s, longest queue 19; 24 crossed on foot, mean wait 2.2 s, longest 53 s; tight gaps: 1 between vehicles, 0 with people on foot. These are the villagers' own drives, planned inside the simulation
- **PASS** The journal rebuilds the edits, the flags and the watch exactly: 6 commands since 03:30 (edits, road changes, the plan applied unchanged) replayed on the fixture as it was then: 7672e8e2ceac7c39 against 7672e8e2ceac7c39

## The busy crossroads under the same demand

Drivers and people on foot from the T-30 timetable, 03:30 to 06:00, the set-up applied as one plan at 03:30. A tight gap is a vehicle entering the junction a second or less after a vehicle on a conflicting movement left it, or a vehicle and a person on foot on the same crossing within a second of each other (post-encroachment time over the whole junction box: for comparing set-ups, not a crash rate).

| Set-up | Through | Mean wait (s) | Longest (s) | Longest queue | Crossed on foot | Mean kerb wait (s) | Tight gaps, vehicles | Tight gaps, on foot |
|---|---|---|---|---|---|---|---|---|
| Automatic defaults: Give Way on the lanes, unmarked crossings | 196 | 4.3 | 48 | 3 | 20 | 4.9 | 80 | 8 |
| Stop on both lanes, zebras across both lanes | 196 | 5.0 | 45 | 3 | 20 | 4.9 | 88 | 8 |
| Pedestrian lights across the main road, Give Way on the lanes | 196 | 6.2 | 59 | 3 | 20 | 6.4 | 88 | 5 |
| Traffic lights, unmarked crossings | 196 | 17.9 | 46 | 4 | 22 | 1.4 | 2 | 6 |
| Traffic lights with a green man on every arm | 196 | 23.5 | 62 | 5 | 21 | 5.3 | 1 | 6 |

## The preview of traffic lights with a green man, at 04:05

- Changes: crossing Road 1 from the east: from unmarked crossing to signal crossing
- Changes: crossing Road 4 from the north: from unmarked crossing to signal crossing
- Changes: crossing Road 2 from the west: from unmarked crossing to signal crossing
- Changes: crossing Road 3 from the south: from unmarked crossing to signal crossing
- Changes: traffic lights on (green 7 to 30 s)
- Movements: every arm has green in turn: nobody on green gives way, and amber then red and amber hold every arm for 5 s between greens
- On foot: signal crossings on Road 1 from the east, Road 4 from the north, Road 2 from the west and Road 3 from the south: people press the button and cross on the green man, with every arm on red
- On foot: every arm can still be crossed on foot (4 of 4; an unmarked crossing is still a lawful one)
- Notes: the signs stay for when the lights are off
- Estimate, the next 30 minutes as it is: 47 through, mean wait 0.8 s, longest 11 s, longest queue 2; 0 crossed on foot, mean wait 0.0 s, longest 0 s; tight gaps: 4 between vehicles, 0 with people on foot
- Estimate, the next 30 minutes with the change: 47 through, mean wait 3.4 s, longest 28 s, longest queue 3; 0 crossed on foot, mean wait 0.0 s, longest 0 s; tight gaps: 0 between vehicles, 0 with people on foot

## What was done and refused

- Crossroads: JCT-0000 changed: Road 3 from the south: from Give Way to Stop; crossing Road 4 from the north: from unmarked crossing to zebra crossing; crossing Road 3 from the south: from unmarked crossing to zebra crossing; the right turn from Road 3 from the south into Road 1 banned
- Rural T: JCT-0000 changed: Road 3 from the south: from Give Way to Stop; crossing Road 1 from the east: from unmarked crossing to zebra crossing
- Crossings: JCT-0000 changed: crossing Road 1 from the east: from unmarked crossing to signal crossing; crossing Road 3 from the south: from zebra crossing to unmarked crossing; note: pedestrian lights: traffic stops when someone presses the button
- Refused, three arms with priority: 3 arms would have priority (Road 1 from the east, Road 2 from the west, Road 3 from the south): only the main road's two arms can have it, so give the others Give Way or Stop
- Refused, a zebra at traffic lights: a zebra cannot be part of traffic lights (Road 1 from the east): make it a signal crossing (the green man) or keep the signs
- Refused, a signal plan without lights: a signal plan needs traffic lights
- Refused, a green of 200 s: green times must be 5 to 120 seconds
- Refused, a shortest green longer than the longest: the longest green cannot be shorter than the shortest
- Refused, every turn out of the south lane banned: no way out of Road 3 from the south: every turn from it would be banned
- Refused, a plan from before a road change: JCT-0000 has changed since this plan was made (its arms are not the same): look at it again
- Refused, a Stop sign and a zebra, with both turns into the rural T's lane banned: the left turn from Road 1 from the east into Road 3 cannot be banned: Cottage 57 would have no way back from the towns by car
- Needs a look: the arm Road 4 from the north has gone, with its zebra crossing
- Needs a look: a new arm, Road 8 from the west, has Give Way (the automatic default): check it
- Red light at the edited junction: Alex Dunmore 76 (fixture hook: ignores the controls)

## The junction panel after the red-light collision

- INC-0000 Day 1 04:04:42.000 Robin Walker 11 and VEH-0151 on Road 1, at JCT-0000: 29.2 mph between them (impact: serious injury), crossing (signal, signal); police: reported for an offence (Alex Dunmore 76 went through a red light at JCT-0000 from Road 4 from the north and hit Robin Walker 11, who was crossing (signal, signal): the car should have stopped at the line)
