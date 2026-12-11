# Section 20: farms, fields and winter wheat (SYS-12 part 1, T-09 part 3)

Source: PRD v0.18 SYS-12 ("Field polygons own land use, soil moisture, season, crop, stock and
productivity", "Farmers/farm employees have homes, tasks and shifts. Distribution links farms to
shops/markets and external regions", "harvest and restocking linked to real food supply") and T-09
G2 ("Crop/stock changes by season ... rainfall affects water, travel and field conditions; disabled
flood harm respected").

Status: branch `farms/fields`, in review. Evidence: `evidence/sys12_farms/t09c_report.md` (12 of 12)
and its saves, `evidence/sys12_farms_sowing.png`, `evidence/sys12_farms_spring_flood.png`,
`evidence/sys12_farms_harvest.png`. Tests: `crates/sim/tests/farm.rs` (9), `crates/sim/src/farm_tests.rs` (1)
and one in `crates/game/src/field_view.rs`. Run it: `cargo run --release -p ec_headless -- t09c`.

## Design

1. **A farmyard** (`ec.farmyard`, 30 by 24 m) is a workplace with a farm gate onto a road or yard,
   and two jobs: a farmer (06:00 to 17:00) and a farm hand (06:30 to 16:30), Monday to Saturday. The
   labour market fills them like any other job; the farm is a business with its own account.
2. **A field** (`AddField`, journaled) is drawn as its corners (3 to 12, any shape whose sides do not
   cross), 0.5 to 50 hectares, worked from a farmyard. It is refused, saying why, across a road or
   lane ("Road 9 runs through it"; footpaths may cross it), within 2 m of one (room for the hedge),
   over a building, over another field, over a brook, with no road, lane or yard within 25 m for a
   gate, or with the weather off (crops grow by the weather). Its gate is where it comes nearest a
   road, lane or yard: a short track joins the two, and the field is a place of its own the farm's
   hands can walk to. Once drawn, a field keeps its land: a road or lane (a footpath may cross it),
   a building or a brook is refused where it lies ("would run through Top Field", "would stand in
   Top Field", "Top Field lies where the brook would run").
3. **Winter wheat.** Every field grows it. The villager year's 28 days stand for the real year's 365,
   so the crop lives about 13 of its days in each of the village's. It counts warmth, not time: it
   comes up after 150 °C days (AHDB), and flowers and ripens on warmth weighted by the length of the
   day (so a crop sown in September and one sown in November flower within a few days of each other
   in June, as real wheat does). Nothing grows below freezing.
4. **The work.** Sowing opens on autumn day 2 (mid September) and runs to the end of winter (late
   February, AHDB's last safe sowing); sowing finished after early November costs 3% of the yield for
   each village day late. Every half hour, after the weather's step, the farm looks at each field
   that wants work and sends out up to two of its hands who are at the farmyard, on shift and with an
   hour of it left. They walk out to the field gate (a trip of their own, "going to work in the
   fields") and work only while they are there. Work stops, and they walk back, when it gets dark, it
   rains or snows, snow lies, the ground is wetter than it can hold (it is not worked until it drains
   to field capacity), flood water stands on it (with flood harm on), or their shift ends. While it
   waits, the field says why ("the ground is too wet to work", "it is dark", "nobody free yet").
   A hand drills 1.5 ha an hour; cutting goes at 1.25 ha an hour (the combine, with a second hand to
   cart the grain).
5. **The crop's year.** Losses build up as it grows: waterlogged ground while it grows (up to 15%),
   dry ground while the grain fills (up to 10%), rain on the ripe crop before it is cut (up to 15%),
   and late sowing. With flood harm on, water standing on a 10 m square of it for four days of its
   life (two when warm, UMN Extension) kills the wheat there. Untouched, a field gives 8.5 t/ha;
   UK wheat gives 7 to 9 (DEFRA, 7.2 in 2025). A ripe crop left uncut until the next sowing is lost.
6. **Money and grain.** Seed, fertiliser and sprays, £600 a hectare (AHDB costings), are bought
   from the merchant in full before anyone goes out to sow a field; a farm that cannot pay (its
   overdraft spent) does not sow, and the field says why ("the farm cannot pay for the seed and
   fertiliser"). Cut grain goes into the farm's store, kilo by kilo, as it
   is cut (a `Grain` ledger in kilograms, `Granary` accounts), and when the field is done it is sold
   to the merchant in the towns at £205 a tonne (AHDB feed wheat, October 2026). The farm runs on an
   overdraft of up to £20,000 between harvests, keeps a float for the next sowing before paying its
   owner, and pays no business rates (farmland and farm buildings are exempt). The invariants check
   that the grain held is the grain cut less the grain sold, and each store against its ledger.
7. **Saved** as an optional `farm` chunk: worlds without fields, the frozen fixtures and every
   earlier report and save are byte for byte the same.
8. **The game view.** Each field is a patch of its shape coloured by its crop: bare stubble, brown
   drilled earth, young green wheat darkening as it grows, yellowing as the grain fills, gold when
   ripe. While it is sown or cut the worked squares show row by row, back and forth as a drill or
   combine goes, with the hands at the head of their share of the work. A hedge runs round it, with
   gate posts, and the squares the water killed are marked. **H** draws a field: click its corners
   near a farmyard, then Enter (or click the first corner); the preview says how big it is and where
   its gate will be, or why it cannot be. Click a field (no tool) for its panel: its crop, who is out
   in it, its year and its harvests. The village panel lists every field and the last harvests. The
   farmyard is in the building tool (B).

## Numbers

| What | Value | Why |
|---|---|---|
| Crop time | 13 crop days for each village day | 365 / 28 |
| Up | 150 °C days | AHDB wheat growth guide |
| Flowering, ripe | 2,250 and 3,700 °C days weighted by daylength² | calibrated so a mid-September sowing flowers in June and is ripe in early August |
| Sowing | autumn day 2 to the end of winter; 3% a village day after autumn day 5 | AHDB: mid September to February, late sowing costs yield |
| Potential | 8.5 t/ha | UK 7 to 9 t/ha (DEFRA) |
| Inputs | £600/ha | AHDB costings: seed £74, nitrogen £366 (2022, since fallen), sprays £205 |
| Price | £205/t | AHDB, 12 October 2026: November feed wheat futures £206/t |
| Drowned | 4 days of the crop's life under water, 2 when warm | UMN Extension: wheat survives 3 to 4 days' flooding, less when warm |
| Work rate | sow 1.5 ha/h, cut 1.25 ha/h a hand | a 4 m drill and a small combine |
| Crew | 2 a field | |

## Evidence (`ec_headless t09c`, 12 of 12)

Brookside (the Section 19 village, Hazel Brook through it) gets a farmyard on Bridge Lane and two
fields: Top Field (3.4 ha, up on the plain to the west) and Brook Piece (2.3 ha, running down to the
brook, its low end on the meadow). Watched minute by minute from the spring to the end of the next
summer:

- Seven fields refused, each for its own reason (a road through it, the farmyard, another field, the
  brook, crossing sides, no road in reach, the weather off).
- Both hands (Martha and Stanley Kittow) walked out at first light on the first day sowing opened:
  Top Field sown 07:03 to 08:30, Brook Piece 09:04 to 10:00. Up the next day; flowering on summer
  day 1, ripe on summer day 5, cut the next morning. 19 pieces of work, every one in a half hour
  the field could be worked, every square metre by someone standing in the field who had walked out.
- Top Field 25.7 t (7.7 t/ha), Brook Piece 17.7 t (7.6 t/ha), after 10% lost to a dry summer. 43.4 t
  cut, 43.4 t sold for £8,889.82; £3,401.28 on inputs. Every kilo and penny in the ledger.
- A wet autumn (rain held for 4 days from the opening): the ground stayed too wet to work for 32
  half hours after the rain stopped; sown on winter day 1 (late November), each half hour of waiting
  with its reason.
- A spring flood (14 hours of heavy rain): Hazel Brook rose to 0.80 m, over the meadow at Brook
  Piece's low end; with flood harm on 30 squares (0.3 ha) drowned and Brook Piece gave 14.6 t, against
  16.7 t with flood harm off (nothing drowned, the work not held up). Top Field, up on the plain, the
  same either way.
- The same twice, and the same when saved and loaded mid-harvest with both hands out in the field.
- A village with a farmyard but no fields has no farm chunk and nothing scheduled; every earlier
  report's hashes are unchanged.

## Limits (later sections)

- One crop, winter wheat, on every field: no pasture or sheep yet (next), no spring crops,
  rotation, straw or fertiliser timing.
- The ground is the village's: one topsoil for every field. Flood water is the only thing a field
  has of its own.
- The farm's machines are not drawn or tracked on the roads, and the grain goes to the merchant
  without a lorry: no farm traffic yet.
- The grain goes to the towns, not to the village shops (the shops sell packaged goods).
- A villager year of crops pays for only four weeks of wages, so farms look richer than real ones.
- Fields cannot be moved, reshaped or removed yet; their boundaries are hedges only (no walls).
- The game view is a placeholder: flat colour, lines and posts, no crop meshes, tramlines or
  machines.
