# Section 42: watching a distant resident (t16-watch v1)

Build: ec_headless 0.1.0 (6ba61b0, release, linux x86_64). Wall time: 918.21ms.

T-16 (G2): "Watch and unwatch distant resident; promotion/demotion doesn't change actual schedule, family or completed actions." Brookside and Thornley run for two days from the start of their second villager year, twice from the same start. In one nobody is watched. In the other a Thornley villager is watched throughout, and every 20 minutes someone else is watched (and the longest watched let go), picked in turn at home, at work, at school, in the towns beyond the map, walking, driving, on the bus and elsewhere. Run it: `cargo run --release -p ec_headless -- watch`.

## Checks: 8 of 8

- **PASS** watching and unwatching a person changes nothing about them: 290 changes (145 watched, 145 let go) over two days: the person's whole record (schedule, itinerary and what is done of it, family, where they are, their trip), their household (members, cash, larder), their position and what they are doing were the same just before and just after in 290 of 290, and the same as in the twin nobody watched in 290 of 290; 0 refused
- **PASS** people are watched and let go in every state they pass through: 11 states: at home (78 watched, 93 let go), at school (11 watched, 9 let go), at work (13 watched, 11 let go), driving (2 watched, 1 let go), driving beyond the map (3 watched, 0 let go), elsewhere in the village (8 watched, 2 let go), gone (0 watched, 1 let go), in the towns, beyond the map (19 watched, 20 let go), on the bus (3 watched, 1 let go), walking (8 watched, 5 let go), with a handcart (0 watched, 2 let go); both watched and let go in each of walking, driving, in the towns, beyond the map, at work, at home, at school
- **PASS** a watched person is shown in full detail, and the detail is true: 145 of 145 shown as they are: what they are doing, where they are to the millimetre (or beyond the map, 25 times), how far along their road or path (10 times, each walker exactly where their distance puts them), and every step of their day
- **PASS** a villager watched for two days stays watched and in full detail: Harold Lugg (RES-0092) of Thornley, watched from Day 29 06:00:00 to the end, checked every two hours (24 times): always watched and shown in detail; watched at the start at home and let go at the end at home
- **PASS** the world watched runs exactly as the world nobody watched: compared every two hours (24 times) and at the end, leaving out only the journal and the watch record: the same every time (28be3f52f517256a at the end); the twin has no watch record at all
- **PASS** a save made while people are watched carries on the same: saved at Day 30 12:00:00 with 5 watched, loaded and carried on with the same changes: a4713273a1f3b7b2 = a4713273a1f3b7b2
- **PASS** watching someone who has gone, someone who never was, or a ninth person is refused: someone who died: REFUSED Clara Hartley is no longer here: Clara Hartley died aged 71 (old age), Spring day 1, year 2; number 203: REFUSED there is no one numbered RES-0203; a ninth: REFUSED you can watch at most 8 people at once: stop watching someone first; letting go of someone not watched: REFUSED Joan Moxey is not being watched; watching someone twice: already watching Frank Pitman
- **PASS** invariants hold in both worlds: as it comes []; watched []

## States people were watched and let go in

| State | Watched | Let go |
|---|---|---|
| at home | 78 | 93 |
| at school | 11 | 9 |
| at work | 13 | 11 |
| driving | 2 | 1 |
| driving beyond the map | 3 | 0 |
| elsewhere in the village | 8 | 2 |
| gone | 0 | 1 |
| in the towns, beyond the map | 19 | 20 |
| on the bus | 3 | 1 |
| walking | 8 | 5 |
| with a handcart | 0 | 2 |

## The Thornley villager as first watched

    Harold Lugg (watched: shown in full detail)
    Now: at Cottage 7
    Position: -2116.000 m east, -94.000 m north
    Today (0 of 2 done):
      09:37 going shopping Village shop 3 (to come)
      09:54 going home Cottage 7 (to come)

## What watching shows, one person in each state

### Harold Lugg (at home, Day 29 06:00:00)

    Harold Lugg (watched: shown in full detail)
    Now: at Cottage 7
    Position: -2116.000 m east, -94.000 m north
    Today (0 of 2 done):
      09:37 going shopping Village shop 3 (to come)
      09:54 going home Cottage 7 (to come)

### Jack Kemble (walking, Day 29 06:20:00)

    Jack Kemble (watched: shown in full detail)
    Now: going to work at Carrier's yard 1 (arrives 06:23)
    Position: 214.500 m east, 0.000 m north
    On Road 3: 46 m of 299 m done
    Today (0 of 4 done):
      06:19 going to work Carrier's yard 1 (to come)
      15:30 collecting the children Village school 1 (to come)
      15:38 going shopping Village shop 2 (to come)
      15:55 going home Terrace pair 1, right house (to come)

