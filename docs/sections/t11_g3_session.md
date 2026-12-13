# Section 57: the high-street session at G3, and switching who pays through a preview (T-11)

Sources:

- T-11 (G1, G3): "G3 requires an unaided successful run in each preset with the integrated tools,
  including save/reopen, and verifies that switching to constrained settings uses a preview and
  consistent state."
- G3 exit evidence: "Fresh players complete the high-street session with the integrated tools and
  reopen the same save."
- PRD modes: "Change mode/responsibility during save with warnings for debt, reactivation of
  restrictions and active services; reconcile exact state without cheating/invalid stock. No
  irreversible switch without preview."

Before this section the playtest presets differed only in the Management road works; both left
public works free, and there was no way to change who pays during a game (only at the start, with
`--creative`). G3's tools (exact placement and undo, curved and named streets, the street panel,
checked saves) had each been tested on their own, not together in the session.

Status: merged (PR #61, e81a3c5). Evidence: `evidence/t11_g3/t11g3_report.md` (27 of 27), each preset's session
record and save, and `switch_preview.png`. Tests: `crates/sim/tests/t11g3.rs` (8) and the game's
`switch_tests` (2). Run it: `cargo run --release -p ec_headless -- t11g3`. The kit for fresh players:
`docs/playtest/T-11_G3_kit.md`.

## Design

### The presets at G3

`t11g3::start(preset)` is the G1 hamlet (the same hash in both presets), then who pays: Creative
prices every public work and the Creative subsidy pays it; Management's parish pays from the county
start-up grant (£3,000,000, `works::START_GRANT_P`). The game's `--playtest` now starts these. The
G1 fixture and its rehearsal are unchanged. The session record's title names the gate, and the G3
task adds "When you are done, save the game (F5) and open your save again (F9)."

### Switching who pays, through a preview

`World::preview_public_works(mode, grant)` (`modeswitch.rs`) makes the switch on a copy of the
world with the same command the player would give, so the preview is what the switch does:

- what cannot be undone first: "Once only: the parish gets the county's start-up grant of £3,000,000
  now; switching back does not repay it, and switching again does not pay it twice";
- warnings: a council that would be overdrawn, money held for works under way;
- what starts or stops applying: in Management a work a council cannot pay for is refused before
  anything is built, repairs wait while it cannot pay, only council homes can be redeveloped by the
  player, and housing support, grants and delegates act where they are on; leaving Management says
  the accounts and any grant stay and those stop acting;
- each council's account now and after;
- "Nothing else changes: N people, N buildings, every shop's stock and every journey as they are",
  backed by a comparison of the saved world before and after: the switch may change only the public
  works book, the ledger, the councils' books and the journal (`ModePreview::consistent`).

The copy's state hash is kept. In the game, F1 shows the preview; F1 again previews again and
switches only if the figures are the same (else it shows the new ones), then checks the world's hash
against the preview's. Esc keeps things as they are. `EC_SWITCH_PREVIEW` opens it for screenshots.

### The rehearsal

`ec_headless t11g3` plays both presets as a script, with the game paused while building: a curved
high street off the village street, named High Street; the village shop placed at an exact point
facing the bend, nudged a metre north and back half a metre, the placement undone and redone; a
service lane behind; a look at the shop, the flat and the street's panel. Then the session runs at
the kit's pace, as at G1. Management saves and opens the game again at the hold, reads the closed
street's panel and builds a way round; Creative saves and opens the finished layout, then switches
to Management through the preview, back to Creative and to Management again, and builds a footpath
the parish pays for.

## Results

`ec_headless t11g3`: 27 of 27 in a fraction of a second.

- Both presets start from the same hamlet (hash 7b6329636ca90f6e); Creative's parish has £0,
  Management's £3,000,000.
- The street is built curved (61 m in 9 pieces) and named; the shop ends at its front 151.0 m east,
  29.5 m north, facing the street; undo and redo restore the world's hash exactly.
- The street panel reads "High Street (a street) | ROAD-0002 has 9 pieces; this one (E-0032) is 9 m
  long | ... | Open to: on foot, handcarts, cars and vans | Speed limit: 30 mph".
- In both: the flat is taken, the shop staffed and selling, a resident followed on the new street,
  and the first crate on the shelf exactly once (20 units).
- Creative: the subsidy pays for the 61 m street (£49,404.79) and the 40 m lane (£14,560.00); the
  parish account only gains the builders' levy on the shop and flat (£24,786.72).
- Management: the parish pays for the street, the lane and the way round (£72,437.61 in all); its
  account ends at £2,952,349.11.
- Management: at the hold, the closed lane's panel opens with "Closed for works: Water main repair,
  until Day 3 14:26" and "Open to: nobody now"; the crate stays on the cart; the way round (23 m of
  service lane) lets the same cart take it on, on the shelf 14:26 into the session.
