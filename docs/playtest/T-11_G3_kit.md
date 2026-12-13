# T-11 G3 playtest kit: the high-street session with the integrated tools

PRD v0.18, T-11: "G3 requires an unaided successful run in each preset with the integrated tools,
including save/reopen, and verifies that switching to constrained settings uses a preview and
consistent state." G3 gate: "Fresh players complete the high-street session with the integrated
tools and reopen the same save."

The game side is built and rehearsed (`ec_headless t11g3`, 27 of 27, report in `evidence/t11_g3/`).
What it cannot do is supply the players. This kit is for the person running the session. It
replaces the G1 kit (`T-11_G1_kit.md`) for new sessions; the G1 session with fresh players was
never run, so one sitting with this kit covers both.

## Before the session

1. Players: people who have not seen this game. One per preset is the minimum; two or three each is
   better. Note whether they have played a city builder before. At G3 a run counts for the gate only
   if the player finishes without coaching.
2. Build once (the first build takes several minutes):
   ```sh
   cd EnglishCountryside            # your clone of knesgoda/english-countryside
   git pull
   cargo build --release -p ec_game
   ```
3. Start the preset for this player:
   ```sh
   cargo run --release -p ec_game -- --playtest management
   cargo run --release -p ec_game -- --playtest creative
   ```
   The window title names the preset. Both start in the same hamlet on Monday at 17:00, running at
   30x with the road tool in hand. The help panel on the right stays on screen.
   - **Creative**: building is priced, and the Creative subsidy pays for it. Nothing goes wrong on
     its own.
   - **Management**: the parish pays for its streets and lanes from a £3,000,000 county start-up
     grant, and the shop's first delivery runs into road works.
4. Have a clock or phone timer, and this page's record sheet (below) or a notebook.

## What the player sees

A hamlet on one village street off the county road (east, the white ball): the carrier's yard, the
pub, the school, the joiner's workshop and five households (11 people). There is no shop.
Newcomers are welcome, so anyone who builds a home or a flat will see a household arrive.

## The task (read it out word for word, once)

**Management:** "Lay out a short high street, place the village shop, and follow a resident's
journey and the shop's first delivery. If something goes wrong, find out why and put it right. When
you are done, save the game (F5) and open your save again (F9)."

**Creative:** "Lay out a short high street, place the village shop and adjust it until you like it,
look at both the shop and the flat above it, and follow someone using your street. There is no
hurry: keep the place as small as you like. When you are done, save the game (F5) and open your save
again (F9)."

Then start the timer and say nothing else unless the coaching rule below applies.

**Creative only, after the save is open again**, read this out: "Now change the game so the parish
pays for its own building." The player should find F1 in the help panel. The first press shows what
the switch would do (the one-off grant, what starts to apply, the parish's account before and
after); F1 again switches, Esc keeps Creative. Note whether they read the preview before switching,
and ask them afterwards, in their own words, what changed.

## Coaching rule

