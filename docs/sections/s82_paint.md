# Section 82: painting the ground (register L1: GP-008)

Source: PRD v0.18 SYS-28 launch register, workstream L1 (building and design tools):

- GP-008 Custom surface painting: "Paint cobble, gravel, brick, paving, mud and grass on supported
  terrain; persist/undo."

Systems: SYS-01 (terrain), SYS-03 (placement), SYS-16 (works), SYS-22 (persistence).

Status: merged. Checks: `ec_headless paint` (7). Evidence: `evidence/s82_paint/` (`report.md`,
pictures from the real game, `shots.sh` that took them). Tests: `crates/sim/src/ground_paint_tests.rs`
(6), the report's own test, and the game's `paint_ui_tests` (2).

## Painted ground

The ground is painted in squares a metre across, kept only where painted. Materials, append-only:
natural ground (lifts paint), grass, mud, gravel, paving slabs, brick paviours, cobbles.

`PaintGround { mat, a, b, width_mm, boxed }` ("groundpaint") paints a band 1 m to 30 m wide from
`a` to `b` (round at the ends; `a` = `b` a dab), or the box with corners `a` and `b`. A square is
painted when its middle is inside. At most 40,000 m² at once. One stroke is one build: one journal
entry, one undo. Saved in the chunk `groundpaint` as rows of squares, only once something is
painted.

## Supported ground

When it is laid, paint keeps out from under standing buildings, out of a street's carriageway (as
designed; no square reaches over the kerb), brooks,
fields, flood defences, the railway and castle walls. Hard surfaces keep off ground steeper than they
can be laid on: cobbles 1 in 4, gravel and brick 1 in 8, slabs 1 in 10; grass and mud go anywhere.
Squares that cannot take it are left out and counted by reason ("33 m² left out: 24 m² in the road
(Road 1), 9 m² under Cottage 2"). Lifting paint is always allowed.

## Price

In Management the council pays per square metre that changes (squares already that material are
free): grass £18, mud £8, gravel £45, brick paviours £95, paving slabs £110, cobbles £180, lifting
£15. 2026 tuning values inside UK installer ranges (less.co.uk, Checkatrade and bestbuilders 2026
guides: block paving and patios roughly £60 to £150 a m², gravel £30 to £60, turf £10 to £25).

## In the game

- **Ctrl+G** is the paint tool (again: the next material, ending with natural ground to lift).
- Click where it starts, click where the band ends; **Shift+click** paints the box between the two
  clicks instead; **Alt+click** paints a dab. **, .** make the band 1 m narrower or wider. **Esc**
  drops the stroke and keeps the tool.
- While drawing, the outline is green (red if nothing would be painted) and squares that would be
  left out are crossed in red. The tool line names the material under the cursor.
- Painted ground is one flat mesh of coloured squares, made again when the paint changes, lying
  under paths, roads, crops and water. The preview is worked out again only when the cursor moves
  to another square or something is built.

## Limits

- Paint is the look and the record of the ground. Nothing else reads it yet: rain soaking into grass
  but running off slabs, and walkers preferring paths, come later.
- Paint already laid stays where it is when something is built over it later: a building covers it
  (it shows again if the building goes), and a road, path, field or water is drawn over it (paint
  lies under every other flat layer).
- The game still draws the land flat (terrain art is T-12).
