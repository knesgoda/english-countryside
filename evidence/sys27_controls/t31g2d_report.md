# T-31 G2 part 4: traffic controls as evidence

- Fixture: the T-30 busy crossroads with people on foot (t30-junction-controls), every arm with homes, and a back lane
- Seed: 0xEC0000300001
- Build: ec_headless 0.1.0 (11e53c0, release, linux x86_64)
- Wall time: 7.82s
- Outcomes are scripted per scenario (fixture hook); a driver who goes through a red light, a zebra or someone crossing is at fault on that alone

The T-30 busy crossroads with people on foot (196 drivers, 24 walking through the junction from Day 1 03:57:52), harm on. In each scenario one driver ignores the controls on their drive; the driver is the first in the timetable whose drive, that way, ends in hitting someone on a crossing after going through that kind of control. Harm is scripted (each scenario says how badly). A collision follows from a breach if it is within 20 s of it and the person hit was on, or stepping onto, that crossing then.

**8/8 checks pass**

| Result | Check | Detail |
|---|---|---|
| PASS | Through a red light: the driver went through a red light and hits someone there; the police find the red light and the outcome is "causing death by dangerous driving" | Alex Dunmore 76 set off Day 1 04:04:08; went through a red light at JCT-0000 from Road 4 from the north at Day 1 04:04:42 (2 on foot there); hit Robin Walker 11; the police: RedLight, arrested, Alex Dunmore 76 went through a red light at JCT-0000 from Road 4 from the north and hit Robin Walker 11, who was crossing (signal, signal): the car should have stopped at the line; car seized: yes; scene cleared: yes; invariants: none |
| PASS | Through the crossing lights: the driver went through the pedestrian crossing lights on red and hits someone there; the police find the red light and the outcome is "causing serious injury by dangerous driving" | Alex Ellery 5 set off Day 1 04:02:19 (3 s later than the timetable); went through the pedestrian crossing lights on red at JCT-0000 from Road 2 from the west at Day 1 04:02:53 (3 on foot there); hit Robin Walker 10; the police: RedLight, reported for an offence, Alex Ellery 5 went through the pedestrian crossing lights on red at JCT-0000 from Road 2 from the west and hit Robin Walker 10, who was crossing (signal, signal): the car should have stopped at the line; car seized: no; scene cleared: yes; invariants: none |
| PASS | Over a zebra: the driver did not stop for someone at the zebra and hits someone there; the police find the zebra and the outcome is "causing serious injury by careless driving" | Alex Lacey 12 set off Day 1 04:05:49; did not stop for someone at the zebra at JCT-0000 from Road 2 from the west at Day 1 04:06:25 (2 on foot there); hit Robin Walker 20; the police: Zebra, reported for an offence, Alex Lacey 12 did not stop for Robin Walker 20 at the zebra at JCT-0000 from Road 2 from the west: people on a zebra, or stepping onto it, have priority; car seized: no; scene cleared: yes; invariants: none |
| PASS | Past someone crossing: the driver did not give way to someone crossing and hits someone there; the police find the crossing and the outcome is "causing serious injury by careless driving" | Sam Ingram 9 set off Day 1 04:04:06; did not give way to someone crossing at JCT-0000 from Road 2 from the west at Day 1 04:04:41 (2 on foot there); hit Robin Walker 11; the police: Crossing, reported for an offence, Sam Ingram 9 drove on at JCT-0000 from Road 2 from the west while Robin Walker 11 was crossing (unmarked, unmarked): people already crossing have priority (and turning traffic gives way to them, Highway Code rule H2); car seized: no; scene cleared: yes; invariants: none |
| PASS | The same driver obeying: waits at the line, nobody is hurt, and they get where they were going | Alex Dunmore 76 waited for: waiting at the lights (red); collisions: 0; arrived: yes; invariants: none |
| PASS | Through a red light: the same result a second at a time, in jumps, and through saves just as the driver goes through and while the police are at the scene | a787ba56f68083aa / a787ba56f68083aa / a787ba56f68083aa (saved at Day 1 04:04:42, Day 1 04:04:43, Day 1 05:41:14 and Day 1 05:52:14) |
| PASS | Through a red light with nobody crossing: it is recorded, nobody is hurt and there is no case | Sam Ashby 1: 1 breach(es) (went through a red light at JCT-0000 from Road 2 from the west at Day 1 04:00:34); collisions 0; cases 0; panel: Drivers ignored the controls: 1 red light; 0 collisions followed |
| PASS | No broken invariant in any run (people on a crossing with a vehicle over it only on a recorded breach) | none |

