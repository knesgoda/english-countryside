# T-31 G2 part 1: injuries and the emergency response

- Fixture: the T-31 street (t31-vehicle-contact), with a family of three, a neighbour's car and a section of road that can be closed
- Seed: 0xEC0000310001
- Build: ec_headless 0.1.0 (63aa00b, release, linux x86_64)
- Wall time: 1.21s
- Outcomes are scripted per scenario (fixture hook); the drawn outcome is checked against the curves separately

Set-ups: the driver sets off at Day 1 04:30:00; Robin steps out at the cottage at -240 m at Day 1 04:30:31 (the car reaches their door at Day 1 04:30:34); the family at -100 m step out at Day 1 04:30:42; the dog at Day 1 04:30:38; the road at 200 m is closed for 30 min in the works scenario.

**23/23 checks pass**

| Result | Check | Detail |
|---|---|---|
| PASS | Minor injury: one case, a 999 call a minute after the impact, an ambulance and nothing else | 1 case(s); hurt ["minor injury"]; impact Day 1 04:30:33, call Day 1 04:31:33; asked for [Ambulance] |
| PASS | The ambulance comes from beyond the map edge along the village roads, and never jumps | first seen 13 m from the county road's end of the street; 1310 seconds on the map, on the street and at most a car's speed every second; 1288 m driven in the village |
| PASS | Response time runs from the call to the ambulance pulling up at the scene | 16:51 min (getting going 3 min, the county road on blue lights 13 min, then the village roads); NHS England, April 2026: Category 1 mean 7:40, Category 2 mean 24:27 |
| PASS | The person hurt stays where they fell until the crew are done, then walks home | 2269 seconds in the road at Some((-240, 3)) m; treated Day 1 05:08:24; now at home |
| PASS | The car that hit them stays where it stopped until the scene is cleared, then drives on | stood 2265 seconds; scene cleared Day 1 05:08:24; the driver got to the towns |
| PASS | Traffic the other way stops short of the scene and goes on once it is cleared; nobody else is hit | waited 722 s with its front 29 m from the scene; drove on home after it cleared: yes; 1 contact(s) in all |
| PASS | Serious injury: an ambulance and the police come; the ambulance takes them to hospital | an ambulance after 16:51 min, the police after 15:51 min; to hospital Day 1 05:13:24 |
| PASS | In hospital they are away from home: not counted at home and not on the map | at Day 3 04:30:31: In hospital in the towns until Day 11 10:00 (serious injury, hit on Road 1); not counted at home |
| PASS | Discharged at 10:00 after 3 to 10 days, brought home by ambulance, and home again | admitted Day 1 05:27:16, ready Day 11 10:00:00 (10.2 days), brought home Day 11 10:45:50 |
| PASS | Killed: the death is recorded once, as a road collision | 1 archive record(s): killed in a road collision on Road 1 |
| PASS | Their family are told, and the household goes on without them | told: Alex Fairley, Poppy Fairley; 2 left in the household |
| PASS | The ambulance confirms the death and takes nobody to hospital; the police stay 90 minutes; then the scene clears | police at the scene 90 min; cleared Day 1 06:17:25; no body left in the road |
| PASS | A dog hurt: the animal rescue van takes it to the vet, its people are told, and it comes home | asked for [AnimalRescue]; at Day 1 16:30:38: At the vet in the towns until Day 4 10:00 (serious injury, hit on Road 1); at the end at home |
| PASS | A dog killed: the police come, its people are told, and the dog is gone | asked for [Police]; police at the scene 30 min; the household was told |
| PASS | Three hurt at once: three ambulances asked for, two in the county; the third waits and says why, and after 10 minutes the next county sends one | 3 ambulance(s) asked; sent at Day 1 04:31:44, Day 1 04:31:44, Day 1 04:41:44; there after 16:40, 16:39, 38:39 min; 3 admitted, 3 home again |
| PASS | Road closed: the ambulance waits at the edge of the village, says why, and comes in once the road opens | held Day 1 04:47:33; road open again Day 1 05:01:01; arrived Day 1 05:01:52 |
| PASS | A second at a time or one jump per stage: the same world (serious injury, 12 days) | 9ab4356f71e2046c / 9ab4356f71e2046c |
| PASS | Saved and loaded while the ambulance is on its way and again in hospital: the same world | 9ab4356f71e2046c / 9ab4356f71e2046c |
| PASS | Harm off: the same contact is recorded as at G1, and nothing more happens | 1 contact(s), 0 case(s), no emergency record in the save |
| PASS | The odds of serious injury and of death follow the published curves (Tefft 2011, AAA Foundation) | serious 16 mph 9%, serious 23 mph 24%, serious 31 mph 49%, serious 39 mph 74%, serious 46 mph 89%, killed 23 mph 9%, killed 32 mph 24%, killed 42 mph 49%, killed 50 mph 75%, killed 58 mph 89% (at most 4 per thousand off) |
| PASS | Age raises the odds: hit at 25 mph at 70 is like 35 mph at 30 | 70 at 25 mph: serious 62%, killed 32%; 30 at 35 mph: serious 62%, killed 32% |
| PASS | Each impact's outcome is drawn once from its own stream, and over many impacts matches the odds | 4000 impacts at 30 mph, aged 62: serious or worse 70% (odds 71%), killed 40% (odds 39%) |
| PASS | Nothing duplicated and nobody lost: every check holds in every scenario, every step | 10 runs; invariants (people, vehicles, dogs, cases, care) checked every watched second and every minute after |

