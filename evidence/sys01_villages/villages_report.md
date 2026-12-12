# Section 31: a second village (g2-two-villages v1)

Build: ec_headless 0.1.0 (6a71332, release, linux x86_64). Wall time: 74.20ms.

SYS-01 (organic conurbation): "founding a second settlement creates a historical SettlementID and optional local administration, not a separate square map"; G2: two settlements. Brookside in Management; Netherby founded 400 m north with its own parish council and built; Upcote founded to the west, looked after by Brookside's council. Run it: `cargo run --release -p ec_headless -- villages`.

## Checks: 10 of 10

- **PASS** Founding a village keeps the first one whole: Netherby founded 400 m north of Brookside's main street with its own parish council (VIL-0001); the village already there became Brookside (VIL-0000), keeping all 28 buildings, 21 roads, its households and its council's £3,000,000. A third village 85 m from Netherby's centre was refused: Nearby would be 78 m from the centre of Netherby: found a village at least 150 m away
- **PASS** New roads and homes belong to the village nearest them, and its council pays: Brookside's centre is the middle of its buildings (22 m, 10 m); Netherby's (180 m, 400 m). Of the 360 m link north from Brookside's spine, the 180 m nearer Brookside is Brookside's and Brookside's council paid £145,620 for it; the 180 m nearer Netherby and Netherby's street are Netherby's (380 m), paid by its council (£307,420) from the county's start-up grant (£3,000,000). All 16 buildings (26 homes) are Netherby's, and builders paid their levies (£297,440.64) to Netherby's council. Wrongly placed or paid: 0
- **PASS** A village never takes another's buildings: A cottage built 240 m west of Netherby's centre went to Netherby; Upcote was then founded 190 m from it (nearer than Netherby's centre), and the cottage stays Netherby's. Brookside's 28 buildings are all still Brookside's
- **PASS** Upcote, with no council of its own, is looked after by Brookside's: Upcote's street (190 m) and 26 homes are Upcote's; Brookside Parish Council paid £153,710 for the street
- **PASS** Newcomers settle in Netherby and pay their rent and council tax to its council: 27 of Netherby's 27 homes taken by households from the region (63 people), arriving through Brookside; 26 of Upcote's 26 homes. Since the founding, £6,582 of rent and council tax went to Netherby's council and £15,936 to Brookside's (Brookside's and Upcote's homes); payments to the wrong council: 0
- **PASS** The line between them stops nobody: Netherby shops and goes to school in Brookside: 27 Netherby households bought food at Brookside's shops (Netherby has none); 0 Netherby people work in Brookside and 18 children go to its school. The trips cross from one village to the other on the same roads
- **PASS** Each council keeps up its own roads: Over 2 paydays since the founding Netherby's council paid £34.20 road upkeep for its 570 m of road, and Brookside's £183.90 for Brookside's and Upcote's 3065 m
- **PASS** Two councils' books reconcile, and the villages add up to the whole: Netherby Parish Council £2,857,022.28 and Brookside Parish Council £3,013,982.74, each equal to its ledger; the three villages' people (219) are the map's (219), nobody counted twice; checks broken: 0
- **PASS** Saved and loaded with three villages, the map goes on the same: Saved three days before the end; loaded, both ran on to the same state hash (3078c0bb574481b0)
- **PASS** One village: nothing changes: Brookside with no village founded saves no region chunk, and every household pays the one parish council (every earlier report is unchanged against main)

## The villages

| Village | Council | Buildings | Homes | Households | People | Roads (m) | Council's account |
|---|---|---|---|---|---|---|---|
| Brookside | Brookside Parish Council | 28 | 40 | 40 | 102 | 2875 | £3,013,982.74 |
| Netherby | Netherby Parish Council | 17 | 27 | 27 | 63 | 570 | £2,857,022.28 |
| Upcote | Brookside Parish Council | 16 | 26 | 26 | 54 | 190 | £3,013,982.74 |

## The councils since Netherby was founded

| Council | Start-up grant | Rent | Council tax | Business rates | Grants | Levies | Wages | Road upkeep | Public works | Account now |
|---|---|---|---|---|---|---|---|---|---|---|
| Brookside Parish Council | £3,000,000 | £12,240 | £3,696 | £120 | £3,040 | £297,440.64 | £3,040 | £183.90 | £299,330 | £3,013,982.74 |
| Netherby Parish Council | £3,000,000 | £5,070 | £1,512 | £0 | £0 | £311,604.48 | £0 | £34.20 | £461,130 | £2,857,022.28 |

## Messages

- Netherby is founded, with its own parish council (county start-up grant £3,000,000): new buildings and roads nearer its centre than any other village's belong to it
- the first village is now called Brookside
- Upcote is founded, looked after by Brookside Parish Council: new buildings and roads nearer its centre than any other village's belong to it

State hash at the end: 3078c0bb574481b0
