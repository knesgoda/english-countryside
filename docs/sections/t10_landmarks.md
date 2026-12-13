# Section 59: a restored castle reopens and draws real visitors (G4, T-10)

Source: T-10 (SYS-14, G4): "Restored accessible landmark attracts actual visitors/spend/jobs;
inaccessible or multiple unused landmarks do not grant free economic benefit." SYS-14 steps 4
and 5: reopen as a museum, working heritage attraction, community venue or compatible reuse,
with staff, admission and availability, an operating budget and maintenance; visitors choose it
on accessibility, uniqueness, condition, interest and capacity, travel, spend at businesses and
create jobs, "linked to ledger and actual visitation, not point multipliers".

Before this section a restored castle (Section 58) was a finished building with nothing inside:
nobody came, nobody worked there, it cost nothing to keep.

Status: merged (PR #63, ac378e4). Evidence: `evidence/t10_landmarks/landmark_report.md` (14 of 14),
`reopen_preview.png` (a restored castle's panel showing what it would be as a museum) and
`museum_open.png` (two days after it opened, staffed, 42 people looking round). Tests:
`crates/sim/tests/landmark.rs` (15), a review test in `landmark.rs` and the game's
`landmark_tests` (7). Run it:
`cargo run --release -p ec_headless -- landmarks`.

## Design

### Reopening

`ReopenCastle { castle, opening, admission_p }` (journal tag "reopen") opens a castle as one of
four uses:

| Use | Needs | Interest | Usual admission | Fit-out | Posts |
|---|---|---|---|---|---|
| An open ruin | every piece made safe | 350 | £5 | £8,000 (signs, rails, paths) | Custodian, 10:00 to 16:00 all week |
| A museum | a roofed piece | 1,000 | £12 | £150 a m² of roofed floor | Museum manager 9:30 to 17:30 weekdays; 2 Visitor assistants 10:00 to 17:00 all week |
| A heritage attraction | a roofed piece | 1,250 | £14 | £120 a m² | Site manager weekdays; 2 Guides and a Visitor assistant all week |
| A community venue | a roofed piece | 150 | free | £60 a m² | Caretaker 10:00 to 17:00 all week |

It is refused, with nothing changed, when there is no such castle, the admission is outside £0
to £50, works are under way, the way in (the gatehouse, or failing that the keep, the hall or a
tower) is gone or unsafe, nobody could get in (no street or footpath within reach of the door),
the use needs a roof and none is restored, an open ruin still has an unsafe piece, or there is
no room. Reopening as the same use again changes only the admission (the `[ ]` keys); a
different use is refused while it is open. While it is open, a piece that would move its way in
(a gatehouse added to a keep, say) is refused; works may still be begun, and it admits nobody
until they are done.

On reopening: a door node at the entrance joined by a footpath ("Ashendell Castle path") to
the nearest street within reach (else the nearest footpath); a building and place of the new
kind `Landmark` (def `ec.castle`); its posts, which the village's job seekers and newcomers take
like any other job; the fit-out paid as public works from the castle's council (Management),
from the Creative subsidy (Creative) or free (works off). The castle's record notes it.

`World::reopen_preview(castle, use, admission)` tries it on a copy and gives the fit-out and who
pays, the room, the posts and the visitors it would draw, or the reason it cannot.

### Who comes

Each morning at 06:00 the day's parties are drawn for each open castle (Poisson-like, from the
world seed, the day and the castle). The expected people a day:

    40,000 a year x interest x condition x price x season x weekday / 365, then shared

- **Interest**: the use's (above), per thousand.
- **Condition**: 400 for nothing standing up to 1,000 whole (`condition_pm`), from what
  stands of the design.
- **Price**: full at or below the use's going rate (£12.41 for a museum or attraction, £5 for
  a ruin or venue); falls linearly to nobody at three times it.
