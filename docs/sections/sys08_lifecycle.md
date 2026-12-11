# Section 5: villagers' lifecycle (SYS-08 continued)

Source: PRD v0.18 SYS-08 (folk: life stages, households, family links). Builds on Section 3 (daily life) and
Section 4 (household money). Pace decided by Kevin on 2026-12-11: a villager year passes every 28 game days
(a week per season). Daily routines stay on the real clock.

## In this slice

1. A villager calendar: Spring, Summer, Autumn and Winter, 7 days each. The clock shows the season and the
   year. Everyone has a birthday (seeded per person; babies born here have their birth day) and ages by
   one year on it.
2. Ageing changes lives: at 17 a child leaves school and starts looking for work; at 67 a worker retires
   and their post reopens. Both are recorded in the person's history.
3. The nightly round at 02:00, when everyone is at home and well before households plan their day:
   birthdays, deaths and births, then 30 s later new couples, leaving home, homes for those waiting and
   who stays home with a baby. Split in two so no single tick carries it all in a large town.
4. Deaths. Each night everyone at home has a small chance of dying that rises with age (table below), at
   home and never while out. The cause is "old age" from 75, otherwise "a short illness". Their job
   reopens, they leave every list that names them, and they are remembered in the village archive. The
   family is told, and wellbeing drops (more for a partner, parent or child) and recovers over the
   following days.
5. Estates. A household left with no one pays its rent arrears first, then its savings are shared
   equally between the nearest family households (partner, children, wards, grandchildren, parents,
   brothers and sisters, guardians, grandparents, in that order) and the larder goes to the first of
   them. With no family the estate goes to the Crown. Every penny goes through the ledger.
6. Orphans are never left alone. If the last adult in a home with children dies, the nearest relative
   household with room and an adult who can come (parents, guardians, grandparents, then brothers and
   sisters) fetches the children the same night and they move in, with their share of the savings. With
   no such relative, an aunt or uncle arrives from the region, moves in and becomes their guardian.
7. Births. A couple living together (younger partner 18 to 44, older at most 50) with room at home has a
   yearly chance of a baby that depends on the children they have (10%, 12%, 6%, then 1%). The baby is due
   21 days (three quarters of a villager year) later and is born at home with a parent there, with family
   links to parents, brothers and sisters and grandparents.
8. Someone stays home with a baby: an adult without work stops looking; otherwise the lower-paid parent
   gives up work, with the reason recorded. Once there is no baby, they go back to looking for work.
9. Couples. Single adults (18 to 60) may meet someone in the village (12% a year), the closest in age
   within 10 years, not family, and within walking reach. One moves in with the other if they live alone
   and there is room (the roomier home first); otherwise they look for an empty home they can both reach.
   If none is free they keep looking every night and, after a year, keep their own homes.
10. Leaving home. A working adult (19 to 40) living with a parent may want a home of their own (25% a
    year). They take an empty home in reach, or wait; after a year with no home free they move away. A
    young adult (19 to 30) with no work in the village may leave to find it (30% a year).
11. Moving away is walked, not teleported: they give up their job and school place, walk to the regional
    road with their share of the household's savings, and leave the village there. Until they arrive they
    are still part of their household.
12. Nobody is deleted. People who died or moved away stay as records (the inspector shows "no longer in
    the village" and why); invariants check that they hold no job, no school place and no household.

## Fixed along the way

- `InviteHousehold` and newcomers: when the first two adults of an arriving family are 18 or more years
  apart, they are now a parent and a grown-up child, not a couple. In T-05 Sam Webb is Ruth's parent.
- The invariant check counted ledger references by scanning the ledger for each shipment (quadratic).
  It now counts once, which made the ten-year runs practical.

## Provisional calibration (easy to change)

| Item | Value |
|---|---|
| Villager year | 28 game days, 4 seasons of 7 days |
| Chance of dying per year | 0.2% at 0, 0.01% to 14, 0.04% to 24, 0.07% to 34, 0.13% to 44, 0.28% to 54, 0.65% to 64, 1.6% to 74, 4.5% to 84, 13% to 94, 33% after |
| Baby per year, by children so far | 10%, 12%, 6%, then 1% |
| New couple / leaving home / moving away for work per year | 12% / 25% / 30% |
| Relative arriving from the region brings | £500 |

## Evidence

- `ec_headless life` writes `life_report.md` (copy in `evidence/sys08/`): a 150-home village filled from
  the regional road, then ten villager years. 337 people became 407: 53 born, 27 died, 26 couples, 20
  moved away. Run twice from scratch with identical hashes; saved mid-run and continued to the same hash;
  6,696 hourly care checks with no child left without an adult; invariants pass every year.
- `crates/sim/tests/life.rs` (16 tests): everyone ages once a year; leaving school at 17 and retiring at
  67; a death with the estate passed to family; an orphan fetched by grandparents; a relative arriving
  from the region; a birth and a parent staying home; a couple moving in together; a couple waiting for a
  home then moving; a young adult moving away; leaving home into an empty home; an estate to the Crown;
  saves mid-life; the frozen fixture untouched; eight villager years in a 120-home town (nobody appears
  except as a baby at home or a walker from the regional road, care checked through every night and day,
  and everyone who moved away had a reason that fits their age, including some who left to find work);
  and from the PR review: a leaver turned back by a removed road stays and rejoins the household, and a
  baby on the way moves with a widowed parent who moves in with a new partner (the parent who died stays
  in the baby's family).
- `sim_folk` unit tests: the calendar, the mortality table and the birthday cache.
- T-05 (`evidence/sys08/t05_report.md`) still 15 of 15; T-07 (`evidence/sys09/t07_report.md`) still 14 of
  14. The frozen G0 fixture has no lifecycle: hash `9dbdd319df11ba21`, 23 of 23.
- Placeholder view (`--families`): the clock shows the season; the person panel shows birthday, family
  (with who died or moved away), expecting, waiting for a home or leaving; the village panel shows this
  year's and last year's events and the latest departures. Screenshots:
  `evidence/sys08_lifecycle_person.png` (Lily, 20, leaving after a year with no home free) and
  `evidence/sys08_lifecycle_village.png` (the year book after she left).
- Scale: `evidence/bench_cloud_container/ladder_sys08_life.md`. The night round was the slowest tick at
  10k (5.6 ms) and grew faster than the population; after the fixes it is 1.6 to 1.7 ms at 10k, and at
  30k the worst tick is the school pick-up again (15 to 18 ms).

## Known limits (honest list)

- Couples never separate. A widowed person can meet someone again like any other single adult.
- Residents have no recorded sex yet, so any two single adults can become a couple and any couple living
  together can have a baby. There is no adoption.
- Nobody moves into the village except through the newcomers tool and the relative fetched for orphans.
  A full village slowly loses its young adults.
- No illness, doctor or hospital: deaths are a yearly chance by age only. No funerals, graveyard or
  mourning beyond the wellbeing drop.
- Twins, pregnancies with complications and childcare outside the family do not exist yet.
- Retirement is at 67 for everyone. Pensions are the SYS-09 state pension.
- Birthdays and ages of people born before the game starts are drawn, not authored.

## Questions for the G1 gate (nothing waits on these)

1. Are the rates right for the feel you want? At these numbers a 150-home village grows about 2% a year
   and loses a few young adults each year once it is full.
2. Should couples be able to separate, and should anyone move into the village on their own (not only
   when the player invites newcomers)?
3. Funerals and a churchyard: worth adding with the church, or later with heritage?
