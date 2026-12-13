# Section 59: a restored castle reopened to visitors (T-10)

Build ec_headless 0.1.0 (9be4c26, release, linux x86_64), 45.03ms. 14/14 checks pass.

- [x] A ruin nobody has reopened draws no visitors and earns nothing: a week on: 0 castle visits, 0 admissions
- [x] A castle that cannot open as asked is refused with the reason, and nothing changes: its way in, the gatehouse, is unsafe: make it safe first | an admission is £0 to £50 | Ashendell Castle has works under way (making safe): it reopens when they are done | the north-east tower is unsafe: an open ruin is made safe throughout first | a museum needs a roofed piece: restore the keep, the gatehouse or the hall | Ashendell Castle is open as a museum already
- [x] Reopened as a museum, its way in becomes a place with a path to the street and three posts; the fit-out is paid from the parish: Ok("Ashendell Castle reopened as a museum (admission £12): room for 72 at once, 3 posts to fill; public works £43,200 from the parish (parish now £1,448,171.10)"); fit-out £43200
- [x] With its posts vacant nobody is on duty: visitors who come find it shut, and nobody pays: 3 days: 171 parties came and found it shut; 0 admitted
- [x] The staff move in and take the three posts: villagers with jobs at the castle: Ok("the Marsh household (3) is on its way from the region to Cottage 6"); Staff: Museum manager (Ada Marsh), Visitor assistant (Ben Marsh), Visitor assistant (Cal Marsh)
- [x] Visitors are real: every party crosses the county boundary in and out, and those in less those out are those here: a week: 375 parties (750 people) came in, 364 went out, 22 here; 2 found it full
- [x] Admission is paid at the door into the parish's account, £12 a visitor, and the ledger and the castle's book agree: 746 admitted, 373 ledger entries, £8952
- [x] Visitors call at the pub when it is open and spend there: the pub's takings, in the ledger: 371 parties at the pub, £8904 spent
- [x] The staff are paid at payday from the parish, with no education grant for them, and the castle's upkeep is billed: wages £284.95, upkeep £357.00 (1 payday(s)); Since it opened: 746 visitors paid (375 parties came, 0 called off); £8,952 admission, £8,904 spent at the pub; £284.95 wages, £357 upkeep, £43,200 to fit out
- [x] A castle nobody can drive to draws no visitors and earns nothing, and takes nothing from one they can reach: Ok("built Lonely Keep: 1 piece; public works £1,105,800 from the parish (parish now £360,722.59)"); Ok("Lonely Keep reopened as an open ruin (admission £0): room for 16 at once, 1 post to fill; public works £8,000 from the parish (parish now £352,722.59)"); a week: 0 parties came, 162 could not drive there; Ashendell draws 32120 a year (alone 32120)
- [x] Castles nobody opens draw nothing; open ones share the region's visitors, all together at most twice the best alone: 4 keeps built, unused: Ashendell still 32120 a year, 0 visits to them; all 5 open: 77516 a year together (best alone 40000, at most 77520), Ashendell now 12960
- [x] Too dear, nobody comes; left an open ruin, it draws fewer than as a museum: Ok("admission at Ashendell Castle is now £37.23"); a week at £37.23: 0 parties; Ok("Ashendell Castle reopened as an open ruin (admission £5): room for 71 at once, 1 post to fill; public works £8,000 (Creative: paid by the subsidy)"): open ruin 11102 a year, museum 32120
- [x] Saved with visitors looking round and reopened, the days that follow are the same: 24 parties looking round at 13:00; hash after 2 days cc627ef75fe88c13 / cc627ef75fe88c13
- [x] Two runs give the same visitors; every invariant holds; reopening undoes exactly: 6cdcb497553d8bce / 6cdcb497553d8bce; 0 violations; Ok("Undone: Ashendell Castle reopened as a museum (admission £12): room for 72 at once, 3 posts to fill")

## Ashendell Castle a week after its staff came

```
Open as a museum since Spring, year 2: admission £12; open now; room for 72 at once
Staff: Museum manager (Ada Marsh), Visitor assistant (Ben Marsh), Visitor assistant (Cal Marsh)
Looking round now: 4. Draws about 32,120 people a year at this admission
Since it opened: 746 visitors paid (375 parties came, 0 called off); £8,952 admission, £8,904 spent at the pub; £284.95 wages, £357 upkeep, £43,200 to fit out
Missed: 0 parties found it shut, 2 found it full, 0 could not drive there
Latest party 164: turned away: Ashendell Castle was full
```
