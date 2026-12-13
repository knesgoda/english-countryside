# Section 46: metro and tram with changes between them (T-22 G2 part 2; SYS-02, 04, 10, 21)

Source: T-22 (G2): "G2 adds utilities, underground and surface transit with valid transfers,
delivered stock and coherent travel time. Verify that physical crossings connect only through
declared graph junctions." R-16: transfers and recovery at G2. Part 1 (utilities) was Section 45.
Until now the only public transport was the county bus and the branch-line train, both running
out to the towns. This section adds lines within the map: an underground metro and a street
tram, with people changing between them on foot.

Status: merged as PR #49 (9533019) after 2 Codex findings fixed (below). Evidence: `evidence/t22_transit/transit_report.md` (22 of 22). Tests:
`crates/sim/tests/lines.rs` (15); each was checked to fail when the rule it covers is taken out
(18 deliberate faults, all caught). A game test checks the panels and the line keys
(`builder.rs`, `lines_tests`). Run it: `cargo run --release -p ec_headless -- transit`.

Regression: all 41 earlier reports and the scale curves give the same results; only timings differ,
and the eras and packs reports list the two new buildings.

## Design

Two new buildings and two new journaled commands:

- **`ec.metro_station`**: a street entrance with its platform 20 m below. Between them is one timed
  way of escalators and passages (40 m of escalator at 0.75 m/s and 50 m on foot: 93 s), walked
  down and up like any other way. The platform joins nothing else.
- **`ec.tram_stop`**: a platform beside a street. The tram calls where the stop's path meets the
  street.
- **`BuildLine { mode, name, stops }`** (tag `line`): two to twelve stations or stops of one kind,
  in order, each serving only that line, at least 200 m and at most 5 km apart. Refused, saying
  why, for the wrong kind of stop, a stop already on a line, a stop twice, too few or too many,
  a name already used, stops too close or too far, a tram stop not beside a street, and a metro
  line whose tunnels would cross another's (lines meet only by changing on foot). Stations and
  lines are paid for by the transport authority, as the railway is (Section 35): the parish pays
  nothing (a design call).
- **`SuspendLine { line, minutes }`** (tag `suspendline`): stop a line for up to 24 hours, or
  restart it early with 0. Refused for a line that does not exist, for more than a day, and for
  restarting a line that is running.

**Where the lines run.** A metro line runs in bored tunnels at platform depth, straight from
platform to platform, under streets, lanes, brooks and buildings without meeting any of them. A
tram line runs along the roads by the shortest way between its stops, so it meets other ways only
at the network's existing junctions. Nothing new crosses anything in plan: the crossing audit and
the vertical audit (which now checks escalators go straight down to the platform depth) still find
no problems.

**Service.** Every 10 minutes from each end, 06:00 to 23:30 Monday to Saturday, every 15 minutes
08:00 to 23:00 on Sundays. Metro trains are five-car Class 555 units (600 places, 80 km/h); trams
are Citadis 302s (202 places), timed at 40 km/h on the street. Each section loses 25 s (metro) or
15 s (tram) to speeding up and slowing down; they stand 30 s or 20 s at each stop and at least 4
minutes at each end. The fleet is just enough for the timetable, starting at the two ends. A run
leaves only when a train or tram is at its end and ready: a late one leaves late, and one so late
that a later departure is already due is cancelled to get back to time.

**Who rides.** Adults on their own (no children, no dog, nothing carried for others) going between
two places on the map on a leg of their day take a line when, door to door, it gets them there at
least 5 minutes before walking would, changing at most once. The plan is made to the second: the
real walk to the platform (streets and escalators), the timetable, the walk between stops when
changing (at most 5 minutes apart), and the walk on. They are on the platform a minute before the
train is due where there is time. They pay at each boarding from the household purse: £2.50 a
metro ride, £3.50 a tram ride; a change is a new fare. People who arrive by a time (work, school
runs for adults) plan the latest journey that gets them there, no more than half an hour early.

**When it goes wrong.** When a line stops, runs out on it stop at the next station and stand
there with the doors open; nothing leaves the ends, and runs due to leave are cancelled. Those
waiting, and those aboard a held train, decide from where they are: wait for the restart, another
line, or walk, whichever gets them there first. A full train or tram leaves people on the
platform; they decide again the same way, counting the people ahead of them in the queue (with
more ahead than a train holds, they expect to wait for a later one). Anyone still waiting after
30 minutes decides again. Nobody is moved anywhere a train, a tram or their feet did not take them.

**What you see.** A station's or stop's panel gives its line, the next departures each way and the
changes ("Change for the Northfield line at Spine North stop (3 min walk)"). The village panel adds
each line (stops, trains in service, out now) and the day's boardings, changes, journeys and fares.
People waiting are shown on the platform and riders as aboard; the trains and trams themselves are
not drawn yet. In the game: build stations and stops with B, then F12 on each in turn and Ctrl+F12
to open the line; Shift+F12 on a stop stops its line for 30 minutes (again: restarts it).

## Sources

