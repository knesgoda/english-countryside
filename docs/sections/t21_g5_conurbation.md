# Section 66: two settlements grow until they touch (T-21 at G5)

Source: T-21 (G5): "Seed two separate settlements within a continuous irregular region. Extend
roads/rail and zone/develop parcels until their built-up areas touch; optionally keep green
space between them in a parallel scenario. No tile-wall or forced square purchase restricts
placement. Verify original IDs/names/addresses/households/ledgers are unchanged, metro totals
reconcile, cross-boundary trips work, separate governance can persist, and save/reload
preserves both histories and the conurbation." SYS-01 (organic conurbation): a multi-centre
conurbation, an optional player-assigned metropolitan name, physical contiguity, commuting and
administrative merger not conflated, joining never transferring balances, ownership or
residents, and metropolitan aggregates reconciling without double counting.

Status: in review. Checks: `ec_headless conurbation` (14 of 14). Evidence: `evidence/t21_g5/`.
Tests: `crates/sim/src/conurbation_tests.rs` (9), the game's `metro_tests` (1).

Section 31 already gave the map more than one village: each building and road belongs, for
good, to the village whose centre was nearest when it was built, each village can have its own
parish council with its own account and books, and trips, jobs and shops pay no attention to
the line between villages. This section adds what happens when villages grow into one another.

## Design

- **Built-up areas** (`World::built_up_areas`). The rule the Office for National Statistics
  used for England's built-up areas in 2011 (Characteristics of Built-Up Areas, ONS, 28 June
  2013): built-up land is land "irreversibly urban in character", and pieces of it less than
  200 m apart are one area. Here the built-up land is the buildings themselves, each counted
  from the moment it is put up, and two buildings whose outlines (their boxes) are less than
  200 m apart are in the same area. The ONS also drops areas under 20 ha; a village counts here
  whatever its size. Worked out with a 200 m grid and union-find, in order, so the same map
  always gives the same areas.
- **Joining** (`World::joined_villages`, `conurb_catch_up`). Villages whose buildings share a
  built-up area (directly, or through a third village) have grown together. After every
  command, and when a finished extension makes a house bigger, the map's record of
  conurbations is brought up to date:
  - a new group of joined villages starts a record: its villages, when, and a line of history
    ("Brackford and Alderfield grew into one built-up area (buildings less than 200 m apart);
    each keeps its own council, people and money"), which the command that did it also says;
  - a village growing into a group already on record is added to it (same record, name and
    founding moment);
  - a group that comes apart is marked with when, and its record kept; joining again later is
    a new record.
  The record is saved in its own part (`conurbations`), only once a joining has happened, so a
  map of one village, or of villages still apart, saves exactly as before.
- **Nothing else changes when villages join.** Every building, road, household and pound stays
  with the village it belonged to; each village keeps its id, name, founding day and council,
  and its council its books; new buildings still belong to the nearest village. Being one
  built-up area is about the ground only. Who travels from one village to another (commuting)
  was already free and is counted separately; who governs is unchanged (no council is merged,
  and the conurbation has no council, account or budget).
- **A name** (`NameConurbation { conurbation, name }`, journal tag `metroname`): optional, at
  most 40 letters, not the same as another conurbation's; an empty name takes it off and the
  conurbation is called after its villages again ("Brackford and Alderfield"). Villages keep
  their own names; renaming a village is still the village's business. A record of villages
  that have come apart cannot be named.
- **Totals** (`World::conurbation_totals`, `village_tally`, `map_tally`). A conurbation's
  people, households, homes, buildings and jobs are its villages' added up. Each household is
  in exactly one village (its home's) and each building in exactly one, so nobody and nothing
  is counted twice. Its councils' money is each council once, however many of its villages one
  council looks after.
- **The panel** (`World::conurbation_lines`). Each conurbation: its name (with its villages
  when named), since when, its people and homes, and each council with its money ("each with
  its own books"). For villages not joined, how far apart their nearest buildings are ("644 m
  of open land between their nearest buildings (one built-up area below 200 m)").
- **The check** (`World::conurbation_violations`, run with the world's invariants): records in
  order, two or more villages each, none parted before it formed, and the record agrees with
  the ground (the live records are exactly the villages grown together).
- **The game**: the village panel shows the lines above; Ctrl+F2 on the village panel opens the
  name box (the same box that names animals and streets) for the joined villages, starting
  from their current name; Enter keeps it, an empty name takes it off, Esc lets it go.

## The report (`ec_headless conurbation`)

Seed 52 (Brackford and Alderfield, Section 52) is lived in for two days. Then, one step a day at
09:00, the player extends roads and zones and builds houses along them:

1. Day 3: Brackford west along Alderfield Road.
2. Day 4: a new street, Linnet Rise, south off the lane.
3. Day 5: along the lane towards the brook (named Withy Lane).
4. Day 6: Alderfield east along the lane (Hayward Row, Long Meadow).
5. Day 7: a new street, Meadow Way, north off the lane along the line halfway between the two
   villages' centres: its houses on the west side belong to Alderfield and those on the east to
   Brackford, facing each other. This is the step that joins them.
6. Day 8: the lane down to the bridge (Brackford Road).
7. Day 9: a cottage placed by hand beyond the end of Meadow Way, off any whole metre and turned
   17 degrees.
8. Day 10: the joined villages named Linnet Vale.

The world is lived in to the end of day 16: every hour its invariants are checked, the
conurbation's totals added up against the villages' and the map's, and who is at a place in the
other village noted; every day it is saved and reopened and goes on from the reopened copy,
while a twin goes on without. The green-gap version starts from the same two days, takes steps
1, 2 and 4 and leaves the land either side of the brook open.

The 14 checks: two separate settlements to start; growth until they touch (the gap after each
step); placement free of any tile wall or square to buy (one street of both villages, the
cottage off the grid and turned, nothing paid for ground); the joining command changes nothing
that was there (buildings, places, roads, households, villages, councils; money only each new
house's levy to its own council); afterwards each village keeps what was its own (no money from
one council to another); totals add up every hour; both councils go on governing (rent and
council tax from the new houses to their own village's council); people cross between the
villages, including from the new houses; the name; a third village growing in joins the same
record, with a council that looks after two villages counted once; saved and reopened (and
replayed from the journal) with both villages' histories and the conurbation; invariants every
hour; the green-gap version staying two places; a one-village map unchanged.

## Limits

- No merging of councils and no conurbation council or budget (administration stays with the
  villages; merging councils would be a later, separate choice).
- Castles' pieces, fields and roads are not built-up land, only buildings.
- The gap is measured between buildings' boxes: a turned house's box is a little bigger than
  the house, so turned houses may join a few metres sooner than their walls would.
- One name per conurbation; Ctrl+F2 names the first conurbation on the panel (a map with two
  separate conurbations names the second through the command only).
- Building on the region is slow to run (about 0.14 s of computer time a house, from wild
  animals' ground being worked out again after each building, Section 47), left for the speed
  pass Kevin asked to come after the build.