## Odds by impact speed (per cent)

| Impact speed | Serious or worse, age 30 | Killed, age 30 | Serious or worse, age 70 | Killed, age 70 |
|---|---|---|---|---|
| 10 mph | 4 | 0 | 18 | 7 |
| 15 mph | 9 | 3 | 30 | 13 |
| 20 mph | 18 | 7 | 46 | 21 |
| 25 mph | 31 | 13 | 62 | 32 |
| 30 mph | 46 | 21 | 76 | 44 |
| 35 mph | 62 | 32 | 87 | 59 |
| 40 mph | 76 | 44 | 92 | 74 |
| 45 mph | 87 | 59 | 95 | 84 |
| 50 mph | 92 | 75 | 99 | 91 |

## What happened in each scenario

### Minor injury

Robin steps out with no time to stop and is hurt, not badly; a neighbour drives home from the towns 5 minutes later, the other way along the street.

```
CASE-0000 04:30 Jo Driver's car on Road 1: Robin North 2 (minor injury); Ambulance 1 after 16 min; cleared 05:08
  Day 1 04:30:34 Jo Driver's car stopped after the collision
  Day 1 04:30:34 Robin North 2 hit by Jo Driver's car at 29 mph: minor injury
  Day 1 04:31:33 999 call by Jo Driver, asking for an ambulance
  Day 1 04:31:33 Ambulance 1 sent from the towns
  Day 1 04:48:24 Ambulance 1 arrived, 16 min after the call
  Day 1 05:08:24 Ambulance 1's crew treated Robin North 2 at the scene; they went on their way
  Day 1 05:08:24 scene cleared; Jo Driver's car drove on, and 1 vehicle held behind the scene
```

### Serious injury

The same step-out and a serious injury: ambulance and police, hospital, home again.

```
CASE-0000 04:30 Jo Driver's car on Road 1: Robin North 2 (serious injury); Ambulance 1 after 16 min, Police car after 15 min; cleared 05:32; police: no further action
  Day 1 04:30:34 Jo Driver's car stopped after the collision
  Day 1 04:30:34 Robin North 2 hit by Jo Driver's car at 29 mph: serious injury
  Day 1 04:31:33 999 call by Jo Driver, asking for an ambulance and the police
  Day 1 04:31:33 Ambulance 1 sent from the towns
  Day 1 04:31:33 Police car sent from the towns
  Day 1 04:47:24 Police car arrived, 15 min after the call
  Day 1 04:48:24 Ambulance 1 arrived, 16 min after the call
  Day 1 05:13:24 Ambulance 1 took Robin North 2 to hospital in the towns
  Day 1 05:27:16 Robin North 2 admitted to hospital until Day 11 10:00
  Day 1 05:32:24 the police found: Robin North 2 stepped into the road without looking 7 m ahead; Jo Driver was within the limit (29 mph) and needed 26 m to stop: it could not be avoided
  Day 1 05:32:24 no further action against Jo Driver
  Day 1 05:32:24 the police finished at the scene
  Day 1 05:32:24 scene cleared; Jo Driver's car drove on
  Day 11 10:00:00 Robin North 2 is ready to come home
  Day 11 10:00:00 Ambulance 1 collecting Robin North 2 to bring them home
  Day 11 10:45:50 Robin North 2 brought home
```

