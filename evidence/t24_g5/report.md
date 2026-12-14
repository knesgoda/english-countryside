# Section 67: masterplan, kept land and phased building (T-24 at G5)

Build ec_headless 0.1.0 (nogit, release, linux x86_64), 76.11s. 14/14 checks pass.

- [x] Land kept three ways: a green belt, a conservation area and a corridor kept free; nothing on the map changes: Kept Linnet Meadows as green belt, about 24 ha: no new buildings there but farm buildings, bus stops and stations; Kept Brackford Old Town as conservation area, about 2 ha: zones left to themselves will not build there; 65 buildings already there stay as they are; Kept Pump Lane link as land kept free, about 1 ha: no new buildings there but the plan's own; 2 buildings already there stay as they are. The 65 buildings already in Brackford Old Town stay; the map is the same (hash of every part but the plan and the journal unchanged)
- [x] A masterplan drawn: drafts in groups and phases, the map left exactly as it was: 54 drafts in 5 groups (Linnet Fields, By the lane, Linnet Fields North, Pump Lane link, Alderfield civic street) over phases 1 to 4; refused while drawing: []. Every part of the save but the plan and the journal is byte for byte as before (40 parts)
- [x] Zones left to themselves on the lane: plots on kept land held, conservation plots held from automation only: 4 zones, 24 plots; 10 held from everyone (in Linnet Meadows), 6 more held from automation (in Brackford Old Town). Zoning said: Zoned 10 plots for semi-detached houses along Alderfield Road: numbers 1 to 19 (odd)
- [x] Previews show cost, grants and levies, who pays and whether they can, the homes and who they would bring, school places and walks; the green-belt mistake flagged: Phase 1: 23 of 23 drafts can be built; public works £129,440, levy £382,423.68; Brackford Parish Council pays £129,440 in public works and takes £382,423.68 in levies: £1,796,496.22 now, £2,049,479.90 after; 32 new homes for about 86 people, 25 of school age; 0 places free at the schools now; Nearest school from the farthest new home (Cottage 1): 266 m on foot (Village school 1); Nearest shop from the farthest new home (Cottage 1): 237 m on foot (Village shop 1); No surgery on the map; Nearest bus stop or station from the farthest new home (Cottage 1): 638 m on foot (Brackford station). Up to phase 4 (Alderfield's civic street): Cannot build Fire station at (-643, 100) (phase 4): Alderfield Parish Council cannot afford it: Fire station costs £1,118,080 and Alderfield Parish Council has £938,574.90; Alderfield Parish Council pays £2,156,907.66 in public works (£1,492,608 of it from grants): £1,602,874.56 now, £938,574.90 after
- [x] Access inspected: the copied street has no way on foot to anything until a road joins it on: Before the joining road, 11 of 22 sampled new homes have no way on foot to the school; after it, 0. (Nearest school from the farthest new home (Cottage 19): 496 m on foot (Village school 1); Nearest shop from the farthest new home (Cottage 19): 467 m on foot (Village shop 1); Nearest bus stop or station from the farthest new home (Cottage 19): 868 m on foot (Brackford station))
- [x] Groups edited as one: copied as a template, moved, turned, taken off; undo and redo put the plan back exactly: Copy: 'Linnet Fields copy', every draft 230 m north, renamed Linnet Fields North and put in phase 2 (exact: true). Moved Linnet Fields North (24 drafts) 0.0 m east and 5.0 m north; Turned Linnet Fields North (24 drafts) half round about (353, 303); undo back to before the turn: true, and before the move: true; redo: true. Every house of the turned group faced the other way: true. The mistake taken off: Took By the lane off the plan (1 draft). The map still as it was: true
- [x] Phase 1 built whole: every draft where it was drawn, paid as the preview said: Built phase 1: 1 road and 22 buildings; its public works came to £129,440. 22 new buildings, each on exactly the outline drafted: true; all in Brackford: true. The preview said public works £129,440 and levy £382,423.68, leaving Brackford Parish Council £2,060,545.40; it had £1,807,561.72 and has £2,060,545.40. The plan marks phase 1 built and its undo history starts again
- [x] Until a phase was built, the plan changed nothing: the same world as a copy given every command but the plan's: Compared every hour from day 3 to day 5 09:00 (57 hours), with the zones building themselves and newcomers arriving: the same every hour ([])
- [x] By hand on kept land: a cottage refused on the corridor and in the green belt, a road across the green belt allowed; a phase that cannot be paid for builds nothing: Phase 4 now: refused: phase 4 not built: Fire station at (-643, 100) (draft 54) could not be: Alderfield Parish Council cannot afford it: Fire station costs £1,118,080 and Alderfield Parish Council has £941,673.15; the map unchanged: true. Cottage on the corridor: refused: Pump Lane link is land kept free: only the plan's own works go there (build it from the plan, or lift it). Cottage in the green belt: refused: it would stand in Linnet Meadows, a green belt: only farm buildings, bus stops and stations go there (lift or redraw it first). A street north across it: built Road 24: 83 m; public works £67,933.34 from Brackford Parish Council (now £2,052,587.92)
- [x] Phases set for days are built in order at 06:30 when they can be, and wait with the reason when they cannot: Day 6 06:30:00 phase 3 waits: phase 2 is not built yet: phases are built in order; Day 7 06:30:00 Built phase 2 as planned: 2 roads and 22 buildings; its public works came to £186,070; Day 7 06:30:00 Built phase 3 as planned: 2 roads and 1 building; its public works came to £189,744; Day 8 06:30:00 phase 4 waits: phase 4 not built: Fire station at (-643, 100) (draft 54) could not be: Alderfield Parish Council cannot afford it: Fire station costs £1,118,080 and Alderfield Parish Council has £941,673.15 (in the history 1 time(s): again only if the reason changes, not the figures). Still set for day 8 at the end, waiting: phase 4 not built: Fire station at (-643, 100) (draft 54) could not be: Alderfield Parish Council cannot afford it: Fire station costs £1,118,080 and Alderfield Parish Council has £944,771.40. Brackford Parish Council's money never went below £1,785,430.72
- [x] Automation respects the land kept: zones left to themselves built outside it and never in it; the player may build in the conservation area: The lane's zones built 8 plots by themselves, 0 of them on kept land or in the conservation area. The player's plot in Brackford Old Town: built 1 Alderfield Road (Semi-detached house); levy £11,065.50 paid to Brackford Parish Council by the builder (now £2,074,718.92). Every building put up after the land was kept (54 checked) against the land kept at the time: []
- [x] Kept land lifted once its road is built: its record stays: Lifted Pump Lane link: it can be built on again
- [x] Saved and reopened every day, the same as a twin never reopened and as the journal replayed; the save carries the plan: Reopened 14 times, going on from the reopened copy: []; the journal replayed on a blank map gives the same world: true; the save has a `masterplan` part and the plan reopens the same: Ok(true)
- [x] Invariants every hour, the plan's own among them: 336 hours checked, 0 problems: []

## Preview of phase 1 with the mistake still on the plan (day 4)

```
Phase 1: 23 of 24 drafts can be built; public works £129,440, levy £382,423.68
Cannot build Cottage at (-300, -57) (phase 1): it would stand in Linnet Meadows, a green belt: only farm buildings, bus stops and stations go there (lift or redraw it first)
Brackford Parish Council pays £129,440 in public works and takes £382,423.68 in levies: £1,796,496.22 now, £2,049,479.90 after
32 new homes for about 86 people, 25 of school age; 0 places free at the schools now
Nearest school from the farthest new home (Cottage 1): 266 m on foot (Village school 1)
Nearest shop from the farthest new home (Cottage 1): 237 m on foot (Village shop 1)
No surgery on the map
Nearest bus stop or station from the farthest new home (Cottage 1): 638 m on foot (Brackford station)
Cottage at (-300, -57) is in Linnet Meadows (green belt): it cannot be built while that stands
```

## Preview up to phase 2 before the joining road

```
Phase 1: 23 of 23 drafts can be built; public works £129,440, levy £382,423.68
Phase 2: 23 of 23 drafts can be built; public works £129,440, levy £382,423.68
Brackford Parish Council pays £258,880 in public works and takes £764,847.36 in levies: £1,796,496.22 now, £2,302,463.58 after
64 new homes for about 172 people, 50 of school age; 0 places free at the schools now
Nearest school from the farthest new home (Cottage 1): 266 m on foot (Village school 1); 11 homes with no way there
Nearest shop from the farthest new home (Cottage 1): 237 m on foot (Village shop 1); 11 homes with no way there
No surgery on the map
Nearest bus stop or station from the farthest new home (Cottage 1): 638 m on foot (Brackford station); 11 homes with no way there
```

## Preview up to phase 2 after it

```
Phase 1: 23 of 23 drafts can be built; public works £129,440, levy £382,423.68
Phase 2: 24 of 24 drafts can be built; public works £186,070, levy £382,423.68
Brackford Parish Council pays £315,510 in public works and takes £764,847.36 in levies: £1,796,496.22 now, £2,245,833.58 after
64 new homes for about 172 people, 50 of school age; 0 places free at the schools now
Nearest school from the farthest new home (Cottage 19): 496 m on foot (Village school 1)
Nearest shop from the farthest new home (Cottage 19): 467 m on foot (Village shop 1)
No surgery on the map
Nearest bus stop or station from the farthest new home (Cottage 19): 868 m on foot (Brackford station)
```

## The plan panel at the end

```
Plan: 4 drafts to build, 50 built, in 4 groups
Phase 1: 23 drafts, built
Phase 2: 24 drafts, built
Phase 3: 3 drafts, built
Phase 4: 4 drafts; set for day 8, waiting: phase 4 not built: Fire station at (-643, 100) (draft 54) could not be: Alderfield Parish Council cannot afford it: Fire station costs £1,118,080 and Alderfield Parish Council has £944,771.40
Linnet Meadows (green belt), about 24 ha
Brackford Old Town (conservation area), about 2 ha
```

## The plan's history

```
Day 3 09:00:00 kept Linnet Meadows (green belt, about 24 ha)
Day 3 09:00:00 kept Brackford Old Town (conservation area, about 2 ha)
Day 3 09:00:00 kept Pump Lane link (land kept free, about 1 ha)
Day 5 09:00:00 Built phase 1: 1 road and 22 buildings; its public works came to £129,440
Day 5 09:00:00 phase 2 set for day 7
Day 5 09:00:00 phase 3 set for day 6
Day 5 09:00:00 phase 4 set for day 8
Day 6 06:30:00 phase 3 waits: phase 2 is not built yet: phases are built in order
Day 7 06:30:00 Built phase 2 as planned: 2 roads and 22 buildings; its public works came to £186,070
Day 7 06:30:00 Built phase 3 as planned: 2 roads and 1 building; its public works came to £189,744
Day 8 06:30:00 phase 4 waits: phase 4 not built: Fire station at (-643, 100) (draft 54) could not be: Alderfield Parish Council cannot afford it: Fire station costs £1,118,080 and Alderfield Parish Council has £941,673.15
Day 9 09:00:00 lifted Pump Lane link
```

## What the player did

```
Day 3 09:00:00 public works: Management: public works: Management; the parish pays, or the work waits; parish account £1,785,430.72
Day 3 09:00:00 keep Linnet Meadows as green belt: Kept Linnet Meadows as green belt, about 24 ha: no new buildings there but farm buildings, bus stops and stations
Day 3 09:00:00 keep Brackford Old Town as conservation area: Kept Brackford Old Town as conservation area, about 2 ha: zones left to themselves will not build there; 65 buildings already there stay as they are
Day 3 09:00:00 keep Pump Lane link as land kept free: Kept Pump Lane link as land kept free, about 1 ha: no new buildings there but the plan's own; 2 buildings already there stay as they are
Day 3 09:00:00 zone semi-detached houses along the street from (8.4, -41.1) to (-67.4, -51.9), on its left: Zoned 10 plots for semi-detached houses along Alderfield Road: numbers 1 to 19 (odd)
Day 3 09:00:00 let zone 16 build as homes are wanted: Built a plot at a time as homes are wanted
Day 3 09:00:00 zone semi-detached houses along the street from (8.4, -41.1) to (-67.4, -51.9), on its right: Zoned 1 plot for semi-detached houses along Alderfield Road: numbers 2 to 2 (even); 9 left out (Farmyard 1 stands there: 6, Long Field is there: 3)
Day 3 09:00:00 let zone 17 build as homes are wanted: Built a plot at a time as homes are wanted
Day 3 09:00:00 zone semi-detached houses along the street from (-82.7, -54.2) to (-159.3, -65.8), on its left: Zoned 10 plots for semi-detached houses along Road 14: numbers 1 to 19 (odd); 7 plots on kept land held (not built while it is kept)
Day 3 09:00:00 let zone 18 build as homes are wanted: Built a plot at a time as homes are wanted
Day 3 09:00:00 zone semi-detached houses along the street from (-82.7, -54.2) to (-159.3, -65.8), on its right: Zoned 3 plots for semi-detached houses along Road 14: numbers 2 to 6 (even); 7 left out (Long Field is there: 7); 3 plots on kept land held (not built while it is kept)
Day 3 09:00:00 let zone 19 build as homes are wanted: Built a plot at a time as homes are wanted
Day 3 09:00:00 plan in phase 1: build street from (360.0, 0.0) to (360.0, 160.0): Planned street 160 m from (360, 0) to (360, 160) in phase 1 (Group 1): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 1: place ec.cottage at (353.0, 146.0) turned 1: Planned Cottage at (353, 146) in phase 1 (Group 1): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 1: place ec.terrace_pair at (353.0, 133.0) turned 1: Planned Terrace pair at (353, 133) in phase 1 (Group 1): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 1: place ec.cottage at (353.0, 120.0) turned 1: Planned Cottage at (353, 120) in phase 1 (Group 1): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 1: place ec.terrace_pair at (353.0, 107.0) turned 1: Planned Terrace pair at (353, 107) in phase 1 (Group 1): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 1: place ec.cottage at (353.0, 94.0) turned 1: Planned Cottage at (353, 94) in phase 1 (Group 1): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 1: place ec.terrace_pair at (353.0, 81.0) turned 1: Planned Terrace pair at (353, 81) in phase 1 (Group 1): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 1: place ec.cottage at (353.0, 68.0) turned 1: Planned Cottage at (353, 68) in phase 1 (Group 1): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 1: place ec.terrace_pair at (353.0, 55.0) turned 1: Planned Terrace pair at (353, 55) in phase 1 (Group 1): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 1: place ec.cottage at (353.0, 42.0) turned 1: Planned Cottage at (353, 42) in phase 1 (Group 1): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 1: place ec.terrace_pair at (353.0, 29.0) turned 1: Planned Terrace pair at (353, 29) in phase 1 (Group 1): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 1: place ec.cottage at (353.0, 16.0) turned 1: Planned Cottage at (353, 16) in phase 1 (Group 1): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 1: place ec.cottage at (367.0, 146.0) turned 3: Planned Cottage at (367, 146) in phase 1 (Group 1): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 1: place ec.terrace_pair at (367.0, 133.0) turned 3: Planned Terrace pair at (367, 133) in phase 1 (Group 1): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 1: place ec.cottage at (367.0, 120.0) turned 3: Planned Cottage at (367, 120) in phase 1 (Group 1): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 1: place ec.terrace_pair at (367.0, 107.0) turned 3: Planned Terrace pair at (367, 107) in phase 1 (Group 1): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 1: place ec.cottage at (367.0, 94.0) turned 3: Planned Cottage at (367, 94) in phase 1 (Group 1): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 1: place ec.terrace_pair at (367.0, 81.0) turned 3: Planned Terrace pair at (367, 81) in phase 1 (Group 1): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 1: place ec.cottage at (367.0, 68.0) turned 3: Planned Cottage at (367, 68) in phase 1 (Group 1): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 1: place ec.terrace_pair at (367.0, 55.0) turned 3: Planned Terrace pair at (367, 55) in phase 1 (Group 1): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 1: place ec.cottage at (367.0, 42.0) turned 3: Planned Cottage at (367, 42) in phase 1 (Group 1): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 1: place ec.terrace_pair at (367.0, 29.0) turned 3: Planned Terrace pair at (367, 29) in phase 1 (Group 1): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 1: place ec.cottage at (367.0, 16.0) turned 3: Planned Cottage at (367, 16) in phase 1 (Group 1): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan edit: Name { group: 1, name: "Linnet Fields" }: Group 1 is called Linnet Fields now
Day 3 09:00:00 plan in phase 1: place ec.cottage at (-300.0, -57.0) turned 0: Planned Cottage at (-300, -57) in phase 1 (Group 2): nothing is built or paid for until the phase is built; it would stand in Linnet Meadows, a green belt: only farm buildings, bus stops and stations go there (lift or redraw it first)
Day 3 09:00:00 plan edit: Name { group: 2, name: "By the lane" }: Group 2 is called By the lane now
Day 3 09:00:00 plan edit: Copy { group: 1, dx: 0, dy: 230000 }: Copied Linnet Fields as Linnet Fields copy (23 drafts), 0.0 m east and 230.0 m north
Day 3 09:00:00 plan edit: Name { group: 3, name: "Linnet Fields North" }: Linnet Fields copy is called Linnet Fields North now
Day 3 09:00:00 plan edit: SetPhase { group: 3, phase: 2 }: Linnet Fields North (23 drafts) is in phase 2 now
Day 3 09:00:00 plan in phase 3: build street from (323.0, -149.0) to (390.0, -149.0): Planned street 67 m from (323, -149) to (390, -149) in phase 3 (Group 4): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 3: build street from (390.0, -149.0) to (390.0, 0.0): Planned street 149 m from (390, -149) to (390, 0) in phase 3 (Group 4): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 3: place ec.bus_stop at (382.0, -60.0) turned 1: Planned Bus stop at (382, -60) in phase 3 (Group 4): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan edit: Name { group: 4, name: "Pump Lane link" }: Group 4 is called Pump Lane link now
Day 3 09:00:00 plan in phase 4: build street from (-650.0, -54.0) to (-650.0, 120.0): Planned street 174 m from (-650, -54) to (-650, 120) in phase 4 (Group 5): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 4: place ec.school at (-643.0, 60.0) turned 3: Planned Village school at (-643, 60) in phase 4 (Group 5): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 4: place ec.surgery at (-657.0, 20.0) turned 1: Planned Doctors' surgery at (-657, 20) in phase 4 (Group 5): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan in phase 4: place ec.fire_station at (-643.0, 100.0) turned 3: Planned Fire station at (-643, 100) in phase 4 (Group 5): nothing is built or paid for until the phase is built
Day 3 09:00:00 plan edit: Name { group: 5, name: "Alderfield civic street" }: Group 5 is called Alderfield civic street now
Day 4 09:00:00 plan edit: Remove { group: 2 }: Took By the lane off the plan (1 draft)
Day 4 09:00:00 plan in phase 2: build street from (360.0, 160.0) to (360.0, 230.0): Planned street 70 m from (360, 160) to (360, 230) in phase 2 (Linnet Fields North): nothing is built or paid for until the phase is built
Day 4 09:00:00 plan edit: Move { group: 3, dx: 0, dy: 5000 }: Moved Linnet Fields North (24 drafts) 0.0 m east and 5.0 m north
Day 4 09:00:00 plan edit: Turn { group: 3, quarters: 2 }: Turned Linnet Fields North (24 drafts) half round about (353, 303)
Day 4 09:00:00 plan edit: Undo: Undone on the plan
Day 4 09:00:00 plan edit: Undo: Undone on the plan
Day 4 09:00:00 plan edit: Redo: Redone on the plan
Day 4 09:00:00 plan edit: Undo: Undone on the plan
Day 5 09:00:00 build phase 1 of the plan: Built phase 1: 1 road and 22 buildings; its public works came to £129,440
Day 5 09:00:00 build phase 2 on day 7: Phase 2 will be built on day 7 at 06:30 if it can be, or as soon after as it can
Day 5 09:00:00 build phase 3 on day 6: Phase 3 will be built on day 6 at 06:30 if it can be, or as soon after as it can
Day 5 09:00:00 build phase 4 on day 8: Phase 4 will be built on day 8 at 06:30 if it can be, or as soon after as it can
Day 8 09:00:00 build phase 4 of the plan: refused: phase 4 not built: Fire station at (-643, 100) (draft 54) could not be: Alderfield Parish Council cannot afford it: Fire station costs £1,118,080 and Alderfield Parish Council has £941,673.15
Day 8 09:00:00 place ec.cottage at (350.0, -142.0) turned 2: refused: Pump Lane link is land kept free: only the plan's own works go there (build it from the plan, or lift it)
Day 8 09:00:00 place ec.cottage at (-300.0, -57.0) turned 0: refused: it would stand in Linnet Meadows, a green belt: only farm buildings, bus stops and stations go there (lift or redraw it first)
Day 8 09:00:00 build street from (-300.0, -64.0) to (-300.0, 20.0): built Road 24: 83 m; public works £67,933.34 from Brackford Parish Council (now £2,052,587.92)
Day 9 09:00:00 lift kept land 3: Lifted Pump Lane link: it can be built on again
Day 10 09:00:00 build plot 0 of zone 16: built 1 Alderfield Road (Semi-detached house); levy £11,065.50 paid to Brackford Parish Council by the builder (now £2,074,718.92)
```
