# Utilities: water, sewers, power, gas and broadband (Section 45; T-22 G2 part 1, SYS-07)

Fixture t22-utilities v1. Build: ec_headless 0.1.0 (6f03987, release, linux x86_64). Wall time 1.59s.

17 of 17 checks pass.

- PASS Every building that needs a supply is on all five mains from the county, in both worlds: Village: 27 of 29 buildings need a supply, 27 served; Dense district: 294 of 296 buildings need a supply, 294 served
- PASS The mains add no junctions: turning utilities on changes no way: Village: 176 ways before, 176 after; Dense district: 1680 ways before, 1680 after
- PASS A shop and the homes over it share one connection: Village: 2 places, 1 connection; Dense district: 3 places, 1 connection
- PASS Demand is within supply: Village: power peak 84 kW of 5000 kW; water 16.0 m3 a day for 88 people, sewage 15.2 m3; Dense district: power peak 2169 kW of 5000 kW; water 589.1 m3 a day for 3241 people, sewage 559.7 m3
- PASS A burst main cuts its section, shuts the shop and turns people away saying why; nobody else is cut: burst water main on Road 3: 1 buildings cut; the shop: "Village shop 1 is shut: no water (burst water main on Road 3)"; 11 turned away; others without water at any minute: 0
- PASS The crew is told, drives in, digs the street up and mends it; supply back and the shop trading again: broke Day 2 09:00:00, told Day 2 09:30:00, at the boundary Day 2 10:50:00, on site Day 2 10:50:14 (Water main repair), mended Day 2 16:16:14 after 436 min; street reopened true; shop open true, 28 sold after
- PASS Back within 12 hours: no guarantee payments: 0 payments, £0.00 in the books
- PASS Saved 45 minutes into a burst and reloaded: the same world twelve hours on: save 99 KB; hashes 7d9f6db47ae9f790 and 7d9f6db47ae9f790
- PASS With the county road shut the crew waits at the boundary saying why, and comes when it opens: at the boundary Day 2 10:50:00 ("the county road is shut beyond the boundary until Wednesday 09:00"); on site Day 3 09:05:14; mended Day 3 14:31:14 after 29 h
- PASS Over 12 hours: each household and business cut off is paid the guarantee, and the books show it: 2 payments, £300.00 paid, £300.00 due by the rules, £300.00 in the books (2 entries)
- PASS A power cut of hours on a winter evening leaves the homes it cut cold, and only those: day 2: 19 homes cut for 206 min; 19 of 19 households cold the next morning; the twin: 0
- PASS A school without power when the head decides, before families plan, stays shut all that day though the power comes back, and opens the next: Village school 1: 120 pupils; at school at 11:00: 0 (twin 120); power back Day 3 04:38:48; next school day 120
- PASS A week's bills: every household billed, what is paid is in the books, what is not is owed, and nobody is cut off for it: 41 households; billed £2064.73, paid £2064.73 (books £2064.73), 0 owe £0.00; by size 1: £41.39 a week, 2: £51.29 a week, 4+: £64.73 a week; buildings without a supply: 0
- PASS Ten villager years: bursts and power faults at the industry's rates: 4.4 km of mains: 8 bursts (expected 6.6); 27 customers: 63 power faults (expected 50.9), 0.615 interruptions a customer a year (UKPN 0.376)
- PASS Ten villager years: each fault mended, power back in about an hour and a quarter on average, water within a working day: mean power cut 75 min (UKPN 29.0 min lost over 0.376 interruptions: 77), mean water cut 467 min, longest 1033 min; 2 guarantee payments (£100.00); open at the end 0
- PASS Ten villager years: bills paid or owed, never lost: billed £85939.54, paid £52478.67; 22 households owe at the end
- PASS Refused with a reason; a world without utilities saves nothing for them: breaking a main with utilities off: refused; breaking a gas main (only water and power break here): refused; breaking a main under a footpath: refused; breaking the same main twice: refused; turning utilities off while a fault is being mended: refused; no utilities chunk without them: true

## Both worlds as built

| world | buildings | need a supply | served | street mains | people | power peak / rating | water a day | sewage a day |
|---|---|---|---|---|---|---|---|---|
| Village | 29 | 27 | 27 | 4.4 km | 88 | 84 / 5000 kW | 16.0 m3 | 15.2 m3 |
| Dense district | 296 | 294 | 294 | 25.5 km | 3241 | 2169 / 5000 kW | 589.1 m3 | 559.7 m3 |

## Faults followed

| fault | street | cut | broke | told | at the boundary | on site | mended | off (min) | payments |
|---|---|---|---|---|---|---|---|---|---|
| burst main | Road 3 | 1 | Day 2 09:00:00 | Day 2 09:30:00 | Day 2 10:50:00 | Day 2 10:50:14 | Day 2 16:16:14 | 436 | 0 (£0.00) |
| burst main, county road shut 24 h | Road 3 | 1 | Day 2 09:00:00 | Day 2 09:30:00 | Day 2 10:50:00 | Day 3 09:05:14 | Day 3 14:31:14 | 1771 | 2 (£300.00) |

## Ten villager years in the village

280 days, 4.4 km of mains, 27 customers. 8 bursts (expected 6.6), 63 power faults (expected 50.9), 166 customer interruptions (0.615 a customer a year). Mean power cut 75 min, mean water cut 467 min, longest 1033 min. Guarantee payments: 2 (£100.00). Bills: £85939.54 billed, £52478.67 paid; 22 households owe at the end.

End hash 6ce04191ab625fe2.

## Not in this run

- Substations and local capacity: the supply's rating is the county's feeders, reinforced at no cost to the village.
- Gas leaks, sewer blockages and sewer flooding, broadband faults (and their payments): only water mains and power cables break.
- Businesses' own bills, and connection charges for new buildings.
- Crews' vans are timed over the real roads, not driven as vehicles; bottled water stations; storms.
- Underground and surface transit with transfers (T-22 G2 part 2).
