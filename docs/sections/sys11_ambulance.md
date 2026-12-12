# Section 34: 999 calls, the county's ambulances and shared first responders (SYS-11 shared services; T-08 part 3)

Source: T-08 (G2): "Shared fire, ambulance and school service recovers after a road closure." SYS-11
(Core): "Shared services record participating authorities, agreed costs and seat or dispatch
allocation rules." Section 32 did the shared school and Section 33 the shared fire station. This
section does the ambulance half: villagers taken ill or hurt at home, at work or out in the village
call 999, the county's ambulances answer from the towns, and a parish council can run a community
first responder scheme and share it with another council. A road closure is answered the same way
as for fire: a volunteer on foot gets there first, and the ambulance waits at the edge of the
village until a way opens.

Status: merged as PR #37 (dd66fc9) after 2 Codex findings fixed. Evidence: `evidence/sys11_ambulance/medical_report.md` (11 of 11),
`evidence/sys11_ambulance/cut_off_patient.png` (Joan Nettleton in Netherby with both ways in shut:
a volunteer with her, the ambulance held on the county road) and
`evidence/sys11_ambulance/village_panel.png` (the village panel's calls and the scheme: its
volunteers, who is on duty now, its calls). Tests: `crates/sim/tests/medical.rs` (10) and
`crates/sim/src/medical_tests.rs` (8, five of them the review's cases). Run it: `cargo run --release -p ec_headless -- medical`.

## Why first responders, not a village ambulance station

In England ambulances belong to the regional ambulance service, not to councils, and a village
never has its own. What villages do run is a community first responder (CFR) scheme: volunteers
trained by the ambulance service, with a bag and a defibrillator, who reach a patient in minutes
while the ambulance is still on the county road. Parish councils often buy the kit (Edlesborough's
did) and neighbouring parishes club together. So the shared, council-paid part of the ambulance
service here is the CFR scheme, and the ambulance itself stays the county's.

## Design

Three new journaled commands, `SetMedical { on }` (tag `medical`), `SetFirstResponders { village,
on }` (tag `cfr`) and `ShareResponders { village, partner, share_pct }` (tag `sharecfr`). Nothing
changes until medical emergencies are turned on or a scheme is set up (no `medical` chunk), so every
older world, fixture and save is unchanged. New games in the builder turn medical emergencies on.

1. **How often.** England's ambulance services took 869,421 incidents in October 2026 (NHS England,
   Ambulance Quality Indicators), 28,046 a day among 58.62 million people (ONS mid-2024: England and
   Wales 61,806,682 less Wales). One real year's chance is spread over the village's 28-day year, at
   any time of day: 6.24 in a thousand per adult per village day. Each midnight every adult draws
   for the day ahead and, if it comes up, a time (stream `medrisk`); someone not at a place in the
   village at that time is counted as taken ill away and is not the village's call. Children are
   left out for now (their care needs a parent along). The fixtures take people ill on purpose (`World::take_ill_now`).
2. **The call.** 999 is called a minute in and takes a minute to handle (design calls). 22% are
   dealt with on the phone ("hear and treat"; nobody comes). The rest are categorised as England's
   services report them (AACE, the year to March 2026): category 1 (life-threatening) 10% of all
   incidents, category 2 (emergency) 50%, category 3 (urgent) 17%, category 4 1%.
3. **The county's ambulances** are based in the towns. Category 1 takes the nearest crew at once.
   For the rest the patient waits for a crew to come free, drawn so that with the drive the mean
   response is England's (category 2 32 min 45 s in October 2026; category 3 1 h 57 min 44 s and
   category 4 2 h 25 min 52 s in September 2026). The crew are mobile in 3 minutes and drive the
   county road (on blue lights for categories 1 and 2), then the village roads by the real route. A
   category 1 call from the village is answered in about 18 minutes; the national mean (7 min 59 s)
   is mostly towns.
4. **What happens.** 28.5% of all incidents are treated where they are and 49.6% taken to hospital.
   Every category 1 patient goes in; the rest as often as keeps that share. About half of those
   brought in are admitted (London Ambulance Service linked data, 2019), for 3 to 10 days as after a
   road collision; the rest go home after 2 to 6 hours in the emergency department (74% of
   attendances took 4 hours or less in 2024-25). On scene 30 minutes before going in, 45 to treat
   (design calls); hand-over at hospital 32 min 24 s (AACE mean). Whoever comes out of hospital is
   brought home by the ambulance service (patient transport, a design call). A patient treated at
   home goes back to their day. Nobody dies of the emergency itself; deaths still come from the
   life tables.
5. **A first responder scheme** (`SetFirstResponders`) is run by one council for its villages. Up
   to four adults aged 18 to 75 in each village it covers volunteer, those without a job first, and
   not the on-call firefighters (design calls). It is topped up each payday as people move, age or
   die. Each volunteer books on one evening a week, 5 pm to midnight (the NIHR study of England's
   schemes: on average one 7-hour shift a week), on different evenings.
6. **Sending a volunteer.** For a category 1 or 2 call from a covered village, control sends the
   volunteer on duty who can get there quickest within ten minutes' walk, along with the ambulance.
   The volunteer walks there (most real ones drive), stays with the patient until the crew come,
   hands over and goes back to their evening. They are not sent to category 3 and 4 calls or to
   children (the NIHR study: CFRs mostly go to category 1 and 2 calls). If nobody can go the call
   says why: no scheme covers the village, nobody on duty, or nobody free within ten minutes.
7. **Money.** The council buys each volunteer's kit, a response bag (£2,000) and a defibrillator
   (£1,300), and pays £350 a year for each (phone, training, pads and batteries, uniform), all 2024
   figures from Edlesborough Parish Council's CFR presentation, brought to the village's prices:
   £3,507.02 a kit and £7.15 a volunteer a week. Upkeep is paid each Friday.
