# Section 53: the junction editor (G3, T-30 and T-31)

Source: T-30 G3: "edit individual approaches and add/remove crossings without rebuilding roads;
validate invalid combinations, preview/commit/cancel, reset/undo, road geometry edits and saved
manual overrides, including a save during an active phase/transition." T-31 G3: "inspect cause and
compare fixed-demand junction safety after edits; toggle harm without erasing existing outcomes."
SYS-02's editable junctions: preview changes, affected movements, crossing accessibility,
potential queues and route impacts; estimates kept apart from what was observed; manual overrides
never silently overwritten; road geometry edits keep the overrides that still apply and flag the
ones that need a look. The G3 gate row names intersection editing (T-30) among the tests that
must pass.

Before this section every junction key (G, Z, L, K, Y, T) changed the junction at once, one
control at a time, with no preview, no undo and no record of what an edit did.

Status: merged (PR #57, 290eedc). Evidence: `evidence/sec53_junctions/junctions_report.md` (15 of 15), the two
saves beside it, and `junction_draft.png`. Tests: `crates/sim/tests/jedit.rs` (17) and the
game's `jedit_tests` (8). Run it: `cargo run --release -p ec_headless -- junctions`.

## Design

### A plan, applied whole

`JunctionPlan` is every control at one junction: each arm's sign, each arm's crossing, the banned
turns, the traffic lights and their signal plan (shortest and longest green). `World::junction_plan`
reads what a junction has now; `default_plan` is what a reset would give. One command,
`EditJunction { plan }` (journal tag `jedit`), applies a plan as one change: it is checked whole,
and either every control changes or none does. Lifting a ban comes before adding one, then signs,
crossings and lights, so a plan never fails half way through an order that would have worked; if
a new ban is refused (it would cut a home off), the world is put back exactly as it was.

Refused, with the reason, before anything changes:

- arms stale: the junction gained or lost an arm since the plan was made ("look at it again");
- more than two arms with priority (only the main road's two arms can have it);
- a zebra at a lit junction (make it a signal crossing, or keep the signs);
- greens outside 5 to 120 seconds, or the longest shorter than the shortest;
- a signal plan without lights;
- an arm with every turn out of it banned;
- a ban that would leave a home with no way in or out by car (the existing ban check, run on the
  plan as a whole).

Accepted with a note: no arm with priority (an unmarked crossroads: everybody gives way), one arm
with priority, a signal crossing without lights (a pelican crossing on its own), and the signs kept
under lights (they apply when the lights are off).

The plan's price comes from Section 24's public works: new lights and every newly fitted signal or
zebra crossing in one quote ("traffic lights and 2 signal-controlled crossings at the junction of
..."). Fitted stays fitted: taking lights out and putting them back does not pay twice.

### Preview, then commit or cancel

`World::preview_junction(plan, estimate)` says, without changing anything:

- **Changes**: each control that changes, in words;
- **Movements**: the movements whose rules change (who now gives way, who stops, what is banned);
- **On foot**: crossings changed, and whether every arm can still be crossed;
- **Drives**: drives between homes and the towns that get longer, and by how much (only when the
  bans change);
- **Cost**, and **why it would be refused**: the real command is run on a copy of the world, so the
  preview is refused exactly when applying would be;
- **Estimate** (on request): the next 30 minutes of the village's own traffic run twice on copies,
  once as it is and once with the plan, and both shown side by side: through, mean and longest
  wait, longest queue, people crossing on foot and their kerb wait, and tight gaps. It is labelled
  an estimate in the panel. Because the simulation is deterministic, it is exactly what then
  happens if nothing else changes; the report checks this.

### Undo, reset and the record

The game's undo is the plan the junction had before the edit, applied as another `EditJunction`;
redo is the plan applied. Undo and redo reach only the junction that is open. An undo after a road
edit at that junction is refused (the arms are not the same) and kept, so it works again once the
roads are as they were. `T` drafts the automatic defaults; `T` then `Enter` puts a junction with the
player's controls back on automatic (a reset), even where its controls are already the defaults'.
Changing one control on its own (the older one-at-a-time commands, still used by scripts and the
demo village) also clears the junction's flags and rolls its watch over.

Each edited junction is watched from its first edit (`jedit` save chunk): the panel shows what was
seen since the last edit and in the window before it (through, waits, queues, people on foot,
tight gaps), so the effect of an edit is observed, not only estimated. Before the first edit the
junction's all-time counts are shown, said to be all-time.

### Road edits keep and flag

When roads change at a junction with the player's controls, `refresh_junctions_reviewed` keeps
every control whose arm, crossing or turn is still there (IDs are kept when an arm is split or
extended) and flags, in the panel, what needs a look: a new arm (with the automatic Give Way it
got, and whether it joined the lights' cycle), an arm that went (with the sign, crossing and bans
that went with it), and a banned turn that became a U turn. The controls are never silently
replaced. `Enter` with no draft marks a flagged junction looked at.

A junction that is removed and later comes back (two arms, then three again) now gets the
automatic defaults. It used to come back still marked as the player's, with no main road.

### Tight gaps (T-31: compare safety)

A tight gap is a vehicle entering the junction a second or less after a vehicle on a conflicting
movement left it, or a vehicle and someone on foot on the same crossing within a second of each
other. This is post-encroachment time (PET): FHWA's Surrogate Safety Assessment Model defines it
as the time between the first road user leaving a position and the second arriving at it. We
measure it over the whole junction box, with one threshold (1 s), so it is coarse: it compares
set-ups under the same demand; it is not a crash rate.

### Inspecting a collision

The junction panel lists collisions within 25 m of the junction, with their cause (who, what
speed, the injury, what they were doing) and what the police made of it (their
investigation's outcome and reason). Turning harm off still keeps every outcome already
recorded (T-31's "toggle harm without erasing existing outcomes"); the report checks the
collisions, injuries and the police outcome three hours later are identical.

### The game

Click a junction (no tool). `G`, `Z`, `L`, `K`, `M`/`Y` and `T` now edit a draft: the panel marks
drafted controls with `*` and shows the preview under DRAFT PREVIEW. `Enter` applies the draft,
`Shift+Enter` runs the estimate (it can take a moment in a big place, so it runs only when asked),
`Esc` drops the draft, `Ctrl+Z` / `Ctrl+Shift+Z` undo and redo junction edits while a junction
panel is open. QA: `EC_INSPECT_JUNCTION=j EC_JUNCTION_DRAFT=lights` (or `stop`) opens a junction
with that draft estimated.

## Results

`ec_headless junctions`: 15 of 15 (about 1.1 s). The busy crossroads under the T-30 timetable,
03:30 to 06:00, the set-up applied as one plan at 03:30:

| Set-up | Through | Mean wait (s) | Longest (s) | Longest queue | Crossed on foot | Mean kerb wait (s) | Tight gaps, vehicles | Tight gaps, on foot |
|---|---|---|---|---|---|---|---|---|
| Automatic defaults | 196 | 4.3 | 48 | 3 | 20 | 4.9 | 80 | 8 |
| Stop on both lanes, zebras across both | 196 | 5.0 | 45 | 3 | 20 | 4.9 | 88 | 8 |
| Pedestrian lights across the main road | 196 | 6.2 | 59 | 3 | 20 | 6.4 | 88 | 5 |
| Traffic lights, unmarked crossings | 196 | 17.9 | 46 | 4 | 22 | 1.4 | 2 | 6 |
| Traffic lights with a green man on every arm | 196 | 23.5 | 62 | 5 | 21 | 5.3 | 1 | 6 |

Every driver and everyone on foot arrived under every set-up, and every control was obeyed every
minute.

In the generated region (seed 52), lights at its busiest junction (Fore Street and Pump Lane, 140
vehicles from 08:30 on day 2): the estimate and what then happened agree exactly. Mean wait 53.0 s
to 72.1 s, longest wait 251 s to 93 s, longest queue 19 to 47.

## Findings

1. **Stop signs do not make this crossroads safer by our measure.** A Stop sign adds a dwell at the
   line, then the driver takes the same gaps as under Give Way: 88 tight gaps against 80. Only
   lights separate conflicting movements (2 and 1).
2. **Lights cost time here.** Under this demand lights multiply the mean wait four to five times;
   in the region they lengthen the mean wait and the queue but cut the longest wait (nobody waits
   four minutes for a gap). Neither is a bug; it is what a player should weigh.
3. **Lights still leave a tight gap now and then.** A right turn begun on the last second of green
   takes 4 s to clear; the next green comes 5 s later, so the next driver can be in the box a
   second after it left.
4. **A revived junction came back with no main road.** Fixed (see above).

## Independent review

`/code-review medium 57` found 10 things. Nine were reproduced by a failing test and fixed:

1. Shift+Enter could crash the game: estimating a plan that changes nothing at a flagged junction
   nobody was watching (the "looked at" path started no watch on the copy). Both copies now count
   from the same fresh window.
2. `K` at a junction without lights left an empty draft behind; a draft that changes nothing was
   recorded as an edit to undo.
3. A refused undo was thrown away; it is now kept.
4. Shift+Enter and `Ctrl+Z` reached a draft or an edit at another junction; they now stay with the
   open one.
5. Looking at a flagged junction whose controls happened to equal the defaults put it back on
   automatic controls; looking now keeps the player's controls.
6. An arm that came and went again left a stale "new arm" flag; flags now go with their arm, and an
   arm that came and went since the player last looked leaves nothing to flag.
7. The one-at-a-time control commands left flags and the watch window as they were.
8. The first edit at a junction already being watched threw away what was seen before it.
9. The panel did not show a ban the draft lifts ("Allowed again").

The tenth (the preview could say "every arm can still be crossed" with fewer crossings than arms)
cannot happen: every live arm always has a crossing record, unmarked by default.

## Limits

- Tight gaps are a coarse surrogate (box-level PET, 1 s): for comparing set-ups only.
- A junction is the player's or automatic as a whole; there is no per-arm flag.
- Only junctions with the player's controls get flagged after road edits; automatic ones take the
  defaults again, as before.
- The estimate matches what happens only while nothing else changes; the player's own later
  commands are the usual difference. It runs only on `Shift+Enter`, as at 10,000 people half an
  hour of traffic takes about two seconds to run, twice.
- The era check is wired in but never refuses: every control here (zebra 1951, lights 1927, Give
  Way and Stop 1965, signal crossings 1969) predates 1988, the earliest start.
- The game's junction undo history is not saved, and is separate from building placement's undo.
- No junction geometry editing (corner radii, lanes, stop-line positions); lanes and roundabouts are
  GP items due by G6.
