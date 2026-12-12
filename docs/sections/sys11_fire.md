# Section 33: a shared fire station after a road closure (SYS-11 shared services; T-08 part 2)

Source: T-08 (G2): "Shared fire, ambulance and school service recovers after a road closure." SYS-11
(Core): "Shared services record participating authorities, agreed costs and seat or dispatch
allocation rules." Section 32 did the school half of T-08 (places kept for another council's
children, an expansion declined or agreed). This section adds fires in homes, a village fire station
crewed on call, its cover shared with another council, and what a road closure does to it and to
the shared school. The ambulance half (999 calls, the county's ambulances and a shared first
responder scheme) is Section 34, `docs/sections/sys11_ambulance.md`.

Status: merged as PR #36 (14d7087). Evidence: `evidence/sys11_fire/fire_report.md` (10 of 10),
`evidence/sys11_fire/burning_home.png` (a Netherby cottage on fire, the panel saying Brookside's
engine is on its way) and `evidence/sys11_fire/station_panel.png` (the station: its engine, the
eight on call, its calls and pay, and Netherby's share). Tests: `crates/sim/tests/fire.rs` (10) and
`crates/sim/src/fire_tests.rs` (4, the review's cases). Run
it: `cargo run --release -p ec_headless -- fire`.

## Design

Two new journaled commands, `SetFires { on }` (tag `fires`) and `ShareStation { station, partner,
share_pct }` (tag `sharestation`), and one new building, `ec.fire_station`. Nothing changes until
fires are turned on or a station is built (no `fires` chunk), so every older world, fixture and save
is unchanged.

1. **Fires.** With fires on, any occupied home can catch fire (drawn each night; turning fires off
   cancels any not yet started). England had 26,180 dwelling fires in
   the year to March 2026 among 25.83 million dwellings; one real year's chance is spread over the
   village's 28-day year, at any time of day (a design call). Someone at home hears the smoke alarm
   and calls 999 two minutes in; with nobody home a neighbour notices after ten (design calls).
   Control takes 1 min 26 s to handle the call.
2. **How far it spreads** depends on when the first engine gets there. Of England's dwelling fires
   29% had no fire damage, 34% stayed with the item first ignited, 22% in the room and 14% went
   further. Each fire draws when it would leave the item (4 to 16 minutes after it started) and the
   room (1 to 7 minutes after that). With an engine at the England average (8 min 15 s after a call
   two minutes in) those times give the published shares (a test checks it). The statistics do not
   say how fast fires grow, so the times are a design call; the later an engine comes, the further
   the fire has gone.
3. **Damage.** The Home Office's property damage per primary fire, £29,200 (year to March 2020), is
   shared out by extent: £2,000 at the item, £34,180 for a room, and £2,083 a square metre of floor
   beyond the room (a 72 m² cottage, £150,000), all in 2019 money brought to the village's prices.
   The insurer pays all but a £250 excess. A room takes three months to put right and a whole home a
   year (design calls; the village day stands for 13 real ones, as for floods). The family lives in
   a caravan on the drive meanwhile, as after a flood.
4. **The county's fire engine** is wholetime and based in the towns. It turns out in 1 min 33 s (the
   national average), drives the county road on blue lights (13 minutes, as the county's ambulances
   do), then the village roads by the real route.
5. **A village fire station** (`ec.fire_station`, 12 by 16 m, from 1938, the Fire Brigades Act) has
   one engine crewed by villagers on call, the usual rural station in England. It costs £1,118,080 in
   Management: the building at the BCIS health-centre rate, plus £400,000 for a new engine (West
   Sussex bought 12 for £4.8m in March 2026). When built it gets its engine and its roster:
   - up to eight adults aged 18 to 55 whose homes are within five minutes' walk, nearest first (on-call
     rules such as Hereford & Worcester's: within five minutes' travel of the station);
   - topped up each payday as people move, age or die.
6. **Paging.** When a call comes, everyone on the roster who is in the village within five minutes'
   walk of the station is paged and walks in. Not paged: anyone who would leave a young child with no
   adult (two parents on call at home with their children: only one goes), anyone with the dog out,
   anyone in a home on fire. The engine goes when four are in and kitted up (a minute). It must be
   mobile within six minutes or control sends another engine. Those who arrive after the crew is made
   up are stood down and go back to their day. Those in and waiting for the engine stay there (no
   other plans take them away), and those out on a field or with the flock are not paged. Crew
   aboard are in a new state, out with the engine; back at the station they plan the rest of their
   day.
7. **Pay** is the NJC on-call rates from 1 July 2025, in 2026 money: a £5,832 a year retainer (£115.31
   a week), £5.12 each time someone is paged, and £17.75 an hour until they are back or stood down.
   The station's council pays its crew's households each Friday; what it cannot pay is owed to
   each firefighter and paid on a later Friday.
8. **Sharing** (`ShareStation`). A council can have another council's villages covered by its
   station, the other paying an agreed share of the station's pay each week (at most 90%; 0 ends it).
   Refused: covering its own council, a place that is not a station, a village that does not exist.
