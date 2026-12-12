# Section 26: funerals and the churchyard (heritage part 1; SYS-08, SYS-14; G1 decision 6)

Source: G1 decision 6 (Kevin, 11 December 2026: "follow all your recs"): "Funerals and a churchyard
come with heritage, when the church is built." The PRD's community calendar (SYS-08) lists
funerals among the events residents attend; GP-070 ("individual funeral services ... named graves
use stable deceased IDs and family links") is in the post-launch register (FD-28). This section
brings a plain version of it forward under decision 6; processions, wakes and memorials stay with
GP-070.

Status: merged (PR #29, 6250c4a), after one review finding fixed (a family re-planned mid-service now stay to the end and keep the day off). Evidence: `evidence/sys14_funerals/funerals_report.md` (12 of 12) and
`evidence/sys14_funerals_church.png` (the church panel ten minutes into a funeral). The report run
also writes `funerals_service.ecsave` (5 MB, not kept in the repository). Tests:
`crates/sim/tests/funerals.rs` (6). Run it: `cargo run --release -p ec_headless -- funerals`.

## Design

A new journaled command, `SetFunerals { on }` (journal tag `funerals`), off by default: every older
world, fixture and save is unchanged (no `funerals` chunk). A new `--blank` or `--families` game
village turns it on.

1. **A church you can build.** `ec.church`, a parish church (10 m by 24 m) with a verger, is in the
   building catalogue (B). It is built and paid for by the diocese, so in Management it costs the
   parish nothing and carries no levy. Sunday morning service was already there for any church.
2. **A funeral for everyone who dies.** About three weeks after a death (38 h 40 min at a villager
   year every 28 game days), at the first weekday 11:00 or 13:30 after that. It is held at the
   parish church, the church nearest the home that the household could walk to and that is not shut
   by a flood; with no such church, at the crematorium or cemetery in the towns.
3. **The family go.** The household the person lived in and their relatives in the village, adults
   and teenagers. Young children stay with whoever looks after them. Mourners take the day off
   work, teenagers miss school, and each makes the journey there and back like any other trip
   (walking, driving, or the bus to the towns). Those going to the towns need a way there: a car
   to hand or a bus stop near home; anyone without one is told why and stays home. Who was there
   is counted when the service starts, and everyone who was not has a reason. A family whose day
   is re-planned part way through (a missed bus, a flood) stay to the end of the service and keep
   the rest of the day off.
4. **Burial or cremation.** One in five is buried and four in five are cremated in the towns after
   the service. A burial is in the churchyard of the church that held the service if there is
   room. A partner who already lies there alone is joined in the same grave. Otherwise the burial
   is in the cemetery in the towns. Graves are numbered in each churchyard and keep the name, age,
   date and resident ID of everyone in them.
5. **The estate pays.** With the village accounts on, the bill (the funeral director's simple
   cremation or burial, plus the church's fees) is paid from the household's money at once, before
   the estate passes on. Whatever it cannot cover is met by family beyond the village or a Funeral
   Expenses Payment, and recorded.
6. **Panels.** The church panel shows the churchyard ("Churchyard: 5 grave(s) of room for about
   1125"), a funeral under way, funerals to come, and the latest graves with names. The village
   panel counts funerals, burials, cremations and how many of the family were there.

## Figures and sources

| What | Figure | Source |
|---|---|---|
| Death to funeral | about three weeks (38 h 40 min of game time) | Golden Charter, April 2026, citing National Association of Funeral Directors surveys |
| Cremation rate | 80.25% (so 19.75% buried) | Cremation Society, British Islands 2024 (provisional) |
| Simple attended cremation | £3,518 | SunLife Cost of Dying report 2026 |
| Simple attended burial | £4,758 | SunLife Cost of Dying report 2026 |
| Funeral service in church | £244 | Church of England parochial fees 2026 (via Law & Religion UK) |
| Burial in the churchyard after a service in church | £390 | Church of England parochial fees 2026 |
| Graves a hectare | 4,500 (4,000 to 5,000) | London Assembly burial space study |
| Churchyard burial ground | 2,500 m² (about 1,125 graves) | game figure (provisional) |
| Service, committal | 40 min, 20 min | game figures (provisional) |

## Results

`ec_headless funerals`: 12 of 12 checks. The lifecycle town (150 homes, the `life` report's seed)
with a church beside its spine street ran ten villager years, checked every hour:

- 27 people died, all 27 had a funeral (26 held, 1 still to come at the end), all at the parish
  church, each at the first weekday slot at least 38 h 40 min after the death.
- 43 of 44 family expected were in church when the service began; the one who was not was no longer
  in the village. 5 mourners were there during their working hours and 1 teenager on a school day.
- 5 burials, all in the churchyard, each in a numbered grave with their name; 21 cremations.
- £80,772 paid from estates (matching the ledger to the penny), £28,952 met by others; 16 of 27
  estates paid in full.
- No child was left without an adult in 6,697 hourly checks; no invariant broke in 280 daily sweeps.
- The same town without a church held all 26 of its funerals in the towns; 41 of 44 family got
  there by car or bus; 2 could not pay the bus fare and 1 was no longer in the village.
- Deterministic, and the same through a save half way.

Regression: all 20 earlier reports and their saves are unchanged with funerals off, apart from
wall times.

## Limits

- No hearse, procession or wake: the coffin is with the funeral director beyond the map, and
  mourners go home after the service.
- Friends and neighbours do not come, only family; young children stay at home or at school.
- A grave is recorded when the funeral starts, not at the committal.
- Ashes are not interred in the churchyard; old churchyards that are already full or closed are
  not modelled. A new churchyard starts empty.
- The churchyard has no drawn ground yet: the placeholder view shows the church box only, and the
  graves are in its panel.
- Fees go out of the village (to the diocese); the parochial church council keeps no account.
- Mourners do not grieve any differently for having been there.

## Next

Heritage part 2: eras and prices scaled by era (G1 decision 1), then building history and condition
(SYS-14: construction year, style, fabric, repairs) for restoration.
