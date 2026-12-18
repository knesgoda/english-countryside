# Section 81: lines of props (register L1: GP-004)

Source: PRD v0.18 SYS-28 launch register, workstream L1 (building and design tools):

- GP-004 Prop line tool: "Draw straight/curved runs of trees, hedges, fences or lights with
  spacing and preview; undo as a batch."

Systems: SYS-03 (placement), SYS-16 (works), SYS-17 (green space), SYS-22 (persistence).

Status: merged. Checks: `ec_headless proplines` (7). Evidence: `evidence/s81_proplines/`
(`report.md`, pictures from the real game, `shots.sh` that took them). Tests:
`crates/sim/src/prop_lines_tests.rs` (6), the report's own test, and the game's
`prop_line_ui_tests`.

## A line of props

`PropLine { kind, a, b, bend, spacing_mm }` ("propline") is one build: any of the ten prop kinds,
from `a` to `b`, straight or bent through one point (the same curve as a curved road), one prop
every `spacing_mm` along it. Each prop faces to the left of the line. Spacing is 0.2 m to 50 m;
at most 500 props in one line.

Default spacing: fence panels and hedges end to end (their length less 10 cm, so the runs touch),
street lamps 30 m, trees 10 m, bollards 1.5 m, anything else 3 m. A run of fence panels or hedge
starts and ends flush with the two clicks: its panels close up evenly (never further apart than the
spacing) so the last one ends where the line does; a run shorter than one panel takes one in the
middle. Other props start on the first click.

Every spot is checked exactly as a single prop is (Section 80), and against the props placed
earlier in the same line. A spot that cannot take one is left out and named with the reason ("at
89 m, it would block the footpath (Footpath 1)"), so a hedge leaves a gap where a path crosses it.
If not one spot fits, the line is refused, saying why.

One build means one journal entry and one undo: Ctrl+Z takes back the whole line. In Management
one quote pays for every prop in it (council of the start point).

## In the game

With the props tool (Ctrl+B): **Shift+click** starts a line and Shift+click again ends it;
**Alt+click** first sets the bend; **, .** change the spacing by a tenth; **Esc** (or right-click) drops the line and keeps the tool. Taking the next kind (Ctrl+B again) goes back to that kind's own spacing.
While a line is open every spot is drawn green or red as a preview. A plain click still places one
prop.

## Limits

- One bend per line (as for roads). Longer shapes are drawn as several lines.
- Spots left out are not moved to the nearest place that would take them.
