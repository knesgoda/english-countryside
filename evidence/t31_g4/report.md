# T-31 at G4: the collision scene, drawn as the case goes

Build ec_headless 0.1.0 (6f9cfc2, release, linux x86_64); seed 0xec0000310001; 750.17ms. `cargo run --release -p ec_headless -- t31g4`. The G2 street's collisions run a second at a time; at every second the scene as drawn (`ec_placeholder_view::scene`, and the frame's people, dogs and emergency vehicles) is checked against the case record. Non-graphic: people sit, lie, kneel, go onto the stretcher or are covered; no injury is drawn.

**19 of 19 checks pass.**

- **PASS** Minor injury: drawn from the moment of impact as the case goes (Robin steps out with no time to stop and is hurt, not badly): sitting up; the scene cleared Day 1 05:08:24; afterwards: Indoors; 2873 seconds watched
- **PASS** Serious injury: drawn from the moment of impact as the case goes (The same step-out and a serious injury): lying where they fell, then on the stretcher; the scene cleared Day 1 05:32:24; afterwards: Away; 4313 seconds watched
- **PASS** Killed: drawn from the moment of impact as the case goes (A parent steps out with no time to stop and is killed): lying where they fell, then covered; the scene cleared Day 1 06:17:25; afterwards: Gone; 7003 seconds watched
- **PASS** Three hurt at once: drawn from the moment of impact as the case goes (The family of three step out together and all three are badly hurt; the county has two ambulances): lying where they fell, then on the stretcher; the scene cleared Day 1 05:35:25; afterwards: Away; 4483 seconds watched
- **PASS** Dog hurt: drawn from the moment of impact as the case goes (A dog gets out of its garden as the car arrives and is badly hurt): lying where they fell; the scene cleared Day 1 05:12:24; afterwards: at the vet; 3106 seconds watched
- **PASS** Dog killed: drawn from the moment of impact as the case goes (The same, and the dog is killed): lying where they fell, then covered; the scene cleared Day 1 05:17:24; afterwards: gone; 3406 seconds watched
- **PASS** Harm off: drawn from the moment of impact as the case goes (The minor-injury step-out with harm off): nothing drawn; the scene cleared never; afterwards: Indoors; 1800 seconds watched
- **PASS** At every second: everyone at the scene drawn once, in one place near where they stopped, clear of the vehicle and of each other, and no one else: 26984 seconds checked across the seven scenes
- **PASS** At every second: each drawn as their state says: 26984 seconds checked across the seven scenes
- **PASS** At every second: nobody hurt also drawn standing or walking: 26984 seconds checked across the seven scenes
- **PASS** At every second: crews out only while at work, beside who they see to: 26984 seconds checked across the seven scenes
- **PASS** At every second: tape only while the police are there, across the road at the cordon: 26984 seconds checked across the seven scenes
- **PASS** At every second: lights and doors as each vehicle's stage says: 26984 seconds checked across the seven scenes
- **PASS** At every second: drawing changes nothing: 26984 seconds checked across the seven scenes
- **PASS** At every second: nothing left once a scene is cleared: 26984 seconds checked across the seven scenes
- **PASS** Paramedics, police and the animal rescue crew are seen out at work; the tape and open ambulance doors are seen: roles seen [Paramedic, Officer, AnimalRescue]; seconds with tape 12780; seconds with doors open 6119
- **PASS** Saved and reopened at every change of the scene, it is drawn the same: 25 reopenings, 0 drawn differently
- **PASS** Drawing every second changes nothing: the same world as when nothing is drawn: killed scene drawn every second 4b218319e35bff85, not drawn 4b218319e35bff85; the hash also checked before and after drawing 445 times
- **PASS** Recovery: the minor injury gets up when the crew are done and goes on; the serious one leaves in the ambulance; the killed are not drawn again: minor: up and on at Day 1 05:08:25 (20:01 after the ambulance pulled up), then Indoors; serious: Away; killed: Gone; dog hurt: at the vet; dog killed: gone

