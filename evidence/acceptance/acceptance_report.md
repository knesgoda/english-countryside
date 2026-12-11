# Acceptance run

- Fixture: village100-rear-lane-repair v2
- Seed: 0xEC00015EED
- Build: ec_headless 0.1.0 (2af9ec7, release, linux x86_64)
- Clock: fixed integer ticks (1 tick = 1 sim second), no wall clock in the sim
- Motion authority: deterministic stand-in (no authored art mapped)
- Final state hash: 2e590a64fb619f8e
- Wall time: 30.92ms

| Result | Check | Detail |
|---|---|---|
| PASS | fixture population | 100 residents, 40 households |
| PASS | home above the shop | Ashby household lives in Flat above the Stores (UNIT-0001) |
| PASS | one designated rear service approach | Stores rear service approach |
| PASS | mid-route at repair start | SHP-0001 phase=travel cart moving=true |
| PASS | save/load mid-route hash | 84fd9b8461aec0ec |
| PASS | route blocked: cart holds, crate stays on cart | waiting for working access; crate on Depot handcart (CART-0000) |
| PASS | diagnosis distinguishes waiting / inaccessible / route closed | [Waiting for working access] SHP-0001 is holding: Route closed: Rear service lane closed for rear lane resurfacing until Day 3 17:00. No other cart route reaches Stores rear service approach. / [Destination inaccessible] No working cart access reaches Stores rear service approach at Avon & Row Stores. / [Route closed] Rear service lane closed for rear lane resurfacing (REP-0000) until Day 3 17:00. |
| PASS | repair closes service access only | Stores shop front (public entrance): open; Flat door upstairs (residential entrance): open; Stores rear service approach (service approach): unreachable |
| PASS | identities unchanged by repair | shop, building, household, shipment, payload |
| PASS | reloaded mid-route save stays in lockstep | at Day 1 09:05:00 7fd7e3335fd7b25d |
| PASS | shelf runs out while delivery is blocked | shelf 0 units, 27 visits left empty-handed |
| PASS | invalid placement rejected with a reason | Blocked: it would pass through Avon & Row Stores. |
| PASS | temporary service access placed | Placed E-0066: temporary service access 24.0 m from High Street @-11m to Stores yard side gate |
| PASS | same pending shipment replanned | Replanned same shipment via Mill Lane > High Street > Temporary service access > Stores rear yard |
| PASS | delivery recovers shelf stock exactly once | shelf 0 -> 24; 1 commit entries |
| PASS | identities unchanged through recovery | shop=SHOP-0000 name=Avon & Row Stores building=BLD-0000 units=[UnitId(0), UnitId(1)] accesses=[AccessId(0), AccessId(1), AccessId(2)] household=HH-0000 home=PLACE-0001 members=[ResidentId(0), ResidentId(1), ResidentId(2)] shipment=SHP-0001 payload=PAY-0001 label=Provisions crate 2 units=24 |
| PASS | save/load after delivery hash | 37ab1278fcd245d2 |
| PASS | invariants hold hourly to end of run | [] |
| PASS | all three shipments delivered | [Done, Done, Done] |
| PASS | reloaded post-delivery save reaches identical end state | 2e590a64fb619f8e |
| PASS | reloaded mid-repair save + same journal reaches identical end state | 2e590a64fb619f8e |
| PASS | deterministic rerun | 2e590a64fb619f8e |
| PASS | journal replay | 2 journaled commands |

## Player actions in the scripted journal

- Day 1 12:30:00 Err("Blocked: it would pass through Avon & Row Stores.")
- Day 1 12:32:00 Ok("Placed E-0066: temporary service access 24.0 m from High Street @-11m to Stores yard side gate")
