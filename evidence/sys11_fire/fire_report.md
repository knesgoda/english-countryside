# Section 33: a shared fire station after a road closure (g2-shared-fire v1)

Build: ec_headless 0.1.0 (57adda0, release, linux x86_64). Wall time: 96.50ms.

T-08 (G2): "Shared fire, ambulance and school service recovers after a road closure." SYS-11: shared services "record participating authorities, agreed costs and seat or dispatch allocation rules". Brookside (Management) builds a fire station with an on-call crew; Netherby, founded with its own council, pays a share of the crew's pay and is covered; Brookside's school keeps places for Netherby's children (Section 32). Netherby has two ways in, the link street and a longer back lane. The same evening fire at the same Netherby home goes four ways: roads open, the link shut, no agreement, and (the next morning) both ways shut. The ambulance part of T-08 is Section 34. Run it: `cargo run --release -p ec_headless -- fire`.

Homes catch fire at the national rate when fires are on: 26180 dwelling fires a year in England in 25830000 homes, 36198 in a billion homes a villager day.

## Checks: 10 of 10

- **PASS** Brookside builds a fire station, its crew on call from their homes: built Fire station 1; public works £1,118,080 from Brookside Parish Council (now £1,558,320): the building at the BCIS health-centre rate plus a new engine (£400,000). 8 of 8 on-call posts filled by Brookside adults aged 18-55 whose homes are within five minutes' walk (longest 1 min 31 s), nearest first; each is paid a retainer of £115.31 a week. Fire station 1 covers Netherby Parish Council's villages from now; Netherby Parish Council pays 40% of the station's pay each week. Refused: covering Brookside's own council (Brookside is already covered: its council runs the station); a 91% share (a partner can pay at most 90% of the station's pay); a school as a station (that is not a fire station)
- **PASS** With the roads open, Brookside's crew answer Netherby's fire: A fire at Cottage 7 at Day 23 20:00 (scripted: it fills the room in 12 minutes unless put out, and is beyond it 4 minutes later). Paged at Day 23 20:03, 4 of the crew walked in and kitted up; Brookside fire engine went by the link street (476 m) and arrived 5 min 29 s after the 999 call: kept to where it started, damage £2,640.07 (the household pays the £250 excess). Crew Imogen Bramley, Florence Quarrie, Thea Quarrie, Edwin Marlow; by Day 23 23:00 all were off the engine and gone back to their evening
- **PASS** The link street shut for works: the engine goes round by the back lane: The water board shut the link street at 19:30. The same fire: Brookside fire engine went by the back lane (844 m against 476 m) and arrived 5 min 57 s after the call, 28 s later than with the road open: kept to where it started
- **PASS** Without the agreement, Netherby's fire waits for the county's engine: Fire station 1 no longer covers Netherby Parish Council's villages. The same fire: Brookside's crew are not paged; the county's engine turns out in the towns (93 s), drives the county road (13 min) and the village roads (536 m), and arrives 16 min 41 s after the call: spread beyond the room, damage £197,973.88 against £2,640.07. The family lives in a caravan on the drive while it is put right
- **PASS** Netherby cut off: its children keep their places, stay at home, and are back the next school day: Both ways into Netherby shut from Day 24 03:00 for 7 hours (bridge repairs on the link street, a gas main in the back lane). Netherby's 6 pupils at Village school 1 (in school by 10:30 on an ordinary day) were planned at dawn without school, kept their places (6 of 6) and were at home at 09:00 (6); Brookside's pupils went as usual (26 of 26 in school at 10:30, as on the day without the closure). The next school day all 6 were back in school
- **PASS** Netherby cut off: the county's engine waits for a way in; Brookside's own fire is answered as usual: At Day 24 06:40 a fire in Brookside (Terrace pair 3, left house): Brookside fire engine arrived 4 min 9 s after the call, kept to where it started. At Day 24 09:00 a fire at Cottage 7: control sent the county's engine to wait on the county road at the edge of the village (only 3 of Fire station 1's crew within five minutes of it; no open road from the county road); it went in when the works ended at Day 24 10:00 and arrived 58 min 42 s after the call: spread beyond the room, damage £197,973.88
- **PASS** In the working day the crew may be away: control sends whoever can get there: At Day 24 11:00 on a weekday 3 of the crew could reach the station in five minutes (away: Ivy at home with children, Thea at Village shop 2, Ralph at Village school 1, Winifred at home with children, Florence at Village school 1); County fire engine answered, arriving 16 min 15 s after the call: spread beyond the room. Through a Tuesday the crew within five minutes were 5 at Day 23 03:00, 3 at Day 23 07:00, 2 at Day 23 09:00, 2 at Day 23 11:00, 3 at Day 23 14:00, 5 at Day 23 17:00, 5 at Day 23 19:00, 5 at Day 23 21:00
- **PASS** Friday: the crew are paid by Brookside's council, and Netherby's council pays its share: £1,095.48 paid on Friday in 8 payments to the crew's households: a £115.31 retainer for each of the 8 on call, and £173 call pay for the week's 2 calls (£5.26 each time someone is paged, then £18.25 an hour until they are back or stood down; the NJC retained rates from July 2025 in 2026 money). Netherby's council paid Brookside's £438.19 (40%). Both councils' books reconcile in every run, every check passing
- **PASS** Saved mid-call, the village goes on the same: Saved at Day 23 20:07 with the engine on its way and the crew aboard, loaded, both ran on two hours to the same state hash (ef5d81bd81bbb340)
- **PASS** With no fire station and fires off, nothing changes: A village with fires off and no station saves no fires chunk (every earlier report is unchanged against main, apart from children kept in their school places through a flood)

