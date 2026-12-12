# Section 31: a second village with its own council (SYS-01 two settlements; G2)

Source: SYS-01 (Core + Next), organic conurbation: "founding a second settlement creates a
historical SettlementID and optional local administration, not a separate square map." The same
section says administrative borders do not block trips, construction or service catchments, and
that joining built-up areas "never automatically transfers balances, ownership or residents". G2
(sim integration) asks for two settlements.

Status: merged as PR #34 (950b841) after 2 review findings fixed. Evidence: `evidence/sys01_villages/villages_report.md`
(10 of 10) and `evidence/sys01_villages/three_villages.png` (Brookside at the front, Netherby to
the north east with its own council, Upcote to the north west looked after by Brookside's council;
a gold ring marks each village's centre, and the village panel lists each village, its people,
homes and council). Tests: `crates/sim/tests/villages.rs` (7), one in `crates/sim/src/region_tests.rs` and one unit
test in `crates/game/src/region_view.rs`. Run it: `cargo run --release -p ec_headless -- villages`.

## Design

Two new journaled commands. Nothing changes until a second village is founded (no `region`
chunk), so every older world, fixture and save is unchanged.

1. **`FoundVillage { name, centre, own_council }`** (tag `found`). The first time, the village that
   is already there becomes village 0 ("the first village", centred on the middle of its
   buildings) and keeps every building, road, household and penny it had. The new village gets the
   next `VillageId`. It is refused:
   - with an empty name, or a name another village already has (in any letter case);
   - less than 150 m from another village's centre ("found a village at least 150 m away").
2. **A village belongs to the nearest centre, at the moment it is built.** A new building goes to
   the village whose centre is nearest the middle of its footprint; a new road to the village
   nearest its midpoint (a long road split by a junction is two roads, so each half can belong to a
   different village). That choice is recorded and never changes: a village founded later, even
   nearer, does not take another's buildings or roads. This is what keeps each settlement's
   history whole when they grow into one another (SYS-01).
3. **Its own council, or the first village's.** With `own_council`, the village gets a parish
   council with its own account (`Account::Council(n)` in the double-entry ledger) and its own
   weekly books. Without, the first village's council looks after it. In Management, a new council
   gets the same county start-up grant for public works as the first parish had (once; a council
   founded while public works were off or in Creative gets it when they go back to Management).
4. **Each council is paid by, and pays for, its own village:**
   - rent and council tax from homes in its village (and arrears or estates wound up there);
   - business rates from businesses in its village;
   - the education and practice grants for the school and surgery in its village, and the wages
     of public jobs (school, surgery) there;
   - road upkeep for its village's roads;
   - public works (roads, buildings, crossings, lights, flood defences, flood guards) at the spot
     nearest its centre, and the infrastructure levy from new homes and shops there;
   - building repairs (Section 28) for the buildings it keeps in its village.
   A council that cannot afford a job is refused by name ("Netherby Parish Council cannot afford
   it"), and the other council never pays for it.

   Unpaid rent and council tax stay owed to the council they were owed to: when a household's last
   people move in with a household in another village (moving in together, or children taken in by
   relatives), their arrears go with them and are paid back to the first council, not to the new
   home's (`Region.owed` notes only debts to a council other than the household's own).
5. **`RenameVillage { village, name }`** (tag `rename`). The first village is named when the
   player chooses; its council then reads "Brookside Parish Council".
6. **The line stops nobody.** Villages share one road network, one bus, one set of shops and one
   school. People cross from one to the other on ordinary trips; newcomers settle wherever there
   is an empty home they can reach, and pay that village's council.
7. **Gritting stays with the first council.** The gritting route (Section 30) is the first
   council's contract: another council's roads are refused ("councils do not share services yet").
   Shared services are T-08.

## In the game

- **F7** founds a new village at the cursor with its own parish council; **Shift+F7** founds one
  looked after by the first village's council. Names come from a short list (Netherby, Upcote,
  Ashwell, ...) in order; a refusal (too near, or the name taken) shows in the messages.
- The village panel lists each village with its people, homes, council and the council's account,
  and each extra council's last week in and out. The first council's account reads by name.
- A building's panel says which village it is in and who looks after it.
- A gold ring marks the centre of each village with a council of its own (and the first); a pale
  ring, a village looked after by another.
- Building previews show who would pay ("would cost £X (Netherby Parish Council has £Y)") and who
  is paid the levy.

## Results (`ec_headless villages`, 10 of 10)

Brookside (Section 19's village) in Management; Netherby founded 400 m north with its own
council, joined by a 360 m link road and given a street of 26 homes; Upcote founded to the west,
looked after by Brookside's council, with its own street of 26 homes; 15 days run.

- Founding keeps the first village whole: 28 buildings, 21 roads, all households and its £3,000,000
  account. A village 78 m from Netherby's centre is refused.
- The link road splits at its middle: Brookside's council paid £145,620 for the 180 m nearer
  Brookside, Netherby's council £307,420 for the rest and its street from its start-up grant.
  Builders paid their levies (£297,440.64) to Netherby's council.
- A cottage built nearer Netherby stays Netherby's after Upcote is founded nearer still.
- All 27 Netherby homes and 26 Upcote homes filled by newcomers; since the founding £6,582 of rent
  and council tax went to Netherby's council and £15,936 to Brookside's. Nothing paid to the
  wrong council.
- 27 Netherby households shop in Brookside (Netherby has no shop); 18 Netherby children go to
  Brookside's school.
- Each council pays upkeep for its own roads: Netherby £34.20 for 570 m, Brookside £183.90 for
  3,065 m.
- Both councils' accounts equal their ledgers; the villages' people (219) add up to the map's.
- A save with three villages loads and runs on to the same hash.
- With one village, nothing changes: no region chunk is saved, and every earlier report is
  unchanged against main.

## Limits (for later sections)

- No shared services or agreements between councils (T-08): Netherby's children use Brookside's
  school, and Brookside's council pays for it. Gritting is the first council's only.
- No merging or splitting councils, no change of a building's village, no metropolitan name or
  conurbation view (Next, T-21 at G5).
- One gateway to the region (the first village's).
- A village with no buildings yet has no shop or school of its own until the player builds them.
- The start-up grant for a new council is a balance question for the G2 review (it doubles the
  county money in play).
- Village centres are fixed where they were founded; the first village's centre is the middle of
  its buildings at the founding.
