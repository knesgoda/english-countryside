# Section 36: simulation QA (T-19; SYS-09, SYS-12, SYS-14, SYS-25; O-11)

Source: T-19 (G2): "Run multi-seed, long-run economy, population and farm simulations within
calibrated ranges. Run the full-year managed hamlet through winter and a freight interruption.
Verify the capped size, essential service recovery and ordinary ledger funding. From a blank map,
trace the first occupants, delivered stock and local purchase, including a blocked case with an
actionable reason." O-11 asks for the recovery window to be measured.

Status: merged as PR #39 (da011fb) after 1 Codex finding fixed (a bus commuter could stop to shop in
the towns and miss the last bus home: the check now looks at when the service gets them home). Evidence: `evidence/t19/t19_report.md` (26 of 26) and
`evidence/t19/burst_main.png` (day 52 at noon, the link road shut by the burst main drawn red; the
delivery panel says why Village shop 1's crate waits at the county road). Tests:
`crates/sim/tests/t19.rs` (6) and `crates/sim/src/t19.rs` (1, from the review). Run it: `cargo run --release -p ec_headless -- t19` (about 4 s);
it also writes `t19_burst_main.ecsave` (day 52 12:00, the road shut) for the game.

## What runs

1. **A blank map** (seed `0xEC19_0001`), in Management with the county's start-up grant and
   newcomers on. Before anything is built, newcomers are turned away with "no empty homes". Two
   cottages on a street that does not reach the main road turn them away with "2 empty home(s),
   but none can be reached on foot from the main road". The shop is built with a warning that its
   goods-in has no cart way; the service lane clears it. Then the first household walks in from the
   regional road (day 1, 08:01), the shopkeeper starts (08:09), the first wholesale crate reaches the
   shelves (day 2, 06:32) and the shop sells from them (06:54). The shop's opening stock (40 units)
   sold first, so the report gives both the first sale and the first sale after the first crate.
2. **The managed hamlet's year.** Brookside (the village of Sections 31 to 35, without its brook)
   in Management with every system on: weather, winter roads with all 12 streets on the gritting
   route, the regional economy, building condition with the parish repairing, 999 calls, fires and
   funerals; a county bus stop, a farm with two wheat fields, and newcomers capped at its 40
   households. Villager year 2 is watched hour by hour. At 06:00 on day 51 (winter day 2, a Tuesday)
   a burst water main shuts the village's one road to the regional road for 24 hours; the repair
   overruns and it is shut for another 24. A twin of the world, split off the moment before, has no
   burst main.
3. **Four other Brooksides over ten villager years.** The same streets and buildings grown from
   four other seeds, so different newcomers (`brookside::village_seeded`), each set up as the
   hamlet and watched from year 2 to year 11. One seed is run twice for determinism.

## Calibrated ranges and sources

| What | Range checked | Source or design call |
|---|---|---|
| Deaths | within 2 standard deviations (+1) of the sum of every resident-day's chance of dying | `mortality_ppm` (English life tables, Section 12) |
| Births | between the births expected at 1.41 and at 1.81 children per woman, each widened by 2 standard deviations (+1) | ONS Births in England and Wales 2024 (refreshed populations): TFR 1.41; 2016: 1.81 (the earliest historical start is 2016). Design call: residents have no recorded sex, so births are expected from people aged 15-44, half of them women, the rate spread evenly over the 30 years |
| Unemployment | each seed's average over years 3 to 11 within 1-10% | ONS 4.6% (already the regional economy's figure); a band for a labour force of about 60 |
| Hunger | under 2 hungry person-days per 1,000, every seed | Food Foundation Food Insecurity Tracker round 16 (January 2025): 5% of UK households had not eaten for a whole day in the past month, at least 1.7 per 1,000 household-days |
| Parish books | every year, ordinary income (rent, council tax, business rates, the county's education grant) covers ordinary bills (wages, upkeep, repairs, road upkeep, gritting); the year replays from the ledger | One-off money left out: the start-up grant and what it built |
| Wheat | mean of every field-year 7-9 t/ha; any one 5-10 t/ha | Defra, as cited in Section 20; the 5-10 band is a design call |
| Households | never above the cap at any hour (year run) or day end (long runs); within 2 of it at each year end | The cap is the households it had (40) |

## Results

- Blank map: all six checks pass; the three blocked cases each say what to do.
- The hamlet's year: 40 households all year; 2 frost nights in its winter and 5 gritting runs
  (£139.45). While the road was shut no crate got through and every held crate said why ("Route
  closed: Road 2 closed for burst water main at the junction until Day 52 06:00. No other cart route
  reaches The wider region."); nobody got to work in the towns (38 in the twin); 57 visits found
  empty shelves (6 in the twin) and 14 person-days went hungry from the burst to a day after
  reopening (2 in the twin).
- Recovery (O-11): the first crate reached a shelf 34 minutes after reopening; the shelves were back
  to 90% of the twin's 27 hours after; school was never affected and 38 of the twin's 39 were at work
  in the towns the first morning. From a day after reopening, no one went hungry (twin: none).
- The parish's year: £25,560 ordinary income against £13,158 ordinary bills; the books replay.
- Ten years, four seeds: households 40 every year; people 99 to 119, 106 to 111, 102 to 111 and 82
  to 94; 44 deaths against 33.8 expected (high side, inside the band); 59 births, 49.0 to 62.8
  expected (an implied 1.69 children per woman); unemployment 3.6-4.8%; hunger 0.87-1.01 per 1,000
  person-days; the parish's worst year still £6,949 in surplus; wheat 8.05 t/ha on average (6.99
  to 8.50); no invariant broken; the repeat run hashes the same.

## What T-19 found, and fixed

Each fix has a test in `crates/sim/tests/t19.rs` that fails without it.

1. **A parent on the pub's late shift never shopped** (daily.rs). Someone fetching the children on
   the way home from a shift ending at 23:00 waited to shop on the way back, after every shop had
   shut, so the family went hungry every day. Now they shop earlier when every shop will be shut by
   the time they fetch.
2. **Commuters by bus or train could not buy food on a working day** (regional.rs `towns_shop`).
   Only drivers stopped at a supermarket in the towns on the way home; bus and train commuters home
   after the village shop shut had no way to buy food. They now stop too, when a bus or train still
   gets them home that day afterwards (from the review: the check first looked at when they were
   ready to leave, not when the service got them home, so shopping could cost the last bus). Year-1 hunger in the hamlet fell from 150-270 person-days a year
   to under 10 after the first year.
3. **A relative came after a lone parent had to leave for work** (daily.rs drop-off). The
   grandfather who takes a girl to school came at 08:15; her mother, the village's only carter,
   starts at 06:30, would not leave her alone, waited 90 minutes and gave up work every working day.
   No crate reached either shop for the whole of seed 1's first year and 33 people went hungry on
   one day. A relative who comes round now arrives before the last adult at home leaves for work.
4. **People in hospital were counted hungry at home** (daily.rs meals). A man living alone spent
   a week in hospital in the towns and was hungry every day. Anyone in hospital (or in an
   ambulance) is now fed there: they neither eat from the pantry nor go hungry.
5. **A three-year-old was left at school overnight** (folk.rs `carers_present`). His mother was
   minding her own three-year-old brother at home and would not leave him with her partner, who
   lives there, because the partner is not the boy's family; she gave up fetching her son five
   times until midnight. An adult who lives in a home now counts as someone looking after a child
   there.

These change how other worlds run, so every other report's state hashes and many of its counts
move (more sales and bus trips in the dense district, for example); all 32 other reports pass
exactly the checks they passed before.

## Findings left for later

- **One carter, no fallback.** When the village's only carter cannot work, the wholesaler's crates
  wait at the county road until they can; nothing else brings stock in. A real shop would fetch
  from a cash-and-carry or have the wholesaler deliver to the door. Recommend a fallback delivery
  (dearer) after a day.
- **No second shop.** Someone who finds a shop shut, unstaffed or empty goes home rather than to
  the other shop in reach. Most of the remaining hunger is this or a pantry running out a day
  before payday. Recommend trying the next shop once.
- **No bus, no work.** In the hamlet without a bus stop about 70% of the adults who want work have
  none: the regional economy gives cars only to newcomers, and the existing households have no way
  to the towns. The T-19 hamlet builds a bus stop; with it, unemployment is 2-8%.
- **Bereavement.** A funeral paid from the estate can leave a widowed pensioner with nothing for
  food until the next pension (no Funeral Expenses Payment or Pension Credit yet).
- **Growing within full homes.** With households capped and births above deaths, people grow
  10-20% in ten villager years inside the same 40 homes: no overcrowding or moving to a bigger home
  yet. Children outnumber the retired more each year as the first newcomers' parents die.
- **Wheat near its ceiling.** Most field-years sit at or near the model's 8.5 t/ha ceiling.
- **One road in.** Brookside has one road to the regional road, so the burst main cuts it off
  completely; a second access would be the player's answer.

## Limits

- The burst main is two `ScheduleWorks` closures of 24 hours (the most one may last), the second
  starting the second the first ends.
- The long runs start at villager year 2, after a year of settling in; year 1's start-up hunger
  (empty shelves until the first deliveries) is not counted.
- Births are compared with a flat age pattern over 15-44, not ONS's age-specific rates.
