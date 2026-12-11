# SYS-11: a doctors' surgery, four weeks watched minute by minute

- Fixture: sys11-gp-surgery v1 on g1-paired-worlds v1 (village seed 0xEC0000220001, dense district seed 0xEC0000220002)
- Build: ec_headless 0.1.0 (a2a2f42, release, linux x86_64)
- Wall time: 4.69s
- Checks: 22 of 22 pass

GP visits are turned on and a surgery placed on the street by the bus stop at midnight before an ordinary weekday (both journaled commands). People need to see a GP now and then (a chance each day by age, about 3 to 9 times a year). The receptionist books each request at 08:05 on weekdays into the first ten-minute slot from the next day that fits the patient's day; the appointment goes into the household's plan; at the slot the patient must be in the surgery, and so must the GP. The report reads the world itself every minute and compares.

| Result | Check | Detail |
|---|---|---|
| PASS | Village: everyone belongs to a surgery within half an hour's walk, or the towns, or is told why not | 88 people: 88 with Doctors' surgery 1, 0 with the towns, 0 with neither |
| PASS | Village with a surgery: every request is seen, given up with a reason, or still open with a reason | 24 asked over 28 days: 22 seen at the surgery, 0 in the towns, 0 given up, 0 waiting, 2 booked ahead |
| PASS | Village with a surgery: everyone recorded as seen was in the surgery with the GP when their appointment began, and both were still there nine minutes later | 22 appointment starts watched; 22 seen, every one checked at the start and nine minutes in |
| PASS | Village with a surgery: a missed appointment says why, and is booked again | none missed |
| PASS | Village with a surgery: appointments fit people's days: after work, after school, between school runs, or a day off that keeps them away from work | 3 after work, 0 on a day off, 1 after school, 15 in the day with no work, 1 of the surgery's own staff during their shift |
| PASS | Village with a surgery: one patient at a time, never more in a day than the GP's sessions hold, booked from the next day and within two weeks | busiest day 6 of 45 appointments; 0 overlaps; 0 bookings out of range |
| PASS | Dense district with one surgery: every request is seen, given up with a reason, or still open with a reason | 919 asked over 28 days: 523 seen at the surgery, 0 in the towns, 0 given up, 206 waiting, 190 booked ahead |
| PASS | Dense district with one surgery: everyone recorded as seen was in the surgery with the GP when their appointment began, and both were still there nine minutes later | 523 appointment starts watched; 523 seen, every one checked at the start and nine minutes in |
| PASS | Dense district with one surgery: a missed appointment says why, and is booked again | none missed |
| PASS | Dense district with one surgery: appointments fit people's days: after work, after school, between school runs, or a day off that keeps them away from work | 36 after work, 32 on a day off, 53 after school, 297 in the day with no work, 1 of the surgery's own staff during their shift |
| PASS | Dense district with one surgery: one patient at a time, never more in a day than the GP's sessions hold, booked from the next day and within two weeks | busiest day 31 of 45 appointments; 0 overlaps; 0 bookings out of range |
| PASS | Village: a young child is seen with an adult who may look after them | 2 young children seen, all with a parent or relative in the room |
| PASS | Village: the surgery's staff are villagers in its posts, and the NHS pays the parish exactly what the parish pays them | GP: Bertie Abbott, Receptionist: Frank Abbott; NHS practice funding £10907.17, wages to the staff £10907.17 |
| PASS | Village: a save made while a patient waits for their appointment loads and runs on to the same end, and so does the journal replayed from a blank map | saved at Day 4 09:24:00 (Phyllis Coombe in the waiting room for Thursday 09:30 (Day 4)); end 27a9c342c076d3c7, from the save 27a9c342c076d3c7, replayed 27a9c342c076d3c7 |
| PASS | Without a surgery: adults go to the practice in the towns and back for real (by bus or car), never appearing there without the journey | 19 seen in the towns (19 by bus); 0 disagreements; nobody appeared in the towns without the journey |
| PASS | Without a surgery: those who cannot get to a GP are told why | 24: no surgery within half an hour's walk (children are not taken to the towns' practice yet) |
| PASS | Surgery with no staff: nobody is seen without a GP; requests say why they wait; once villagers take the posts, people are seen | while the posts were empty: "waiting: no GP at Doctors' surgery 1 (the post is vacant)"; then GP: Bertie Abbott, Receptionist: Frank Abbott; 22 seen |
| PASS | Dense district: one GP for over 3,000 people; the queue and the wait are shown rather than hidden | 3241 people, 919 asked over 28 days; one GP sees at most 45 a day (busiest day 31); median wait 5.3 days; 206 still waiting at the end |
| PASS | Village with a surgery: every check on the world holds at the end | no violations |
| PASS | Village without a surgery: every check on the world holds at the end | no violations |
| PASS | Village surgery with no staff for a week: every check on the world holds at the end | no violations |
| PASS | Dense district with one surgery: every check on the world holds at the end | no violations |

