# G4 review (14 December 2026)

The review pack for Kevin is a Claude Doc: "English Countryside: G4 review pack"
(https://claude.ai/artifact/G88f988DVdoeKxWYFzubvb). This file keeps the same facts in the repository. Answers: waiting. Building
carries on into G5 on the recommended answers.

G4's engineering is built: Sections 58 to 65 (PR #62 to PR #69). Every G4 test has a headless
report that passes in full. The gate is not declared passed: that is Kevin's call, and two of
its three exit checks need things that are not code: the visual review needs approved production
art (T-12), and usability needs fresh players. The third, Mac performance, needs one run on the
reference Mac.

## The gate row

PRD G4 "vertical slice": "One beautiful English region view, curated assets, flowing water, rain,
castle restoration, street-level exploration." Exit evidence: "Visual review at aerial and street
level, Mac performance, usability."

| G4 item | Sections | Reports |
|---|---|---|
| One English region view | 52, 62 | region 13/13; review 11/11 (the T-12 scene, 12 shots, 24 pictures at aerial and street level) |
| Curated assets | 62 | The asset register lists 14 assets, all placeholders; no production art yet |
| Flowing water and rain | 60 | wet 7/7 (wet streets that dry, puddles, rain rings on water, the brook's flow drawn at its real speed) |
| Castle restoration | 58, 59 | castles 13/13, landmarks 14/14 |
| Street-level exploration | 61 | street view (game tests): walk at eye height, ride a train or bus from a window seat |
| Exit: visual review at aerial and street level | 62 | The kit runs (24 pictures and a manifest); the review itself waits for approved art |
| Exit: Mac performance | none yet | Not measured on the reference Mac in G4 |
| Exit: usability | none yet | Fresh players still owed (since G1) |

## The G4 tests

| Test | Reports | Status |
|---|---|---|
| T-03 | castles 13/13 | Passes: a modular keep built piece by piece, a ruined castle restored in phases, its old stone kept, bad pieces refused with a reason |
| T-10 | landmarks 14/14 | Passes: a restored, reachable castle draws real visitor parties who pay at the door and spend at the pub; a shut or unreachable one draws nobody |
| T-12 | review 11/11 | Kit ready (scene, shots, asset register, readiness); cannot pass until production art is approved |
| T-31 (G4 part) | t31g4 19/19 | Passes: collision scenes shown without injury, checked against the case record every second |
| T-33 (G4 part) | t33g4 13/13; register: 75 items, no problems | Passes: everything G3 and G4 built, played together and lived in for 14 days; register 59 not started, 14 partial, 2 built |
| T-34 (G4 part) | t34g4 14/14 | Passes: named wild animals shown at every distance with their names |
| T-32 | none | Held back, as agreed |

Suite: 797 simulation tests, 140 game tests. Each section had an independent review before merging
(eight reviews, 57 findings, all fixed or answered).

## What the integrated run found

Playing everything together for two weeks (Section 65) found three real defects that no single
section's tests had: a toddler at home held up the school run; a water main dug up on a school
afternoon left 59 children at school overnight; and a child treated at a collision scene walked
on alone. All three are fixed with tests. The review of those fixes found eight more problems in
the new child-care rules, nearly all fixed.

## Known looks that wait for art (from the T-12 kit)

Dusk goes near black half an hour after sunset (no street lamps or lit windows yet); the brook is
hard to read at eye height; each building has one material. These are placeholder-art limits, not
simulation ones.

## What G5 asks

PRD G5 "internal MVP": "Modern starter map and sandbox modes using the same simulation with Core
gameplay breadth." Exit: "All acceptance criteria assigned through G5 pass, including
representative Mac benchmarks and player tests. No critical defects." Tests at G5: T-15 (Mac
budgets at 100, 1,000 and 10,000 residents), T-18 (accessibility), T-20 (stress), T-21 (two
settlements grow until they touch), T-24 (masterplan, green belt, phased construction), T-26 (a
market or fête with real people), and the G5 parts of T-30 and T-31. T-32 has a G5 part and stays
held.

## Questions and recommendations

1. Treat G4's engineering as done and carry on into G5. The gate stays open for the three exit
   checks below.
2. Art (asked at G3, not yet answered): is anyone making the production art (the Cotswold cottage,
   the curved row, the bridge)? Recommendation: keep building with placeholders and run the T-12
   visual review when approved art arrives. Procedural stand-ins could make the view nicer, but
   T-12 asks for approved production assets, so they cannot pass it.
3. Mac performance: measure on your Mac once, at the start of G5, through a Remote Control session
   (you approve it once; it builds and runs the benchmarks, then stops). G5's T-15 needs the same
   numbers at 100, 1,000 and 10,000 residents, so one run serves both gates. Per your earlier call,
   measure now and speed things up after.
4. Usability and player tests: hold fresh-player sessions until the G5 internal MVP, then run one
   session that covers G1, G3, G4 and G5 together. You said you would playtest when everything is
   done; this fits that.
5. Children whose grown-ups are all in hospital: today "others" look after them (a placeholder in
   the care rules). Recommendation: model a real carer in G5 (a relative first, then the council's
   children's services), since G5 asks for Core breadth.
6. G5 order: the G5 tests first (T-21, T-24, T-26, the G5 parts of T-30 and T-31, T-18, T-20, then
   T-15 on your Mac), then launch register items in workstream order, starting with the L1 tools.
7. Reviews without Codex: carry on with a separate review before each merge.
8. T-32: keep holding it until you say otherwise.
