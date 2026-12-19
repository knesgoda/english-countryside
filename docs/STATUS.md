# Status

## G2 review (13 December): every G2 item built; Kevin accepted all eight recommendations

The review pack (gate row, every G2 test with its evidence, eight questions with recommendations)
is `docs/decisions/G2_review.md`, also sent to Kevin as a Claude Doc. Kevin's answer (13
December): follow the recommendations and go through G3. T-11 (fresh players) and T-32 (held
back) keep the gate open.

## G4 review (14 December): every G4 item built; questions to Kevin

The review pack (gate row, every G4 test with its evidence, eight questions with recommendations)
is `docs/decisions/G4_review.md`, also sent to Kevin as a Claude Doc. G4's engineering is built
(Sections 58 to 65); the gate stays open for the visual review (needs approved art, T-12), Mac
performance (one run on the reference Mac) and usability (fresh players). Building carries on
into G5 on the recommended answers.

## G5 review (19 December): every G5 test built; questions to Kevin

The review pack (gate row, every G5 test with its evidence, seven questions with recommendations)
is `docs/decisions/G5_review.md`, also sent to Kevin as a Claude Doc. G5's engineering is built
(Sections 66 to 100); the gate stays open for the 10,000-resident Mac budgets, the big-town frame
test and fresh players. Building carries on on the recommended answers.

## Section 101: demolishing farmyards (register L1: GP-094 part 8): merged

A farmyard can now come down once nobody is out working its fields or flock, no harvest is under
way and no grain waits for the lorry: its flock is sold up, its crops are lost and its fields go
with it, leaving the land free. Only landmarks are still refused. Design:
`docs/sections/s101_farmyards.md`.

## Section 100: a real carer for children whose family are in hospital (G4 rec 5): merged

While every grown-up of a household is in hospital, a relative in the villages takes the young
children in for now, or children's services send an emergency foster carer to stay with them at
home; the stay ends when a parent is home. Design: `docs/sections/s100_carers.md`.

## Section 99: demolishing metro stations and tram stops (register L1: GP-094 part 7): merged

Metro stations and tram stops can now be demolished between runs: the line is shortened (checked as
a new line would be) or closes when one stop is left, and everyone plans their day again. Design:
`docs/sections/s99_metro_tram.md`.

## Section 98: demolishing railway stations and bus stops (register L1: GP-094 part 6): merged

Railway stations and bus stops can now be demolished when no train or bus is due, nobody is waiting
or on the way, and nobody loses their only way to work in the towns; the timetables drop the call
and travellers plan their day again. Design: `docs/sections/s98_stations_stops.md`.

## Section 97: demolishing fire stations (register L1: GP-094 part 5): merged

Fire stations can now be demolished once the engine is in: the crew are paid to date and stand
down, partner councils settle their share, and calls go to another station or the county's engine.
Design: `docs/sections/s97_fire_stations.md`.

## Section 96: demolishing schools and surgeries (register L1: GP-094 part 4): merged

Schools and surgeries can now be demolished: grants and wages to date are paid, shared-place debts
settled, pupils look for another school and appointments are booked again elsewhere; modules come
down too and are charged. Design: `docs/sections/s96_schools_surgeries.md`.

## Section 95: demolishing carriers' yards, post offices and churches (register L1: GP-094 part 3): merged

Carriers' yards (once the handcart is home with nothing to fetch), post offices and churches (without
graves or a funeral arranged) can now be demolished; the yard's business closes as in Section 94 and
its handcart goes with it. Design: `docs/sections/s95_yards_churches.md`. Also: the T-15 game frame
bench on the M5 (p50 2.5 ms at 3024x1720, p99 under 16.7 ms): `evidence/bench_mac/t15_frames_2026-12-18.md`.

## Section 94: demolishing shops, pubs and workshops (register L1: GP-094 part 2): merged

Shops, pubs and workshops can now be demolished; their business is wound down as they go: region
work and wages since payday paid, orders called off, stock sold off, what is left to the owner, staff
out of work and looking again. Refused while a delivery is coming, a stall is booked, a fete is held
at the pub, or flood repairs are under way. `ec_headless closing` 8/8. Evidence:
`evidence/s94_closing/`; design: `docs/sections/s94_closing.md`.

## Section 93: construction speeds (register L1: GP-093): merged

Alt+Shift+F1 chooses how long building works take: realistic (each phase its full days, the
default), accelerated (a quarter of them) or instant (done as begun). Price, payment, homes and
residents come out the same at every speed; it covers house works and castle restoration.
`ec_headless buildspeed` 7/7. Evidence: `evidence/s93_build_speeds/`; design:
`docs/sections/s93_build_speeds.md`.

## Section 92: custom unlock settings (register L1: GP-092): merged

Alt+F1 chooses when content opens: everything at once (the default) or as the village grows (school
at 50 residents, fire station at 150, stations at 400; a step reached stays open). Separately, in
relaxed (creative) era mode each thing built before its time is noted as a fictional choice, and the
panel says whether the village is historically authentic. `ec_headless unlocks` 8/8. Evidence:
`evidence/s92_unlocks/`; design: `docs/sections/s92_unlocks.md`.

## Section 91: world statistics export (register L1: GP-091): merged

Alt+F5 exports 19 population, economy and transport metrics (or one group: Alt+Shift+F5) to a dated
CSV per game beside the saves, each row with its unit, whether it is a reading or a running total,
and its fidelity (exact or modelled); `METRICS.md` beside it says what each means. `ec_headless stats`
checks it on a real region (8/8). Evidence: `evidence/s91_stats/`; design:
`docs/sections/s91_stats_export.md`.

## Section 90: cinematic camera routes (register L1: GP-090): merged

Alt+V adds the view from above as a key of a camera route, timed by the pause since the last;
Alt+Shift+V previews it, Ctrl+Alt+V keeps it beside the saves, Ctrl+Alt+Shift+V plays this
village's routes in turn. Playing glides through the keys (panels hidden); with reduced motion it
cuts from key to key. Evidence: `evidence/s90_routes/`; design: `docs/sections/s90_routes.md`.

## Section 89: Street View photography (register L1: GP-089): merged

At street level, Alt+P takes a panorama: four quarter turns of the walker's eye joined into one wide
picture, saved with where the eye stood (metres east and north, height), which way it faced and the
game's date. Going back to its place puts the walker there and shows the old panorama along the
bottom beside the street now; Ctrl+Alt+P takes another from the spot. Evidence:
`evidence/s89_street_photos/`; design: `docs/sections/s89_street_photos.md`.

## Section 88: before-and-after photos (register L1: GP-088): merged

Alt+P takes a dated photo of the view (panels hidden), kept with where the camera stood. Alt+Shift+P
goes back to a place photographed in this village, puts the camera exactly there and shows the old
photo in the corner, dated, beside the view now; Ctrl+Alt+P takes another from the same spot.
Evidence: `evidence/s88_photos/`; design: `docs/sections/s88_photos.md`.

## Section 87: eyedropper (register L1: GP-087): merged

Alt+I on a building or prop that is clicked, or on painted ground under the pointer, takes up
another like it: a building's type, mirroring, heading and chosen colours (painted on when it is
placed); a prop's kind and turn; the paint. Placing still checks everything as usual. Evidence:
`evidence/s87_eyedropper/`; design: `docs/sections/s87_eyedropper.md`.

## Section 86: favourites and asset collections (register L1: GP-086): merged

Buildings, props and ground paints can be kept in named favourites groups: Alt+F keeps the tool in
hand, Alt+Shift+F takes up the next, Ctrl+Alt+F changes group, Ctrl+Alt+Shift+F names it. Groups
are kept beside the settings, so they last between games and villages. A favourite whose pack is
not installed is kept, shown as missing and passed over, and comes back with its pack. Evidence:
`evidence/s86_favourites/`; design: `docs/sections/s86_favourites.md`.

## Section 85: hedgehog highways (register L1: GP-010A): merged

Garden fences are now a barrier to hedgehogs (hedges are not), and a 13 cm hedgehog gap can be cut
in any fence panel (Alt+H). Alt+Shift+H on a house fences its street's back gardens with a gap in
each boundary. Hedgehogs cross a fence only through a gap, seek the gaps out, and their rounds pass
through them. Gaps are saved, undoable and paid for in Management. `ec_headless hogs` passes 7 of 7.
Evidence: `evidence/s85_hogs/`; design: `docs/sections/s85_hogs.md`.

## Section 84: watching building works (register L1: GP-010): merged

Staged works now have a site you can watch: an extension's walls rise day by day inside
scaffolding, a new door gets scaffolding at the front, with a skip, a pallet of materials, a mixer
and the builders' van, and two or three builders in hi-vis at work between 08:00 and 16:00. The
panel says the stage and how far on. Shift+8 (Creative) finishes the works at once, ending exactly
as the days would. Nothing new is saved. `ec_headless site` passes 7 of 7. Evidence:
`evidence/s84_site/`; design: `docs/sections/s84_site.md`.

## Section 83: modules for public buildings (register L1: GP-009): merged

Schools, surgeries and fire stations can be extended with up to three modules built behind them: a
classroom block (30 more places), a consulting room (one more appointment in each slot) or a crew
room (4 more on-call posts). The building keeps its identity; the capacity is real and read by
admissions, booking and the on-call roster. Annexes keep their ground, cannot come off while in use,
undo as one build and are paid for in Management. In the game: Alt+M on the panel (Alt+Shift+M takes
the last off). `ec_headless modules` passes 7 of 7. Evidence: `evidence/s83_modules/`; design:
`docs/sections/s83_modules.md`.

## Section 82: painting the ground (register L1: GP-008): merged

The ground can be painted with grass, mud, gravel, paving slabs, brick paviours or cobbles, in 1 m
squares, as a band or a box, and lifted back to natural ground. When laid, paint keeps out from under
buildings, the carriageway, brooks, fields, defences, the railway and castles; hard surfaces keep
off steep ground. Each stroke is one build (one undo), saved as rows, and in Management the council
pays per square metre that changes. In the game: Ctrl+G, click, click (Shift: a box, Alt: a dab),
, . width. `ec_headless paint` passes 7 of 7. Evidence: `evidence/s82_paint/`; design:
`docs/sections/s82_paint.md`.

## Section 81: lines of props (register L1: GP-004): merged

Trees, hedges, fences, lamps or any other prop can be drawn as a line, straight or curved, with a
spacing (hedges and fences end to end, lamps every 30 m, trees every 10 m by default) and a green or
red preview of every spot. The whole line is one build: one journal entry, one undo, one quote in
Management. Spots that cannot take a prop are left out and named, so a hedge leaves a gap for a
footpath. In the game: Ctrl+B, Shift+click to start and end, Alt+click to bend, , . spacing.
`ec_headless proplines` passes 7 of 7. Evidence: `evidence/s81_proplines/`; design:
`docs/sections/s81_proplines.md`.

## Section 80: props placed one at a time (register L1: GP-003): merged

Benches, bins, planters, fingerposts, fence panels, street lamps, bollards, picnic tables, trees and
hedges can be placed one at a time, at any angle, then moved, turned and taken away. Each is
undoable, in the journal and saved. A prop keeps out of buildings, the carriageway, paths and other
props (fences and hedges meet end to end); buildings, roads, castles, walls, fields and the railway
keep off props in turn, naming the one in the way. The bulldozer can clear props in an area. In Management the council pays. In the
game: Ctrl+B props tool, [ ] turn, click a prop for its panel (Alt+arrows move it, Ctrl+Backspace
takes it away). `ec_headless props` passes 8 of 8. Evidence: `evidence/s80_props/`; design:
`docs/sections/s80_props.md`.

## Section 79: designing a street's cross-section (register L1: GP-002): merged

Every street now has a cross-section: lanes, a median, cycle lanes, parking, verges with trees and
pavements on each side, a surface and markings. Standard streets are as they were. `DesignRoad`
changes no node or way, so the network and everything joined to it carry on unchanged; a side
widened into a building or another street is refused, naming it, and narrowing is always allowed;
a new building may not stand inside a designed street.
In Management the street's council pays for what changes. In the game: click beside a street, Tab
through its parts, PageUp/PageDown to change them; the street is drawn as designed.
`ec_headless roads` passes 9 of 9. Evidence: `evidence/s79_roads/`; design:
`docs/sections/s79_roads.md`.

## Section 78: replacing buildings like for like (register L1: GP-095): merged

