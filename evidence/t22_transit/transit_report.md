# Metro and tram with changes between them (Section 46; T-22 G2 part 2, SYS-02/04/10/21)

Fixture t22-transit v1. Build: ec_headless 0.1.0 (4aff172, release, linux x86_64). Wall time 5.73s (the city built in 1.5 s; the clean day watched in 0.78 s).

22 of 22 checks pass.

- PASS the transit city is built with ordinary commands: 3917 people; Northfield 312 homes, 658 people after 1 day(s); Westworks 85 jobs, 43 taken; Westworks line (metro): Westworks station, Market station, Spine North station, 2520 m, 194 s end to end, 2 in service; Northfield line (tram): Northfield stop, Spine North stop, Market Cross stop, 1450 m, 182 s end to end, 2 in service; refused: none
- PASS metro platforms lie 20 m down and are reached only by the escalators: Westworks station 20 m down, Market station 20 m down, Spine North station 20 m down; 3 escalator way(s) of 120 m (93 s on foot and escalator), 652 stair(s); vertical audit problems: none
- PASS metro tunnels pass under streets and buildings with room to spare: under 13 way(s) and 12 building(s), at least 20.0 m below them (clearance 4.5 m); problems: none
- PASS trams run along the roads and meet other ways only at junctions: 20 road piece(s) (Street), 11 junction(s) passed; 974 ways audited, 1 cross in plan, all 1 bridged; crossing problems: none; off the road: none
- PASS lines that cannot work are refused, with the reason: a metro line calling at a tram stop: refused (stop 1 is not a metro station); a second line through stations already served: refused (Market station already serves the Westworks line); a line of one stop: refused (a line has 2 to 12 stops); a second line called Westworks: refused (there is already a line called Westworks); tram stops 100 m apart: refused (Tram stop 4 and Tram stop 5 are closer than 200 m); a metro line whose tunnel crosses the Westworks line's: refused (the tunnels would cross the Westworks line's: lines meet only by changing on foot); stopping a line that does not exist: refused (no such line); stopping a line for more than a day: refused (a line can be stopped for at most 24 hours); restarting a line that is running: refused (the Northfield line is running)
- PASS people take a line only when it gets them there 5 minutes sooner than walking: 748 journeys by line (75 by metro, 718 by tram), all adults; 12.0 min saved on average, 29 at most; too little saved: none; not adults: none
- PASS changes are made on foot between stops in time for the next train or tram: 45 journeys changed between the lines; bad changes: none
- PASS on a clean day every journey by line arrives when it was planned: 748 set off, 748 arrived, 748 exactly when planned, 0 early, 0 late
- PASS trains and trams keep the timetable and never beat their top speed: 424 runs, all on time; not run: none; off time: none; too fast: none
- PASS each train or tram makes one run at a time and lays over at the end it reached: layover 4 min; problems: none
- PASS people walk down and up the escalators at their pace: 150 walks used escalators; 150 checked half way, at half the depth; misses: none
- PASS metro riders stay 20 m down the whole ride: 187 sightings of riders aboard (every 70 s); not at depth: none
- PASS no one is lost or doubled: invariants hold every hour: 24 hourly checks (people, vehicles, stock and money replayed); most on platforms at once 54 at Day 5 10:39:20; violations: none
- PASS fares in the books match the boardings: 75 metro boardings x £2.50 + 718 tram boardings x £3.50 = £2,700.50; booked £187.50 metro + £2,513 tram in 793 entries
- PASS stock is delivered to the shops' goods doors: 182 deliveries (3286 units) to 35 shops, 182 at the goods door; stock and money replayed hourly
- PASS a Northfield joiner goes to Westworks by tram, a walk and the metro: Chidi Okafor set off from Block of flats 240, ground floor flat a at 07:59 for Joiner's workshop 1: tram 08:00 Northfield stop to Spine North stop 08:02, then metro 08:10 Spine North station to Westworks station 08:13; there at 08:17 (planned 08:17).; Chidi Okafor set off from Corner shop 24 at 18:41 for Block of flats 240, ground floor flat a: tram 18:50 Market Cross stop to Northfield stop 18:53; there at 18:53 (planned 18:53).
- PASS when the metro stops, trains wait at stations and people decide again: the Westworks line suspended for 40 minutes, until 08:50; 2 held: the 08:10 from Westworks station: held 38 min at Market station; the 08:10 from Spine North station: held 39 min at Market station; runs cancelled 8; decided again: 0 kept waiting, 0 went another way, 40 walked, 33 got off to walk, 0 stayed on; 40 journeys disrupted, 20.5 min later than planned on average, 25 at most; moved while stopped: none; boarded while stopped: none
- PASS after the restart the metro is back on time within half an hour: stopped 08:10 to 08:50; 0 late departures, 0 cancelled to get back to time; 170 runs from 09:20 on, off time or not run: none
- PASS no one is stranded on a platform or aboard by night: at 02:00 after the stopped day: 0 waiting, 0 aboard, 0 journeys open (748 set off, 748 ended); after the crowded day: 0 waiting, 0 aboard, 0 open
- PASS full trams leave people behind, who wait for the next or go another way: trams of 6 places: 586 times someone was left behind, on 579 journeys (arriving 13.0 min later than planned on average); most aboard 6; decided again 586 times: 185 kept waiting, 31 went another way, 370 walked; 739 journeys set off, 739 ended; overfull: none
- PASS a save in the rush loads and runs on the same: saved at Day 5 08:10:30 with 1 on platforms and 34 aboard; at midnight 12e39fea352c1ed6 and 12e39fea352c1ed6
- PASS a world with no lines saves no lines chunk: the dense district before any line is built

