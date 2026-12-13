# Section 65: the G4 region played through, and the launch register brought up to date (T-33 at G4)

Source: T-33 (G3 to G6): "Track each of the 75 launch GP IDs with owner, design, implementation,
minimum acceptance, evidence, performance, save/reload and status. Exercise mixed tool edits,
realistic parking/transit, emergency and justice incidents, production chains/finance, optional
government ... in integrated fixtures. Check deferred additions are not required for Core or
launch behavior. All 75 pass before G6; no silent deferrals." SYS-28 launch workstreams L1 to L5.
The G3 review pack, recommendation 6: work through the register in gate order and report it at
each gate.

Status: in review. Checks: `ec_headless t33g4` (13 of 13: the G4 region played through and lived
in for 14 days) and `ec_headless register` (75 items, no problems). Evidence: `evidence/t33_g4/`
(`t33g4_report.md`, `register_report.md`, two pictures of the slice at the end). Tests:
`crates/placeholder_view/tests/t33g4.rs` (the whole run), `crates/sim/tests/integrated.rs` (2),
one new test in `crates/sim/tests/emergency.rs`, three new register tests.

## The integrated run

`ec_placeholder_view::t33g4::run` takes the G4 region (seed 52 with Waterside, the T-12 review
scene) and does in one world what G3 and G4 built, as a player would:

1. Founds the map's ruined castle, restores it (Creative, at once), builds a footpath from the
   nearest street to its gate and reopens it as a museum at £10.
2. Places a cottage exactly on a street near the castle, facing it (the first free spot going
   round the castle), and raises its ground floor 30 cm.
3. Begins a two-storey rear extension on a lived-in house.
4. Asks for wildlife journal notes; on the first evening names the first two animals seen out.
5. Holds heavy rain from noon on day 3 for six hours, then lets the weather go.
6. On day 5, previews switching public works from Creative to Management, then switches.

Then the region lives for 14 days. Every ten minutes every world invariant is checked (people,
children's care, cars, money, buses, trains, emergencies). Every hour the view's own code works
out what it would draw (wild animals from four distances, collision scenes) and the world's hash
is compared before and after. Every day the world is saved and reopened, and the play-through
goes on from the reopened copy, while a twin goes on without ever being reopened. At the end the
two must be the same world, and so must the whole journal replayed on a blank map.

The 13 checks: every step accepted; no invariant problem in 2,016 checks; 14 reopenings, each
the same world; the same as the twin; the same as the replay; the view changes nothing; the
castle open with visitors paying (1,600 in); names kept; the roads wet and dry again; every
collision scene cleared; the extension finished; the Management switch; the region lived
(households and residents grew, 5,996 fuel payments). About 1.6 s a game day, 27 s in all.

## What it found: three defects, each a failing test first, then fixed

1. **A child at home with no school place held up the school run** (day 9 of an early run). A
   mother at home with her three-year-old (who has no school place) had to collect his brother
   and sister. The rule that stops a grown-up walking away from a small child made her wait,
   give up after 90 minutes and replan; the children were fetched only when the other mother came
   home at 18:42, after the school's late care had closed. Now a young child at home with no
   school place goes along on the school run, both ways. Test:
   `every_child_is_looked_after_for_ten_days_in_the_region`.
2. **A lane dug up on a school afternoon left 59 children at school overnight** (day 11). A burst
   water main closed Pump Lane from 14:20 to 19:15, cutting homes off from the school and the
   station. Parents trying to collect gave up ("the way is closed"), parents in the towns could
   not come home by train and stayed there, and nobody went back once the lane reopened. Now:
   - Someone going home or collecting children whose way is shut only for now (works, flood
     water, deep snow) waits where they are and tries again every quarter of an hour, as people
     already did for flood water on their way home.
   - Someone in the towns whose walk from the station is shut only for now waits in the towns
     and tries again, as drivers already did.
   - The school keeps a child past its hours while a grown-up of theirs, held up today by a way
     shut for now, is still to fetch them (as a school does with a child not yet collected).
     This is the only new excuse in the care check, and it needs a held-up record from today.
   - The check that everyone working in the towns has a car, bus or train now counts a stop or
     station cut off only for now, as school places already did (Section 33).
   Test: `a_lane_dug_up_on_a_school_afternoon_leaves_no_child_behind` (no invariant problem to
   the next morning, and no child still at school at 21:00).
3. **A child treated at a collision scene walked on alone** (day 15). Sidney Ellery and Ivy, 8,
   were hit on the way to the shop. Ivy's minor injury was treated at the scene and she "went on
   her way", to the shop, alone, while her father lay waiting for the other ambulance; her other
   parent was at home. Now a young child who would go on with no grown-up of theirs going with
   them (theirs being still down, taken away or dead) is taken by the crew to their family: home
   if a grown-up of theirs is there, else wherever in the villages one of them is, else home,
   where the crew wait with them until one comes. The ambulance that treated them takes them; an
   unhurt child of someone taken away goes with the police if they are there, else with the
   ambulance. The grown-up they are taken to waits for them rather than leave. Test:
   `a_child_treated_at_the_scene_is_taken_to_their_family`. In the final run it happened once:
   "Ambulance 2 took Mabel Ingram to their family at Parish church 1", handed over five minutes
   later.

## The register

- Every item now names its SYS-28 workstream, checked against the PRD: L1 tools (21), L2
  mobility and safety (24), L3 management (19), L4 places and visitor economy (11). L5 launch
  readiness is the pass over all 75. The report counts each workstream by status.
- Two new rules: an item past "not started" must say what is left (not the placeholder "design
  and build before G6"); and no item may name a post-launch addition (GP-064 to GP-085) anywhere,
  so launch behaviour never leans on one.
- Brought up to date with G4: GP-024 "Drive around your city" is partial (riding a train or bus
  from a window seat, Section 61; next: driving one yourself); GP-089 "Street View photography"
  is partial (the street-level eye and the review run's pictures saved with where and when,
  Sections 61 and 62; next: a player photo mode); GP-096 adds the G4 view of named animals
  (Section 64). GP-001, GP-020 and GP-022 cite the integrated run.
- Now: 59 not started, 14 partial, 2 built, 0 passing.

## Limits

- One region, one play-through, two weeks. Parking, justice beyond collisions, production
  chains, optional government and coastal leisure are for later integrated fixtures as their
  launch items are built (G5, G6).
- A child taken to their family by an ambulance carrying a badly hurt parent rides along on the
  way out of the village (provisional; the police take them when they are there).
- A crew with no grown-up of the child's to hand over to waits at the door, however long.
- The school keeping a child past its hours is not costed or noted on the school.
- The run's pictures are of placeholder art (G4 art waits on the G3 pack's answer).
