# Section 94: demolishing shops, pubs and workshops (register L1: GP-094, part 2)

Source: PRD v0.18 SYS-28 launch register, workstream L1:

- GP-094 Selective demolition. Section 76 built demolition for empty homes only, and listed
  "shops, workplaces and public buildings (wind down businesses first)" as still to do.

Status: merged (register: still partial: public buildings, carriers' yards and post offices
remain). Evidence: `evidence/s94_closing/closing_report.md` (8/8 from `ec_headless closing`).
Tests: `crates/sim/tests/closing.rs` (10). Sim and headless suite 1,001 pass, game 252.

## What comes down now

Homes, **shops, pubs and workshops** (Ctrl+Backspace on the building, or the bulldozer's area
clear). The existing rules still apply: nobody living there, nobody there or on the way, no works,
not protected, no road joined to a door, and in Management only what the council keeps (a business's
premises are its owner's).

New refusals, each with its reason:

- a delivery still coming to the shop ("let it arrive"; a held delivery at the depot or an empty
  cart on its way home does not count);
- a shop stall booked at a market not yet over;
- a fete or market held at the pub (or moved there in the rain), until it is off the calendar;
- premises shut for flood repairs.

## Winding the business down, as it comes down

1. Work done for the region since payday (joinery, haulage) is sold now, as payday would.
2. Wages worked since payday are paid there and then. If the money runs short, the shortfall is
   recorded in the week's books, the worker is told ("paid X of Y wages"), and the message says so.
3. Orders still with the wholesaler are called off; stock on the shelf is sold off (it leaves the
   village, as flood-spoiled stock does).
4. What is left in hand goes to the owner's household (or the council if it has no owner).
5. Everyone working there is out of work and looks for work again.

After that the closed business pays no rates, takes no drawings, orders nothing, and hires nobody
(newcomers invited with a job title are not given its jobs either). The report shows money and stock
still conserved and every account agreeing with the ledger a week on.

Area clearing says in its preview which businesses would close, and in its result what each one's
closing did.

## Review

Code review (medium) found 6, all fixed test-first: the region work done since payday was lost;
short-paid wages were not recorded or said; area clearing closed businesses silently; newcomers
could be given a demolished workshop's job; a cancelled (held) delivery blocked demolition forever;
premises shut for flood repairs could come down mid-repair.

## Limits

- Public buildings (school, surgery, fire station, church, station), carriers' yards and post
  offices are still refused: each needs its own service wound down.
- No separate "close the business but keep the building" step: closing happens with demolition.
