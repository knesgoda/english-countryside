# Section 54: building works on lived-in homes (G3, T-23)

Source: T-23 G3: "Subdivide or assemble a parcel, extend a building and convert a floor or unit,
preserving eligible fabric and history. Delay a ground-floor conversion and save mid-project.
Reopen, then test resume and cancel on separate copies. Verify that an unauthorized delegate
receives a clear reason and leaves the project and ledger intact. Each branch preserves safe
upstairs access or recorded rehousing, and reconciles occupancy, authority, stock, labor, costs,
utilities and scheduled work. Undo applies according to the reversible edit rules." The PRD's
occupied construction rule: before committing a staged project, show which units, entrances and
utilities stay in service, which close, and what temporary access or relocation is required;
managed work can wait for labour or materials; record what was reserved, spent, consumed and
completed; pause, resume and cancel with completed work and costs reconciled; keep upstairs access
while a ground-floor conversion stalls, or require an explicit rehousing plan; keep business stock
at its recorded place or move it through the inventory ledger; a save keeps the phase,
reservations and closures. Authority in Management (O-05): the player authorizes projects within
the budget and jurisdiction they control; clearance or relocation of an occupied private unit
needs authority and an explicit relocation decision; delegates act within their powers and limits;
Creative uses its overrides and subsidy on the same state. R-17: stable shell, unit and parcel
ids.

Before this section a built house could only be bulldozed. Plots (Section 51) were fixed once
zoned, and no building changed after it was built.

