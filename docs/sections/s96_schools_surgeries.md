# Section 96: demolishing schools and surgeries (register L1: GP-094, part 4)

Status: merged (register: still partial: fire stations, stations and stops remain). Tests:
`crates/sim/tests/closing.rs` (23). Sim and headless suite 1,014 pass, game 252.

## What comes down now

Besides homes, shops, pubs, workshops, carriers' yards, post offices and churches: **schools and
surgeries**. Fire stations, stations and stops are still refused.

New refusal: a school with a proposal for more places waiting on the councils' vote ("decline it
first").

When a school comes down:

- the county education grant and staff wages earned so far today are paid, then stop;
- shared-place agreements end; what a partner council owes is settled (any shortfall is written
  off and said so);
- the waiting list and extra places go; its pupils look for another school, or have none;
- "N pupils go to another school, or none".

When a surgery comes down, its NHS practice funding and staff hours to date are paid and its
appointments are called off and booked again elsewhere (the same path as a flooded surgery):
"N appointments called off and booked again elsewhere".

For any demolished building, households whose remaining plan for the day goes there plan again, its
modules (classroom blocks, consulting rooms, crew rooms) come down with it, and their floor area is
charged in the demolition cost.

## Review

Code review (medium) found 4, all fixed test-first: households already planning to go later in the
day still walked there; the surgery's funding was booked after it was Gone; a partner council's
debt for shared places was dropped; annexes were not charged.

## Limits

- Fire stations, stations, tram and metro stops and bus stops: not yet.
- Pupils are not moved to a named new school by the council; they look again as newcomers do.
