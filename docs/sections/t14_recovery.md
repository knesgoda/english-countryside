# Section 55: damaged saves recovered, older saves migrated (G3, T-14)

Source: T-14 G3: "G3 corrupts a save copy and verifies recovery and migration of a prior fixture."
SYS-22: atomic save to a temporary file, validate checksum and schema, then commit by renaming;
autosave with rotating backups and last-known-good recovery. Save metadata: world, version, seed,
calendar, content pack dependencies, platform and build, creation time and checksums. Load without
the simulation advancing until valid. Saves are never reset by an update. Migrations with forward
conversion, dry runs, backup, idempotence where feasible, diagnostics and old fixture coverage.
Automatic recovery after a crash or failed save; never overwrite the last good file with an
invalid one. An explicit warning for unsupported saves or mod dependencies, with a safe read-only
or recovery path and no silent deletion. Diagnostics exported separately, without personal paths.

Before this section (G0, Section 6) a save was already split into named parts, each with its own
checksum, and a damaged part was refused by name. What was missing: the game wrote over its save
in place, kept no backups and no autosaves, could not recover anything, and a part written by a
newer build was silently dropped on load (found here, see Findings).

Status: in review. Evidence: `evidence/sec55_recovery/recovery_report.md` (17 of 17),
`recovery_diagnostics.md`, `recovered_load.png` and `game_recovered_diagnostics.md`. Tests:
`crates/sim/tests/recovery.rs` (14) and the game's `saves_tests` (3). Run it:
`cargo run --release -p ec_headless -- recovery`.

## Design

### What a save says about itself

A game save on disk is now a short envelope, then the world exactly as before:

```text
ECFILE 1
build ec_game 0.1.0 (macos aarch64)
created 1765623456
save 2
seed 0xec540001
tick 234000
when Spring day 3, 2026, 17:00
villages Market Street
people 32
packs custom.almshouses 1 (carried in the save)
parts 33
bytes 52103
state 2b04b7dc6ee05875
end
ECSAVE 2 33
...
```

