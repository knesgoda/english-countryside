# Section 21: pasture and sheep (SYS-12 part 2, T-09 part 4)

Source: PRD v0.18 SYS-12 (grazing paddocks with capacity, pasture growth, shelter, water and food
needs, movement and farmer duties; individual animals, no multiplying from nothing) and T-09 G2
("Crop/stock changes by season", plausible sheep grazing; "disabled flood harm respected").

Status: branch `farms/sheep`, in review. Evidence: `evidence/sys12_sheep/t09d_report.md` (16 of 16)
and its saves, `evidence/sys12_sheep_on_the_road.png`, `evidence/sys12_sheep_lambing.png`,
`evidence/sys12_sheep_flood_move.png`. Tests: `crates/sim/tests/sheep.rs` (5),
`crates/sim/src/sheep_tests.rs` (3) and one in `crates/game/src/sheep_view.rs`. Run it:
`cargo run --release -p ec_headless -- t09d`.

## Design

1. **Pasture.** A bare field (no crop, no seed bought) can be put down to grass (`SetFieldUse`,
   journaled) from April to September: a contractor ploughs it and drills a new ley, paid by the
   farm at £375/ha. The ley starts bare and grows. A pasture with no flock on it, or on its way to or
   from it, can be ploughed up for arable again; its grass is ploughed in. Each refusal says why
   ("Top Field has a crop in the ground", "grass is sown from April to September", "the flock is on
   Brook Piece").
2. **Grass** is held as dry matter, gram by gram, and every gram is accounted for: what grew, less
   what was eaten, less what died back, is what stands (checked every half hour). It grows by AHDB's
   growth curve for England, followed day by day between the middles of the months, and the
   village's own weather on top: nothing under snow or below 5 °C, half on dry or waterlogged
   ground, nothing where flood water stands. Above 1,500 kg DM/ha old grass dies back by 2% of the
   excess a day.
3. **Sheep are individuals.** Each has its number, sex, age, weight, mother, season (tupped,
   conceived, due, litter) and fate with its day and reason. Bought and born, less sold and died, is
   what is alive, minute by minute, and the new `Sheep` ledger (head) says the same. `BuyFlock`
   (journaled) buys shearling ewes at 18 months old and the rams they need (one for every 50 ewes),
   onto the pasture with the most grass; the farm's pastures carry 14 ewes a hectare at most.
4. **Eating.** Each sheep eats its allowance of dry matter for its stage of the year (AHDB): 1.5%
   of its weight a day when dry or early in lamb, 3% flushed for the ram, 2% in the last six weeks,
   3% suckling for six weeks, 2.5% to weaning; lambs eat grass from three weeks old at 4%. The flock
   grazes its pasture down to 1,200 kg DM/ha and no lower; the rest is hay from the farm's hay loft
   (a `Hay` ledger in kg), put out a 250 kg bale at a time and bought a tonne at a time when the loft
   is empty. A farm that cannot pay for hay leaves the flock short and says so; its lambs grow more
   slowly for it.
5. **Farmer duties.** A farm worker looks round the flock every day, every three hours at lambing,
   walking out to it and back; on Sundays and other days nobody works, the farmer walks out from
   home. When the grass falls below 1,500 kg DM/ha and another pasture has 2,000 or more (or it is
   grazed out and the other has more), a worker walks out, gathers the flock and drives it along the
   roads to the other pasture's gate, then walks back. The flock goes with the worker minute by
   minute: it is never anywhere it was not driven to. With flood harm on, a flock with flood water
   on its pasture is moved to dry ground. `MoveFlock` (journaled) tells the farm to move it.
6. **The sheep year** (NSA): September, culls sold (ewes at five after four crops of lambs, the
   rams at six) and shearlings bought in to keep the flock at the size the farm chose; October, the
   rams go in for 34 days and each ewe conceives or does not (5% barren); 80 days later, scanning,
   the barren sold; lambing 145 days after conception, in March and April, singles, twins and
   triplets at 25:58:12; lambs weaned at eight weeks, grown on grass and sold at 40 kg live each
   morning they reach it; any left at the start of winter go as stores. Losses at birth (about 11%,
   more in cold rain or snow) and 2% a year for grown sheep; an orphan lamb is reared on milk powder.
7. **Saved** as an optional `sheep` chunk, written only once a field is put down to grass: every
   earlier report and save is byte for byte the same (checked against main for 18 reports).
8. **The game view.** Pastures are coloured by their grass: lush green when long, paler as it is
   grazed down, the brown of bare turf at the floor. Every live sheep is drawn as its own body (a pale
   box with a dark head; lambs smaller, at their mothers' sides), at a spot of its own in the
   pasture, drifting a little through the day; a flock being moved follows the worker along the road
   in a bunch. The worker looking the flock over stands among them. With a field inspected:
   **G** puts it down to grass or ploughs it up, **K** buys ewes (up to 10 at a time), **M** moves
   the flock there. The field panel shows the pasture's grass, the flock (ewes, rams, lambs, in lamb,
   how well fed, hay in store), its last news and who is out with it. Where a sheep stands inside the
   pasture is the view's choice; the sim has the flock on the field.

## Numbers

| What | Value | Source |
|---|---|---|
| New ley | £375/ha, April to September | AHDB, "Grass leys for the arable rotation" (full reseed with ploughing) |
| Grass growth | 0, 5, 10, 25, 45, 30, 20, 30, 20, 15, 10, 5 kg DM/ha/day (Jan to Dec) | AHDB grass growth curve for England |
| Growth stops | below 5 °C, under snow; half on dry or waterlogged ground | grass grows from about 5 to 6 °C soil temperature; the rest game choices |
| Die-back | 2% a day of cover above 1,500 kg DM/ha | game choice; tops a spring sward near 3,800 |
| Grazing floor | 1,200 kg DM/ha; move at 1,500 if another has 2,000 | AHDB residuals: 1,200 for ewes with low needs, 1,500 ideal |
| Allowances | 1.5%, 3% (flushing, early lactation), 2%, 2.5%, lambs 4% of weight a day | AHDB, "Planning grazing strategies for better returns" |
| Stocking | 14 ewes/ha at most | low lowland stocking rate |
| Ram | 1 per 50 ewes, in for 34 days from October | NSA: an experienced ram covers 50 to 100 |
| Gestation | 145 days | NSA, "The sheep farming year" |
| Litters | 25:58:12 singles, twins, triplets in every 95 in lamb; 5% barren | game choice near AHDB lowland figures |
| Losses | 7%, 10%, 18% of singles, twins, triplets (+5 in cold rain or snow); 2% a year grown | AHDB: 10 to 12% scanning to rearing; ewe mortality 0 to 2.5% |
| Lamb growth | 2.5 kg at birth, 300 g/day on milk, weaned at 8 weeks, then 200 g/day | NSA (the 200 g on grass a game choice) |
| Sale | 40 kg live, at 325p/kg | NSA (40 kg at 5 to 8 months); FWI, October 2026: 310 to 340p/kg |
| Shearling ewes | £226 | FWI, September 2025 (Mule shearlings) |
| Ram | £1,162 | FWI: NSA Builth Wells ram sale average, 21 September 2026 |
| Cull ewe | £143, at five years old | FAS, April 2026; NSA: culls sold in September |
| Hay | £105/t, 85% dry matter, 250 kg bales | BHSMA, September 2026 (big bale) |
| Milk powder | £24.60 an orphan lamb (12 kg at £2.05) | FWI |
| Weights | ewe 70 kg, ram 90 kg | game estimates (a Mule type) |

## Evidence (`ec_headless t09d`, 16 of 16)

Brookside's farm (Section 20) gets a third field, Home Close (1.3 ha). Brook Piece (2.3 ha) and Home
Close go down to grass in April; Top Field stays in wheat. In July the farm buys 30 shearling ewes
and a ram. Watched minute by minute from then to the second winter:

- Eleven field and flock commands, each done or refused with its reason (grass in March, a crop in
  the ground, the flock on it, too many ewes for the pastures, a field that is not pasture).
- The grass followed AHDB's curve and the weather in all 3,516 pasture half hours (full, none or
  half, each for its reason); every gram of it accounted for.
