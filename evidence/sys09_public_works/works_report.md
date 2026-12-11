# Section 24: public works and the parish's budget (SYS-09, SYS-16; G1 decision 3)

- Fixture: s24-public-works v1: a new village built from the blank map (seed 0xEC0000240001) with the same commands three times (public works off, Management, Creative); the T-05 village for two weeks of ordinary parish income
- Build: ec_headless 0.1.0 (7315d10, release, linux x86_64)
- Wall time: 5.87ms
- Checks: 12 of 12 pass

Building costs money once the parish keeps a budget: the parish pays for its public works (roads, bridges, crossings, traffic lights, the school, the surgery and bus stops) from its own account, and a work it cannot afford is refused with the reason before anything is built. Homes, shops and other private buildings cost the parish nothing; their builders pay it an infrastructure levy. In Creative the same works are priced and paid by an explicit subsidy. Prices are 2024 to 2026 published UK figures (sources in `docs/sections/sys09_public_works.md`).

| Result | Check | Detail |
|---|---|---|
| PASS | Off by default (every older world): building costs nothing and nothing is recorded | 22 of 22 commands carried out, the bridge included; parish account £0, 0 works entries in the ledger, no works chunk in the save |
| PASS | Public works need the parish's accounts: refused in a village whose economy is off (the G0 fixture) | the village keeps no parish accounts (its economy is off) |
| PASS | Management: the county's start-up grant is paid once, into the parish account | £3,000,000 granted (public works: Management; the parish pays, or the work waits; county start-up grant £3,000,000; parish account £3,000,000); going to Creative and back to Management paid £0 more |
| PASS | Each road is priced by its length and kind, as the preview said | High Street 200.0 m at £809 a metre: £161,800 (preview £161,800); Church Lane 160.0 m at £809 a metre: £129,440 (preview £129,440); Back Lane 60.0 m at £364 a metre: £21,840 (preview £21,840); Footpath 56.6 m at £124 a metre: £7,014.43 (preview £7,014.43) |
| PASS | Public buildings are priced by their floor; homes and shops cost the parish nothing and their builders pay it the levy | school 384 m² £1,492,608, surgery 140 m² £523,600, bus stop £15,000; each cottage (144 m² over two floors) £14,163.84 levy, the shop with its flat £24,786.72 |
| PASS | Crossings and traffic lights are paid for when first fitted; setting them back and again costs nothing | zebra £59,000, back to unmarked £0, zebra again £0, signal crossing £125,000, lights £216,150, off £0, on again £0 |
| PASS | A work the parish cannot afford is refused whole with the reason, in the preview too; nothing is built and no money moves | the parish cannot afford it: Road 3, 49 m of street and 72 m of bridge costs £2,480,528.34 and the parish has £358,317.33 (Road, 49 m of street and 72 m of bridge: £2,480,528.34) |
| PASS | Management books reconcile: every payment is a tagged ledger entry; the parish account is grant plus levy less works | 10 public works entries £2,751,452.43, levy £109,769.76, grant £3,000,000, parish now £358,317.33; 0 broken invariants |
| PASS | Creative: the same works at the same prices, every one built, paid by an explicit subsidy | 23 commands built, the bridge included (£2,480,528.34); 11 subsidy entries £5,231,980.77 = public works £5,231,980.77; parish account £109,769.76 (the levy only) |
| PASS | The books close with the parish's on Friday: this week's works become last week's; the village panel shows them | last week £2,751,452.43 on works, £109,769.76 levy, £3,000,000 grant; 8 panel lines |
| PASS | Deterministic, and the same through a save half way (the works are saved in their own chunk) | 3fd79241f0ad0541 twice and through the save; £320,094.43 spent before the save |
| PASS | Turning public works on changes nothing in the parish's ordinary books (T-05 village, two weeks) | rent, council tax, rates, school wages and road upkeep identical week by week; surplus £682.04 a week |

## Management: the new village, command by command

