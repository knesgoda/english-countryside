# Section 6: SYS-10 transport, part 1: cars and work in the wider region

Source: PRD v0.18 SYS-10 (transport and logistics), with the G1 gate in view (trips, a one-year run,
T-31 G1 vehicle contact). Builds on the village economy (SYS-09) and the lifecycle (Section 5).

Status: in progress on branch `sys10/vehicles`. This page starts as the plan and becomes the section notes.

## Why this slice first

Every trip in a village of a few hundred metres is a short walk, so cars only matter once someone needs to
go further. The PRD's regional movement ("residents travel multimodally", "regional movement crosses
settlements", "wider-world gateways ... capacity-limited transfers with economic provenance") gives them a
real job: villagers who work in the wider region drive there and back on the regional road. It also gives
young adults with no work in the village a choice other than moving away.

## Plan

1. Work in the wider region. A `Region` place beside the gateway stands for the towns beyond the map.
   It offers a limited number of posts (provisional: one per four village homes), created only when a
   villager with a way to get there is looking for work and no village job is free. Wages for time at
   work come from the region through the ledger ("wages from the region").
2. Household cars as real vehicles (`VehicleId`): parked at home or in the region, or driven by one
   resident. Never created or removed silently: bought (from savings, through the ledger) when someone
   takes a regional post and the household has no free car; passed on with the household (moving in
   together, estates to heirs); sold to the region only when a household ends with no heirs.
3. Driving trips (`ResState::Driving`): the car route uses streets and the regional road only, at
   village speed, plus a fixed time beyond the boundary to the region. Positions follow the route like
   walking; at the boundary the car and driver leave the map and come back the same way. Running costs:
   fuel per kilometre and weekly tax and insurance, through the ledger.
4. Choosing how to go: trips to the region are driven (there is no bus yet); village trips are walked.
   The day planner uses the same travel estimate as the trip itself, so school runs and shifts stay
   feasible. One car serves one driver at a time.
5. Road removal and closures reroute or turn back drivers as they do walkers; a car is never stranded on a
   removed road.
6. Builder: cars drawn parked and moving; person panel "driving to work in the wider region"; household
   panel shows the car and its costs; village panel counts cars and commuters.
7. Evidence: tests (commuting, buying, costs, care with a commuting parent, saves, road removal, the frozen
   fixture untouched), T-05 and T-07 still pass, the life report and ladder rerun.

Later parts: junction controls acting on vehicles (stop, give way, signals, crossings, queues; T-30 G2),
buses and rail with timetables (T-06), freight and visitors through the gateways, vehicle contact
checks with walkers and animals (T-31).
