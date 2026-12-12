# Section 32: a school shared between two villages (SYS-11 shared services; T-08 part 1)

Source: SYS-11 (Core): "Shared services record participating authorities, agreed costs and seat or
dispatch allocation rules. For the Core school fixture, a council can decline a proposed expansion
while both towns continue to use and fund the existing service under its agreed terms. Show who can
approve the change, what happens to the waiting list and how each town's ledger is charged." T-08
(G2): "When one town declines a school expansion, seats, waiting list, approvals and charges follow
the existing agreement and reconcile across both ledgers." The other half of T-08 (shared fire and
ambulance recovering after a road closure) is the next section.

Status: on branch `services/shared`. Evidence: `evidence/sys11_shared_school/shared_report.md`
(9 of 9) and `evidence/sys11_shared_school/school_panel.png` (Brookside's school panel with six
places kept for Netherby, ten children waiting and an expansion waiting for Netherby's council).
Tests: `crates/sim/tests/shared.rs` (6). Run it: `cargo run --release -p ec_headless -- shared`.

## Design

Three new journaled commands. Nothing changes until a school is shared or expanded (no `shared`
chunk), so every older world, fixture and save is unchanged.

1. **`ShareSchool { school, partner, seats, charge_p }`** (tag `shareschool`). The council that runs
   a school keeps `seats` of its places for another village's children. That village's council pays
   for them every week, used or not. The other places belong to the running council's own villages
   (and to any village without an agreement). Refused:
   - if the partner is the running council itself;
   - if the place is not a school;
   - if the school already keeps places for that council (add more with an expansion);
   - if `seats` is 0 or more than the places left.
2. **Who gets the next place.** At a shared school, a child takes a place only when their side has
   one free and nobody on their side has waited longer. A child who cannot get a place joins the
   list of the nearest school they can reach. The list is ordered by when they asked, then by
   person id. They are told why ("waiting for a school place at Village school 1") and stay at home
   until a place comes. A pupil already there keeps their place whatever the agreement says.
3. **The agreed charge.** By default this is the cost of building a place, spread over the 50 years
   a school's structure is built to last, a week at a time:
   - £22,270 a primary place in June 2025 (Suffolk County Council's developer guide, August 2025:
     the DfE school places scorecard cost of expanding a school, plus 10% for its newer
     sustainability standard);
   - brought to 2026 money by the consumer prices index, that is £22,897.55;
   - 50 years from the DfE Generic Design Brief (May 2020, Table 4: structure and frame);
   - giving £8.81 a place a week.

   The councils can agree another figure. This follows inter-authority recoupment (Education Act
   2002 s.207): the authority that provides a place recovers its cost from the child's home
   authority. Each payday the partner pays the week's charge plus anything still owed. What it
   cannot pay is owed and paid later.
4. **`ProposeSchoolExpansion { school, seats, partner, partner_seats }`** (tag `expand`). This adds
   places, `partner_seats` of them kept for the partner. The price is £22,897.55 a place, shared in
   proportion to the places each council gets. The running council proposes it, and so agrees if it
   can afford its share; otherwise the proposal is refused with the figures. A partner with a share
   must agree too. Only one proposal per school can wait at a time.
5. **`DecideSchoolExpansion { expansion, approve }`** (tag `decide`): the partner council's answer.
   - **Declined:** nothing is built or paid. The school keeps its places and waiting list, and the
     agreement goes on charging as before.
   - **Agreed:** each council must still afford its share, or the answer is refused with the
     figures. Both pay their share as public works. The places open at once, and a teacher's post
     is added for every 60 places (the game's school has two teachers for its 120). The next
     children in line get places at their next morning's planning.
   - **Creative:** the expansion is built on the subsidy without a vote.
   - **Public works off:** it is free.
6. The school's panel shows:
   - its places and how many of each side's are taken;
   - each agreement's places, charge and totals paid and owed;
   - the waiting list;
   - each expansion, with who pays what and who it waits for.

## In the game

- Click a school, then **F8**: it keeps 10 places for the first village with its own council.
- F8 again proposes 30 more places, 10 of them for that village.
- While a proposal waits, **Shift+F8** is that council's yes and **Ctrl+F8** its no.

## Results (`ec_headless shared`, 9 of 9)

Brookside is in Management. Netherby is founded with its own council, and before anyone lives there
Brookside's school keeps 6 places for it. Netherby is built and settles for 15 days. Then 30 more
places are proposed, 6 of them for Netherby, and the same village is followed for 8 days down each
answer.

- **The agreement:** £52.86 a week for 6 places. An agreement with Brookside's own council is
  refused, and so is keeping 121 places.
- **Places and the waiting list:** Netherby has 16 school-age children. 6 have the kept places and
  10 wait in the order they asked; their days are planned without school. All 26 Brookside children
  have places.
- **Charges:** 2 paydays since the agreement, £105.72 paid.
- **The proposal:** £686,926.50 in all. Brookside's council's share is £549,541.20 and Netherby's
  £137,385.30. Brookside's council has agreed, and the proposal waits for Netherby's. A second
  proposal, or more partner places than are being built, is refused.
- **Declined:** the school keeps 120 places with 6 for Netherby. The same 10 children wait in the
  same order, Netherby goes on paying £52.86 a week, and nobody pays for the expansion. A second
  answer is refused.
- **Agreed:** both shares are paid. The school has 150 places with 12 for Netherby. The first 6 on
  the list get places and the other 4 still wait in order. A third teacher's post is filled, and
  Netherby pays £105.72 a week.
- **Books and saves:** both councils' books equal their ledgers on both sides. A save taken halfway
  loads and runs on to the same hash.
- **With no agreement:** nothing changes, and every earlier report is unchanged against main.

## Limits (for later sections)

- **Fixed quotas.** Places are kept per council. Real English admissions cannot favour a
  council's own residents (the 1989 Greenwich judgment); the agreement's quota is a game rule
  for "seat allocation rules".
- **Agreements cannot yet change.** There are no new terms, no ending an agreement, and no
  agreement for anything but a school.
- **One partner per expansion.** A school with two partner councils grows one partner's places at
  a time.
- **No new building.** An expansion has no extra footprint or classrooms on the map, and no build
  time.
- **Councils do not vote by themselves.** The player answers for each council.
- **Shared emergency services and recovery after a road closure** are T-08 part 2, the next
  section.
