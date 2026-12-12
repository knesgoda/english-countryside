# g2-commuter-train v1: a commuter train between two villages (T-06)

Build ec_headless 0.1.0 (678ed15, release, linux x86_64). Wall time 3.97s. 16 of 16 checks pass. Final hash 402f30a55254f3be.

## Checks

- PASS **The branch line is built from the main line a section at a time, and is refused across a lane or under a house**. 4 sections, 2900 m from the main line at the map's edge to the end of the line; across the lane: "REFUSED would cross Road 14 on the level: take the railway over it on a bridge, or the road over the railway"; a cottage on it: "REFUSED would stand on the railway"
- PASS **A footpath crosses the railway on a bridge, never on the level**. On the level: "REFUSED would cross the railway on the level: build a bridge over it". On a bridge: "built Footpath 5: 63 m, on a bridge; public works £59,871.09 from Brookside Parish Council (now £2,090,148.91)"
- PASS **The train company starts running trains when the line reaches the first station**. Before the line: running false; after its first section, which passes Brookside's platform: running true ("railway built: 900 m (the line is now 900 m from the main line); the train company starts running trains to the villages")
- PASS **Each hourly train calls at Brookside, then Thornley at the end of the line, then Brookside again**. 06:10 from the towns: Brookside station 06:25, Thornley station 06:28 (the end of the line; changes ends in 4 minutes), Brookside station 06:33 (back towards the towns); back in the towns 06:50
- PASS **The apprentice goes to work in Brookside by train: on the platform, aboard, off and on time, paying his fare**. 07:19 Sam: walking to Thornley station (going to work at Joiner's workshop 1 by train: walking to Thornley station); 07:24 Sam: at Thornley station (waiting for the 07:28 train to Brookside station); 07:28 Sam: on the 07:10 train to Brookside station (on the train to Brookside station); 07:34 Sam: walking to Joiner's workshop 1 (going to work at Joiner's workshop 1); 07:36 Sam: at Joiner's workshop 1 (going to work at Joiner's workshop 1); at work by 09:00 true, late false; fare paid £5.09 (1 fare)
- PASS **His father walks: the hourly train would get him to his 08:30 start 54 minutes early**. 07:50 Tom: walking to Joiner's workshop 1 (going to work at Joiner's workshop 1); 08:21 Tom: at Joiner's workshop 1 (going to work at Joiner's workshop 1)
- PASS **Two Thornley neighbours with no car take posts in the towns and go by train, there and back**. 07:20 Ruth: walking to Thornley station (going to work at the towns by train: walking to Thornley station); 07:25 Ruth: at Thornley station (waiting for the 07:28 train to the towns); 07:29 Ruth: on the 07:10 train to the towns (on the train to the towns); 07:51 Ruth: at the towns (on the train to the towns); 09:20 Owen: walking to Thornley station (going to work at the towns by train: walking to Thornley station); 09:25 Owen: at Thornley station (waiting for the 09:28 train to the towns); 09:29 Owen: on the 09:10 train to the towns (on the train to the towns); 09:51 Owen: at the towns (on the train to the towns); Ruth paid £10.18 in fares on Tuesday (2 fares)
- PASS **Brookside's commuters without a car of their own take the train to the towns**. 19 of Brookside's commuters to the towns have no car of their own; 3 board the first train at Brookside on Monday: Bertie Fairbairn, Florence Norris, Martha Kittow
- PASS **Someone on a train is where the train is, every second, and a save made aboard loads the same**. Saved at 07:30 Monday with Sam aboard at Thornley (true); 236 seconds on the map with the train, 0 apart; same hash on loading true and at 09:00 true; the save has a rail chunk true
- PASS **Two days of trains with every check holding every minute**. 119 trains ran by Tuesday night, 257 journeys
- PASS **A cancelled train carries nobody, and those who meant to take it decide again**. Both cancelled runs carried nobody (true). Sam, at his door at 07:20, walks instead and is on time (true, late false); Ruth, going to the towns where nothing else runs, takes the 08:10 and is late (true, late true); 7 late in all who go by train, against 3 on an ordinary Tuesday
- PASS **Waiting in the towns when her train home is cancelled, she waits for the next**. 17:11 Ruth: on the 17:10 train to Brookside station (on the train to Brookside station); 17:26 Ruth: walking to Village shop 1 (going shopping at Village shop 1); 17:33 Ruth: at Village shop 1 (bought 1 at Village shop 1)
- PASS **A full train takes those waiting in the order they came; the rest are left on the platform and decide again**. In order true; 12 left on platforms; each decided again true; over its places at any call false; left on the platform in all 15
- PASS **A train short of a car runs with half the places**. The 08:10 runs with 1 car and 83 places (against 166 with two); 0 aboard at 08:30
- PASS **Four natural weeks: about 3.5% of trains cancelled, fares add up, every check holds, nobody left out at night**. 28 days: 424 trains due, 411 ran, 13 cancelled (3.0%); 849 journeys (23 within the villages, 826 to or from the towns); The cancellation draw over 20000 departures: 724 cancelled (3.6%; the ORR's figure 3.5%); every train in and nobody waiting at 03:00 each night true
- PASS **A world without a railway saves no railway**. Brookside with no line: rail chunk false

## The line

- railway built: 900 m (the line is now 900 m from the main line); the train company starts running trains to the villages
- railway built: 900 m (the line is now 1800 m from the main line)
- railway built: 900 m (the line is now 2700 m from the main line)
- railway built: 200 m (the line is now 2900 m from the main line)
- Refused: REFUSED would cross Road 14 on the level: take the railway over it on a bridge, or the road over the railway
- Refused: REFUSED would stand on the railway
- Refused: REFUSED would cross the railway on the level: build a bridge over it
- Footbridge: built Footpath 5: 63 m, on a bridge; public works £59,871.09 from Brookside Parish Council (now £2,090,148.91)

## The timetable

- 06:10 from the towns: Brookside station 06:25, Thornley station 06:28 (the end of the line; changes ends in 4 minutes), Brookside station 06:33 (back towards the towns); back in the towns 06:50
- 07:10 from the towns: Brookside station 07:25, Thornley station 07:28 (the end of the line; changes ends in 4 minutes), Brookside station 07:33 (back towards the towns); back in the towns 07:50
- 08:10 from the towns: Brookside station 08:25, Thornley station 08:28 (the end of the line; changes ends in 4 minutes), Brookside station 08:33 (back towards the towns); back in the towns 08:50
- 16 trains a weekday (06:10 to 21:10 from the towns), 10 on Sunday (09:10 to 18:10); fare £5.09 (children half, under-fives free); 166 places a train (62 seats and 21 standing a car, two cars)

## Two ordinary days


### Monday

- 07:19 Sam: walking to Thornley station (going to work at Joiner's workshop 1 by train: walking to Thornley station)
- 07:24 Sam: at Thornley station (waiting for the 07:28 train to Brookside station)
- 07:28 Sam: on the 07:10 train to Brookside station (on the train to Brookside station)
- 07:34 Sam: walking to Joiner's workshop 1 (going to work at Joiner's workshop 1)
- 07:36 Sam: at Joiner's workshop 1 (going to work at Joiner's workshop 1)
- 07:50 Tom: walking to Joiner's workshop 1 (going to work at Joiner's workshop 1)
- 08:21 Tom: at Joiner's workshop 1 (going to work at Joiner's workshop 1)
- 10:20 Owen: walking to Thornley station (going shopping at Village shop 2 by train: walking to Thornley station)
- 10:25 Owen: at Thornley station (waiting for the 10:28 train to Brookside station)
- 10:29 Owen: on the 10:10 train to Brookside station (on the train to Brookside station)
- 10:32 Ruth: walking to Village shop 2 (going shopping at Village shop 2)
- 10:34 Owen: walking to Village shop 2 (going shopping at Village shop 2)
- 10:45 Owen: at Village shop 2 (bought 2 at Village shop 2)
- 10:54 Owen: walking to Terrace pair 18, right house (going home to Terrace pair 18, right house)
- 10:59 Ruth: at Village shop 2 (bought 2 at Village shop 2)
- 11:21 Ruth: walking to Terrace pair 17, right house (going home to Terrace pair 17, right house)
- 11:22 Owen: at Terrace pair 18, right house (going home to Terrace pair 18, right house)
- 11:48 Ruth: at Terrace pair 17, right house (going home to Terrace pair 17, right house)
- 16:31 Sam: walking to Cottage 7 (going home to Cottage 7)
- 17:01 Tom: walking to Village shop 2 (going shopping at Village shop 2)
- 17:01 Sam: at Cottage 7 (going home to Cottage 7)
- 17:10 Tom: at Village shop 2 (bought 4 at Village shop 2)
- 17:19 Tom: walking to Cottage 7 (going home to Cottage 7)
- 17:47 Tom: at Cottage 7 (going home to Cottage 7)

