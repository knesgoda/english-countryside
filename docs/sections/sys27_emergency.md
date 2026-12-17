# Section 14: what a collision does, and the emergency services (SYS-27 COL-02/03, T-31 G2 part 1)

Source: PRD v0.18 SYS-27 (COL-02 the incident and health model, COL-03 emergency response, COL-06 the
harm setting), T-31 at G2 (scripted injuries and a fatal crash, ambulance and police arrival, vet response,
household changes, unavailable-service recovery, save during an active dispatch, no duplicates). Builds on
Section 10 (bodies, contact and the incident record), Section 5 (deaths in the lifecycle) and Section 13
(the GP surgery's request, booking and reason model).

Status: merged to main (PR #15). Evidence: `evidence/sys27_emergency/t31g2_report.md` (23 of
23) and its seven saves, `evidence/sys27_emergency_person_down.png`, `sys27_emergency_village_panel.png`,
`sys27_emergency_dog_van.png`. Tests: `crates/sim/tests/emergency.rs` (7). Run it:
`cargo run --release -p ec_headless -- t31g2`.

Not in this section (next): COL-04 accountability (who was at fault, arrest or no further action),
traffic rerouting round a blocked road, mutual aid from further away. The driver in this section waits
for the police and then drives on.

## Design

1. **Harm is a setting.** `SetHarm{on}` (journaled, off by default so every existing world and hash is
   unchanged; on for new `--blank` and `--families` games, off in the T-11 playtest kit). With harm off a
   contact is recorded exactly as at G1 and nobody is hurt (COL-06 peaceful play).
2. **Outcome (COL-02).** Each contact faster than the harmless limit is an impact. Its outcome is drawn
   once, when it happens, from the relative speed, who was hit and their age, with seeded uncertainty (an
   `injury` stream keyed by the incident id): minor injury, serious injury or fatal. Severe injury from
   Tefft (2011, AAA Foundation): a 10% chance at 16 mph, 25% at 23, 50% at 31, 75% at 39, 90% at 46.
   Death (since Section 70) from Richards (2010, DfT Road Safety Web Publication 16): 1% at 20 mph,
   3% at 25, 9% at 30, 24% at 35, 50% at 40, 76% at 45, 91% at 50 (Tefft's US death curve, 10% at 23
   mph and 50% at 42, made a long run several times deadlier than GB's). Older people are more at
   risk (the study: a 70-year-old at 25 mph is like a 30-year-old at 35), so from 30 each year of age adds
   a quarter of a mph. Dogs: 5 mph added (no published curve; provisional). Below the harmless limit:
   unhurt.
3. **The scene.** At the moment of impact the person (or dog) is down where they were hit: their walk or
   their step into the road stops there, with no jump. The vehicle brakes as hard as it can and stays.
   One case (`CASE` id) gathers everyone a vehicle hit in one collision. Other traffic stops short of the
   scene in each direction (30 m back, a line behind) and waits until it is cleared. Emergency vehicles
   are let through (drivers pull over for blue lights) and pull up 8 m short of it. The scene point is
   the front of the vehicle at the exact moment of impact (to the millisecond), not the start of the
   second.
4. **The call.** The driver calls 999 a minute after the impact. The call asks for what the casualties
   need: an ambulance for each person hurt, the police for any serious or fatal injury to a person or a dog
   killed, and the county animal rescue van for a hurt dog (or a dog left alone at the scene when its
   person is taken away).
5. **The services are real vehicles from the towns.** The county ambulance service, the police and the
   animal rescue each have a few vehicles in the towns (2 ambulances, 1 police car, 1 van, for this part
   of the county). A free one is sent; if none is free the call waits for one, and the panel says which.
   It gets going (ambulance 3 min, police 2 min, van 10 min), drives to the county boundary (13 min under
   blue lights), then along the village roads by the real route to the scene. They are sent even if a
   road on the way is closed for works: they wait at the edge of the village, say why, look again every
   5 minutes and come in as soon as the road opens. If there is no road at all the call waits and says
   so.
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
11. **Looking before moving off.** With harm on, a driver checks for anyone in the road ahead (not only
   a G1 fault) before moving off, and so does every responder each time it sets off again. Without this
   the ambulance turned round at the end of its leg and hit the person it had just treated.

## What was built

- `crates/sim/src/emergency.rs`: harm setting, outcome curves, cases, the call, what each case needs,
  dispatch and waiting with reasons, scene work, hospital and vet stays, coming home, deaths through the
  lifecycle, the `emergency` save chunk and invariants (one outcome per incident, one case per collision,
  nobody both down and in care, every responder somewhere real).
- `crates/sim/src/responders.rs`: the four county vehicles as real movers (`MoverId::Service`), their
  legs (mobilise, county road, village roads, scene, towns, home), what each is doing in words, and the
  police staying with anyone still down until an ambulance comes.
- `crates/sim/src/t31g2.rs` and `ec_headless t31g2`: the report (scenarios below), saves at the moment a
  crew is at work.
- Game: new villages turn harm on. People down in the road are drawn lying; dogs down are dark red.
  Ambulances pale yellow, the police car white with a blue band, the van green; a flashing blue light on
  the way and a ring at the scene. The person panel says "Down in the road ... Ambulance 1 here", or "In
  hospital in the towns until ..."; the village panel lists the services and the latest case; the
  incident list says what each impact did.

## Scenarios in the report

A minor injury, a serious injury (hospital and home again), someone killed, a dog hurt, a dog killed,
three people hurt at once (more ambulances asked for than the county has), the road closed on the way,
the same run split into seconds, stages and saves, and harm off. Outcomes are scripted in each scenario
(a fixture hook); the drawn outcome is checked separately against the curves over 4,000 impacts.

Key results (seed 0xEC0000310001):

- Response from the call: 16:51 min for the ambulance (3 min to get going, 13 min on the county road,
  then the village roads), 15:51 min for the police. For comparison, NHS England April 2026: Category 1
  mean 7:40, Category 2 mean 24:27. A village 15 km from the towns sits between the two.
- Serious injury: in hospital 10.2 days, home by ambulance at 10:45 on Day 11.
- Killed: one archive record, "killed in a road collision on Road 1"; the family told; police 90 min.
- Three hurt at once: the third ambulance is sent when the first comes free, 87 min after the call.
- Road closed: the ambulance waits at the edge 14 min and arrives 51 s after the road opens.
- Every split (a second at a time, one jump per stage, saves at nine stages) gives the same hash.
- Earlier reports (acceptance, T-04, T-05, T-07, T-11, T-22, T-28, T-30, T-31, gp, life) and their saves
  are unchanged: harm is off in all of them.

## Provisional numbers (for review at G2)

Fleet (2 ambulances, 1 police car, 1 van); getting going 3, 2 and 10 min; 13 min on the county road
under blue lights; treatment 20 min (minor), 25 min (serious), 10 min (confirming a death); police 45,
90 and 30 min; van 10 min; hospital 3 to 10 days; vet 1 day or 2 to 5; discharge at 10:00; the cordon
30 m and the bay 8 m; dogs 5 mph worse off than a 30-year-old.

## Limits (next sections)

- Responders pass held traffic as if it pulls over; nothing is drawn for that.
- A held queue may stand across a junction. Drivers who can go round now do (Section 16).
- When both ambulances were busy the third casualty waited (87 min). Since Section 16 the next county
  sends one after 10 minutes (38 min in the report).
- Children whose adults are in hospital count as looked after; no relative or carer is modelled yet.
- Someone walking with a person who is hit stays with them, then carries on alone.
- Responders obey junction controls like other traffic.
- Patients come home by ambulance; nobody fetches them by car yet.
- A dog collected from the scene is taken home even if everyone in its household is in hospital;
  neighbours and kennels are not modelled yet.
- Who was at fault, arrest or no further action (COL-04) is the next section.
