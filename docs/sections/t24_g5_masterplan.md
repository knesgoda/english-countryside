# Section 67: masterplan, kept land and phased building (T-24 at G5)

Source: T-24 (G5): "Draw nonbinding masterplan and reserve green belt/corridor, inspect
cost/access, bulk-edit grouped assets and phase construction; committed world unchanged until
validation/commit; local automation respects preserved area and policies." SYS-03
(masterplanning): "a nonbinding planning/blueprint layer distinct from committed world state.
Draw future road/rail/utility corridors, land reservations, green belts, conservation areas and
development footprints; preview cost, slope, access, service capacity and impacts. Plans may be
saved, revised, grouped, phased and applied when valid; do not charge or simulate construction
until committed. Support multi-select/group/align/nudge, reusable block and neighborhood
templates ... with preview and undo. Never sacrifice precision hand placement for bulk tools."

Status: merged (PR #72, 9d03ef3). Checks: `ec_headless masterplan` (14 of 14). Evidence: `evidence/t24_g5/`.
Tests: `crates/sim/src/masterplan_tests.rs` (18), the game's `plan_tests` (7) and `plan_view`
tests (4), and one region test.

## Design

- **The plan is its own layer** (`World::masterplan`, saved as its own part, `masterplan`, only
  once something has been drawn). A draft is the very command that would build it (a road, a
  building placed by quarter turns or at any angle, or zoned frontage), kept with a group and a
  phase (1 to 9). Drawing, editing and previewing touch nothing else: every other part of the
  save stays byte for byte the same, and a copy of the world given every command but the plan's
  is the same world hour by hour (both checked in the report). Drafts are not checked against
  the map when drawn, since a house may stand on a street that is itself still a draft; they
  are checked when previewed or built.
- **Commands** (all journaled, so a plan replays): `PlanWork { group, phase, work }` ("plan";
  group 0 starts a new one, "Group N"), `EditPlan { edit }` ("planedit": move, turn a quarter
  about the group's middle, copy elsewhere as a new group, set its phase, name it, take a group
  or one draft off, undo, redo), `BuildPhase { phase }` ("buildphase"), `SchedulePhase { phase,
  day }` ("phaseday"; day 0 unsets), `Reserve { kind, name, area }` ("reserve"),
  `LiftReserve { reserve }` ("unreserve").
- **Groups** move, turn and copy as one: a copy is a template (its drafts' points moved by the
  same amount, named "X copy", "X copy 2"). Turning is about the draft point nearest the
  group's middle, so four quarter turns give back exactly what was drawn. Built works stay where
  they are; only drafts move. The last 20 plan edits can be undone and redone; building a phase
  starts that history again, since built works cannot be undone.
- **Phases** are built in order, each all or nothing: the drafts go up on a copy of the world in
  the order they were drawn, each priced, checked and paid exactly as if the player had built
  it by hand (public works, grants, levies; the Creative subsidy, or the council's own money in
  Management), and the copy replaces the world only if every one went up. Otherwise nothing
  changes and the reason names the draft ("phase 4 not built: Fire station at (-643, 100) (draft 54) could not
  be: Alderfield Parish Council cannot afford it ..."). A phase set for a day is tried at 06:30
  that day and every day after until it can be built; while it waits the plan says why (an
  earlier phase not built, a council short of money, a draft the map no longer has room for),
  once, and again only if the reason changes (not just the figures in it); a phase left with
  nothing to build (its drafts taken off or moved) is no longer set. Building is instant
  once it starts, as all building in the game is for now.
- **Preview** (`World::plan_preview(phase)`): the phases up to one, built in order on a copy,
  so the preview is what building would do. For each draft its price or why it cannot be built
  (and whether that is money); for each phase its works and levy; for each council what it pays
  in public works, how much of that grants pay, the levies it takes on the new homes, and its
  money now and after; the homes added and, at the map's present household sizes, the people
  and school-age children they would bring, with the school places free now; and how far the
  farthest new home is on foot from a school, a shop, a surgery and a bus stop or station
  (sampled, at most 24 homes), and how many new homes have no way there on foot at all. The land
  is level everywhere for now, so there is no slope to show.
- **Land kept**, drawn as an outline of 3 to 32 corners (at least 100 m², sides not crossing):
  - *Green belt*: no new buildings by anyone, the plan and automation included, except farm
    buildings, bus stops and stations. This follows the National Planning Policy Framework
    (December 2024), paragraph 154: buildings for agriculture and forestry, and local transport
    infrastructure, are not inappropriate in the green belt. Roads, paths and railways may cross
    it; buildings already there stay.
  - *Land kept free* (a corridor or a site): no new buildings except the plan's own drafts
    when their phase is built, and houses on the plots of zones the plan made (the zones a
    phase makes are recorded with the plan).
  - *Conservation area*: zones left to themselves do not build there; the player's own building
    goes ahead (conservation areas control change rather than forbid it).
  Zoned plots that reach into a green belt or kept land are held (not built by anyone) until the
  land is lifted; plots in a conservation area are held from automation only. Lifting land keeps
  its record and its history line.
- **The check** (`World::masterplan_violations`, run with the world's invariants): drafts in
  order of id, in phases 1 to 9 and in a group that exists, only work that can be planned,
  nothing built in the future; group and kept-land ids unique; kept land a proper outline and
  not lifted before it was kept; schedules in order, for phases 1 to 9, with the daily check
  running while any is set; no phase left half built; the undo history at most 20 deep.

## The game

Ctrl+P starts planning (and brings the plan panel back if another panel is open; on the plan
panel it stops). While planning, the road, building and zone tools draw onto the plan in the
phase and group shown on the panel; nothing is built and nothing is paid. Drafts are drawn as
blue outlines with a cross through each building (the chosen group in yellow, other phases
faint), so a plan never looks like what is built. Kept land is outlined always and, while
planning, hatched with its own pattern: green belt one way, land kept free both ways,
conservation areas level, so the kinds can be told apart without colour.

On the plan panel: PageUp/PageDown the phase, Tab the next group (Shift+Tab a new one),
Alt+arrows move the group 1 m (Shift: 10 m), Alt+X turn it a quarter, Alt+C copy it to the
cursor, Delete take it off, Enter preview (Enter again builds the phase if neither the plan nor
the day has changed since), Shift+Enter build it tomorrow at 06:30 (again: no longer), G keep
land (green belt, kept free, conservation, then off; click corners, Enter or the first corner to
finish), Shift+Delete lift the kept land under the cursor, Ctrl+Z / Ctrl+Shift+Z undo and redo
plan edits.

## The report (`ec_headless masterplan`)

Seed 52 (Brackford and Alderfield) is lived in for two days. On day 3 at 09:00 the player puts
public works on the council's own money (Management, no start-up grant) and keeps land: a green
belt across the gap between the villages (Linnet Meadows, about 24 ha), a conservation area over
Brackford's old west end (Brackford Old Town, 65 buildings already there) and a corridor kept
free for a link road (Pump Lane link). They zone both sides of the lane west out of Brackford and
leave the zones to build themselves; the zones reach into the conservation area and the green
belt. Then they draw a masterplan:

1. Phase 1, Linnet Fields: a street north from the regional road with cottages and terraced
   pairs on both sides, facing it (23 drafts).
2. Phase 2, Linnet Fields North: a copy of it 230 m north as a template, first with nothing
   joining it on, then with a road that does.
3. Phase 3, Pump Lane link: the link road along the kept corridor and a bus stop on it.
4. Phase 4, Alderfield civic street: a new street at Alderfield with a school, a surgery and a fire
   station: about £3.3m of public works for a council with £1.6m. The Department for Education's
   basic need grant pays for the school (Alderfield has no school of its own); the fire station
   is still more than Alderfield has left.
5. By mistake, a cottage in the green belt, in a group of its own.

On day 4 they look at previews (the mistake flagged, phase 4 shown short of money with the
grant counted, the copy's homes shown with no way on foot to anything until the road joining it
on is drawn), take the mistake off, and try moves, turns, undo and redo. On day 5 they build
phase 1 and set phases 2, 3 and 4 for days 7, 6 and 8. On day 6 phase 3 waits (phase 2 is not
built yet); on day 7 at 06:30 phases 2 and 3 are built; on day 8 phase 4 waits, short of money,
said once and still waiting at the end. On day 8 they try to build by hand on kept land (refused
on the corridor and in the green belt; a road across the green belt allowed) and to build phase 4
(refused whole, the map unchanged); on day 9 they lift the corridor; on day 10 they build a plot
in the conservation area themselves. The world is lived in to the end of day 16: every hour its
invariants are checked and every new building checked against the land kept at the time; every
day it is saved and reopened and goes on from the reopened copy, while a twin goes on without;
until phase 1 is built, a third copy given every command but the plan's is checked to be the
same world every hour.

The 14 checks: land kept three ways with nothing on the map changed; the plan drawn with every
other part of the save byte for byte the same; zoned plots on kept land held; previews (costs,
grants, levies, money after, homes, people, school places, walks, the green-belt mistake);
access (the cut-off copy); group edits with exact undo and redo; phase 1 built whole and paid as
the preview said; the plan changing nothing until built; by hand on kept land, and a phase that
cannot be paid for building nothing; phases on their days, in order, waiting with the reason;
automation never building on kept land or in the conservation area; land lifted; saved and
reopened every day, the same as the twin and as the journal replayed; invariants every hour.

The game pictures (`evidence/t24_g5/`) are the same land and plan drawn on the region with
`EC_PLAN=1` (`EC_PLAN=2` builds phase 1 first): the whole plan, Linnet Fields with its copy
chosen, phase 1 built with phase 2 still drafted, and the three kinds of kept land side by side.

## Limits

- Drafts are roads, buildings and zoned frontage; no railways, fields, castles, junction edits
  or demolition on the plan yet, and no align or brush tools (the SYS-03 "advanced planning
  operations can follow the initial editing tools").
- A phase is built in one go, not over weeks; building in the game is instant for now.
- Castles, fields and rear extensions are not checked against kept land.
- One plan per map; drafts are not checked against one another until built.
- Access is measured on foot only, from up to 24 sampled new homes.
- The game's plan view is placeholder lines; the zoning tool's plot preview shows only for
  streets already built (zoning along a drafted street is drawn as its line until built).

## Review

An independent review (`/code-review medium 72`) found 10: 3 important and 7 small. All 10 fixed,
each first shown by a test that failed on the code as it was (the draft-street side by the game's
test, since the sim had no way to ask before the fix).

1. (Important) Zones left to themselves stopped for good if kept land held every free plot: the
   daily zone check ends when nothing is open, and lifting the land (or undoing it) never started
   it again. Lifting, undo and redo now start it if any zone builds itself.
2. (Important) A phase set for a day whose drafts were then taken off or moved waited forever
   ("nothing left to build"), checked every day. It is now no longer set, and the plan says so.
3. (Important) Frontage the plan itself zoned on its own kept land was held like anyone else's,
   so land kept for a development could not be developed by zoning. The zones a phase makes are
   now recorded (saved with the plan) and their plots are the plan's own: kept land free does not
   hold them (green belt and conservation areas still do, the latter from automation only).
4. Enter to build cleared the undo history of hand-built work even when the build was refused;
   now only when something was built.
5. The preview covers every phase up to the one chosen, but Enter built only that one (and was
   refused if an earlier phase was unbuilt). Enter now builds each phase up to it in order,
   stopping at the first that cannot be built.
6. A command's doc comment had slid onto the wrong command.
7. Hatching stopped after 400 stripes (3.2 km for a conservation area); wider land now gets its
   stripes further apart.
8. Moving to the next region kept the keep-land tool in hand with planning off.
9. Alt+C could not copy a group already built (the copy point was taken from unbuilt drafts
   only, and Tab skipped built groups); built groups can now be chosen and copied as templates.
10. Zoning beside a street still on the plan put the plots on the left whichever side was
    clicked; the side is now taken from the nearest street, drafted or built
    (`World::plan_frontage_side`).
