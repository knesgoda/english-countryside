# Section 22: flood water into buildings (SYS-13 part 3, T-09 part 5)

Source: PRD v0.18 SYS-13 (weather, water and the environment acting on the built world; floods with
consequences people can see and plan around) and T-09 G2 ("disabled flood harm respected"; harm
that follows from the water, not from a script).

Status: merged to main (PR #23). Evidence: `evidence/sys13_flood_harm/t09e_report.md` (14 of 14) and its saves,
`evidence/sys13_flood_harm_water_in.png`, `evidence/sys13_flood_harm_caravans.png`,
`evidence/sys13_flood_harm_shop_shut.png`. Tests: `crates/sim/tests/damage.rs` (7), two in
`crates/sim/src/damage.rs` and one in `crates/game/src/damage_view.rs`. Run it:
`cargo run --release -p ec_headless -- t09e`.

## Design

1. **Water gets in** once the water standing on the ground at a building (the brook over its banks
   and out across the meadow, Section 19) is deeper than the ground floor stands above the ground:
   150 mm, the least height of a damp-proof course above the ground outside. It is looked at every
   half hour at the building's lowest corner. Only ground floors flood; a flat upstairs stays dry.
   With flood harm off (`SetFloodHarm`), the water rises and falls on the ground exactly as before
   and nothing gets in.
2. **Damage** follows the deepest water over the floor and the floor's area (the building's
   footprint shared between the places on its ground floor): £200 a square metre for the first water
   in and £350 more for every metre of depth, no more past 1.2 m. The insurer pays the builders; the
   owner pays the excess (£250 for a home, Flood Re's fixed excess; £1,000 for a business, or what it
   has) through the money ledger. A shop's stock on the shop floor is spoiled (the stock ledger's
   "spoiled by flood water").
3. **Drying out and repairs** start when the water goes down and take three months for the first
   water in and about seven and a half more for each metre of depth, a year at most; on the
   village's clock each of its days stands for 13 real ones, as for the crops. Water in again before
   the repairs are done starts the drying over: one record, one claim, one excess.
4. **Living with it.** While the water is in, the family at home stays upstairs. Then a household
   whose home is being repaired lives in a caravan on the drive, so it is still at home, until the
   repairs are done; nobody new moves into a home under repair. A shop, workshop, school, surgery or
   other workplace is shut from the moment the water comes in until it is repaired: its staff have no
   work, nobody plans to go there (shops, school, GP lists, jobs all skip it), whoever is in re-plans
   the day and goes home first, and anyone who arrives is turned away at the door with the reason.
   Children in a school when it floods are fetched home straight away; a flooded surgery's booked
   appointments are called off and the requests wait again (or go to the towns' practice), with no
   missed appointment counted.
5. **Kept from home by the water.** Anyone whose walk home is blocked by flood water now waits
   where they are (with any children) and tries again every quarter hour, going as soon as the way
   is clear, instead of staying out overnight. Other trips blocked by water are given up, as before.
6. **Saved** as an optional `damage` chunk, written only once water has got into a building: every
   earlier report and save is byte for byte the same (checked against main for 19 reports; only the
   GP report's wall-clock timings differ).
7. **The game view.** A building with flood water in it is drawn dark and muddy; one being dried out
   and repaired is drawn pale (plaster stripped); each household out of its home has a caravan
   beside the house on the drive. The building panel says what the flood did to each place (water
   over the floor now, shut or living in a caravan until when, the damage and what the owner paid,
   stock spoiled), and the village panel lists every building not yet put right.

## Numbers

| What | Value | Source |
|---|---|---|
| Floor above the ground | 150 mm | Approved Document C: a damp-proof course at least 150 mm above the adjoining ground |
| Damage | £200/m² + £350/m² per metre of depth, to 1.2 m | game curve, shaped like the Multi-Coloured Manual's depth-damage curves; a 72 m² cottage at 60 cm costs about £30,000 |
| Average domestic flood claim | about £30,000 (2025) | ABI |
| Home excess | £250 | Flood Re's fixed excess on flood claims |
| Business excess | £1,000 | game choice |
| Repairs | 91 real days + 228 per metre of depth, a year at most | families out about six months (Fishlake 2019, Storm Babet 2023); most homes repaired before the year is out (The Flood Hub's recovery timeline) |
| Caravan on the drive | while repairs last | Fishlake 2019: families in caravans on their drives months on |

## Evidence (`ec_headless t09e`, 14 of 14)

Brookside (Section 19) gets Water Lane, a street 18 m east of Hazel Brook, with a cottage, a pair of
terraced houses, a village shop with a flat over it and a joiner's workshop built down on the meadow,
and two cottages up the valley side across the lane, all lived in or staffed. A winter storm of heavy
rain for 36 hours puts the brook 29 cm over its banks:

- Water got into the five ground floors on the meadow, 11 to 13 cm over their floors at worst, each
  in the first half hour it was deeper than 15 cm at the lowest corner; the two cottages up the
  valley side and the flat above the shop stayed dry.
- £112,486.80 of damage, by depth and floor area; the three households paid £250 each, the shop and
  the workshop what they had of their £1,000. 84 units of stock on the shop's shelves were spoiled.
- The shopkeeper, a customer and the joiner were in when the water came in. Each re-planned to go
  home and waited where they were until the way home was clear the next evening, then went.
- The three flooded households stayed upstairs, then lived in caravans on their drives for nine
  village days (about four months), home every night, and moved back in when the repairs were done.
- Nobody set off for the shut shop or workshop and nobody shopped there; the morning they reopened
  the joiner went back to work and customers came back to the shop (to shelves the flood had
  emptied: its goods-in has no cart way, so no delivery can come).
- A second storm during the repairs put water in again: the drying started over, one claim, no
  second excess.
- With flood harm off, the same water stood round the same buildings half hour by half hour and
  nothing got in. Without Water Lane nothing in Brookside floods and the save has no damage chunk.
- The same twice, and the same when saved and loaded during the repairs.

Tests add: someone on the way turned away at the shut shop's door and re-planning from there; a
shut school keeping its pupils at home with nobody left alone; a school flooded in the day with its
pupils in it, every one fetched home and looked after (an adult with a baby away from home when the
day is re-planned stays with the baby); a shut surgery booking nobody, and one that floods calling
off its booked appointments with no missed appointment against anyone; a home under repair taking
no newcomers until it is done; the damage surviving a save.

## Limits (later sections)

- Only ground floors flood, all at 150 mm above the ground; no cellars, raised thresholds, flood
  doors, air-brick covers or sandbags; water gets in at once, with no seepage.
- One damage rate for every kind of building and its contents; the insurer always pays, with no
  premiums, flood defences or Flood Re eligibility.
- Builders come from the towns and are not seen; the caravan is the view's, not the sim's.
- Spoiled stock is written off, not claimed; a shop is restocked only by deliveries.
- Roads, crops and farm buildings take no harm from the water yet (closed ways only).