9. **Dispatch.** A station answers calls in its own council's villages and its partners'. Control
   sends whichever engine would get there first by the open roads: a covering station with a crew to
   hand (the fourth crew member's walk, a minute to kit up, then the drive), or the county's. With no
   open road from anywhere the county's engine comes out and waits on the county road at the edge of
   the village, and goes in as soon as a way opens. A call waiting for an engine is looked at again
   when one comes free, when the roads change, and every five minutes.
10. **The shared school through a closure.** A child whose school can be reached only over a way that
    is shut for now (works, flood water, deep snow) keeps their place. Children who must be walked
    there, and teenagers, stay at home that day instead of being planned onto a route that does not
    exist. They go again once the way opens. Before this, such a child lost the place and joined a
    waiting list; that is the one change to earlier reports (the flood report `t09e` and the
    defences storm save).

## In the game

- Build a fire station with the building tool (B, the next type until it shows Fire station).
- Click it: the panel shows its engine and what it is doing, who is on call, its calls and pay, and
  any village it covers with what that council has paid.
- **F8** on a fire station covers the first village with its own council (it pays 40%); F8 again
  stops.
- A home on fire glows orange and the engine (a red box, blue light flashing on blue lights) drives
  to it; a home being put right after a fire is drawn charred, with the family's caravan on the
  drive. The village panel lists each fire until it is put right, and a person out with the engine
  says so.

## Results (`ec_headless fire`, 10 of 10)

Brookside is in Management. Netherby is founded with its own council, and Brookside's school keeps
6 places for it (Section 32). Netherby is built, with a back lane west of its street as a second way
in (844 m from the station against 476 m by the link street). Brookside builds the station on the
road in from the county road, fires are turned on, and the station covers Netherby at 40%. After 15
days the same evening fire at the same Netherby cottage (Cottage 7, 20:00, scripted to fill its
room in 12 minutes and spread beyond it 4 minutes later) is followed four ways.

| | Engine | Way | Call to arrival | How far it went | Damage |
|---|---|---|---|---|---|
| Roads open | Brookside's | 476 m | 5 min 29 s | the item | £2,640.07 |
| Link street shut | Brookside's | 844 m (back lane) | 5 min 57 s | the item | £2,640.07 |
| No agreement | the county's | 536 m from the county road | 16 min 41 s | beyond the room | £197,973.88 |
| Next morning, both ways shut | the county's, waiting | 536 m when the road opened | 58 min 42 s | beyond the room | £197,973.88 |

- **The station:** £1,118,080 from Brookside's council. Eight on call, all within 1 min 31 s' walk.
  Covering Brookside's own council, a 91% share and a school as a station are refused.
- **Roads open:** five of the crew were paged at 20:03; the first four in went and the fifth was
  stood down. The engine left within four minutes of the page and the fire stayed with the item. By 23:00 the crew had all gone back to
  their evening.
- **Link street shut** (works from 19:30): the engine went round by the back lane, 28 s later.
- **No agreement:** Brookside's crew are not paged. The county's engine takes 16 min 41 s, the fire
  spreads beyond the room, and the family moves into a caravan on the drive for the year it takes to
  put right.
- **Netherby cut off** (both ways shut from 03:00 to 10:00 the next day): Netherby's 6 pupils were
  planned at dawn without school, kept their places and stayed at home; all 26 of Brookside's were in
  school as usual. The next school day all 6 were back. A Brookside fire at 06:40 was answered by its
  own engine in 4 min 9 s. A Netherby fire at 09:00 had the county's engine waiting on the county
  road; it went in when the works ended and arrived 58 min 42 s after the call.
- **The working day:** at 11:00 only 3 of the 8 could reach the station in five minutes (two at work
  at the school, one at the shop, two at home with children), so the county's engine came (16 min 15
  s). Through a Tuesday between 2 and 5 of the crew were within reach. This is the real weakness of
  on-call stations in England.
- **Pay:** Friday paid £1,095.48 in 8 payments: the retainers and £173 call pay for the week's two
  calls (the evening fire and a fire that broke out on its own on Wednesday). Netherby's council paid
  Brookside's £438.19, 40%. Both councils' books reconcile in every run.
- **Saves:** saved with the engine on its way and the crew aboard, loaded, and ran on to the same
  hash.
- **Nothing changes** without fires or a station: no chunk, and every earlier report is unchanged
  against main apart from the flood pupils above.

## Limits (for later sections)

- **The ambulance half of T-08** is Section 34 (`docs/sections/sys11_ambulance.md`): 999 calls,
  the county's ambulances and a shared first responder scheme rather than a village ambulance
  station, which England's villages do not have.
- **People in a burning home** are counted as out of it but stay where they were in the world until
  the fire is out; nobody is hurt by fire, and a fire never spreads to the next house.
- **Works close a road to fire engines too.** Real works usually let an engine through; a flood or a
  fallen bridge would not. A works closure here is complete, as it already was for ambulances.
- **Fire stations belong to parish councils.** In England fire and rescue is a county service; the
  game's councils stand in for it until counties exist (G3 and later).
- **No firefighting kit, water supply, hydrants or second engines**; one engine per station, crew of
  four.
- **No business or vehicle fires, no false alarms, no prevention work** (smoke alarm fitting, home
  safety visits).
- **Employers** do not release on-call staff; a firefighter at work further than five minutes from
  the station is simply out of reach.