## On call

- Imogen Bramley (38), of Cottage 1
- Ivy Bramley (39), of Cottage 1
- Edwin Marlow (32), of Terrace pair 1, right house
- Florence Quarrie (30), of Terrace pair 1, left house
- Thea Quarrie (35), of Terrace pair 1, left house
- Ralph Nettleton (37), of Terrace pair 2, right house
- Winifred Nettleton (33), of Terrace pair 2, right house
- Florence Marlow (27), of Terrace pair 2, left house

## Who could answer a page, through a Tuesday

| Time | Within five minutes | Away |
|---|---|---|
| Day 23 03:00 | 5 | Ivy at home with children, Edwin at home with children, Winifred at home with children |
| Day 23 07:00 | 3 | Ivy at home with children, Edwin at home with children, Florence out with the carrier's cart, Thea at Village shop 2, Winifred at home with children |
| Day 23 09:00 | 2 | Ivy at home with children, Florence out with the carrier's cart, Thea at Village shop 2, Ralph at Village school 1, Winifred at home with children, Florence at Village school 1 |
| Day 23 11:00 | 2 | Ivy at home with children, Florence out with the carrier's cart, Thea at Village shop 2, Ralph at Village school 1, Winifred at home with children, Florence at Village school 1 |
| Day 23 14:00 | 3 | Ivy at home with children, Thea at Village shop 2, Ralph at Village school 1, Winifred at home with children, Florence at Village school 1 |
| Day 23 17:00 | 5 | Ivy at home with children, Thea at Village shop 2, Winifred at home with children |
| Day 23 19:00 | 5 | Ivy at home with children, Thea at Village shop 2, Winifred at home with children |
| Day 23 21:00 | 5 | Ivy at home with children, Winifred at home with children, Florence at home with children |

## Friday's pay, the week of the evening fire

