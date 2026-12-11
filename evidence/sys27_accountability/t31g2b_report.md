# T-31 G2 part 2: who was at fault, arrest and the seized car

- Fixture: the T-31 street (t31-vehicle-contact), with a family of three, a neighbour's car and a section of road that can be closed
- Seed: 0xEC0000310001
- Build: ec_headless 0.1.0 (4251e7f, release, linux x86_64)
- Wall time: 1.03s
- Outcomes are scripted per scenario (fixture hook); the police decide from the evidence alone

Stopping distances (one second to react, then the hardest braking): 27 m at 30 mph, 26 m at the car's usual 29 mph, 51 m at 45 mph.

**14/14 checks pass**

| Result | Check | Detail |
|---|---|---|
| PASS | Unavoidable: someone killed stepping out too close to stop; the police take no further action and nobody is arrested | gap 7 m; Unavoidable, no further action: Robin North 2 stepped into the road without looking 7 m ahead; Jo Driver was within the limit (29 mph) and needed 26 m to stop: it could not be avoided |
| PASS | After no further action the driver drives on and the county keeps its four vehicles (no recovery truck) | drove on after the scene was cleared; 4 vehicles in the county |
| PASS | Too fast: from the limit the car would have stopped; the driver is arrested on suspicion of causing death | gap 46 m; Speed: arrested for causing death by dangerous driving. Jo Driver was driving at 45 mph in a 30 limit. Robin North 2 stepped into the road without looking 46 m ahead: at 30 mph the car would have stopped in 27 m; at 45 it needed 51 m |
| PASS | Arrested: the driver goes in the police car to custody in the towns, and is not at home or on the map | arrested Day 1 06:17:23; at Day 1 10:30:28: In police custody in the towns until Day 1 21:38 (arrested after a collision on Road 1) |
| PASS | Released under investigation after 8 to 20 hours in custody, brought home by the police, and home again | custody until Day 1 21:38:14 (about 15 h after the arrest); released Day 1 21:38:14; home Day 1 22:24:07 |
| PASS | The arrest changes the driver's day and is recorded: their plans are dropped, they know why, and their family is told | Jo's record: arrested: true; plans while in custody: 0; family told: nobody else in the household |
| PASS | The car is seized: it stays where it stopped, the road stays closed until the recovery truck has taken it, and the truck carries it to the police compound | seized Day 1 06:17:23; loaded Day 1 07:13:14; scene cleared Day 1 07:13:14 |
| PASS | While it is held nobody can drive it: home again the next morning, the driver has no car | at Day 2 08:00:00: Jo at home: true; the car: in the police compound until Day 10 10:00; a drive: refused (the car is not here) |
| PASS | The car comes home on the recovery truck after 7 to 14 days and can be driven again | in the compound until Day 10 10:00:00; home Day 10 10:45:53 |
| PASS | Not looking: the car did not brake with room to stop; the driver is reported for causing serious injury, not arrested, and drives on | gap 33 m; NotLooking: reported for an offence (causing serious injury by careless driving). Jo Driver did not brake for Robin North 2, who stepped into the road without looking 33 m ahead; the car could have stopped in 26 m |
| PASS | A dog killed by a car going too fast: the driver is reported for speeding, not arrested | gap 45 m; reported for an offence: speeding (45 mph in a 30 limit) |
| PASS | Too fast, but so close that even at the limit it could not have stopped: the speed did not cause the death, so no arrest; reported for speeding | gap 6 m; reported for an offence: speeding (45 mph in a 30 limit). Jo Driver was driving at 45 mph in a 30 limit, but Robin North 2 stepped into the road without looking 6 m ahead: even at 30 mph the car needed 27 m to stop, so the speed did not cause it |
| PASS | A second at a time, one jump per stage, or saved and loaded in custody, in the compound and on the truck: the same world | db27091f725fa4a2 / db27091f725fa4a2 / db27091f725fa4a2 |
| PASS | Nothing duplicated and nobody lost: people, cars, cases, custody and seizures check out in every scenario, every step | 8 runs; invariants (including every held car and every arrest) checked every watched second and every minute after |

