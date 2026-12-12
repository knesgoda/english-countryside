# Section 42: watching a distant resident (T-16; SYS-06, SYS-08)

Source: T-16 (G2): "Watch and unwatch distant resident; promotion/demotion doesn't change actual
schedule, family or completed actions." SYS-06 keeps every resident at one of three levels of detail
(micro: exact path, position and timed interactions; meso: identity, household, obligations and
itinerary, with discrete trip segments and a scheduled arrival, no per-frame path calculation; macro:
flows between districts and the region), says a person the player picks stays at micro however far
away they are, and that a person's home, work, family, whereabouts, cash or completed activity must
never change merely because of distance. The acceptance list adds: "watch/fidelity transitions
preserve itinerary, cash, and schedule."

Status: merged (PR #45, dbb58d8) after 2 Codex findings were fixed (riders on a bus or train beyond the
map, and people in hospital in the towns, are shown beyond the map rather than at its edge; F on a
ninth person says they are not watched). Evidence: `evidence/t16_watch/watch_report.md` (8 of 8).
Tests: `crates/sim/tests/fidelity.rs` (9) and one in the game; each one that covers a rule was checked
to fail when the rule is broken. Run it: `cargo run --release -p ec_headless -- watch`.

## Where this build stands on the three levels

Every resident in this build already runs at meso or better. A trip is a discrete segment with a
departure and a scheduled arrival; nobody's path is worked out frame by frame. A person is looked at
when they set off, arrive, wait at a crossing, junction or bus stop, or come near a moving vehicle.
The contact sweep that finds collisions runs for everyone near traffic, watched or not, so who is
watched never decides who is hit. There is no macro level yet: at G2 sizes (two villages, a few
hundred people) everyone is simulated in full, and a cheaper level will be added only when the scale
benchmarks (T-15) show it is needed. When it is, it must pass this section's test unchanged.

## Design

Two new journaled commands:

- **`Watch { resident }`** (tag `watch`). Pins a person at micro. At most 8 people are watched at once
  (a design call: a list the player can read at a glance). Refused for someone who has died or moved
  away (the refusal tells their story), for a number that is nobody, and for a ninth person.
- **`Unwatch { resident }`** (tag `unwatch`). Back to the itinerary alone.

**What watching shows.** The person panel and the report spell out, for a watched person:

- what they are doing, in the same words as for anyone (now a single function, `doing_now`, used by
  the game's person panel too);
- where they are, to the millimetre, or beyond the map and where: "in the towns", "on the road to and
  from the towns", "aboard the bus" or "aboard the train", or "in hospital in the towns" (their drawn
  position is then only a stand-in at the edge of the map, so it is not given as where they are);
- which road or path they are on and how far along it, walking or driving on the map;
- every step of the day's itinerary, with the time it was planned for and the time it was done.

**What watching changes.** Nothing about the person or the world. The only record is the `fidelity`
chunk: who is watched, how many times anyone has been watched and let go, and a note of the latest
200 changes with what was true at that second (what they were doing, how many steps of their day were
done, their household's cash and how many relatives they have). A world in which nobody has ever been
watched saves no `fidelity` chunk.

**In the game.** Pressing F on a person follows them with the camera and watches them (if eight are
already watched it follows them and says they are not watched, and why); F again stops both. Panning away stops the camera but keeps them watched. Shift+F watches (or stops watching) the
person in the panel without the camera following, so a villager in the other village, or one at work
in the towns, can be kept in view from anywhere. The village panel lists who is watched and what each
is doing; a watched person's panel adds their position, their way along and their day.

## The proof

`ec_headless watch` runs Brookside and Thornley (the Section 37 region, every G2 system on) for two
days from the start of their second villager year, twice from the same start. Nobody is watched in
one. In the other a Thornley villager with a job is watched from the first minute to the last, and
every 20 minutes someone else is watched, picked in turn walking, driving, in the towns beyond the
map, at work, on the bus, at school, at home, driving beyond the map and elsewhere in the village;
once four others are watched, the longest watched is let go. At every change the person is compared
just before, just after and in the twin: their whole record (schedule, itinerary and what is done of
it, family, state and trip), their household (members, cash, larder), their position and what they
are doing. The two worlds are compared whole every two hours and at the end, leaving out only the
journal and the watch record.

## Results

From `evidence/t16_watch/watch_report.md`:

- 290 changes over the two days (145 watched, 145 let go) in 11 states: at home, at school, at work,
  driving, driving beyond the map, elsewhere in the village (waiting at a bus stop, for one), in the
  towns, on the bus, walking, with a handcart, and gone (a watched villager who died while watched,
  then let go). Every one was the same just before, just after and in the twin.
- Every watched person was shown as they are: what they were doing, where they were to the millimetre
  (or beyond the map, 25 times: in the towns, driving there, or on a bus beyond it), how far along their road or path (each walker exactly where their
  distance puts them), and every step of their day.
- The Thornley villager stayed watched and shown in detail at all 24 two-hourly checks.
- The two worlds were identical at every two-hourly check and at the end.
- A save made at noon on the second day with five people watched loads with the same watch list and
  carries on to the same end, hash for hash.
- Watching someone who has died, a number that is nobody, or a ninth person is refused, and watching
  someone already watched says so.

**For the player.** Pick anyone, anywhere, and keep them in view: Shift+F on a villager in the other
village, or on one who works in the towns, and the village panel keeps telling you where they are and
what they are doing. Let them go and they carry on exactly as they would have.

## Design calls

- **At most 8 watched at once.**
- **Watching shows detail; it never adds simulation.** A future cheaper level for unwatched people
  must leave every watched and unwatched person's schedule, family, cash and completed actions as
  this test finds them.

## Limits

- There is no macro level and no cheaper meso computation yet (see above); scale curves are T-15.
- Watching follows a resident, not a vehicle or an animal (animals are T-34).
- A watched person beyond the map is described by their itinerary, not drawn: the towns have no
  geometry.
