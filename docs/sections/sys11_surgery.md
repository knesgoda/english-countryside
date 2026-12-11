# Section 13: a village GP surgery (SYS-11 part 1)

Source: PRD v0.18 SYS-11 (public services). Its common model is "incident/request, then eligible,
capacity, staff and time, then dispatch or appointment, travel, handle, resolve, fail or queue, and a
reason report", with catchments by travel time and capacity, real staff who hold jobs, and no complex
clinical simulation. This section builds that model once, for the smallest service a village has: a
doctors' surgery. Emergencies, the hospital and shared services between towns (T-08, G2) build on the
same queue next.

Status: branch `sys11/surgery`, in review. Evidence: `evidence/sys11/gp_report.md` (22 of 22),
`evidence/sys11_surgery_panel.png`, `evidence/sys11_patient_waiting.png`. Tests:
`crates/sim/tests/health.rs` (7).

## What was built

1. **The building.** "Doctors' surgery" (`ec.surgery`, 14 m by 10 m) with two posts, GP and
   receptionist, 08:00 to 18:30 on weekdays. Villagers take the posts through the labour market like
   any other job. Their wages are paid by the parish and refunded by "NHS practice funding" (External to
   Parish) on payday, so the parish ledger balances to the penny.
2. **Turning it on.** `SetHealthcare { on }` is journaled and off by default, so every earlier world,
   save and hash is unchanged. New games (`--blank`, `--families`) turn it on; the T-11 playtest kit
   keeps the world its players were given.
3. **Needing a GP.** Each person has a small daily chance by age (about 3 to 9 visits a year, from a
   seeded stream per person per day). A request records who, when, its state and a history of reasons.
4. **Catchment.** A person belongs to the nearest surgery they can walk to within half an hour (by the
   planner's walking estimate, on the walking network). A GP registers with another practice, never
   their own. With no surgery in reach, adults use the practice in the towns if they can get there (work
   there, a commuter car, or a bus stop near home); children wait, with the reason "children are not
   taken to the towns' practice yet".
5. **Booking.** At 08:05 on weekdays the receptionist works through the list: if the GP post is vacant,
   nobody answers the phone, or the receptionist is not in, everyone waiting is told that. Otherwise each
   request gets the first free ten-minute slot from tomorrow that fits the patient's day:
   - workers after work (when they could walk from work to the surgery), within a week;
   - children after school, collected at the gate by an adult who is free by then;
   - teenagers on their own after school;
   - everyone else in the day;
   - the surgery's own staff between patients, during their shift;
   - if nothing fits within a week, a slot within two weeks that needs a day off work (for a child, a
     parent takes it).
   Slots also fit inside the hours the GP keeps that day: a GP who walks a child to school arrives
   later, and one who collects at 17:30 leaves earlier. A request not booked within 14 days is given up,
   with the last reason.
6. **The visit is a real trip.** The appointment goes into the household's day plan: the patient (and
   whoever takes a child) walks, drives or rides there, arrives five minutes early, stays ten minutes
   (forty in the towns) and goes on with their day. A parent collecting from school goes straight from
   the gate to the surgery with all the children collected. Children at home with no school place come
   along rather than be left alone.
7. **Seen or missed.** At the slot the patient must be in the surgery and so must the GP (in the towns,
   only the patient). Otherwise it is missed, with where they were and why ("waiting with Alice Quarrie
   until someone can look after them"), and booked again; after three misses it is given up.
8. **Panels.** The surgery panel shows the GP and receptionist (in or not), how many patients live within
   half an hour's walk, who is in the surgery now, today's list and how many are booked ahead. The
   person panel shows their GP (or why they have none) and any open request.

## A fix to who takes work

Running the busy district showed a GP who was hired and never came in: a single parent of two
3-year-olds with no school place, who stayed home with them every day. The labour market now skips an
adult whose household has a child who needs looking after in the day (too young for school, or no
school place) and no other adult without a job; they say "looking for work, but nobody else could look
after Percy Coombe in the day (no school place)". Within one morning the first of two jobless parents
may take a post and the second stays home. School places are now handed out before jobs in the same
morning so a child's new place counts. This changes no earlier report's results; the T-04 village saves
change only in that note (refreshed in `evidence/g1_paired/`).

## The report (`ec_headless gp`): 22 of 22

Four worlds, each run 28 days from midnight before an ordinary weekday and read minute by minute by the
report's own code:

| Run | People | Asked | Seen here | Seen in the towns | Missed | Given up | Median wait |
|---|---|---|---|---|---|---|---|
| Village with a surgery | 88 | 24 | 22 | 0 | 0 | 0 | 1.2 days |
| Village without a surgery | 88 | 24 | 0 | 19 | 1 | 1 | 1.3 days |
| Village surgery with no staff for a week | 88 | 24 | 22 | 0 | 0 | 0 | 1.6 days |
| Dense district with one surgery | 3,241 | 919 | 523 | 0 | 0 | 0 | 5.3 days |

What the checks cover: everyone recorded as seen was in the room with the GP at the start and nine
minutes in (every appointment, not a sample); every request is seen, given up or open with a reason;
bookings fit the patient's day and nobody on a day off is at work; one patient per slot and never more in
a day than the sessions hold; children are seen with a parent or relative; towns patients travel there for
real (all 19 by bus); a surgery with no staff says so until villagers take the posts; the NHS refund
equals the staff's wages; and a save made while a patient waits in the waiting room loads and runs to
the same end as the original and as the journal replayed from a blank map.

The busy district is the point of the fourth run: 3,241 people share one GP. The list never runs over
(busiest day 31 of 45 slots: the GP leaves at 17:20 to collect a child, so the last slot is 17:10) and the queue is
shown, not hidden: a median wait of 5.3 days and 215 still waiting at the end, each with a reason.

## G1/G2 notes for Kevin

- One GP for a dense district is not enough, on purpose, so the wait shows. A second GP post, a locum
  or a larger practice is a design choice for later.
- Children are not taken to the practice in the towns. Without a village surgery they wait (and give up
  after two weeks). Should a parent drive or bus them there?
- A parent alone with a young child cannot leave them to go to the towns (Daisy Quarrie in the report).
  The towns booking does not yet plan around that.
- Any adult can be the GP, as with teachers. Qualifications belong with the labour market later.
- Illness has no course: a request is a need to be seen, not a diagnosis, and wellbeing does not change
  with it. The PRD rules out complex clinical simulation; a light "unwell, recovered" effect on
  wellbeing would be the next step if wanted.