### Killed

A parent steps out with no time to stop and is killed.

```
CASE-0000 04:30 Jo Driver's car on Road 1: Sam Fairley (killed); Ambulance 1 after 16 min, Police car after 15 min; cleared 06:17; police: no further action
  Day 1 04:30:45 Jo Driver's car stopped after the collision
  Day 1 04:30:45 Sam Fairley hit by Jo Driver's car at 29 mph: killed
  Day 1 04:31:44 999 call by Jo Driver, asking for an ambulance and the police
  Day 1 04:31:44 Ambulance 1 sent from the towns
  Day 1 04:31:44 Police car sent from the towns
  Day 1 04:47:25 Police car arrived, 15 min after the call
  Day 1 04:48:24 Ambulance 1 arrived, 16 min after the call
  Day 1 04:58:24 Ambulance 1's crew confirmed that Sam Fairley had died
  Day 1 06:17:25 the police found: Sam Fairley stepped into the road without looking 4 m ahead; Jo Driver was within the limit (29 mph) and needed 26 m to stop: it could not be avoided
  Day 1 06:17:25 no further action against Jo Driver
  Day 1 06:17:25 the police finished at the scene
  Day 1 06:17:25 scene cleared; Jo Driver's car drove on
```

### Dog hurt

A dog gets out of its garden as the car arrives and is badly hurt.

```
CASE-0000 04:30 Jo Driver's car on Road 1: Nell the dog (serious injury); Animal rescue van after 30 min; cleared 05:12
  Day 1 04:30:40 Jo Driver's car stopped after the collision
  Day 1 04:30:40 Nell the dog hit by Jo Driver's car at 29 mph: serious injury
  Day 1 04:31:39 999 call by Jo Driver, asking for the animal rescue van
  Day 1 04:31:39 Animal rescue van sent from the towns
  Day 1 05:02:24 Animal rescue van arrived, 30 min after the call
  Day 1 05:12:24 Animal rescue van collected Nell the dog to the vet in the towns
  Day 1 05:12:24 scene cleared; Jo Driver's car drove on
  Day 1 05:33:09 Nell the dog admitted to the vet until Day 4 10:00
  Day 4 10:00:00 Nell the dog is ready to come home
  Day 4 10:00:00 Animal rescue van collecting Nell the dog to bring them home
  Day 4 10:45:44 Nell the dog brought home
```

### Dog killed

The same, and the dog is killed.

```
CASE-0000 04:30 Jo Driver's car on Road 1: Nell the dog (killed); Police car after 15 min; cleared 05:17; police: no further action
  Day 1 04:30:40 Jo Driver's car stopped after the collision
  Day 1 04:30:40 Nell the dog hit by Jo Driver's car at 29 mph: killed
  Day 1 04:31:39 999 call by Jo Driver, asking for the police
  Day 1 04:31:39 Police car sent from the towns
  Day 1 04:47:24 Police car arrived, 15 min after the call
  Day 1 05:17:24 the police found: Nell the dog got out into the road 9 m ahead; Jo Driver was within the limit (29 mph) and needed 26 m to stop: it could not be avoided
  Day 1 05:17:24 no further action against Jo Driver
  Day 1 05:17:24 the police finished at the scene
  Day 1 05:17:24 scene cleared; Jo Driver's car drove on
```

### Three hurt at once

The family of three step out together and all three are badly hurt; the county has two ambulances.