Status: merged (PR #58, 3832971). Evidence: `evidence/sec54_redevelop/redevelop_report.md` (20 of 20), the two
saves beside it, and `works_paused.png`. Tests: `crates/sim/tests/redevelop.rs` (19) and the game's
`works_tests` (6). Run it: `cargo run --release -p ec_headless -- redevelop`.

## Design

### Dividing and joining plots

`SplitPlot { zone, plot, at_mm }` (journal tag `splitplot`) divides a plot across its frontage at
`at_mm` along its front. The part with the house keeps the plot's number, its house and its
history; the other part becomes a new plot with the next free letter (`1A Market Street`, then
`1B`). Refused, with the reason: a line through the house, a part narrower than 4 m of front, or
a house left with less than 3 m between it and the new line. `JoinPlots { zone, plot, other }`
(`joinplots`) joins two plots that share a side, if at most one of them is built; the built one
keeps its number. The game divides a plot in half (`0`) and joins it with the plot beside it
(`Shift+0`); scripts can divide anywhere.

Every plot keeps a parcel history ("made from part of 1 Market Street", "joined with 3 Market
Street") and the house's condition record says what happened to its plot. Addresses include the
letter, and the street's address check counts `1A` and `1` as different. A new plot is built like
any other (Section 51's `DevelopPlot`).

### Projects, in phases

`StartProject { ask }` (`project`) begins works at one house: a house on a plot, with one home on
the ground floor and one front door, and no works already under way. Two kinds of work:

- **Rear extension** (`Extend`, 2 to 6 m deep in steps of 0.5 m): the house grows back along its
  side lines, two storeys, and sleeps one more. Refused if it would reach another building, a road,
  the brook, a field, a flood wall or the railway, or leave less than 5 m of garden on the plot.
  The household stays in throughout. Party walls stay on the plot lines.
- **Shop below, rooms above** (`ShopBelow`): the ground floor becomes a shop and the household
  lives upstairs. Needs at least 6 m of front. Two ways to do it:
  - **their own door first** (`door_first`): phase 1 builds a second front door with a stair to
    the landing; phase 2 fits out the shop, closing the ground floor and the old front door while
    the household uses their own door. Upstairs access is never lost, even if the works stall;
  - **rehouse them** (`rehouse`): one phase; the household moves to a vacant council home of the
    same council, held for them from the start (nobody else can move in), and comes back to the
    rooms above when the shop is done. Without a held home it is refused.

  Closing the only way upstairs while a household lives there is refused unless one of the two is
  chosen: "the works would close the only way upstairs while the Dunn household live there: build
  their own door first, or rehouse them".

When the shop opens: a Retail unit on the ground floor, the old front door becomes the shop front,
a goods-in door at the back with a cart way, a place and shop record (`4 Market Street shop`), its
jobs from the shop-with-flat definition, and its opening stock bought through the inventory ledger
(stock comes in from outside and goes on the shelf as a recorded transfer).

### The preview

`World::project_preview(ask)` says, phase by phase, without changing anything: the days of work
and the price, what stays in service (the home and its front door, water and power), what closes,
and the access or the move. Then what the house will be, who authorized it and who pays, and the
sum reserved now. If it would be refused, the preview says why, with the same words as the
command.

### Money, labour and materials

Prices (2026, then shown in the era's money):

- rear extension £2,400 a square metre of floor added (two storeys, so the footprint added
  counts twice): Checkatrade's 2025 to 2026 guide puts a rear extension at about £1,800 to £3,000
  a square metre, so this is the middle;
- shop fit-out £970 a square metre: about £90 a square foot for a medium specification retail
  fit-out;
- their own door and stair £12,000 (a design call: a new external door, a short stair and the
  making good).

Materials are 40% of a phase (ordered the evening before work starts, a design call), labour the
rest, paid day by day. One builders' crew in the village works on one project at a time; a second
project waits ("waiting for the builders: they are at 2 Market Street") and goes on when the crew
is free. Work days: extension 8, door 2, fit-out 4 (design calls, much quicker than the three to
six months Checkatrade gives for a real extension, because a villager year is 28 days).

`StartProject` reserves the whole price from the council's balance; reservations count against
what is free for the next project. Each day of work pays its labour and the materials used, from
the council to outside ("building works: ..."), on the books' building works line. A council that
cannot pay waits ("waiting for money") and spends nothing until it can. Creative pays out of
subsidy, as other Creative works do.

Each project records reserved, spent (materials and labour), materials used, released and written
off. The invariant check holds every project to them: spent is at most reserved, used at most
bought, a finished project spent exactly its price, every pound spent is in the ledger, and crew
days equal work days done.

### Pause, resume, cancel

`PauseProject { project, on, delegate }` (`pauseproject`) stops work: the crew leaves (another
project can have it), nothing is spent, and every closure stays (the shop floor stays closed, the
household stays upstairs by their own door). Resume picks up where it stopped. `CancelProject`
(`cancelproject`) ends it: completed phases stay (their own door stays), a fit-out under way is
made good (the ground floor goes back to the household), a rehoused household comes home and the
held home is let go, materials bought but not used are written off, and what was reserved but not
spent is released.

### Who may start works

A design call on O-05's "who may authorize an occupied redevelopment":

- **Management**: the player's council may work on council homes only (with tenure off, every home
  is the council's). A home someone owns, lets or is selling is refused, saying whose it is ("26
  Market Street is not a council home (a landlord in the towns lets it): in Management only its
  owner could build there"). The council must be able to pay.
- **Creative**: the override reaches private homes too, paid by subsidy, but only a council can
  move its own tenants out, so on a private home a shop below must build their own door first.
- **Delegates**: a new power, building works (`REDEVELOP`), not in the default powers. A delegate
  without it is refused with a clear reason and nothing changes (no project, no ledger line, no
  reservation). With it, works count against its one-decision and year limits like its other
  spending. A delegate needs the same power to pause, resume or cancel works.

### Saving, undo and the builders' day

The `redevelop` save chunk holds projects, plot letters, parcel histories and the rooms added; a
save halfway through a phase reopens with its phase, reservation, crew, closures and held home, and
runs on exactly as the unsaved world does. The builders work one `ProjectDay` event a day at
16:00, scheduled only while a project is running. `SplitPlot`, `JoinPlots` and `StartProject` are
in the game's undo (Section 50's rules: while paused, and only while nothing else has changed).

### The game

Click a house on a plot. `6` drafts a rear extension (3 m; again: half a metre deeper, back to 2 m
after 6), `7` a shop below with their own door first (again: move them out instead). The building
panel shows the preview under WORKS DRAFT. `8` begins it (`Ctrl+8`: the delegate decides; `Alt+8` gives the council's delegate the building works power, or takes it away), `9`
pauses or resumes the works there (`Shift+9` cancels; `Ctrl` as the delegate). `0` divides the plot
in half beside the house, `Shift+0` joins it with the plot beside it; the plot panel shows its
parcel history. The village panel lists works under way. QA: `EC_INSPECT_BUILDING=n
EC_WORKS_DRAFT=extend|shop|move`.

## Results

`ec_headless redevelop`: 20 of 20 (about 45 ms). Market Street: 12 terraced plots on one side, a
detached house on the other, and six market plots further down; seven council households and one
let household. Two plots joined and divided again (`1A Market Street`, built on); a let house
refused; a 3 m extension at 2 Market Street; a shop below at 4 Market Street with their own door
first, waiting for the crew, then paused halfway through the fit-out and saved; resumed on one copy
(the shop opens with two staff and its stock), cancelled on another (the ground floor is back,
£38,675 spent, £21,825 released, £14,550 of materials written off); a shop at 8 Market Street with
the Dunn household rehoused at 16 Market Street and back upstairs after; a delegate refused, then
given the power. Money spent equals the ledger (£265,000), crew days equal work days (28), and no
home is left without water or power.

## Findings

1. **One crew is a real queue.** Two projects in one village run one after the other: the shop at
   4 Market Street waited for the extension at 2 Market Street to finish.
2. **Cancelling halfway wastes most of the materials.** A phase's materials arrive before its first
   day, so cancelling the fit-out after its first day wrote off £14,550 of its £19,400 of materials.
3. **Rehousing needs a spare council home.** In a full village a shop below can only be done with
   their own door first; the preview says so.
4. **An extension adds a bedroom, not a home.** The extended house sleeps one more; nobody moves in
   because of it unless the household grows.

## Independent review

`/code-review medium 58` found 7 things. Five were reproduced by a failing test and fixed:

1. A phase that could not finish on its last day paid that day again every day (spent went past
   what was reserved). The last day is now checked before it is paid; a phase that cannot finish
   waits ("cannot finish: ...") and pays nothing more. No player action can block works today
   (roads, rail, walls, fields and buildings all keep out of a built plot's garden), so the test
   lays a path across the garden by hand.
2. An empty house to be shut for a conversion (or one whose household left before it shut) was
   offered to newcomers, who would then have lived behind its closed door. The house is now held
   from the start until it reopens, and the phase moves whoever lives there when it begins.
3. Cancelling a delegate's project in a later villager year took the refund off the new year,
   letting the delegate spend more than its limit. Each project now records what it counted
   against which year, and a cancel gives back only that, to that year.
4. In the game, `Ctrl+8` (the delegate decides) could never work: a council handed over with `F3`
   gets the default powers, which leave out building works. `Alt+8` now gives the power.
5. With A to Z all used for one number, the next divide repeated `Z`; it is now refused.

Two more: the shop definition a conversion opens cannot be missing (it is in the built-in
catalogue, now pinned by a test), and the building panel's preview cloned every footprint each
frame for a shop draft (now borrowed instead; no behaviour to test).

## Limits

- Private owners and landlords do not start works themselves yet; only councils (and Creative) do.
- No backland plots (a plot behind another), no dividing a house into flats, no change of a
  shop back to a home.
- The game divides a free plot only in half; scripts can divide anywhere.
- Rehousing moves the household through the housing module's move, so they get a new household id
  at the held home and again when they come back (the people keep theirs).
- One crew per village, at a fixed speed; work is timed, not walked to.
- The shop's trade, staff and stock follow the ordinary shop rules once open; the works do not
  affect the shops nearby.
