# Section 99: demolishing metro stations and tram stops (register L1: GP-094, part 7)

Status: merged. With this, every kind of building the player can place in the village can come down
except farmyards and landmarks. The register row stays partial for those. Tests:
`crates/sim/tests/closing.rs` (36). Sim and headless suite 1,027 pass, game 252.

## What comes down now

Metro stations and tram stops. They are refused while:

- a train or tram is out on the line ("wait until no tram is out on it"). The lines run every 10
  minutes, so there are short gaps between runs and the night is quiet;
- anyone is on a journey that boards or gets off there, is waiting there, is on the way there, or
  is aboard to get off there;
- the line could not run without the stop, because the stops either side would be too far apart
  or (metro) the new tunnel would cross another line's. The checks are the ones `BuildLine` uses
  (now `line_shape`).

When one comes down:

- with 3 or more stops, the line no longer calls there. The next run's calls and times come from
  the shorter line;
- with 2 stops, the line closes. Its trains or trams stand idle, the panel says "closed", and the
  stop left over may start a new line;
- everyone plans the rest of their day again.

## Review

Code review (medium): no important findings.

## Limits

- A closed line keeps its name, so a new line cannot reuse it. Its idle fleet stays on the books.
- Farmyards and landmarks still cannot be demolished.