### Martha Yeoman (in the towns, beyond the map, Day 29 07:00:00)

    Martha Yeoman (watched: shown in full detail)
    Now: in the towns (beyond the map)
    Position: beyond the map, in the towns
    Today (1 of 3 done):
      06:23 going to work the towns (beyond the map) (done 06:50)
      15:00 going shopping Village shop 1 (to come)
      15:47 going home Terrace pair 1, left house (to come)

### Frank Pitman (at work, Day 29 07:20:00)

    Frank Pitman (watched: shown in full detail)
    Now: at Village shop 1
    Position: 219.000 m east, 6.000 m north
    Today (1 of 3 done):
      06:53 going to work Village shop 1 (done 06:54)
      19:00 going out Pub 1 (to come)
      19:46 going home Cottage 1 (to come)

### Phyllis Lacey (on the bus, Day 29 07:40:00)

    Phyllis Lacey (watched: shown in full detail)
    Now: on the county bus (BUS-0000) to the towns (due 07:50)
    Position: beyond the map, aboard the bus to and from the towns
    Today (0 of 2 done):
      06:25 going to work the towns (beyond the map) (to come)
      15:00 going home Terrace pair 7, right house (to come)

### Sidney Heddle (at school, Day 29 08:00:00)

    Sidney Heddle (watched: shown in full detail)
    Now: at Village school 1
    Position: -166.000 m east, 6.000 m north
    Today (1 of 3 done):
      07:37 going to school Village school 1 (done 07:43)
      15:20 visiting family Terrace pair 25, right house (to come)
      18:54 going home Village shop 1, flat above the shop (to come)

### Jack Heddle (driving beyond the map, Day 29 08:40:00)

    Jack Heddle (watched: shown in full detail)
    Now: driving to the towns (arrives 08:53)
    Position: beyond the map, on the road to and from the towns
    Today (2 of 7 done):
      07:37 taking the children Village school 1 (done 07:43)
      08:20 going home Village shop 1, flat above the shop (done 08:26)
      08:33 going to work the towns (beyond the map) (to come)
      17:00 going home Village shop 1, flat above the shop (to come)
      17:26 going out Pub 1 (to come)
      18:13 collecting the children Terrace pair 25, right house (to come)
      18:54 going home Village shop 1, flat above the shop (to come)

### Arthur Abbott (elsewhere in the village, Day 29 09:00:00)

    Arthur Abbott (watched: shown in full detail)
    Now: waiting at Bus stop 2 for the bus to the towns (due 09:20)
    Position: 284.000 m east, 12.000 m north
    Today (0 of 4 done):
      08:25 going to work the towns (beyond the map) (to come)
      17:00 going home Terrace pair 6, right house (to come)
      19:38 going out Pub 1 (to come)
      22:06 going home Terrace pair 6, right house (to come)

### Sidney Lacey (driving, Day 29 15:40:00)

    Sidney Lacey (watched: shown in full detail)
    Now: driving to Terrace pair 7, right house (arrives 15:41)
    Position: 400.000 m east, 0.000 m north
    On Regional road: 0 m of 380 m done
    Today (1 of 6 done):
      06:32 going to work the towns (beyond the map) (done 06:53)
      15:00 going home Terrace pair 7, right house (to come)
      15:27 going shopping Village shop 1 (to come)
      15:46 going home Terrace pair 7, right house (to come)
      19:37 going out Pub 1 (to come)
      21:45 going home Terrace pair 7, right house (to come)

## The first 40 changes