- Do not point at keys or parts of the screen. The on-screen help counts as the game, not you.
- Coach only if the player asks, or has been stuck on the same step for 2 minutes.
- Give the smallest hint that unsticks them ("the panels on the left change when you click
  things"), and write down the time, what you said and why. Every hint counts as coaching, and a
  coached run does not count as unaided for the gate (its record is still useful).
- If they ask what a word means, answer it, and note that too.

## What happens in each preset

Both presets: once the high street and the shop exist, a household moves into the flat within a
few game minutes and one of them becomes the shopkeeper; the first sale follows soon after. The
shop orders a crate at 20:00 the next evening when stock runs low. The crate is at the county road
at 06:00 the morning after, and the carter fetches it on the handcart from 06:24.

The wait for the first crate is most of two game days. At 300x (key `4`) a day passes in under five
minutes. The rehearsal (build paused, watch at 60x, wait at 300x) had the crate on the shelf 12:55
into the Creative session and 14:26 into Management, and finished both, save and reopen included,
inside 16 minutes. If a player never finds the speed keys and is still at 1x after 5 minutes, that
is a feedback finding: write it down, and coach it by the rule above.

**Management only:** when the crate sets off from the county road, the water board closes a street
or lane the cart needs for 8 game hours ("Water main repair"). The cart stops where it is with the
crate still on it. The cause shows in:

- the delivery panel (click the handcart, or select the shop or yard and press `I`);
- the shop's panel: "Delivery held: ...";
- new at G3, the street's own panel: click the closed street and its first line reads "Closed for
  works: Water main repair, until ...", and "Open to: nobody now".

The fix is any cart way round the closed section (a street, or a service lane: press `R` until the
tool says service lane). The parish pays for it. The same cart then takes the same crate on.
Waiting 8 game hours also works, and the record says so if that is what happened.

## Keys the player may need (all on screen)

| Key | Does |
|---|---|
| `R` | road tool (the session starts with it); again for footpath, then service lane |
| `C` | curved road on or off |
| `B` | building tool; again for the next type (village shop with flat is one of them) |
| `X`, `,` `.` | turn the building a quarter, or a degree (Shift: 15 degrees) |
| `/`, `;` `'` | face the street; move it back or forward from the street |
| Alt+arrows | nudge 10 cm (Shift: 1 m); just after placing, this moves the placed building |
| Ctrl+Z / Ctrl+Shift+Z | undo / redo a build (while paused) |
| Esc / right-click | stop the tool |
| click (no tool) | inspect a building, person, handcart, junction or street |
| `P` | step through the people in a building |
| `F` | follow the person or handcart in the panel; again, or pan, to stop |
| `I` | the delivery for the selected shop or yard |
| Space, `1`-`4` | pause, 1x / 30x / 60x / 300x |
| WASD, Q/E, wheel | pan, rotate, zoom |
| F5 / F9 | save / open the save again |
| F1 | who pays for public works: a preview first, F1 again to switch |
| `F10` | write the session record now (it is also rewritten as each task is reached) |

## The record

The game writes `out/playtest_<preset>_<date-time>.md` as soon as the player reaches the first
task, and rewrites it at each one after. Its title says T-11 G3. It fills in, with real time and
game time: first placement and first use; shop placed, shop and flat inspected, the flat taken,
shopkeeper, first sale; following a resident on the new street; the order, the crate and the cart;
Management's works, the hold, its reason on screen, the player's change, the cart moving again;
stock on the shelf; every command turned down with its reason; saves, loads and follows; and the
switch of who pays, if made.

Press `F10` at the end to be sure the last moment is in. Then fill in the bottom of the file (or the
sheet below) and keep both.

## Known limits at G3 (tell nobody in advance; note if they bite)

- A building can be nudged or turned only right after placing it, and undo works only while the
  game is paused: once time moves on, the undo history ends. There is no demolish tool for buildings
  (the bulldozer, Backspace, removes roads).
- Only a zoned street can be named in the game (F2 on one of its plots).
- Placeholder view: boxes and capsules, no sound, no authored animation.
- Switching back to Creative never repays the start-up grant, and switching to Management again does
  not pay it twice. The preview says so.
- The hamlet starts with no shop, so its people go without until the player builds one.

## Record sheet (one per player)

```
Preset:            Management / Creative
Player:            (first name or code)      Played a city builder before? yes / no
Date and machine:
Record file:       out/playtest_..._....md

Time to first placement:                 mm:ss
Time to first effect seen:               mm:ss  (what they noticed)
Completed without help?                  yes / no   (which task stopped them)
Saved (F5) and opened the save (F9)?     yes / no   Same place afterwards? yes / no

Management only
  Noticed the delivery was held at:       mm:ss  (how: message, panel, street, cart stopped)
  The cause in the player's words:
  Their change:                           mm:ss  (what they built)
  Saw the cart move again / stock arrive: yes / no

Creative only
  Adjusted the shop after placing it:     yes / no  (nudge, turn, undo)
  Looked at the shop and the flat:        yes / no
  Followed someone on their street:       yes / no
  Switched to Management (F1, F1):        yes / no  Read the preview first? yes / no
  What changed, in their words:
  Wanted to keep building afterwards:     yes / no

Coaching (time, what was said, why):
1.
2.

Where time, tools or feedback got in the way:
```
