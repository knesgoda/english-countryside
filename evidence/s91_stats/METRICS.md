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
