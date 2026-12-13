# Section 49: delegates who run a council within limits you set (SYS-16)

Source: SYS-16 "Modes and automation" (G2): "Delegation: player can assign delegates to sectors,
districts or projects. Delegates act within assigned powers, spending limits, approval rules,
priorities and transparency requirements." Under **Authority in Management mode**: "The player
directs a region-level authority … can assign delegates to districts, regions or projects. Each
delegate acts within explicit powers, spending limits and approval rules, and every automated
action reports its reason and budget impact." Its acceptance test: "Test authority and conflict
using the shared school case. Assigning, changing or removing delegation powers shows the affected
budgets, policies and pending decisions before commit." T-23 (G3) adds that "an unauthorized
delegate receives a clear reason and leaves the project and ledger intact". O-05 asks to "confirm
default delegate spending and approval limits".

Status: merged (PR #52, 48d61a2, 13 December 2026). Codex was out of credit, so an independent review ran instead: 8
findings, each reproduced by a failing test (one by design, below) and fixed. Evidence: `evidence/sys16_delegation/delegation_report.md` (14 of 14) and
`village_panel.png`. Tests: `crates/sim/tests/delegation.rs` (21), three unit tests in
`crates/sim/src/delegation.rs`, and the game's `delegation_tests` (3). Run it:
`cargo run --release -p ec_headless -- delegation`.

## Design

The player is the region's authority and has run every council directly so far. A council (a
village's, or one looked after by another's) can now be handed to a **delegate**. Three journaled
commands:

- **`SetDelegate { village, on, assignment }`** (tag `delegate`; F3 in the game). Hands the
  village's council to a delegate under its own assignment, or under the region's defaults when
  `assignment` is empty; `on: false` takes it back, and any request from its delegate still waiting
  lapses. It needs parish accounts (the economy on). Nothing is delegated in any world made before
  this section, and no `delegation` chunk is saved until something is: older worlds are unchanged.
- **`SetDelegateDefaults { assignment }`** (tag `delegatedefaults`). The region's defaults.
- **`DecideDelegateRequest { request, approve }`** (tag `delegaterequest`; Shift+F3 approves the
  oldest request, Ctrl+F3 declines it).

An **assignment** has powers, a limit for one decision and a budget for a villager year. The
powers are the decisions a council takes in the game so far:

- **School places**: proposing more places at its own school when its own or a partner's children
  are waiting (a class of 30 at a time, the partner's share sized to its waiting children), and
  answering a partner's proposal (agree if its children are waiting or its kept places are full;
  otherwise decline). It does not propose again at a school where its partner declined within the
  villager year.
- **Council homes**: buying the cheapest empty home that fits a household it has placed in
  temporary accommodation, when no council home fits (net of the Homes England grant), one a
  meeting.
- **The prevention service**: starting it when a household in its area faces losing its home. It
  costs the officer (£144.47 a week) to the end of the villager year, which goes through the
  limits like anything else; the fund's payments are the service's own, case by case.

The delegates **meet each payday**, after the books close, and only in Management (in Creative the
subsidy pays and there is nothing to delegate). For each thing its delegate would do, a council's
delegate checks, in this order:

1. **Its area**: a school run by another council is not its to expand, whatever its powers.
2. **Its powers.**
3. **Your own decisions**: when you set a council's prevention service yourself, its delegate
   leaves the service to you for a villager year from that day, whether you did it before or after
   handing the council over (read from the journal of your own commands).
4. **Its council's money**: never more than the council has.
5. **Its limit for one decision**: over it, the delegate **asks you** (a request, shown on the
   village panel), and does nothing until you answer. Approving runs the decision on your
   authority (it does not count against the delegate's budget); declining a request to agree to
   places is the council's answer, so the expansion is declined; declining anything else means it
   will not ask again for a villager year. A request no longer needed lapses at the next meeting.
6. **Its budget for the villager year**.

Otherwise it **acts**, through the same checks as your own commands. A proposal that waits for the
partner council has paid nothing, so it counts against the delegate's budget only once built.
Proposals are made before answers at each meeting, so a delegated partner answers at the same
meeting whichever council's turn comes first. A request is about one thing (a school's places, an
expansion, council homes, the prevention service): while it waits it is brought up to date as the
waiting list or the price changes, under the same number, and a request declined is not asked
again for a villager year even if the numbers change. Every decision is logged with
its reason and what it paid ("Netherby Parish Council's delegate decided: … (10 of its children are
waiting for a place)"). A refusal is said once a villager year for each decision, with the reason, and leaves the
ledger, the proposal and the council's money exactly as they were ("… did not agree to 30 more
places …: school places is not one of its powers (it has council homes and the prevention
service). Nothing was paid or changed"). Rent rules and council tax stay with you.

