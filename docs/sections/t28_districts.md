# Section 12: real travel between districts, with exact resident state (T-28 G1)

Source: PRD v0.18 T-28 (SYS-06, 07, 21, 22, 24, 25). G0 verified layered geometry, a synthetic
cross-partition handoff, crash-safe checkpoints and the first budgets. G1 asks for "real cross-partition
travel and exact resident state in the paired worlds". G2 asks for reconciled transfers and ledger,
consistent time and access, and recovery after interruption.

Status: branch `g1/t28-districts`, in review. Evidence: `evidence/t28/t28_report.md`. Tests:
`crates/sim/tests/districts.rs`.

## Why this slice next

Everything so far runs as one world. To grow from a village to a town and beyond, work and saves will
have to be split by area, and the PRD's first rule (real agents, no ghosts) has to survive the split: a
person who walks, drives or rides from one area into another must arrive as exactly the same person, on
the second they cross, with nothing lost, doubled or skipped. T-28 G1 asks for that proof with real
travel in the paired worlds, before any of the threading that would depend on it.

## What was built

1. **Districts.** A journaled command, `SetDistricts { metres }`, splits the map into square districts
   50 m to 5 km across (or none, the default), plus one district for the region beyond the map (the
   towns). Each district has a name people can read: its grid square west to east and south to north
   ("district 1:0"), or "the region beyond the map".
2. **Who belongs where.** Everyone belongs to the district they are standing, walking, pushing a cart,
   driving or riding in. Someone in the towns belongs to the region; someone driving to the towns belongs
   to the region from the second they pass the edge of the map until they arrive, and back again on the
   way home. The bus is the same.
3. **Handoffs.** When someone crosses into another district, the district they leave packs their whole
   record and the one they enter unpacks it, on that second. The two are compared field for field and the
   world runs on the unpacked copy. Each handoff is numbered per person and logged (the last 1,024 are
   kept); a handoff delivered twice is applied once.
4. **Finding crossings cheaply.** Nobody is checked every second. After each look the district works out
   the earliest second the person could reach its edge at their top speed plus a quarter, and looks again
   then; someone at home or at work is not looked at until their state changes (they set out, board,
   arrive, die or move away). On the bus, and driving to or from the towns while still on the map, people
   are looked at every second, because the bus can leave the map at any stop. Driving in the towns, they
   are looked at when the regional leg ends.
5. **Saves.** A world split into districts saves an extra `districts` chunk: the size, who belongs to
   which district, each person's handoff count, the recent log and each district's checkpoint (how many
   people and a hash of their packed records). Loading checks every checkpoint against the people loaded
   and names the district that does not match. A world with no districts saves exactly as before, so every
   earlier hash is unchanged.
6. **Nothing reads the districts.** The simulation never asks which district anyone is in; the districts
   are where work and saves will be split later. T-28 proves this: the same day with no districts, or
   districts 100 m, 250 m or 1 km across, ends with the same world (every chunk but the districts and the
   command journal).

## T-28 G1 report (`ec_headless t28`): 37 of 37

Each paired world is split into districts 250 m across at midnight before an ordinary weekday and watched
second by second until the next midnight: everyone on the move every second, everyone at rest every
minute, by the report's own position code (not the district layer's).

| | Village | Dense district | Lifecycle village (10 years) |
|---|---|---|---|
| People, districts | 88 in 3 | 3,241 in 8 | 398 in 8 |
| Handoffs | 149 by 30 people | 13,606 by 1,499 people | 1,440 by 239 people |
| On foot / handcart / driving / bus | 63 / 64 / 0 / 22 | 11,854 / 1,014 / 0 / 738 | 1,062 / 298 / 6 / 74 |
| Wrong district, any second | none | none | none |
| Record packed differs from unpacked | 0 | 0 | 0 |
| Day wall time, no districts / 250 m | 1 / 4 ms | 94 / 539 ms | 18 / 81 ms |

In each world: every handoff happens on the second the person crosses, from where they were the second
before; nobody jumps (the fastest move between two seconds is a car's, or a step off a bus); the day ends
the same with no districts or districts 100 m, 250 m or 1 km across; watched second by second or run in
one go, the day ends on the same hash, districts included; a save made on the second the first walker
crosses after 08:00 loads, runs on and ends on the same hash and the same handoff log as the original,
and the journal replayed from a blank map ends there too; a handoff delivered twice is applied once.

Two journeys are followed: Phyllis Coombe's 108 m walk that stays in one district (85 s; 83 s at
walking pace), and Cyril Fairbairn's commute to the towns by bus: two districts on foot, the bus stop,
then 1,200 s beyond the map, exactly the regional leg, arriving in the towns.

Across the three worlds there were 515 looks per person-day (a look every second would be 86,400).

## Found on the way

- **After loading, people were looked at from the next event, not from the save.** The schedule of looks
  is not saved; it was rebuilt at the first look after loading, which could be minutes later. Two walkers
  who crossed 8 s and 12 s after the save were handed off 21 s and 17 s late, so the handoff log (not the
  simulation) differed. Loading now looks at everyone on the tick the save was made. The test
  `a_save_made_on_a_crossing_runs_on_the_same_however_the_run_is_split` fails without the fix.
- The report's short-walk check followed a walk after a handoff with the whole route's length but only
  the remaining time (169 m in 35 s). Walks are now known by when they set out, and only walks seen from
  their first second count.

## G1 notes and provisional numbers

- **Cost.** Districts add about 5 times the day's wall time in the dense district (94 to 539 ms for 3,241
  people). Most looks are walkers on pavements that run near a district edge, who are looked at every
  second or two. Good enough to prove the handoff; before districts are on by default (G2, T-15 scaling)
  the looks should use the rest of the route, not a straight line to the edge. Recorded for the G1 review.
- **District size.** 250 m is a test size, small enough that village walks cross. The real size will
  come from the scale work, measured on the reference Mac.
- **Margin.** The top speed has a quarter added (walking 1.625 m/s, a car 16.25 m/s). A body is never
  faster than its mode's pace, so this is generous; it only costs looks.

## Not yet (G2 and later)

- Vehicles, dogs, handcarts and the crates on them go where their person goes; they are not handed over
  themselves. Shipments and money moving between districts are T-28 G2 (reconciled transfers and ledger).
- Districts do not run on their own threads. The handoff is the boundary that will make that possible.
- Saves still hold one chunk per system plus the district checkpoints; one chunk per district is scale
  work.
- Recovery after an interrupted handoff is G2.