## Each scene as drawn

### Minor injury

Robin steps out with no time to stop and is hurt, not badly.

- Day 1 04:30:34 Robin North 2 sitting up
- Day 1 05:08:25 Robin North 2 no longer at the scene

### Serious injury

The same step-out and a serious injury.

- Day 1 04:30:34 Robin North 2 lying where they fell
- Day 1 05:00:54 Robin North 2 on the stretcher
- Day 1 05:13:25 Robin North 2 no longer at the scene

### Killed

A parent steps out with no time to stop and is killed.

- Day 1 04:30:45 Sam Fairley lying where they fell
- Day 1 04:58:24 Sam Fairley covered
- Day 1 06:17:26 Sam Fairley no longer at the scene

### Three hurt at once

The family of three step out together and all three are badly hurt; the county has two ambulances.

- Day 1 04:30:45 Sam Fairley lying where they fell
- Day 1 04:30:45 Alex Fairley lying where they fell
- Day 1 04:30:45 Poppy Fairley lying where they fell
- Day 1 05:00:53 Alex Fairley on the stretcher
- Day 1 05:00:54 Sam Fairley on the stretcher
- Day 1 05:13:24 Alex Fairley no longer at the scene
- Day 1 05:13:25 Sam Fairley no longer at the scene
- Day 1 05:22:53 Poppy Fairley on the stretcher
- Day 1 05:35:24 Poppy Fairley no longer at the scene

### Dog hurt

A dog gets out of its garden as the car arrives and is badly hurt.

- Day 1 04:30:40 Nell the dog lying where they fell
- Day 1 05:12:25 Nell the dog no longer at the scene

### Dog killed

The same, and the dog is killed.

- Day 1 04:30:40 Nell the dog lying where they fell
- Day 1 04:47:25 Nell the dog covered
- Day 1 05:17:25 Nell the dog no longer at the scene

### Harm off

The minor-injury step-out with harm off.

- Nothing drawn at any second.

## Saves for pictures

Open one with `EC_LOAD=<save> EC_PAUSED=1 EC_CAM=x,y,dist cargo run --release -p ec_game -- --blank` (the scene's place below; Ctrl+F6 for the gentle look).

- `t31g4_minor_down.ecsave` at Day 1 04:30:34, the scene at (-240.0, 2.6) m
- `t31g4_minor_crew.ecsave` at Day 1 04:48:25, the scene at (-240.0, 2.6) m
- `t31g4_serious_down.ecsave` at Day 1 04:30:34, the scene at (-240.0, 2.6) m
- `t31g4_serious_crew.ecsave` at Day 1 04:48:25, the scene at (-240.0, 2.6) m
- `t31g4_serious_stretcher.ecsave` at Day 1 05:00:54, the scene at (-240.0, 2.6) m
- `t31g4_killed_down.ecsave` at Day 1 04:30:45, the scene at (-100.0, 2.8) m
- `t31g4_killed_crew.ecsave` at Day 1 04:48:25, the scene at (-100.0, 2.8) m
- `t31g4_killed_covered.ecsave` at Day 1 04:58:24, the scene at (-100.0, 2.8) m
- `t31g4_three_down.ecsave` at Day 1 04:30:45, the scene at (-100.0, 2.8) m
- `t31g4_three_crew.ecsave` at Day 1 04:48:25, the scene at (-100.0, 2.8) m
- `t31g4_three_stretcher.ecsave` at Day 1 05:00:54, the scene at (-100.0, 2.8) m
- `t31g4_dog_hurt_down.ecsave` at Day 1 04:30:40, the scene at (-160.0, 2.0) m
- `t31g4_dog_hurt_crew.ecsave` at Day 1 05:02:25, the scene at (-160.0, 2.0) m
- `t31g4_dog_killed_down.ecsave` at Day 1 04:30:40, the scene at (-160.0, 2.0) m
- `t31g4_dog_killed_covered.ecsave` at Day 1 04:47:25, the scene at (-160.0, 2.0) m
