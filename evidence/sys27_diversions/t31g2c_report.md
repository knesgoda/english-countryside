# T-31 G2 part 3: a blocked road and busy services

- Fixture: the T-31 street (t31-vehicle-contact), with a family of three, a neighbour's car and a section of road that can be closed
- Seed: 0xEC0000310001
- Build: ec_headless 0.1.0 (63aa00b, release, linux x86_64)
- Wall time: 766.09ms
- Outcomes are scripted per scenario (fixture hook); drivers go round a scene when they can; the next county helps when the county cannot

The street of parts 1 and 2 with a back lane (Road 9) from -265 m up behind the north row to -90 m. Robin steps out at -240 m at Day 1 04:30:31; the neighbour's home is at -250 m, west of the scene, and they come home from the towns along the street from the east (a 20 min drive on the county road). Help from the next county: asked after 10 min with every county vehicle busy; 25 min on blue lights to the village; 30 min back afterwards.

**10/10 checks pass**

| Result | Check | Detail |
|---|---|---|
| PASS | A way round: a driver setting off for home while the scene is open plans round it by the back lane, never stops in the street, and is home before the scene is cleared | home at Day 1 04:57:01 (scene cleared Day 1 05:32:24); by the lane: yes; stood still 0 s; 1 driver(s) went round, 110 m further |
| PASS | The ambulance and the police are not sent round: they come along the street to the scene as before | after the call: Ambulance 1 16:51, Police car 15:51; part 1 (no lane): 16:51, 15:51 |
| PASS | No way round (the back lane closed for works): the driver waits behind the cordon and goes home once the scene is cleared | waited 2162 s with its front 29 m from the scene; home at Day 1 05:32:58 (scene cleared Day 1 05:32:24); going round saved 35 min |
| PASS | Set off before it happened: a driver already on the way is told and goes round | set off Day 1 04:30:00, Robin hit Day 1 04:30:33; by the lane: yes; stood still 0 s; home at Day 1 04:51:30 |
| PASS | The lane opens while a driver is on the street heading for the cordon: they turn off at the lane's junction and go round | at 257 m when the lane opened (Day 1 04:55:42); by the lane: yes; stood still 0 s; home at Day 1 04:57:01 |
| PASS | Every ambulance in the county busy: after 10 minutes the next county is asked and sends one, which gets there in well under the 87 minutes the third casualty waited before (Section 14) | asked Day 1 04:41:44; Ambulance 3 (next county) sent Day 1 04:41:44, there after 38:39 min |
| PASS | The next county's ambulance takes its patient to hospital and goes back to its own county; only the county's own ambulances bring people home | Ambulance 3 (next county): 1 job, at base in the next county three hours later: yes; brought home by Ambulance 1, Ambulance 1, Ambulance 1 |
| PASS | Two collisions and one police car: the second waits, says why, and after 10 minutes the next county's police car comes; both are investigated and cleared | second call Day 1 04:57:14; asked the next county Day 1 05:07:14; Police car 2 (next county) there after 37:45 min; 2 investigations decided; both scenes cleared: yes |
| PASS | A second at a time, one jump, or saved and loaded while a driver goes round and while the next county's ambulance is on its way: the same world | going round 6b27997fe416586f / 6b27997fe416586f / 6b27997fe416586f; help fb05bcc1bac41254 / fb05bcc1bac41254 |
| PASS | Nothing duplicated and nobody lost: people, cars, cases and every vehicle from the next county check out in every scenario, every step | every run; invariants checked every watched second and every minute after |

## What happened in each scenario

### A way round

Robin steps out and is badly hurt; the neighbour drives home from the towns 5 minutes later while the scene is open.

```
CASE-0000 04:30 Jo Driver's car on Road 1: Robin North 2 (serious injury); Ambulance 1 after 16 min, Police car after 15 min; cleared 05:32; 1 driver went round (0.1 km further between them); police: no further action
  Day 1 04:30:34 Jo Driver's car stopped after the collision
  Day 1 04:30:34 Robin North 2 hit by Jo Driver's car at 29 mph: serious injury
  Day 1 04:31:33 999 call by Jo Driver, asking for an ambulance and the police
  Day 1 04:31:33 Ambulance 1 sent from the towns
  Day 1 04:31:33 Police car sent from the towns
  Day 1 04:35:31 traffic going another way round by Road 10
  Day 1 04:47:24 Police car arrived, 15 min after the call
  Day 1 04:48:24 Ambulance 1 arrived, 16 min after the call
  Day 1 05:13:24 Ambulance 1 took Robin North 2 to hospital in the towns
  Day 1 05:27:16 Robin North 2 admitted to hospital until Day 11 10:00
  Day 1 05:32:24 the police found: Robin North 2 stepped into the road without looking 7 m ahead; Jo Driver was within the limit (29 mph) and needed 26 m to stop: it could not be avoided
  Day 1 05:32:24 no further action against Jo Driver
  Day 1 05:32:24 the police finished at the scene
  Day 1 05:32:24 scene cleared; Jo Driver's car drove on
```