A building can now be rebuilt as another like it inside (the same homes, shops, workplaces, doors
and jobs), one at a time or every one of a kind in a box. It keeps its id, name, people, jobs and
history, where its front stands and which way it faces; its size, shape, doors and look change.
What cannot be swapped (protected, someone on the way, works under way, would not fit, someone
else's in Management ...) is left and named with the reason. In Management the parish pays to take
down and build anew. In the game: Ctrl+Insert on a building's panel offers what it could become,
Ctrl+Shift+Insert rebuilds it, Alt+Insert rebuilds every one like it within 100 m.
`ec_headless replace` passes 9 of 9. Evidence: `evidence/s78_replace/`; design:
`docs/sections/s78_replace.md`.

## Section 77: water on ground with height (ADR-0003 phase 2): merged

Water now reads the land's heights (Kevin approved, 18 December). Rain gathers in hollows people
dig or dam: it runs in from all the land draining to them, stands level, soaks away 10 mm a day and
spills over the rim when full; the water held is saved (chunk `ponds`). A brook that rises over the
top of its valley spreads onto lower land beyond that is joined to it, and leaves water in any
hollow it reached. Ways under that water close and floors flood like any other. Untouched land
floods exactly as before. `ec_headless ponds` passes 11 of 11. Evidence: `evidence/s77_ponds/`;
design: `docs/sections/s77_ponds.md`.

## Section 76: demolition and selective clearing (register L1: GP-094): merged (PR #84)

Buildings can now be taken down. A demolished building keeps its id and record; its footprint, door
paths and places go, its plot is free to build on again, and nobody moves in. For now only empty
homes: lived in, protected, works under way, someone else's (in Management) and anything that is not
only homes are refused with the reason. `ClearArea` clears a box of buildings, roads or both in one
undoable step, leaving what may not go and saying why; a road stays while any standing door opens
onto it. £80 a m² of floor (Checkatrade, September 2026). In the game: Backspace again clears an
area, Ctrl+Backspace demolishes the building on the panel. `ec_headless demolition` passes 10 of
10. Evidence: `evidence/s76_demolition/`; design: `docs/sections/s76_demolition.md`.

## Section 75: construction freedom mode (register L1: GP-001): merged (PR #83, 7046474)

Shift+Backslash with the building tool turns freedom mode on: a building's walls may run up to
1.0 m into a neighbour's (eaves, a porch, a bay tucked under the next roof), and the grid goes off.
Structure and ways in are still checked: no deeper than 1.0 m, no neighbour's door covered, no door
opening into a neighbour, nothing on a road, brook, field, railway, defence, castle or plot, and a
street within 25 m of every front door. Freedom is part of the build (`PlaceBuildingFree`), so the
journal, replay, undo, redo, nudging and the masterplan all carry it. Panels say how far walls run
in. `ec_headless freedom` passes 10 of 10. Limits: overlapping roofs are not trimmed; roads keep
their 3 m snapping. Evidence: `evidence/s75_freedom/`; design: `docs/sections/s75_freedom.md`.

## Section 74: each building its own (register L1: GP-005 colours, GP-006 mirroring, GP-007 protection): merged (PR #82, 3bd1f7d)

Every building has a look: front door, window frames, walls and roof, each from a palette that
suits what it is made of (31 colours). Until someone chooses, it shows the colours it was built in,
picked from the seed. Painting is priced from 2026 figures (£225 a door, £150 a window, render £30
a m², brick tinted at £16 a m², a roof at its record's price). In Management a council paints only
the buildings it keeps. A protected building gets upkeep like for like, no works without the player,
and paint only with an explicit override written into its history. Asymmetrical buildings (shop with
a flat, pub, shop with flats) can be built mirrored, doors and all. The game draws walls in their
colour, pitched roofs, doors where they stand and windows every storey; keys on the building panel
(Insert, Home, End) paint and protect, Shift+Insert builds mirrored. `ec_headless looks` passes 10 of
10; six pictures from the real game. Limits: standing buildings are not mirrored; stone, timber and
thatch keep their colour; no conservation-area paint rules. Evidence: `evidence/s74_looks/`; design:
`docs/sections/s74_looks.md`.

## Section 73: ground with height (ADR-0003 phase 1, terrain first): merged (PR #81, bba365a)

The land has height. `ShapeLand` gives a map rolling ground on a 10 m grid. It is seeded, uses whole
numbers only and is the same on every machine, with each brook's valley cut into it exactly as the
water model has always assumed it. Hollows are filled so rain anywhere runs down to the brook or
off the land. New regions shape their land before building (`GEN_VERSION` 2): 18 to 32 m of hills
from the seed. `ShapeGround` raises, lowers, levels or smooths a circle of open ground as public
works at £20 a cubic metre. It is refused within 14 m of anything standing (the ground between grid
points moves that far past the rim), within 19 m of a way, in any brook's valley and past 1,000 m
or 10 m below the sea at any point.
The save keeps a recipe, the edits and a hash of every height: about 100 bytes, made again and
checked on loading. Panels say how a way climbs, how much the ground falls across a building and
where rain runs. Nothing else changes yet. A region built on shaped land and the same region on
flat land, both lived in for two days, are the same world apart from the land. `ec_headless
terrain` passes 10 of 10 over 21 regions:

- steepest street 1 in 13;
- at most 0.93 m of fall across a home;
- 0 hollows;
- 0 of 116,000 valley points off the water model.

Review: 3 findings fixed test-first (earthwork reach past the rim, a farther brook's wider valley,
height limits at every point). Found for later: the railway lies on the land at up to 1 in 14 (cuttings and embankments come when
ways read the ground). Evidence: `evidence/s73_terrain/`; design: `docs/sections/s73_terrain.md`.

## Section 72: the stress day (T-20 at G5): merged (PR #79, 81c14be)

`ec_headless t20g5` lives a weekday in T-15's regions at 1,000, 3,000 and 10,000 people twice, left
alone and under stress through ordinary commands: a building command every 30 game seconds and a
road edit every five minutes from 07:00 to 10:00 (a 340-home estate; works, lights, turn bans, a
street built and taken away), heavy rain through the morning rush, snow through the evening's, a
save every hour loaded back; then from a save made at 08:30, and profiled. 10 of 10 at all three
sizes: every command answered, all saves load the same world, no invariant problems, the same world
from the save and profiled, the day settles within two hours of each stress, and at 1,000 every
budget holds under stress (10,000 misses the frame and speed budgets as it does unstressed, and
command response). Found and fixed: every new house set every vehicle on the road off again (40,000
called-off arrivals by 10:00 at 3,000); children counted alone while their grown-up was held at a
crash scene, on the bus home through the evening rush (main has this: 42 children on the unstressed
3,000 weekday) or stuck driving home in the 10,000 town's jam; a step-grandmother walking the
children home not counted; a street that stranded nobody refused while works shut the road out.
Review: 1 finding fixed after a failing test. Evidence: `evidence/t20_g5/`; design:
`docs/sections/t20_g5_stress.md`.

## Section 71: player settings kept (T-18 at G5): merged (PR #77, 6b31705)

The player's settings now live in a file of their own beside the saves (`out/settings.ecprefs`,
plain text, written whole and read back; a file that cannot be read is kept aside, never written
over), read by every game, never part of a save. A settings panel (`Ctrl+,`, `Cmd+,` on a Mac)
pauses the game and is worked by keyboard alone in a fixed order: text size, reduced motion,
steady lights, collisions shown, high contrast, captions, move a key's job (two keys swap, so
every job keeps one key), put every key back. New: high contrast (solid panels with white
borders, heavier lines); shapes beside colours in the junction view (a cross, bar or arrow on
each light head, Give Way triangle, Stop octagon, the crossing pole's arrow or cross, closed roads
crossed out, kept-land patterns) and the same in words in the junction panel; reduced motion now
stills rain, snow, rain rings and the brook's flow; steady blue lights; captions for sirens,
trains, collisions and the funeral bell (which service, how far, which way, coming or going),
since the game has no sound yet. Checked in the real game with real key presses: 10 of 10
(`evidence/t18_g5/report.md`). Review: 2 findings, both fixed after failing tests (at 1x sirens
never said which way they went; a funeral in the towns tolled a church bell). Game 183 (21 new).
Simulation unchanged.

Design: `docs/sections/t18_g5_access.md`; evidence: `evidence/t18_g5/`.

## T-15 on the reference Mac (17 December): simulation ladder run

`ec_headless scale --sizes 100,1000,3000,10000` at fdea580 on Kevin's M5 (Remote Control): 8 of 8.
100, 1,000 and 3,000 people are within every budget; 10,000 is over four (35 simulated minutes a
second against 60, worst 1x second 423 ms, P95 frame at 300x 19.1 ms, P95 busy second 2,563 µs),
with the contact sweep and walking steps 94% of the time. The M5 is about 2.7 times the cloud
container. The game's frame test on the Mac is still to do (macOS holds most no-vsync windows at
60 fps, so it needs GPU timestamps or offscreen frames). Report:
`evidence/bench_mac/t15_scale_2026-12-17.md`.

## Section 70: harm across fidelity tiers over long runs (T-31 at G5): merged (PR #76, fdea580)