### Tuesday

- 07:20 Sam: walking to Thornley station (going to work at Joiner's workshop 1 by train: walking to Thornley station)
- 07:20 Ruth: walking to Thornley station (going to work at the towns by train: walking to Thornley station)
- 07:25 Sam: at Thornley station (waiting for the 07:28 train to Brookside station)
- 07:25 Ruth: at Thornley station (waiting for the 07:28 train to the towns)
- 07:29 Sam: on the 07:10 train to Brookside station (on the train to Brookside station)
- 07:29 Ruth: on the 07:10 train to the towns (on the train to the towns)
- 07:34 Sam: walking to Joiner's workshop 1 (going to work at Joiner's workshop 1)
- 07:36 Sam: at Joiner's workshop 1 (going to work at Joiner's workshop 1)
- 07:50 Tom: walking to Joiner's workshop 1 (going to work at Joiner's workshop 1)
- 07:51 Ruth: at the towns (on the train to the towns)
- 08:21 Tom: at Joiner's workshop 1 (going to work at Joiner's workshop 1)
- 09:20 Owen: walking to Thornley station (going to work at the towns by train: walking to Thornley station)
- 09:25 Owen: at Thornley station (waiting for the 09:28 train to the towns)
- 09:29 Owen: on the 09:10 train to the towns (on the train to the towns)
- 09:51 Owen: at the towns (on the train to the towns)
- 16:11 Ruth: on the 16:10 train to Brookside station (on the train to Brookside station)
- 16:26 Ruth: walking to Village shop 1 (going shopping at Village shop 1)
- 16:31 Sam: walking to Cottage 7 (going home to Cottage 7)
- 16:33 Ruth: at Village shop 1 (bought 1 at Village shop 1)
- 16:46 Ruth: walking to Terrace pair 17, right house (going home to Terrace pair 17, right house)
- 17:01 Tom: walking to Village shop 2 (going shopping at Village shop 2)
- 17:01 Sam: at Cottage 7 (going home to Cottage 7)
- 17:10 Tom: at Village shop 2 (bought 2 at Village shop 2)
- 17:18 Ruth: at Terrace pair 17, right house (going home to Terrace pair 17, right house)
- 17:19 Tom: walking to Cottage 7 (going home to Cottage 7)
- 17:47 Tom: at Cottage 7 (going home to Cottage 7)
- 18:11 Owen: on the 18:10 train to Brookside station (on the train to Brookside station)
- 18:26 Owen: walking to Village shop 1 (going shopping at Village shop 1)
- 18:33 Owen: at Village shop 1 (bought 1 at Village shop 1)
- 18:46 Owen: walking to Terrace pair 18, right house (going home to Terrace pair 18, right house)
- 19:18 Owen: at Terrace pair 18, right house (going home to Terrace pair 18, right house)

