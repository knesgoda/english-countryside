# Section 86: favourites and asset collections (register L1: GP-086)

Source: PRD v0.18 SYS-28 launch register, workstream L1 (building and design tools):

- GP-086 Favorites and asset collections: "Save, name and retrieve favorite asset groups across
  sessions; handle missing asset IDs gracefully."

Systems: SYS-03 (building tools), SYS-11 (props), SYS-22 (settings and files).

Status: merged (register: built). Evidence: `evidence/s86_favourites/` (`report.md`, pictures from
the real game, `shots.sh`). Tests: `crates/game/src/favourites.rs` (6) and `fav_ui_tests` (3).

## What a favourite is

A favourite is something to build with: a building type (by definition id, content packs'
included), a prop or a ground paint. A group is a named list of them (up to 20 groups of 40). They
belong to the player, not the village: they are kept in `favourites.ecfav` beside the settings file
(`EC_SETTINGS`, else beside the saves), so they last from one game and one village to the next and
are not in saves or the journal.

| Key | Does |
| --- | --- |
| Alt+F | keep the building, prop or paint in hand in the group in use (again: take it out) |
| Alt+Shift+F | take up the group's next favourite |
| Ctrl+Alt+F | the next group (from an empty last group, back to the first) |
| Ctrl+Alt+Shift+F | name the group (the name box; Enter keeps, Esc lets go) |

While a building, prop or paint tool is in hand, the tool line shows the group and what is in it.

## Missing ids

An item whose id is not installed now (a content pack taken out, an id renamed) is kept in its
group and in the file, shown as "pack.tea_room (missing: not installed now)", and passed over by
Alt+Shift+F, which says how many it passed. When the pack comes back, so does the favourite. Lines
the game does not understand (from a later game) are kept and written back as they were. A file
from a later game, or a damaged one, is reported once and left as it is: favourites made in that
session are not written over it.

Review (/code-review medium): 3 found and fixed test-first: a file that existed but could not be
read (a stray Latin-1 byte) was treated as no file and written over; a group with no name lost its
items to the group before; taking up a favourite prop kept the last prop's line spacing and bend.

## Limits

- Groups of whole tools only: a building's colours, a prop's turn and a paint's width are not kept
  with the favourite (the eyedropper, GP-087, is the place for "another like this").
- Plain text, written whole each change (tiny); two games open at once would each write their own.
