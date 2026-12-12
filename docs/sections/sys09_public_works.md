# Section 24: public works and the parish's budget (SYS-09, SYS-16; G1 decision 3)

Source: G1 decision 3 (Kevin, 11 December 2026: "follow all your recs"): "Building costs money from
G2, once the parish has a budget: public works are paid by the parish; Creative stays free." The PRD
asks for a municipal ledger with "construction capex" (SYS-09), Management with a "finite municipal
balance" and construction that costs money, and Creative with an "unlimited, explicit subsidy"
(SYS-16, modes table). In Management the player "commissions public works and authorizes projects
within the budget"; private households and businesses make their own choices.

Status: merged as PR #26 (dce4040). Evidence: `evidence/sys09_public_works/works_report.md` (12 of 12), the save
`evidence/sys09_public_works/works_management.ecsave`, `evidence/sys09_public_works_panel.png` and
`evidence/sys09_public_works_junction.png`. Tests: `crates/sim/tests/works.rs` (10). Run it:
`cargo run --release -p ec_headless -- works`.

## Design

1. **Modes** (a new journaled command, `SetPublicWorks { mode, grant_p }`):
   - **Off**, as every world made before this section and every frozen fixture: building costs
     nothing and nothing is recorded (no `works` chunk), so every earlier report and save is
     unchanged.
   - **Management**: the parish pays for its public works from its own account. A work it cannot
     afford is refused before anything happens, with the reason ("the parish cannot afford it:
     Road 3, 49 m of street and 72 m of bridge costs £2,480,528.34 and the parish has
     £358,317.33"), and the preview says the same before you click. No debt yet.
   - **Creative**: the same works at the same prices, recorded the same way, paid by an explicit
     Creative subsidy (a tagged ledger entry for each), so Creative is free to the player and the
     books still reconcile.
   - Public works need the parish's accounts: refused in a world whose economy is off.
2. **What the parish pays for**: roads by kind and length, bridges by deck area, zebra and
   signal-controlled crossings, traffic lights at a junction, and the public buildings (village
   school, doctors' surgery, bus stop). The price comes from the road as it will actually be laid
   out (after snapping and splitting), so the preview, the charge and the books always agree.
3. **What others build**: homes, shops, the pub, workshops, yards and farmyards cost the parish
   nothing. Their builders pay the parish an **infrastructure levy** on new floor space (the
   Community Infrastructure Levy): homes and shop floors pay, other buildings do not. A cottage is
   two storeys (144 m² of home), a shop with a flat is a shop floor and a home above.
4. **Start-up grant**: the first time a parish goes over to Management the county can pay it a
   one-off start-up grant (`grant_p`). A new game village gets £3,000,000, about what a first
   street, a school, a surgery, a bus stop and a set of lights cost.
5. **Fitted stays fitted**: lights switched off, or a crossing set back to unmarked, keep their
   poles and markings, so putting them back costs nothing (tuning a junction is not punished).
   Hardware put in while works were off is remembered when they are switched on (the lights and
   crossings in place, and any the journal shows were fitted and later switched off), so it is
   free to put back too. A lights command for a junction that is not there is refused with the
   usual reason before any price is worked out (both from the PR review).
6. **Books**: this week, last week and in all (works, Creative subsidy, levy, grants), closed with
   the parish's own books at Friday's payday; every job and levy is kept in order. The village
   panel shows them, the last job, and how much street the parish can afford now. The junction
   panel shows the prices of a zebra, a signal crossing and lights, and the parish's account.
7. **Game**: a new `--blank` or `--families` village starts in Management with the start-up grant;
   `--creative` starts it in Creative. The T-11 playtest kit is unchanged (works off).

## Prices

All in 2026 pounds (G1 decision 1). Pence in the code (`crates/sim/src/works.rs`).

| What | Price | Source |
|---|---|---|
| Street (7.3 m carriageway, a 2 m footway each side, lighting) | £809 a metre (£558 + 2 × £92 + £67) | Glasgow City Council, road bond rates 2026/27 (carriageway 7.3 m, footway 2 m, lighting) |
| Service lane (3.5 m, lighting) | £364 a metre (£307 + £57) | same schedule |
| Footpath (2 m) | £124 a metre | same schedule |
| Bridge deck, the road's full width (street 11.3 m, lane 3.5 m, footpath 2 m) | £3,000 a m² of deck | Provisional: Kent County Council's 2017 structures cost plan for a six-span road viaduct comes to about £2,000 a m² of deck; put up by half for prices since (no published index used) |
| Zebra crossing | £59,000 | Cambridgeshire County Council: £48,000 to £70,000 (the middle); Leicestershire gives £30,000 to £40,000 (2020) |
| Signal-controlled crossing (puffin, pelican) | £125,000 | Cambridgeshire: puffin or toucan from £125,000; Leicestershire's pelican £80,000 (2020) |
| Traffic lights at a junction | £216,150 | Wigan Council, Bradley Lane traffic signal scheme budget (FOI response, February 2024) |
| Village school | £3,887 a m² of floor | National School Delivery Benchmarking 2025: median gross cost of new primary schools |
| Doctors' surgery | £3,740 a m² of floor | BCIS median for health centres and clinics, 2Q 2024, as used by NHS Hampshire and Isle of Wight ICB's technical note for developers (August 2025); their all-in figure with fees, equipment and VAT is £9,250 |
| Bus stop with shelter | £15,000 | Hampshire County Council's parish bus shelter grant: up to £15,000 a shelter site |
| Levy on new homes | £98.36 a m² | Cotswold District Council, CIL rate summary 2025 (residential, indexed) |
| Levy on new shop floor | £73.77 a m² | same (retail); all other development £0 |
| County start-up grant | £3,000,000 | A game figure (see questions) |

What the example village cost (from the report): High Street 200 m £161,800; Church Lane 160 m
£129,440; a 60 m service lane £21,840; a 57 m footpath £7,014.43; the school (384 m²) £1,492,608;
the surgery (140 m²) £523,600; a bus stop £15,000; a zebra £59,000, a signal crossing £125,000,
lights £216,150. Six cottages paid £14,163.84 levy each and the shop with its flat £24,786.72. A
bridge carrying a new street over the High Street (49 m of road and 72 m of deck) would cost
£2,480,528.34: refused in Management, built in Creative.

## Results

`ec_headless works`: 12 of 12 checks. The same 22 commands build the same village with works off
(free, nothing recorded), in Management (grant £3,000,000 plus levy £109,769.76, works
£2,751,452.43, £358,317.33 left; the bridge refused whole, nothing built and no money moved) and in
Creative (everything built, the bridge too; the subsidy equals the works, £5,231,980.77; the parish
keeps only the levy). The previews priced every road and public building exactly as charged. Every
payment is a tagged ledger entry and the money invariants hold. Deterministic, and the same through
a save half way. Turning works on in the T-05 village leaves its ordinary books identical week by
week.

Regression: all 20 earlier reports and their saves are unchanged with works off, apart from wall
times; the T-07 report's parish lines now print money with thousands separators ("£1,364.08").

## Questions for Kevin (G2 balance)

1. **A village cannot pay for a school from its own income.** The T-05 parish (5 households) has a
   surplus of £682 a week: 42 years to pay for a school. In England new school places are paid for
   by the Department for Education and roads by the county, not by the village. Recommendation:
   county and government grants for named projects (GP-040) arrive with the regional economy
   section, rather than raising rents or cutting prices.
2. **The start-up grant (£3,000,000)** is a game figure. Recommendation: keep it until playtests show
   whether players run out too soon or never.
3. **Who owns the homes.** Rent still goes to the parish for homes it did not build (ownership is not
   modelled yet). Recommendation: owners (private landlords and owner-occupiers, and council homes the
   parish pays for) come with the regional economy, when households bring savings.

## Limits

- Building is still instant: no builders, materials or time on site (SYS-16's "initially simplified
  time" is a later section).
- No debt: a parish that cannot pay waits. Borrowing (GP-039) and grants for chosen projects (GP-040)
  come later.
- The levy is all the parish's, as if the parish were the whole district council (in England a parish
  gets 15 to 25% of it).
- Removing a road refunds nothing and costs nothing. Signs, turn bans, signal plans, brooks, fields and
  removals are free.
- One price for every street; no land purchase, utilities, design fees or contingency.