## Cancelled trains

- Tuesday's 07:10 and 16:10 from the towns cancelled at short notice (known when each is due to leave the towns). Late for work by 10:00: 3 who go by train on an ordinary Tuesday, 7 on this one
- 07:20 Sam: walking to Joiner's workshop 1 (going to work at Joiner's workshop 1)
- 07:20 Ruth: walking to Thornley station (going to work at the towns by train: walking to Thornley station)
- 07:25 Ruth: at Thornley station (waiting for the 08:28 train to the towns)
- 07:50 Tom: walking to Joiner's workshop 1 (going to work at Joiner's workshop 1)
- 07:51 Sam: at Joiner's workshop 1 (going to work at Joiner's workshop 1)
- 08:21 Tom: at Joiner's workshop 1 (going to work at Joiner's workshop 1)
- 08:29 Ruth: on the 08:10 train to the towns (on the train to the towns)
- 08:51 Ruth: at the towns (on the train to the towns)
- 09:20 Owen: walking to Thornley station (going to work at the towns by train: walking to Thornley station)
- 09:25 Owen: at Thornley station (waiting for the 09:28 train to the towns)
- 09:29 Owen: on the 09:10 train to the towns (on the train to the towns)
- 09:51 Owen: at the towns (on the train to the towns)
- 16:31 Sam: walking to Cottage 7 (going home to Cottage 7)
- 17:01 Tom: walking to Village shop 2 (going shopping at Village shop 2)
- 17:01 Sam: at Cottage 7 (going home to Cottage 7)
- 17:10 Tom: at Village shop 2 (bought 2 at Village shop 2)
- 17:11 Ruth: on the 17:10 train to Brookside station (on the train to Brookside station)
- 17:19 Tom: walking to Cottage 7 (going home to Cottage 7)
- 17:26 Ruth: walking to Village shop 1 (going shopping at Village shop 1)
- 17:33 Ruth: at Village shop 1 (bought 1 at Village shop 1)
- 17:38 Ruth: walking to Terrace pair 17, right house (going home to Terrace pair 17, right house)
- 17:47 Tom: at Cottage 7 (going home to Cottage 7)
- 18:10 Ruth: at Terrace pair 17, right house (going home to Terrace pair 17, right house)
- 18:11 Owen: on the 18:10 train to Brookside station (on the train to Brookside station)
- 18:26 Owen: walking to Village shop 1 (going shopping at Village shop 1)
- 18:33 Owen: at Village shop 1 (bought 1 at Village shop 1)
- 18:46 Owen: walking to Terrace pair 18, right house (going home to Terrace pair 18, right house)
- 19:18 Owen: at Terrace pair 18, right house (going home to Terrace pair 18, right house)