| Command | Paid for works | Levy paid in | Parish after | Result | Message |
|---|---|---|---|---|---|
| Public works on | - | - | £3,000,000 | built | public works: Management; the parish pays, or the work waits; county start-up grant £3,000,000; parish account £3,000,000 |
| High Street | £161,800 | - | £2,838,200 | built | built Road 1: 200 m; public works £161,800 from the parish (parish now £2,838,200) |
| Church Lane | £129,440 | - | £2,708,760 | built | built Road 2: 160 m; public works £129,440 from the parish (parish now £2,708,760) |
| Back Lane | £21,840 | - | £2,686,920 | built | built Service lane 1: 60 m; public works £21,840 from the parish (parish now £2,686,920) |
| Footpath | £7,014.43 | - | £2,679,905.57 | built | built Footpath 1: 56 m; public works £7,014.43 from the parish (parish now £2,679,905.57) |
| Cottage | - | £14,163.84 | £2,694,069.41 | built | built Cottage 1; levy £14,163.84 paid to the parish by the builder (parish now £2,694,069.41) |
| Cottage | - | £14,163.84 | £2,708,233.25 | built | built Cottage 2; levy £14,163.84 paid to the parish by the builder (parish now £2,708,233.25) |
| Cottage | - | £14,163.84 | £2,722,397.09 | built | built Cottage 3; levy £14,163.84 paid to the parish by the builder (parish now £2,722,397.09) |
| Cottage | - | £14,163.84 | £2,736,560.93 | built | built Cottage 4; levy £14,163.84 paid to the parish by the builder (parish now £2,736,560.93) |
| Cottage | - | £14,163.84 | £2,750,724.77 | built | built Cottage 5; levy £14,163.84 paid to the parish by the builder (parish now £2,750,724.77) |
| Cottage | - | £14,163.84 | £2,764,888.61 | built | built Cottage 6; levy £14,163.84 paid to the parish by the builder (parish now £2,764,888.61) |
| Shop with a flat | - | £24,786.72 | £2,789,675.33 | built | built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £2,789,675.33) |
| Village school | £1,492,608 | - | £1,297,067.33 | built | built Village school 1; public works £1,492,608 from the parish (parish now £1,297,067.33) |
| Doctors' surgery | £523,600 | - | £773,467.33 | built | built Doctors' surgery 1; public works £523,600 from the parish (parish now £773,467.33) |
| Bus stop | £15,000 | - | £758,467.33 | built | built Bus stop 1; public works £15,000 from the parish (parish now £758,467.33) |
| Zebra on Church Lane | £59,000 | - | £699,467.33 | built | XNG-0001 at JCT-0000: zebra crossing; public works £59,000 from the parish (parish now £699,467.33) |
| Church Lane back to unmarked | - | - | £699,467.33 | built | XNG-0001 at JCT-0000: unmarked crossing |
| Zebra on Church Lane again | - | - | £699,467.33 | built | XNG-0001 at JCT-0000: zebra crossing |
| Signal crossing on the High Street | £125,000 | - | £574,467.33 | built | XNG-0002 at JCT-0000: signal-controlled crossing; public works £125,000 from the parish (parish now £574,467.33) |
| Traffic lights at the junction | £216,150 | - | £358,317.33 | built | traffic lights at JCT-0000; public works £216,150 from the parish (parish now £358,317.33) |
| Traffic lights off | - | - | £358,317.33 | built | traffic lights at JCT-0000 switched off; the signs apply |
| Traffic lights on again | - | - | £358,317.33 | built | traffic lights at JCT-0000 |
| Bridge over the High Street | - | - | £358,317.33 | refused | the parish cannot afford it: Road 3, 49 m of street and 72 m of bridge costs £2,480,528.34 and the parish has £358,317.33 |

## Creative: the same commands