- **Season**: summer 1.5, autumn 0.9, winter 0.6 of spring.
- **Weekday**: Saturdays and Sundays twice a weekday (as Section 41's visitors).
- **Shared, not multiplied**: the castles that are open and that visitors can drive to share
  one pool: the best draws what it would alone, all together at most twice that (`pool_pm(n)`
  = 2 - 1/2^(n-1)), each in proportion to what it would draw alone. A castle not reopened
  draws no one. A castle nobody can drive to from the county road draws no one and takes no
  share; its parties are counted as "could not drive there".

### A visit

A party is two people in one car. It crosses the county boundary between 10:00 and 15:00
(counted at the gateway like Section 41's visitors), takes the drive's time to the castle and:
- **works under way** on the castle: "found it closed for works", pays nothing, drives home;
- **nobody on duty** (posts vacant, or outside the staff's hours): "found it shut", pays
  nothing, drives home;
- **full** (the room is taken by those already looking round): "turned away", pays nothing;
- otherwise pays the admission at the door (from outside the region into the castle's
  council's account, "admission to Ashendell Castle"), looks round for one and a half to three
  hours, then drives to the nearest pub. If the pub is open and staffed it stays 45 to 75
  minutes and spends £12 a head (into the pub's takings, "visitors' spend (Ashendell
  Castle)"), then drives home and crosses back out.

A visit due while the county road is shut is called off; one in the village when it shuts waits
to leave. A party that cannot set off home (the way cut) waits where it is, at the castle or the
pub, neither looking round nor spending, and tries again every 15 minutes. People in less people out is always those here (an invariant checked with the rest).
The latest 300 finished parties are kept for the record.

### Money

- Admission: into the council's account at the door.
- Pub spend: into the pub's business account, counted in its takings.
- Staff wages: at each payday from the council that pays for the castle (the council of its
  middle, the same that took the fit-out and takes the admissions), as other public posts, but
  with no county education grant or NHS funding behind them: the admissions have to meet them.
- Upkeep: each payday in Management a quarter of the castle's villager-year upkeep (Section
  58's figure for what stands) from the council. Not billed in Creative.
- The castle's book keeps all of these with the parties in and out, those admitted, and those
  missed (shut, full, unreachable).

### Saving, undo and determinism

A `landmarks` part is written only once a castle is open (older saves are unchanged). Loading
refuses a castle open twice, a visit to a castle not open, an opening that names no castle, a
way in that is not a landmark place, and posts not at it. Reopening undoes exactly. Two runs
give the same visitors; a save made with visitors looking round reopens to the same days.

### The game

On a castle's panel: **Alt+5** shows what it would reopen as (again: the next use), with the
fit-out, room, posts and visitors it would draw, or why it cannot; **Alt+Shift+5** reopens it so
at the usual admission; once open, **[ ]** lower or raise the admission by £1; Esc puts the
preview away. Once open the panel shows what it is open as, whether it is open now, its staff,
how many are looking round, what it draws a year (and alone, if it shares), its book since it
opened, those missed and the latest party. QA: `EC_CASTLE=reopen` (the museum preview) and
`EC_CASTLE=open` (opened, with the Marsh household as staff) with `--playtest creative`.

## Sources

- VisitEngland Annual Survey of Visits to Visitor Attractions, 2024 (published by Historic
  England in Heritage Counts 2025): 80 castles and forts, 117,506 visits each on average, 98%
  charging, £12.41 average adult admission; historic houses 124,117 and £14.31.
- VisitBritain, Great Britain Domestic Day Visits, 2025: £53 spent per tourism day visit in
  England.

## Design calls for Kevin

- 40,000 people a year for a village castle reopened whole as a museum (about a third of the
  survey's average, whose sites lean large).
- Interest by use (ruin 0.35, museum 1, attraction 1.25, venue 0.15), the condition factor, the
  price fall-off to nobody at three times the going rate, the seasons, weekends twice.
- The pool: all open castles together at most twice the best alone.
- £12 a head at the pub (out of the £53 a day trip).
- Room: 4 m² a visitor under a roof, 10 m² on an open ruin's ground.
- Fit-out rates (£150, £120, £60 a m²; £8,000 for a ruin) and the posts for each use.

## Limits

- The parties are not movers in the traffic model between the boundary and the castle (the
  limit Section 41's visitors share), and they are not drawn on the map yet: the panel counts
  them.
- No closing or changing what it is open as once open (only its admission), so a piece that
  would move its way in cannot be added while it is open; no venue hire or events; villagers do
  not visit it themselves.
- The reopening preview on the panel is worked out when Alt+5 is pressed; press it again for
  fresh figures.
- Visitors spend only at the pub (and the door); no café or shop at the castle, no overnight
  stays.
- No effect yet on local attractiveness or who moves to the village (SYS-14 step 5 names it).
- Upkeep is billed only in Management; staff come only from job seekers and newcomers.
- Only castles: churches, estates and other landmarks in SYS-14's table come with their own
  sections.

## Independent review

`/code-review medium 63` (standing in for Codex, which is out of credit) gave five findings. Each
was reproduced by a failing test first, then fixed:

1. The panel worked the reopening preview out again, on a copy of the whole world, every frame.
   Now it is worked out once when Alt+5 is pressed and kept (`ReopenPreview`); the panel shows
   what was kept (`the_panel_shows_the_preview_worked_out_when_asked`).
2. A party turned away (shut or full) that could not set off home became "looking round": it
   took room and its retry sent it to the pub to spend. It now waits at the castle or the pub
   (`WaitCastle`, `WaitPub`) and only tries to go home
   (`a_party_turned_away_that_cannot_go_home_waits_and_never_spends`).
3. Works begun on an open castle let visitors in to a building site, and a new piece could move
   its way in from the door visitors use. While works are under way it admits nobody ("closed
   for works"); a piece that would move the way in is refused while it is open
   (`an_open_castle_under_works_admits_nobody`,
   `a_piece_that_would_move_an_open_castles_way_in_is_refused`).
4. The staff were paid by the council of the castle's door while the fit-out, upkeep and
   admissions went through the council of its middle. Its staff are now paid by the same council
   (`the_castle_staff_are_paid_by_the_council_that_pays_for_it`, in a two-council region).
5. Alt+5 on an open castle still went through the uses and Alt+Shift+5 reset its admission;
   plain 5 left the reopening preview up beside a restoration plan. On an open castle Alt+5 now
   says it is open and to use `[ ]`; 5 puts the preview away
   (`alt_5_on_an_open_castle_changes_nothing_and_5_puts_the_preview_away`).

After the fixes: sim suite 758 passed, game 82 passed, both clippies clean, report 14 of 14,
regression identical apart from timings.
