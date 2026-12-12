# Section 29: flood defences (SYS-13 part 4; T-09 part 6)

Source: SYS-13 (Core + Next): "Flood risk: terrain elevation, water stage and drainage capacity;
flood zones affect crop yields, routes, structures and occupancy only if enabled. Manage or
mitigate with drainage and flood defenses; player may disable disasters. No unexplained permanent
flooding after weather clears." T-09 (G2): rainfall affects water, travel and field conditions;
disabled flood harm respected.

Status: merged as PR #32 (b20600d) after 2 review findings fixed. Evidence: `evidence/sys13_defences/defences_report.md` (13 of 13) and
`evidence/sys13_defences_wall_holds.png` (Water Lane behind its flood wall at the storm's peak: the
meadow under water outside the wall, dry inside). Tests: `crates/sim/tests/defences.rs` (7) and three
unit tests in `crates/sim/src/defences.rs`. Run it: `cargo run --release -p ec_headless --
defences`.

## Design

Three new journaled commands; nothing changes until one is used (no `defences` chunk), so every
older world, fixture and save is unchanged.

1. **`BuildFloodDefence { kind, points, crest_mm }`** (tag `defence`). The player draws a line on
   the ground: a flood wall (0.3 to 2.1 m high, half a metre wide with its footing) or a flood bank
   (0.3 to 3 m high, 3 m wide along its top, sides of 1 in 3, so a 2 m bank holds 18 m³ of earth a
   metre: the Environment Agency's average). Its top stands its height above the ground at its
   lowest point, the point nearest the brook.
2. **What it holds.** Land is behind a defence when the straight way from it to the nearest point of
   the brook crosses the line an odd number of times. The brook's water stays off land behind it
   until the brook is higher than the defence holds it; then the land behind floods as if the
   defence were not there. When the brook falls back, the land behind drains with it (outfalls with
   flap valves), so nothing is left standing once the weather clears.
3. **Ends.** An open end standing on low ground lets the water round: a defence holds the brook to
   the lower of its top and the ground at its two ends. Its ends must reach higher ground (the
   valley side) for it to hold to its top; a line closed into a ring has no ends. The build message
   says so when the ends are low.
4. **Where.** A wall can stand on the bank top; a bank's toe needs half a metre clear of the
   channel. Not across a brook, through a building or a field, or beyond a brook's valley (nothing
   to hold back). No building can go up on a defence afterwards. Where a defence crosses a road or
   path it has a flood gate (in its price); a gate shut in a flood closes the road where it crosses,
   as the water would.