| figure | value | source |
|---|---|---|
| Metro fare | £2.50 a ride | Nexus, Pop Pay As You Go adult single cap, April 2026 to April 2027 |
| Tram fare | £3.50 a ride | Nottingham Express Transit, adult contactless single, from 1 December 2025 |
| Metro trains | 5 cars, 600 places (104 seated), 80 km/h, 59.9 m | Stadler Class 555 (Tyne and Wear Metro) |
| Trams | 202 places | Alstom Citadis 302 (NET; the Incentro holds 191) |
| Tram speed | 70 km/h at most; 40 km/h used on streets | NET |
| Headways | NET every 7 minutes at peak, 10 to 15 off-peak; Tyne and Wear Metro every 12 minutes a line (South Shields, 2017) | NET; Nexus, 16 January 2017 |
| Escalator speed | 0.75 m/s | London Underground |

Design calls: the 20 m depth (no published depth for the Tyne and Wear Metro's city-centre
stations was found); 40 m of escalator and 50 m of passages; 10-minute headway; section losses,
dwell and layover; the 5-minute margin over walking; changes at most 5 minutes' walk; 30 minutes'
wait before deciding again; one line per stop; the authority pays.

## Results

`ec_headless transit` (about 5.5 s) builds a test city from the G1 dense district (about 3,200
people) with ordinary commands: Westworks, a works quarter 1.7 km west along a new road; Northfield,
an estate of flats 1.3 km north; the Westworks metro line (Westworks, Market, Spine North: 2.5 km,
194 s end to end) and the Northfield tram line (Northfield, Spine North, Market Cross: 1.45 km, 182
s). It fills (3,917 people, 658 of them in Northfield's 312 homes) and is watched for weekdays:

- Platforms lie 20 m down and are reached only by the escalators; the tunnels pass 20 m under 13
  ways and 12 buildings; the tram runs on 20 pieces of street through 11 junctions; the crossing
  and vertical audits find nothing. Nine lines and stoppages that cannot work are refused with
  their reasons.
- A clean weekday: 748 journeys by line (75 by metro, 718 by tram, 45 changing between them), all
  adults, 12 minutes quicker than walking on average and 29 at most. All 748 arrive at exactly
  the second they planned. 424 runs keep the timetable to the second, never faster than their top
  speed, each train or tram on one run at a time with its layover. 150 walks use the escalators and
  are half way down (or up) half way through; riders are 20 m down whenever seen aboard. Fares in
  the books are exactly boardings times fares (£2,700.50). 182 deliveries reach 35 shops at their
  goods doors; people, vehicles, stock and money check out every hour.
- A Northfield joiner (Chidi Okafor) leaves home at 07:59, takes the 08:00 tram to Spine North, walks
  to the metro, takes the 08:10 to Westworks and is at the workshop at 08:17, as planned.
- The metro stopped at 08:10:20 for 40 minutes: the two trains out are held at Market; the 33
  people aboard the one bound for Westworks get off and walk (25 minutes on foot beats 40 waiting);
  40 journeys are disrupted, 20.5 minutes late on average. Eight departures (08:20 to 08:50 each
  way) are cancelled, nothing moves or boards while it is stopped, and every run from 30 minutes
  after the restart is on time.
- Trams of six places: people are left behind 586 times on 579 journeys; 370 walk, 185 wait, 31 go
  another way, and they arrive 13 minutes later than planned on average. No tram ever carries more
  than six.
- By 02:00 nobody is on a platform, aboard, or part way through a journey on either day.
- Saved at 08:10:30 with 34 aboard and 1 on a platform, loaded, and run to midnight: the same world.

## Review

Codex found two things, each reproduced by a failing test first:

1. Removing a road the trams ran along with no other way round left the line with no way, and
   trams out on it then had nowhere to be (a crash when anything asked where they were). Such a
   removal is now refused, naming the line (`a_road_the_trams_cannot_do_without_cannot_be_removed`
   tries every road in the test city with a tram full of people out). A road the trams can go round
   may go; they take the way round.
2. In the game, stops chosen for a new line before loading a save were still chosen after it, and
   opening the line then crashed. A load now clears them, and the line keys drop any stop that is
   not a station or stop in the world loaded.

## Fixed on the way

- People far back in a queue for a full tram kept waiting for the next one, which was full too:
  left behind 3,086 times and 75 minutes late on average. They now count the queue ahead of them.
- The planner chose which train to catch by the minute-early arrival on the platform, so one
  journey in 700 caught an earlier train than planned; it now chooses by when they can be there.

## Limits

- Trams do not queue in traffic or wait at lights: their way is the street graph, timed at 40 km/h
  with a loss per section.
- One ticket per ride: no through tickets, daily caps or season tickets.
- Adults on their own only: children, dogs and shopping go on foot or by bus.
- One line per stop; metro lines never cross (people change on foot); no branches or short
  workings.
- Changes between a line and the bus or train are not planned.
- The walk table to and from stops is worked out when the lines or the network change, not for
  road closures.
- Trains and trams are not yet drawn in the game (their riders are shown aboard).
- A line's whole fleet starts at its ends; no depots, breakdowns or staff.
