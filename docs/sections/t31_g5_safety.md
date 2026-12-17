# Section 70: harm across fidelity tiers over long runs (T-31 at G5)

Source: T-31 (G5, SYS-27): "rural and dense fixtures, calibrated risk across fidelity tiers,
persistent contact deduplication, accelerated time, bounded active bodies, service queues and
agreed Mac budgets"; SYS-27 at G5: "performance, long-run safety rates, settings, persistence and
acceptance"; COL-02 (no repeated injury from persistent contact), COL-05 (risk calibrated to
equivalent conditions; no arbitrary crashes; the camera must not change risk) and COL-06 (harm
settings; peaceful play; settings never erase outcomes).

Status: merged (PR #76, fdea580). Checks: `ec_headless t31g5` (14). Evidence: `evidence/t31_g5/`.
Tests: `crates/sim/src/t31g5_tests.rs` (9).

## What changed in the game

- **Now and then someone on foot steps out without looking (a lapse).** Until now nobody in
  normal play ever stepped into the road carelessly: the only collisions were the scripted ones
  in the T-31 fixtures. Now, when someone on foot reaches a kerb where they would wait for a gap
  in the traffic, on that first look they may step out anyway, with their party and a dog on a
  lead. Nothing else about them changes. Drivers who can see them brake after a second (as for
  the scripted faults); most stop short, some cannot. Whether anyone is touched, how hard, and
  how badly hurt, is the ordinary contact check and outcome draw. The road, the traffic and the
  weather (grip) come in through the physics, not through the chance.
- **The chance** is drawn once per person per kerb from the world's own `lapse` stream, keyed on
  who and when: never on who is watched or where the camera is. It is drawn only where the gap is
  the one thing to wait for: a lapse is not looking for a gap, nothing more. Nobody lapses past a
  vehicle over the crossing, a vehicle in the junction whose way crosses theirs, or a red man.
- **The setting.** `SetLapses{per_million}` (journal tag `lapses`), 0 to 1,000,000. 0 turns lapses
  off: people always wait for a gap ("avoidance only" with harm off too). New games start at
  `LAPSE_PER_MILLION` = 625 (one gap wait in 1,600). Worlds from before this section have no
  lapses and no `safety` part, so they load and run as before. Changing the setting changes only
  kerbs reached afterwards; what happened stays (COL-06).
- **Saved:** the `safety` part (the setting, metres walked, gap waits, lapses, the last 100 lapses
  with who and where), written only once lapses are used. Each lapse is in the village log: "Ann
  Smith stepped out into Fore Street without looking".

## Calibration

The yardstick is Great Britain's: DfT, Reported road casualties GB, pedestrian factsheet 2024:
19,176 pedestrian casualties over 15.19 billion miles walked, 1,262 per billion miles (27 killed,
383 seriously injured, 852 slightly).

Real lapses are too rare to count in days (in the 3,000 town about one every three weeks of
play), so the report runs both fixtures at a raised chance and scales back. With every gap wait a
lapse the harm per lapse is lower (9% against 12% at one in 20): the scenes of earlier lapses hold
the traffic that would have hit the next. So the rate is set from eight weeks (two villager years,
all seasons) at one gap wait in 20, where scenes rarely overlap: 26 hurt over 424,000 km walked in
the two fixtures, which at one in 1,600 is about 1,230 per billion miles (GB 1,262). The rural
region adds miles walked but almost no harm (lanes with little traffic); the town alone is about
1,660. At the game's own chance no earlier scene ever holds traffic, so its harm per lapse may be a
little above the one-in-20 figure. 26 people is a small count: the rate is good to about a fifth
either way.

**How badly:** killed or seriously hurt 46% (GB 32.5%), killed 12% (GB 2.1%). Deaths are too high:
every impact here is at the traffic's speed (20 to 30 mph), because vehicles have no slow
manoeuvres (no acceleration, creeping in queues or slowing to turn), where many real low-speed
collisions happen. The death odds by speed are now the UK's (Richards 2010, DfT Road Safety Web
Publication 16: about 9% at 30 mph, 50% at 40 mph), not Tefft's US figures, which were more than
twice as deadly at 30 mph (about 22%). Fixing the speed mix belongs with the traffic model's acceleration work.

## Found and fixed by the long runs

Fourteen-day runs of both fixtures, first with nobody careless and then with everyone careless,
turned up these. Each is fixed; the report's checks cover them.

1. **Lawful crossers were hit.** With nobody careless, 5 people were hit in a fortnight in the
   rural region and more in the town. Now none in either.
   - At a junction, drivers checked only the crossings on the arms they came from and went to; on
     a tight T junction a car turning right drove over the crossing on the third arm at 30 mph.
     Now a vehicle at the line waits while anyone on a crossing at the junction is in its path
     (`walker_in_path`), and people wait while any vehicle is inside the junction.
   - Drivers braked for people stepping out only when the person was out of turn (scripted
     faults). Now they brake for anyone stepping off a kerb who is in their way (a county ambulance
     hit two people crossing lawfully).
   - A walker's position jumped back into the road where a short piece of road meets a junction:
     a node inside the crossing's span put a knot at the end of the crossing, up to 10 m back (a car
     released as they reached the far kerb hit them there). Those knots are left out now (test
     `walkers_never_jump_back_where_a_short_way_meets_a_junction`, which fails on the old layout).
2. **A standing car "hit" people.** Someone getting up after treatment beside the car that had hit
   them was hit by it again every 37 minutes, and a fortnight in the town recorded 300,000 contacts
   between queued cars and people (and dogs) picking their way between them. A vehicle standing
   still is now no contact for someone crossing or getting up (they pick their way between cars
   that, in this model, stand nose to tail with no gaps); someone out in the road on a fault who
   walks into its side is still a harmless contact, as T-31 G1 asks.
