# G3 review (13 December 2026)

The review pack for Kevin is a Claude Doc: "English Countryside: G3 review pack"
(https://claude.ai/artifact/EWnjAD56NaPCB9u7DFfuHH). This file keeps the same facts in the
repository. Answers: waiting.
Building carries on into G4 on the recommended answers.

G3's engineering is built: Sections 50 to 57 (PR #54 to PR #61). Every G3 test has a headless report
that passes in full. The gate is not declared passed: that is Kevin's call, and its exit evidence
needs fresh players to complete the high-street session (T-11), which needs people. The kit is
ready: `docs/playtest/T-11_G3_kit.md`.

## The gate row

PRD G3 "first playable": "Integrated construction and inspection, zoning, placement, nudge, curved
street/terrace, road/rail building, junction control editing and occupied redevelopment." Exit
evidence: "Fresh players complete the high-street session with the integrated tools and reopen the
same save. Construction, undo, intersection editing (T-30) and interrupted conversion pass their
acceptance tests."

| G3 item | Sections | Reports |
|---|---|---|
| Integrated construction and inspection | 50, 54, 56 | placement 10/10, redevelop 20/20, inspection 6/6 |
| Zoning | 51 | zoning 11/11 |
| Placement and nudge (with undo and redo) | 50 | placement 10/10 |
| Curved street and terrace | 51, 57 | zoning 11/11 (a curved Georgian crescent with its own addresses), t11g3 27/27 (a curved high street) |
| Road and rail building | 52 (rail since Section 35) | region 13/13, rail 16/16 |
| Junction control editing | 53 | junctions 15/15 |
| Occupied redevelopment | 54 | redevelop 20/20 |
| Damaged saves and migration | 55 | recovery 19/19 |
| Exit: fresh players complete the session and reopen the same save | 57 | t11g3 27/27 (the script's run); fresh players: waiting |
| Exit: construction, undo, intersection editing and interrupted conversion pass | 50, 53, 54 | placement, junctions, redevelop |

## The G3 tests

| Test | Reports | Status |
|---|---|---|
| T-01 | region 13/13 | Passes |
| T-02 | placement 10/10, zoning 11/11 | Passes |
| T-11 | t11g3 27/27 | Rehearsed in both presets with the G3 tools, save and reopen, and the switch through a preview; fresh players waiting (owed since G1) |
| T-14 | recovery 19/19 | Passes |
| T-23 | redevelop 20/20 | Passes |
| T-30 (G3 part) | junctions 15/15 | Passes, including a save in the middle of an amber |
| T-31 (G3 part) | junctions 15/15 | Passes |
| T-33 (G3 part: tracking) | register: 75 items, no problems | Tracking started: 2 built, 12 partial, 61 not started; all must pass by G6 |
| T-34 (G3 part: integrated UI) | inspection 6/6, wildlife 23/23 | Passes |
| T-32 | none | Held back, as agreed |

## What G4 asks

PRD G4 "vertical slice": "One beautiful English region view, curated assets, flowing water, rain,
castle restoration, street-level exploration." Exit: "Visual review at aerial and street level, Mac
performance, usability." Tests: T-03 (build a modular keep, restore a ruined castle), T-10 (a
restored, accessible landmark draws real visitors, spend and jobs), T-12 (review approved assets,
rain and river, a train ride and dusk at street and aerial level), plus the G4 parts of T-31, T-33
and T-34. Much of G4 is art, which is Wren's to make and Rowan's to review.

## Questions and recommendations

1. Treat G3's engineering as done and carry on into G4. The gate stays open for the fresh-player
   session: run the G3 kit once, one player per preset at least; it covers the G1 session too.
2. G4's art: build the simulation and engine side of G4 now (castle restoration, landmark visitors,
   water and rain in the view, street-level exploration, level of detail) with placeholder looks,
   and hold the visual review (T-12) for approved assets. Kevin to say whether Wren and Rowan are
   making G4's assets, or whether provisional procedural assets should stand in.
3. Mac performance for G4: measure on the reference Mac (M5) at the end of G4 through a Remote
   Control session on Kevin's Mac, which needs his approval once when it starts.
4. Switching who pays: keep the start-up grant once only and never repaid on switching back.
5. The session's money: keep the £3,000,000 grant; the high street costs the parish 2.4% of it, so
   test money pressure in longer sessions later rather than shrinking the grant for this one.
6. The launch register: work through the 61 items not started in gate order (G4, G5, G6) and report
   the register at each gate.
7. Reviews without Codex: carry on with a separate review before each merge.
8. T-32: keep holding it until Kevin says otherwise.

## Findings

- Stop signs leave as many tight gaps as Give Way at the test crossroads (88 against 80); only
  lights separate conflicting movements, and lights cost time (mean wait 4.3 s to 17.9 s at the
  crossroads).
- Undo keeps a copy of the world per step: 7 KB in a village, a few megabytes in a town of
  thousands, 30 steps at most; it works only while the game is paused.
- Rebuilding a damaged save from its journal re-simulates everything since the start; the journal is
  never trimmed. The autosave runs on the game's main thread, so a large town may hitch once a game
  day.
- A region can only be regenerated whole while nothing has been changed.
- Management's money does not bite in a 15-minute session, and the debt warning cannot be reached
  until councils can borrow (GP-039).
- Most launch items are not started (61 of 75): G2 and G3 built the Core systems they stand on.
