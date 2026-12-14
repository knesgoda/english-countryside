# T-33 at G4: the built features together in one region

Build ec_headless 0.1.0 (c272041, release, linux x86_64); 29.85s. `cargo run --release -p ec_headless -- t33g4`. The G4 region (seed 52 with Waterside, the T-12 review scene) given a play-through of what G3 and G4 built, then lived in for 14 days: invariants every ten minutes, what the view draws every hour, saved and reopened every day. 1.77 s a game day.

**13 of 13 checks pass.**

- **PASS** Every step of the play-through was accepted: 13 steps
- **PASS** Every ten minutes: nobody lost, every child looked after, cars and money as their records say: 2016 checks over 14 days
- **PASS** Saved and reopened every day, the play-through going on from the reopened copy: 14 reopenings, each the same world
- **PASS** The reopened play-through ends as the twin that was never reopened: same world: true
- **PASS** The journal replayed on a blank map gives the same world: same world: true
- **PASS** What the view draws changes nothing (animals from four distances, collision scenes, every hour): 1680 views, 0 changed the world
- **PASS** The castle restored, reached by its path and open: visitors came and paid: 1600 visitors in, £14380.00 at the door, £17256.00 at the pub
- **PASS** Named animals keep their names and numbers through every reopening: ANI-0047 Bramble -> Bramble; ANI-0001 Ember -> Ember
- **PASS** The wet spell wetted the roads and they dried again: most water on the roads 1000 µm; rain let go Day 3 18:00:00, roads dry again Day 4 11:40:00
- **PASS** Every collision in the region was answered and its scene cleared: 6 case(s), 6 cleared
- **PASS** The rear extension was built while the region lived: finished: true
- **PASS** Public works switched to Management after a preview: 12 preview lines; now Management
- **PASS** The region lived: households stayed, people drove to the towns and shopped: households 300 -> 314, residents 807 -> 845; 5996 fuel payments, 14 sales

## The play-through

- Day 1 00:00:00 Found the map's ruined castle: Ashendell Castle stands in ruins at (0, 40)
- Day 1 00:00:00 Restore it at once (Creative): Ashendell Castle: the works are done at once, £1,511,432.30
- Day 1 00:00:00 A footpath from the street to the gate: built Footpath 1: 50 m; public works £6,273.90 (Creative: paid by the subsidy)
- Day 1 00:00:00 Open it as a museum at £10: Ashendell Castle reopened as a museum (admission £10): room for 72 at once, 3 posts to fill; public works £43,200 (Creative: paid by the subsidy)
- Day 1 00:00:00 Place a cottage exactly, facing the street: built Cottage 3; levy £14,163.84 paid to Brackford Parish Council by the builder (now £1,827,922.24)
- Day 1 00:00:00 Raise its ground floor 30 cm: Cottage 3's ground floor is 0.30 m up (2 steps to the door)
- Day 1 00:00:00 Begin a 3 m rear extension on a house: Works begun at 1 Fore Street: a two-storey rear extension (£70,649.70, 8 days of work)
- Day 1 00:00:00 Ask for wildlife journal notes: Wildlife notes on
- Day 1 18:00:00 Name roe deer ANI-0047 Bramble: Bramble: a roe deer (ANI-0047), in the journal and followed
- Day 1 18:10:00 Name fox ANI-0001 Ember: Ember: a fox (ANI-0001), in the journal and followed
- Day 3 12:00:00 Hold heavy rain from noon (six hours): The sky is held: rain
- Day 3 18:00:00 Let the weather go again: The weather carries on: Heavy rain, 11.4°C, wind 29 km/h; ground moist
- Day 5 18:10:00 Switch public works to Management (after the preview): public works: Management; the parish pays, or the work waits; county start-up grant £3,000,000; Alderfield Parish Council's start-up grant £3,000,000; parish account £4,834,609.11

## What it exercised