## The lines

| line | mode | stops | length | end to end | sections | in service |
|---|---|---|---|---|---|---|
| Westworks | metro | Westworks station, Market station, Spine North station | 2.52 km | 194 s | 109 s, 55 s | 2 |
| Northfield | tram | Northfield stop, Spine North stop, Market Cross stop | 1.45 km | 182 s | 128 s, 34 s | 2 |

Changes on foot: Spine North station and Spine North stop: 122 s on foot; Spine North station and Market Cross stop: 280 s on foot.

## What the stops say (at noon)

- **Westworks station**: Westworks line (metro) / To Spine North station: 12:00, 12:10, 12:20
- **Market station**: Westworks line (metro) / To Spine North station: 12:01, 12:11, 12:21 / To Westworks station: 12:00, 12:10, 12:20
- **Spine North station**: Westworks line (metro) / To Westworks station: 12:00, 12:10, 12:20 / Change for the Northfield line at Spine North stop (3 min walk) / Change for the Northfield line at Market Cross stop (5 min walk)
- **Northfield stop**: Northfield line (tram) / To Market Cross stop: 12:00, 12:10, 12:20
- **Spine North stop**: Northfield line (tram) / To Market Cross stop: 12:02, 12:12, 12:22 / To Northfield stop: 12:00, 12:10, 12:20 / Change for the Westworks line at Spine North station (3 min walk)
- **Market Cross stop**: Northfield line (tram) / To Northfield stop: 12:00, 12:10, 12:20 / Change for the Westworks line at Spine North station (5 min walk)

## A clean weekday

748 journeys by line (75 by metro, 718 by tram, 45 changing between them), 424 runs. Everyone arrived exactly when planned: 748 of 748. On average 12.0 minutes quicker than walking (estimated), at most 29 minutes. Most on platforms at once: 54.

- Chidi Okafor set off from Block of flats 240, ground floor flat a at 07:59 for Joiner's workshop 1: tram 08:00 Northfield stop to Spine North stop 08:02, then metro 08:10 Spine North station to Westworks station 08:13; there at 08:17 (planned 08:17).
- Chidi Okafor set off from Corner shop 24 at 18:41 for Block of flats 240, ground floor flat a: tram 18:50 Market Cross stop to Northfield stop 18:53; there at 18:53 (planned 18:53).

## The metro stopped, 08:10 to 08:50

- the 08:10 from Westworks station: held 38 min at Market station
- the 08:10 from Spine North station: held 39 min at Market station
- 8 runs cancelled while it was stopped, 0 late departures after, 0 cancelled to get back to time.
- Decided again: 0 kept waiting, 0 went another way, 40 walked, 33 got off to walk, 0 stayed on.

End hash (clean day) 12e39fea352c1ed6.

## Not in this run

- Trams do not queue in traffic or wait at lights: their way is the street graph, timed at 40 km/h with a loss per section.
- One ticket per ride (no through tickets or daily caps); no season tickets.
- Adults on their own only: children, dogs and shopping go on foot or by bus.
- One line per stop; metro lines never cross (people change on foot); no branches or short workings.
- Changes between a line and the bus or train are not planned.
- The walk table to and from stops is worked out when the lines or the network change, not for road closures.
- Trains and trams are not yet drawn as vehicles in the game (their riders are shown aboard).
