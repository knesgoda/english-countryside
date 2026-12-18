# Section 90: cinematic camera routes (register L1: GP-090)

Source: PRD v0.18 SYS-28 launch register, workstream L1 (building and design tools):

- GP-090 Cinematic route editor: "Author, preview, save and replay camera paths with timing;
  reduced-motion control."

Systems: SYS-18 (camera), SYS-22 (files), SYS-23 (presentation and accessibility).

Status: merged (register: built). Evidence: `evidence/s90_routes/` (`report.md`, pictures from the
real game, `shots.sh`). Tests: `crates/game/src/routes.rs` (7), `route_tests` (4). Game suite 248
pass.

## Making and playing a route

| Key | Does |
| --- | --- |
| Alt+V | add the camera as it is (from above) to the route being made: a key |
| Alt+Backspace | take the last key back |
| Alt+Shift+V | preview the route being made (again, or Esc: stop) |
| Ctrl+Alt+V | keep it beside the saves as "Route N" (N counting this village's routes) |
| Ctrl+Alt+Shift+V | play this village's kept routes in turn (past the last: says so; again starts at the first) |

Timing is authored as you go: each key comes as long after the last as you took between the two
presses, between 1 and 30 seconds (`routes::MIN_GAP_S`, `MAX_GAP_S`), so a route is paced the way it
was made. Up to 64 keys.

Playing glides through every key on a Catmull-Rom curve: what the camera looks at, how far out
(on a log scale, so zooming feels even) and which way it faces (turning the short way round, key to
key). The last key is held for a second, then the route ends. While a route plays it has the camera:
the panels and clock are hidden, camera keys do nothing, following someone waits until it ends, and
photos wait too. Esc stops it (and only stops it).

Reduced motion (the setting, Ctrl+Shift+F4 or the settings panel): a route cuts from key to key
instead of gliding, holding each key for its time, as following does with reduced motion.

Routes are kept in `routes.ecroutes` beside the saves (`EC_OUT`, else `out`), header `ec-routes 1`,
a `route` line (id, village seed, name) and a `key` line per key (seconds, focus, distance, yaw). A
file that cannot be read is left as it is, and routes are then not kept. Opening a save or moving to
the next region forgets the route being made or playing.

## Review

Code review (medium) found 7, all fixed test-first where they are logic: a draft and the "last
played" carried over into another world; Esc to stop a route also dropped the tool in hand; the yaw
of the key after next was turned against the wrong key (the camera swung back); playing dropped the
person being followed; an id at the end of the range overflowed; Alt+Shift+Backspace also took a key
back while unzoning; a photo taken during a route came from a moving camera (now refused).

## Limits

- Routes are from above (the aerial camera); street-level and riding routes are not authored.
- A key's timing is set by the pause while authoring; there is no timeline to edit it afterwards
  (take keys back and add them again).
- No naming box yet: routes are "Route N".