`ec_headless t31g5` runs seed 52's region (rural) and the T-15 town of 3,000 (dense) as new games
with harm on, each a fortnight with lapses off, at the new-game rate, at one in five and with every
gap wait a lapse, and eight weeks at one in 20. New: now and then someone on foot steps out
without looking where the gap in the traffic is the one thing to wait for (a lapse, `SetLapses`,
journal tag `lapses`, saved part `safety`); new games start at one gap wait in 1,600, set so people
on foot are hurt about as often per mile walked as in Great Britain (1,234 per billion miles
against DfT 2024's 1,262). Killed or seriously hurt 46% (GB 32.5%); killed 12% (GB 2.1%), because
every impact here is at traffic speed (no acceleration or slow manoeuvres), recorded as a limit.
Death odds by speed are now the UK's (Richards 2010). Found and fixed by the long runs: lawful
crossers hit (drivers checked only their own arms' crossings; braked only for people out of turn;
walkers jumped up to 10 m back into the road where a short way meets a junction); standing cars
"hitting" people picking their way between them; cars let onto a road held by a scene stacking
into one spot; scenes that never cleared (ambulances and an animal rescue van queued behind
traffic held for their own scene); a queue held for a scene called stranded. Review: 4 findings,
3 fixed after failing tests (a lapse walked people past a car over the crossing; people waited for
cars nowhere near their crossing; a van without blue lights jumped a queued-back road), 1
declined (drivers brake for lawful crossers in their way). 14 of 14. Suite 860 passed, game 162;
regression against main passes the same checks everywhere (numbers and hashes differ: new games
have lapses, people pass between standing cars without contact, junction waits changed).

Design: `docs/sections/t31_g5_safety.md`; evidence: `evidence/t31_g5/`.

## Section 69: many junctions edited at peak demand (T-30 at G5): merged (PR #75, 20e42b9)

`ec_headless t30g5` takes the T-15 town at 3,000 people (20 junctions) and seed 52's region (5)
through a weekday morning twice, once with a junction edit every 20 seconds from 07:00 to 09:30
round every junction (lights, signal plans, zebras and signs, a banned turn, back to automatic)
and the busiest junction's lights switched every 10 seconds for a quarter of an hour, once without;
a fire and someone taken ill happen in both. Every edit is made whole or refused with nothing
changed; footways and a crossing on every arm survive every edit; the fire engine and ambulance
arrive as without edits; a save in an amber and the journal replay carry on the same. 13 of 13.
New rule: a turn ban that would cut emergency vehicles (from the county road or a fire station) off
from any building, or their way back, is refused. Found and fixed: a ban took 240 ms in the 10,000
town (each car home routed twice); now 55 ms, P95 within the proposed 100 ms budget at every size.
Found and recorded: the 10,000 town jams its morning rush with no edits (one road out, everyone for
the towns leaving within minutes), and the 3,000 town's rush is just over 20 minutes at its last
junction; the edits do not add to it. Review: 1 finding (a plan judged after lifting its old bans
rather than against the world before it), fixed after a failing test. Suite 851 passed; regression
against main differs only in timings.

Design: `docs/sections/t30_g5_junctions.md`; evidence: `evidence/t30_g5/`.

## Section 68: markets and fêtes on the community calendar (T-26 at G5): merged (PR #73, 98e8d30)

A community calendar: a weekly market or a fête at a church, school, pub, farm or open castle, with
a wet-weather venue for a fête and a room limit. At 03:30 each day's is arranged before anyone
plans their day: village shops take stalls run by their own staff (stock carried out and back,
paid as their shift), traders come over the county road, and households decide to go, each with its
own time, walking there as a leg of their day; markets replace that day's shop trip. Rain, snow,
flood or no stalls call it off or move it, and households re-plan (market households shop at the
village shops instead); the organisers can call a day off or close it early. Admissions, teas and
pitch fees go to the venue's council through the ledger. Game: venue panels with the keys M,
Shift+M and Ctrl+M; stalls and tents drawn behind the venue. `ec_headless market` passes 15 of 15
in Brookside (and a market on seed 52). The report found people waiting at the venue until their
next errand after a visit, and a fête moved indoors keeping the school's room; both fixed.
Review: 8 findings (6 from the separate review, 2 from the automatic one), all fixed, each first
shown by a failing test. Suite 848 passed; regression against main differs only in timings.
Design: `docs/sections/t26_g5_market.md`; evidence: `evidence/t26_g5/`.

## Section 67: masterplan, kept land and phased building (T-24 at G5): merged (PR #72, 9d03ef3)

A plan layer over the map that builds nothing until a phase of it is built. While planning (Ctrl+P)
the road, building and zone tools draw onto the plan, in groups and phases 1 to 9; groups move,
turn, copy as templates and come off as one, with 20 steps of undo. A preview builds the phases
on a copy and says what each draft costs or why it cannot be built, what each council pays, how
much grants pay and the levies it takes, its money after, the homes and people and school-age
children they would bring, and the walk from the farthest new home to a school, shop, surgery
and bus stop or station (and how many have no way there at all). Phases are built in order, all
or nothing, now or on a day at 06:30, waiting with the reason when they cannot. Land can be kept
as green belt (no new buildings but farm buildings, bus stops and stations, after the NPPF
December 2024 para 154), land kept free (the plan's own works only) or a conservation area
(automation keeps out); zones left to themselves hold their plots there. `ec_headless
masterplan` passes 14 of 14 on seed 52. The report found the preview counting a council's money
wrongly (it left out grants and the levy each house brings as it goes up); the preview now builds
on a copy with the real money checks. An independent review found 10 (3 important: zones held
by kept land never building again once it was lifted, a phase left with nothing to build waiting
forever, and frontage the plan zoned on its own kept land being held); all fixed, each first
shown by a failing test. Suite 830, game 154. Design: `docs/sections/t24_g5_masterplan.md`;
evidence: `evidence/t24_g5/`.

## Section 66: two settlements grow until they touch (T-21 at G5): merged (PR #71, ba1ac14)

The seeded region's two villages, Brackford and Alderfield, can now grow into one another and the
map knows when they have. Buildings less than 200 m apart are one built-up area (the ONS 2011
rule); villages sharing one are recorded as a conurbation from that moment, with its history and
an optional name (Ctrl+F2 on the village panel). Joining moves nothing: every building, road,
household and pound stays with its village, and each council keeps its villages and books; the
conurbation's totals are its villages' added up, each council counted once. In the report, seed
52 is grown a step a day (the lane, two new streets, one of them along the line halfway between
the villages with houses of both facing each other) until the villages touch on day 7, then lived
to day 16 with totals and invariants checked every hour and saved and reopened every day; a
green-gap version keeps the land by the brook open and stays two places. `ec_headless
conurbation` passes 14 of 14. An independent review found 7 (3 important, all on keeping the
record up to date as groups merge and split, and old saves); all fixed, 6 with failing tests
first. Suite 812, game 142. Design: `docs/sections/t21_g5_conurbation.md`; evidence:
`evidence/t21_g5/`.

## Section 65: the G4 region played through, and the launch register brought up to date (T-33 at G4): merged (PR #69, 2803cb9)

Everything G3 and G4 built, done together in the G4 region as a player would (the castle
restored, a path to its gate and opened as a museum, a cottage placed exactly and raised, a rear
extension on a lived-in house, two animals named, a wet afternoon, public works switched to
Management after a preview) and then lived in for 14 days: every invariant every ten minutes,
the view's drawing every hour, saved and reopened every day and matched against a twin never
reopened and against the journal replayed. `ec_headless t33g4` passes 13 of 13. The run found
three real defects, each made a failing test and fixed: a child at home with no school place
held up the school run; a water main dug up on a school afternoon left 59 children at school
overnight (people now wait for a way shut for now and the school keeps the children); and a
child treated at a collision scene walked on alone (the crew now take them to their family).
The register now names each item's SYS-28 workstream (L1 to L4), refuses a started item with
the placeholder next step or any item leaning on a post-launch addition, and has GP-024 and
GP-089 partial from G4's street level and review pictures: 59 not started, 14 partial, 2 built.
An independent review found 10 (8 important, all on the new child-care rules: for one, a badly
hurt parent let out at home with their child); 9 fixed, six with failing tests first, and one
declined with a reason. Suite 797, game 140. Design: `docs/sections/t33_g4_register.md`;
evidence: `evidence/t33_g4/`.

## Section 64: wild animals at every distance, with their names (T-34 at G4): merged (PR #68, 3072c76)

Wild animals are now drawn by how far up the camera is: as themselves close up, as markers
further up, and counted by district from far up, with every named or followed animal always
marked and carrying its name and kind ("Bramble (hedgehog ANI-0018)" when two share a name).
A followed animal out of sight has a pin where it was last seen; at street level the clock box
says where each followed animal is from where you stand. Journal notes show as notices only if
asked for. Ctrl+F4 makes all text larger; Ctrl+Shift+F4 is reduced motion for the following
camera. The simulation is unchanged. `ec_headless t34g4` watches a night every minute from four
eyes (14 of 14). An independent review found 5 (one important: from far up a click could
pick an animal only counted by district), all handled, three with failing tests first. Suite
784, game 140. Design: `docs/sections/t34_g4_journal.md`; evidence: `evidence/t34_g4/`.

## Section 63: collisions shown without injury (T-31 at G4): merged (PR #67, 12083c0)

A collision scene is now drawn from the case record, with nothing graphic: someone hurt a little
sits up, someone badly hurt lies until the paramedics have them on the stretcher, someone killed
lies still until a crew has seen them and is then covered. Crews get out and kneel beside the
person they came for, the police tape off the road, ambulance doors open while their crew are
at work, and blue lights show on the way and at the scene. A short fall and getting up are
shown once, live; Ctrl+F6 switches to a gentle presentation with no falls and a blanket over
anyone lying. A notice says where the collision is without saying what happened. The simulation
is unchanged. `ec_headless t31g4` watches seven scenes every second (19 of 19). An independent review found 8 (five important,
such as a dog drawn twice and people moving when the car was loaded), all handled, seven with
failing tests first. Suite 779, game 132. Design:
`docs/sections/t31_g4_scene.md`; evidence: `evidence/t31_g4/`.

## Section 62: the T-12 visual review kit (G4): merged (PR #66, 7274e07)

One command builds the review scene and checks it (`ec_headless review`, 11 of 11): the seed-52
region with a lane of two cottages added, twelve shots of the cottages, the curved row, the
bridge, the brook, the station and the train ride, in overcast daylight and wet dusk. Another
(`ec_game --review`) takes all 24 pictures and writes a manifest with what each drew and a blank
verdict. T-12 cannot pass until production assets exist: every asset is still a placeholder,
and the kit records their defects. An independent review found 8 small issues (keys reaching the
game mid-run, the clock in the pictures, a weak station check, among others), all handled, six
with failing tests first. Kit: `docs/playtest/T-12_G4_kit.md`; design:
`docs/sections/g4_review.md`; evidence: `evidence/g4_review/`.

## Section 61: walk the village at street level and ride the train (G4): merged (PR #65, ed61f85)

The camera can now drop from the aerial view to eye height (the ` key) and walk the village at
1.65 m, sliding along walls and walking onto platforms, with the rain closing in round the
walker. Shift+` rides the nearest train or county bus from a window seat: the seat follows the
train on its timetable (on bridges at their height), the clock line says which train it is and
the next call, ` steps off beside it, and the view comes back up when it leaves the map. The
view only reads the world: a test shows riding changes nothing. Design, design calls and limits:
`docs/sections/g4_street.md`. Evidence: `evidence/g4_street/` (four screenshots).

## Section 60: flowing water and rain you can see (G4): merged (PR #64, fd6add9)

Rain now wets the roads: the village's paving holds up to a millimetre of water in its dips, fills
in an hour of heavy rain, and dries by evening in daylight (slowly overnight). In the view, streets
and footpaths have surfaces that go dark and glossy as they wet, puddles collect in fixed dips and
grow and shrink, the brooks' water moves downstream at the speed the simulation gives, and rain
makes rings on the water and in the puddles. Design, sources, design calls and limits:
`docs/sections/g4_wet.md`. Evidence: `evidence/g4_wet/` (7 of 7 checks, five screenshots).

## Section 59: a restored castle reopens and draws real visitors (T-10): merged (PR #63, ac378e4)

A restored castle reopens as an open ruin, a museum, a heritage attraction or a community
venue: a way in on the network, posts the village fills, a fit-out paid as public works. Each
day parties drive in over the county road, pay at the door if someone is on duty and there is
room, look round, spend at the pub and drive home, every one counted in and out and every
penny in the ledger; staff wages and upkeep are billed. Castles nobody reopens, or nobody can
drive to, draw no one, and open castles share one region's visitors (at most twice the best
alone). Design, sources, design calls and limits: `docs/sections/t10_landmarks.md`. Evidence:
`evidence/t10_landmarks/` (14 of 14 checks, reopen preview and open museum screenshots).

## Section 58: a keep built from pieces, and a ruined castle restored (T-03): merged (PR #62, 70af0e2)

The first G4 section. Castles from pieces (keep, tower, curtain wall, gatehouse, hall,
battlements), each refused with the rule it breaks; one ruined castle a map with its history; a
survey, a restoration plan previewed and then worked in three paid phases, keeping old stone
under new. Design, sources, results and limits: `docs/sections/t03_castle.md`. Evidence:
`evidence/t03_castle/` (13 of 13 checks, ruin and restored screenshots).

## Section 57: the high-street session at G3, and switching who pays through a preview (T-11): merged (PR #61, e81a3c5)

Design, sources, results and limits: `docs/sections/t11_g3_session.md`. Kit for fresh players:
`docs/playtest/T-11_G3_kit.md`. G3 review pack: `docs/decisions/G3_review.md` and the Claude Doc
"English Countryside: G3 review pack" (https://claude.ai/artifact/EWnjAD56NaPCB9u7DFfuHH).

1. The playtest presets now set who pays: Creative's works are priced and paid by the subsidy,
   Management's parish pays from the £3,000,000 start-up grant. Same hamlet, same hash.
2. `World::preview_public_works` makes the switch on a copy: the one-off grant first, warnings,
   what starts or stops applying, each account before and after, and proof that only the works
   book, the ledger, the councils' books and the journal change. The game's F1 shows it; F1 again
   switches only if the figures still hold, and checks the result against the preview's hash.
3. `ec_headless t11g3` 27 of 27: both presets played with the G3 tools (curved, named street; exact
   placement, nudge, undo and redo; street panel; checked save and reopen; the switch); both fit 20
   minutes. Tests: `crates/sim/tests/t11g3.rs` 6, game `switch_tests`.
   Findings: Management's money does not bite in a 15-minute session (2.4% of the grant); the debt
   warning cannot be reached until councils can borrow.

## Section 56: streets inspected, the wildlife journal at G3, the launch register (T-34, T-33): merged (PR #60, a8966d3)

Design, sources, results and limits: `docs/sections/g3_inspection.md`.

1. Streets, footpaths and lanes can be clicked: the panel says why a way is closed first (works,
   water, snow), then its name, kind, length, ends, who may use it, the speed limit, its addresses
   and its surface.
2. The wildlife journal works by keyboard: `PageUp`/`PageDown` choose, `Enter` opens an animal
   (out or not) and the camera goes to where it was last seen; rename, follow and forget from its
   panel.
3. The launch register (`docs/register/launch_register.tsv`) tracks all 75 launch items: 2 built,
   12 partial, 61 not started. `ec_headless register` checks it: no deferrals, no missing files.
4. `ec_headless inspection` 6 of 6; register checker 7 tests; game `journal_ui_tests`.

## Section 55: damaged saves recovered, older saves migrated (G3, T-14): merged (PR #59, 12e3484)

Design, sources, results and limits: `docs/sections/t14_recovery.md`.

1. A game save carries a short envelope (build, platform, created, save version, seed, time,
   villages, people, content packs, parts, size and checksum) that is no part of the world.
2. Saves are written to a temporary file, read back and loaded, and only then renamed over the old
   one, which becomes the `.bak` if it was sound. A failed save changes nothing. Three autosaves
   rotate; the game writes one a game day after 03:00.
3. A save that will not open is kept beside itself (never deleted), then rebuilt exactly from its
   own journal (accepted only if every part matches what the save recorded), else the newest
   backup of the same game opens (each game has an id; the seed alone cannot tell blank games
   apart) and the message says how much game time that loses. Opening never moves time on; the
   game stops a rebuild after 8 seconds.
4. Saves from a newer build are refused with the reason, nothing lost; a part this build does not
   know used to be dropped silently (fixed test-first). `saveinfo` looks at a save read-only.
5. `migrate` (with `--dry-run`) converts older layouts, keeps a `.pre-migration` copy and is
   idempotent. Diagnostics name the save file, never its folders.
6. The game: `F5` checked save, `F9` recovering load, `Shift+F9` the newest autosave.
7. `ec_headless recovery` 19 of 19 (1,000 random corruptions: no crash, no different world);
   `crates/sim/tests/recovery.rs` 22; game `saves_tests` 4. All 159 saves in the repository and its
   history load. Independent review: 8 findings, each reproduced by a failing test; 7 fixed
   (another game's autosave could open, a rebuild could freeze the game, a newer build's save fell
   back to an older backup, a damaged part name read as a newer build, and three smaller), one
   accepted (the autosave runs on the game's thread).

## Section 54: building works on lived-in homes (G3, T-23): merged (PR #58, 3832971)

Design, sources, results and limits: `docs/sections/t23_redevelopment.md`.

1. Plots divide (`SplitPlot`) and join (`JoinPlots`): the house keeps its plot's number, id and
   history, the new plot takes a letter (`1A Market Street`) and every plot keeps a parcel
   history. Refused through a house, or for a part too narrow.
2. `StartProject` begins works at a council house in phases: a rear extension (2 to 6 m, the house
   sleeps one more) or a shop below with rooms above, either building the household their own door
   and stair first or moving them to a held council home and back. Closing the only way upstairs
   with a household there is refused without one of the two.
3. The preview shows each phase's days and price, what stays in service, what closes and the
   access or move, who authorized it and who pays. Money is reserved, spent day by day through the
   ledger (materials and labour), and every project reconciles; one builders' crew works one
   project at a time and others wait, as does a council without the money.
4. Pause keeps every closure and spends nothing; cancel keeps finished phases, makes good a fit-out
   under way, brings a rehoused household home, writes off unused materials and releases the rest.
   A save halfway reopens exactly. The shop opens with its staff and stock moved through the
   inventory ledger.
5. Authority (O-05 design call): Management works on council homes only; Creative overrides but
   cannot move private tenants out; delegates need a new building works power (not a default) and
   stay within their limits, and a refused delegate changes nothing.
6. The game: `6` and `7` draft works on a house (preview in the panel), `8` begins (`Ctrl`: the
   delegate), `9` pauses or resumes (`Shift+9` cancels), `0` divides a plot, `Shift+0` joins.
7. `ec_headless redevelop` 20 of 20; `crates/sim/tests/redevelop.rs` 19; game `works_tests` 6.
   Independent review: 7 findings, 5 reproduced by failing tests and fixed (a blocked last day
   paid again daily, newcomers could move into a house to be shut, a cancel in a later year
   refunded the delegate's new year, `Ctrl+8` could never work in the game, a 27th letter
   repeated Z), one not reachable (now pinned by a test), one a speed fix.

## Section 53: the junction editor (G3, T-30 and T-31): merged (PR #57, 290eedc)

Design, sources, results and limits: `docs/sections/t30_junction_editor.md`.

1. `EditJunction { plan }` sets every control at a junction (each arm's sign and crossing, the
   banned turns, the lights and their signal plan) in one change, checked whole: unsafe or
   contradictory plans are refused with the reason and change nothing.
2. `preview_junction` shows what would change, the movements affected, crossing on foot, longer
   drives, the cost and any refusal, without changing anything; on request it runs the next half
   hour of the village's own traffic both ways on copies (an estimate, labelled so, which matches
   what then happens when nothing else changes).
3. Undo, redo and reset are plans too. Edited junctions are watched, so the panel shows what was
   seen before and after each edit, including tight gaps (a coarse post-encroachment measure for
   comparing set-ups). Road edits keep every control that still applies and flag what needs a
   look; a revived junction now gets a main road again.
4. The junction panel lists nearby collisions with their cause and the police outcome; harm off
   keeps outcomes.
5. The game: the junction keys make a draft (`*` in the panel, DRAFT PREVIEW below); `Enter`
   applies, `Shift+Enter` estimates, `Esc` drops it, `Ctrl+Z` / `Ctrl+Shift+Z` undo and redo.
6. `ec_headless junctions` 15 of 15; `crates/sim/tests/jedit.rs` 17; game `jedit_tests` 8.
   Independent review: 10 findings, 9 reproduced by failing tests and fixed (one was a crash on
   Shift+Enter), one not reachable.
   Findings: Stop signs leave as many tight gaps as Give Way here (88 against 80), only lights
   separate conflicting movements (1 or 2); lights cost time (mean wait 4.3 s to 17.9 s at the
   crossroads, 53 s to 72 s in the region's peak, though the longest wait falls from 251 s to 93 s).

## Section 52: a seeded region of two settlements, linked by road and rail (G3, T-01): merged (PR #56, daeaf0b)

Design, sources, results and limits: `docs/sections/t01_region.md`.

1. `regiongen::plan(seed)` works out a whole region from one number, in whole numbers only: a
   brook, a settlement east of it on the county road and another west of it with its own council,
   each a curving main street with lanes and a station road; the lane between them over a bridge;
   a branch railway over a viaduct with a station in each; a farm and its field; names for all of
   it. A plan that breaks a rule (a street in the brook's valley, lanes crossing or too close, the
   railway or the lane between crossing a street, no room for the field) is drawn again from the
   same seed.
2. `regiongen::build` builds it through the ordinary commands, so the region rebuilds from its
   journal, saves and loads, and takes edits that keep every id and undo exactly. Every street is
   zoned on both sides (Section 51) and built: 250 to 370 homes a region.
3. The game: `--region SEED` starts in one, with its preview in the messages (Management unless
   `--creative`; `--year` and `--relaxed` honoured); `Shift+F10` makes the next seed's region
   instead until the player changes anything; the camera zooms out to 1.5 km.
4. `ec_headless region` 13 of 13: the same seed makes the same region, its journal rebuilds it,
   twelve other seeds make twelve whole regions, every home reached by car and on foot from the
   county road and the other settlement, the brook crossed only raised, both stations on the
   timetable, 307 homes taken in a day, people from each settlement at the other's shop, pub and
   school on a weekday. `crates/sim/tests/regiongen.rs` 17 (every rule broken on purpose: 23 of 24
   faults caught, the last changes nothing for any seed tried; the first round found a straight
   lane crossing a curved main street went unnoticed, now fixed), the game's `region_tests` 10.
   Suite 650, game 47. Independent review: 8 findings in the game's start and Shift+F10, each
   reproduced by a failing test, then fixed.
5. Limits: flat ground (no heights yet), one brook, one farm, no deliveries to the shops, one
   kind of layout.

## Section 51: zone a street's frontage, a curved Georgian crescent with its own addresses, raised floors (G3, T-02 part 2): merged (PR #55, d1edb73)

Design, sources, results and limits: `docs/sections/sys03_zoning.md`.

1. `ZoneFrontage` lays plots along one side of any street, straight or curved: terraced houses, a
   Georgian terrace, semi-detached pairs or detached houses. Neighbouring plots and houses share
   each party wall exactly; behind a curve the gardens widen. Plots where something stands are
   left out, with the reason.
2. Each plot has its own number (odd on the left, even on the right) and its house is called by
   its address; `NameStreet` names the street and the houses follow. `DevelopPlot` and
   `DevelopZone` build houses fitted to their plots; a zone left to itself builds a plot a day
   while homes are wanted. Zoned land is kept from other building until unzoned.
3. `SetFloorRaise` lifts a ground floor up to 1.5 m before anyone moves in; flood damage, flood
   risk and defences use it. Georgian houses stand 0.9 m up.
4. The game: Shift+Z zoning tool with a preview, plot outlines, a zone panel (build, build all,
   build as wanted, name the street, unzone), PageUp/PageDown raise a floor, tapering houses drawn
   on their own corners.
5. `ec_headless zoning` 11 of 11. `crates/sim/tests/zoning.rs` 23: every key branch checked
   against a deliberate fault (5 slipped past at first; 4 tests added, now all caught but one that
   changes nothing). The game's `zoning_tests` 11. Suite 633. Independent review: 4 findings,
   each reproduced by a failing test, then fixed.

## Section 50: place a building at any angle, nudge it, undo and redo (G3, T-02 part 1): merged (PR #54, 43d5135)

Design, results and limits: `docs/sections/sys03_placement.md`. Kevin accepted all eight G2
recommendations (13 December): G3 goes on.

1. `PlaceBuildingAt` places a building with its front facing any direction, given as whole
   numbers; facing along an axis it is exactly the old quarter turn. Its true corners are kept
   (a `placement` chunk, only once something is placed this way) and every check that matters
   uses the true shape: other buildings (touching and shared walls allowed), roads, the railway,
   fields, brooks and defences, and paths to its doors.
2. Undo and redo (`EditHistory`, the game's Ctrl+Z and Ctrl+Shift+Z) put the world back exactly
   as it was before a build and build it again; a building just placed can be nudged and turned.
   Only while nothing else has happened: once the clock moves, or anything else changes, the
   history ends.
3. The game: `,` `.` turn by a degree, Alt+arrows nudge by 10 cm, `/` faces the nearest street
   with a setback, Backslash turns the grid off; turned buildings are drawn turned.
4. `ec_headless placement` 10 of 10. `crates/sim/tests/placement.rs` 20, every key branch checked
   against a deliberate fault; the game's `placing_tests` 10. Independent review: 8 findings, each
   reproduced by a failing test, then fixed.

## Section 49: delegates who run a council within limits you set (SYS-16): merged (PR #52, 48d61a2)

Design, sources, results and limits: `docs/sections/sys16_delegation.md`.

1. `SetDelegate` (F3 previews, F3 again commits) hands a village's council to a delegate under its
   own assignment or the region's defaults (`SetDelegateDefaults`; £100,000 a decision and
   £500,000 a villager year, a design call for O-05); off again lapses its requests. Off in every
   older world.
2. Powers are the council decisions the game has: school places (propose for waiting children,
   agree or decline a partner's proposal), council homes for a household in temporary
   accommodation, and the prevention service. The delegates meet each payday in Management.
3. Each decision is checked for the council's area, the powers, your own recent decisions, the
   council's money, the limit for one decision (over it: a request for you,
   `DecideDelegateRequest`, Shift+F3 / Ctrl+F3) and the villager year's budget. A refusal gives
   its reason once and leaves the ledger as it was.
4. `ec_headless delegation` 14 of 14 on Section 32's shared school and the Section 39 village.
   `crates/sim/tests/delegation.rs` 21, each key branch checked against a deliberate fault.
   Review (in place of Codex, out of credit): a waiting proposal counts only once built; your
   prevention decisions hold from the journal; prevention is costed; requests and refusals are
   about one thing whatever the numbers; proposals before answers; a stale F3 preview is redone.

## Section 48: help with housing costs, possession and homelessness (GP-044 part 2; SYS-08/09/16): merged (PR #51, 57c13e7)

Design, sources, results and limits: `docs/sections/gp044_housing2.md`.

1. `SetHousingSupport` (on in a new game; needs tenure; acts only in Management, so Creative keeps
   the old state support and no paperwork): households out of work get Universal Credit or, at 67,
   Pension Credit and Housing Benefit at 2026-27 rates, with the Local Housing Allowance, the
   bedroom rules and the benefit cap; owners get a mortgage interest loan after three months,
   repaid when the home is sold; council tax reduction.
2. What a household still cannot pay builds arrears: at three months a landlord serves notice
   (Ground 8, four weeks) and goes to court, the bailiffs coming 25.9 weeks after the claim; a
   lender claims and repossesses after 49 weeks and never within the Mortgage Charter's year, or the
   court suspends the order while the payments are kept up. Court time runs on the villager year.
3. The council's homelessness duty: a prevention service (`SetPrevention`, Ctrl+Shift+U) clears
   arrears for those who can keep up or moves them before the bailiffs; families go into temporary
   accommodation in an empty home (£415.60 a week to the council) until the next council home, or
   to the towns if there is none; others move in with relatives or leave. `SetRentRule` (Ctrl+U):
   social or Affordable Rent on new lets.
4. `ec_headless housing` 49 of 49 over ten stories in the Section 39 village.
   `crates/sim/tests/housing.rs` 21.

## Section 47: wild animals you can name and find again (T-34 G2; SYS-12/17/18/21/22/24; GP-096): merged (PR #50, d5b3a5d)

Design, sources, results and limits: `docs/sections/t34_wildlife.md`.

1. Foxes, badgers, hedgehogs and roe deer live on the map as individuals with their own numbers,
   homes, mothers and fates, as many as the ground has room for (earths, setts, nests and lying-up
   places on ground their kind can use). `SetWildlife` turns them on (on in a new game).
2. Each animal's next 24 hours are worked out at noon: out at its own time of day, at its own pace,
   over the ground its kind likes, never through a building, sometimes beyond the map's edge.
   Births, hibernation, young leaving home, deaths and newcomers follow the year; a home built over
   is moved.
3. The journal (its own chunk, read by nothing the animals do): name and rename (`NameAnimal`, only
   while the animal can be seen), follow (`TrackAnimal`), forget (`ForgetAnimal`) and notes
   (`SetWildNotes`); each entry keeps its first and last sighting, and an animal out of sight says
   why and where it was last seen.
4. `ec_headless wildlife` 23 of 23 in T-19's hamlet over 44 days, against a twin with no journal.
   `crates/sim/tests/wildlife.rs` 16, each checked against a deliberate fault. In the game: click
   an animal, Enter names it, T follows it, Shift+T forgets it, F4 the journal. Review: step
   lengths no longer overflow in debug builds, and notes are written only while asked for (Codex
   findings; tests added).

## Section 46: metro and tram with changes between them (T-22 G2 part 2; SYS-02/04/10/21): merged (PR #49, 9533019)

Design, sources, results, fixes and limits: `docs/sections/t22_transit.md`.

1. Metro stations (platform 20 m down, reached by a timed way of escalators) and tram stops (beside
   a street) are buildings; `BuildLine` joins 2 to 12 of one kind into a line, and `SuspendLine`
   stops one for up to a day. Metro tunnels pass under everything and never cross each other; trams
   run along the roads and meet other ways only at existing junctions.
2. Trains (600 places, 80 km/h) and trams (202 places, 40 km/h) every 10 minutes from each end,
   06:00 to 23:30 (Sundays every 15, 08:00 to 23:00), each run needing a train or tram at its end
   and ready; late ones leave late or are cancelled to get back to time.
3. Adults on their own take a line when it is 5 minutes quicker than walking door to door, with at
   most one change on foot, planned to the second; they pay £2.50 (metro) or £3.50 (tram) a ride.
   When a line stops or a train is full they decide again from where they are (counting the queue
   ahead of them): wait, another line, or walk.
4. `ec_headless transit` 22 of 22 in a test city built on the dense district: all 748 journeys of a
   clean weekday arrive exactly as planned; a 40-minute stoppage in the rush (33 riders get off a held
   train and walk); trams of six places; save and reload with riders aboard.
   `crates/sim/tests/lines.rs` 15, all 18 deliberate faults caught. Review: removing a road the trams
   cannot do without is refused, and a load clears a half-made line in the game (Codex findings;
   tests added).

## Section 45: water, sewers, power, gas and broadband (T-22 G2 part 1; SYS-07): merged (PR #48, 4c214f1)

Design, sources, results, findings and limits: `docs/sections/t22_utilities.md`.

1. With utilities on (new games; off in older worlds) every street carries water, sewer, power, gas
   and fibre from the county. Buildings take supply from the street by their door; a stopped-up road
   keeps its mains. Demand is measured against the county feeder, reinforced free at 80%.
2. Water mains burst (150 a year per 1,000 km) and power cables fail (0.376 interruptions a customer
   a year) at the industry's rates. Crews are told, drive in over the county road (or wait at the
   boundary saying why), dig bursts up with the street closed, and pay the Guaranteed Standards past
   12 hours.
3. Without power or water a shop, pub, post office, school, surgery or workshop shuts and turns
   people away saying why; a school dark at the morning call stays shut all day; homes cut for two
   hours on a heating day are cold.
4. Each household pays a week of water, electricity, gas and broadband on payday at this winter's
   price cap (£41 to £65 a week); what it cannot pay is owed, never lost, and nobody is cut off.
5. `ec_headless utilities` 17 of 17 in both reference worlds; `crates/sim/tests/utilities.rs` 18,
   each checked to fail when its rule is taken out. Review: split-street tombstones no longer carry
   mains (they made the mains five times too long), homes no main reaches count as without supply,
   and overlapping cuts count once (Codex findings; tests added). Finding: households with nobody in work and no
   benefits (no Universal Credit yet) run up utility debt as they already do rent arrears.

## Section 44: scaling curves across the Core reference sizes (T-15 G2; SYS-24): merged (PR #47, bec4b2c)

Design, sources, results, findings and limits: `docs/sections/t15_scale.md`.

1. `ec_headless scale` lays out one region per size from a blank map (a town and a village with its
   own council, a railway and bus stops, every new-game system on), fills its homes, and runs one
   weekday five ways: timed with eight people watched, unwatched, profiled, saved at noon and loaded,
   and with 20 road edits at 08:00. Sizes 100, 300, 1k, 3k and 10k; each in its own process.
2. Results (cloud container, not the Mac): a weekday takes 2 ms at 100 people, 0.13 s at 1k, 1.95 s at
   3k and 109 s at 10k (13 game minutes a second). 8 of 8 checks pass. At 10k saves (20 MB, 138 ms),
   loads (87 ms), memory (347 MB), road edits (P95 59 ms) and 60x (99.7%) are within the proposed
   budgets; 300x (89%), 1x frames, game minutes a second and the P95 busy second are over. Two thirds
   of the 10k day is the collision sweep in the rush-hour jam on the town's one road out.
3. Fixed on the way: cars gave way for ever to someone hurt in the road (gridlock); people crossing at
   T-junctions walked slant through the junction where turning cars go (63 people hit in four days
   at 3k, now none; a 57 MB save now 6 MB); slow searches over every vehicle, every incident and every
   commuter's route home (taking a street away at 10k went from 0.44 s to 0.04 s).
4. Budgets are proposals for the G2 review (SYS-24's list: game minutes a second, P95 busy second,
   speed kept, P95 frame, peak memory, P95 road edit, save and load). G5 judges them on the Mac.
5. Tests: `crates/sim/tests/scale.rs` 4, `crates/sim/src/scale_tests.rs` 7, a T-junction crossing
   test in `crates/sim/tests/crossings.rs`; each fix checked to fail its test when undone. All 40
   earlier reports rerun: every check passes; reports with people crossing at T-junctions moved
   slightly. Suite 495 passed. Review: the profile now times the sweeps made while skipping quiet
   seconds too (Codex finding; test added); the report was rerun on that build.

## Section 43: content packs and their checks (T-13; SYS-21, SYS-23): merged (PR #46, d3180ca)

Design, sources, results and limits: `docs/sections/t13_packs.md`.

1. Content packs are text files (`.ecpack`) of building definitions in their own namespace
   (`custom.<name>`), with a format version, a pack version, title, author and licence; buildings
   are homes, shops, workshops and pubs made of units, doors and jobs, or copies (`like`) of the
   game's or a required pack's. Example: `packs/almshouses.ecpack`.
2. `check` reads a pack whole and refuses it whole, listing every problem by line, record and field:
   unsupported versions, invalid definitions (ranges, negative stock, feet, doors off the building),
   duplicate ids, missing references and oversized packs. `ec_headless checkpack` runs it for authors.
3. `UsePack { text }` (tag `usepack`) and `DropPack { pack }` (tag `droppack`); the pack text is kept
   in the journal and an optional `packs` chunk. A newer version may not change or drop a definition
   a standing building was built from; a pack goes only when nothing stands from it or needs it.
   Loading refuses a pack the build cannot read or a building with no definition, leaving the file
   untouched.
4. Game: Shift+B uses the `packs` folder; pack buildings join the B list; the village and building
   panels name the packs.
5. `ec_headless packs` 9 of 9; `crates/sim/tests/packs.rs` 14, each rule checked to fail when broken.

## Section 42: watching a distant resident (T-16; SYS-06, SYS-08): merged (PR #45, dbb58d8)

Design, sources, results and limits: `docs/sections/t16_watch.md`.

1. `Watch { resident }` (tag `watch`) pins a person at full detail, at most 8 at once; `Unwatch`
   (tag `unwatch`) lets them go. Watching shows what they are doing, where they are to the
   millimetre (or beyond the map), how far along their road or path, and every step of their day.
   It changes nothing about the person or the world: the only record is who is watched and a note
   of each change (the optional `fidelity` chunk).
2. Game: F follows and watches a person (F again stops both; panning away keeps them watched);
   Shift+F watches without following; the village panel lists who is watched.
3. Every resident already runs at the PRD's meso level or better (trips are discrete segments with
   a scheduled arrival); there is no macro level yet. A cheaper level, when scale needs one (T-15),
   must pass this section's twin test unchanged.
4. `ec_headless watch` 8 of 8: two days run twice, 290 watch changes in 11 states (including
   beyond the map, on the bus and a villager who died while watched), the person identical before,
   after and in the twin every time, and the two worlds identical apart from the watch record.
   `crates/sim/tests/fidelity.rs` 8, each checked to fail when its rule is broken.

## Section 41: visitors and livestock over the county road (T-25 part 2; SYS-09, SYS-10): merged

Merged as PR #44 (e94ff67) after 1 Codex finding fixed (games saved by the Section 40 build failed to
load: the sheep and hay counts are now saved on a line of their own). Design, sources, results and
limits: `docs/sections/t25_visitors.md`.

1. `SetVisitors { on }` (tag `visitors`; needs the county road's books; on in a new game, off in
   older worlds). Friends and relatives come from the towns for the day at the Great Britain
   Tourism Survey's rate (293.80 million visits by 67.35 million people in 2024: 4.36 a person a
   year), in parties of two by car, twice as often at weekends. Each party crosses in once and out
   once and is counted at the boundary; people in less people out is always the number here.
2. The farm's sheep and hay cross the county road: purchases and the September top-up come on the
   livestock haulier's lorry, culls, barren ewes and lambs go to market on it, and hay comes on the
   hay merchant's lorry, each with a receipt and a line on the village panel.
3. While the county road is shut: visits due are called off, visitors here stay until it opens
   (one turned back at the boundary goes back to its hosts), buying sheep is refused, fat lambs,
   the market days and scanning wait for it to open, and the flock eats its hay store and then goes
   short.
4. `ec_headless visitors` 11 of 11; `crates/sim/tests/visitors.rs` 13, each rule's test checked to
   fail when the rule is taken out, and a save made by the Section 40 build still loads (the sheep
   and hay counts are saved on a line of their own, only once something has crossed). Suite 459.
   Every earlier report is byte-identical apart from timings.

## Section 40: the way in from outside (T-25 part 1; SYS-09, SYS-10): merged

Merged as PR #43 (75884f6) after 2 Codex findings fixed (a villager waiting to move away who is
out when the road opens still goes; a bus on its way in when it shuts turns back to the towns).
Design, sources, results and limits: `docs/sections/t25_gateway.md`.

1. `SetGateways { on }` (tag `gateways`; on in a new game, off in older worlds). The county road
   counts every vehicle crossing the boundary by hour against its capacity (1,110 an hour one way,
   DMRB TA 79/99), and the village panel shows what came in and went out.
2. Every crate the wholesaler's van brings (at most 24 a call) and every load of grain the
   merchant's lorry takes (at most 29.5 t, two a day, weekdays 08:00) has a numbered receipt. With
   the contract on, grain waits in the granary and is sold as it crosses.
3. `ShutCountyRoad { hours }` (Shift+N; at most 72 hours, 0 opens it): nothing crosses by road.
   Crates and grain wait, nobody moves in, leavers wait at home (one who reaches the boundary turns
   back), drives out are refused and the bus waits in the towns. The railway keeps running. When it
   opens everything that waited crosses once.
4. `ec_headless gateway` 14 of 14; `crates/sim/tests/gateway.rs` 12 and a unit test, each checked
   to fail when its rule is taken out. Every earlier report is unchanged (the contract is off in
   their worlds).

## Section 39: who owns the homes (GP-044 part 1; SYS-08, SYS-09, SYS-16): merged

Merged as PR #42 (fc08e11) after 2 Codex findings fixed (newcomers who rent keep the money from a
home sold elsewhere; villagers who sell up to move count the sale). Design, sources, results and
limits: `docs/sections/gp044_tenure.md`.

1. `SetTenure { on }` (tag `tenure`; on in a new game, off in older worlds, needs the regional
   economy). Homes standing when it is switched on become council homes, so a village carries on as
   it was; homes built after it are sold or let at 2026 prices (UK HPI, ONS private rents).
2. Households take only what they can afford: buy outright with savings and equity from a home sold
   elsewhere, buy with a mortgage (4.70%, at most 4.5 times income, 10% down, stamp duty at the 2025
   rates), rent from a landlord (income 30 times the rent), or a council home if the market prices
   them out and they have under £16,000. Up to 8 households are drawn for a home; a home nobody can
   take stands empty and the panel says who was priced out.
3. `BuyCouncilHomes { building }` (Shift+U): a council buys empty homes for social rent, with £130,000
   a home from Homes England. Owners' homes are sold when they are gone; the estate gets the price
   less the mortgage still owed.
4. The towns pay what jobs pay: tenths of the ASHE 2026 spread, £12.71 to £50.55 an hour.
5. `ec_headless tenure` 19 of 19; `crates/sim/tests/tenure.rs` 13, ten rules each checked to fail
   its test when taken out. Every earlier report is unchanged (tenure is off in their worlds).

## Section 38: government grants (GP-040; SYS-09, SYS-14, SYS-16): merged

Merged as PR #41 (72b333f); Codex had no findings. Design, sources, results and limits:
`docs/sections/gp040_grants.md`.

1. `SetGrants { on }` (tag `grants`; on in a new game, off in older worlds). With public works in
   Management, a work a scheme covers is offered its grant with its price, the council can build
   it if it can afford the rest, and the grant is paid in when it goes ahead.
2. Four schemes: the Department for Education's basic need grant for the school places a council is
   short (new schools and its share of an expansion); Defra's flood defence grant (100% of the first
   £3m, up to £9,405 a property better protected) and property flood resilience (flood guards for
   a building at risk, in full); the county's bus shelter grant (up to £15,000).
3. Conditions are tracked: each grant holds for its asset's working life; a flood defence taken down
   early repays the rest, or stays up if its council cannot repay; once the term is up the
   conditions are met. Capital grants are one-off money in the councils' books.
4. `ec_headless grants` 13 of 13; `crates/sim/tests/grants.rs` 9, each checked to fail with its rule
   taken out. Every earlier report is unchanged (grants are off in their worlds).
5. Open G2 balance question, answered honestly: grants pay for need, not buildings. A small village
   building a whole 120-place school still pays most of it; growing a neighbour's school by the
   places it needs costs it nothing.

## Section 37: the G2 ten-year soak (G2 exit evidence; T-28 G2): merged

Merged as PR #40 (4572c06) after 1 Codex finding fixed (the gritting overlay and panel showed the
first council's salt on every road). Design, results, findings and limits: `docs/sections/g2_soak.md`.

1. `ec_headless soak` (19 of 19) runs two villages, Brookside and Thornley two kilometres west with
   its own council, with every G2 system on (shared school and fire station, first responders, the
   branch line, farm and flock, winter roads, floods, building condition, the regional economy) for
   ten villager years from three seeds, looking at everyone every hour.
2. Checked: nobody stuck, away or in the wrong district (4.07 million looks); invariants weekly;
   every yearly save loads back to the same world; year 7's save run on, and a twin without
   districts, end in the same world; a crash mid-save leaves the last good save; deaths, births,
   unemployment, hunger, councils' books and wheat in calibrated ranges; the villages trade.
3. Fourteen fixes found by the runs, each with a test that fails without it: shopkeepers in
   hospital, walking on to another shop (at most three tries a day), children coming shopping,
   stranded children fetched at once and together, a full shop's queue leaving, the first finisher
   doing the shopping, carters' shifts, crates passed to another yard or a relief carter, each
   council gritting its own roads, the bus home from the towns, owners paying for repairs.
4. The game's ground stretches under everything built (Thornley had stood over the void).

## Section 36: simulation QA (T-19; SYS-09, SYS-12, SYS-14, SYS-25; O-11): merged

Merged as PR #39 (da011fb) after 1 Codex finding fixed (a bus commuter could stop to shop in the
towns and miss the last bus home). Design, sources, results and findings: `docs/sections/t19_simulation_qa.md`.

1. `ec_headless t19` (26 of 26) runs a blank map to its first local purchase, including three
   blocked cases with reasons; the managed hamlet's second year with every system on, winter and a
   two-day burst main cutting its road to the region, beside a twin without it; and four other
   Brooksides over ten villager years, checked against calibrated ranges (life table deaths,
   England's fertility 2016-2024, ONS unemployment, UK hunger, Defra wheat, the parish's ordinary
   books).
2. Recovery (O-11): the first crate 34 minutes after reopening, the shelves back to 90% of the
   twin's in 27 hours, work in the towns back the first morning, no hunger from a day after.
3. Five fixes found by the runs: a late-shift parent shops before every shop shuts; bus and train
   commuters buy food in the towns; a relative who helps with the school run comes before the last
   parent leaves for work; people in hospital are fed there; an adult who lives in a home can mind a
   child visiting it. Six new tests.

## Section 35: a branch line and commuter trains between two villages (SYS-10 rail; T-06): merged

Merged as PR #38 (5000e77) after 3 Codex findings fixed (a section of line and a road touching end to end is a level crossing;
the bus when someone can pay its fare and not the train's; people a full train leaves behind in the
towns decide again at once). Design, sources, results and limits: `docs/sections/sys10_rail.md`.

1. A railway (`BuildRailway`, Shift+R) is built a section at a time from the main line at the map's
   edge. It goes over roads, paths and brooks on bridges (or they go over it), never on the level,
   and never through a building or a field. The Department for Transport pays, not the parish.
2. Stations (`ec.station`, named after their village) are served once the line passes the platform.
   The train company then runs an hourly two-car train from the towns, 06:10 to 21:10 (Sundays 09:10
   to 18:10), calling at each station out and back: 166 places, £5.09 a journey, children half.
3. Villagers with no car going to the towns take the bus or the train, whichever is sooner; adults
   on their own within the villages take it when it beats walking by five minutes. They wait in the
   order they came, board while there is room, pay, ride and get off; a save aboard loads the same.
4. 3.5% of trains are cancelled (ORR), known when they leave the towns; a train can be cancelled or
   short-formed by command (`DisruptTrain`). Those left behind by a cancelled or full train decide
   again from the platform: the next train, the bus, walking, or giving up after 75 minutes.
5. Report 16 of 16 (`ec_headless rail`): the line and its refusals, an apprentice commuting from
   Thornley, two neighbours to the towns, Brookside's commuters, two days, cancelled, full and
   short trains, four natural weeks. 24 new tests.

## Section 34: 999 calls, the county's ambulances and shared first responders (SYS-11 shared services; T-08 part 3): merged

Merged as PR #37 (dd66fc9) after 2 Codex findings fixed (a worker taken ill at work is clocked off,
and back on shift if treated there; someone taken ill at a bus stop, or walking away from one, leaves
the queue). Design, sources, results and limits: `docs/sections/sys11_ambulance.md`.

1. Villagers can be taken ill and call 999 (`SetMedical`, on in new games), at England's rate of
   ambulance incidents spread over the village's 28-day year: advice on the phone, or categories 1
   to 4 answered by the county's ambulances from the towns at England's mean response times;
   treated where they are, or taken to hospital, seen or admitted, and brought home.
2. A council can run a community first responder scheme (`SetFirstResponders`, F11): up to four
   volunteers in each village it covers, one evening a week each, with kit and upkeep at real
   parish-council prices. The volunteer on duty walks to category 1 and 2 calls and stays until the
   crew come.
3. Another council's villages can be covered (`ShareResponders`, Shift+F11), that council paying an
   agreed share of what the scheme spends each week.
4. Road closures: the ambulance waits on the county road at the edge of a cut-off village and goes
   in when a way opens; the village's own volunteer still gets there on foot. A patient coming home
   from hospital waits the same way.
5. Report 11 of 11 (`ec_headless medical`): one Netherby evening call several ways (no scheme,
   Brookside's alone, shared, cut off), a weekday morning with nobody on duty, two paydays and
   Netherby's share, a natural week, and a save mid-call. 18 new tests.

## Section 33: a shared fire station after a road closure (SYS-11 shared services; T-08 part 2): merged

Merged as PR #36 (14d7087) after 3 Codex findings fixed (a fire drawn before fires were turned off no
longer starts; a firefighter waiting at the station for the engine is held there; crew pay a council
could not afford is paid on a later Friday). Design, sources, results and limits:
`docs/sections/sys11_fire.md`.

1. Homes can catch fire (`SetFires`), at England's rate of dwelling fires spread over the village's
   28-day year; how far a fire goes depends on when the first engine arrives (the published shares
   at the average response), with damage, the insurance excess, and a caravan on the drive while a
   home is put right.
2. A village fire station (`ec.fire_station`, £1,118,080 with its engine) is crewed by up to eight
   villagers on call who live within five minutes' walk. They are paged from wherever they are, walk
   in, and four go; they are paid the NJC on-call rates by the station's council. Two parents at home
   with young children are never both paged. Otherwise the county's engine comes from the towns.
3. Another council's villages can be covered (`ShareStation`, F8 on a station), that council paying
   an agreed share of the station's pay each week.
4. Road closures: the engine goes round by another way, or the county's engine waits at the edge of
   the village and goes in when a way opens. Children cut off from their school keep their places
   and stay home until the way opens (before, they lost their places).
5. Report 10 of 10 (`ec_headless fire`): one evening fire four ways (roads open, link shut, no
   agreement, village cut off), the working-day gap in on-call cover, pay and Netherby's share, and
   a save mid-call. 10 new tests.

## Section 32: a school shared between two villages (SYS-11 shared services; T-08 part 1): merged

Merged as PR #35 (2d23c7f); Codex had no findings. Design, sources, results and limits:
`docs/sections/sys11_shared_school.md`.

1. A council can keep places at its school for another village's children (`ShareSchool`, F8 on a
   school in the game); that village's council pays for them every week, £8.81 a place by default
   (the DfE's cost of a new place over a 50-year building).
2. At a shared school each side's places are its own: a child gets the next one only when their side
   has one free and nobody on it has waited longer. The rest wait in line, at home, told why.
3. An expansion (`ProposeSchoolExpansion`) is priced at £22,897.55 a place and shared by places. The
   school's council proposes it; a partner with a share must agree (`DecideSchoolExpansion`, Shift+F8
   / Ctrl+F8). Declined, nothing changes and the agreement goes on; agreed, both pay, the places open,
   a teacher's post is added and the next in line get places.
4. Report 9 of 9 (`ec_headless shared`): the same proposal declined and agreed, side by side, with
   waiting list, charges and both ledgers. 6 new tests. With no agreement nothing changes.

## Section 31: a second village with its own council (SYS-01 two settlements; G2): merged

Merged as PR #34 (950b841) after 2 Codex findings fixed (a council founded while public works were
not in Management gets its start-up grant on the return; unpaid rent carried into another village
is still paid to the council it is owed to). Design, results and limits:
`docs/sections/sys01_villages.md`.

1. Found a new village anywhere on the map (`FoundVillage`, F7 in the game), with its own parish
   council or looked after by the first village's. The village already there keeps everything it
   had and can be named (`RenameVillage`).
2. New buildings and roads belong to the village whose centre is nearest when they are built, and
   stay with it even if a nearer village is founded later.
3. Each council collects rent, council tax and business rates from its own village, gets the grants
   for its school and surgery, pays its staff, road upkeep and public works there, and is paid the
   builders' levy. A new council in Management gets the county start-up grant.
4. The boundary stops nobody: one road network, shops, school and bus for everyone.
5. Report 10 of 10 (`ec_headless villages`): Netherby and Upcote built beside Brookside, who pays
   for what, newcomers paying the right council, books reconciling, save and load. With one village
   nothing changes (every earlier report unchanged against main). 8 new tests.

## Section 30: ice and snow on the roads (SYS-13 part 5; T-09 part 7): merged

Merged as PR #33 (b2641a6) after 1 Codex finding fixed (a road built or split in deep snow now
closes at once, not at the next weather step). Design, sources, results and limits:
`docs/sections/sys13_winter.md`.

1. Winter roads (`SetWinterRoads`): the roads and pavements are dry, wet, icy, slushy, snowy or deep
   in snow with the weather, worked out every half hour. A road is colder than the air on a clear
   night, so it can frost over while the air is above freezing.
2. On ice and snow people walk and drive more slowly and brake with less grip. Deep snow (15 cm)
   closes the untreated roads to traffic, not to people on foot.
3. A parish gritting route (`GritRoad`, F6 in the game): a gritter salts it at six on a frosty
   forecast and every three hours in snow, ploughing as it goes. A run is priced from Suffolk's
   real spending (£19.35 a km in 2026 money) and paid by the parish in Management.
4. Report 12 of 12 (`ec_headless winter`): three winters with and without gritting; who pays; a
   snow day that shuts the lanes while the gritted streets stay open; braking on each surface.
   10 new tests. Every earlier report unchanged except one new era entry.

## Section 29: flood defences (SYS-13 part 4; T-09 part 6): merged

Merged as PR #32 (b20600d) after 2 Codex findings fixed (a way that only grazes a defence's corner
no longer counts as crossing it; the game's meadow picture no longer overflows with many defences).
Design, sources, results and limits: `docs/sections/sys13_defences.md`.

1. Flood walls and flood banks drawn as lines on the ground (`BuildFloodDefence`), priced from the
   Environment Agency's unit costs and built as public works. A defence holds the brook back from
   the land behind it to its top, or only to the ground at an open end (water goes round): tie its
   ends into higher ground or close it into a ring.
2. Over the top, the land behind floods; as the brook falls back it drains, with nothing left
   standing. Ways behind a defence stay open; a road across it has a flood gate.
3. Flood guards (`FitFloodGuards`): door guards and airbrick covers keep water out of a ground floor
   until it stands 60 cm against the walls.
4. Report 13 of 13 (`ec_headless defences`): Water Lane dry behind a 1 m wall through the storm that
   flooded 5 places; the same wall stopping short holds nothing; a low wall over-run by a bigger
   storm; flood guards; a field of wheat kept dry behind a flood bank.

## Section 28: building history and condition (heritage part 3; SYS-14 part 1): merged

Merged as PR #31 (12a9832) after 1 Codex finding fixed (a flood in a two-home building renewed the shared kitchen and wiring twice; now once per building per flood). Design, sources, results and limits: `docs/sections/sys14_condition.md`.

1. Every building has a record from the day it goes up: when and by whom, its style (a look, not a
   claim to age), its parts (walls, roof, windows and doors, boiler, wiring, kitchen, bathroom),
   who keeps it up, what has been spent and its history. Buildings standing when records begin are
   surveyed as found.
2. Parts last the Decent Homes Standard's lifetimes, in villager years; the night after one comes
   due its owner replaces it (a business its premises, the parish the homes it lets and its public
   buildings, the diocese the church), billed at a thirteenth of the 2026 trade price because a
   villager year has four weeks of rent. A job nobody can pay for waits, with the reason.
3. A part a year past its life fails: damp or cold homes take from their people's wellbeing; homes
   with old key parts are not decent. Flood repairs leave a new kitchen and wiring.
4. `ec_headless condition`: 17 of 17 over ten villager years (built new; as found and kept up, the
   parish spending 29% of its rent; four years of no parish repairs, then recovery). 9 new tests.
   Every earlier report and save unchanged.

## Section 27: calendar years, eras and money of the day (heritage part 2; SYS-15 schema; G1 decision 1): merged

Merged as PR #30 (ce40229, 12 December 2026) after two review findings fixed (the bus stop fare
and a past harvest now read in the money of their year). Design, sources, results and limits: `docs/sections/sys15_eras.md`.

1. A world can have a calendar (a new game village starts in 2026; `--year` and `--relaxed` pick
   another): dates read "Spring 2026", graves "died 2029". Each year falls in one of the PRD's eras.
2. Every definition (43: buildings, roads, signs, crossings, lights, crops, stock, services and
   institutions) carries the first year it existed. Historical mode builds nothing before its
   time and starts no earlier than 2016; relaxed mode allows 1988 on as a creative choice; era
   lock holds the year.
3. The books stay in 2026 pence; everything people read is in the money of the year, by the ONS
   consumer prices index. `ec_headless eras`: 13 of 13. 8 new tests. Every earlier report and save
   unchanged.

## Section 26: funerals and the churchyard (heritage part 1; SYS-08, SYS-14; G1 decision 6): merged (PR #29, 6250c4a)

Merged 12 December 2026 after one review finding fixed. Design, sources, results and limits: `docs/sections/sys14_funerals.md`.

1. A parish church can be built (B; paid for by the diocese, so free to the parish). With funerals
   on (a new game village has them on), everyone who dies has a funeral about three weeks later at
   the parish church, or in the towns with no church. Their family go, taking the day off work.
2. One in five is buried, in the churchyard if there is room (beside a partner who lies there),
   with a numbered grave that keeps their name; the rest are cremated in the towns. The estate
   pays, through the ledger.
3. `ec_headless funerals`: 12 of 12 over ten villager years in the 150-home lifecycle town
   (27 funerals; 43 of 44 family there). 5 new tests. Every earlier report and save unchanged.

## Section 25b: food from the towns (SYS-09, SYS-10): merged

Merged as PR #28 (097f084, 12 December 2026); Codex found nothing. Design, figures, results and limits: `docs/sections/sys09_towns_shopping.md`.

1. With the regional economy on, a household moving in brings a first shop from the towns (up to three
   days' food, as far as its savings go), and someone driving home from work in the towns with the
   household's shopping still to get stops at a supermarket there (20 minutes, £4.40 a unit).
2. In the Section 25 report village, going hungry fell from 232 person-days to 55; the rest are the 11
   people whose households arrived with no savings, until their first payday.
3. `ec_headless regional`: 17 of 17. 3 new tests, and a part 1 save loads and runs on. Every earlier
   report and save unchanged.

## Section 25: the regional economy, part 1 (SYS-08, SYS-09, SYS-10; G1 decisions 5, 7, 9): merged

Merged as PR #27 (6c05646, 12 December 2026) after 1 Codex finding, reproduced and fixed (retired newcomers who drove in with their own car were told they had no way to the towns' GP). Design, figures with sources, results and limits: `docs/sections/sys09_regional_economy.md`.

1. Households move in on their own once the regional economy is on (a new game village has it on):
   new homes within reach of work are taken as soon as they are finished, a home that falls empty is
   re-let after the usual gap between tenants (24 days, 44 game hours), and where no work is within
   reach only retired people come. `N` now closes the village to newcomers.
2. Newcomers bring savings from the FCA's spread and none, one or two cars by the rural spread
   (Defra). Each car is driven in from the towns by its driver and parked at home; the rest walk in
   from the boundary. A car that is nobody's commuter car takes the household's adults to the towns
   (the towns' GP, for example) instead of the bus.
3. Most working newcomers move with a job in the towns (ONS: 4.6% unemployed) and start it the day
   after moving in. There is no longer a cap of one post in the towns per four homes: those looking
   for work with a way there find a post at the UK rate (27.8% a quarter, Bank of England), and the
   village panel shows who is looking and what keeps the rest from it.
4. `ec_headless regional`: 15 of 15. 9 new tests. Every earlier report and save unchanged with it off.

## Section 24: public works and the parish's budget (SYS-09, SYS-16; G1 decision 3): merged

Merged as PR #26 (dce4040, 11 December 2026) after 2 Codex findings, both reproduced and fixed (lights for a junction that is not there were a crash in the price quote; hardware fitted while works were off is now remembered when they are switched on, so it is free to put back). Design, prices with sources, results, questions and limits: `docs/sections/sys09_public_works.md`.

1. Building costs money once a parish keeps a budget. In Management the parish pays for its public
   works (roads by kind and length, bridges by deck area, zebra and signal crossings, traffic lights,
   the school, the surgery, bus stops) from its own account; a work it cannot afford is refused whole,
   with the reason, in the preview too. No debt yet.
2. Homes, shops and other private buildings cost the parish nothing; their builders pay it an
   infrastructure levy (Cotswold District's 2025 CIL rates). A new game village starts in Management
   with a £3,000,000 county start-up grant; `--creative` keeps building free through an explicit,
   tagged subsidy. Lights and crossings once fitted are free to put back.
3. Prices from published 2024 to 2026 UK figures (Glasgow road bond rates, Cambridgeshire crossings,
   a Wigan signal scheme, school and health centre benchmarks); the bridge deck price and the grant
   are provisional.
4. `ec_headless works`: 12 of 12. 8 new tests. Every earlier report and save unchanged with works off
   (only the T-07 report's parish lines print money with thousands separators). Village and junction
   panels show the books and prices.
5. G2 balance question: a village's own surplus would take 42 years to pay for a school; the
   recommendation is county and government grants for named projects with the regional economy.

## Section 23: giving up waiting to cross, and walking round to the junction (G1 decision 8): merged

Merged as PR #25 (8e220ca) after one review finding (the one-minute check now counts waits given up). Design, results, limits: `docs/sections/sys27_walk_round.md`.

1. Someone who has waited 60 s to cross a street between junctions looks once along that road for
   the nearest junction (up to 250 m each way) and walks round to cross there, if it adds at most
   200 m and crosses fewer roads between junctions. Otherwise they keep waiting.
2. The rest of the walk is laid out from the side of the road they stand on; the walked part stays.
   People walking together walk round together. The person panel says where they are going to cross.
3. T-30 under traffic lights: worst walk lost 222 s down to 98 s, mean 22.4 s to 8.7 s; T-30 now 64 of
   64 with a new check per control (nobody waits over a minute between junctions).
4. Regression: only T-30 with lights and T-31 G2 part 4's red-light run changed (one person walks
   round). 4 new tests in `crates/sim/tests/replan.rs`.

## G1 decisions (11 December): every recommendation accepted

Kevin accepted all 13 recommendations in the G1 review pack. They are recorded, with where each
lands in the build, in `docs/decisions/G1_decisions.md`; the engine choice (our own sim in Rust,
Bevy as a replaceable renderer, replaced only on a measured bar) is `docs/decisions/ADR-0001-engine.md`.
G1 stays open for the T-11 playtest with fresh players and Kevin's call.

## Section 22: flood water into buildings (SYS-13 part 3, T-09 part 5): merged to main (PR #23)

Branch `water/buildings`. Design, numbers, sources, limits and evidence: `docs/sections/sys13_flood_harm.md`.

1. With flood harm on, water standing at a building gets in once it is deeper than the floor
   stands above the ground (150 mm); only ground floors flood.
2. Damage by depth and floor area (a cottage at 60 cm is the ABI's average £30,000 claim); owners
   pay the excess (£250 a home, Flood Re), a shop's stock is spoiled; all through the ledgers.
3. Drying out and repairs take three months and more (13 real days to the village's day); water in
   again starts them over, one claim. Saved as an optional `damage` chunk.
4. Families stay upstairs, then live in a caravan on the drive; nobody moves into a home under
   repair. Shops, workplaces, schools and surgeries shut: nobody plans to go, whoever is in goes
   home, anyone arriving is turned away. People kept from home by flood water wait and go as soon as
   the way clears, instead of staying out overnight.
5. `ec_headless t09e`: 14 of 14. 10 new tests (two from review: a school flooding with pupils in
   it, a surgery flooding with appointments booked). Game: flooded buildings muddy, pale while repaired,
   caravans on the drives, building and village panel lines. Every earlier report and save unchanged.

Not yet: flood banks and defences, harm to roads and crops beyond closures, weather on the roads.

## Section 21: pasture and sheep (SYS-12 part 2, T-09 part 4): merged to main (PR #22)

Branch `farms/sheep`. Design, numbers, sources, limits and evidence: `docs/sections/sys12_sheep.md`.

1. A bare field goes down to grass (`SetFieldUse`, April to September, £375/ha) or a pasture is
   ploughed up again; grass grows gram by gram by AHDB's curve for England and the village's own
   weather (snow, cold, dry or waterlogged ground, flood water), with die-back of old grass.
2. Every sheep is its own animal: bought shearlings and rams (`BuyFlock`, 14 ewes a hectare at
   most), born lambs, each sold or dead with its day and reason; a `Sheep` ledger in head and a
   `Hay` ledger in kg, both checked by the invariants.
3. Each eats its AHDB allowance for its stage of the year, grazing to 1,200 kg DM/ha, then hay
   bought by the tonne (no money, a short flock and slower lambs).
4. Farm workers look round the flock daily (three-hourly at lambing; the farmer from home on
   Sundays) and drive it on foot along the roads between pastures when the grass runs down, when
   flood water stands on it, or when told (`MoveFlock`).
5. The year: culls and replacements in September, rams in October, scanning, lambing 145 days after
   conception in March and April, lambs sold at 40 kg. `ec_headless t09d`: 16 of 16 (a year
   watched minute by minute, five years on, a winter flood, split runs). 9 new tests. Game: pastures
   coloured by their grass, every sheep drawn, G/K/M with a field inspected. Every earlier report and
   save unchanged.

Not yet: lorries for hay and stock, sheep in the traffic, shearing, cattle, flood harm to houses.

## Section 20: farms, fields and winter wheat (SYS-12 part 1, T-09 part 3): merged to main (PR #21)

Branch `farms/fields`. Design, numbers, limits and evidence: `docs/sections/sys12_farms.md`.

1. A farmyard (farmer and farm hand) works fields drawn as shapes (`AddField`), each with a gate onto
   a road, lane or yard; refused, saying why, over roads, buildings, brooks or other fields.
2. Every field grows winter wheat by the village's own weather: up after 150 °C days, flowering and
   ripe by warmth and daylength, losses for waterlogged or dry ground, rain on the ripe crop and late
   sowing; with flood harm on, standing water kills it where it stands for four days.
3. The hands walk out to sow and harvest only when it is light, dry overhead and the ground workable,
   and walk back when it stops; while a field waits it says why.
4. Seed, fertiliser and sprays are bought before sowing (£600/ha; no money, no sowing), the grain is
   stored kilo by kilo and sold to the towns (£205/t); every kilo and penny in the ledger. A field
   keeps its land: roads, buildings and brooks are refused where it lies (footpaths may cross).
5. The game shows each field coloured by its crop, the work going row by row with the hands in it,
   hedges and gates, and the squares the water killed; H draws a field. `ec_headless t09c`: 12 of 12
   (a usual year, a wet autumn, a spring flood with flood harm on and off, split runs). 11 new tests.
   Every earlier report and save unchanged.

Not yet: pasture and sheep, other crops, farm traffic on the roads, grain to the village shops.

## Section 19: brooks, water levels and floods (SYS-13 part 2, T-09 part 2): merged to main (PR #20)

Branch `water/brooks`. Design, numbers, limits and evidence: `docs/sections/sys13_water.md`.

1. A brook (`AddBrook`) takes the water the weather drains off its catchment every half hour, through
   quick, slow (limestone) and spring stores; its depth follows from its flow (Manning's rule), over
   its banks onto the meadow. Every litre is accounted for.
2. A way across at ground level is a ford, a raised one a bridge whose ends can flood. Nothing can be
   built in a brook.
3. Flood harm (`SetFloodHarm`, on in a new game village): 3 cm of water closes a way to people on
   foot, 15 cm to vehicles (gov.uk and Environment Agency figures); routes go round, drivers turn off
   before it, trips with no way round are given up saying why, and people already on their way go
   another way or turn back. It opens again when the water goes down. Off, the water stops nobody.
4. The game shows the brook, the flooded meadow, water over the ways and a post where a way is
   closed; a new village starts with Mill Brook along the south of the map.
5. `ec_headless t09b`: 13 of 13 (20 villager years of the brook, and Brookside, 102 people either side
   of it, through a wet winter morning, a big flood and being cut off). 11 new tests. Every earlier
   report and save unchanged.

Not yet: floods harming houses, people or crops; drainage and flood defences; ponds and rivers.

## Section 18: weather, seasons and the ground (SYS-13 part 1, T-09 part 1): merged to main (PR #19)

Branch `weather/seasons`. Design, numbers, limits and evidence: `docs/sections/sys13_weather.md`.

1. The weather is worked out every half hour from the seed and what came before: spells by season,
   temperatures from Oxford's averages through the day, snow at 1 °C or below, mist on calm damp
   nights, sunrise and sunset for each day with the clock changes.
2. The top of the ground holds water: rain soaks in, sun and wind dry it, the surplus drains (kept for
   the brooks), snow lies and melts. Every drop is accounted for.
3. Deciding at the door: heavy rain or snow keeps people in from the pub, church or an afternoon with
   family (rain only those who would rather be at home); nothing they must do waits for the weather.
4. `SetWeather` (on in a new game village, off in older worlds: every earlier report and save
   unchanged) and `HoldWeather` (creative); the game shows night, the sky, mist, rain and snow, with a
   look-only preview (O).
5. `ec_headless t09`: 16 of 16 (20 villager years of climate, the paired village's year, one evening
   under five skies). 7 new tests.

Not yet: weather on the roads, heating, crops and grazing (brooks and floods: Section 19).

## Section 17: red lights, zebras and people crossing as police evidence (SYS-27 COL-04, T-31 G2 part 4): merged to main (PR #18)

Branch `sys27/controls`. Design, numbers, limits and evidence: `docs/sections/sys27_controls.md`.

1. A fixture hook makes one driver ignore the controls: through a red light or crossing lights on red,
   past someone at a zebra or crossing. Every time, the breach is recorded with who was on the crossing.
2. A collision within 20 s with one of those people follows from it: the police find the driver at
   fault on that alone. Red light: dangerous driving; zebra or crossing: careless. A death is an arrest.
3. The crossing check allows a vehicle over people on a crossing only on a recorded breach.
4. Bug fixed from Section 14: people crossing a street waited for vehicles held at a collision scene as
   if they could move off, so a held queue kept them at the kerb until it cleared.
5. `ec_headless t31g2d`: 8 of 8 on the T-30 busy crossroads (red light, crossing lights, zebra,
   unmarked crossing, the same driver obeying, a red light with nobody there, splits). 5 new tests.
   Every other report and save unchanged.

Not yet: people crossing against the lights, vehicles hitting each other, a calibrated rate of
rule-breaking, enforcement without a collision.

## Section 16: going round a collision, and help from the next county (SYS-27 COL-03, T-31 G2 part 3): merged to main (PR #17)

Branch `sys27/diversions`. Design, numbers, limits and evidence: `docs/sections/sys27_diversions.md`.

1. While a scene is open its road is blocked to traffic. Drivers who can still turn off before it, and
   have another way, go round: when it happens, at each junction while it stays open, and a drive
   planned meanwhile goes round from the start. Anyone with no other way waits behind the cordon.
2. The ambulance, police, van and truck are never sent round (emergency access kept); buses keep to
   their stops.
3. When a 999 call has waited 10 minutes with every county ambulance (or the police car) busy, the
   next county sends one: 25 minutes to the village, the scene, the towns, then 30 minutes back to its
   own county. The county's own vehicles still go first and bring people home.
4. Bug fixed from Section 14: a change to the roads while a crew was at a scene stopped the scene ever
   clearing.
5. `ec_headless t31g2c`: 10 of 10 (going round saves 35 min; the third ambulance 38 min instead of 87;
   a second police call answered by the next county in 38 min). 3 new tests. Part 1 still 23 of 23,
   part 2 unchanged, every report with harm off unchanged.

Not yet: police turning back a queue already waiting, buses going round (red-light and zebra faults came in Section 17).

## Section 15: who was at fault, arrest and the seized car (SYS-27 COL-04, T-31 G2 part 2): merged to main (PR #16)

Branch `sys27/accountability`. Design, numbers, limits and evidence: `docs/sections/sys27_accountability.md`.

1. Evidence is taken at the moment of impact: the car's speed and the limit, braking, and how far away
   it was when the person or dog stepped out.
2. The police decide when they finish at the scene: too fast (and from the limit it would have
   stopped), not looking (no braking with room to stop), speeding that did not cause it, or
   unavoidable. Rules are fictional data in the save.
3. A driver at fault when someone is killed is arrested, held in custody in the towns for 8 to 20 hours,
   released under investigation and driven home. Their car is seized: a recovery truck takes it to the
   police compound and brings it back 7 to 14 days later; meanwhile nobody can drive it.
4. A serious injury or a dog killed by a driver at fault, or speeding that did not cause it: reported,
   not arrested. Unavoidable: no further action.
5. `ec_headless t31g2b`: 14 of 14 across five scenarios plus splits and saves. 3 new tests. Part 1 still
   23 of 23; every report with harm off is unchanged.

Not yet: red-light and zebra faults (drivers always obey them), courts, buses or taxis home from
custody.

## Section 14: what a collision does, and the emergency services (SYS-27 COL-02/03, T-31 G2 part 1): merged to main (PR #15)

Branch `sys27/emergency`. Design, numbers, limits and evidence: `docs/sections/sys27_emergency.md`.

1. `SetHarm { on }` (journaled, off by default; new `--blank` and `--families` games turn it on). With it
   off a contact is recorded exactly as at G1. Every earlier save and hash is unchanged.
2. An impact's outcome (minor, serious, killed) is drawn once from the speed and the age of whoever was
   hit, on the published curves (Tefft 2011). Dogs too.
3. One case per collision. The person or dog is down where they were hit; the car stays; traffic holds
   30 m back. The driver calls 999 a minute later for what the casualties need.
4. Two ambulances, a police car and an animal rescue van are real vehicles from the towns: they get
   going, drive the county road on blue lights and the village roads to the scene. If none is free, or a
   road is closed, the call waits and says why.
5. Minor injuries are treated at the scene; serious ones go to hospital for 3 to 10 days and come home by
   ambulance; a death is recorded once in the lifecycle and the family are told. Dogs go to the vet.
6. `ec_headless t31g2`: 23 of 23 across ten scenarios (response 16:51 min; hospital 10.2 days; the third
   ambulance 87 min when three are hurt; road closed 14 min). Same hash however the run is split or
   saved. 7 new tests. Vehicles, people lying in the road and panels in the game.

Not yet: who was at fault (COL-04), rerouting round a scene, mutual aid, carers for children whose adults
are in hospital.

## Section 13: a village GP surgery (SYS-11 part 1): merged to main (PR #14)

Branch `sys11/surgery`. Design, numbers, notes and evidence: `docs/sections/sys11_surgery.md`.

1. "Doctors' surgery" with a GP and a receptionist; villagers take the posts. The NHS refunds the
   parish the staff's wages exactly.
2. `SetHealthcare { on }` (journaled, off by default; new `--blank` and `--families` games turn it on).
   Every earlier save and hash is unchanged.
3. People need a GP now and then by age. The receptionist books at 08:05 on weekdays into the first slot
   that fits the patient's day (after work or school, in the day, during their own shift at the surgery,
   or a day off) and the GP's hours; the visit is a real trip in the household's plan.
4. Seen only if patient and GP are both in the room; otherwise missed with a reason and booked again.
   No surgery within half an hour's walk: adults go to the towns' practice by car or bus; children wait,
   with that reason.
5. `ec_headless gp`: 22 of 22 across four 28-day runs, read minute by minute (village 22 of 24 seen,
   dense district 523 of 919 seen with one GP and the wait shown). 7 new tests. Surgery and person panels
   in the game.
6. Fixed on the way: nobody takes a job that would leave a young child alone at home in the day (a GP was
   hired and never came in); a parent goes straight from the school gate to the surgery with all the
   children; school places are handed out before jobs.

Not yet: emergencies, the hospital, shared services (T-08), children taken to the towns' practice, a
second GP or locum, any effect of illness on wellbeing.

## Section 12: real travel between districts, with exact resident state (T-28 G1): merged to main (PR #13)

Branch `g1/t28-districts`. Design, numbers, G1 notes and evidence: `docs/sections/t28_districts.md`.

1. `SetDistricts { metres }` (journaled) splits the map into square districts 50 m to 5 km across, plus
   the region beyond the map. Off by default; a world without districts saves exactly as before.
2. Everyone belongs to the district they are in. On the second they cross, the district they leave packs
   their record and the next unpacks it; the two are compared field for field and the world runs on the
   copy. Handoffs are numbered per person, so one delivered twice is applied once.
3. Crossings are found by looking at each person only when they could first reach a district edge: 515
   looks per person-day instead of 86,400.
4. Saves carry each district's checkpoint; loading names the district whose people do not match.
5. `ec_headless t28`: 37 of 37 across the village, the dense district and the ten-year village (15,195
   handoffs, none wrong, none late, no record changed). The day comes out the same with no districts or
   districts 100 m, 250 m or 1 km across, second by second or in one go, and through a save made on a
   crossing. 6 new tests. All earlier reports are unchanged.
6. Fixed on the way: after loading, people were looked at from the next event rather than the save, so
   handoffs in between were logged late.

Not yet: districts on their own threads, vehicles and stock handed over in their own right, reconciled
transfers and recovery after an interrupted handoff (T-28 G2). Districts cost about 5 times the day's
wall time in the dense district; the looks need the route, not a straight line, before scale work.

## T-11 G1: the first-session playtest, ready for players: merged to main (PR #12)

Branch `g1/t11-playtest`. Facilitator kit and record sheet: `docs/playtest/T-11_G1_kit.md`.
Evidence: `evidence/t11/`.

1. `cargo run --release -p ec_game -- --playtest management|creative` starts a hamlet built from a blank
   map with the ordinary commands (village street, carrier's yard, pub, school, workshop, five households,
   11 people) and no shop. The task the facilitator reads out is in the kit.
2. Management: when the first crate for the player's shop leaves the county road, the water board closes
   a street the cart needs for 8 game hours (a new journaled command, `ScheduleWorks`). The cart stops
   with the crate on it; the delivery panel and the shop panel give the reason; any cart way round lets
   the same cart take the same crate on.
3. In the game: click a handcart or press `I` on a shop or yard for the delivery panel (crate, hold,
   where the cart is, the way ahead, its history); `F` follows a person or the handcart.
4. The session record (`out/playtest_<preset>_<time>.md`, `F10`, also rewritten at each task) holds what
   T-11 asks for: first placement, first effect, each task with real and game time, the cause on screen,
   the player's change, the cart moving again, the stock arriving, every refused command, and a section
   for the facilitator.
5. `ec_headless t11`: a scripted rehearsal of both presets at a modelled pace, 23 of 23. The crate reaches
   the shelf at 10:55 (Creative) and 12:26 (Management), inside the 15 to 20 minutes; the cart's time on
   the road reconciles to the second; save/reload and journal replay end on the same hash.
6. A held cart now says where it is by its roads ("where Road 2 meets Service lane 1") instead of
   "doorstep". All earlier reports (acceptance, T-04, T-05, T-07, T-22, T-30, T-31, life) are unchanged.
   7 new tests.

Not yet: fresh players (G1 needs people, not a script), moving a placed building (G3 editing tools).

## Section 11: shops with homes above them, timed stairs, mid-trip replay (T-22 G1, T-04 G1): merged to main (PR #11)

Branch `g1/prep`. Design, numbers, G1 notes and evidence: `docs/sections/g1_structure_replay.md`.

1. Stairs take 10 s a storey (13 m of level walking each); someone on the stairs is part way up them, and
   the person panel says so. The village shop's flat now has a stair (its door was at street level).
2. Three read-only audits: ways cross only at a junction or one over the other; upstairs homes are reached
   only by stairs a storey at a time; shops and the homes above keep separate occupants, doors and books.
3. The paired reference worlds, both built by ordinary commands: a village (90 people) and a dense
   district (3,244 people), each with shops with homes above, a bus stop and a footbridge.
4. T-22 G1 (`ec_headless t22`): 20 of 20, including every walk down from upstairs checked at each landing
   (5,471 checks in the district), the older fixture worlds, and six faults put in by hand all caught.
5. T-04 G1 (`ec_headless t04`): 7 of 7. People caught on the stairs, walking, on the bus and driving to the
   towns are saved, loaded and replayed from the journal; all three copies agree every second and at the
   end of the day.
6. The G0 village is now fixture v2: the audit found its flat had no stairs and Mill Lane ran through a
   house. Acceptance 23 of 23, hash 9dbdd319df11ba21 -> c0ff95a6546aab60. T-05 15 of 15, T-07 14 of 14
   (hashes moved: stairs), T-30 and T-31 unchanged. 7 new tests.

Not yet: lifts. (T-28 G1: Section 12.)

## Section 10: people, dogs and vehicles take up real space (SYS-27 COL-01, T-31 G1): merged to main (PR #10)

Branch `sys27/contact`. Design, numbers, G1 notes and evidence: `docs/sections/sys27_contact.md`.

1. Bodies: cars (4.2 x 1.8 m) and the bus (11 x 2.5 m) in the left-hand lane, turned the way they face,
   at their height on bridges; people and dogs with a size. People walk on a pavement on one side of each
   street, from their own front door's side, and cross between junctions only where they must, by a
   cautious gap.
2. Contact checks in sub-steps (nothing moves more than 0.25 m between them), only against vehicles that
   can reach someone in the road; different levels never touch. Same result tick by tick, in one jump or
   through a save.
3. Drivers brake for someone in the road (1 s to react, then a firm stop or the hardest braking) and wait
   until the road is clear. Incidents record time, place, speeds, cause and whether harmless; injury and
   response are G2.
4. Dogs: one household in four brings one; it goes out on a lead with a grown-up to the pub or family.
5. Builder: real-size cars (amber while braking), dogs, contact rings, contact lines in the village panel,
   the dog in the household panel. New optional save chunks `contact` and `dogs`; Section 9 saves load
   with people still waiting at the kerb.
6. T-31: 12 of 12 checks. T-30: 60 of 60 (people now start from their doors, so they cross more roads;
   two checks reworded, see the section doc). 12 new tests. T-05 15 of 15, T-07 14 of 14 (hashes moved:
   dogs), frozen G0 fixture unchanged (9dbdd319df11ba21). Ten-year town 3.8% more work than main.

Not yet: re-planning a walk to cross at the lights, what a contact does to someone (G2), parking,
vehicle-to-vehicle contact.

## Section 9: people on foot at junction crossings: merged to main (PR #9)

Branch `sys02/crossings`. Design, numbers and evidence: `docs/sections/sys02_crossings.md`.

1. People walking through a junction cross the fewest roads they can (keep left, prefer the side road),
   wait at the kerb 3 m back and are clear 3 m beyond.
2. Unmarked crossings: wait for a gap in straight-on traffic; drivers turning in or out give way to them
   (Highway Code H2). Zebras: people walk on and drivers give way. Signal crossings: the green man, from
   pedestrian lights of their own or a green-man stage (all red) in a junction's traffic lights.
3. Families wait and cross together. A wait survives saves and changes to the roads; removing a signal
   crossing releases people under the new rule.
4. Builder: amber ring for people at the kerb, green or red man on signal poles, crossing counts and the
   pedestrian lights in the junction panel, "at the kerb ... waiting for the green man" in the person
   panel. New optional save chunk `walkers`, kept only once there are vehicles, lights or signal crossings.
5. T-30: 56 of 56 checks, adding 24 people on foot at the busy crossroads under unmarked, zebra, pedestrian
   lights and traffic lights. 11 new tests. T-05 15 of 15, T-07 14 of 14, frozen G0 fixture unchanged
   (9dbdd319df11ba21). Ladder hashes unchanged.

Not yet: people at different paces. (Pavements, sides of the road and crossings away from junctions came
in Section 10.)

## Section 8: SYS-10 transport, part 2b: cars and buses at junction controls: merged to main (PR #8)

Branch `sys10/junctions`. Design, numbers and evidence: `docs/sections/sys10_junctions.md`.

1. Cars and the county bus stop at each junction's stop line and queue. Give Way and Stop signs, right
   turns giving way to oncoming traffic, no entry while a conflicting vehicle is inside or the road beyond
   is queued back.
2. Traffic lights (junction panel `L`): each arm in turn, changing for traffic like UK vehicle-actuated
   signals, resting on green when nobody else waits. Signal plans (`K`): shortest and longest green.
3. Turn bans (`M` picks a turn, `Y` bans it): cars, the bus and carts route around them; drivers on their
   way take another way. A ban that would cut off a home, a bus stop or a driver on the road is refused.
4. Builder: light heads, stop lines, queues, banned turns drawn; junction panel with throughput, waits and
   queues per arm; "stopped at ... waiting at the lights" in the person panel. New optional save chunk
   `traffic`.
5. T-30 (`ec_headless t30`): 33 of 33 checks across signs, Stop, lights, a plan change and a ban, at a rural
   T and a busy crossroads, deterministic through a save. 17 new tests. T-05 15 of 15, T-07 14 of 14,
   frozen G0 fixture unchanged (9dbdd319df11ba21). Ladder hashes unchanged.

Not yet: acceleration and lanes, costs for lights, vehicle contact checks (T-31), rail and T-06.
Pedestrian crossings followed in Section 9.

## Section 7: SYS-10 transport, part 2a: the county bus: merged to main (PR #7)

Branch `sys10/buses`. Design, numbers and evidence: `docs/sections/sys10_buses.md`.

1. A bus stop the player builds (in the build menu). The first one brings an hourly county bus from the
   towns, Monday to Saturday 06:00 to 19:00, calling at every stop it can reach by road, nearest first.
2. Villagers with no car walk to the nearest served stop, queue, board if there is a seat, pay £3 through
   the ledger (children free), ride, and get off at their stop or in the towns. A full bus leaves people
   waiting and the company puts on a second bus. A stop the bus cannot reach is skipped with a reason;
   after 75 minutes people give up, walk home, miss work and the family replans.
3. Job seekers with no car can take posts in the towns by bus. The planner and the care scheduler use the
   bus timetable, so a parent on the bus still collects the children.
4. Road removal is refused while the bus, its riders (also on a bus still on its way from the towns) or
   someone at work in the towns by bus would be cut off. Buses and riders are checked every tick with the other invariants. New optional save chunk `bus`.
5. Builder: the bus drawn on the road and at the stop, people waiting at the stop, a stop panel, "on the
   county bus ..." in the person panel, bus lines in the village and house panels.
6. 11 new tests. T-05 15 of 15, T-07 14 of 14, frozen G0 fixture unchanged (9dbdd319df11ba21). The ten-year
   run now fills all 38 posts in the towns in year 1 (17 by year 10 with cars only), with nobody left
   behind and every invariant passing. Ladder: `ladder_sys10_buses.md` (unchanged; no stops in ladder towns).

Not yet: rail and T-06, freight vans, vehicle contact checks (T-31). Bus drivers are company staff from
the towns, not villagers.

## Section 6: SYS-10 transport, part 1: cars and work in the wider region: merged to main (PR #6)

Branch `sys10/vehicles`. Design, numbers and evidence: `docs/sections/sys10_transport.md`.

1. Work in the towns beyond the map: one post for every four village homes, taken by people who find no
   work in the village and have a car (or the savings for one). Wages come from outside through the ledger.
2. Cars are real records: bought from savings, parked at home or in the towns, driven by one person,
   passed on with the household or to an heir, sold (never removed) when a household ends alone.
3. Drives follow the village roads door to door, leave the map at the county boundary and come back the
   same way. Fuel per kilometre, tax and insurance weekly, all in the ledger and the house panel.
4. Road removal reroutes or turns back drivers like walkers; it is refused while someone in the towns would
   have no road home; commuters with no road out give up their posts. Repairs keep them waiting in the towns.
5. Builder: cars drawn parked and moving, "driving to ..." in the person panel, cars in the house panel,
   cars and posts in the village panel. `EC_LOAD` opens a saved town (the life report saves its town).
6. 12 new tests. T-05 15 of 15, T-07 14 of 14, frozen G0 fixture unchanged (9dbdd319df11ba21). The ten-year
   run now shows 17 commuters and 18 cars by year 10, every invariant passing. Ladder: `ladder_sys10_cars.md`.

Not yet (part 2 and later): cars and junction controls (queues, give way, signals; T-30 G2), buses and rail
(T-06), freight vans, vehicle contact checks (T-31). Most unemployed adults in the ten-year village still
cannot afford a car; buses are the natural fix (Section 7).

## Section 5: villagers' lifecycle (SYS-08 continued): merged to main (PR #5)

Branch `sys08/lifecycle`. Design, rates and evidence: `docs/sections/sys08_lifecycle.md`.

1. A villager year every 28 game days (Kevin, 2026-12-11): seasons on the clock, birthdays, ageing.
   Leaving school at 17, retiring at 67.
2. Deaths at home by a yearly chance that rises with age. Jobs reopen, the family is told, estates pass to
   the nearest family (or the Crown), orphans are fetched by relatives or a relative arrives from the region.
3. Births to couples living together, with a parent staying home while the baby is small.
4. New couples, leaving home, waiting for a home, and moving away (walked to the regional road with a share
   of the savings). Nobody is deleted: people who died or left stay as records.
5. `ec_headless life`: ten villager years in a 150-home village, deterministic, saves continue, no child
   ever left alone. T-05 15 of 15, T-07 14 of 14, frozen G0 fixture unchanged (9dbdd319df11ba21).
6. Builder: season clock, birthdays and family history in the person panel, the year book in the village panel.
7. The nightly round was the slowest tick at 10k (5.6 ms); now 1.7 ms. Ladder: `ladder_sys08_life.md`.

## Section 4: SYS-09 village economy: merged to main (PR #4)

Branch `sys09/economy`. Design, calibration and evidence: `docs/sections/sys09_economy.md`.

1. Businesses separate from premises (shop, pub, workshop, carrier's yard), each with an account, a
   proprietor who takes drawings, and employees. The parish runs the school.
2. Wages for time actually worked, paid Fridays at 18:00. Hiring only when affordable; layoffs with a reason.
3. Shop stock only by delivery: nightly stock review, crates reserved with the regional wholesaler, left at
   the county road at 06:00, fetched by a real carter with a real cart. A closed road holds the crate with
   the reason; it is delivered exactly once when the road reopens.
4. Shops sell only while staffed; empty shelves and turned-away customers explain why.
5. Prices adapt weekly in small bounded steps. Households: wages, pensions, drawings, state support, rent,
   council tax, food, the pub; cutting back and arrears instead of hunger. Parish books.
6. T-07 (`ec_headless t07`): 14 of 14 checks. Frozen G0 acceptance fixture unchanged (hash 9dbdd319df11ba21).
7. Builder: business, household and parish money in the panels; carts and crates drawn; carrier's yard in
   the build menu; a UI font with a pound sign (JetBrains Mono, bundled with its licence).
8. Ladder towns now include carriers' yards. Three scaling hotspots found and fixed (see
   `evidence/bench_cloud_container/ladder_sys09.md`).

Decided by Kevin (2026-12-11): a villager year passes every 28 game days. Ageing, births and deaths
followed in Section 5.

## Section 3: SYS-08 folk, households and daily life: merged to main (PR #3)

Branch `sys08/folk`. Design and evidence: `docs/sections/sys08_folk.md`.

1. Life stages, family links across households, plausible arriving families, personality traits.
2. Each household plans its day at its own dawn slot (04:00 to 05:00) together with relatives' households.
   This removed the midnight planning spike (10k max tick 43.7 ms to about 1 ms in the container).
3. Care: school runs by a parent, a free adult or a grandparent, breakfast and after-school clubs, joint
   walks (children walk with their carer on the same route), and the rule that nobody leaves a young
   child without a responsible adult. Failed care trips replan the family from where everyone is.
4. Meals from the larder through the ledger, shopping lists, opening hours and capacity, the working week.
5. Wellbeing 0-100 with reasons, itineraries with planned and actual times, an exception history.
6. `InviteHousehold` command and the T-05 fixture (`ec_headless t05`, 15 of 15 checks).
7. Builder: person inspector, village wellbeing summary, `P` to step through people, `--families` start.

Not yet: rail in T-05 (SYS-10). Staffing and restocking arrived with SYS-09; births, ageing and deaths
with Section 5.

## Section 2: geography and road networks (SYS-01/02): merged to main (PR #2)

1. Roads are objects (`ROAD` ids, names, kind, ends, bend, raised). Graph edges point back to their
   road, so a road keeps its identity when other roads split it. Graph save tag `graph2`; old saves load.
2. Curved roads: a quadratic bend laid out in 8 m steps. Bridges: 5 m deck, 20 m ramps, 4.5 m clearance;
   a raised road passes over what it crosses instead of making a junction.
3. Junctions as objects (T-30 G0): junction = ground node with 3+ street or service-lane arms.
   Approaches, movements (ordered pairs), crossings (one per arm) and the conflict graph for left-hand
   traffic (crossing and merging pairs). Defaults: the straightest pair of arms has priority, the rest
   Give Way. Ids survive nearby edits and journal replay; tombstones are never reused.
4. `RemoveRoad`: preview lists places cut off, goods-ins losing cart access, walkers rerouted or turned
   back. Refused if anyone on it would be stranded.
5. Junction controls: `SetApproachSign`, `SetCrossing`, `ResetJunction`. Manual controls persist,
   survive nearby edits and saves, and replay from the journal.
6. Builder tools (`--blank`): curved roads, bridges, bulldozer with removal preview, junction
   inspector. Screenshot: `evidence/sys02_builder_tools.png`.

Not yet: vehicles do not use the junction controls (that is SYS-10 transport). The midnight
planning hotspot was fixed in Section 3.

## G0 foundation (village from scratch): merged to main (PR #1)

Branch `g0/blank-start`. All sim tests, clippy (-D warnings) and the 23 acceptance checks pass.

1. Crate split: `sim_core`, `sim_geography`, `sim_economy`, `sim_folk`, `sim_logistics`, facade `sim`.
   The acceptance hash was unchanged by the split.
2. Chunked v2 saves: per-chunk FNV hashes, damaged chunk named on load, v1 migration, atomic write
   with `.bak`. New optional `construction` chunk (building definitions, settlement state).
3. Blank-start world (`World::blank`): open country with one regional road and a gateway place.
   - `BuildRoad`: snaps to roads within 3 m, splits edges, crossings become junctions, 3 to 300 m,
     refuses to run through buildings or join a road under repair. Validated on a copy, committed whole.
   - `PlaceBuilding`: catalogue definitions (cottage, terrace pair, village shop with flat, pub, school,
     block of flats, corner shop with flats above). Footprint and road checks, front doors joined to a
     street within 25 m, goods-in joined to a cart way or a warning. Upper-floor doors sit on stair
     landings joined by walk-only `Stair` edges with real elevation.
   - `SetSettlement` + periodic check: households appear only at the gateway and walk to an empty home
     they can reach; adults take vacant jobs; the reason is shown when nobody can move in.
   - Residents use the nearest shop, pub, school and church. Newcomers plan the rest of their first day.
4. Village builder mode in the placeholder view: `cargo run --release -p ec_game -- --blank`.
5. Dense district fixture: `town::build_town(.., Mix::Dense)` builds stacked flats, stairs and shops
   with homes above through ordinary commands (test `dense_district_fixture_builds_by_commands`).
6. Benchmark ladder: `ec_headless ladder --sizes 100,1000,10000`. Cloud container results in
   `evidence/bench_cloud_container/ladder_runs.md`. Not Mac numbers yet.

Mac ladder (reference M5): evidence/bench_mac/ladder_g0.md. Hashes match Linux at every rung.

Known hotspot found by the ladder: every resident plans their day in the single midnight tick.
Max tick on the Mac was 17.8 ms at 10k residents and 86 ms at 30k (busy-tick p99 0.08 ms and 0.3 ms). Fix: spread planning
across the evening. Not done yet because it changes the frozen fixture's event order.

# First playable village slice

Updated 2026-12-10. Owner of production code: Claude. Decisions: Kevin.

## Done (headless evidence in evidence/acceptance)

1. Deterministic 100-resident fixture `village100-rear-lane-repair` v1, frozen seed `0xEC00015EED`.
   40 households, 19 jobs, one shop (Avon & Row Stores) with a flat above and one rear service approach.
   Residents, households, shop, jobs, shipments and payloads have typed IDs allocated in a fixed order.
2. Access is modelled per building as separate access points: public entrance, residential entrance,
   service approach. The scheduled repair (REP-0000, Day 1 09:00 to Day 3 17:00) closes only the rear
   service lane edge. Building, units, household and home are untouched.
3. Diagnostics distinguish: route closed, destination inaccessible, waiting for working access,
   delivery committed. Shop inspector says why the shelf is empty.
4. Temporary service access command with validation (length, building footprints, must join a street to
   a service yard, limit of two). Placing it replans the same pending shipment (same ID, same attempt).
5. Payload has exactly one `Support` owner. Commit happens only on a confirmed supported placement at the
   destination, is keyed to the persistent shipment, and is checked against the ledger.
6. Motion: `MotionAuthority::StandIn` applies each step after a fixed duration; `External` waits for a
   journaled `ConfirmMotion`. Both go through `World::complete_motion_step`. No authored clip is mapped,
   so everything runs on the stand-in. Review constants (0.480 / 0.6435 / 0.740 m) are recorded in
   `placeholder_view::seam::review_constants` for authored clip fixtures only and are not used anywhere.
7. Saves mid-route, mid-repair and immediately after delivery reload to identical state hashes and reach
   the same end state. Cancel during a lift rolls back (bench or cart) and retry commits once. Duplicate
   and stale confirmations are rejected. Journal replay and reruns are bit-identical.
8. Headless benchmark harness and a frame benchmark mode with a fixed camera route.

## Not done yet

- The 15-20 minute first-time player test has not been run with a person. It needs a human tester.
- No Mac measurements yet. The numbers in evidence/bench_cloud_container are from a Linux container.
- Placeholder only: boxes and capsules, gizmo roads. No art integration, by design.
- Residents use simple daily plans (work, school, shop, pub, church). No needs model, no household
  dependency care. Kept minimal on purpose: the brief asked for no extra economy for this fixture.
- A cart cannot be cancelled mid-route; the command is refused with a reason.

## Open questions for Kevin

1. Answered (G1 decision 12, 11 December): an ADR is enough until the renderer trial ends; see
   `docs/decisions/ADR-0001-engine.md`. All 13 G1 answers: `docs/decisions/G1_decisions.md`.
2. Bevy 0.20.1 is the only third-party dependency. The sim is std-only, including the save format.
   OK to keep it that way until a measured reason appears?
3. Mac benchmarks need Rust installed on the Mac (rustup). Approve installing it, or install it yourself?