| Command | Paid for works | Levy paid in | Parish after | Result | Message |
|---|---|---|---|---|---|
| Public works on | - | - | £0 | built | public works: Creative; priced and paid by the Creative subsidy; parish account £0 |
| High Street | £161,800 | - | £0 | built | built Road 1: 200 m; public works £161,800 (Creative: paid by the subsidy) |
| Church Lane | £129,440 | - | £0 | built | built Road 2: 160 m; public works £129,440 (Creative: paid by the subsidy) |
| Back Lane | £21,840 | - | £0 | built | built Service lane 1: 60 m; public works £21,840 (Creative: paid by the subsidy) |
| Footpath | £7,014.43 | - | £0 | built | built Footpath 1: 56 m; public works £7,014.43 (Creative: paid by the subsidy) |
| Cottage | - | £14,163.84 | £14,163.84 | built | built Cottage 1; levy £14,163.84 paid to the parish by the builder (parish now £14,163.84) |
| Cottage | - | £14,163.84 | £28,327.68 | built | built Cottage 2; levy £14,163.84 paid to the parish by the builder (parish now £28,327.68) |
| Cottage | - | £14,163.84 | £42,491.52 | built | built Cottage 3; levy £14,163.84 paid to the parish by the builder (parish now £42,491.52) |
| Cottage | - | £14,163.84 | £56,655.36 | built | built Cottage 4; levy £14,163.84 paid to the parish by the builder (parish now £56,655.36) |
| Cottage | - | £14,163.84 | £70,819.20 | built | built Cottage 5; levy £14,163.84 paid to the parish by the builder (parish now £70,819.20) |
| Cottage | - | £14,163.84 | £84,983.04 | built | built Cottage 6; levy £14,163.84 paid to the parish by the builder (parish now £84,983.04) |
| Shop with a flat | - | £24,786.72 | £109,769.76 | built | built Village shop 1; warning: goods-in has no cart way within 25 m: deliveries cannot reach it yet; levy £24,786.72 paid to the parish by the builder (parish now £109,769.76) |
| Village school | £1,492,608 | - | £109,769.76 | built | built Village school 1; public works £1,492,608 (Creative: paid by the subsidy) |
| Doctors' surgery | £523,600 | - | £109,769.76 | built | built Doctors' surgery 1; public works £523,600 (Creative: paid by the subsidy) |
| Bus stop | £15,000 | - | £109,769.76 | built | built Bus stop 1; public works £15,000 (Creative: paid by the subsidy) |
| Zebra on Church Lane | £59,000 | - | £109,769.76 | built | XNG-0001 at JCT-0000: zebra crossing; public works £59,000 (Creative: paid by the subsidy) |
| Church Lane back to unmarked | - | - | £109,769.76 | built | XNG-0001 at JCT-0000: unmarked crossing |
| Zebra on Church Lane again | - | - | £109,769.76 | built | XNG-0001 at JCT-0000: zebra crossing |
| Signal crossing on the High Street | £125,000 | - | £109,769.76 | built | XNG-0002 at JCT-0000: signal-controlled crossing; public works £125,000 (Creative: paid by the subsidy) |
| Traffic lights at the junction | £216,150 | - | £109,769.76 | built | traffic lights at JCT-0000; public works £216,150 (Creative: paid by the subsidy) |
| Traffic lights off | - | - | £109,769.76 | built | traffic lights at JCT-0000 switched off; the signs apply |
| Traffic lights on again | - | - | £109,769.76 | built | traffic lights at JCT-0000 |
| Bridge over the High Street | £2,480,528.34 | - | £109,769.76 | built | built Road 3: 121 m, on a bridge over Road 1; public works £2,480,528.34 (Creative: paid by the subsidy) |

## Money

| What | Amount |
|---|---|
| Management: county start-up grant | £3,000,000 |
| Management: levy from 6 cottages and a shop with a flat | £109,769.76 |
| Management: public works paid by the parish (10 jobs) | £2,751,452.43 |
| Management: parish account at the end | £358,317.33 |
| Creative: public works, all paid by the subsidy | £5,231,980.77 |
| Creative: parish account at the end (the levy) | £109,769.76 |
| T-05 village (5 households): the parish's own surplus a week | £682.04 |
| ... a year (52 weeks; the village's year is 28 days, its weeks real weeks) | £35,466.08 |
| ... years of surplus to pay for a school (£1,492,608) | 42.1 |

## The T-05 parish's own books, week by week (Management, no grant)

| Week | In (rent, council tax, rates, education grant) | Out (school wages, road upkeep) | Surplus | Parish account |
|---|---|---|---|---|
| 1 | £1,470 | £787.96 | £682.04 | £682.04 |
| 2 | £1,470 | £787.96 | £682.04 | £1,364.08 |

## The village panel after Friday's payday (Management)

- Parish account: £358,303.05
- Last week in: rent £0, council tax £0, business rates £0, education grant £0
- Last week out: school wages £0, road upkeep £14.28
- Public works (Management): this week £0, last week £2,751,452.43, in all £2,751,452.43 on 10 job(s)
- Infrastructure levy from new homes and shops: this week £0, in all £109,769.76
- County start-up grant: £3,000,000
- Last job: traffic lights at the junction of Road 1 and Road 2 for £216,150
- The parish can afford about 442 m of street now

## Limits

- Building is still instant: no builders, materials or time on site yet (SYS-16 Management: "initially simplified time" is a later section).
- No debt: a parish that cannot pay waits; borrowing (GP-039) and county grants for chosen projects (GP-040) come later.
- Rent still goes to the parish for homes it did not pay for (who owns a home is not modelled yet); the levy is all the parish's, as if it were the whole district council.
- Removing a road refunds nothing and costs nothing; signs, turn bans, signal plans, brooks and fields are free.
- The bridge deck price is provisional (derived from a 2017 cost plan); the start-up grant is a game figure. Both are G2 balance questions.
