# Section 91: world statistics export (register L1: GP-091)

Source: PRD v0.18 SYS-28 launch register, workstream L1 (building and design tools):

- GP-091 World statistics export: "Export selected population, economy and transport metrics with
  dates, units and documented fidelity."

Systems: SYS-22 (files), with metrics from SYS-07 (people), SYS-09/10 (economy) and SYS-11/12
(transport).

Status: merged (register: built). Evidence: `evidence/s91_stats/` (`stats_report.md` 8/8,
`region_stats.csv`, `METRICS.md`, the game's own export `game_export.csv` and `stats_export.png`).
Tests: `crates/sim/src/stats_export.rs` (4), `ec_headless stats` (8 checks), game `stats_tests` (2).
Sim and headless suite 982 pass (before the review's added test), game 250.

## What is exported

`ec_sim::stats_export::METRICS` (append-only; ids are what a series joins on): 19 metrics.

- Population: residents, households, homes, empty homes, village jobs, village jobs filled, jobs held
  in the towns.
- Economy: council account, households' money (GBP, money of the day, from pence), shop sales,
  shop visits left empty-handed.
- Transport: roads, road length (m, along curves), junctions, cars (not those sold or scrapped),
  distance driven (km), bus boardings, left behind by a full bus, drives that could not set off.

Each row: `date,day,time,tick,group,metric,name,value,unit,kind,fidelity`. The date is the season
and year (quoted: it has a comma). Kind is `now` (a reading) or `total` (since the start).
Fidelity is `exact` (counted or summed from the simulation's own records; the panels show the same)
or `modelled` (an outcome of simplified rules; the note says which). `METRICS.md` beside the CSV
gives each metric's meaning, unit, kind and fidelity. Reading changes nothing in the world (checked
by state hash).

## In the game

Alt+F5 appends the chosen metrics, now, to this game's series beside the saves:
`stats/village_<seed>_<game>.csv` (header when new), and writes `stats/METRICS.md`. Alt+Shift+F5
chooses which: all, population, economy or transport. Exports appended over a game make a dated
series. A save opened from earlier than the series' last row starts a series of its own
(`..._from_dayD.csv`), so a series never goes back in time. A file there in another format is left as
it is. F5 alone still saves.

## Review

Code review (medium) found 2, both fixed test-first: exports from different games (or from an
earlier save) went into one file named by seed, so totals could go back; cars counted ones sold or
scrapped (and the report's check read the same list).

## Limits

- Exports are on demand; there is no automatic daily log in the save yet (a series is built by
  exporting as you play).
- One village's council (the first) for the account; other villages' councils are not split out.
