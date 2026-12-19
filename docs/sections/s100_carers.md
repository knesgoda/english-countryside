# Section 100: a real carer for children whose family are in hospital (G4 review rec 5)

Status: merged. Code: `crates/sim/src/carers.rs`, with hooks in household planning, nightly upkeep,
departures and the lifecycle passes. Save chunk `carers`, written only once a stay has happened.
Tests: `carers::tests` (7). Sim and headless suite 1,034 pass, game 252.

## Before

While every grown-up of a household was in hospital (after a collision, or as an ambulance
patient), "others" looked after its young children. This was a placeholder in the care rules.

## Now

Someone real looks after them, in the order English practice uses: a relative first, then the
council's children's services (an emergency foster placement, Children Act 1989 s.20).

- **A relative in the villages** takes the children in for now. The relative is picked in the same
  order as for bereaved children: grandparents, then aunts and uncles, then older brothers and
  sisters. They also need room and reach, and must not leave a young child of their own alone. The
  children join the relative's household and the relative walks over to fetch them, or simply keeps
  them if a crew has already brought them there. If the children are split up (one at school, say),
  the relative waits up to 2 hours for them to be together, then a foster carer comes instead.
- **Otherwise an emergency foster carer** walks in from the main road and stays with the children
  at home as one of the household. They bring no money and leave with none. They are never paired
  off, never leave home for work, and never count as one of the family.
- **When a parent is home again**, the stay ends:
  - the children rejoin their own household, and the parent fetches them from the relative's once
    they are together there;
  - a foster carer goes back to the towns. If they are turned back on the way, they try again an
    hour later.
- **If no grown-up of theirs comes back:**
  - a relative who took them in keeps them as guardian (whoever is looking after them by then);
  - a foster carer stays until the relative who will take them in, from the villages or the region,
    is coming. That covers the county road being shut.

Until the carer arrives, the crews' and the hospital's care covers the children as before. A foster
carer on the way does not end that cover.

## Review

Two code reviews (medium) found 14 edge cases, all fixed:

- children going home from a third household;
- the bereavement take-in where the children are already at the relative's;
- a foster carer sent while children were apart;
- the foster carer ending the crews' cover early;
- two stays on one household;
- a leaving foster carer counted as family;
- children on the way when a parent got home;
- a foster carer leaving before a relative was coming;
- a foster carer turned back on the way out;
- a foster carer courting or leaving home;
- children apart at the end of a stay;
- a guardian fetch planned to the towns;
- waiting forever when children are apart;
- a carer who died mid-stay.

Four of these have their own tests, each seen failing before its fix. The other ten are covered
only by the two end-to-end runs.

## Limits

- No allowance is paid to foster carers, and no social worker visits.
- A relative's wages go into the household they are staying in.
- The children's school is not changed during a stay.
- A foster carer is counted as a resident while staying.
