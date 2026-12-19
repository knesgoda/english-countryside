# Section 98: demolishing railway stations and bus stops (register L1: GP-094, part 6)

Status: merged (register: still partial: metro stations and tram stops remain, with their lines).
Tests: `crates/sim/tests/closing.rs` (33). Sim and headless suite 1,024 pass, game 252.

## What comes down now

Railway stations and bus stops, besides everything in Sections 76 and 94 to 97. In Management the
owners in the towns keep their stations (unchanged): this is for Creative, or for stops the council
built.

Refused while:

- a train or bus out on its run is still due to call there ("wait until it has been");
- anyone is waiting there, walking or driving there, aboard to get off there, or queued at another
  stop or in the towns for one to there ("wait until it is quiet");
- someone working in the towns with no car has no other bus or train within walking distance ("X
  is their way to work"). This keeps the rule that nobody holds a job in the towns with no way to
  get there.

When one comes down, the timetable is worked out again from the stations and stops left: trains or
buses no longer call there, and when none is left none runs (the service stays on the books and
starts calling again when one is built). Every household with someone who might go by bus or train
plans the rest of its day again.

## Review

Code review (medium) found 2, both fixed test-first: clearing an area holding both stations took
both down, because the timetables are worked out again only after the whole clear (stations
already down in the same clear no longer count); someone queued in the towns for a train to the
station did not keep it standing.

## Limits

- Metro stations and tram stops: not yet (they belong to lines, Section 99).
- The service is not withdrawn by the operator: it keeps its timetable with no calls until a
  station or stop is built again.
