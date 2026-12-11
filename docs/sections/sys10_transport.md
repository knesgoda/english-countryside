# Section 6: SYS-10 transport, part 1: cars and work in the wider region

Source: PRD v0.18 SYS-10 (transport and logistics), with the G1 gate in view (trips, a one-year run,
T-31 G1 vehicle contact). Builds on the village economy (SYS-09) and the lifecycle (Section 5).

Status: branch `sys10/vehicles`, in review.

## Why this slice first

Every trip in a village of a few hundred metres is a short walk, so cars only matter once someone needs to
go further. The PRD's regional movement ("residents travel multimodally", "regional movement crosses
settlements", "wider-world gateways ... capacity-limited transfers with economic provenance") gives them a
real job: villagers who work in the wider region drive there and back on the regional road. It also gives
adults with no work in the village a choice other than moving away.

## What was built

1. **Work in the towns.** A `Region` place ("the towns") beside the gateway stands for the towns beyond the
   map. It is made the first time anyone takes work there. It offers one post for every four village homes
   (provisional). Posts are created in turn (warehouse operative 07:00-15:00, office clerk 09:00-17:00, care
   assistant 08:00-16:00 Tuesday to Saturday, shop worker 10:00-18:00 Tuesday to Saturday) and reopen when
   their holder leaves. Someone looking for work takes one only when no village job is free, the household
   has a car for them or the savings for one (price plus a £500 cushion), and there is a road out for a
   car. Wages for time at work are paid from outside (`External`) through the ledger like any other wage.
2. **Cars are real records** (`VEH` ids). A car is parked (at home or in the towns), driven by one
   resident, or sold. It is bought from savings through the ledger ("bought a used car", £3,000), passed on
   with the household (couples moving in together, children taken in, an estate to the first heir, moved to
   the new home), and sold only when a household ends with no family to pass it to. The record is never
   removed. Each car remembers who drives it to work, its kilometres and when it was bought.
3. **Driving** (`ResState::Driving`). A drive is door to door: the doorstep path to the street, the car
   route (streets, service lanes and the regional road; never yards or footpaths) at about 29 mph, then the
   doorstep path at the far end, plus half a minute at each end in the village or 20 minutes beyond the
   county boundary to the towns. On the map the car and driver follow the route; beyond the boundary they
   are off the map. Fuel is paid per kilometre when the drive ends, car tax and insurance every payday,
   both through the ledger and shown in the household panel ("Car last week").
4. **Which legs are driven.** Only legs to or from the towns; the village is walked. The car is kept at
   home, so the planner sends a commuter home first before walking anywhere else (the pub, a school
   collection) and back home before driving out. The planner uses the same travel estimate as the drive.
5. **Road removal and closures.** A road removal reroutes or turns back drivers exactly as it does walkers,
   from the point they have reached. A driver coming home is never turned back to the towns. The removal
   is refused while anyone at work in the towns, or driving there, would have no road home for the car.
   Commuters whose home loses its road out give up their posts (with a reason) and look for work again.
   When the road home is closed for repairs, the commuter waits in the towns and drives home once it
   reopens. A car is never on a removed road.
6. **Builder.** Cars drawn as red boxes, parked by the door or moving on the road; drivers are not drawn as
   people while in the car or in the towns. Person panel: "driving to ...", "Warehouse operative in the
   towns", "driving to work in the towns". House panel: each car, who drives it, kilometres, last week's car
   costs. Village panel: cars, how many are on the road, posts held of the posts on offer; the job count is
   village jobs only.
7. **Invariants** (checked with all the others): a driven car's driver is driving and in the owning
   household; a parked car is at its owner's home or in the towns; a sold car has no commuter; no live car
   belongs to a household that has ended; every driver drives exactly one car; everyone with a post in the
   towns has a car.

## Evidence

- `crates/sim/tests/transport.rs` (12 tests): taking a post and buying a car; the drive out, on the map then
  off it, on time, parked in the towns, and home again with the fuel charged for the kilometres; wages from
  outside and car costs that match the ledger; no car without the savings; a save half way through a drive
  that continues identically; removing the road out turns the driver back, ends the commute and keeps the
  car; removal refused while someone is in the towns; a repair closure that keeps him waiting in the towns
  until it reopens; a car sold (not removed) when he dies alone; a car left to his brother in the village;
  one post per four homes; four weeks of commuting with every check holding; the frozen fixture has no
  transport.
- `evidence/sys08/life_report.md` now has a "Cars and work in the towns" table for the ten-year run: no
  posts in year 1, 17 posts held and 18 cars by year 10, about 9,300 km driven that year, no drive that
  could not go, every invariant passing every year. Fewer people move away for lack of work (17 against
  20 before).
- T-05 15 of 15, T-07 14 of 14, frozen G0 fixture unchanged (9dbdd319df11ba21).
- `evidence/bench_cloud_container/ladder_sys10_cars.md`: the 10k and 30k rungs are back to the Section 5
  numbers after one fix (see there).
- Screenshots: `evidence/sys10_driving_home.png` (a commuter's car coming in on the regional road at 15:20,
  her panel), `evidence/sys10_house_cars.png` (a household with three commuters' cars),
  `evidence/sys10_village_panel.png`.

To look at the ten-year town in the builder: run `ec_headless life` (it saves `out/life_town.ecsave`), then
start the game with `EC_LOAD=out/life_town.ecsave`. QA settings used for the screenshots: `EC_START_DAY`,
`EC_START_HM` (now also HH:MM:SS), `EC_PAUSED`, `EC_CAM=x,y,dist`, `EC_INSPECT_RESIDENT`,
`EC_INSPECT_BUILDING`.

## Provisional numbers (for G1 review)

| What | Value | Why |
|---|---|---|
| Posts in the towns | 1 per 4 village homes | Keeps the village a village; the region is not an unlimited employer |
| Used car | £3,000, bought with £500 left over | A modest used car; nobody empties their savings for it |
| Car tax and insurance | £12 a week | Rough UK figure for an older small car |
| Fuel | 15p per km | Roughly £1.40 a litre at about 45 mpg |
| The towns | 15 km and 20 minutes beyond the boundary | A market town within a short commute |
| Village driving speed | 13 m/s (about 29 mph) | Under a 30 mph limit |

## Known limits (honest list)

- In the ten-year village most adults with no work still cannot afford a car (17 of 38 posts used; the main
  worry in the village is "looking for work"). Buses (part 2) are the natural fix; car finance is another.
- Cars do not see each other or the junction controls yet: commuters on the same shift drive the same route
  at the same moment and are drawn on top of each other. Queues, give way, signals and contact checks
  are part 2 (T-30 G2, T-31).
- When a household moves home, its car parked at the old home moves with it at once rather than being
  driven over.
- Only commuting is driven. Shopping trips, visits beyond the map and freight by van are later parts.
- A commuter turned back towards the towns is not possible; a commuter already in the towns when the road
  out is removed is protected by refusing the removal. If some other change cut the car route home (for
  example a future turn ban), they would wait in the towns and try again every 15 minutes.

Later parts: junction controls acting on vehicles (stop, give way, signals, crossings, queues; T-30 G2),
buses and rail with timetables (T-06), freight and visitors through the gateways, vehicle contact
checks with walkers and animals (T-31).
