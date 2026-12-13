# Section 60: wet roads, puddles and flowing water (G4)

Build ec_headless 0.1.0 (70b5253, release, linux x86_64), 7.64ms. 7/7 checks pass.

- [x] Rain fills the dips in the roads: heavy rain brings puddles within the hour, drizzle takes hours: dry before: true; heavy rain to puddles 1 h 00 min; drizzle to puddles 5 h 30 min
- [x] After rain the roads dry in a few hours of daylight, but stay wet through the night: dry 4 h 00 min after the rain stopped at Day 2 14:00; stopped at 19:00 with 1000 µm, 540 µm at 04:00 (wet)
- [x] Snow falling or lying keeps the roads wet underneath: after 2 h of snow 300 µm (wet, not puddles: snow lies, it does not fill the dips); an hour later 300 µm with 5 mm of snow lying
- [x] Saved wet and reopened, the day that follows is the same; nothing is saved for dry roads or with the weather off: after a day ecbc5a25d9cea58c / ecbc5a25d9cea58c; dry roads saved nothing: true; weather off: true
- [x] A save that says the roads hold more than they can is refused: Some(DecodeError("the roads hold 5000 µm of water: at most 1000"))
- [x] The brook runs faster the higher it is, and a day and a half of heavy rain speeds it up: at 5, 15, 30 and 60 cm deep: [168, 360, 572, 908] mm/s; 280 mm/s before the rain, 1187 mm/s after (0.89 m deep)
- [x] Two runs give the same roads; every invariant holds: fee51569dcc40df4 / fee51569dcc40df4; roads wet or damp 45 of 240 half hours in 5 days of the climate's own weather

## A rainy day, hour by hour

```
Day 4 06:00 overcast   roads dry     (   0 µm), brook 0.08 m deep at 0.2 m/s
Day 4 07:00 overcast   roads dry     (   0 µm), brook 0.08 m deep at 0.2 m/s
Day 4 08:00 rain       roads dry     (   0 µm), brook 0.08 m deep at 0.2 m/s
Day 4 09:00 rain       roads wet     ( 400 µm), brook 0.07 m deep at 0.2 m/s
Day 4 10:00 rain       roads puddles (1000 µm), brook 0.07 m deep at 0.2 m/s
Day 4 11:00 heavy rain roads puddles (1000 µm), brook 0.07 m deep at 0.2 m/s
Day 4 12:00 heavy rain roads puddles (1000 µm), brook 0.10 m deep at 0.2 m/s
Day 4 13:00 drizzle    roads puddles (1000 µm), brook 0.18 m deep at 0.4 m/s
Day 4 14:00 drizzle    roads puddles (1000 µm), brook 0.25 m deep at 0.5 m/s
Day 4 15:00 fair with cloud roads puddles (1000 µm), brook 0.29 m deep at 0.5 m/s
Day 4 16:00 fair with cloud roads wet     ( 864 µm), brook 0.32 m deep at 0.6 m/s
Day 4 17:00 fair with cloud roads wet     ( 592 µm), brook 0.33 m deep at 0.6 m/s
Day 4 18:00 fair with cloud roads wet     ( 326 µm), brook 0.34 m deep at 0.6 m/s
Day 4 19:00 fair with cloud roads damp    (  68 µm), brook 0.34 m deep at 0.6 m/s
Day 4 20:00 fair with cloud roads dry     (   0 µm), brook 0.34 m deep at 0.6 m/s
Day 4 21:00 fair with cloud roads dry     (   0 µm), brook 0.33 m deep at 0.6 m/s
Day 4 22:00 fair with cloud roads dry     (   0 µm), brook 0.32 m deep at 0.6 m/s
Day 4 23:00 fair with cloud roads dry     (   0 µm), brook 0.31 m deep at 0.5 m/s
```
