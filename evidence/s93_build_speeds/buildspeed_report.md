# Section 93: construction speeds

Build: ec_headless 0.1.0 (1c1c27b, release, linux x86_64). Wall time: 14.68ms.

GP-093 "Multiple construction speeds": instant, accelerated and realistic construction modes preserve consistent resource and occupancy outcomes for the chosen mode. The same two works on Market Street (an extension, and a shop below with the household's own door first) at each speed, then village life on to day 40. Run it: `cargo run --release -p ec_headless -- buildspeed`.

## Checks: 7 of 7

- **PASS** Both works are finished at every speed: realistic: 16.5 days; accelerated: 6.5 days; instant: 0.0 days
- **PASS** Accelerated takes about a quarter of the time; instant is done when begun: realistic 16.5 days, accelerated 6.5, instant 0.0
- **PASS** The works cost the same, paid the same way, at every speed: spent on works £132,500 at each; per project (spent, materials, labour): [("£72,000", "£28,800", "£43,200"), ("£60,500", "£24,200", "£36,300")]
- **PASS** The houses and who lives in them come out the same: homes (household, sleeps) [(Some(0), 6), (Some(1), 5)]; units ["Dwelling", "Dwelling", "Retail"]; residents 32
- **PASS** A save keeps the speed, and works reopened go on as they would have: Building works: accelerated (Alt+Shift+F1 to change); state hash 020a68a279e21b49
- **PASS** Works under way keep the days they were begun with: 8 days planned, 8 after
- **PASS** A world that never changes the speed saves as before: no buildspeed part

## realistic (16.5 days)

- Works begun at 2 Market Street: a two-storey rear extension (£72,000, 8 days of work)
- Works begun at 4 Market Street: a shop below, rooms above (£60,500, 6 days of work)

## accelerated (6.5 days)

- Works begun at 2 Market Street: a two-storey rear extension (£72,000, 2 days of work)
- Works begun at 4 Market Street: a shop below, rooms above (£60,500, 2 days of work)

## instant (0.0 days)

- Works begun at 2 Market Street: a two-storey rear extension (£72,000, 2 days of work); the works at 2 Market Street finished at once: £72,000 in all
- Works begun at 4 Market Street: a shop below, rooms above (£60,500, 2 days of work); the works at 4 Market Street finished at once: £60,500 in all
