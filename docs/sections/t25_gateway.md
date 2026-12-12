# Section 40: the way in from outside (T-25 part 1; SYS-09, SYS-10)

Source: T-25 (G2): "External road/rail gateway imports goods, carries visitors/migrants/freight,
accounts for capacity and receipts; interruption/recovery no duplicate deliveries or inflow."
Until this section the county road at the village's edge was only a place on the map: crates from
the wholesaler appeared at it, newcomers walked in from it, leavers walked out to it and grain was
sold the moment it was cut. Nothing counted what crossed, and nothing could stop it crossing.

Status: merged as PR #43 (75884f6) after 2 Codex findings fixed (a leaver who is out when the road opens still
goes; a bus on its way in when it shuts turns back). Evidence:
`evidence/t25_gateway/gateway_report.md` (14 of 14). Tests: `crates/sim/tests/gateway.rs` (12) and
one unit test in `crates/sim/src/gateway.rs`; each was checked
to fail when the rule it covers is taken out. Run it: `cargo run --release -p ec_headless -- gateway`.

## Design

Two new journaled commands:

- **`SetGateways { on }`** (tag `gateways`). The county road keeps its books. It is off in every
  world made before this section, so nothing in them changes and no `gateway` chunk is saved; a new
  game turns it on. It cannot be switched off while the road is shut or anything waits to cross.
- **`ShutCountyRoad { hours }`** (tag `shutroad`; Shift+N in the game shuts it for a day, and again
  opens it). The county road is shut beyond the boundary for up to 72 hours; 0 opens it now. This
  is the "interruption" the test asks for: a flood, a crash or roadworks on the A-road outside the
  map. The roads inside the village stay open.

**What the county road counts.** Every vehicle crossing the boundary is counted by hour, one way,
and the busiest hour is kept against the road's capacity. The village panel shows what came in and
went out: crates (units and what the shops paid), van calls, newcomer households and people,
relatives who came to look after children, leavers, villagers' drives each way (and drives refused),
buses each way, and grain lorries (loads, tonnes, what the farm was paid).

**Receipts.** Every crate the wholesaler's van leaves at the county road and every load of grain the
merchant's lorry takes away gets a numbered receipt: what it is, from whom, to whom, when it was
ready, when it crossed, when it was signed off on the shelf, which vehicle carried it and how many
hours it waited. A crate's receipt names its order and the order's one shipment. The latest 400 are
kept.

**Goods.** The van calls at 06:00 as before (Section 13) and carries at most 24 crates a call. A
crate that does not fit, or that cannot come because the road is shut, waits at the wholesaler for
the next call and is still the same order: it is never ordered or paid for twice.

**Grain.** With the contract on, a harvested field's grain stays in the farm's granary until the
merchant's lorry collects it: weekday mornings at 08:00, at most two loads a day, at most 29.5 t a
load. The farm is paid when the grain crosses the county road, not when it is cut. A lorry that
cannot reach the farmyard by road says so and tries the next weekday.

**People.** Newcomer households and their cars are counted as they arrive, leavers as they go.

**While the road is shut** nothing crosses it:

- The van misses its calls; crates wait at the wholesaler. The merchant's lorries do not come.
- Nobody moves in; the settlement panel says why.
- A villager who decides to move away waits at home and sets off when it opens. One already on the
  way who reaches the boundary after it shut turns back, goes home and waits too.
- Villagers cannot drive to the towns or take a car-only post there; the drive is refused with the
  reason.
- The bus waits in the towns ("held in the towns: the road into the village is closed"). One on its
  way in when it shuts turns back to the towns and waits there; one already in the village waits at
  the boundary before heading out.
- A relative coming from the towns for children left without an adult comes when it opens.
- **The railway keeps running** (Section 35). It is another way in and out of the map.

**When it opens** the van's next call brings everything that waited, once each; the next weekday's
lorry takes the grain; leavers set off (one who is out when it opens, on the way home or in the
towns, tries every quarter of an hour and sets off once back); newcomers come for the homes that
stood empty. Nothing that
waited is lost and nothing crosses twice. A save made while it is shut carries all of it.

## Sources

| Figure | Value | Source |
|---|---|---|
| Road capacity | 1,110 vehicles an hour one way | DMRB TA 79/99, Traffic capacity of urban roads, table 2: a 6.75 m single carriageway of road type UAP3 (variable standard roads with frontage access and side roads), busiest direction, as used in Dorset Council's Portland transport capacity assessment |
| A lorry load of grain | at most 29.5 t | a 44 t articulated grain tipper carries over 29.5 t (Newton Trailers' grain trailer payload) |
| Grain price | as Section 22 | unchanged |

## Design calls

- **The van carries 24 crates a call.** A 3.5 t van carries about a tonne, and a crate of groceries
  is taken as about 40 kg.
- **The merchant's lorries come at 08:00 on weekdays, two at most a day.**
- **A shut lasts at most 72 hours at a time,** so it is a closure the village rides out, not a cut
  that ends it; it can be shut again when it opens.
- **Drives are counted as they set off** across the boundary, not as they arrive.
- **Emergency services still come in** while it is shut (the county's fire engines and ambulances are
  not held at the boundary; Sections 33 and 34 already hold them for closures inside the village).

## Results

From `evidence/t25_gateway/gateway_report.md`: Brookside and Thornley's second villager year, run
twice from the same start, as it comes and with the county road shut for 48 hours from Monday
20:00 just after the harvest.

- As it comes: 221 crates (4,025 units, £16,100 to the wholesaler) on 24 van calls, each with one
  receipt naming its order's one shipment, all signed off on the shelves. 25.2 t of wheat from Top
  Field crossed on the merchant's lorry the morning after it was cut, for £5,163.74. 5 households
  (13 people) moved in and 3 villagers moved away. 1,089 drives out and 1,101 in, 336 buses each
  way. The busiest hour was 17 vehicles one way, of 1,110.
- With the road shut: over the two days no crate, grain, mover or car crossed. 112 drives were
  refused and the van missed 2 calls. 29 journeys to or from the towns went by train, and the bus
  waited in the towns.
- Just before it opened: 24 crate orders at the wholesaler, 25.2 t of grain in the granary, one
  villager who had turned back at the boundary and another who had decided to go both waiting at
  home, and the settlement panel saying nobody can move in until it opens.
- When it opened: the next van call (Thursday 06:00) brought all 24 held crates, 464 units, once
  each. The grain crossed Thursday 08:00 after 71 hours in the granary, sold once, the same 25.2 t
  as without the shut. Both leavers left within six minutes of it opening. The home the first
  leaver left stood empty while it was shut, and one household moved into it once it opened (left
  to itself it was let the day after it came free). No home holds two households.
- A save made half way through the shut loads and runs to the year's end with the same hash as the
  run that never stopped. Invariants hold in both years.

**For the player.** The county road is the village's lifeline for goods, grain and people, and the
panel shows what crosses it and when it is busiest. Shut it (Shift+N) and the village feels it at
once: no deliveries, no harvest money, nobody comes or goes by road, and only the railway still
connects it to the towns. Open it and everything that waited comes through once.

## Limits

- Visitors and livestock trade are T-25 part 2 (Section 41, `t25_visitors.md`: friends and
  relatives for the day, sheep and hay). Day trippers to attractions, shoppers and workers from
  outside come with heritage and the leisure places.
- Emergency services are not held at the county boundary (see the design calls).
- One county road; the boundary has no queue, so the capacity is counted, not felt.
- The van and the lorries are counted, not driven on the village's roads.
- The railway cannot be cut.