8. **Sharing** (`ShareResponders`). A council can have its scheme cover another council's villages;
   their villagers volunteer too and the other council pays an agreed share (at most 90%; 0 ends
   it) of what the scheme spends each week, kit and upkeep. What it cannot pay is owed and paid on
   a later Friday. Refused: covering its own council, a council that runs no scheme, more than 90%.
9. **Road closures.** An ambulance with no open way to the patient (or, bringing someone home, to
   their home) waits on the county road at the edge of the village and goes in when a way opens. A
   volunteer who lives in the cut-off village can still walk to the patient.
10. **People.** A patient is in a new state (with the ambulance crew, in hospital, or being brought
    home) and their household's plans go round them: a child is never left with only a patient to
    look after them, and the patient is not counted as at home. Their panel says where they are and
    why. Someone taken ill at work is clocked off (the time worked so far is paid) and, if treated
    there, back on shift from then; someone taken ill at the bus stop leaves the queue. Anyone who
    walks away from a bus stop (a volunteer or a firefighter sent from it) leaves the queue too.

## In the game

- New games turn medical emergencies on; patients appear in the village panel's list of calls,
  and an ambulance (a pale yellow box, its blue light flashing on blue lights) drives to them.
- **F11** pointing at a village sets up a first responder scheme for its council (again: wind it
  up). **Shift+F11** has that scheme cover the other council's village at 40% (again: stop).
- The village panel lists each call and each scheme: its volunteers, who is on duty now, its calls
  and how many it reached first. A patient's panel says what is happening to them and when they will
  be home; a volunteer's says their evening on duty, and "Answering" while they are out on a call.

## Results (`ec_headless medical`, 11 of 11)

Brookside (in Management, with its school, surgery and fire station from Sections 31 to 33) has
Netherby beside it with its own council, reached by the link street and a back lane. Brookside's
council sets up a scheme and covers Netherby at 40%. After 15 days the same Monday evening call at
the same Netherby cottage (Joan Nettleton, Cottage 10, 20:00) is followed several ways. Category 2
is scripted with a crew free after 10 minutes; category 1 goes at once.

| | First there | Call to first help | The ambulance |
|---|---|---|---|
| No scheme (category 2) | the ambulance, by the link street | 27 min 42 s | 27 min 42 s |
| Brookside's scheme alone, Netherby | the ambulance | 27 min 42 s | 27 min 42 s |
| Brookside's scheme alone, a Brookside call (category 1) | Ivy Bramley on foot | 57 s | 17 min 16 s |
| Shared (category 2) | Arthur Whitlock on foot | 29 s | 27 min 42 s |
| Shared, Netherby cut off (category 1) | Arthur Whitlock on foot | 29 s | 6 h 0 min, held on the county road |
| Brookside's alone, Netherby cut off | nobody | 6 h 0 min | 6 h 0 min |
| Shared, a Tuesday at 11:00 | nobody on duty | 27 min 42 s | 27 min 42 s |

- **The scheme:** four Brookside volunteers at once, four in Netherby by the first paydays after
  its households arrive. Eight kits, £28,056.16, bought by Brookside's council. Covering its own
  council, a 91% share and sharing a scheme Netherby does not run are refused.
- **Hospital and home:** Joan, admitted for 3 days, is brought home on the fourth morning (10:45).
  The scenario is saved with the ambulance on its way, loaded, and runs on to the same hash.
- **Cut off** (both ways into Netherby shut from 19:00 for 7 hours): the volunteer is there in 29 s;
  the ambulance waits on the county road and goes in at 02:00. A Brookside patient seen in the
  emergency department that afternoon, ready to go home at 19:49, waits in the ambulance at the
  edge of the village and is home at 02:05.
- **The working day:** nobody is on duty on a weekday morning, as in most rural schemes, so the
  ambulance alone answers.
- **Money:** two paydays of upkeep, £114.40, with Netherby paying its 40%, £45.76. Since the scheme
  began Netherby owed £11,336.86 (40% of kit and upkeep) and paid it all. Both councils' books
  reconcile in every run.
- **A natural week** with nothing scripted: 6 calls against about 5.0 expected from 116 adults; one
  dealt with on the phone, five taken to hospital (two admitted), all home by the end. Mean call to
  ambulance: category 1 17 min 39 s, category 2 38 min 30 s, category 3 69 min 6 s.
- **Nothing changes** without calls or a scheme: no chunk, and every earlier report is unchanged
  against main (only the GP report's wall-clock time differs, as always).

## Limits (for later sections)

- **Children** are not taken ill yet; their care needs a parent along.
- **Volunteers walk.** Most real CFRs drive their own cars; walking keeps the reach to ten minutes'
  walk of the patient.
- **Councils run the schemes.** Real schemes belong to the ambulance trust and are funded by
  charity and parishes; the council here stands in for both until counties exist (G3 and later).
- **No era gating.** CFR schemes began in the 1990s (LIVES in Lincolnshire); a scheme can be set up
  in any year for now.
- **No deaths from emergencies,** no air ambulance, no hospital in the region; the towns stand in.
- **The county's ambulances** are kept apart from those that answer road collisions (Section 14), so
  a crash and a 999 call never compete for a crew.
- **Someone waiting for the bus with children** is not taken ill (the children would be left at
  the stop), as for someone out with the dog.
- **Only people at a place in the village** draw a call; someone taken ill on a walk, on the road or
  in the towns is not the village's call.
- **Everyone is brought home** by patient transport; nobody is collected by family.
