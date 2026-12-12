# Section 32: a shared school (g2-shared-school v1)

Build: ec_headless 0.1.0 (218bcbc, release, linux x86_64). Wall time: 85.42ms.

T-08 (G2): "When one town declines a school expansion, seats, waiting list, approvals and charges follow the existing agreement and reconcile across both ledgers." SYS-11: shared services "record participating authorities, agreed costs and seat or dispatch allocation rules". Brookside in Management; Netherby founded with its own council; Brookside's school keeps six places for Netherby; then 30 more places are proposed, six for Netherby, and Netherby declines or agrees. Run it: `cargo run --release -p ec_headless -- shared`.

## Checks: 9 of 9

- **PASS** Two councils agree to share Brookside's school: Village school 1 keeps 6 of its 120 places for Netherby's children; Netherby Parish Council pays Brookside Parish Council £8.81 a place a week (£52.86 a week). A place costs £22,897.55 to build (£22,270 in June 2025, in 2026 money); over a 50-year structure that is £8.81 a place a week. Refused: an agreement with Brookside's own council (Village school 1 is already Brookside Parish Council's own school: an agreement is between two councils); keeping 121 places (Village school 1 can keep between 1 and 120 of its places for another council)
- **PASS** Netherby's children fill its kept places and the rest wait in line: 16 school-age children in Netherby's 26 households: 6 have the 6 places kept for them (Daisy Daubeney, Arthur Daubeney, Jack Abbott, Neville Bellamy, Harold Bellamy, Frank Bellamy); 10 wait in the order they asked, each told why ("waiting for a school place at Village school 1"). Brookside's 26 children all have places (114 of the school's 120 for Brookside's council). The waiting children's days are planned without school: they stay at home
- **PASS** Netherby's council pays Brookside's for its kept places every week: 2 paydays since the agreement (day 2): £105.72 paid, £52.86 a week (6 places at £8.81); in Netherby's ledger as money out and Brookside's as money in
- **PASS** The proposal shows who must agree and what each council pays: Brookside Parish Council proposes Village school 1: 30 more places (6 for Netherby Parish Council) for £686,926.50: its share £549,541.20, Netherby Parish Council's £137,385.30; waiting for Netherby Parish Council to agree. Brookside's council proposed it and so agrees; Netherby's must agree too, as it pays for its 6 of the 30 places (£137,385.30 of £686,926.50). A second proposal while this one waits is refused (an expansion of Village school 1 is already waiting for an answer), and so is giving Netherby more places than are being built (31 of 30 new places cannot go to Netherby Parish Council)
- **PASS** Netherby declines: nothing built or paid, the list and the agreement go on: Netherby Parish Council declines 30 more places at Village school 1: nothing is built or paid; Village school 1 keeps its 120 places and its waiting list (10), and the agreement goes on as before. 8 days on: 120 places, 6 kept for Netherby, the same 10 children waiting in the same order; Netherby went on paying £52.86 a week (£52.86 over 1 payday(s)); neither council paid for the expansion. Answering again is refused (the expansion of Village school 1 has already been decided)
- **PASS** Netherby agrees: both pay their share, the next in line get places: Netherby Parish Council agrees: 30 more places at Village school 1; public works £549,541.20 from Brookside Parish Council (now £2,314,512.02); public works £137,385.30 from Netherby Parish Council (now £2,858,822.82); Village school 1 now has 150 places and 3 teachers' posts. Brookside's council paid £549,541.20 and Netherby's £137,385.30; 150 places, 12 kept for Netherby. The first 6 on the list got places at their next morning's planning (Arthur Kemble, Ralph Kemble, Stanley Kittow, Winifred Marlow, Stanley Marlow, Amos Bellamy); the other 4 still wait, in the same order. A third teacher's post (3 of 3 filled). Netherby now pays £105.72 a week (£105.72 over 1 payday(s))
- **PASS** Both councils' books reconcile on both sides: Declined: Brookside's council £2,868,889.83, Netherby's £2,999,301.86; agreed: Brookside's £2,319,401.49, Netherby's £2,861,863.70; each equal to its ledger, every check passing
- **PASS** Saved halfway with an agreement, a list and an expansion, the village goes on the same: Saved on day 21, loaded, both ran on to the same state hash (0fc20430ee366a15)
- **PASS** With no agreement, nothing changes: A village with no agreement or expansion saves no shared chunk; its children take the nearest school with room as before (every earlier report is unchanged against main)

## The waiting list before the answer

1. Arthur Kemble (waiting since day 2, 02:28)
2. Ralph Kemble (waiting since day 2, 02:28)
3. Stanley Kittow (waiting since day 2, 02:48)
4. Winifred Marlow (waiting since day 2, 05:07)
5. Stanley Marlow (waiting since day 2, 05:07)
6. Amos Bellamy (waiting since day 2, 06:28)
7. Olive Bramley (waiting since day 2, 06:48)
8. Imogen Bramley (waiting since day 2, 06:48)
9. Lily Bellamy (waiting since day 4, 04:34)
10. Ada Ellery (waiting since day 14, 04:23)

## The two answers, eight days on

| | Places | Kept for Netherby | Netherby pupils | Waiting | Teachers' posts (filled) | Netherby pays a week | Brookside's council paid | Netherby's council paid | Brookside's account | Netherby's account |
|---|---|---|---|---|---|---|---|---|---|---|
| Netherby declines | 120 | 6 | 6 | 10 | 2 (2) | £52.86 | £0 | £0 | £2,868,889.83 | £2,999,301.86 |
| Netherby agrees | 150 | 12 | 12 | 4 | 3 (3) | £105.72 | £549,541.20 | £137,385.30 | £2,319,401.49 | £2,861,863.70 |

## Messages

- Netherby is founded, with its own parish council (county start-up grant £3,000,000): new buildings and roads nearer its centre than any other village's belong to it
- the first village is now called Brookside
- Village school 1 keeps 6 of its 120 places for Netherby's children; Netherby Parish Council pays Brookside Parish Council £8.81 a place a week (£52.86 a week)
- Brookside Parish Council proposes Village school 1: 30 more places (6 for Netherby Parish Council) for £686,926.50: its share £549,541.20, Netherby Parish Council's £137,385.30; waiting for Netherby Parish Council to agree
- Netherby Parish Council declines 30 more places at Village school 1: nothing is built or paid; Village school 1 keeps its 120 places and its waiting list (10), and the agreement goes on as before
- Netherby Parish Council agrees: 30 more places at Village school 1; public works £549,541.20 from Brookside Parish Council (now £2,314,512.02); public works £137,385.30 from Netherby Parish Council (now £2,858,822.82); Village school 1 now has 150 places and 3 teachers' posts

State hash at the end (agreed): 0fc20430ee366a15
