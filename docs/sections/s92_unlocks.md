# Section 92: custom unlock settings (register L1: GP-092)

Source: PRD v0.18 SYS-28 launch register, workstream L1:

- GP-092 Custom unlock settings: "Choose immediate content unlock or progression; distinguish
  fictional creative override from historical authenticity."

Systems: SYS-15 (eras: "relaxed creative availability", historically bounded availability) and
SYS-16 (modes are presets on one simulation; creative is first-class).

Status: merged (register: built). Evidence: `evidence/s92_unlocks/` (`unlocks_report.md` 8/8 from
`ec_headless unlocks`, pictures from the real game, `shots.sh`). Tests: `crates/sim/src/unlocks.rs`
(6), game `unlock_tests` (1). Sim and headless suite 989 pass, game 251.

## Two settings, kept apart

**When content opens (unlocks).** `SetUnlocks` (journal tag `unlocks`; Alt+F1 in the game):

- Everything at once (the default; every world before this section plays as it did).
- As the village grows: by the most residents it has ever had (a step once reached stays open):

| Step | Residents | Opens |
| --- | --- | --- |
| hamlet | 0 | homes, shops, pub, workshop, farm, streets, paths, signs, flood works, and anything in no step (content packs' own buildings) |
| village | 50 | school, church, surgery, bus stop, shop with flats, zebra crossings, gritting, GP service |
| large village | 150 | fire station, block of flats, traffic lights, signal crossings |
| town | 400 | station, tram stop, metro station |

A thing not open yet is refused with the step and the residents it needs, everywhere it can be
asked for: placing (and the placing ghost), the junction editor, replacing buildings, the
eyedropper. Switching back to everything at once is always allowed, and the message says it is the
player's choice, not the village's growth. What is already built stays either way.

**Whether it is history (authenticity).** The calendar's era modes (Section 70) already decide what
existed in a year. In relaxed (creative) mode anything can be built in any year; now each thing
built before its time is recorded as a fictional choice (what, the day, the year it was built in and
the year it really began). The village panel says "Authenticity: historical (everything built in its
time)" or "Authenticity: N fictional choices (built before their time); latest ...". Nothing is
refused for it: creative stays first-class.

Saved in an `unlocks` chunk only when used (mode, the peak, the fictional choices), so worlds that
never touch either save exactly as before.

## Review

Code review (medium) found 3, all fixed test-first: the junction editor's lights and crossings
skipped the unlock check and were not noted as fiction (now asked before the plan runs); replacing
buildings ignored the unlock steps; an older relaxed-calendar save, if damaged, could no longer be
rebuilt from its journal because the replay now notes fictions the save never had (the rebuild check
now leaves out the `unlocks` part when the save has none).

## Limits

- Steps go by residents only (not jobs, money or time).
- No per-item override list ("open just the school"): it is all at once or the steps.
- Fictional choices are noted from this section on; earlier ones are not found after the fact.
