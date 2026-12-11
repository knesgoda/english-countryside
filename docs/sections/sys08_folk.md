# Section 3: SYS-08 folk, households and daily life (Core slice for G1 / T-05)

Source: PRD v0.18 SYS-08, T-05 (G1), T-04 (G1, replay with a mid-trip resident).

## In this slice

1. Life stages from age: infants (0-2) need a carer all day; children 3-10 are escorted
   (3-4 nursery class at the school); 11-16 travel alone; adults 17-66; retired 67+.
2. Family links (`kin`): partner, parent/child, grandparent/grandchild, also across households.
   Arrivals come as plausible families (couple, family, single parent, single, retired, grandparents
   moving near family).
3. Household day planning at dawn (04:00-05:00, spread per household). This removes the midnight
   planning spike. The household plans together with relatives' households so care can be shared.
4. Care arrangements: drop-off and collection by a parent, a free adult, a grandparent, the school's
   breakfast club (07:30) or after-school club (to 17:30), or as a last resort a parent who is late
   for work or leaves early. Every arrangement records its reason.
5. Joint trips: a carer walks with the children on the same route; nobody is spawned or teleported.
   A carer never walks away from a young child left with no responsible adult (they wait, with a reason).
6. Opening hours, capacity (pub, shop, church live occupancy; school roll) and weekdays (school Mon-Fri,
   job day masks). Destination choice: reachable, open, nearest, seeded tie-break.
7. Needs: food from the household pantry (1 unit per person per day, ledger sink "eaten"); the
   household stocks up at the shop; going without is recorded. Social life and church by personality.
8. Wellbeing: bounded 0-100, time-smoothed, individual, with the factors that explain it.
9. Itinerary: planned and actual times, with reasons for anything missed. Exception history.
10. Replanning: when a care trip fails or a road removal turns a carer back, the household and its
    relatives replan from where everyone actually is.
11. `InviteHousehold` command (GP-064 starting point): a chosen household arrives from the region.
12. T-05 fixture (`ec_headless t05`): parent wakes, takes child to school (breakfast club), works,
    visits the pub, collects the child from the grandparent, shops, goes home; and a disrupted day.

## Not in this slice (later)

- Rail cancellation in T-05 (needs SYS-10 rail). The disrupted day uses a road removal instead.
- Births, ageing, deaths, partnerships, emigration (needs a decision on calendar pace).
- Community calendar (fete/market), wages and prices (SYS-09), illness (SYS-27).

## Status: built (Section 3 PR)

Everything in "In this slice" is implemented and tested. Evidence:

- `ec_headless t05` writes `t05_report.md` (copy in `evidence/sys08/`): 15 of 15 checks pass. Tom wakes
  06:59, walks Lily to breakfast club (07:44), is at the workshop by 07:52, has a pint at 17:02,
  fetches Lily from his parents' cottage at 18:00, they shop together and are home at 18:22.
  Disrupted day: Mill Lane is removed at 14:00, Joan cannot reach the school ("there is no walking
  route"), the family replans and Tom collects Lily from the after-school club at 17:05 ("plans changed").
  The lane is rebuilt at 21:00 and the grandparents collect again on Wednesday. Saturday: no school, no work.
- `crates/sim/tests/folk.rs`: care rule every five minutes in the frozen village, the hold rule (a single
  parent on an evening shift will not leave a five-year-old alone), invitation validation, hunger and
  wellbeing reasons with no shop, the working week, saves mid school run (T-04 style) and journal replay,
  the cached walking reach against a fresh search, a school run turned back by a road removal (the
  family replans), and retired newcomers becoming grandparents of a family already living there.
- Placeholder view: `cargo run --release -p ec_game -- --families` starts in the T-05 village with Tom
  inspected. The person inspector shows life stage, wellbeing and its reasons, family, today's plan with
  planned and actual times, and what went wrong. `P` steps through the people in a building or a family.
  Screenshot: `evidence/sys08_families_inspector.png`.
- Scale (`evidence/bench_cloud_container/ladder_sys08.md`): planning moved from one midnight tick to each
  household's own dawn slot. 10k max tick 0.85 to 1.34 ms across runs (was 43.7 ms), day wall 0.19 to
  0.25 s (was 0.34 s). 30k max tick 10 to 16 ms (was 224 ms) but day wall 4.6 to 5.2 s (was 1.5 s), because
  people now make about three times as many trips. Walking reach, routes and place lookups are cached
  until the network changes; hashes are unchanged by the caches.

## Known limits (honest list)

- The planner does not foresee an evening childcare gap. The hold rule catches it at the door: the
  parent waits up to 90 minutes, then stays home with the reason shown.
- Shops do not need staff yet, and a player-built shop is not restocked (no supply chain until SYS-09/10).
- Player-built shops open 07:00 to 19:00 so an after-work shop is possible; the frozen acceptance
  fixture keeps its 07:30 to 18:00.
- `InviteHousehold` has no button yet. In the builder, `N` still brings random families.
- At 30k the cost is pathfinding for new trips (cold Dijkstra over the whole network). A* or a
  hierarchical router belongs with SYS-10 transport.
