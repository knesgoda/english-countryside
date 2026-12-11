# Section 14: what a collision does, and the emergency services (SYS-27 COL-02/03, T-31 G2 part 1)

Source: PRD v0.18 SYS-27 (COL-02 the incident and health model, COL-03 emergency response, COL-06 the
harm setting), T-31 at G2 (scripted injuries and a fatal crash, ambulance and police arrival, vet response,
household changes, unavailable-service recovery, save during an active dispatch, no duplicates). Builds on
Section 10 (bodies, contact and the incident record), Section 5 (deaths in the lifecycle) and Section 13
(the GP surgery's request, booking and reason model).

Status: branch `sys27/emergency`, in progress.

Not in this section (next): COL-04 accountability (who was at fault, arrest or no further action),
traffic rerouting round a blocked road, mutual aid from further away. The driver in this section waits
for the police and then drives on.

## Design

1. **Harm is a setting.** `SetHarm{on}` (journaled, off by default so every existing world and hash is
   unchanged; on for new `--blank` and `--families` games, off in the T-11 playtest kit). With harm off a
   contact is recorded exactly as at G1 and nobody is hurt (COL-06 peaceful play).
2. **Outcome (COL-02).** Each contact faster than the harmless limit is an impact. Its outcome is drawn
   once, when it happens, from the relative speed, who was hit and their age, with seeded uncertainty (an
   `injury` stream keyed by the incident id): minor injury, serious injury or fatal. Curves from Tefft
   (2011, AAA Foundation): a 10% chance of severe injury at 16 mph, 25% at 23, 50% at 31, 75% at 39, 90%
   at 46; of death 10% at 23 mph, 25% at 32, 50% at 42, 75% at 50, 90% at 58. Older people are more at
   risk (the study: a 70-year-old at 25 mph is like a 30-year-old at 35), so from 30 each year of age adds
   a quarter of a mph. Dogs: 5 mph added (no published curve; provisional). Below the harmless limit:
   unhurt.
3. **The scene.** At the moment of impact the person (or dog) is down where they were hit: their walk or
   their step into the road stops there, with no jump. The vehicle brakes as hard as it can and stays.
   One case (`CASE` id) gathers everyone a vehicle hit in one collision. Other traffic stops short of the
   scene in each direction (30 m back, a line behind) and waits until it is cleared. Emergency vehicles
   are let through (drivers pull over for blue lights) to stop beside it.
4. **The call.** The driver calls 999 a minute after the impact. The call asks for what the casualties
   need: an ambulance for each person hurt, the police for any serious or fatal injury to a person or a dog
   killed, and the county animal rescue van for a hurt dog (or a dog left alone at the scene when its
   person is taken away).
5. **The services are real vehicles from the towns.** The county ambulance service, the police and the
   animal rescue each have a few vehicles in the towns (2 ambulances, 1 police car, 1 van, for this part
   of the county). A free one is sent; if none is free the call waits for one, and the panel says which.
   It gets going (ambulance 3 min, police 2 min, van 10 min), drives to the county boundary (13 min under
   blue lights, 20 min for the van), then along the village roads by the real route to the scene. If there
   is no road from the boundary to the scene the call waits, says why, and goes as soon as there is one.
6. **At the scene.** The ambulance crew treat a minor injury there (20 min) and the person goes on their
   way; a serious injury is stabilised (25 min) and taken to hospital in the towns; for a death the crew
   confirm it (10 min). The police stay 45 min for a serious injury, 90 min for a death and 30 min for a
   dog killed. The van crew collect the dogs (10 min). The scene is cleared when nobody is left down in
   the road and the police have finished: the driver drives on and the held traffic moves.
7. **Hospital and vet, and coming home.** A seriously hurt person stays in hospital in the towns for 3 to
   10 days (seeded), off work and off school, with their family told; a dog at the vet 1 day (minor) or 2
   to 5 (serious). Then an ambulance (patient transport, no blue lights) or the van brings them home by
   road, and they pick up their life the next morning.
8. **A death** is recorded once, in the lifecycle, at the moment it happens, through the same path as any
   death (job, school, family told, a household left empty winds up, children cared for by relatives).
   A dog killed leaves its household; its people are told.
9. **Saves.** One optional chunk, `emergency` (cases, calls, vehicles, the harm setting, counts). Walks and
   steps into the road held at the scene gain a field (tagged `Walker2`, `Fault2`); older saves load.
   Nothing is kept until harm is turned on.
10. **No duplicates.** One outcome per incident, one case per collision, one death, one call; a contact
   that lasts (the car stopped over them) stays one incident. Checked as invariants every run.