The envelope is no part of the world: not its hash and not its replay, so the same world saves to
the same `ECSAVE` text with or without it. `state` is the world's hash and also the checksum of
everything after `end`; `bytes` is its length. `created` is seconds since 1970 in the game (the
headless report uses a counter so its output stays the same run to run). Saves without an envelope
(every save before this section, and the headless reports' saves) still load.

### Writing a save

1. The save is written to `<name>.tmp` and flushed to disk.
2. It is read back. The copy must be exactly the bytes meant, must be text, and must load to a
   world with the same hash. If any of that fails the temporary file (ours) is removed and the
   message is "Not saved: <why>. The last save, <name>, is as it was."
3. The save it replaces is copied to `<name>.bak` (through a temporary file and a rename) if it
   was sound. A damaged one is never made the backup: it is kept aside instead.
4. The temporary file is renamed over the save.

A crash at any point leaves either the old save or the new one whole. A finished `.tmp` left by a
crash before the rename is found when the save will not open.

### Autosaves

`autosave-1.ecsave` (newest) to `autosave-3.ecsave`. A new autosave is written and checked as a
temporary file first; only then is the oldest removed, the others shifted down, and the new one
renamed to `autosave-1`. A failed autosave changes none of them. The game autosaves once a game day,
at the first moment after 03:00.

### Opening a save

Nothing is advanced while a save is checked: opening gives the same tick, the same events waiting
and the same world.

1. The file opens if its envelope's length and checksum match and every part matches its own
   checksum.
2. If not, a copy is kept beside it as `<name>.damaged-1` (`-2` and so on; an identical copy is not
   kept twice). Nothing is ever deleted.
3. The world is rebuilt from the save's own journal: a blank map (or the delivery fixture) with
   every command replayed at its tick, up to the save's time. It is accepted only if every part it
   produces matches, name and checksum, what the damaged save's manifest recorded. So the rebuilt
   world is exactly the saved one, or it is not used.
4. Otherwise the newest backup that loads, from the same seed and no later than the damaged save,
   is opened: the `.bak`, a finished `.tmp`, then the autosaves. The message says how much game
   time that loses ("1 day of game time earlier").
5. If nothing opens: "<name> could not be opened (<why>), and no backup of it could be opened
   either." The file is left as it is.

Any reader failure part way through a damaged file is caught and treated as a damaged save, never
a crash.

### Saves from a newer build

Refused with the reason, and the file is untouched: a newer envelope ("it was written by a newer
build (file version 2; this build reads up to 1): it was not opened, so nothing in it is lost"), a
newer save version, or a part this build does not know ("this save has a part called `orchards`,
which this build does not know: it was made by a newer build"). The read-only look
(`ec_headless saveinfo`) still lists every part and marks the unknown one.

### Migration

`ec_headless migrate FILE... [--dry-run]` reads a save in any layout this build knows (version 1
single stream, version 2 parts in older layouts), says what it converts (a part added since, a part
converted to this layout, a part no longer kept), and with `--dry-run` writes nothing. A real run
keeps the original as `<name>.pre-migration` (the first one only), then writes it in this build's
layout through the checked write above. A second run changes nothing. The game migrates on load
the same way and writes the new layout at the next save.

### Diagnostics

`<name>.diagnostics.md`, written beside a save that needed recovery or could not be opened, and by
`ec_headless recover FILE`: what happened, the envelope, each part with its size and whether it is
sound, damaged, cut short or unknown, and the problems found. It names the save file only, never
the folders it is in.

### The game

- `F5` saves with the checked write; the message is "Saved village.ecsave (<when>, hash ...)" or
  "Not saved: ...".
- `F9` opens the save, recovering it if it is damaged, and says from what.
- `Shift+F9` opens the newest autosave.
- One autosave a game day after 03:00.
- `EC_LOAD` (the QA start) opens a save the same way, so a damaged one shows its recovery message.

### Headless

`ec_headless recovery` (the report), `saveinfo FILE...` (read-only look), `migrate FILE...
[--dry-run]`, `recover FILE` (writes `FILE.recovered` and `FILE.diagnostics.md`).

## Results

`ec_headless recovery`: 17 of 17 in about half a second. Market Street on day 3 (32 people, 33
parts, a content pack in use and building works under way):

- Every one of the 33 parts damaged in turn is refused by name; 31 of 31 copies with one part
  damaged (all but the meta and the journal) are rebuilt exactly from their own journal (slowest
  5 ms). The delivery fixture rebuilds too.
- With the journal damaged as well, `autosave-1` opens, one day of game time earlier, and the
  damaged file is kept as `village.ecsave.damaged-1`.
- 1,000 random corruptions (a byte changed, the file cut short, bytes removed, noise inserted or a
  line repeated): never a crash and never a different world. 999 refused, 1 opened as the same
  world (the change was in the envelope's words). Of 100 refused copies tried on their journal, 44 rebuilt exactly; the
  rest were left for a backup.
- 182 of 182 forged edits (a part changed and its checksum recomputed) are refused by the
  envelope. Without an envelope, 158 are refused and 24 open as edited by hand, as before this
  section.
- A save mangled on its way to disk (a byte changed, cut short) is not saved, and the last save
  and its backup are as they were. A crash halfway through writing leaves the last save opening.
- Prior fixtures from G0 (version 1 and an early version 2), G1 and one written by the G2 build
  migrate: everyone kept, they run on an hour with their invariants and save again the same way.
- Beyond the report: all 73 saves committed in the repository and 86 older versions of them from
  git history (159 files) load with this build.

The game screenshot (`recovered_load.png`) is the Section 54 Market Street save with one byte
changed in its people: the game reopens it from its own journal and says so.

## Findings

1. **A part from a newer build was silently dropped.** Before this section a save with a part this
   build did not know loaded without it, and the next save lost it for good. Reproduced with a
   failing test, then fixed: every part name this build writes is listed (`KNOWN_CHUNKS`, kept
   complete by a test that reads the save code), and an unknown one is refused.
2. **Every saved world is its own backup.** Because the simulation is deterministic and every
   change is a journaled command, a save with any part but its journal damaged can be rebuilt
   exactly. Recovery is then as slow as re-simulating the save's whole history.
3. **A save without an envelope can be edited by hand.** A changed part with its checksum
   recomputed opens (24 of 182 forgeries in bare saves). That is how saves worked before this
   section and is kept so older saves load; the envelope's checksum catches it in new saves.
4. **A failed save gave the wrong reason.** While writing this section, a byte changed on its way
   to disk was reported as "not text". Reproduced with a failing test and fixed ("the copy on disk
   is not what was written").

## Limits

- Rebuilding from the journal needs the whole journal and a known start (a blank map or the
  delivery fixture). The journal is never trimmed, so it grows with every command, and rebuilding
  costs the time to re-simulate everything since the start.
- No chunked or incremental saves for very large worlds yet; every save is one file written whole
  (SYS-22's metropolitan-scale manifest is for later). Save and load times are not yet benchmarked
  at scale.
- The autosave runs on the game's main thread.
- The game keeps one manual save (`out/village.ecsave`) and three autosaves; there is no save
  browser yet.
