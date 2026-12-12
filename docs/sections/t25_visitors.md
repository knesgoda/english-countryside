# Section 41: visitors and livestock over the county road (T-25 part 2; SYS-09, SYS-10)

Source: T-25 (G2): "External road/rail gateway imports goods, carries visitors/migrants/freight,
accounts for capacity and receipts; interruption/recovery no duplicate deliveries or inflow."
Section 40 put crates, grain and people moving house through the county road. Two things still went
around it: the farm's sheep and hay, which came and went by ledger entry, and visitors, which did
not exist. This section puts both through the county road.

Status: merged as PR #44 (e94ff67) after 1 Codex finding fixed (a game saved by the Section 40
build failed to load; the sheep and hay counts are now saved on their own line). Evidence: `evidence/t25_visitors/visitors_report.md` (11 of 11). Tests:
`crates/sim/tests/visitors.rs` (13); each one that covers a rule was checked to fail when the rule
is taken out, and one loads a save made by the Section 40 build
(`crates/sim/tests/fixtures/v9_s40_gateway.ecsave`). Run it: `cargo run --release -p ec_headless -- visitors`.

## Design

One new journaled command:

- **`SetVisitors { on }`** (tag `visitors`). Friends and relatives come from the towns for the day.
  It needs the county road's books (Section 40), is on in a new game and off in every world made
  before this section, so nothing in them changes and no `visitors` chunk is saved. It cannot be
  switched off while visitors are in the village; switching it off calls off any visit still due.
  While visitors come, the county road's books cannot be switched off.

**Visitors.** Each morning at 06:00 every household is drawn for a visit that day. A party of two in
one car crosses the county boundary between 11:00 and 15:00, drives to its hosts, stays three to five
hours and drives back out. A party exists from the moment it crosses in until it crosses out: it has
a number, its hosts, how many people, and when it was due, crossed in, arrived and crossed out.
People in less people out is always the number here, and the invariant checker says so if it is
not. A party that finds nobody in waits for its hosts. Their cars are counted at the boundary hour
by hour against the road's capacity, with every other vehicle.

**Livestock and fodder.** With the county road's books on, the farm's sheep and hay cross it:

- the flock bought in spring, and the September top-up of shearlings, come from the livestock market
  on the livestock haulier's lorry;
- culls, barren ewes found at scanning, fat lambs and store lambs go to market the same way;
- winter hay comes in tonne loads on the hay merchant's lorry.

Each trip and load has a numbered receipt (what, how many head or kilograms, from where, to where,
when, which vehicle), and the village panel adds a line: sheep in and out and what they cost and
fetched, and tonnes of hay in. These counts are saved on a line of their own at the end of the
county road's chunk, only once something has crossed, so a game saved by the Section 40 build
(where new games already kept the county road's books) still loads.

**While the road is shut** none of it crosses:

- A visit due while it is shut is called off: the party never crosses. Visitors already in the
  village stay with their hosts and set off home once it opens; a party that reaches the boundary
  just after it shut turns back to its hosts. The village panel says how many cannot go home, and
  the household panel says its visitors are staying until the county road opens.
- Buying sheep is refused ("the livestock haulier cannot bring them"). Fat lambs stay on the farm
  (and keep growing) until the haulier can come. The September sale and the winter store sale, if
  their day falls while it is shut, happen the first morning it is open. The scanning contractor
  comes from outside too, so scanning waits, and with it the sale of barren ewes.
- No hay comes. The flock eats what is in store and then goes short, as Section 21 already rules for
  a farm that cannot pay; the next load comes the moment it opens.

Nothing is bought or sold twice: a market day that waited happens once that year.

## Sources

| Figure | Value | Source |
|---|---|---|
| Visits to friends and relatives | 293.80 million tourism day visits in Great Britain in 2024 (29% of 1,028.46 million) | Great Britain Tourism Survey 2024, tourism day visits by main purpose (VisitBritain / VisitEngland) |
| People | 67.35 million in Great Britain, mid-2024 | ONS mid-2024 population estimates: the UK's 69,281,400 less Northern Ireland's about 1.93 million |
| Rate | 4.36 visits a person a year: 5,975 parties of two per million people a day | the two above |
| A day visit | at least three hours including travel | the survey's definition of a tourism day visit |
| Sheep and hay prices, hay loads | as Section 21 | unchanged |

## Design calls

- **Every visit made is a visit received.** The survey counts the visits people make; the village's
  households receive visits at the same rate per person.
- **Parties of two in one car,** arriving between 11:00 and 15:00.
- **Saturdays and Sundays carry twice a weekday's visits,** keeping the weekly total at the survey
  rate. Visits follow real days of the week, not the villager year.
- **The scanning contractor comes from outside the map,** so a shut road delays scanning.
- **A market day that waits for the haulier is made up when the road opens,** not skipped.

## Results

From `evidence/t25_visitors/visitors_report.md`: Brookside and Thornley's second and third villager
years (56 days), with the county road's books and visitors on and a flock of 30 shearling ewes and a
ram bought in the spring, run twice from the same start: as they come, and with the county road shut
three times.

- As it comes, 74 parties (148 people) came, against 67.5 expected from the survey's rate (within
  three standard deviations, 24.6). Each crossed in once and out once the same day, between three
  and five hours boundary to boundary; 26 came at weekends; 27 found nobody in at first and waited.
- 33 sheep came in on the livestock haulier's lorry (£8,394) and 53 went to market (£7,114.44) in 8
  trips; 19.0 t of hay came in 19 loads (£1,995). The receipts, the county road's books and the
  sheep and hay ledgers agree head for head and kilo for kilo.
- **Shut in winter** (Thursday 07:00 to Sunday 07:00) with 0.2 t of hay in store: the store ran out,
  the flock went short ("no grass left and no hay can come") and the next load came as it opened.
- **Shut over a weekend** (from Sunday 12:30, the first quarter hour after Saturday 11:00 with
  visitors in the village, for three days): one party of two stayed with their hosts and crossed out
  16 minutes after it opened; four visits due while it was shut were called off. 31 lambs fit for
  sale waited and went to market the next morning; the September top-up of two shearlings came the
  moment it opened (as it comes, two days earlier); buying two more ewes was refused.
- **Shut on the morning of scanning** for a day: the flock was scanned as it opened (as it comes,
  two hours after the shut began), and the two barren ewes went to market then.
- Nothing crossed while any shut lasted. A save made 30 hours into the weekend shut, with the visitors
  still waiting, replays to the end (with the later shut put in again at the same moment) to the same
  hash as the run that never stopped. Invariants hold in both runs.

**For the player.** Visitors are the village's ties to the towns: the village panel counts them in
and out, and a household's panel shows who is visiting. Shut the county road (Shift+N) and the farm
feels it as well as the shops: no lambs go, no hay comes, and visitors caught in the village stay
until it opens.

## Limits

- Visitors are counted, not fed, housed or served: a party kept overnight by a shut road is not
  given a bed or a meal, and visitors do not spend in the village. Visitors drawn by attractions,
  who spend and create jobs, come with heritage (SYS-14, T-10) and the leisure places (GP-026 on).
- Hosts do not stay in for their visitors.
- Visitors' cars, like the van and the lorries, are counted at the boundary but are not yet movers
  in the traffic model.
- Villagers visiting friends in the towns, and holidays away, are not modelled (GP-072).
- The railway is not used by visitors.
