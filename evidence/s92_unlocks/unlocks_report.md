# Section 92: custom unlock settings

Build: ec_headless 0.1.0 (e5c0a8a, release, linux x86_64). Wall time: 44.32ms.

GP-092 "Custom unlock settings": choose immediate content unlock or progression; distinguish fictional creative override from historical authenticity. Run it: `cargo run --release -p ec_headless -- unlocks`.

## Checks: 8 of 8

- **PASS** A world that never changes the setting saves as before: 92 residents, unlocks: everything at once
- **PASS** As the village grows: a hamlet has homes and shops, not yet a school: school refused (Village school: opens when the village reaches 50 residents (a village); it has had 32 at most. Alt+F1: everything at once); the placing preview says the same
- **PASS** A grown village has the steps it reached; the next stays shut: 185 residents: open ["village", "large village"]; station: Station: opens when the village reaches 400 residents (a town); it has had 185 at most. Alt+F1: everything at once
- **PASS** A step once reached stays open when the village shrinks: 160 residents at most, 32 now: fire station open, station shut
- **PASS** Everything at once can always be chosen, and says it is a choice: Unlocks: everything at once (your choice, not the village's growth)
- **PASS** A save keeps the setting and what was reached: mode as the village grows, peak 185
- **PASS** In relaxed mode a thing built before its time is a fictional choice; historical mode stays authentic: 1940, zebra crossing: historical zebra crossing: not until 1951 (zebra crossings came in on 31 October 1951); it is 1940, Second World War era; relaxed built, recorded ["crossing.zebra in 1940 (from 1951)"]
- **PASS** Fictional choices are kept in the save: loaded back the same

## What the panel says

- Empty village, progression: Unlocks: as the village grows (0 of 3 steps open with 32 residents at most; what is already built stays); school: Village school: opens when the village reaches 50 residents (a village); it has had 32 at most. Alt+F1: everything at once; cottage: open
- Unlocks: as the village grows: a large village (185 residents at most); at 400 a town: Station, Tram stop, Metro station
- Unlocks: everything at once (Alt+F1: as the village grows)
- Authenticity: 1 fictional choice (built before their time); latest zebra crossing in 1940 (not until 1951), day 1
- Unlocks: everything at once (Alt+F1: as the village grows)
- Authenticity: historical (everything built in its time)

## The steps

| Step | Residents (most ever) | Opens |
| --- | --- | --- |
| hamlet | 0 | everything else (homes, shops, pub, workshop, farm, streets, paths, signs, flood works, content packs' own) |
| village | 50 | ec.school, ec.church, ec.surgery, ec.bus_stop, ec.shop_with_flats, crossing.zebra, service.gritting, service.gp |
| large village | 150 | ec.fire_station, ec.flats_block, junction.lights, crossing.signal |
| town | 400 | ec.station, ec.tram_stop, ec.metro_station |
