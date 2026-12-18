# Section 93: construction speeds (register L1: GP-093)

Source: PRD v0.18 SYS-28 launch register, workstream L1:

- GP-093 Multiple construction speeds: "Instant, accelerated and realistic construction modes
  preserve consistent resource and occupancy outcomes for chosen mode."

Systems: SYS-03 (construction), SYS-09 (economy), SYS-16 (modes are presets on one simulation).

Status: merged (register: built). Evidence: `evidence/s93_build_speeds/` (`buildspeed_report.md`
7/7 from `ec_headless buildspeed`). Tests: `crates/sim/src/build_speed.rs` (1), castle test
`castle_works_follow_the_building_speed_at_the_same_price`, game
`alt_shift_f1_cycles_building_speed_not_unlocks`. Sim and headless suite 991 pass, game 252.

## The three speeds

`SetBuildSpeed` (journal tag `buildspeed`; Alt+Shift+F1 in the game cycles it):

| Speed | Each phase | Notes |
| --- | --- | --- |
| realistic (default) | its full days | every world before this section plays as it did |
| accelerated | a quarter of its days, rounded up, at least one | |
| instant | finished as it begins | works that cannot finish at once (held up) go on at the accelerated pace |

What changes is time only. The price, how it is paid (phase by phase, by the same payer), the
materials and labour split, the homes, their units and who lives in them come out the same at every
speed: the report runs an extension and a shop below on Market Street at each speed and compares
them (£132,500 spent at each; the same two households, the same 32 residents).

It covers house works (extensions, shops below, doors, fit-outs) and castle restoration. Instant
castle works are paid in full at once (in Management the council must afford the whole plan, as
before). Works already under way keep the days they began with; a change applies to works begun
after it. Saved in a `buildspeed` chunk only when changed, so older worlds save exactly as before.

## Review

Code review (medium) found 2, both fixed test-first: castle restoration ignored the speed (now its
phases follow it, and instant restores it at once at the same price); instant works that could not
be finished at once fell back to their full days, slower than accelerated (now they go at the
accelerated pace).

## Limits

- Zoned plots that build their own houses (Section 51) and new buildings placed with the building
  tool appear at once, as before; the speed is for works projects.
- No custom multiplier: three fixed speeds.