## What happened in each scenario

### Killed, unavoidable

Robin steps out too close for the driver, at the usual speed and looking, to stop; Robin is killed.

```
CASE-0000 04:30 Jo Driver's car on Road 1: Robin North 2 (killed); Ambulance 1 after 16 min, Police car after 15 min; cleared 06:17; police: no further action
  Day 1 04:30:34 Jo Driver's car stopped after the collision
  Day 1 04:30:34 Robin North 2 hit by Jo Driver's car at 29 mph: killed
  Day 1 04:31:33 999 call by Jo Driver, asking for an ambulance and the police
  Day 1 04:31:33 Ambulance 1 sent from the towns
  Day 1 04:31:33 Police car sent from the towns
  Day 1 04:47:24 Police car arrived, 15 min after the call
  Day 1 04:48:24 Ambulance 1 arrived, 16 min after the call
  Day 1 04:58:24 Ambulance 1's crew confirmed that Robin North 2 had died
  Day 1 06:17:24 the police found: Robin North 2 stepped into the road without looking 7 m ahead; Jo Driver was within the limit (29 mph) and needed 26 m to stop: it could not be avoided
  Day 1 06:17:24 no further action against Jo Driver
  Day 1 06:17:24 the police finished at the scene
  Day 1 06:17:24 scene cleared; Jo Driver's car drove on
```

### Killed, too fast

The driver goes at 45 mph; Robin steps out where a car at 30 would have stopped; Robin is killed.

```
CASE-0000 04:30 Jo Driver's car on Road 1: Robin North 2 (killed); Ambulance 1 after 16 min, Police car after 15 min, Recovery truck after 35 min; cleared 07:13; police: arrested
  Day 1 04:30:33 Jo Driver's car stopped after the collision
  Day 1 04:30:33 Robin North 2 hit by Jo Driver's car at 23 mph: killed
  Day 1 04:31:32 999 call by Jo Driver, asking for an ambulance and the police
  Day 1 04:31:32 Ambulance 1 sent from the towns
  Day 1 04:31:32 Police car sent from the towns
  Day 1 04:47:23 Police car arrived, 15 min after the call
  Day 1 04:48:23 Ambulance 1 arrived, 16 min after the call
  Day 1 04:58:23 Ambulance 1's crew confirmed that Robin North 2 had died
  Day 1 06:17:23 the police found: Jo Driver was driving at 45 mph in a 30 limit. Robin North 2 stepped into the road without looking 46 m ahead: at 30 mph the car would have stopped in 27 m; at 45 it needed 51 m
  Day 1 06:17:23 Jo Driver's car seized for examination; the recovery truck called
  Day 1 06:17:23 Jo Driver arrested on suspicion of causing death by dangerous driving; taken in the Police car to custody in the towns
  Day 1 06:17:23 Recovery truck sent from the towns
  Day 1 06:17:23 the police finished at the scene
  Day 1 06:38:14 Jo Driver in police custody until Day 1 21:38
  Day 1 06:53:14 Recovery truck arrived, 35 min after the police called it
  Day 1 07:13:14 Recovery truck loaded the car and is taking it to the police compound
  Day 1 07:13:14 scene cleared; Jo Driver's car was taken away
  Day 1 07:34:05 the car is in the police compound until Day 10 10:00
  Day 1 21:38:14 Jo Driver released under investigation
  Day 1 21:38:14 Police car collecting Jo Driver to bring them home
  Day 1 22:24:07 Jo Driver brought home
  Day 10 10:00:00 Recovery truck bringing the car home from the police compound
  Day 10 10:45:53 the car was brought home
```

### Badly hurt, not looking

