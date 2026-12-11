# Section 15: who was at fault, arrest and the seized car (SYS-27 COL-04, T-31 G2 part 2)

Source: PRD v0.18 SYS-27 COL-04 (police and accountability), COL-03 (recovery resources), T-31 at G2
("fault-based arrest and unavoidable-crash no-arrest, household/driver changes"). Builds on Section 14
(cases, the county's vehicles, hospital and coming home).

Status: branch `sys27/accountability`, in review. Evidence: `evidence/sys27_accountability/t31g2b_report.md`
(14 of 14) and its saves, `evidence/sys27_accountability_recovery_truck.png`,
`evidence/sys27_accountability_custody.png`. Tests: `crates/sim/tests/police.rs` (3). Run it:
`cargo run --release -p ec_headless -- t31g2b`.

Not in this section (next): traffic rerouting round a scene, mutual aid from the next county, courts and
sentences (PRD: Next), the hidden exception the PRD keeps for later.

## Design

1. **Evidence is taken at the moment of impact**, for the vehicle and whoever it hit, and kept with the
   case: the vehicle's speed and the speed limit (30 mph on village streets); its speed at impact;
   whether the driver was braking; how far away the vehicle was when the person or dog left the
   pavement; how far it needs to stop from its own speed and from the limit (one second to react, then
   the hardest braking); what the person or dog was doing (stepped out without looking, got loose, on
   a crossing) and where.
2. **The police investigate every case they attend** (a serious or fatal injury to a person, or a dog
   killed). When they finish at the scene they decide, from the evidence alone:
   - **Speed**: more than 10% and 2 mph over the limit, and from the limit the vehicle would have
     stopped short.
   - **Not looking**: it did not brake, and from its own speed it could have stopped short.
   - **Speeding only**: over the limit, but so close that even from the limit it could not have
     stopped. The speed did not cause it.
   - **Unavoidable**: none of these. The person or dog came into the road too close to stop.

   Each impact is judged on its own evidence. A death or serious injury counts against the driver only
   if that impact was their fault: a dog hit when the car could have stopped, and a person killed in
   the same collision who stepped out too close to stop, is speeding (reported), not causing death. The
   case turns on a death the driver caused, else a serious injury they caused, else the worst finding.
3. **Outcomes** (fictional, provisional rules kept as data in the save, not a statement of UK law):
   - driver at fault and someone killed: **arrest** on suspicion of causing death by careless (or, at
     more than half as fast again as the limit, dangerous) driving;
   - driver at fault otherwise (a serious injury, a dog killed), or speeding that did not cause it:
     **reported** for the offence; they are told at the scene and drive on;
   - unavoidable: **no further action**. Nobody is arrested for a crash they could not have avoided.
4. **Arrest.** The driver gets out of the car and goes in the police car to custody in the towns. Their
   day changes: no work, nothing else planned, the family told. They are held for 8 to 20 hours
   (seeded), released under investigation, and the police car brings them home (provisional: there is
   no taxi, and a released person cannot yet take the bus from the towns).
5. **The car is seized** for examination. The county's recovery truck (created when first needed, so
   worlds without an arrest are unchanged) comes from the towns, loads it at the scene and takes it to
   the police compound. The road stays closed until it has gone. The car is returned to its owner's
   home by the truck after 7 to 14 days (seeded). Meanwhile the household has no car: nobody drives it.
   If the household ends while the car is held (an heir takes it over and it comes to their home; with
   no heir it is sold when the police release it, like the household's other cars).
6. **Records.** Each investigation keeps its evidence, finding, reason in words, outcome and times; the
   case line, person panel and village panel say them. Counts: investigations, no further action,
   reported, arrested, cars seized.
7. **Saves.** One optional chunk, `police` (investigations, seizures, rules, the fixture hooks). A car
   held by a case saves as `held`. Nothing changes in a world without police work.
8. **Fixture hooks** for driver behaviour, like the G1 hooks for people and dogs: drive at a given speed;
   drive without looking (no braking for someone in the road).

## What was built

- `crates/sim/src/police.rs`: rules, evidence, findings and outcomes, arrest, custody and release, the
  seized car (at the scene, on the truck, in the compound, coming home), panel lines and checks (every
  held car is where its seizure says; every arrested driver is held until released).
- Section 14's machinery reused: the arrested driver rides in the police car the way a patient rides in
  an ambulance, and is brought home on release the way a patient is discharged. The recovery truck is a
  fifth county vehicle, made the first time a car is seized.
- A car held by a case cannot be driven (`VehicleState::Held`); a household whose car is seized has no
  car until it comes back.
- `crates/sim/src/t31g2b.rs` and `ec_headless t31g2b`: the report. Each step out is timed by trying
  whole seconds until the police will find the car the wanted distance away.
- Game: the recovery truck (orange, with the car on its back when towing); custody and release on the
  person panel; the investigation and police counts on the village panel; the held car on the house
  panel.

## Results (seed 0xEC0000310001)

| Scenario | Distance when they stepped out | Police finding | Outcome |
|---|---|---|---|
| Robin killed at 29 mph | 7 m | unavoidable (needed 26 m) | no further action; the driver drives on |
| Robin killed at 45 mph | 46 m | speed (27 m from 30, 51 m from 45) | arrested: causing death by dangerous driving |
| Robin badly hurt, driver not looking | 33 m | did not brake (needed 26 m) | reported: causing serious injury by careless driving |
| A dog killed at 45 mph | 45 m | speed | reported: speeding |
| Robin killed at 45 mph, too close anyway | 6 m | speeding, not the cause | reported: speeding; no arrest |

After the arrest: custody 06:38 to 21:38 (15 hours, seeded 8 to 20), home by police car at 22:24; the
recovery truck called at 06:17, at the scene 06:53, the road reopened 07:13 when the car had gone; the
car in the compound until Day 10 10:00 and home at 10:45. The next morning the driver is home with no
car, and a drive is refused ("the car is not here"). The same hash a second at a time, one jump per stage
and through saves at seven stages (in custody, on the truck, in the compound).

Part 1 (`ec_headless t31g2`) still passes 23 of 23; its timelines now end with the police's finding (no
further action in every part 1 scenario). Every report with harm off is unchanged.

## Provisional numbers (for review at G2)

Speed limit 30 mph on every street; over the limit means more than 10% plus 2 mph; dangerous at 150% of
the limit; reaction one second and braking 6.5 m/s squared (27 m from 30 mph; the Highway Code gives
23 m); custody 8 to 20 hours; the compound 7 to 14 days; the truck 15 min to get going, 20 min on the
county road, 20 min to load.

## Limits (next sections)

- Only speed and not looking are modelled as driver faults. Red lights and zebra crossings are always
  obeyed in this version, so a driver can never be at fault for those yet.
- The released driver is driven home by the police; buses and taxis from the towns come later.
- Courts, charges and sentences are not modelled (PRD: Next). "Released under investigation" is where
  it ends.
- The rules are data in the save but there is no command or panel to change them yet.
- Nobody reroutes round the closed road while the car waits for the truck; no mutual aid.
