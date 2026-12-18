# Section 95: demolishing carriers' yards, post offices and churches (register L1: GP-094, part 3)

Status: merged (register: still partial: schools, surgeries, fire stations, stations and bus stops
remain, each with a service to wind down). Tests: `crates/sim/tests/closing.rs` (16 with Section
94's). Sim and headless suite 1,007 pass, game 252. Also in this change: the T-15 game frame bench on
the M5 (`evidence/bench_mac/t15_frames_2026-12-18.md`).

## What comes down now

Besides homes, shops, pubs and workshops (Section 94): **carriers' yards, post offices and
churches**. Other public buildings are refused: "X is a public building: for now only homes, shops,
pubs, workshops, carriers' yards, post offices and churches can be demolished".

New refusals:

- a carrier's yard whose handcart has a delivery on ("let it finish"), or crates ordered for it to
  fetch ("wait until they are in"); a crate held at the depot does not count;
- a church with graves in its churchyard ("a churchyard is not cleared"), or a funeral arranged
  there; a fete or market held at it stays until it is off the calendar (as for pubs).

A yard closes like any business (Section 94): region haulage and wages since payday paid, what is
left to the owner, staff out of work. Its handcart goes with it: no crate is ordered for it again,
and the game no longer draws it. A held crate whose shop has come down cannot be retried ("X came
down: the crate has nowhere to go"). The post office's staff are out of work and nobody's errands go
there.

## Review

Code review (medium) found 2, both fixed test-first: hiding a demolished yard's handcart by dropping
it from the frame list would have broken the fixture view's cart lookup by index (now the builder
skips drawing it instead); a crate held at the depot kept its yard standing forever.

## Limits

- Schools, surgeries, fire stations, stations, tram and metro stops and bus stops: not yet.
- A churchyard with graves is never cleared (no exhumation).
