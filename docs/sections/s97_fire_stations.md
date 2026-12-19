# Section 97: demolishing fire stations (register L1: GP-094, part 5)

Status: merged (register: still partial: railway stations, metro stations, tram stops and bus stops
remain). Tests: `crates/sim/tests/closing.rs` (27). Sim and headless suite 1,018 pass, game 252.

## What comes down now

Fire stations, besides everything in Sections 76 and 94 to 96. Refused while the engine is out
("let it come back") or the crew are mustering for a page ("let the call end").

When a fire station comes down:

- the on-call crew are paid what is due: call pay owed, and the retainer since the last Friday
  payday (the whole week if it closes on the payday tick before payday has run);
- each partner council pays its share of that pay and anything it still owed; any shortfall is
  written off and said so; its villages are no longer covered;
- the crew stand down and the station's record goes (nothing recruits, pages or pays it again);
- its engine stays on the books, so ids never move. It says "stood down: X came down" and is never
  sent again;
- calls waiting for an engine look again. Fires in its villages go to another station that covers
  them, or to the county's engine;
- a crew room module comes down with it (Section 96).

## Review

Code review (medium) found 2, both fixed test-first: closing on the exact payday tick lost the
crew's week; one firefighter who was paged and never arrived (gone, or turned back by flood water)
kept the station standing forever (now only a call still being mustered holds it).

## Limits

- Railway stations, metro stations, tram stops and bus stops: not yet.
- A station closing in the first week, before any payday, pays the retainer from the start of the
  game rather than a whole week.
