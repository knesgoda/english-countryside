# Section 15: who was at fault, arrest and the seized car (SYS-27 COL-04, T-31 G2 part 2)

Source: PRD v0.18 SYS-27 COL-04 (police and accountability), COL-03 (recovery resources), T-31 at G2
("fault-based arrest and unavoidable-crash no-arrest, household/driver changes"). Builds on Section 14
(cases, the county's vehicles, hospital and coming home).

Status: branch `sys27/accountability`, in progress.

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
   - **Unavoidable**: neither. The person or dog came into the road too close to stop.
3. **Outcomes** (fictional, provisional rules kept as data in the save, not a statement of UK law):
   - driver at fault and someone killed: **arrest** on suspicion of causing death by careless (or, at
     more than half as fast again as the limit, dangerous) driving;
   - driver at fault otherwise (a serious injury, a dog killed): **reported** for the offence; they are
     told at the scene and drive on;
   - unavoidable: **no further action**. Nobody is arrested for a crash they could not have avoided.
4. **Arrest.** The driver gets out of the car and goes in the police car to custody in the towns. Their
   day changes: no work, nothing else planned, the family told. They are held for 8 to 20 hours
   (seeded), released under investigation, and the police car brings them home (provisional: there is
   no taxi, and a released person cannot yet take the bus from the towns).
5. **The car is seized** for examination. The county's recovery truck (created when first needed, so
   worlds without an arrest are unchanged) comes from the towns, loads it at the scene and takes it to
   the police compound. The road stays closed until it has gone. The car is returned to its owner's
   home by the truck after 7 to 14 days (seeded). Meanwhile the household has no car: nobody drives it.
5. **Records.** Each investigation keeps its evidence, finding, reason in words, outcome and times; the
   case line, person panel and village panel say them. Counts: investigations, no further action,
   reported, arrested, cars seized.
6. **Saves.** One optional chunk, `police` (investigations, seizures, rules, the fixture hooks). A car
   held by a case saves as `held`. Nothing changes in a world without police work.
7. **Fixture hooks** for driver behaviour, like the G1 hooks for people and dogs: drive at a given speed;
   drive without looking (no braking for someone in the road).
