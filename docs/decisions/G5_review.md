# G5 review (19 December 2026)

The review pack for Kevin is a Claude Doc: "English Countryside: G5 review pack"
(https://claude.ai/artifact/LC9JwLoMtraGezsPUGGReb). This file keeps
the same facts in the repository. Answers: waiting. Building carries on on the recommended answers.

G5's engineering is built: Sections 66 to 100 (PR #71 to PR #108). Every G5 test has a headless
report that passes in full, and the L1 launch tools are built (18 of 21 rows built, 3 partial).
The gate is not declared passed: that is Kevin's call. Of its exit checks, the Mac benchmarks are
half done (10,000 residents runs over four budgets, and the big-town frame test is still owed),
the player tests need fresh players, and nothing found so far is a critical defect.

## The gate row

PRD G5 "internal MVP": "Modern starter map and sandbox modes using the same simulation with Core
gameplay breadth." Exit: "All acceptance criteria assigned through G5 pass, including
representative Mac benchmarks and player tests. No critical defects."

| G5 item | Sections | Evidence |
|---|---|---|
| Modern starter map | 42, 52, 66, 73 | Seeded regions (regiongen), two settlements that grow until they touch, terrain heightfield under water |
| Sandbox and management modes, same simulation | earlier gates, 92, 93 | Creative and Management on one sim (`--playtest creative|management`); unlocks (immediate or by population) and build speeds (realistic, accelerated, instant) |
| Core gameplay breadth | 66 to 100 | Masterplans, markets and fêtes, junction editing, the L1 tools (freedom mode, road designer, props, painting, modules, works, replace, demolition, photos, routes, stats), a real carer |
| Exit: all G5 tests pass | 66 to 72 | See the table below |
| Exit: representative Mac benchmarks | T-15 runs, 17 and 18 Dec | 100, 1,000 and 3,000 people within every budget; 10,000 over four; frames on the fixture view well within budget; big-town frames still owed |
| Exit: player tests | none yet | Fresh players still owed (since G1) |
| Exit: no critical defects | all | None open that we know of; Codex findings on old PRs still to recheck (listed below) |

## The G5 tests

| Test | Reports | Status |
|---|---|---|
| T-15 | Mac sim run (scale 8/8), Mac frame run | Partly: within budget up to 3,000 people; 10,000 over four budgets (worst 1x second 423 ms, 35 sim minutes a second against 60, P95 busy second 2.6 ms against 1 ms); fixture frames p50 2.5 ms, p99 under 16.7 ms |
| T-18 | qa 10/10 (in the real game, keys only) | Passes: settings kept, keys moved, captions, high contrast, reduced motion |
| T-20 | t20g5 10/10 at 1k, 3k and 10k | Passes its checks; at 10,000 six budgets are over in the container, the same as T-15 |
| T-21 | conurbation 14/14 | Passes |
| T-24 | masterplan 14/14 | Passes |
| T-26 | market 15/15 | Passes |
| T-30 (G5 part) | t30g5 13/13 | Passes |
| T-31 (G5 part) | t31g5 14/14 | Passes |
| T-32 | none | Held back, as agreed |

Suite: 1,034 simulation tests, 252 game tests. Each section had a separate review before merging,
and every finding was fixed or answered before the merge.

## Launch register

75 items: 21 built, 13 partial, 41 not started. L1 (the tools): 18 built, 3 partial: GP-001
freedom mode, GP-009 modules (police and hospital sites wait for G6 services, Kevin's call on 18
Dec) and GP-094 demolition (everything comes down except farmyards and landmarks). L2 to L4 are
the G6 and G7 work.

## G4 recommendation 5: a real carer (Section 100)

Children whose grown-ups are all in hospital now go to a relative in the villages who has room, or
children's services send a foster carer to stay at home with them. The stay ends when a parent is
home; if nobody comes back, the usual guardian rules take over.

## Still owed from earlier gates

- Approved production art (T-12): asked at G3 and G4, not answered.
- Fresh players: owed since G1.
- Codex findings on merged PRs (#62, #63, #64, #65, #67, #72) to recheck.

## Questions and recommendations

1. Treat G5's engineering as done and carry on to G6, after demolishing farmyards and landmarks
   (the last of GP-094). The gate stays open for the checks below.
2. 10,000 residents is too slow on the Mac. You said build everything first and speed up after.
   Recommendation: keep that, but do the speed pass (the contact sweep and walking take 94% of the
   time at 10,000) before any player session, because players will feel it in a big town.
3. Mac frame test on a big town: one 30-minute window with the Dell unplugged.
4. Player tests: the G4 plan was one session at the G5 internal MVP. Recommendation: you play a
   Creative game for 30 minutes now, and two or three fresh players after the speed pass.
5. Art: keep building with placeholders; the T-12 visual review runs when approved art arrives.
6. G6 order: police and hospital services first (they finish GP-009), then the L2 items in
   register order, then G7.
7. T-32: keep holding it until you say otherwise.