- GP-001 construction freedom: a cottage placed exactly on a street near the castle, facing it, its ground floor raised 30 cm (13 steps, none refused)
- GP-020 roadworks: a street closed for works keeps nobody from their children (crates/sim/tests/integrated.rs, found here)
- GP-022 vehicle ownership: households drove their own cars to the towns (5996 fuel payments)
- GP-096 named wild animals: 2 named on the first evening, the same names and numbers after 14 reopenings; 2 journal notes
- T-03 castle restoration and T-10 visitors: the ruin restored, a footpath to its gate, open as a museum: 1600 visitors in
- T-23 occupied redevelopment: a two-storey rear extension, 3 m deep, built while the family lived there (finished: true)
- T-31 collisions and emergency response: 6 case(s) in the region, 6 cleared
- T-14 saves: saved and reopened 14 times, the same world as a twin never reopened (true) and as the journal replayed (true)
- Rain and wet roads (G4): heavy rain held six hours, the roads at most 1000 µm wet, dry again Day 4 11:40:00
- Public works: Creative to Management after a preview of 12 lines

## Emergencies in the run

- CASE-0000 Day 3 17:42:40: Wilf Yeoman's car stopped after the collision
- CASE-0000 Day 3 17:42:40: Hattie the dog hit by Wilf Yeoman's car at 33 mph: serious injury
- CASE-0000 Day 3 17:43:39: 999 call by Wilf Yeoman, asking for the animal rescue van
- CASE-0000 Day 3 17:43:39: Animal rescue van sent from the towns
- CASE-0000 Day 3 18:14:05: Animal rescue van arrived, 30 min after the call
- CASE-0000 Day 3 18:24:05: Animal rescue van collected Hattie the dog to the vet in the towns
- CASE-0000 Day 3 18:24:05: scene cleared; Wilf Yeoman's car drove on, and 7 vehicles held behind the scene
- CASE-0000 Day 3 18:44:48: Hattie the dog admitted to the vet until Day 5 10:00
- CASE-0000 Day 5 10:00:00: Hattie the dog is ready to come home
- CASE-0000 Day 5 10:00:00: Animal rescue van collecting Hattie the dog to bring them home
- CASE-0000 Day 5 10:47:01: Hattie the dog brought home
- CASE-0001 Day 5 17:42:42: Ada Selwood's car stopped after the collision
- CASE-0001 Day 5 17:42:42: Hattie the dog hit by Ada Selwood's car at 33 mph: killed
- CASE-0001 Day 5 17:43:41: 999 call by Ada Selwood, asking for the police
- CASE-0001 Day 5 17:43:41: Police car sent from the towns
- CASE-0001 Day 5 17:59:07: Police car arrived, 15 min after the call
- CASE-0001 Day 5 18:29:07: the police found: Hattie the dog crossing (unmarked) close ahead; Ada Selwood was within the limit (29 mph) and needed 26 m to stop: it could not be avoided
- CASE-0001 Day 5 18:29:07: no further action against Ada Selwood
- CASE-0001 Day 5 18:29:07: the police finished at the scene
- CASE-0001 Day 5 18:29:07: scene cleared; Ada Selwood's car drove on, and 3 vehicles held behind the scene
- CASE-0002 Day 5 17:59:06: the police car stopped after the collision
- CASE-0002 Day 5 17:59:06: Edwin Elsworth hit by the police car at 10 mph: minor injury
- CASE-0002 Day 5 18:00:05: 999 call by the crew, asking for an ambulance
- CASE-0002 Day 5 18:00:05: Ambulance 1 sent from the towns
- CASE-0002 Day 5 18:16:30: Ambulance 1 arrived, 16 min after the call
- CASE-0002 Day 5 18:36:30: Ambulance 1's crew treated Edwin Elsworth at the scene; they went on their way
- CASE-0002 Day 5 18:36:30: scene cleared; the police car drove on, and 6 vehicles held behind the scene
- CASE-0003 Day 6 09:47:51: the county ambulance 1 stopped after the collision
- CASE-0003 Day 6 09:47:51: Edith Ingram hit by the county ambulance 1 at 14 mph: serious injury
- CASE-0003 Day 6 09:47:51: Mabel Ingram hit by the county ambulance 1 at 14 mph: minor injury
- CASE-0003 Day 6 09:48:50: 999 call by the crew, asking for 2 ambulances and the police
- CASE-0003 Day 6 09:48:50: Ambulance 1 sent from the towns
- CASE-0003 Day 6 09:48:50: Ambulance 2 sent from the towns
- CASE-0003 Day 6 09:48:50: Police car sent from the towns
- CASE-0003 Day 6 10:04:15: Police car arrived, 15 min after the call
- CASE-0003 Day 6 10:05:15: Ambulance 1 arrived, 16 min after the call
- CASE-0003 Day 6 10:05:16: Ambulance 2 arrived, 16 min after the call
- CASE-0003 Day 6 10:25:16: Ambulance 2's crew treated Mabel Ingram at the scene
- CASE-0003 Day 6 10:25:16: Ambulance 2 took Mabel Ingram to their family at Parish church 1
- CASE-0003 Day 6 10:30:15: Ambulance 1 took Edith Ingram to hospital in the towns
- CASE-0003 Day 6 10:30:23: Mabel Ingram handed to their family at Parish church 1
- CASE-0003 Day 6 10:43:41: Edith Ingram admitted to hospital until Day 14 10:00
- CASE-0003 Day 6 10:49:15: the police found: Mabel Ingram crossing (unmarked) close ahead; the driver was within the limit (29 mph) and needed 26 m to stop: it could not be avoided
- CASE-0003 Day 6 10:49:15: no further action against the driver
- CASE-0003 Day 6 10:49:15: the police finished at the scene
- CASE-0003 Day 6 10:49:15: scene cleared; the county ambulance 1 drove on
- CASE-0003 Day 14 10:00:00: Edith Ingram is ready to come home
- CASE-0003 Day 14 10:00:00: Ambulance 1 collecting Edith Ingram to bring them home
- CASE-0003 Day 14 10:45:28: Edith Ingram brought home
- CASE-0004 Day 12 10:02:57: Nell Orchard's car stopped after the collision
- CASE-0004 Day 12 10:02:57: Imogen Ingram hit by Nell Orchard's car at 12 mph: minor injury
- CASE-0004 Day 12 10:02:57: Leonard Ingram hit by Nell Orchard's car at 12 mph: minor injury
- CASE-0004 Day 12 10:03:56: 999 call by Nell Orchard, asking for 2 ambulances
- CASE-0004 Day 12 10:03:56: Ambulance 1 sent from the towns
- CASE-0004 Day 12 10:03:56: Ambulance 2 sent from the towns
- CASE-0004 Day 12 10:20:39: Ambulance 1 arrived, 16 min after the call
- CASE-0004 Day 12 10:20:41: Ambulance 2 arrived, 16 min after the call
- CASE-0004 Day 12 10:40:39: Ambulance 1's crew treated Imogen Ingram at the scene; they wait for Leonard Ingram
- CASE-0004 Day 12 10:40:41: Ambulance 2's crew treated Leonard Ingram at the scene; they went on their way
- CASE-0004 Day 12 10:40:41: scene cleared; Nell Orchard's car drove on
- CASE-0005 Day 15 10:03:12: Ernest Tarrant's car stopped after the collision
- CASE-0005 Day 15 10:03:12: Sidney Ellery hit by Ernest Tarrant's car at 11 mph: minor injury
- CASE-0005 Day 15 10:03:12: Ivy Ellery hit by Ernest Tarrant's car at 11 mph: minor injury
- CASE-0005 Day 15 10:04:11: 999 call by Ernest Tarrant, asking for 2 ambulances
- CASE-0005 Day 15 10:04:11: Ambulance 1 sent from the towns
- CASE-0005 Day 15 10:04:11: Ambulance 2 sent from the towns
- CASE-0005 Day 15 10:20:54: Ambulance 1 arrived, 16 min after the call
- CASE-0005 Day 15 10:20:56: Ambulance 2 arrived, 16 min after the call
- CASE-0005 Day 15 10:40:54: Ambulance 1's crew treated Sidney Ellery at the scene; they wait for Ivy Ellery
- CASE-0005 Day 15 10:40:56: Ambulance 2's crew treated Ivy Ellery at the scene; they went on their way
- CASE-0005 Day 15 10:40:56: scene cleared; Ernest Tarrant's car drove on

## Saves for pictures

- `t33g4_castle_after_rain.ecsave` at Day 3 18:00:00, look at (0.0, 40.0) m
- `t33g4_slice_end.ecsave` at Day 15 18:10:00, look at (0.0, 40.0) m
