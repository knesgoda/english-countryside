# Section 68: markets and fêtes on the community calendar (T-26 at G5)

Source: T-26 (G5, SYS-07, 08, 09, 10, 18, 21): "Scheduled market/fête with real participants,
vendors, travel and spending; attendees satisfy obligations/venue capacity, event
cancellation/closure causes fallback." GP-050 (weekly markets) and the SYS-07 community
calendar.

Status: merged (PR #73, 98e8d30). Checks: `ec_headless market` (15 of 15). Evidence: `evidence/t26_g5/`.
Tests: `crates/sim/src/calendar_tests.rs` (18), the game's `calendar_view` tests (5) and
`calendar_tests` (1).

## Design

- **The calendar is its own layer** (`World::community`, saved as the part `community` only once
  something is listed; the name `calendar` already belongs to the eras' calendar). Nothing on the
  map changes when a market or fête is listed.
- **Commands** (journaled): `ScheduleEvent { kind, name, venue, wet_venue, day, weekly, starts,
  ends, admission_p, capacity }` ("event") and `CancelEvent { listing, day }` ("cancelevent"; day
  0 takes the listing off for good; a day called off once it has opened closes early).
  Refused, saying why: a place that cannot hold one (a church, school, pub, farm or open castle
  can), a charge at a market, a wet-weather venue for a market or the venue itself, today or a
  day gone, times outside 07:00 to 21:00 or shorter than an hour or longer than eight, a charge
  over £20, more people than the venue holds (church 250, school 400, pub 150, farm 300, castle
  500), a school on a school day, a name over 40 letters, more than 20 listings, and anything
  else at the same venue at the same time on any day they would both fall on (a day called off
  is free).
- **03:30, before anyone plans their day,** each listing due today is arranged:
  - called off if its venue is shut (flood water, utilities) with nowhere to move to, for snow
    lying or heavy rain, or for a fête any rain (a fête with a wet-weather venue moves there);
  - *stalls*: each village shop within half an hour's walk with stock to spare and a worker on
    that day takes a stall (one of its own staff runs it; with nobody else on, its counter is shut
    meanwhile); at a market three traders from the towns come too, with 60 units each;
  - *who goes*: each household within half an hour's walk (or a village train) decides, a
    quarter of them for a weekly market and half for a fête, more if sociable, fewer if home
    loving or in rain; those working do not go, young children come with a grown-up, school-age
    children only outside school hours; each household gets its own arrival time and stays half
    an hour to an hour at a market, an hour and a half to two and a half at a fête; a household
    that would overfill the venue at its time comes later or stays away.
- **Two hours before opening** the venue and weather are looked at again; a day called off or
  moved then has every household going re-plan its day from where they are.
- **Going** is a leg of each person's day like a GP appointment, walked (or by train) from wherever
  they are. At the gate only as many as the venue holds are let in (a fête moved somewhere smaller
  holds only what that place holds); a grown-up pays at a fête and spends £4 on teas and the
  tombola; at a market a household buys its shopping at the stalls instead of the shop. When the
  visit is over they go home; when a day closes early everyone there goes home.
- **Stalls** are worked by real people: the shop's worker collects stock from the shelf before the
  set-up hour, carries it to the venue, sells at the shop's price and carries the rest back after
  half an hour's packing up, paid for the time as their shift. Traders cross the county boundary
  (counted by the gateway books, not yet drawn on the village roads) and take what is left home.
  Each market stall pays a pitch fee of £18 to the venue's council. Every unit is on a shelf, a
  stall, in a pantry or gone through the ledger at every moment.
- **Fallback.** Market households whose market is called off, who are turned away, or find the
  stalls empty re-plan and shop at a village shop. Fête households re-plan their day. A fête in
  the rain puts some off at the door, as the pub does.
- **Figures** (design calls): pitch fee £18 a stall a day (Mansfield District Council market
  charges, November 2025, a single stall on a Friday or Saturday); fête admission £3 a grown-up,
  under-16s free (West Dean village fête, Wiltshire, 2025).
- **The checks** (`World::calendar_violations`, run with the world's invariants): stall stock and
  takings that add up, nobody listed twice for one day, never more at once than the venue holds,
  nobody came to a day called off before it opened, stall numbers unique.

## The game

On a building panel for a church, school, pub or farm (and a castle's panel once open), the day's
market or fête with its figures and each stall, the next ones, and the keys: `M` lists a weekly
Saturday market there (08:00 to 13:00, from next Saturday), `Shift+M` a fête next Saturday afternoon
(13:30 to 17:00, £3 a grown-up, moving to the nearest church, school or pub in the rain), `Ctrl+M`
calls off the next one there (closing today's early if it has opened). The village panel lists
the calendar ("today", or the next day). On the map (placeholder art), each stall trading stands in
a row behind its venue, a counter with a striped awning (green for a village shop's, red for a
trader's), and a fête open outdoors has a white tea tent; the row is put on clear ground, never
across a road or railway from the venue, and goes when the stalls pack up.

## The report (`ec_headless market`)

Brookside (its shops are stocked by a carrier; seed 52's shops have no carrier's yard yet) with
the weather on. On day 3 the player lists a weekly Saturday market at the pub, a fête at the school
on day 13 and another on day 20 (both moving to the pub in the rain) and a small fête for 30 at the
pub on day 27, and tries seven things that are refused. Day 13 is dry: the market (two shop stalls,
three traders, 25 people from 10 households) and the fête (39 people, £84 at the gate, £112 on teas
and the tombola). Day 20: heavy rain from 05:00 calls the market off at its gate check (its 11
households shop at the village shops instead); rain from 10:00 moves the fête to the pub (36 came,
17 stayed in). Day 27: the organisers close the market at 10:00 (6 there, none an hour later, 5
called off on their way, every stall packed and its stock back). The small fête keeps to 30 at once.
Invariants every hour; saved and reopened every day and in the middle of a market, going on from
the reopened copy, the same as a twin never reopened; the story's commands given again to a freshly
built Brookside give the same world. Last, a Saturday market at Brackford's church on seed 52: 152
people from 66 households, traders only.

The report found two things, both fixed: people whose visit was over waited at the venue until
their next errand of the day (a market at the pub meant people sitting in the pub from 9 to 4),
and a fête moved to the pub for the rain still counted the school's room.

## Review

Eight findings, each first shown by a failing test in `calendar_tests.rs`, then fixed:

1. A fête already moved indoors was called off at the gate check when the rain got heavier.
2. A child going to market with a parent did the household's shopping there.
3. Traders' sales were missing from households' food spending.
4. A clash between two listings did not say which place they share.
5. A day already over could be called off.
6. Two things at one venue drew their stalls on top of each other (a game test).
7. A one-off listing that was over still counted against the 20-listing limit, so after twenty
   fêtes nothing more could be listed. Only listings with a day still to come count now.
8. Calling a market off after the shop stalls had set up but before it opened left their staff at
   the venue with the stock until it would have closed. They pack up and take it back at once now.

## Limits

- One thing at a venue at a time; no sports, concerts, festivals or weddings yet.
- Households with a baby at home and anyone at work that day do not go; nobody from the towns
  comes to buy.
- Traders are counted at the boundary but not drawn on the roads; stalls and tents are placeholder
  boxes; people at the venue are inside it, not drawn standing about.
- Listing from the game is fixed to Saturdays at set hours (any day and hours through the command).