- 71% of what the flock ate was grass and 29% hay (10 t bought, £1,050); the pastures were never
  grazed below 1,200 kg DM/ha and the flock was never short.
- 9 moves by Martha Kittow on foot, 36 minutes on the road, and every change of the flock's place in
  52,741 minutes watched was such a drive. 51 looks in 36 days, none missed, 8 by the farmer from
  home on Sundays, three or more a day at lambing.
- The ram went in on October's day; scanning: 30 ewes carrying 58 lambs (193%), none barren. All 58
  born exactly 145 days after conception, in March and April; 6 died (10%), 52 reared (173%).
- 52 lambs sold fit, 41.1 kg on average, 5.3 to 5.7 months old, £6,940.99; each weighed what the
  NSA growth figures give within 0.5%.
- Five years on: ewes culled at five after four crops of lambs, shearlings bought in, the flock at 30.
- A winter night of heavy rain put flood water on Brook Piece; Martha moved the flock to Home Close
  at first light. `MoveFlock` sends a worker the same way.
- The same twice, and the same when saved and loaded with the flock on the road.
- A farm without pasture has no sheep chunk; every earlier report's hashes are unchanged.

## Limits (later sections)

- One breed of ewe (a Mule type) and of ram; ewes keep one weight all year (no body condition), and
  rams stay with the ewes all year but work only in October.
- Water troughs and shelter are taken as there; only lambing losses in cold rain or snow follow
  from the weather.
- Hay, bought sheep and sold lambs come and go without lorries; dead sheep are not collected.
- A flock on the road is not yet seen by drivers and does not graze the verges.
- The flock eats as one: a short flock is short for every sheep alike.
- Lambs go to the towns, not to a village butcher or shop. No shearing or wool yet.
- One flock a farm. No cattle, pigs or poultry.
- The game view is a placeholder: boxes, no fleece, legs or walk cycle; where each sheep stands in
  the pasture is the view's choice.