## A full train

- Tuesday morning with each car holding one (a stress setting: the villages cannot fill 166 places)
- 06:33 at Brookside station (back; room for 2): waiting Bertie, Florence, Martha; aboard Bertie, Florence; left Martha (the 06:33 train was full: waiting for the 07:33 train to the towns)
- 07:28 at Thornley station (end of the line; room for 2): waiting Sam, Ruth; aboard Sam, Ruth; left nobody
- 07:33 at Brookside station (back; room for 1): waiting Martha, Percy, Lily, Cyril, Walter, Lily; aboard Martha; left Percy (did not get to the towns: the 07:33 train was full), Lily (the 07:33 train was full: waiting for the 08:33 train to the towns), Cyril (the 07:33 train was full: waiting for the 08:33 train to the towns), Walter (the 07:33 train was full: waiting for the 08:33 train to the towns), Lily (the 07:33 train was full: waiting for the 08:33 train to the towns)
- 08:33 at Brookside station (back; room for 2): waiting Lily, Cyril, Walter, Lily, Ralph, Edwin, Stanley, Sidney; aboard Lily, Cyril; left Walter (did not get to the towns: the 08:33 train was full), Lily (did not get to the towns: the 08:33 train was full), Ralph (did not get to the towns: the 08:33 train was full), Edwin (the 08:33 train was full: waiting for the 09:33 train to the towns), Stanley (the 08:33 train was full: waiting for the 09:33 train to the towns), Sidney (the 08:33 train was full: waiting for the 09:33 train to the towns)

## A train short of a car

- The 08:10 runs with 1 car and 83 places (against 166 with two); 0 aboard at 08:30

## Four natural weeks

- 28 days: 424 trains due, 411 ran, 13 cancelled (3.0%); 849 journeys (23 within the villages, 826 to or from the towns)
- After a cancelled or full train: kept waiting 20, walked 0, took the bus 0, gave up 3
- Fares since the trains began: £5,629.54 (the ledger: £5,629.54)
- The cancellation draw over 20000 departures: 724 cancelled (3.6%; the ORR's figure 3.5%)
- Units: unit 0 (2 cars): 530 runs, 18020 km
- Railway: 2900 m from the main line, 2 stations served
- Trains: 0 out now, 0 on board, 0 waiting; 530 ran, 16 cancelled, 0 short of a car
- Journeys 1106 (30 within the villages, 1076 to or from the towns); fares £5629.54
- Left on the platform 0; then waited 30, walked 0, took the bus 0, gave up 3

## Commands

- no new households for now
- Thornley is founded, with its own parish council (county start-up grant £3,000,000): new buildings and roads nearer its centre than any other village's belong to it
- the first village is now called Brookside
- built Road 13: 295 m; public works £238,655 from Brookside Parish Council (now £2,761,345)
- built Road 14: 295 m; public works £238,655 from Brookside Parish Council (now £2,522,690)
- built Road 15: 295 m; public works £238,655 from Brookside Parish Council (now £2,284,035)
- built Road 16: 295 m; public works £238,655 from Thornley Parish Council (now £2,761,345)
- built Road 17: 295 m; public works £238,655 from Thornley Parish Council (now £2,522,690)
- built Road 18: 295 m; public works £238,655 from Thornley Parish Council (now £2,284,035)
- built Road 19: 100 m; public works £80,900 from Thornley Parish Council (now £2,203,135)
- built Road 20: 150 m; public works £121,350 from Thornley Parish Council (now £2,081,785)
- built Road 21: 150 m; public works £121,350 from Thornley Parish Council (now £1,960,435)
- built Road 22: 135 m; public works £109,215 from Brookside Parish Council (now £2,174,820)
- built Road 23: 115 m; public works £93,035 from Thornley Parish Council (now £2,618,083.52)
- railway built: 900 m (the line is now 900 m from the main line); the train company starts running trains to the villages
- railway built: 900 m (the line is now 1800 m from the main line)
- railway built: 900 m (the line is now 2700 m from the main line)
- railway built: 200 m (the line is now 2900 m from the main line)
- built Footpath 4: 200 m; public works £24,800 from Brookside Parish Council (now £2,150,020)
- the Hale household (2) is on its way from the region to Cottage 7
- the Pryor household (1) is on its way from the region to Terrace pair 17, right house
- the Dunn household (1) is on its way from the region to Terrace pair 18, right house
- the 07:10 train from the towns will be cancelled
- the 16:10 train from the towns will be cancelled
- the 08:10 train from the towns will run with one car instead of two
