# Section 18: weather, seasons and the ground (SYS-13 part 1, T-09 part 1)

Source: PRD v0.18 SYS-13 ("Weather is deterministic given seed and evolving state, controllable or
automatic. Variables include temperature, precipitation, cloud cover, wind, humidity/fog, ground
moisture, daylight and season ... no independent random rain each frame"), the scheduler's
"half-hour weather/daily fields" phase, SYS-08 ("daily planning selects feasible destinations using
... weather"), and T-09 G2 ("rainfall affects water, travel and field conditions").

Status: merged to main (PR #19). Evidence: `evidence/sys13_weather/t09_report.md`
(16 of 16) and its saves, `evidence/sys13_weather_heavy_rain_dusk.png`,
`evidence/sys13_weather_morning_mist.png`, `evidence/sys13_weather_held_snow.png`. Tests:
`crates/sim/tests/weather.rs` (8). Run it: `cargo run --release -p ec_headless -- t09`.

## Design

1. **Every half hour** (`WeatherStep`, scheduler phase 6) the weather is worked out again from the
   seed and what came before. Nothing is random from one moment to the next.
2. **Spells.** Clear, fair with cloud, overcast, mist, drizzle, rain, heavy rain. Each lasts a set
   range of half hours (clear and overcast 3 to 12 hours, heavy rain 1 to 2). When one ends, the next
   is drawn (`SimRng::stream(seed, "weather", n)`) from what follows it in that season's table: sun
   clouds over before it rains, heavy rain eases to rain. Each spell has its own wind and its own air,
   a little warmer or colder than usual; three quarters of the last spell's difference carries over.
   Now and then a winter or summer spell brings much colder or warmer air (as often either way).
3. **Temperature.** The usual afternoon high and sunrise low for each of the 28 days, from Oxford's
   1991-2020 monthly averages, interpolated and 0.7 °C cooler for a Cotswold village. Coldest at
   sunrise, warmest at 14:30, eased between. Clear skies widen the day's range by a fifth, fair weather
   narrows it by a fifth, overcast, mist and rain halve it.
4. **Snow and mist.** Rain or drizzle falls as snow at 1 °C or below. Mist forms on calm (10 km/h or
   less) clear or fair nights in autumn and winter over damp ground, from an hour after sunset until
   two hours after sunrise; there are also misty spells.
5. **Daylight.** Sunrise and sunset for each day of the villager year, worked out for Cirencester
   (51.7° N). Each villager day stands for about 13 real days, spring day 1 for early March. The clocks
   go forward on spring day 3 and back on autumn day 5. Longest day 16 h 40 min (summer day 2),
   shortest 7 h 48 min (winter day 2).
6. **The ground.** The top of the ground holds up to 40 mm of water (30 once surplus has drained).
   Rain soaks in; the sun and wind dry it in daylight, more when warm and clear (about 4 mm on a warm
   sunny day, half a millimetre on a grey winter one); a twenty-fourth of the surplus drains away each
   half hour; what will not fit runs off. Drained and run-off water is kept by day for the brooks (a
   later section). Snow lies (as water, ten of snow to one of water) and melts above 1 °C, faster in
   rain. Every day's water balances exactly. In words: dry, firm, moist, wet, waterlogged (36 mm).
7. **Deciding at the door.** Someone about to leave home with nobody in their care, for the pub or a
   church service, or a retired person going to family for the afternoon (the next leg brings them
   home), looks at the weather. Heavy rain, falling snow or 30 mm of snow lying keeps everyone in. In
   steady rain those who would rather be at home stay in: homebody 5 or more (of 0 to 9) for the pub, 4
   or more for family; church-goers still go. Drizzle and mist keep nobody in. The stay-in is noted on
   their day ("stayed in: heavy rain") and the leg is passed over; they carry on with the rest of their
   day. Regulars who go to the pub straight from work go anyway. Work, school, the shopping, the GP and
   taking or fetching children go ahead in any weather.
8. **Settings.** `SetWeather { on }` (journaled) is off in worlds made before it and in the frozen
   fixtures: no `weather` chunk, nothing scheduled, every earlier report and save byte for byte the
   same. A new village in the game turns it on (with healthcare and harm). Turned off, the sky stays as
   it is (what fell since the last half-hour step is counted first); turned on again it carries on.
9. **Holding the sky (creative).** `HoldWeather { sky }` keeps one sky until let go (`None`). Spells
   wait while it is held and carry on from the same spell. Held snow brings air at 0 °C or below so it
   lies; the ground still takes what falls. The game also has a **preview** (O) that changes only the
   look and says so on screen, with Shift+O to hold or let go of the village's own weather.
10. **The game view** follows the time of day (night, half an hour of twilight each side of sunrise
    and sunset, warm light near them) and the sky (colour, light, mist and rain closing in as fog),
    draws rain or snow round the camera as decoration, and greys or whitens the grass when wet,
    frosty or snowy. The clock shows the sky and temperature; the village panel shows the weather,
    sunrise and sunset and how many stayed in.

## Numbers

| What | Value | Why |
|---|---|---|
| Step | 30 min | PRD scheduler phase 6 |
| Rain falling | drizzle 0.2, rain 0.8, heavy rain 4 mm an hour | UK rain rates |
| Wet half hours | spring 9%, summer 6%, autumn and winter 12% | about 860 mm a year (Oxford 660; the hills are wetter) |
| Snow | 1 °C or below | |
| Ground | 40 mm, drains to 30 | so it answers to a few days' weather in a 7-day season |
| Stay in | heavy rain, snow, 30 mm lying; rain if homebody 5+ (pub), 4+ (family) | |

## Evidence (`ec_headless t09`, 16 of 16)

Climate (weather alone, 20 villager years, seed 0xEC0000090001): seasons within 1.5 °C of the usual
(spring 9.4, summer 16.8, autumn 10.8, winter 4.6 °C); frost on 38 of 140 winter nights and never in
summer, 25 °C reached only in summer; rain in spells (shortest an hour) following the tables; snow
only at 1 °C or below, in 11 of 20 winters, gone after a thaw; daylight and clocks; coldest at sunrise
and warmest mid-afternoon; every drop of water accounted for; ground wetter in winter than summer,
waterlogged only after rain, drier at the end of every summer dry spell; the same seed gives the same
weather.

Village (the paired G1 village, 90 people): a whole villager year with the weather on, every day's
checks passing; the same however the run is split (straight, 7 minutes at a time, saved and loaded);
one evening under five held skies (16 setting off for the pub: all go in drizzle, homebody 5+ stay in
for rain, all stay in for heavy rain and snow, regulars from work go anyway); every obligation that
day the same under all five; a retired man's afternoon with family put off in heavy rain; holding and
letting go of snow; a world without weather unchanged.

## Limits (later sections)

- Drivers: no slower driving, longer stopping or police "conditions" in rain, fog or snow yet.
- No winter heating, crops or grazing yet (the ground's drained water feeds the brooks: Section 19,
  `docs/sections/sys13_water.md`).
- People do not yet change their minds once out (caught in the rain), take an umbrella, walk the dog
  in any weather, or go for a walk because it is fine.
- One climate for the whole map; no regions or hills yet.
- No thunderstorms (PRD: later).
