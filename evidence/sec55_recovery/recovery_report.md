# Section 55: damaged saves recovered, older saves migrated (T-14 G3)

Build ec_headless 0.1.0 (dbe96f5, release, linux x86_64), 752.35ms. 19/19 checks pass.

- [x] a game save says what it is (build, platform, created, version, seed, time, villages, people, packs, parts, size, checksum), and none of it is part of the world: build ec_headless recovery; save 2; seed 0xec540001; tick 234000; when Spring day 3, 2026, 17:00; villages none; people 32; packs custom.almshouses 1 (carried in the save); parts 33; bytes 52103; state 2b04b7dc6ee05875
- [x] a save is read back and loaded before it replaces anything; the save it replaces is kept as the .bak: Ok("Saved village.ecsave (Spring day 3, 2026, 17:00, hash 2b04b7dc6ee05875)"); Ok("Saved village.ecsave (Spring day 4, 2026, 17:00, hash 023aa8283ec24cb3)")
- [x] a save mangled on its way to disk (a byte changed, cut short) is not saved: the last save and its backup are as they were: FlipAt(26614): Not saved: the copy on disk is not what was written. The last save, village.ecsave, is as it was | CutAt(35486): Not saved: the copy on disk is not what was written. The last save, village.ecsave, is as it was | FlipAt(20): Not saved: the copy on disk is not what was written. The last save, village.ecsave, is as it was
- [x] a crash part way through writing leaves the last save opening; a finished save left before its rename is found: half written: opened the file; whole but not renamed: opened village.ecsave.tmp
- [x] three autosaves rotate, newest first, the oldest going; a failed autosave changes none of them: autosave days [7, 6, 5]; failed: Not autosaved: the copy on disk is not what was written. The autosaves are as they were
- [x] every part of a copy damaged in turn is refused, the part named; the original is untouched: 33 of 33 parts; e.g. meta: it does not match the checksum its envelope recorded / decode error: chunk `meta` is damaged (hash mismatch); geography: it does not match the checksum its envelope recorded / decode error: chunk `geography` is damaged (hash mismatch)
- [x] a copy with any one part damaged (but its meta and journal) is rebuilt exactly from its own journal: every part matches what the save recorded; the damaged file stays and a copy is kept beside it: 31 of 31; slowest 3 ms
- [x] the delivery fixture is rebuilt from its journal too (it did not start from a blank map): cfd92124a3df9883
- [x] with its journal damaged as well, the newest backup of the same game opens (not another game's from the same seed), saying how much game time is lost; the damaged file stays and a copy is kept: village.ecsave could not be opened (it does not match the checksum its envelope recorded): opened autosave-2.ecsave instead (Spring day 4, 2026, 17:00, 1 day of game time earlier); a copy of it is kept as village.ecsave.damaged-1
- [x] with no save at all, nothing else is opened in its place: the autosaves beside it may be another game's: quicksave.ecsave could not be opened (it is missing), and no backup of it could be opened either
- [x] the game gives rebuilding a time limit (it re-simulates the whole history): past it the rebuild stops, the newest backup opens and the message says so: limit.ecsave could not be opened (it does not match the checksum its envelope recorded; rebuilding it from its own journal was stopped after 0 seconds (`ec_headless recover` takes as long as it needs)): opened limit.ecsave.bak instead (Spring day 3, 2026, 17:00, 1 day of game time earlier); a copy of it is kept as limit.ecsave.damaged-1
- [x] 1000 random corruptions of a save: never a crash, never a different world (each is refused or opens the same world); the refused ones sampled are rebuilt exactly or left for a backup: 999 refused (120 not text, 0 by the guard: the reader failed part way), 1 the same world (the change was in the envelope's words), 0 different; of 100 refused copies tried on their journal, 45 rebuilt exactly, the rest left for a backup
- [x] forged edits (a part changed and its checksum recomputed) are refused by the envelope's checksum; in a bare save they never crash the game: 182 of 182 forged copies refused; bare saves: 158 refused (0 by the guard), 24 opened as edited by hand
- [x] saves from a newer build (newer file, newer save, a part this build does not know) are refused with the reason and nothing lost, even with a backup beside them; the read-only look still lists their parts; a part's name damaged by a byte is damage, not a newer build: it was written by a newer build (file version 2; this build reads up to 1): it was not opened, so nothing in it is lost | decode error: save version 3 is newer than this build supports | decode error: this save has a part called `orchards`, which this build does not know: it was made by a newer build. It was not opened, so nothing in it is lost
- [x] a save that uses a content pack carries it: the envelope lists it and the save opens without the packs folder: custom.almshouses 1 (carried in the save)
- [x] save fixtures from earlier gates (G0 version 1, G0 version 2, G1, and one written by the G2 build) migrate: everyone kept, they run on with their invariants and save again the same way: 4 fixtures
- [x] migration: a dry run writes nothing; a real one keeps the original, says what it converted and saves in this build's layout; a second run changes nothing: dry run: `folk` converted to this build's layout; an envelope added: what the save is, kept outside the world; then: the original kept as old.ecsave.pre-migration; Saved old.ecsave (Spring day 1, year 1, 09:00, hash 950a0b94ca4bf469)
- [x] opening a save does not move time on: the same tick, the same events waiting, the same world: Spring day 4, 2026, 17:00
- [x] diagnostics to share name the save file, never the folders it is in: 56 lines

## What happened

    Market Street at Spring day 3, 2026, 17:00: 32 people, 33 parts, hash 2b04b7dc6ee05875
    Migrated G0: the delivery fixture, version 1 (one stream) (v1_mid_route.ecsave): version 1 save (one stream): read and converted to version 2 parts; everyone kept, runs on with its invariants, saves again the same
    Migrated G0: version 2 before people's records changed (Section 8) (v2_pre_folk_mid_route.ecsave): `folk` converted to this build's layout; everyone kept, runs on with its invariants, saves again the same
    Migrated G1: the paired village fixture (T-04), people on the stairs (g1_t04_village_on_the_stairs.ecsave): already in this build's layout; everyone kept, runs on with its invariants, saves again the same
    Migrated G2: a family's housing support, written by the G2 build (48485a1) (g2_housing_family.ecsave): already in this build's layout; everyone kept, runs on with its invariants, saves again the same

## A copy with its people part damaged, looked at (read only)

```
village.ecsave: save version 2
  build: ec_headless recovery
  created: 2
  save: 2
  seed: 0xec540001
  tick: 320400
  when: Spring day 4, 2026, 17:00
  villages: none
  people: 32
  packs: custom.almshouses 1 (carried in the save)
  parts: 33
  bytes: 52316
  state: 023aa8283ec24cb3
  part meta (26 bytes): sound
  part geography (4279 bytes): sound
  part built (3561 bytes): sound
  part economy (5754 bytes): sound
  part folk (9558 bytes): damaged
  part logistics (6 bytes): sound
  part journal (8497 bytes): sound
  part events (594 bytes): sound
  part construction (380 bytes): sound
  part network (77 bytes): sound
  part finance (655 bytes): sound
  part life (53 bytes): sound
  part transport (23 bytes): sound
  part dogs (59 bytes): sound
  part health (692 bytes): sound
  part emergency (285 bytes): sound
  part weather (303 bytes): sound
  part works (1645 bytes): sound
  part regional (104 bytes): sound
  part funerals (56 bytes): sound
  part calendar (21 bytes): sound
  part condition (5969 bytes): sound
  part winter (181 bytes): sound
  part medical (58 bytes): sound
  part grants (12 bytes): sound
  part tenure (275 bytes): sound
  part gateway (218 bytes): sound
  part visitors (51 bytes): sound
  part utilities (51 bytes): sound
  part packs (2618 bytes): sound
  part zoning (3055 bytes): sound
  part placement (1818 bytes): sound
  part redevelop (415 bytes): sound
  problem: it does not match the checksum its envelope recorded
  problem: part `folk` is damaged
```

## Diagnostics to share, for a copy with its journal damaged too

# Save diagnostics: village.ecsave

village.ecsave could not be opened (it does not match the checksum its envelope recorded): opened autosave-2.ecsave instead (Spring day 4, 2026, 17:00, 1 day of game time earlier); a copy of it is kept as village.ecsave.damaged-1

```
village.ecsave: save version 2
  build: ec_headless recovery
  created: 4
  game: a
  save: 2
  seed: 0xec540001
  tick: 406800
  when: Spring day 5, 2026, 17:00
  villages: none
  people: 32
  packs: custom.almshouses 1 (carried in the save)
  parts: 33
  bytes: 52997
  state: d75c98f3903781d9
  part meta (26 bytes): sound
  part geography (4279 bytes): sound
  part built (3561 bytes): sound
  part economy (5866 bytes): sound
  part folk (9622 bytes): damaged
  part logistics (6 bytes): sound
  part journal (8497 bytes): damaged
  part events (594 bytes): sound
  part construction (380 bytes): sound
  part network (77 bytes): sound
  part finance (655 bytes): sound
  part life (53 bytes): sound
  part transport (23 bytes): sound
  part dogs (59 bytes): sound
  part health (1025 bytes): sound
  part emergency (285 bytes): sound
  part weather (360 bytes): sound
  part works (1722 bytes): sound
  part regional (104 bytes): sound
  part funerals (56 bytes): sound
  part calendar (21 bytes): sound
  part condition (5969 bytes): sound
  part winter (217 bytes): sound
  part medical (58 bytes): sound
  part grants (12 bytes): sound
  part tenure (275 bytes): sound
  part gateway (218 bytes): sound
  part visitors (51 bytes): sound
  part utilities (51 bytes): sound
  part packs (2618 bytes): sound
  part zoning (3055 bytes): sound
  part placement (1818 bytes): sound
  part redevelop (416 bytes): sound
  problem: it does not match the checksum its envelope recorded
  problem: part `folk` is damaged
  problem: part `journal` is damaged
```