At the usual speed the driver is not looking and does not brake for Robin, who steps out with room to stop; Robin is badly hurt.

```
CASE-0000 04:30 Jo Driver's car on Road 1: Robin North 2 (serious injury); Ambulance 1 after 16 min, Police car after 15 min; cleared 05:32; police: reported for an offence
  Day 1 04:30:34 Jo Driver's car stopped after the collision
  Day 1 04:30:34 Robin North 2 hit by Jo Driver's car at 29 mph: serious injury
  Day 1 04:31:33 999 call by Jo Driver, asking for an ambulance and the police
  Day 1 04:31:33 Ambulance 1 sent from the towns
  Day 1 04:31:33 Police car sent from the towns
  Day 1 04:47:24 Police car arrived, 15 min after the call
  Day 1 04:48:24 Ambulance 1 arrived, 16 min after the call
  Day 1 05:13:24 Ambulance 1 took Robin North 2 to hospital in the towns
  Day 1 05:27:16 Robin North 2 admitted to hospital until Day 11 10:00
  Day 1 05:32:24 the police found: Jo Driver did not brake for Robin North 2, who stepped into the road without looking 33 m ahead; the car could have stopped in 26 m
  Day 1 05:32:24 Jo Driver reported for causing serious injury by careless driving
  Day 1 05:32:24 the police finished at the scene
  Day 1 05:32:24 scene cleared; Jo Driver's car drove on
```

### Dog killed, too fast

At 45 mph the car hits a dog that got out where a car at 30 would have stopped; the dog is killed.

```
CASE-0000 04:30 Jo Driver's car on Road 1: Nell the dog (killed); Police car after 15 min; cleared 05:17; police: reported for an offence
  Day 1 04:30:37 Jo Driver's car stopped after the collision
  Day 1 04:30:37 Nell the dog hit by Jo Driver's car at 23 mph: killed
  Day 1 04:31:36 999 call by Jo Driver, asking for the police
  Day 1 04:31:36 Police car sent from the towns
  Day 1 04:47:21 Police car arrived, 15 min after the call
  Day 1 05:17:21 the police found: Jo Driver was driving at 45 mph in a 30 limit. Nell the dog got out into the road 45 m ahead: at 30 mph the car would have stopped in 27 m; at 45 it needed 51 m
  Day 1 05:17:21 Jo Driver reported for speeding (45 mph in a 30 limit)
  Day 1 05:17:21 the police finished at the scene
  Day 1 05:17:21 scene cleared; Jo Driver's car drove on
```

### Killed, too fast but too close anyway

At 45 mph the car hits Robin, who steps out so close that even at 30 it could not have stopped; Robin is killed.

```
CASE-0000 04:30 Jo Driver's car on Road 1: Robin North 2 (killed); Ambulance 1 after 16 min, Police car after 15 min; cleared 06:17; police: reported for an offence
  Day 1 04:30:33 Jo Driver's car stopped after the collision
  Day 1 04:30:33 Robin North 2 hit by Jo Driver's car at 45 mph: killed
  Day 1 04:31:32 999 call by Jo Driver, asking for an ambulance and the police
  Day 1 04:31:32 Ambulance 1 sent from the towns
  Day 1 04:31:32 Police car sent from the towns
  Day 1 04:47:23 Police car arrived, 15 min after the call
  Day 1 04:48:23 Ambulance 1 arrived, 16 min after the call
  Day 1 04:58:23 Ambulance 1's crew confirmed that Robin North 2 had died
  Day 1 06:17:23 the police found: Jo Driver was driving at 45 mph in a 30 limit, but Robin North 2 stepped into the road without looking 6 m ahead: even at 30 mph the car needed 27 m to stop, so the speed did not cause it
  Day 1 06:17:23 Jo Driver reported for speeding (45 mph in a 30 limit)
  Day 1 06:17:23 the police finished at the scene
  Day 1 06:17:23 scene cleared; Jo Driver's car drove on
```