## What happened in each scenario

### Through a red light

traffic lights with a green-man stage; the driver goes on at red while people cross on the green man, and someone is killed.

```
CASE-0000 04:04 Alex Dunmore 76's car on Road 1, at JCT-0000: Robin Walker 11 (killed); Ambulance 1 after 16 min, Police car after 15 min, Recovery truck after 35 min; cleared 06:46; 139 drivers went round (62.0 km further between them); police: arrested
  Day 1 04:04:43 Alex Dunmore 76's car stopped after the collision
  Day 1 04:04:43 traffic going another way round by Road 3
  Day 1 04:04:43 Robin Walker 11 hit by Alex Dunmore 76's car at 29 mph: killed
  Day 1 04:05:42 999 call by Alex Dunmore 76, asking for an ambulance and the police
  Day 1 04:05:42 Ambulance 1 sent from the towns
  Day 1 04:05:42 Police car sent from the towns
  Day 1 04:21:14 Police car arrived, 15 min after the call
  Day 1 04:22:14 Ambulance 1 arrived, 16 min after the call
  Day 1 04:32:14 Ambulance 1's crew confirmed that Robin Walker 11 had died
  Day 1 05:51:14 the police found: Alex Dunmore 76 went through a red light at JCT-0000 from Road 4 from the north and hit Robin Walker 11, who was crossing (signal, signal): the car should have stopped at the line
  Day 1 05:51:14 Alex Dunmore 76's car seized for examination; the recovery truck called
  Day 1 05:51:14 Alex Dunmore 76 arrested on suspicion of causing death by dangerous driving; taken in the Police car to custody in the towns
  Day 1 05:51:14 Recovery truck sent from the towns
  Day 1 05:51:14 the police finished at the scene
  Day 1 06:11:47 Alex Dunmore 76 in police custody until Day 2 03:11
  Day 1 06:26:46 Recovery truck arrived, 35 min after the police called it
  Day 1 06:46:46 Recovery truck loaded the car and is taking it to the police compound
  Day 1 06:46:46 scene cleared; Alex Dunmore 76's car was taken away, and 3 vehicles held behind the scene
  Day 1 07:07:20 the car is in the police compound until Day 11 10:00
```

### Through the crossing lights

pedestrian lights on every arm; the driver goes on while they show red to traffic, and someone crossing is badly hurt.

```
CASE-0000 04:02 Alex Ellery 5's car on Road 1, at JCT-0000: Robin Walker 10 (serious injury); Ambulance 1 after 16 min, Police car after 15 min, Animal rescue van after 30 min; cleared 05:04; 162 drivers went round (72.6 km further between them); police: reported for an offence
  Day 1 04:02:54 Alex Ellery 5's car stopped after the collision
  Day 1 04:02:54 traffic going another way round by Road 3
  Day 1 04:02:54 Robin Walker 10 hit by Alex Ellery 5's car at 29 mph: serious injury
  Day 1 04:03:53 999 call by Alex Ellery 5, asking for an ambulance, the police and the animal rescue van
  Day 1 04:03:53 Ambulance 1 sent from the towns
  Day 1 04:03:53 Police car sent from the towns
  Day 1 04:03:53 Animal rescue van sent from the towns
  Day 1 04:19:25 Police car arrived, 15 min after the call
  Day 1 04:20:25 Ambulance 1 arrived, 16 min after the call
  Day 1 04:34:24 Animal rescue van arrived, 30 min after the call
  Day 1 04:44:24 Animal rescue van collected Patch the dog to take home
  Day 1 04:45:25 Ambulance 1 took Robin Walker 10 to hospital in the towns
  Day 1 04:49:40 Patch the dog brought home
  Day 1 04:58:58 Robin Walker 10 admitted to hospital until Day 7 10:00
  Day 1 05:04:25 the police found: Alex Ellery 5 went through the pedestrian crossing lights on red at JCT-0000 from Road 2 from the west and hit Robin Walker 10, who was crossing (signal, signal): the car should have stopped at the line
  Day 1 05:04:25 Alex Ellery 5 reported for causing serious injury by dangerous driving
  Day 1 05:04:25 the police finished at the scene
  Day 1 05:04:25 scene cleared; Alex Ellery 5's car drove on, and 2 vehicles held behind the scene
```