## The four runs

| Run | People | Asked | Seen here | Seen in the towns | Missed | Given up | Median wait | Wall |
|---|---|---|---|---|---|---|---|---|
| Village with a surgery | 88 | 24 | 22 | 0 | 0 | 0 | 1.2 days | 89 ms |
| Village without a surgery | 88 | 24 | 0 | 19 | 1 | 1 | 1.3 days | 28 ms |
| Village surgery with no staff for a week | 88 | 24 | 22 | 0 | 0 | 0 | 1.6 days | 29 ms |
| Dense district with one surgery | 3241 | 919 | 523 | 0 | 0 | 0 | 5.3 days | 4119 ms |

## One patient's day, as the report saw it

- Day 4 09:31:00 at Doctors' surgery 1
- Day 4 10:02:00 walking to Village shop 1
- Day 4 10:03:00 at Village shop 1
- Day 4 10:19:00 walking to Terrace pair 6, right house
- Day 4 10:20:00 at Terrace pair 6, right house
- Day 5 10:15:00 walking to Village shop 1
- Day 5 10:16:00 at Village shop 1
- Day 5 10:32:00 walking to Terrace pair 6, right house
- Day 5 10:33:00 at Terrace pair 6, right house
- Day 6 10:04:00 walking to Village shop 1

## Village without a surgery: reasons, as people see them

- Day 29 10:30:00 Daisy Quarrie: missed the appointment (was not at the towns for 10:30: at Village shop 2, flat above the shop (waiting with Alice Quarrie until someone can look after them)); booking again
- Beatrice Lacey: gave up after 14 days (waiting: no surgery within half an hour's walk (children are not taken to the towns' practice yet))
- Hazel Bramley: waiting: no surgery within half an hour's walk (children are not taken to the towns' practice yet)
- Lily Quarrie: waiting: no surgery within half an hour's walk (children are not taken to the towns' practice yet)
- Thea Marlow: waiting: no surgery within half an hour's walk (children are not taken to the towns' practice yet)
- Daisy Quarrie: missed the appointment (was not at the towns for 10:30: at Village shop 2, flat above the shop (waiting with Alice Quarrie until someone can look after them)); booking again

## Dense district with one surgery: reasons, as people see them

- Ralph Jessop: waiting: no appointment at Doctors' surgery 1 in the next 14 days fits their day
- Winifred Ivey: waiting: no appointment at Doctors' surgery 1 in the next 14 days fits their day
- Ernest Whitlock: waiting: no appointment at Doctors' surgery 1 in the next 14 days fits their day
- Hazel Gaunt: waiting: no appointment at Doctors' surgery 1 in the next 14 days fits their day

## Not in this run

- Children are not taken to the practice in the towns yet; without a village surgery they wait, with that reason.
- Illness has no course yet: a request is a need to be seen, not a diagnosis, and nobody's wellbeing changes with it (no clinical simulation, per the PRD).
- Any adult can take the GP post, as with teachers: qualifications come with the labour market.
- The GP keeps the hours their own day allows (a GP who collects a child at 17:30 sees no one after about 17:10), and the receptionist books inside them; there is no locum or second GP yet.
- Emergencies (ambulance, police, fire), the hospital and shared services between towns (T-08) build on this queue next.
