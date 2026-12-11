# Section 11: shops with homes above them, timed stairs, and mid-trip replay (T-22 G1, T-04 G1)

Source: PRD v0.18 T-22 (world engineering: "G1 verifies separate shop and dwelling occupants, entrances
and timed vertical access ... Verify that physical crossings connect only through declared graph
junctions"), T-04 (core engineering: "G1 repeats the check with a real mid-trip resident and schedule"),
the paired reference worlds (PRD lines 105 and 820: the same ground-floor shop with a dwelling above in a
village and a dense district, real household, unit, trip and stock state at G1), and SYS-04's rule that
"stairs/lifts/vertical circulation may be abstracted but account for access and time".

Status: branch `g1/prep`, in review.

## Why this slice next

These are the G1 gate tests the code could already meet once a few gaps were closed. Writing the checks
found three real faults, all fixed here:

1. Stairs took 2.3 s a storey (3 m of climb at walking pace on the flat). Now 10 s.
2. The catalogue's village shop had its flat on the first floor but its door at street level, with no
   stairs at all.
3. The hand-built G0 village had the same flat-without-stairs fault, and Mill Lane ran straight through
   the house at 39 High Street.

## What was built

1. **Timed stairs.** A storey of stairs counts as 13 m of level walking: 10 s at walking pace, about
   the rate people climb house stairs (3 m at 0.3 m/s). Every trip that uses stairs takes that time, and
   someone on the stairs is part way up them for those 10 s (the person panel says "on the stairs, going
   down from the first floor to the ground floor"). Up and down take the same time for now.
2. **The village shop's flat** has a first-floor landing up a stair from its street door, like the
   corner shop's flats. New placements only: saved games keep the buildings they were built with.
3. **G0 village v2.** The flat above the Stores is up a stair; no house stands on Mill Lane (one more
   cottage on Church Lane instead). The acceptance run still passes 23 of 23; its hash moves from
   9dbdd319df11ba21 to c0ff95a6546aab60 and the fixture version from 1 to 2.
4. **Three audits** (`audit.rs`), each read-only, listing what is wrong in plain words:
   - *crossings*: any two ways that meet in plan away from a node they share must pass at least 4.5 m
     apart in height (a bridge); where three or more roads meet there is a junction record; no way runs
     through a building;
   - *vertical access*: every stair is one storey straight up and takes 10 s; landings lead only to
     stairs; every upstairs home has its door on its own floor, reached from the street door by exactly
     that many flights;
   - *mixed use*: households live only in homes, one to a home; the shop front, the home's door and the
     goods door are different doors, and getting from home to the shop means going out to the street;
     nothing passes between a shop's books and a household's except sales (each paid for), wages and an
     owner's money in or out.
5. **The paired worlds** (`paired.rs`), both laid out on a blank map by the town builder's ordinary
   commands and filled by arriving households, each with a bus stop and a footbridge over the regional
   road:
   - the village: 40 homes, 90 people, two village shops with a flat over each; the Grocers are invited
     into the first flat before anyone else arrives, and Ann keeps the shop below;
   - the dense district: 1,500 homes, 3,244 people in blocks of flats and corner shops with two flats
     over each; the Patels (Ravi keeps the shop) and the Hughes couple are invited over the first one.
6. **T-22 G1** (`ec_headless t22`): both worlds audited as built and watched through a weekday; every
   walk down from upstairs is checked at each landing on the 10 s mark and a second before the bottom.
   The audits are also run on the other fixture worlds, and on copies with six faults put in by hand.
7. **T-04 G1** (`ec_headless t04`): the first person caught on the stairs, walking along the street and
   riding the bus, in both worlds; and a commuter driving to the towns in the lifecycle village (nobody in
   a young town can afford a car; the first is bought in that village's sixth year). Each moment is
   saved and loaded, and the command journal is replayed on a blank map to the same second; the three
   copies then run side by side.

## Evidence

- `evidence/g1_paired/t22_report.md`: 20 of 20 checks. The village (90 people, 143 walks, 2 walks down
  the stairs, 9 deliveries at the goods door), the dense district (3,244 people, 6,553 walks, 2,192 walks
  down watched with 5,471 position checks, 136 deliveries at the goods door, 70 households over 35 shops,
  548 flights of stairs), the four older fixture worlds clean, and all six hand-made faults caught.
- `evidence/g1_paired/t04_report.md`: 7 of 7. Every save loads back byte for byte, every replay is the
  same world at that second, the person stands in the same place every second until they arrive (215 s
  to 1,213 s compared), and the three copies end the day with the same hash, the same event trace and the
  same record for the person. The village saves are kept beside it (the district's are 3 MB each and are
  made by the command).
- Time and distance: walking 1.3 m/s; a drive to the towns 387 m on the map plus 15 km beyond in 21
  minutes (12.2 m/s average).
- `evidence/g1_paired/stairs_inspector.png`: Tom Grocer on the stairs from the flat over the village shop.
- Re-run fixtures: acceptance (v2) 23 of 23; T-05 15 of 15 (one child from the shop's flat now reaches
  school a minute later, 07:55); T-07 14 of 14 (same report, new hash: the village shop has a stair);
  T-30 60 of 60 and T-31 12 of 12 unchanged; ten-year town: same year-by-year table, new hash
  2191751762cc5e86.
- Benchmark ladder (`evidence/bench_cloud_container/ladder_g1_structure.md`): hashes moved (stairs);
  times within the cloud container's run-to-run spread.
- 7 new tests (`crates/sim/tests/structure.rs`).

## Provisional numbers (for G1 review)

| Number | Value | Why |
|---|---|---|
| Stairs | 10 s a storey, up or down (13 m of level walking) | Climbing house stairs runs at about 0.3 m/s of height. Down is usually a little quicker; kept equal until lifts and taller buildings need the difference. |
| Storey | 3 m | Unchanged. |
| Clearance for one way over another | 4.5 m | Unchanged (the construction rule the audit checks against). |

## G1 notes and known limits (honest list)

- **T-28 G1 is not here.** It needs the world split into districts (partitions) so people really cross
  from one to another; that is its own section.
- **No lifts.** Every upper floor is stairs. The tallest building is three storeys.
- **Nobody can afford a car in a young town.** Arriving households bring £500; a car takes £3,500. The
  driving case therefore comes from the older lifecycle village. Worth a look when the economy is tuned.
- **Shops trade with households only through sales, wages and the owner's money.** Rent goes to the
  parish, not to a landlord in the same building; a landlord living over their own shop is not modelled.
- **Moving house and arrivals happen in the small hours** (the nightly round). The T-04 cases are caught
  from 06:00 so they are ordinary daily trips.
- **The audits check the network, not the drawing.** A way drawn on the map that the network does not have
  (scenery) is invisible to them.
