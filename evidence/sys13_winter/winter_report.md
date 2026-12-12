# Section 30: ice and snow on the roads (t09-winter-roads v1)

Build: ec_headless 0.1.0 (964923a, release, linux x86_64). Wall time: 476.67ms.

SYS-13 part 5, T-09 part 7: "weather-dependent trips ... snow effects". The roads and pavements ice over and fill with snow with the weather; people walk and drive more slowly on them and brake with less grip; deep snow closes the roads; a parish gritting route keeps its roads off the ice, at a price. Run it: `cargo run --release -p ec_headless -- winter`.

## Checks: 12 of 12

- **PASS** Ice and snow come only with the cold and the wet: 1008 winter half hours over 3 winters: roads icy in 74 (7 nights; the road at or below 0 °C every time, the air still above freezing in 31 of them: a clear night's road is three degrees colder than the air), snowy in 6, never icy with the road above freezing, never snowy without snow lying or falling, wet only after rain or melt
- **PASS** On ice and snow people walk and drive more slowly: Over the winters, 163 walks took 53.4 min longer in all and 8 drives 2.1 min longer; the worst day (Winter day 3, year 1) slowed 103 walks by 43.8 min (on ice 20% slower, on snow 7%; drives 42% slower on ice or snow, stretch by stretch)
- **PASS** The gritter goes out at six on a frosty forecast, and salt keeps the streets off the ice: 14 evening runs, every one at 18:00 on a road forecast of +0.5 °C or below, and none otherwise; 1 more in snow. In 74 half hours the lanes and pavements were icy while the salted streets stayed wet. Nights that froze with no salt down: 0
- **PASS** Gritting the streets speeds the drives, not the walks: Drives slowed: 3 (0.0 min added) against 8 (2.1 min added) without gritting; walks slowed the same, 163 (53.4 min added): pavements are not gritted
- **PASS** Each run is paid for by the parish, at Suffolk's price a kilometre: Route 1441 m (the village's streets): £27.89 a run (£18.21 a km in 2024, £19.35 in 2026 money). 15 runs went out, £418.35 paid in all: the parish ended £418.35 lower than the same village with no gritting (it began with £3,000,000)
- **PASS** No money, no gritter; Creative's subsidy pays; with works off it costs nothing: The first evening the gritter went out before a frost (Winter day 2, year 1, 18:00): with an empty parish account the run did not go out: the parish has £0, and the streets iced that night; in Creative it went out paid by the Creative subsidy; with public works off it went out free (no charge: public works are off)
- **PASS** Deep snow closes the roads: commuters stay home or wait in the towns, people on foot still go: Snow held from Winter day 2, year 2, 07:00 for 24 hours (8 mm an hour): the roads snowy from Winter day 2, year 2, 07:30, closed to traffic at Winter day 3, year 2, 02:00 with 15 cm lying (81 pieces of road closed; deepest 19 cm). 8 could not drive (Violet Marlow: could not go to the towns: Road 3 is closed by 19 cm of snow), 0 waited in the towns for the road home; 282 walks slowed; checks broken: 0
- **PASS** A gritted, ploughed street stays open through the snow: The same day with the streets on the gritting route: 9 runs salting and ploughing while the snow fell; no street closed (only the untreated lanes: 13 pieces), 0 could not drive against 8; the next morning 4 drives went, 0.4 min slower than usual on slush and wet
- **PASS** Less grip, longer stops: on ice (and on a wet road at full speed) a driver cannot stop where they could on a dry one: Someone steps out 40 m ahead of the car on the T-31 street: dry road at 29.0 mph needs 26.0 m to stop and stops short; wet road at 29.0 mph needs 39.0 m to stop and touches them at 10.9 mph; snowy road at 16.8 mph needs 16.6 m to stop and stops short; icy road at 16.8 mph needs 51.3 m to stop and touches them at 11.3 mph
- **PASS** Saved and loaded in the snow, the village goes on the same: Saved at Winter day 3, year 2, 03:00 with the roads closed and trips under way slowed; loaded, both run to noon with the same state hash (36488b17c2c9b8b8); winter roads and the held snow went through the journal
- **PASS** Off by default: older villages are untouched: A village with weather but winter roads never turned on, under the same held snow (20 cm lying): no winter record and nothing saved for it, no road closed, nobody slowed
- **PASS** Nothing is lost or made up over the winters: Both villages after 3 winters: checks broken 0

## Frosty evenings with the streets gritted

| Evening | Forecast road low | Night's road low | Gritter | Paid | Lanes icy (half hours) | Streets icy |
|---|---|---|---|---|---|---|
| Winter day 2, year 1, 18:00 | -5.6°C | -5.6°C | went out | £27.89 | 16 | 0 |
| Winter day 3, year 1, 18:00 | -1.7°C | -1.7°C | went out | £27.89 | 0 | 0 |
| Winter day 4, year 1, 18:00 | -5.4°C | -5.4°C | went out | £27.89 | 14 | 0 |
| Winter day 4, year 2, 18:00 | 0.3°C | 0.3°C | went out | £27.89 | 0 | 0 |
| Winter day 5, year 2, 18:00 | -4.4°C | -4.4°C | went out | £27.89 | 11 | 0 |
| Winter day 6, year 2, 18:00 | -4.7°C | -4.7°C | went out | £27.89 | 11 | 0 |
| Winter day 3, year 3, 18:00 | 0.1°C | 0.1°C | went out | £27.89 | 0 | 0 |
| Winter day 4, year 3, 18:00 | -3.1°C | -3.1°C | went out | £27.89 | 11 | 0 |
| Winter day 6, year 3, 18:00 | -1.7°C | -1.7°C | went out | £27.89 | 6 | 0 |
| Winter day 7, year 3, 18:00 | -3.5°C | -1.4°C | went out | £27.89 | 4 | 0 |

## Braking on each surface (someone steps out 40 m ahead)

| Surface | Speed | Reaction and braking distance | Outcome |
|---|---|---|---|
| dry | 29.0 mph | 26.0 m | stops short |
| wet | 29.0 mph | 39.0 m | touches them at 10.9 mph |
| snowy | 16.8 mph | 16.6 m | stops short |
| icy | 16.8 mph | 51.3 m | touches them at 11.3 mph |

## The winters

| | No gritting | Streets gritted |
|---|---|---|
| Half hours icy (lanes and pavements) | 74 | 74 |
| Half hours snowy | 6 | 6 |
| Walks slowed (time added) | 163 (53.4 min) | 163 (53.4 min) |
| Drives slowed (time added) | 8 (2.1 min) | 3 (0.0 min) |

Route: 1441 m, £27.89 a run. State hash (snow day, saved and loaded): 36488b17c2c9b8b8
