# Section 83: modules for public buildings (register L1: GP-009)

Source: PRD v0.18 SYS-28 launch register, workstream L1 (building and design tools):

- GP-009 Modular public buildings: "Extend schools, hospitals, police and fire sites; modules add real
  capacity and cost without losing facility identity."

Systems: SYS-04 (services), SYS-11 (public buildings), SYS-16 (works), SYS-22 (persistence).

Status: merged (register: partial, police and hospitals have no sites yet). Checks: `ec_headless
modules` (7). Evidence: `evidence/s83_modules/` (`report.md`, pictures from the real game,
`shots.sh` that took them). Tests: `crates/sim/src/modules_tests.rs` (7), the report's own test,
and the game's `module_ui_tests`.

## Modules

A module is an annexe built onto the back of a school, surgery or fire station, behind any module
before it, up to three to a building. The building keeps its name, number, place, staff and pupils:
the school is the same school with more places.

| Module | On | Size | Adds | Price (2026, tuning) |
| --- | --- | --- | --- | --- |
| classroom block | school | 14 m by 8 m | 30 places on the roll | £3,000 a m² (£336,000) |
| consulting room | surgery | 6 m by 5 m | one more appointment in each slot | £3,500 a m² (£105,000) |
| crew room | fire station | 8 m by 6 m | 4 more on-call posts | £2,800 a m² (£134,400) |

The capacity is real: admissions, school sharing and grants read `school_capacity`; the surgery's
booking lets each slot take one appointment per room (a salaried GP or nurse practitioner sees
patients in the GP's hours); the station's roster fills up to its posts.

`AddModule { building }` ("module") and `RemoveModule { building }` ("unmodule", the last one
added) are builds: undoable, in the journal, quoted in Management (taking one off: a quarter of its
price). Saved in the chunk `modules`, only once one is built.

## Ground

The annexe is checked like a rear extension: not into another building or annexe, within a way's
clearance (a street's carriageway as designed, the building's own back door path included), a brook,
field, flood defence, the railway, a castle, a prop, a zoned plot or land the masterplan keeps. A
protected building takes no modules and keeps those it has until its protection is lifted.
Afterwards buildings, roads, paths, flood walls, fields, castles, the railway, a street widened by
design, a neighbour's rear extension, a zoned plot and earthworks all keep off annexes, naming them
("would run through Village school 1's classroom block: take it off first").

## In use

A module whose capacity is in use cannot come off: a school whose pupils would not fit, or whose own
pupils would not fit beside the places promised to the other village; a surgery with more appointments booked in one slot than rooms left;
a fire station whose crew is out on a call. A smaller crew room stands down those over the posts.

## In the game

Click a school, surgery or fire station: its panel shows its modules and what the next would add
and cost. **Alt+M** builds the next, **Alt+Shift+M** takes the last one off (M alone is still the
market or fête). Annexes are drawn as light boxes behind the building, every other one a little
lower so a stack reads as separate blocks.

## Limits

- Police and hospitals have no sites in the game yet; their modules come with them.
- Modules are built at once, like other builds; watching them go up is GP-010.
- The consulting room's clinician has no running cost yet (the practice's budget comes with the
  health economy).
