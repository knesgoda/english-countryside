# Section 65: the G4 region played through, and the launch register brought up to date (T-33 at G4)

Source: T-33 (G3 to G6): "Track each of the 75 launch GP IDs with owner, design, implementation,
minimum acceptance, evidence, performance, save/reload and status. Exercise mixed tool edits,
realistic parking/transit, emergency and justice incidents, production chains/finance, optional
government ... in integrated fixtures. Check deferred additions are not required for Core or
launch behavior. All 75 pass before G6; no silent deferrals." SYS-28 launch workstreams L1 to L5.
The G3 review pack, recommendation 6: work through the register in gate order and report it at
each gate.

Status: merged (PR #69, 2803cb9). Checks: `ec_headless t33g4` (13 of 13: the G4 region played through and lived
in for 14 days) and `ec_headless register` (75 items, no problems). Evidence: `evidence/t33_g4/`
(`t33g4_report.md`, `register_report.md`, two pictures of the slice at the end). Tests:
`crates/placeholder_view/tests/t33g4.rs` (the whole run), `crates/sim/tests/integrated.rs` (3),
one new test in `crates/sim/tests/emergency.rs`, three new register tests, and five tests from
the review (`emergency::section65_review*`, `folk::section65_review`).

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
     This is the only new excuse in the care check, and it needs a hold-up on the way to this
     fetch (since they were due to set out for it, less two hours).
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

## The independent review: ten findings

`/code-review medium 69` (Codex is still out of credit) gave eight important findings and two
nits. Each was shown first by a failing test where one could be built, then fixed (six of
them); one was declined:

1. A crew stopping at a family's door on the way from a scene let out anyone living there, so a
   badly hurt parent aboard with their child was left at home "home from hospital". Now only a
   crew bringing someone home lets people out without a drop. Test
   `the_badly_hurt_parent_stays_aboard_at_their_childs_door`.
2. With every grown-up of the child's in hospital, the crew waited at the door for ever. Now
   they leave the child at home, where others look after them (the care rule's provisional
   carer), and while they wait they follow a grown-up who turns up elsewhere in the villages.
   Test `the_crew_do_not_wait_forever_when_the_family_are_in_hospital`.
3. A child was taken from a slightly hurt parent who was about to be seen to. Now only a
   grown-up taken away (badly hurt, aboard, in hospital or dead) counts, and a slightly hurt
   child and grown-up go on together: whoever is seen to first waits for the other. Test
   `a_slightly_hurt_child_stays_with_their_slightly_hurt_parent`.
4. Declined: "the ambulance that treated a slightly hurt child should hand them to the police
   if they are there." That ambulance has nobody else aboard and leaves at once; the police stay
   at the scene to investigate, so the child would wait in the police car for 20 minutes or so.
   The police take a child only when the ambulance is taking a badly hurt grown-up.
5. A blocked fetch only waited. Now the family also plan again, once, so a relative who can get
   there may go instead (in the lane test seven grown-ups were handed a fetch this way and
   three of them got through without waiting); no separate test.
6. The school's keeping a child was excused by any hold-up in the last 24 hours. Now only one on
   the way to this fetch counts. Test `only_the_wait_now_excuses_a_child_kept_at_school`.
7. A parent waiting for the crew to bring a child would not leave even to fetch other children.
   Now fetching or taking children is never held, nor is anyone when another grown-up of the
   child's is in, and the wait lasts at most half an hour. Test
   `a_parent_still_goes_to_fetch_another_child`.
8. A young child at home with no school place could be put on two grown-ups' outings at the
   same time (to the doctor with one, on the school run with the other). No such case turned up
   in eight days of the region or 28 days of the dense district, so there is no failing test; the
   planner now keeps the child on one outing where two overlap (an appointment of the child's
   own first, then the earlier), and `a_child_at_home_is_led_by_one_grown_up_at_a_time` watches
   for it. (A first try, one grown-up per household taking such children out, made a parent in
   the dense district miss a GP appointment, and was dropped.)
9. Nit: the reason given in the towns named the first station in the timetable whose walk was
   shut, not the nearest. Now the nearest.
10. Nit: the rain picture was taken a day after the rain; now as it stops (Day 3 18:00). The
   extension's depth (3 m) is in the report.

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
  way out of the village, a short detour with the patient aboard (provisional; the police take
  them when they are there).
- With every grown-up of theirs in hospital, a child left at home is looked after by "others",
  as the care rule already had it; no neighbour or social worker is modelled yet.
- The school keeping a child past its hours is not costed or noted on the school.
- The run's pictures are of placeholder art (G4 art waits on the G3 pack's answer).
