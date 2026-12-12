# Section 38: government grants (GP-040; SYS-09, SYS-14, SYS-16)

Source: GP-040 (G2): "Offer eligible project funding for restoration, transport, housing or
environment with tracked conditions and transfers." It also answers the G2 balance question left
by Section 24: in Management a new school took a parish decades of its surplus, because nothing
but the parish's own account paid for it.

Status: merged as PR #41 (72b333f); Codex had no findings. Evidence: `evidence/gp040_grants/grants_report.md` (13 of 13). Tests:
`crates/sim/tests/grants.rs` (9, each checked to fail with its rule taken out). Run it:
`cargo run --release -p ec_headless -- grants`.

## Design

One new journaled command, **`SetGrants { on }`** (tag `grants`). It is off in every world made
before this section, so nothing in them changes and no `grants` chunk is saved; a new game turns it
on. Grants are paid only with public works in Management: Creative needs none (its subsidy pays
already) and with works off building is free.

1. **Offered with the price.** When a public work is priced (`works_quote`), a scheme that covers
   it adds its grant to the quote. The preview says how much, from whom and why: "would cost
   £1,492,608, less a basic need grant for school places of £228,975.50 from the Department for
   Education (10 places short: ...): Netherby Parish Council pays £1,263,632.50 and has ...".
2. **Afford the rest.** A council that can pay the price less the grant can build; the refusal
   names the grant when it still cannot.
3. **Paid when it goes ahead.** The grant moves from outside into the council's account ("capital
   grant: the Department for Education: Village school"), then the council pays the full price as
   before. The award is recorded with its scheme, council, amount, what it paid for and its term.
   Capital grants are one-off money in the councils' books, like the start-up grant (T-19).
4. **Conditions.** The council keeps what the grant paid for in use until the end of its term.
   Taking a grant-funded flood defence down early repays the grant for the time it still had to
   run (pro rata, to the second), or is refused with the figures if the council cannot repay.
   Each payday, grants whose term is up are marked met and are the council's for good; taking the
   defence down then repays nothing. Defences are the only grant-funded thing that can be removed
   today (there is no demolition yet).
5. **The panel** shows grants received, still under conditions and repaid; each council's school
   places against the children it must place, and what the Department for Education would pay
   toward a new school; and the last grant with its conditions.

## The schemes

| Scheme | Funder | Pays for | How much | Term (villager years) |
|---|---|---|---|---|
| Basic need grant for school places | Department for Education | a new school, or a council's share of an expansion | the places the council is short, at £22,897.55 a place, up to the price | 50 |
| Flood defence grant | Defra | a new flood wall or bank that better protects homes and businesses | 100% of the first £3m and 90% above, up to £9,405 a property better protected | 50 |
| Property flood resilience grant | Defra | flood guards for a building at risk | in full | 20 |
| Bus shelter grant | the county | a new bus stop | up to £15,000 a site | 15 |

### School places (basic need)

- A council must find a school place for every child of school age in its villages. Short = the
  children it must place, less the places it has.
- **Children it must place**: whichever is more of the children of school age (3 to 16) living in
  its villages now, and the pupils its homes are expected to yield. The yield is 0.38 a home: the
  national average of 0.25 primary and 0.13 secondary pupils a home (New homes fact sheet 5, "New
  homes and school places", November 2023).
- **Places it has**: its schools' places, less those kept for partner councils, plus those kept for
  it at partners' schools (Section 32).
- **A place** costs £22,270 in June 2025 (the DfE scorecard figure Section 32 uses), £22,897.55 in
  2026 money. That is also what basic need funding is meant to cover: new places where there are
  too few.
- For an expansion each council's share is reduced by the grant for the places it is short, up to
  the places its share pays for.

### Flood defences

- Defra's flood and coastal erosion risk management funding policy (2026) pays all of the first
  £3m of a new or improved defence and 90% above. Projects are chosen by their return on
  government investment; there is no fixed ceiling a property.
- **Design call:** the game stands in for that choice with a ceiling at the national programme's
  average cost a property better protected: £7.9bn for 840,000 properties over 2026-2036 (written
  ministerial statement, 17 March 2026), £9,405 each. A scheme protecting many homes cheaply is paid
  in full; an expensive one protecting few gets part, and the council finds the rest.
- **Better protected**: a ground floor (a home, shop or workplace) with a corner behind the new
  line from a brook it holds, on ground low enough for water at the level it holds to be over the
  floor, and not already behind a defence holding that brook as high. Water Lane's tied wall
  better protects 7 ground floors: £65,835 of its £360,932.97. The same wall stopping short on the
  meadow holds the brook to 0.60 m, protects none and is offered nothing.

### Flood guards

- Defra funds property flood resilience through the same grant (its guidance gives an average of
  £16,000 a property for surveys and measures). The game's guards cost £3,292.89 a ground floor and
  are paid in full for a building at risk: a corner in a brook's valley, its floor below the
  valley's top, with no defence holding the brook as high as its floor. Up on the plain, or behind
  a wall that holds the water back, guards are offered nothing.

### Bus shelters

- Hampshire County Council's parish bus shelter grant pays up to £15,000 a site; the parish owns and
  looks after the shelter. The game's bus stop with shelter costs £15,000, so it is paid in full.

### Terms (design calls)

A school's structure 50 years (DfE Generic Design Brief 2020, as Section 32), a flood defence 50, flood
guards 20 and a shelter 15: villager years, since what the council must do is keep the asset in
use for its working life.

## Results

From `evidence/gp040_grants/grants_report.md`:

- Netherby (26 homes, 16 children, 6 places kept at Brookside's school) is 10 places short. Its own
  120-place school is offered £228,975.50, and costs it £1,263,632.50 (84% of the price) instead of
  £1,492,608.
- Brookside, with places to spare, is offered nothing for a second school.
- Growing Brookside's school by 30 places, 6 for Netherby: Netherby's £137,385.30 share comes back
  in full as a grant; Brookside pays its £549,541.20 share alone.
- Section 24's new village (7 homes, 3 pupils expected) can afford a school only with its
  £68,692.65 grant: refused without grants, built with them.
- Netherby's bus stop is paid in full by the county.
- Water Lane's wall: £65,835 from Defra; taken down 2 days later the parish repays £65,740.95; a
  parish left with £10 cannot take it down.
- Water Lane's cottage gets its guards in full; Cottage 1 up on the plain gets nothing.

**On the G2 balance question:** grants pay for need, not for buildings. A small village that builds
a whole 120-place school for a few children still pays most of it; the same village growing a
neighbour's school by the places it needs pays nothing. That is how basic need funding works, and it
gives the player a reason to share and grow schools before building new ones. A large village
short of 65 places or more would have its whole school paid (120 places at £22,897.55 cost more
than the school's £1,492,608 build price).

## Limits

- **Restoration grants** wait for listed buildings and restoration (heritage part 2, G4), and
  **housing grants** for council and housing association homes (home ownership, the next section).
- No bidding rounds, deadlines or waiting for an answer: an eligible work is offered its grant at
  once. Defra's ranking is the per-property ceiling above.
- Grant-funded things other than flood defences cannot be removed yet, so only defences can break
  their conditions.
- No grants for roads, crossings or the surgery (no published scheme pays a parish for them in the
  way the four above do).
- Repayment is checked against the council's own account even in Creative.
