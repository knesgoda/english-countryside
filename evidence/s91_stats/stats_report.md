# Section 91: statistics export (ec-stats 1)

Build: ec_headless 0.1.0 (8b0e90d, release, linux x86_64). Wall time: 52.99ms.

GP-091 "World statistics export": selected population, economy and transport metrics with dates, units and documented fidelity. The region of Section 42 (seed 0xec370001) runs 3 days, exported every morning at 08:00 into one CSV. Run it: `cargo run --release -p ec_headless -- stats`.

## Checks: 8 of 8

- **PASS** One header, then every metric every morning: 57 rows for 19 metrics over 3 mornings
- **PASS** Every row dated, with its unit, kind and fidelity: 11 fields each; first row: "Spring, year 1",3,08:00,201600,population,residents,Residents,185,people,now,exact
- **PASS** Values are the world's own records: residents 185, households 73, council 447481.92 GBP, roads 5297.620 m, cars 52, bus boardings 20
- **PASS** Running totals never go back: 6 totals checked over 3 mornings
- **PASS** A selection holds only its group: population 7 rows
- **PASS** Reading for the export changes nothing: state hash 8fc6beb859b796e3 before and after
- **PASS** The same run exports the same CSV: 5254 bytes both times
- **PASS** Every metric documented with its fidelity: 15 exact, 4 modelled

## The last morning

```
date,day,time,tick,group,metric,name,value,unit,kind,fidelity
"Spring, year 1",5,08:00,374400,population,residents,Residents,185,people,now,exact
"Spring, year 1",5,08:00,374400,population,households,Households,73,households,now,exact
"Spring, year 1",5,08:00,374400,population,homes,Homes,74,homes,now,exact
"Spring, year 1",5,08:00,374400,population,homes_empty,Empty homes,1,homes,now,exact
"Spring, year 1",5,08:00,374400,population,village_jobs,Village jobs,17,posts,now,exact
"Spring, year 1",5,08:00,374400,population,village_jobs_filled,Village jobs filled,13,posts,now,exact
"Spring, year 1",5,08:00,374400,population,regional_jobs_held,Jobs held in the towns,53,posts,now,modelled
"Spring, year 1",5,08:00,374400,economy,council_cash,Council account,447481.92,GBP,now,exact
"Spring, year 1",5,08:00,374400,economy,household_cash,Households' money,532879.62,GBP,now,modelled
"Spring, year 1",5,08:00,374400,economy,shop_sales,Shop sales,569,units,total,modelled
"Spring, year 1",5,08:00,374400,economy,shop_unmet,Shop visits left empty-handed,217,visits,total,exact
"Spring, year 1",5,08:00,374400,transport,roads,Roads,34,roads,now,exact
"Spring, year 1",5,08:00,374400,transport,road_length,Road length,5297.620,m,now,exact
"Spring, year 1",5,08:00,374400,transport,junctions,Junctions,6,junctions,now,exact
"Spring, year 1",5,08:00,374400,transport,cars,Cars,52,cars,now,exact
"Spring, year 1",5,08:00,374400,transport,car_distance,Distance driven,4317.818,km,total,modelled
"Spring, year 1",5,08:00,374400,transport,bus_boardings,Bus boardings,20,boardings,total,exact
"Spring, year 1",5,08:00,374400,transport,bus_left_behind,Left behind by a full bus,0,times,total,exact
"Spring, year 1",5,08:00,374400,transport,failed_drives,Drives that could not set off,0,drives,total,exact
```

# Statistics export (ec-stats 1)

One row per metric per export: `date,day,time,tick,group,metric,name,value,unit,kind,fidelity`.

- date: the season and year; day, time and tick: when the reading was taken.
- kind: `now` is a reading at that moment; `total` a running total since the start.
- fidelity: `exact` is counted or summed from the simulation's own records (the panels show the same); `modelled` is the outcome of simplified rules, as the note says.
- Money is money of the day (prices of the era when the calendar runs).

| Metric | Group | Unit | Kind | Fidelity | Meaning |
| --- | --- | --- | --- | --- | --- |
| `residents` Residents | population | people | now | exact | everyone living in the village now (the panel's residents) |
| `households` Households | population | households | now | exact | households living here now |
| `homes` Homes | population | homes | now | exact | every home, lived in or not |
| `homes_empty` Empty homes | population | homes | now | exact | homes nobody lives in now |
| `village_jobs` Village jobs | population | posts | now | exact | posts at the village's own workplaces |
| `village_jobs_filled` Village jobs filled | population | posts | now | exact | village posts with someone in them |
| `regional_jobs_held` Jobs held in the towns | population | posts | now | modelled | posts beyond the map held by villagers; the towns are a place standing for the region, not simulated streets |
| `council_cash` Council account | economy | GBP | now | exact | the first village's council account now, money of the day (the panel's account line) |
| `household_cash` Households' money | economy | GBP | now | modelled | summed over households living here; household budgets follow simplified rules (wages, rent, shop, car and fares) |
| `shop_sales` Shop sales | economy | units | total | modelled | goods sold by the village shops since the start; goods are abstract units, not products |
| `shop_unmet` Shop visits left empty-handed | economy | visits | total | exact | shop visits that found the shelf empty, since the start |
| `roads` Roads | transport | roads | now | exact | roads standing (removed ones not counted) |
| `road_length` Road length | transport | m | now | exact | length of the roads standing on the map, along their curves, in millimetres shown as metres |
| `junctions` Junctions | transport | junctions | now | exact | junctions standing |
| `cars` Cars | transport | cars | now | exact | cars owned by households now (sold or scrapped ones not counted) |
| `car_distance` Distance driven | transport | km | total | modelled | by villagers' cars since the start, in metres shown as kilometres; drives beyond the map are timed trips, not driven street by street |
| `bus_boardings` Bus boardings | transport | boardings | total | exact | people getting on the county bus since the start |
| `bus_left_behind` Left behind by a full bus | transport | times | total | exact | times someone was left at a stop because the bus was full, since the start |
| `failed_drives` Drives that could not set off | transport | drives | total | exact | no car, the road closed or gone, or a wait in the towns for the road home, since the start |