**Preview.** Before F3 hands a council over or takes it back, it shows who runs it now and would
run it, its limits, its budget (money in hand, last week in and out, what its delegate has spent),
the policies that stay yours, the requests that would lapse, and what it would do at its next
meeting: act, ask you, or not act and why. F3 again commits.

Delegate actions run inside the payday, not from the journal, so a replay reproduces them exactly.

## Sources

| What | Source |
|---|---|
| A council may arrange for its functions to be discharged by a committee, sub-committee or an officer | Local Government Act 1972, s.101(1) |
| A parish council holds an annual meeting and at least three others a year | Local Government Act 1972, Sch. 12 paras 7 and 8 |
| Spending within delegated budgets; larger items need the council's approval | NALC Model Financial Regulations (2025): officers spend "within their delegated budgets", with a council decision above a set sum |
| Section 32's shared school, expansions and kept places | `docs/sections/sys11_shared_school.md` |
| Council homes, grants, temporary accommodation and the prevention service | `docs/sections/gp044_tenure.md`, `docs/sections/gp044_housing2.md` |

## Design calls

- **Default limits (O-05)**: £100,000 for one decision and £500,000 a villager year, every power.
  A parish's own officer would have far less; these are a region's delegate's, scaled to a
  school's 30 places (£687,000, a partner's share around £137,000) so that a share asks you and a
  home bought with its grant (around £117,000) asks you too. Both can be changed for the region or
  for each council.
- Meetings are weekly at payday rather than four a year: a villager year is 28 days.
- Three powers, the council decisions the game has. Policy (rents, council tax) stays with you.
- Your own decision on prevention holds its delegate off for a villager year.
- The prevention service is costed at its officer to the end of the villager year.
- Declining a request to agree to places declines the expansion.

## Results

`ec_headless delegation`, 14 of 14, in the shared-school world of Section 32 (Brookside's school
with six places kept for Netherby and ten of Netherby's children waiting) and the Section 39
village.

| Story | What happened |
|---|---|
| Under the defaults | Brookside proposes 30 places (6 for Netherby, its share £137,385.30); Netherby's delegate asks you, as the preview said; nothing is paid while it waits; you approve and the school has 150 places |
| You decline | Netherby's council declines: still 120 places, the same 10 children waiting, the agreement goes on; its delegate does not ask again |
| Raised defaults (£250,000) | it agrees at the meeting on its own and Netherby pays its share; with its own £50,000 limit it asks instead |
| No need | with 40 kept places and 24 free, it declines |
| No power | it says why; the ledger, balances, proposal and places equal a twin world with no delegate |
| Outside its area | it cannot propose places at Brookside's school, and says so once |
| Over its budget | £137,385.30 is more than the £100,000 left: not done |
| Both councils delegated | Brookside's delegate proposes 30 places, 10 for Netherby; Netherby's agrees at the same meeting; all ten children have places within a week |
| Council homes | a family in temporary accommodation and no council home fits: the delegate asks to buy the empty house next door (£117,371 after the £130,000 grant); you approve; they move in |
| Prevention | a family is served notice: the delegate starts the service; you close it; at the next meeting it leaves it to you until day 41 |

Also: Creative worlds hold no meetings; a world saved with a request waiting reloads to the same
hash and runs the same nine days on; taking the council back lapses the request.

**Honest notes for Kevin.**

1. The delegates take only the decisions the game has a council take today: school places, council
   homes and the prevention service. As councils get more to do (G3's projects, T-23), each becomes
   another power.
2. The default limits are my call for O-05; they are set so a new school class asks you.

## Limits

- No delegates for districts, sectors or projects yet (districts in G3); one delegate per council.
- No priorities between powers, and a delegate never raises money (council tax, borrowing).
- Delegates do not stop public works the player started, and do not repair or maintain.
- A request waits until you answer it, or until it is no longer needed.