5. **Ways behind it.** A way near the brook that lies behind a defence along all its length is
   guarded to the defence's level: it stays open until the brook comes over. A way that crosses the
   line is not guarded (its low end is on the brook's side).
6. **Over the top.** Every half hour the defences are checked against the brook: the deepest water
   held back against each, and each time the brook comes over (or round an end), from when to when
   and by how much. The village panel says what each defence holds the brook to and whether it is
   holding water back now.
7. **`FitFloodGuards { building }`** (tag `floodguards`): door guards and airbrick covers on every
   ground floor of a building (homes, shops, workshops; not a flat upstairs). They keep water out
   until it stands 60 cm deep against the walls; deeper, it comes over them and the floor floods as
   before.
8. **`RemoveFloodDefence { defence }`** (tag `rmdefence`): takes a defence down; nothing refunded.
9. **Who pays.** Defences and flood guards are public works: the parish pays in Management (or the
   work is refused before anything is built), the Creative subsidy in Creative, nothing while works
   are off. Flood guards stand for the parish's flood resilience grant.
10. **Eras.** `flood.wall` and `flood.bank` from 1066 (the Commissions of Sewers kept flood banks
    from 1427); `flood.guards` from 2003 (BSI PAS 1188, the tested standard for flood doors and
    guards).
11. **Game.** J draws a flood wall (J again: a flood bank), clicking along its line; Enter builds
    it, clicking the first point closes a ring; [ and ] lower or raise it by 10 cm. The preview says
    what it would hold the brook to, where its gates go and what it costs. U fits flood guards to the
    building looked at. Walls are drawn grey, banks green, red while the brook is over them; with a
    defence standing, the flooded meadow is drawn square by square (2 m) so the dry land behind it
    shows.

## Figures and sources

| Figure | Value | Source |
|---|---|---|
| Flood wall under 1.2 m high | £1,419 a metre (2010) | Environment Agency, *Cost estimation for fluvial defences* (2015), table 1.1, from the Flood Risk Management Estimating Guide (2010 update) |
| Flood wall 1.2 to 2.1 m | £2,905 a metre (2010) | as above |
| Flood bank earth | £188 a m³ under 500 m³, £94 to 5,000, £64 to 15,000, £33 beyond (2010) | as above, table 1.4 (by scheme volume; taken band by band here so a longer bank never costs less) |
| Average bank | 18 m³ a metre | as above (a 3 m top and 1 in 3 sides give 18 m³ at 2 m high) |
| Prices to 2026 | x1.592 (2010), x1.680 (2008) | ONS CPI D7BT (as Section 27) |
| Flood guards | £1,960 a home (standard package: two door guards, two airbrick covers; 2008) | Environment Agency, *Cost estimation for household flood resistance and resilience measures* (2015), table 1.2, from Defra and the Environment Agency (2008); Flood Re (October 2025): entry measures £1,500 to £3,000 |
| Guards keep out | 60 cm | the same guide: door guards above about a metre are not recommended (water pressure); 0.6 m is where letting water in and building to recover (resilience) becomes the better choice |
| Wheat under water | dies where it stands after four days of its life (two when warm) | Section 20 (UMN Extension); ADAS for Defra (2014): winter wheat loses 20% under water for less than 15 days and all of it beyond |

## Results

- **Prices.** A 100 m wall under 1.2 m high: £225,865.44; 1.5 m high: £462,395.41. A 100 m bank 1 m
  high (600 m³): £164,584.12; 2 m high (1,800 m³): £344,130.43. Flood guards: £3,292.89 a ground
  floor.
- **Water Lane behind a wall.** The T-09 part 5 storm (Hazel Brook to 0.88 m) flooded 5 places on
  Water Lane with no defence. A 1 m wall on the bank top, 159 m with its arms run up the valley side
  (£360,932.97; refused in Management with the parish's £16,708.71; paid from the start-up grant;
  paid by the subsidy in Creative), held 28 cm of water back: nothing flooded and Water Lane never
  closed (53 half hours closed without it). The village street through the ford, on the brook's
  side of the wall, closed as before.
- **Stopping short.** The same wall without its arms holds the brook only to the ground at its ends
  (0.60 m): the brook came round it and the same 5 places flooded.
- **Over the top.** A 0.3 m wall (holds to 0.90 m) through 120 hours of heavy rain (brook to 0.99 m):
  the brook came over for nearly three and a half days, 5 places flooded behind it, the first
  32.5 hours later than with no wall, and the land behind was dry again once the brook fell below the wall's
  top (with no wall, 20 cm still stood at the lane's buildings at the end of the watch).
- **Flood guards** on all 7 ground floors of Water Lane (£23,050.23) kept out the 28 cm that stood
  against the walls; nothing flooded. With deeper water (a bigger brook in the tests) the water came
  over them, later than into unguarded floors.
- **A field behind a bank.** Long Meadow (0.95 ha of wheat, its west end on the meadow) through the
  T-09 part 3 spring flood: 11 of its 10 m squares drowned with no bank; behind a 0.6 m flood bank
  (188 m, 541 m³, £155,822.26) none.
- Hash and save: the same storm gives the same result, and a run saved and loaded mid-storm ends
  the same. Every earlier report's results are unchanged against main.

## Limits

- Heights are the brook's stage over the land, as in Section 19: there is no volume of water. Once
  over a defence, the land behind floods to the brook's level at once; a short spell over the top
  would really put in less.
- A defence holds against the brook only. Rain falling behind it drains freely (no surface water
  flooding, no pumps).
- Gates shut in a flood close the road where it crosses the line; they cost nothing extra and are
  not drawn.
- No upkeep, no failure (breach) and no wear: a wall or bank lasts for ever. The guide's maintenance
  costs are small (tens to hundreds of pounds a kilometre a year); breaching is a G3 or GP-060
  question.
- Flood guards are always in place: nobody has to put them up before the water comes.
- In England most of a defence scheme's cost comes from the government's Flood Defence Grant in Aid;
  here the parish pays all of it, so a parish in Management needs the start-up grant (or far more
  rent) to build one. Grants come with GP-040 (a G2 balance question).
- Drainage (field drains, ditches) is not built: the ground's water already drains by the weather's
  soil water balance.
- Defences are drawn as lines; their width only keeps buildings and fields off them.

## Next

Ice and snow on the roads (weather on travel), then the G2 integration items: two settlements and
trade, T-06, T-08, T-19, the ten-year soak.
