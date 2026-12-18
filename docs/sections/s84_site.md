# Section 84: watching building works (register L1: GP-010)

Source: PRD v0.18 SYS-28 launch register, workstream L1 (building and design tools):

- GP-010 Construction observation: "Show appropriate equipment, scaffolding and workers for staged
  projects; instant mode reaches same valid final state."

Systems: SYS-03 (buildings), SYS-09 (works), SYS-16 (delegation and power), SYS-22 (persistence).

Status: merged (register: built). Checks: `ec_headless site` (7). Evidence: `evidence/s84_site/`
(`report.md`, pictures from the real game, `shots.sh` that took them). Tests:
`crates/sim/src/site_tests.rs` (7), the report's own test, `site_view` tests and the game's
`shift_eight_finishes_the_works_at_once_in_creative_only`.

## What a site shows

Staged works (Section 54: a rear extension, a door and stair of the household's own, a shop fitted
out below) now have a site, worked out by `World::works_site` from the project as it stands. Nothing
new is saved: a loaded game shows the same sites.

| Part | When | Where |
| --- | --- | --- |
| Stage line | while the works are running or paused | the panel: "rear extension, 2 of 8 days done (25% done)" |
| Extension walls | an extension phase, once begun | the new footprint, rising 2.8 m over the phase's days (at least 0.3 m) |
| Scaffolding | round the extension's three outer sides, 1 m out; at the front for a new door and stair | poles every 2 m or less, lifts every 2 m, a brace |
| Skip | once the works have begun | the front garden |
| Pallet of materials | materials on order or in use, until the last day | the front garden |
| Mixer | while walls go up | behind, beside the extension |
| Builders' van | while builders are on site | at the kerb |
| Builders | 08:00 to 16:00 on a working day, not paused, crew here | at their jobs, moving each hour |

The crew is three for an extension or a whole conversion, two for a door or a fit-out. When the
works wait for builders who are at another site ("they are at 4 Market Street"), nobody is shown.

## Finish at once

`FinishProject` (journal tag `finishnow`, Shift+8 on the panel) does the rest of a project now, in
Creative only, by the same steps the days would take: materials, each phase begun, each day worked
and paid, each phase finished. It runs on a copy of the world and only keeps it if the works end, so
a works that cannot go on (no money, paused) changes nothing and says why. If the council's builders
are at another of its sites, they are lent for the instant finish and are back there after. The report
checks that finishing at once and waiting the days give the same building, household and bill. It
is undoable like the other build commands.

Review (/code-review medium): 1 found and fixed test-first: finishing at once was refused while
the crew was at another site.

## Limits

- The figures are placeholders drawn as lines (poles, rails, boxes, hi-vis figures); the art comes
  with the asset pipeline.
- Only the Section 54 staged works have sites. Ordinary placement is still instant (as the PRD's
  Creative mode allows); public modules (Section 83) and castle restorations show their own
  progress, not a site.
- Builders do not walk to and from the site; they appear at 08:00 and leave at 16:00.
