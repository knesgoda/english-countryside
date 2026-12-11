# T-31 G1: people, dogs and vehicles in the same space (SYS-27 COL-01)

- Fixture: t31-vehicle-contact v1, seed 0xEC0000310001
- Build: ec_headless 0.1.0 (bcf9516, release, linux x86_64)
- Wall time: 165.84ms
- Checks: 12 of 12 pass

A village street with cottages on both sides, a road bridge over a footpath and a footbridge over the road, built from a blank map with player commands. At 04:00 a driver sets off from the west end, east along the street at 30 mph (13 m/s) and out to the towns; each scenario starts from the same world and makes one thing happen in front of the car with the contact test hooks.

| Result | Check | Detail |
|---|---|---|
| PASS | No time to stop: the contact is found, at the car's full speed, between two ticks | INC-0000 Day 1 04:00:33.526 Robin North 2 and VEH-0000 on Road 1: 29.2 mph between them (impact; injury outcome is decided at G2), stepped into the road without looking; the car at 29.0 mph; a check once a second would have missed it |
| PASS | Room to stop: the driver brakes, stops short, waits and drives on | braked 1 time(s), stopped short 1; arrived Day 1 04:21:40 against Day 1 04:21:24 with nobody in the road |
| PASS | Braking hard: the driver brakes and touches them, but slower than at full speed | INC-0000 Day 1 04:00:33.700 Robin North 2 and VEH-0000 on Road 1: 21.8 mph between them (impact; injury outcome is decided at G2), stepped into the road without looking; braking at up to 6.5 m/s² |
| PASS | Dog out of its garden: the contact with the dog is found | INC-0000 Day 1 04:00:39.679 Nell the dog and VEH-0000 on Road 1: 29.0 mph between them (impact; injury outcome is decided at G2), got out into the road |
| PASS | Harmless: walking into the side of a standing car is a contact, and harmless | INC-0000 Day 1 04:00:42.000 Kit South 2 and VEH-0000 on Road 1: 2.2 mph between them (harmless contact, unhurt), stepped into the road without looking |
| PASS | The other lane: a car in the far lane does not touch someone in the near lane | 4 close pairs checked, 0 contacts, 0 brakes |
| PASS | Under the road bridge: the same spot on the map at different heights is no contact | 1 time(s) the bodies overlapped on the map but were apart in height; 0 contacts |
| PASS | On the footbridge: the same spot on the map at different heights is no contact | 1 time(s) the bodies overlapped on the map but were apart in height; 0 contacts |
| PASS | Deterministic: the same scenario twice gives the same world | b44e672810ec870c / b44e672810ec870c |
| PASS | A save in the middle of the braking, loaded and run on, gives the same world | braking hard b44e672810ec870c / b44e672810ec870c; room to stop 5fa748fb7ad790f5 / 5fa748fb7ad790f5 |
| PASS | A tick at a time or one jump: the same contacts and the same world | b44e672810ec870c / b44e672810ec870c |
| PASS | Nobody and nothing disappears, and every check holds | people, dogs and the car all still there; invariants pass in every scenario |

## Scenarios

| Scenario | What happens | Contacts | Drivers braked | Stopped short | Close pairs checked | Apart in height |
|---|---|---|---|---|---|---|
| No time to stop | Someone steps out without looking just before the car arrives | 1 | 0 | 0 | 5 | 0 |
| Room to stop | The same, further ahead of the car: the driver brakes and stops short | 0 | 1 | 1 | 16 | 0 |
| Braking hard | In between: the driver brakes as hard as a car can and still touches them | 1 | 1 | 0 | 17 | 0 |
| Dog out of its garden | A dog runs out of its garden into the road as the car arrives | 1 | 0 | 0 | 4 | 0 |
| Harmless | While the car stands, someone from across the road walks into its side | 1 | 1 | 1 | 29 | 0 |
| The other lane | Someone steps into the near lane while the car passes in the far lane | 0 | 0 | 0 | 4 | 0 |
| Under the road bridge | Someone walks the footpath under the bridge as the car crosses it | 0 | 0 | 0 | 4 | 1 |
| On the footbridge | Someone crosses the footbridge as the car passes under it | 0 | 0 | 0 | 4 | 1 |

## Incidents

- No time to stop: INC-0000 Day 1 04:00:33.526 Robin North 2 and VEH-0000 on Road 1: 29.2 mph between them (impact; injury outcome is decided at G2), stepped into the road without looking
- Braking hard: INC-0000 Day 1 04:00:33.700 Robin North 2 and VEH-0000 on Road 1: 21.8 mph between them (impact; injury outcome is decided at G2), stepped into the road without looking
- Dog out of its garden: INC-0000 Day 1 04:00:39.679 Nell the dog and VEH-0000 on Road 1: 29.0 mph between them (impact; injury outcome is decided at G2), got out into the road
- Harmless: INC-0000 Day 1 04:00:42.000 Kit South 2 and VEH-0000 on Road 1: 2.2 mph between them (harmless contact, unhurt), stepped into the road without looking

## How the scenarios were set up

- No time to stop: the cottage at -240 m, stepping out at Day 1 04:00:31 (the car reaches their doorway at Day 1 04:00:34)
- Braking hard: stepping out 4 s before the car would reach the doorway; room to stop: 5 s before
- Under the bridge: setting off 37 s before the car reaches it; on the footbridge: 37 s before

## Not in this run (G2 and later)

- What a contact does to the person or dog (injury, a fall, getting up), and what happens next (ambulance, police, vet, the driver's accountability): G2. At G1 the incident is recorded with its speed and cause and nobody's state changes.
- Car parks, barriers and kerbside parking: no such places exist yet.
- Vehicles touching each other: vehicles queue behind each other and never overlap.