| When | Who | Change | Doing | Person | Said |
|---|---|---|---|---|---|
| Day 29 06:00:00 | Harold Lugg | watch | at home | same | watching Harold Lugg: at Cottage 7 |
| Day 29 06:20:00 | Jack Kemble | watch | walking | same | watching Jack Kemble: going to work at Carrier's yard 1 (arrives 06:23) |
| Day 29 06:40:00 | Olive Moxey | watch | at home | same | watching Olive Moxey: at Terrace pair 2, left house |
| Day 29 07:00:00 | Martha Yeoman | watch | in the towns, beyond the map | same | watching Martha Yeoman: in the towns (beyond the map) |
| Day 29 07:20:00 | Frank Pitman | watch | at work | same | watching Frank Pitman: at Village shop 1 |
| Day 29 07:40:00 | Jack Kemble | let go | with a handcart | same | no longer watching Jack Kemble |
| Day 29 07:40:00 | Phyllis Lacey | watch | on the bus | same | watching Phyllis Lacey: on the county bus (BUS-0000) to the towns (due 07:50) |
| Day 29 08:00:00 | Olive Moxey | let go | at home | same | no longer watching Olive Moxey |
| Day 29 08:00:00 | Sidney Heddle | watch | at school | same | watching Sidney Heddle: at Village school 1 |
| Day 29 08:20:00 | Martha Yeoman | let go | in the towns, beyond the map | same | no longer watching Martha Yeoman |
| Day 29 08:20:00 | Alice Pitman | watch | at home | same | watching Alice Pitman: at Cottage 1 |
| Day 29 08:40:00 | Frank Pitman | let go | at work | same | no longer watching Frank Pitman |
| Day 29 08:40:00 | Jack Heddle | watch | driving beyond the map | same | watching Jack Heddle: driving to the towns (arrives 08:53) |
| Day 29 09:00:00 | Phyllis Lacey | let go | in the towns, beyond the map | same | no longer watching Phyllis Lacey |
| Day 29 09:00:00 | Arthur Abbott | watch | elsewhere in the village | same | watching Arthur Abbott: waiting at Bus stop 2 for the bus to the towns (due 09:20) |
| Day 29 09:20:00 | Sidney Heddle | let go | at school | same | no longer watching Sidney Heddle |
| Day 29 09:20:00 | Arthur Bellamy | watch | walking | same | watching Arthur Bellamy: going to see the doctor at Doctors' surgery 1 (arrives 09:26) |
| Day 29 09:40:00 | Alice Pitman | let go | at home | same | no longer watching Alice Pitman |
| Day 29 09:40:00 | Violet Cotter | watch | at school | same | watching Violet Cotter: at Village school 1 |
| Day 29 10:00:00 | Jack Heddle | let go | in the towns, beyond the map | same | no longer watching Jack Heddle |
| Day 29 10:00:00 | Martha Yeoman | watch | in the towns, beyond the map | same | watching Martha Yeoman: in the towns (beyond the map) |
| Day 29 10:20:00 | Arthur Abbott | let go | in the towns, beyond the map | same | no longer watching Arthur Abbott |
| Day 29 10:20:00 | Frank Pitman | watch | at work | same | watching Frank Pitman: at Village shop 1 |
| Day 29 10:40:00 | Arthur Bellamy | let go | at home | same | no longer watching Arthur Bellamy |
| Day 29 10:40:00 | Cyril Elsworth | watch | in the towns, beyond the map | same | watching Cyril Elsworth: in the towns (beyond the map) |
| Day 29 11:00:00 | Violet Cotter | let go | at school | same | no longer watching Violet Cotter |
| Day 29 11:00:00 | Arthur Kemble | watch | at school | same | watching Arthur Kemble: at Village school 1 |
| Day 29 11:20:00 | Martha Yeoman | let go | in the towns, beyond the map | same | no longer watching Martha Yeoman |
| Day 29 11:20:00 | Phyllis Moxey | watch | at home | same | watching Phyllis Moxey: at Terrace pair 2, left house |
| Day 29 11:40:00 | Frank Pitman | let go | at work | same | no longer watching Frank Pitman |
| Day 29 11:40:00 | Ernest Oakes | watch | driving beyond the map | same | watching Ernest Oakes: driving to Terrace pair 29, left house (arrives 11:54) |
| Day 29 12:00:00 | Cyril Elsworth | let go | in the towns, beyond the map | same | no longer watching Cyril Elsworth |
| Day 29 12:00:00 | Imogen Hartley | watch | in the towns, beyond the map | same | watching Imogen Hartley: in the towns (beyond the map) |
| Day 29 12:20:00 | Arthur Kemble | let go | at school | same | no longer watching Arthur Kemble |
| Day 29 12:20:00 | Stanley Coombe | watch | at school | same | watching Stanley Coombe: at Village school 1 |
| Day 29 12:40:00 | Phyllis Moxey | let go | at home | same | no longer watching Phyllis Moxey |
| Day 29 12:40:00 | Rose Daubeney | watch | at home | same | watching Rose Daubeney: at Cottage 10 |
| Day 29 13:00:00 | Ernest Oakes | let go | walking | same | no longer watching Ernest Oakes |
| Day 29 13:00:00 | Jack Heddle | watch | in the towns, beyond the map | same | watching Jack Heddle: in the towns (beyond the map) |
| Day 29 13:20:00 | Imogen Hartley | let go | in the towns, beyond the map | same | no longer watching Imogen Hartley |

## The watch list in the save

- Watching 5 of at most 8:
- Harold Lugg: in the towns (beyond the map)
- Arthur Kemble: at Village school 1
- Jack Quarrie: at Terrace pair 2, right house
- Clara Whitlock: at Terrace pair 4, right house
- Stanley Oakes: in the towns (beyond the map)