### Over a zebra

a zebra on every arm; the driver does not stop for someone on it, who is badly hurt.

```
CASE-0000 04:06 Alex Lacey 12's car on Road 1, at JCT-0000: Robin Walker 20 (serious injury); Ambulance 1 after 16 min, Police car after 15 min; cleared 05:07; 114 drivers went round (50.5 km further between them); police: reported for an offence
  Day 1 04:06:26 Alex Lacey 12's car stopped after the collision
  Day 1 04:06:26 traffic going another way round by Road 3
  Day 1 04:06:26 Robin Walker 20 hit by Alex Lacey 12's car at 29 mph: serious injury
  Day 1 04:07:25 999 call by Alex Lacey 12, asking for an ambulance and the police
  Day 1 04:07:25 Ambulance 1 sent from the towns
  Day 1 04:07:25 Police car sent from the towns
  Day 1 04:22:57 Police car arrived, 15 min after the call
  Day 1 04:23:57 Ambulance 1 arrived, 16 min after the call
  Day 1 04:48:57 Ambulance 1 took Robin Walker 20 to hospital in the towns
  Day 1 05:02:30 Robin Walker 20 admitted to hospital until Day 7 10:00
  Day 1 05:07:57 the police found: Alex Lacey 12 did not stop for Robin Walker 20 at the zebra at JCT-0000 from Road 2 from the west: people on a zebra, or stepping onto it, have priority
  Day 1 05:07:57 Alex Lacey 12 reported for causing serious injury by careless driving
  Day 1 05:07:57 the police finished at the scene
  Day 1 05:07:57 scene cleared; Alex Lacey 12's car drove on, and 2 vehicles held behind the scene
```

### Past someone crossing

unmarked crossings; the driver does not give way to someone already crossing, who is badly hurt.

```
CASE-0000 04:04 Sam Ingram 9's car on Road 2, at JCT-0000: Robin Walker 11 (serious injury); Ambulance 1 after 16 min, Police car after 15 min; cleared 05:06; 137 drivers went round (61.0 km further between them); police: reported for an offence
  Day 1 04:04:42 Sam Ingram 9's car stopped after the collision
  Day 1 04:04:42 traffic going another way round by Road 3
  Day 1 04:04:42 Robin Walker 11 hit by Sam Ingram 9's car at 29 mph: serious injury
  Day 1 04:05:41 999 call by Sam Ingram 9, asking for an ambulance and the police
  Day 1 04:05:41 Ambulance 1 sent from the towns
  Day 1 04:05:41 Police car sent from the towns
  Day 1 04:21:13 Police car arrived, 15 min after the call
  Day 1 04:22:13 Ambulance 1 arrived, 16 min after the call
  Day 1 04:47:13 Ambulance 1 took Robin Walker 11 to hospital in the towns
  Day 1 05:00:46 Robin Walker 11 admitted to hospital until Day 7 10:00
  Day 1 05:06:13 the police found: Sam Ingram 9 drove on at JCT-0000 from Road 2 from the west while Robin Walker 11 was crossing (unmarked, unmarked): people already crossing have priority (and turning traffic gives way to them, Highway Code rule H2)
  Day 1 05:06:13 Sam Ingram 9 reported for causing serious injury by careless driving
  Day 1 05:06:13 the police finished at the scene
  Day 1 05:06:13 scene cleared; Sam Ingram 9's car drove on, and 3 vehicles held behind the scene
```
