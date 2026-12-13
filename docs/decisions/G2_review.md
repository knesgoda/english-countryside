# G2 review (13 December 2026)

The review pack for Kevin is a Claude Doc: "English Countryside: G2 review pack"
(https://claude.ai/artifact/SJAg76e5X7Y8UoZrEWjWtd). This file keeps the same facts in the
repository. Answers: waiting. Building carries on into G3 on the recommended answers.

G2's simulation work is built: 49 sections merged (PR #1 to PR #52). Every G2 test except T-32 has
a headless report that passes in full. The gate is not declared passed: that is Kevin's call, and it
also waits for the first-session playtest with fresh players (T-11, open since G1).

## The gate row

PRD G2: "Two settlements, transit, trade, jobs, services, agriculture, weather, heritage,
automation, disruptions and collision/emergency response (T-31)." Exit evidence: "Ten-year soak,
scale and fidelity evidence, behavioral T-28, and successful blank start, shared service and
small-hamlet recovery fixtures (T-08/T-19)."

| G2 item | Sections | Reports |
|---|---|---|
| Two settlements | 31 | villages 10/10 |
| Transit | 7, 35, 46 | rail 16/16, transit 22/22 |
| Trade | 25, 40, 41 | regional 17/17, gateway 14/14, visitors 11/11 |
| Jobs | 6, 25 | regional 17/17 |
| Services | 13, 32-34, 45 | gp 22/22, shared 9/9, fire 10/10, medical 11/11, utilities 17/17 |
| Agriculture | 20, 21 | t09c 12/12, t09d 16/16 |
| Weather | 18, 19, 22, 29, 30 | t09 16/16, t09b 13/13, t09e 14/14, defences 13/13, winter 12/12 |
| Heritage | 26-28 | funerals 12/12, eras 13/13, condition 17/17 |
| Automation | 49 | delegation 14/14 |
| Disruptions | 16, 19, 33, 36, 40, 45 | t31g2c 10/10, t19 26/26 |
| Collision and emergency response | 10, 14-17 | t31 12/12, t31g2 23/23, t31g2b 14/14, t31g2d 8/8 |
| Ten-year soak | 37 | soak 19/19 |
| Scale and fidelity | 42, 44 | watch 8/8, scale 8/8 |
| Behavioural T-28 | 12, 37 | t28 37/37, soak 19/19 |
| Blank start, small-hamlet recovery | 36 | t19 26/26 |
| Shared service | 32-34 | shared, fire, medical |

## The G2 tests

| Test | Reports | Status |
|---|---|---|
| T-06 | rail 16/16 | Passes |
| T-07 | t07 14/14, acceptance 23/23, gateway 14/14 | Passes, with a note: covered across three reports, no single T-07 G2 report |
| T-08 | shared 9/9, fire 10/10, medical 11/11 | Passes |
| T-09 | t09 to t09e, defences 13/13, winter 12/12 | Passes |
| T-13 | packs 9/9 | Passes |
| T-15 | scale 8/8 | Passes, with a note: cloud container only (0.13 s a weekday at 1,000 people, 109 s at 10,000); Mac curves not yet run |
| T-16 | watch 8/8 | Passes |
| T-19 | t19 26/26 | Passes |
| T-22 | utilities 17/17, transit 22/22 | Passes |
| T-25 | gateway 14/14, visitors 11/11 | Passes |
| T-28 | t28 37/37, soak 19/19 | Passes |
| T-30 | t30 64/64 | Passes, with a note: the comparison across fidelity tiers waits for a second tier |
| T-31 | t31 12/12, t31g2 23/23, t31g2b 14/14, t31g2c 10/10, t31g2d 8/8 | Passes |
| T-32 | none | Held back, as agreed |
| T-34 | wildlife 23/23 | Passes |

## Questions and recommendations

1. Treat G2's engineering as done and carry on into G3, the gate left open for T-11 and T-32.
2. Delegate limits (O-05): keep £100,000 a decision and £500,000 a villager year.
3. School cost and seats (O-05): keep £8.81 a week a kept place, £22,897.55 a new place shared by
   places, each side's places its own.
4. Hamlet calibration (O-11): accept the measured values (cap 40 homes; first household at 08:01 on
   day 1; after a two-day closure the first crate 34 minutes after reopening, shelves back in 6 h).
5. T-32: keep holding it until Kevin says otherwise; when built, a private test only.
6. Traffic and collision defaults (O-12, O-13): keep the UK priorities and aspects and the AAA
   Foundation 2011 injury curves; review with junction editing in G3.
7. Reviews without Codex (out of credit): carry on with a separate review before each merge.
8. Fuller living costs (ONS household spending): add in the balance pass after the build, with the
   speed pass.

## Findings

- A weekday takes 109 s at 10,000 people in the cloud container, two thirds of it collision checks
  in the jam on the test town's one road out. The speed pass waits until the build is done.
- Test villages have one road out and streets with no loops, so one closure cuts everything beyond.
- Living costs are thin (rent, council tax, food, bills), so families on benefits rarely fall behind.
- Without a bus about 70% of the hamlet's adults cannot reach work; only newcomers bring cars.
- Saves grow about 1 MB per villager year, mostly the ledger.