- Each preset saved as a checked file and opened again comes back with the same hash, and the rest
  of the session played from it ends with the same hash as the session that never saved; every
  session replays from its journal to the same state with no invariant broken.
- Both sessions fit the PRD's 20 minutes at the kit's pace (Creative 14:55 including the switch,
  Management 15:26).
- The switch: previewed twice with the same figures; the real switch's hash equals the preview's;
  accounts as previewed; only the ledger, journal, councils' books and works book changed; no
  invariant broken. Back to Creative, the preview says the grant is not taken back; to Management
  again, no grant is previewed or paid. A 27 m footpath then costs the parish exactly its price
  (£3,420.78).

## Findings

1. **Management's money does not bite in a 15-minute session.** The high street, the lane and the
   way round cost the parish 2.4% of its start-up grant. The session tests tools, causes and
   feedback; money pressure needs a longer session (or a smaller grant) to show.
2. **The debt warning cannot be reached yet.** A council cannot go overdrawn today (Management
   refuses what it cannot pay, and borrowing is GP-039), so that warning is there for when it can.
3. **Creative's parish account still collects the builders' levy**, so switching to Management
   later starts the parish with that money as well as the grant; the preview shows both.

## Limits

- The rehearsal is a script. The gate needs fresh players, unaided, in both presets (the kit).
- "Constrained settings" here means who pays for public works, the one setting the presets change
  today; emergencies, growth and preservation settings have no in-game switch yet.
- The preview is made on a copy of the whole world, only when F1 is pressed: instant in the hamlet,
  not yet timed in a large town.
- Only zoned streets can be named in the game; the rehearsal names its high street with the command.

## Independent review

Codex is still out of credit, so `/code-review medium 61` reviewed the PR. Six findings:

1. **A failed F1 switch would still have been noted as a switch.** The game now notes what
   happened: switched as previewed, switched but not as previewed, or refused with the reason. No
   failing test: through the keys the switch cannot fail, because the preview has just made the same
   switch on a copy of the world.
2. **In a region of two councils the switch reported the region part as changed**, because the
   other councils' books live there. Reproduced by
   `a_switch_in_a_region_of_two_councils_changes_only_money` (it failed listing "region"); the
   comparison now reads the councils' money as council books, and the rest of the region must match.
3. **Three doc comments sat on the wrong items** in the game's builder. Moved back (no test).
4. **The Creative record said the reopened game was switched, but the note read as if the session's
   own world was.** Reproduced by `the_creative_record_says_the_switch_was_made_in_the_reopened_game`;
   the note now says "in the game opened from the save".
5. **The `EC_SWITCH_PREVIEW` QA switch ran before the autoplay set-up**, so its figures were not the
   world's as the game started. Moved after autoplay (start-up only, no unit test).
6. **Esc on the preview also cleared the half-drawn road.** Reproduced by
   `esc_on_the_preview_closes_it_and_nothing_else`; Esc now closes the preview and does nothing else.

While testing the fixes, the two rehearsal tests running at once shared one save folder (same
process id); each save now gets its own folder.

After the fixes: suite 728 passed, game 70, both clippies clean, rehearsal 27 of 27 with only the
build id and the corrected note changed in the evidence.