- Imogen Bramley: £115.31 retainer + £40.25 call pay (on the engine to Netherby's fire)
- Ivy Bramley: £115.31 retainer
- Edwin Marlow: £115.31 retainer + £21.80 call pay (on the engine to Netherby's fire)
- Florence Quarrie: £115.31 retainer + £40.25 call pay (on the engine to Netherby's fire)
- Thea Quarrie: £115.31 retainer + £15.80 call pay (on the engine to Netherby's fire)
- Ralph Nettleton: £115.31 retainer + £30.45 call pay
- Winifred Nettleton: £115.31 retainer
- Florence Marlow: £115.31 retainer + £24.45 call pay

## Fires that broke out on their own (the evening-fire run, to Friday)

- Fire 2 at Terrace pair 4, left house (Day 24 17:01): kept to the room it started in, £45118.87 damage, repairs until Spring day 3, year 2, 18:08
  - Day 24 17:01 a fire broke out at Terrace pair 4, left house; the smoke alarm went off and everyone got out
  - Day 24 17:03 the household called 999
  - Day 24 17:05 Fire station 1's on-call crew paged (5 within five minutes)
  - Day 24 17:08 Brookside fire engine arrived, 4 min 21 s after the call and 6 min 21 s after the fire started: kept to the room it started in
  - Day 24 18:08 the fire is out: damage £45118.87, the insurer pays all but £250.00; repairs until Spring day 3, year 2, 18:08; the family lives in a caravan on the drive till then

## The fires

| | Home | Engine | Way (m) | Call to arrival | Extent | Damage | Excess |
|---|---|---|---|---|---|---|---|
| Roads open | Cottage 7 | Brookside fire engine | 476 | 5 min 29 s | kept to where it started | £2,640.07 | £250 |
| Link street shut | Cottage 7 | Brookside fire engine | 844 | 5 min 57 s | kept to where it started | £2,640.07 | £250 |
| No agreement | Cottage 7 | County fire engine | 536 | 16 min 41 s | spread beyond the room | £197,973.88 | £250 |
| Cut off: Brookside | Terrace pair 3, left house | Brookside fire engine | 137 | 4 min 9 s | kept to where it started | £2,640.07 | £250 |
| Cut off: Netherby | Cottage 7 | County fire engine | 536 | 58 min 42 s | spread beyond the room | £197,973.88 | £250 |
| Weekday, 11:00 | Terrace pair 3, left house | County fire engine | 197 | 16 min 15 s | spread beyond the room | £148,480.41 | £250 |

### Roads open

- Day 23 20:00 a fire broke out at Cottage 7; the smoke alarm went off and everyone got out
- Day 23 20:02 the household called 999
- Day 23 20:03 Fire station 1's on-call crew paged (5 within five minutes)
- Day 23 20:07 Brookside fire engine arrived, 5 min 29 s after the call and 7 min 29 s after the fire started: kept to where it started
- Day 23 20:37 the fire is out: damage £2640.07, the insurer pays all but £250.00
- Crew: Imogen Bramley, Florence Quarrie, Thea Quarrie, Edwin Marlow

### Link street shut

- Day 23 20:00 a fire broke out at Cottage 7; the smoke alarm went off and everyone got out
- Day 23 20:02 the household called 999
- Day 23 20:03 Fire station 1's on-call crew paged (5 within five minutes)
- Day 23 20:07 Brookside fire engine arrived, 5 min 57 s after the call and 7 min 57 s after the fire started: kept to where it started
- Day 23 20:37 the fire is out: damage £2640.07, the insurer pays all but £250.00
- Crew: Imogen Bramley, Florence Quarrie, Thea Quarrie, Edwin Marlow

### No agreement

- Day 23 20:00 a fire broke out at Cottage 7; the smoke alarm went off and everyone got out
- Day 23 20:02 the household called 999
- Day 23 20:03 the county's fire engine sent from the towns
- Day 23 20:18 County fire engine arrived, 16 min 41 s after the call and 18 min 41 s after the fire started: spread beyond the room
- Day 23 23:18 the fire is out: damage £197973.88, the insurer pays all but £250.00; repairs until Winter day 3, year 2, 01:09; the family lives in a caravan on the drive till then

### Cut off: Brookside

- Day 24 06:40 a fire broke out at Terrace pair 3, left house; the smoke alarm went off and everyone got out
- Day 24 06:42 the household called 999
- Day 24 06:43 Fire station 1's on-call crew paged (5 within five minutes)
- Day 24 06:46 Brookside fire engine arrived, 4 min 9 s after the call and 6 min 9 s after the fire started: kept to where it started
- Day 24 07:16 the fire is out: damage £2640.07, the insurer pays all but £250.00
- Crew: Imogen Bramley, Thea Quarrie, Ralph Nettleton, Florence Marlow

### Cut off: Netherby

- Day 24 09:00 a fire broke out at Cottage 7; the smoke alarm went off and everyone got out
- Day 24 09:02 the household called 999
- Day 24 09:03 the county's fire engine sent from the towns (only 3 of Fire station 1's crew within five minutes of it; no open road from the county road)
- Day 24 09:17 County fire engine held: there is no open road to the fire
- Day 24 10:00 County fire engine arrived, 58 min 42 s after the call and 60 min 42 s after the fire started: spread beyond the room
- Day 24 13:00 the fire is out: damage £197973.88, the insurer pays all but £250.00; repairs until Winter day 3, year 2, 14:51; the family lives in a caravan on the drive till then

### Weekday, 11:00

- Day 24 11:00 a fire broke out at Terrace pair 3, left house; the smoke alarm went off and everyone got out
- Day 24 11:02 the household called 999
- Day 24 11:03 the county's fire engine sent from the towns (only 3 of Fire station 1's crew within five minutes of it)
- Day 24 11:18 County fire engine arrived, 16 min 15 s after the call and 18 min 15 s after the fire started: spread beyond the room
- Day 24 14:18 the fire is out: damage £148480.41, the insurer pays all but £250.00; repairs until Winter day 3, year 2, 16:09; the family lives in a caravan on the drive till then

## Messages

- Netherby is founded, with its own parish council (county start-up grant £3,000,000): new buildings and roads nearer its centre than any other village's belong to it
- the first village is now called Brookside
- Village school 1 keeps 6 of its 120 places for Netherby's children; Netherby Parish Council pays Brookside Parish Council £8.81 a place a week (£52.86 a week)
- built Road 16: 180 m; public works £145,620 from Netherby Parish Council (now £2,844,400.64)
- built Road 17: 190 m; public works £153,710 from Brookside Parish Council (now £2,700,670)
- built Road 18: 30 m; public works £24,270 from Brookside Parish Council (now £2,676,400)
- built Fire station 1; public works £1,118,080 from Brookside Parish Council (now £1,558,320)
- Homes can now catch fire; the county's fire engine (and any village station) answers
- Fire station 1 covers Netherby Parish Council's villages from now; Netherby Parish Council pays 40% of the station's pay each week
- Water main: Road 13 closed until Day 23 22:30
- Fire station 1 no longer covers Netherby Parish Council's villages
- Bridge repairs: Road 13 closed until Day 24 10:00
- Gas main: Road 16 closed until Day 24 10:00

State hash at the end: 610c68e22650cdaa