```
CASE-0000 04:30 Jo Driver's car on Road 1: Sam Fairley (serious injury), Alex Fairley (serious injury), Poppy Fairley (serious injury); Ambulance 1 after 16 min, Ambulance 2 after 16 min, Ambulance 3 (next county) after 38 min, Police car after 15 min; cleared 05:35; police: no further action
  Day 1 04:30:45 Jo Driver's car stopped after the collision
  Day 1 04:30:45 Sam Fairley hit by Jo Driver's car at 29 mph: serious injury
  Day 1 04:30:45 Alex Fairley hit by Jo Driver's car at 29 mph: serious injury
  Day 1 04:30:45 Poppy Fairley hit by Jo Driver's car at 29 mph: serious injury
  Day 1 04:31:44 999 call by Jo Driver, asking for 3 ambulances and the police
  Day 1 04:31:44 Ambulance 1 sent from the towns
  Day 1 04:31:44 Ambulance 2 sent from the towns
  Day 1 04:31:44 an ambulance must wait: both in the county are busy (Ambulance 1 getting ready to go out (a call to CASE-0000); Ambulance 2 getting ready to go out (a call to CASE-0000)); the next county is asked at Day 1 04:41 if none is free
  Day 1 04:31:44 Police car sent from the towns
  Day 1 04:41:44 no ambulance free in the county: the next county asked for help
  Day 1 04:41:44 Ambulance 3 (next county) sent from the next county
  Day 1 04:47:25 Police car arrived, 15 min after the call
  Day 1 04:48:23 Ambulance 2 arrived, 16 min after the call
  Day 1 04:48:24 Ambulance 1 arrived, 16 min after the call
  Day 1 05:10:23 Ambulance 3 (next county) arrived, 38 min after the call
  Day 1 05:13:23 Ambulance 2 took Alex Fairley to hospital in the towns
  Day 1 05:13:24 Ambulance 1 took Sam Fairley to hospital in the towns
  Day 1 05:27:06 Alex Fairley admitted to hospital until Day 7 10:00
  Day 1 05:27:06 Sam Fairley admitted to hospital until Day 11 10:00
  Day 1 05:32:25 the police stay with Poppy Fairley until an ambulance comes
  Day 1 05:35:23 Ambulance 3 (next county) took Poppy Fairley to hospital in the towns
  Day 1 05:35:25 the police found: Poppy Fairley stepped into the road without looking 3 m ahead; Jo Driver was within the limit (29 mph) and needed 26 m to stop: it could not be avoided
  Day 1 05:35:25 no further action against Jo Driver
  Day 1 05:35:25 the police finished at the scene
  Day 1 05:35:25 scene cleared; Jo Driver's car drove on
  Day 1 05:49:07 Poppy Fairley admitted to hospital until Day 5 10:00
  Day 5 10:00:00 Poppy Fairley is ready to come home
  Day 5 10:00:00 Ambulance 1 collecting Poppy Fairley to bring them home
  Day 5 10:45:39 Poppy Fairley brought home
  Day 7 10:00:00 Alex Fairley is ready to come home
  Day 7 10:00:00 Ambulance 1 collecting Alex Fairley to bring them home
  Day 7 10:45:39 Alex Fairley brought home
  Day 11 10:00:00 Sam Fairley is ready to come home
  Day 11 10:00:00 Ambulance 1 collecting Sam Fairley to bring them home
  Day 11 10:45:39 Sam Fairley brought home
```

### Road closed

A minor injury, and the main street between the scene and the county road is closed for works just after.

```
CASE-0000 04:30 Jo Driver's car on Road 1: Robin North 2 (minor injury); Ambulance 1 after 30 min; cleared 05:21
  Day 1 04:30:34 Jo Driver's car stopped after the collision
  Day 1 04:30:34 Robin North 2 hit by Jo Driver's car at 29 mph: minor injury
  Day 1 04:31:33 999 call by Jo Driver, asking for an ambulance
  Day 1 04:31:33 Ambulance 1 sent from the towns
  Day 1 04:47:33 Ambulance 1 held at the boundary: there is no open road to the scene from the county road
  Day 1 05:01:52 Ambulance 1 arrived, 30 min after the call
  Day 1 05:21:52 Ambulance 1's crew treated Robin North 2 at the scene; they went on their way
  Day 1 05:21:52 scene cleared; Jo Driver's car drove on
```