### No way round

The same, but the back lane is closed for works when it happens: no way round.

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
  Day 1 05:32:24 scene cleared; Jo Driver's car drove on, and 1 vehicle held behind the scene
```

### Set off before it happened

The neighbour sets off home from the towns half a minute before Robin is hit, planning the usual way along the street.

```
CASE-0000 04:30 Jo Driver's car on Road 1: Robin North 2 (serious injury); Ambulance 1 after 16 min, Police car after 15 min; cleared 05:32; 1 driver went round (0.1 km further between them); police: no further action
  Day 1 04:30:34 Jo Driver's car stopped after the collision
  Day 1 04:30:34 traffic going another way round by Road 10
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
```

### The lane opens on the way

As 'A way round', but the back lane is closed for works until just after the neighbour comes onto the street.

```
CASE-0000 04:30 Jo Driver's car on Road 1: Robin North 2 (serious injury); Ambulance 1 after 16 min, Police car after 15 min; cleared 05:32; 1 driver went round (0.1 km further between them); police: no further action
  Day 1 04:30:34 Jo Driver's car stopped after the collision
  Day 1 04:30:34 Robin North 2 hit by Jo Driver's car at 29 mph: serious injury
  Day 1 04:31:33 999 call by Jo Driver, asking for an ambulance and the police
  Day 1 04:31:33 Ambulance 1 sent from the towns
  Day 1 04:31:33 Police car sent from the towns
  Day 1 04:47:24 Police car arrived, 15 min after the call
  Day 1 04:48:24 Ambulance 1 arrived, 16 min after the call
  Day 1 04:56:09 traffic going another way round by Road 10
  Day 1 05:13:24 Ambulance 1 took Robin North 2 to hospital in the towns
  Day 1 05:27:16 Robin North 2 admitted to hospital until Day 11 10:00
  Day 1 05:32:24 the police found: Robin North 2 stepped into the road without looking 7 m ahead; Jo Driver was within the limit (29 mph) and needed 26 m to stop: it could not be avoided
  Day 1 05:32:24 no further action against Jo Driver
  Day 1 05:32:24 the police finished at the scene
  Day 1 05:32:24 scene cleared; Jo Driver's car drove on
```

### An ambulance from the next county

The family of three step out together and are all badly hurt; the county has two ambulances.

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

### A police car from the next county

Robin is badly hurt; while the police car is busy with that, the neighbour comes home along the street and Kit steps out in front of them and is badly hurt too.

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
  Day 1 05:32:24 scene cleared; Jo Driver's car drove on, and 1 vehicle held behind the scene
CASE-0001 04:56 Robin North 1's car on Road 1: Kit South 10 (serious injury); Ambulance 2 after 16 min, Police car 2 (next county) after 37 min; cleared 06:19; police: no further action
  Day 1 04:56:15 Robin North 1's car stopped after the collision
  Day 1 04:56:15 Kit South 10 hit by Robin North 1's car at 29 mph: serious injury
  Day 1 04:57:14 999 call by Robin North 1, asking for an ambulance and the police
  Day 1 04:57:14 Ambulance 2 sent from the towns
  Day 1 04:57:14 the police must wait: the only one in the county is busy (Police car at the scene of CASE-0000); the next county is asked at Day 1 05:07 if none is free
  Day 1 05:07:14 no police car free in the county: the next county asked for help
  Day 1 05:07:14 Police car 2 (next county) sent from the next county
  Day 1 05:13:59 Ambulance 2 arrived, 16 min after the call
  Day 1 05:34:59 Police car 2 (next county) arrived, 37 min after the call
  Day 1 05:38:59 Ambulance 2 took Kit South 10 to hospital in the towns
  Day 1 05:52:44 Kit South 10 admitted to hospital until Day 5 10:00
  Day 1 06:19:59 the police found: Kit South 10 stepped into the road without looking 5 m ahead; Robin North 1 was within the limit (29 mph) and needed 26 m to stop: it could not be avoided
  Day 1 06:19:59 no further action against Robin North 1
  Day 1 06:19:59 the police finished at the scene
  Day 1 06:19:59 scene cleared; VEH-0001 drove on, and 1 vehicle held behind the scene
```
