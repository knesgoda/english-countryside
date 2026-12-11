# T-11 G1 playtest kit: the first session

PRD v0.18, T-11: "G1 observes the 15–20 minute first-session playtest in Creative and Management
and records completion, time to feedback and coaching." G1 step 5 adds: observe fresh players in
both presets and record where time, tools or feedback block progress.

The game side is built and rehearsed (`ec_headless t11`, 23 of 23, report in `evidence/t11/`). What
it cannot do is supply the players. This kit is for the person running the session.

## Before the session

1. Players: people who have not seen this game. One per preset is the minimum for G1; two or
   three each is better. Note whether they have played a city builder before.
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
4. Have a clock or phone timer, and this page's record sheet (below) or a notebook.

## What the player sees

A hamlet on one village street off the county road (east, the white ball): the carrier's yard, the
pub, the school, the joiner's workshop and five households (11 people). There is no shop.
Newcomers are welcome, so anyone who builds a home or a flat will see a household arrive.

## The task (read it out word for word, once)

**Management:** "Lay out a short high street, place the village shop, and follow a resident's
journey and the shop's first delivery. If something goes wrong, find out why and put it right."

**Creative:** "Lay out a short high street, place the village shop and adjust it until you like it,
look at both the shop and the flat above it, and follow someone using your street. There is no
hurry: keep the place as small as you like."

Then start the timer and say nothing else unless the coaching rule below applies.

## Coaching rule

- Do not point at keys or parts of the screen. The on-screen help counts as the game, not you.
- Coach only if the player asks, or has been stuck on the same step for 2 minutes.
- Give the smallest hint that unsticks them ("the panels on the left change when you click
  things"), and write down the time, what you said and why. Every hint counts as coaching.
- If they ask what a word means, answer it, and note that too.

## What happens in each preset

Both presets: once the high street and the shop exist, a household moves into the flat within a
few game minutes and one of them becomes the shopkeeper; the first sale follows soon after. The
shop orders a crate at 20:00 the next evening when stock runs low. The crate is at the county road
at 06:00 the morning after, and the carter (Sam Webb) fetches it on the handcart from 06:24.

The wait for the first crate is most of two game days. At 300x (key `4`) a day passes in under
five minutes. The rehearsal's pace (build paused, watch at 60x, wait at 300x) reaches the crate
on the shelf at 10:55 (Creative) and 12:26 (Management). If a player never discovers the speed
keys and is still at 1x after 5 minutes, that is a feedback finding: write it down, and coach it
by the rule above.

**Management only:** when the crate sets off from the county road, the water board closes a
street or lane the cart needs for 8 game hours ("Water main repair"). The cart stops where it is
with the crate still on it. The cause shows in:

- the delivery panel (click the handcart, or select the shop or yard and press `I`): "Held: Route
  closed: (the street) closed for water main repair until ...", and where the cart is waiting;
- the shop's panel: "Delivery held: ...".

The fix is any cart way round the closed section (a street, or a service lane: press `R` until the
tool says service lane). The same cart then takes the same crate on, and the record notes it. Waiting 8
game hours also works, and the record says so if that is what happened.

## Keys the player may need (all on screen)

| Key | Does |
|---|---|
| `R` | road tool (the session starts with it); again for footpath, then service lane |
| `B` | building tool; again for the next type (village shop with flat is one of them) |
| `X` | turn the building before placing it |
| Esc / right-click | stop the tool |
| click (no tool) | inspect a building, person, handcart or junction |
| `P` | step through the people in a building |
| `F` | follow the person or handcart in the panel; again, or pan, to stop |
| `I` | the delivery for the selected shop or yard |
| Space, `1`-`4` | pause, 1x / 30x / 60x / 300x |
| WASD, Q/E, wheel | pan, rotate, zoom |
| F5 / F9 | save / load |
| `F10` | write the session record now (it is also rewritten as each task is reached) |

## The record

The game writes `out/playtest_<preset>_<date-time>.md` as soon as the player reaches the first
task, and rewrites it at each one after. It fills in, with real time and game time:

- first placement, and the first time anyone used what the player built;
- shop placed, the shop and flat inspected, the flat taken, shopkeeper, first sale;
- following a resident, and following one on the new street;
- the order, the crate at the county road, the cart setting out;
- Management: the works starting, the hold and its reason, whether the reason was on the
  player's screen, the player's change, the cart moving again;
- stock delivered to the shelf;
- every command the game turned down, with the reason it gave;
- saves, loads and follows.

Press `F10` at the end to be sure the last moment is in. Then fill in the bottom of the file (or
the sheet below) and keep both.

## Known limits at G1 (tell nobody in advance; note if they bite)

- A placed building cannot be moved or removed yet. "Adjust" in Creative means turning (`X`) and
  trying positions with the preview before placing. Moving and removing come with the integrated
  editing tools at G3.
- No undo. The bulldozer (Backspace) removes roads only.
- Placeholder view: boxes and capsules, no sound, no authored animation.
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

Management only
  Noticed the delivery was held at:       mm:ss  (how: message, panel, cart stopped)
  The cause in the player's words:
  Their change:                           mm:ss  (what they built)
  Saw the cart move again / stock arrive: yes / no

Creative only
  Looked at the shop and the flat:        yes / no
  Followed someone on their street:       yes / no
  Wanted to keep building afterwards:     yes / no

Coaching (time, what was said, why):
1.
2.

Where time, tools or feedback got in the way:

What they enjoyed, or wanted to do next:
```
