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

Status: in review. Checks: `ec_headless masterplan` (CHECKS). Evidence: `evidence/t24_g5/`.
Tests: `crates/sim/src/masterplan_tests.rs` (14), the game's `plan_tests` (4) and `plan_view`
tests (3).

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
  changes and the reason names the draft ("phase 4 not built: Fire station (draft 57) could not
  be: Alderfield Parish Council cannot afford it ..."). A phase set for a day is tried at 06:30
  that day and every day after until it can be built; while it waits the plan says why (an
  earlier phase not built, a council short of money, a draft the map no longer has room for),
  once, and again only if the reason changes (not just the figures in it). Building is instant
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
    when their phase is built.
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

REPORT

## Limits

- Drafts are roads, buildings and zoned frontage; no railways, fields, castles, junction edits
  or demolition on the plan yet, and no align or brush tools (the SYS-03 "advanced planning
  operations can follow the initial editing tools").
- A phase is built in one go, not over weeks; building in the game is instant for now.
- Castles, fields and rear extensions are not checked against kept land.
- One plan per map; drafts are not checked against one another until built.
- Access is measured on foot only, from up to 24 sampled new homes.
- The game's plan view is placeholder lines.

## Review

REVIEW