3. **Cars stacked into one spot at a scene.** Cars let through a junction onto a road held by a
   collision all stopped at the same point. Now a car does not enter a junction unless the road
   beyond has room before the held traffic (anywhere along its way on that road).
4. **Scenes that never cleared.** The ambulance queued behind traffic held for its own scene; an
   ambulance gave way forever to a car held at the line by the scene it was going to; an animal
   rescue van (no blue lights) queued behind 350 cars held for the dog it was coming for. Now
   vehicles on blue lights, and any responder on its way to an open scene, go to the front of a
   queue and pass the queued-back rule; traffic held at the line by a scene ahead holds up nobody.
5. **Death odds by speed** were US figures (see above).
6. **Contacts outside a crossing** were described as "in a watched area" even with none; now "down
   in the road" or "in the road, not crossing", whatever is watched.
7. **A queue held for a scene was called stranded.** With fix 3, cars wait at the junction (not
   in its box) while a scene ahead leaves no room, about an hour for someone badly hurt on the
   crossing in T-31 G2d. The check for stranded queues (nobody waits over 20 minutes) let such a
   queue off only while the car at the line said it was held for the scene, but that car also
   waits at the lights and gives way in turn, and once the scene clears it goes and the next car
   has waited the whole hour. Now the check goes by where the scenes are: a queue at a junction
   with a scene on a road out of it (up to the next junction), open or cleared in the last 20
   minutes, is waiting for the scene. A queue held that long with no scene is still reported
   (test `a_queue_held_for_a_scene_is_not_stranded_until_well_after_it_clears`). Traffic at the
   line held by a scene now holds up nobody whatever it last waited for.
8. **Found by the code review** (each with a test that fails on the old code):
   - A lapse skipped every check after the gap wait, not just the gap wait: in the region nearly
     half of all lapses walked someone into a car over the street crossing (Pump Lane, Day 2
     08:33). Now a lapse is drawn only where the gap is the one thing to wait for
     (`a_lapse_skips_only_the_gap_wait_not_a_car_over_the_crossing`).
   - Fix 1 above had people at a junction wait for any vehicle inside it; in the region 31 of 37
     such waits were for vehicles going straight through on the other road. Now they wait for a
     vehicle coming from or going to their arm, or any other whose way out passes within reach of
     their crossing (`people_on_foot_wait_only_for_vehicles_whose_way_crosses_theirs`).
   - Fix 4 above let every responder on its way to a scene pass a road queued back to the
     junction. Only blue lights do now; a van without them (animal rescue) waits like anyone,
     unless that queue is held for a scene, where the police wave it through
     (`a_van_without_blue_lights_waits_where_the_road_ahead_is_queued_back`).
   - Declined: drivers now brake for anyone in their way stepping off a kerb, lawful crossers
     included, and the braking counters count them. That is what a driver does; it is rare, as
     people crossing by the rules wait for a gap, and the T-30 check that nobody crossing makes a
     driver brake still passes. The counters' description says so now.
   With these the harm per lapse fell (17% to 12% at one in 20), so the new-game chance went
   from one in 2,500 to one in 1,600.

## The checks (`ec_headless t31g5`)

Both fixtures are new games (harm on, lapses at the new-game rate): seed 52's region (rural, 823
people) and the T-15 town of 3,000 (dense, about 3,200 people). Each lives a fortnight with lapses
off, at the new-game rate, at one in five and with every gap wait a lapse, and eight weeks at one
in 20. Then, on the region, around its first harmful contact: a twin with 8 people watched and an
area checked body by body; a save made while the car stands against the person it hit; the same
hours run a second, a minute, five minutes at a time and in one jump; harm off; lapses turned off
part way. Fourteen checks:

1. Both fixtures are new games with harm on and lapses at the new-game rate.
2. With lapses off, a fortnight hurts nobody in either.
3. Calibrated per mile walked against GB (within 25%).
4. Lapses are drawn at the chance set; harm per lapse falls as more lapse.
5. How badly: KSI share near GB's; the killed share above it (named).
6. At the new-game rate a lapse is rare, and nothing is left waiting.
7. Watching people and areas changes no contact and no outcome (tiers and the camera).
8. A continuing contact is one incident, also across a save in the middle of it (COL-02).
9. Time steps of 1 s, 60 s, 300 s and one jump give the same world.
10. Bodies in the road, the contact sweep and the incident record stay bounded.
11. Bursts of casualties queue for ambulances and police, the next county helps, every scene is
    reached and cleared.
12. Settings: harm off hurts nobody; lapses off part way stops new ones and keeps the past.
13. The setting and its record are saved and journalled.
14. Fast enough for the fastest game speed (300x: a game hour in under 12 s) here; the M5 Mac
    figures come from the T-15 run (needs Kevin's one Remote Control approval).

## Limits

- Lapses happen only at gap waits: no one runs out mid-block, from behind a parked car, or at a
  green man; dogs never slip their lead or leave a garden on their own.
- Impact speeds are the traffic's speed (no acceleration or slow manoeuvres), so deaths are about
  five times GB's share.
- Where traffic bunches (no car-following between junctions) someone can be struck by two
  vehicles in the same second; each is its own incident.
- People cross through standing queues (no gaps between cars); that is no contact.
- Walking along lanes without pavements is not modelled; the rural region's harm is near zero.
- No switch in the game yet: like harm itself, lapses are set when a game starts; the settings
  screen (saved player settings) is T-18.
- Container timings only; the Mac budget comes from T-15's run.
