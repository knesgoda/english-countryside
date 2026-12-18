# Section 83: modules for public buildings (GP-009)

Build ec_headless 0.1.0 (5edb199, release, linux x86_64), 5.81ms. 7/7 checks pass.

- [x] Classroom blocks add 30 places each to the same school: 120 → 150 → 180 places at Village school 1; "classroom block built behind Village school 1 (2 now): 180 places (2 classroom blocks)"; two undos put it back
- [x] A consulting room lets each slot take one more appointment: one appointment fills a slot; with the room, two; taking it off with both booked: "2 appointments are booked at once at Doctors' surgery 1: wait until they are seen"
- [x] A crew room makes 4 more on-call posts the roster fills: 8 → 12 posts; 0 on call a day later (only adults 18 to 55 living within five minutes' walk can sign up, and this lane has few)
- [x] Up to three stack behind, and keep their ground: a fourth: "Village school 1 has 3 classroom blocks already, as many as it can take"; a cottage on the third: "would stand on Village school 1's classroom block: take it off first"; a footpath through it: "would run through Village school 1's classroom block: take it off first"
- [x] A module in use cannot come off: Village school 1 has 121 pupils: without it there would be 120 places, 120 of them its own
- [x] A save and the journal give the same world: 4 modules; loaded true, replayed true; 180 places (2 classroom blocks); 2 appointments at once (1 consulting room); 12 on-call posts (1 crew room)
- [x] In Management the council pays for the floor built: a classroom block built: £336,000, a consulting room built: £105,000, a crew room built: £134,400; with £85,000 in the account: "the parish cannot afford it: a classroom block built costs £336,000 and the parish has £84,983.04"

## What the game says

- classroom block built behind Village school 1 (2 now): 180 places (2 classroom blocks)
- would run through Village school 1's classroom block: take it off first
- Village school 1 has 121 pupils: without it there would be 120 places, 120 of them its own

## Modules (2026 prices, modular and fitted out; tuning values)

- classroom block: 14 m by 8 m, £3,000 a m², 30 more places
- consulting room: 6 m by 5 m, £3,500 a m², one more appointment in each slot
- crew room: 8 m by 6 m, £2,800 a m², 4 more on-call posts
