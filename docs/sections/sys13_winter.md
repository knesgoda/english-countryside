# Section 30: ice and snow on the roads (SYS-13 part 5; T-09 part 7)

Source: SYS-13 (Core + Next): weather drives "weather-dependent trips ... snow effects". T-09 (G2):
rainfall and the weather affect water, travel and field conditions; disabled harm respected.

Status: merged as PR #33 (b2641a6) after 1 review finding fixed. Evidence: `evidence/sys13_winter/winter_report.md` (12 of 12) and
`evidence/sys13_winter_icy_morning.png` (a frosty winter morning at six: the lanes and footpaths
icy, pale blue; the gritted streets wet, with the gritting route's amber line). Tests:
`crates/sim/tests/winter.rs` (10) and one unit test in `crates/game/src/winter_view.rs`. Run it:
`cargo run --release -p ec_headless -- winter`.

## Design

Three new journaled commands. Nothing changes until winter roads are turned on (no `winter` chunk),
so every older world, fixture and save is unchanged. A new Blank or Families village in the game
has them on.

1. **`SetWinterRoads { on }`** (tag `winter`). The village's roads and pavements get a surface,
   worked out with the weather every half hour:
   - **dry**;
   - **wet** for three hours after rain, or while snow melts;
   - **icy** when a wet road is at or below 0 °C, or when a road at or below freezing has the dew
     of a clear night (80% humidity or more) or freezing fog on it. Ice stays until the air is above
     freezing;
   - **snowy** while snow falls or a millimetre or more lies;
   - **deep in snow** with 15 cm or more lying (deeper than a family car's ground clearance).
2. **The road is colder than the air after dark.** On a clear night it is three degrees colder; under
   fair-weather cloud a degree and a half; half that in a wind of 20 km/h or more; under overcast
   skies no colder. By day it is the air's temperature. This gives about two or three frosty nights
   in each villager winter (28 days a year, so one week of winter), in line with Oxford's air frosts.
3. **`GritRoad { road, on }`** (tag `grit`) puts a road on the parish gritting route, or takes it
   off. Footpaths are refused: councils treat roads, and pavements only in town centres. The answer
   gives the route's length and what a run costs.
4. **The gritter.**
   - **Frost:** a precautionary run at six in the evening whenever the road forecast for the next
     sixteen hours falls to +0.5 °C or below.
   - **Snow:** a run every three hours while snow falls, salting and ploughing.
   - **Salt:** salt keeps the route off the ice for a day. In snow the route is slush while it
     falls, then wet.
   - **The forecast** is the weather the village will have. Councils buy road forecasts and they
     are good. This one is only wrong if the player holds the weather, or lets it go, during the
     night.
5. **Who pays.** A run is priced by the route's length and paid like upkeep:
   - Management: the parish pays, and with no money there is no run. The village panel says so,
     and the streets ice that night.
   - Creative: the Creative subsidy pays.
   - Public works off: nobody pays.
6. **The county road.** The regional road into the map belongs to the county. Its own gritters treat
   it as part of their priority network, so it neither ices nor closes, and the parish pays nothing
   for it.
7. **People.** Each trip's pace is set when it starts and kept to its end:
   - walking 7% slower on snow or slush and 20% slower on ice;
   - driving 30% slower on slush and 42% slower on snow or ice. Each stretch of the route counts at
     its own speed, so a gritted street is quicker than the icy lane off it;
   - braking: the hardest a driver can brake is half on a wet road, a little under half on snow or
     slush, and a tenth on ice. Firm braking is never harder than the hardest.
8. **Deep snow** closes the untreated roads to cars, vans and carts, but never to people on foot.
   It works as flood water does (Section 19): those already on their way go another way or turn
   back. Commuters with no way out stay at home ("could not go to the towns: Road 3 is closed by
   19 cm of snow") or wait in the towns for the road home. A road on the gritting route is ploughed
   and stays open.
9. **`HoldRoads { surface }`** (tag `roadhold`) is a Creative tool: it keeps the untreated surface
   as it is until let go. The gritted route is still treated.
10. **Eras.** `service.gritting` from 1946. Councils' gritters spreading rock salt came into wide use
    after the Second World War, and salt was the main material by the 1960s (before that, sand
    and cinders).
11. **Game.**
    - Roads and paths are drawn by their surface: wet darker, ice pale blue, slush grey-brown, snow
      white.
    - The gritting route has an amber dashed centre line, bright while salt is down.
    - Roads closed by snow have red bars across them.
    - With no tool, pointing at a road shows its surface and whether it is gritted. F6 puts that
      road on the gritting route, or takes it off.
    - The village panel shows the surface, the route and its salt, the gritter's runs and what they
      cost, the roads closed by snow, and today's slowed walks and drives.

## Figures and sources

| Figure | Value | Source |
|---|---|---|
| Road colder than the air on a clear night | 3 °C (1.5 °C under fair cloud) | Met Office, *Forecasting frost*: on clear nights surfaces can fall "a few degrees" below the air |
| Frosts to expect | Oxford air frost days: December 8.6, January 8.4, February 7.5 | Met Office climate averages 1991-2020, Oxford |
| Precautionary salting trigger | road forecast +0.5 °C or below | Buckinghamshire Council winter service policy (priority routes) |
| A run's price | £18.21 a km of route (2024), £19.35 in 2026 money | Suffolk County Council, FOI response 26753: £3,320,167.20 in 2024-25 for 90 runs of its 1,259-mile priority network, everything included; ONS CPI D7BT to 2026 (as Section 27) |
| Walking on snow | about 0.1 m/s slower (7%) | Bärwolff, Reinartz and Gerike (2021), *Transactions on Transport Sciences*; Liang et al. (2020) |
| Walking on ice | 1.43 m/s dry, 1.14 m/s icy (20% slower) | Shintani et al. (2003) |
| Driving speeds | wet 0%, slush -30%, snowing and packed -42% | US FHWA, *Empirical Studies on Traffic Flow in Inclement Weather* (2006), table 2.4, from FHWA (1977) |
| Driving on ice | as on packed snow (design call) | the FHWA study has no ice figure; the Highway Code (rule 231) asks for a slow speed in as high a gear as possible |
| Grip, wet | half | Highway Code rule 227: stopping distances at least double on wet roads |
| Grip, snow or slush | 0.48 of dry | friction tables from VTI and Statens vegvesen: packed snow 0.25 to 0.5, dry 0.55 to 1.0 |
| Grip, ice | a tenth | Highway Code rule 230: stopping distances can be ten times greater on ice; polished wet ice under 0.1 |
| Gritting in history | from 1946 | rock salt widespread after the Second World War, the main material by the 1960s |

## Results

These come from `ec_headless winter`: Brookside, without its brook, through three villager winters
of its own weather.

- **The surface follows the weather.** There were 1,008 winter half hours:
  - icy in 74 of them, over 7 nights. The road was at or below 0 °C every time, and the air was
    still above freezing in 31 of them;
  - snowy in 6;
  - never icy with the road above freezing, never snowy without snow, and wet only after rain or
    melt.
- **People are slowed.** 163 walks took 53.4 minutes longer in all, and 8 drives took 2.1 minutes
  longer. The worst day slowed 103 walks.
- **The gritter goes out when it should.** With the village's streets on the route (1,441 m, £27.89 a
  run), it went out on 14 evenings, every one at 18:00 on a forecast of +0.5 °C or below and on no
  other evening. It also went out once in snow. In 74 half hours the lanes and pavements were icy
  while the salted streets stayed wet. No night froze with no salt down.
  - Gritting cut the slowed drives from 8 (2.1 minutes added) to 3 (none added). The walks slowed
    were the same, since pavements are not gritted.
  - The parish paid £418.35 for 15 runs, and ended exactly that much lower than the same village
    without gritting.
- **Who pays.** On the first frosty evening:
  - with an empty parish account the run did not go out ("the parish has £0"), and the streets iced
    that night;
  - in Creative the subsidy paid;
  - with public works off it went out free.
- **A snow day.** Snow was held from 07:00 for 24 hours, at 8 mm an hour. The roads were snowy from
  07:30 and closed to traffic at 02:00 with 15 cm lying (81 pieces of road closed). 8 people could
  not drive to work and 282 walks were slowed. With the streets gritted, 9 runs salted and ploughed
  while the snow fell: no street closed (only the untreated lanes did) and everyone could drive.
- **Braking.** Someone steps out 40 m ahead of a car on the T-31 street:
  - dry, at 29 mph: needs 26.0 m and stops short;
  - wet, at 29 mph: needs 39.0 m and touches them at 10.9 mph;
  - snowy, at 16.8 mph: needs 16.6 m and stops short;
  - icy, at 16.8 mph: needs 51.3 m and touches them at 11.3 mph.
- **Saves and older worlds.** A village saved and loaded in the deep snow runs on with the same
  hash. With winter roads off, under the same held snow, nothing changes and nothing is saved. Every
  earlier report's results are unchanged against main; the eras report has one new definition.

## Limits

- The county bus and the emergency services drive at their usual speed in ice and snow.
- The police do not yet judge "too fast for the conditions" (Section 15's findings).
- Nobody slips and falls.
- Schools stay open.
- Rain never washes the salt off.
- Only the gritting route is ploughed; the rest never is.
- The village has one surface: no frost hollows, shade or bridges icing first.
- A trip keeps the pace it started with: ice forming halfway does not slow it.
- Newcomers arriving on foot walk at the usual pace.

## Next

The G2 integration items: two settlements and trade, T-06, T-08, T-19 and the ten-year soak.
