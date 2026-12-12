# G1 decisions (11 December 2026)

Kevin's answer to the 13 questions in the G1 review pack: "For the G1 let's follow all your recs."
Each recommendation is now the decision. The G1 gate itself is still open: it needs the T-11
playtest with people who have never seen the game, and Kevin's call that it passes.

| # | Area | Decision | Lands in |
|---|---|---|---|
| 1 | Economy | Prices stay in 2026 pounds until eras exist, then scale by era. | Section 27 (`docs/sections/sys15_eras.md`) |
| 2 | Economy | The state support floor stays the default (nobody starves); harsher hardship comes later as an optional rule. | Later rules options |
| 3 | Economy | Building costs money from G2, once the parish has a budget: public works are paid by the parish; Creative stays free. | Section 24 (`docs/sections/sys09_public_works.md`) |
| 4 | Lifecycle | Growth of about 2% a year and the young adults leaving stay provisional, tuned after real players have watched a village age. | After playtests |
| 5 | Lifecycle | Households arrive on their own at G2 once the region has housing demand; couples separating comes later. | Section 25 (`docs/sections/sys09_regional_economy.md`) |
| 6 | Lifecycle | Funerals and a churchyard come with heritage, when the church is built. | Section 26 (`docs/sections/sys14_funerals.md`) |
| 7 | Transport | Arrivals get a spread of savings, some with a car already, when the regional economy lands. | Section 25 (`docs/sections/sys09_regional_economy.md`) |
| 8 | Transport | People on foot re-plan to the nearest crossing after about 60 s of waiting at the kerb. | Section 23 (`docs/sections/sys27_walk_round.md`) |
| 9 | Jobs | Villagers looking for work stay a visible pressure; revisited with regional jobs. | Section 25 (`docs/sections/sys09_regional_economy.md`) |
| 10 | Playtest | Creative's "adjust" stays turn and preview only (no moving a placed building) for G1; a remove-building tool comes sooner if a playtester gets stuck. | G3 editing tools, or sooner on playtest evidence |
| 11 | Playtest | Sessions start at 30x with the road tool in hand; tuned from the first players' records. | After playtests |
| 12 | Platform | An ADR records Rust on Bevy until the renderer trial ends; the PRD text is updated then. | `docs/decisions/ADR-0001-engine.md` |
| 13 | Fixtures | The G0 village is fixture v2 (hash c0ff95a6546aab60); the old hash 9dbdd319df11ba21 stays in the history. | Done |

Order of the build from here (G2): people on foot re-plan to a crossing (8); the parish budget and
building costs (3); the regional economy, with households arriving on their own, a spread of
savings and cars, and regional jobs (5, 7, 9); heritage, with the church, funerals and the
churchyard, and eras with prices scaled by era (1, 6). Flood defences and weather on the roads fit
between them.
