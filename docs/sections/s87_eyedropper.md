# Section 87: eyedropper (register L1: GP-087)

Source: PRD v0.18 SYS-28 launch register, workstream L1 (building and design tools):

- GP-087 Eyedropper tool: "Pick an existing object and place another valid instance with
  appropriate variant settings."

Systems: SYS-03 (building tools), SYS-11 (props), SYS-22 (undo).

Status: merged (register: built). Evidence: `evidence/s87_eyedropper/` (`report.md`, a picture
from the real game, `shots.sh`). Tests: `eyedrop_tests` (5).

## What it picks up

Alt+I (I for the eyedropper, as in most drawing tools):

| Looked at | Takes up |
| --- | --- |
| a building (clicked) | its type, mirrored or not, its heading (to a tenth of a degree), and the colours chosen for its door, windows, walls and roof |
| a prop (clicked) | its kind and its turn |
| painted ground (pointed at, nothing clicked) | that paint |

The tool is then in hand as if chosen by hand: the building ghost shows where it would stand and
refuses where it cannot ("another valid instance": placing runs every check as usual, and a type
not allowed in this era, or from a pack not installed, is refused at once with the reason).
Facing the street is turned off so the heading picked up is kept.

When a building the eyedropper took up is placed, its colours are painted on as the original's
were, each as its own step (Ctrl+Z takes the colours off first, then the building). Colours that a
building cannot take are left as built.

Review (/code-review medium): 3 found and fixed, each with a test: colours picked up stayed set
after another tool was taken up (now let go when the tool changes); a demolished building could be
picked up (now "not there now"); a colour that could not be painted was passed over silently (now
said, with why).

## Limits

- A building's raised ground floor (Section 50) and protection are not copied: protection is a
  decision about that building, not a variant.
- Painted ground is picked by its material; the width stays as set.
