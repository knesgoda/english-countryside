# ADR-0003: water in two layers, four tiers

Status: **accepted** (17 December 2026; Kevin chose "Approve, terrain first": a minimal terrain
heightfield comes before any water integration, changing ADR-0002's order). Each integration
step still needs his approval before it touches production. Nothing in `crates/sim`, `crates/game` or the save format changed. Evidence:
`docs/research/water/REPORT.md`, prototype in `crates/water_core` and `crates/water_lab`.
Phase 1's heightfield: Section 73 (`crates/sim/src/terrain.rs`, `docs/sections/s73_terrain.md`),
the first step that touches the sim and the save format (a new `terrain` chunk); nothing else
reads it yet.
Phase 2's first step, the water reading the ground: Section 77 (`crates/sim/src/ponds.rs`,
`docs/sections/s77_ponds.md`), approved by Kevin on 18 December: rain gathers in hollows, a brook
over the top of its valley spreads onto the land beyond (still the lumped G1 brook; no G2 zones yet).

## Context

Rowan's water directive asks for water that looks and behaves like RDR2 or KCD rivers in an
English landscape (chalk streams, mill races, ponds, navigable rivers, floods) at city-builder
scale, Metal first. ADR-0002 made water the first of our own render plug-ins inside Bevy.

Today the game has:
- `crates/sim/src/water.rs`: an integer, lumped brook model (Manning flow, quick/slow/deep
  stores, fords and bridges, road closures at 30 mm wading and 150 mm driving depth).
- `defences.rs`, `damage.rs`, `weather.rs`: flood defences, flood harm, rain.
- `crates/game/src/water_view.rs` and `wet_view.rs`: flat ribbons, rain rings, puddles.
- **No terrain heightfield.** The world is flat. Water that runs downhill needs ground with
  height, so this is the first blocker for anything beyond ribbons.

## Decision (proposed)

Split water into a **gameplay layer** that is part of the deterministic sim, and a **visual
layer** that only reads it.

### Gameplay layer (deterministic, integer, in the sim, saved)

| Tier | What it is | Where it runs | Fidelity |
|---|---|---|---|
| G1 Reach network | Every brook, river and canal in the region as a graph of reaches; today's `water.rs` generalised (flow, stage, closures, floods per reach) | Whole region, every tick | Lumped, cheap, always on |
| G2 Active hydraulic zones | Integer 2D shallow water (virtual pipes) on a grid of cells, only where something is happening: a flood, a breached defence, a mill race being dug, a weir being built, the place the player is editing | A handful of zones, each up to about 512 x 512 at 1 m | Full 2D, exact mass budget, terrain edits, walls |

G1 feeds G2 its boundary inflows and stages; G2 hands back outflow and flooded cells. Zones
open and close on rules (flood risk, player edits, an incident), not on the camera. That keeps
the sim's answer independent of where the player looks.

### Visual layer (GPU, render only, never writes back)

| Tier | Camera distance | What draws | Source data |
|---|---|---|---|
| T1 Distant | Far map, region view | Painted ribbons and lakes in the terrain shader, no geometry of their own | G1 stage per reach |
| T2 Regional | Town view | Flat water meshes per reach with flow-mapped normals, sky reflection, depth tint | G1 + terrain |
| T3 Near | Street view, under about 300 m | Full shader: screen-space reflection and refraction, absorption, foam, wakes, shore fade | G1 or G2 snapshot |
| T4 Active zone | Wherever a G2 zone is open and on screen | T3 shading on a mesh that follows the zone's cells: moving surface, flood fronts, overtopping | G2 snapshot |

### Rules

1. The sim never reads a float from the renderer. The renderer reads a snapshot (depths,
   velocities) once per frame and may interpolate between sim steps.
2. G2 is integer fixed point (micrometre depths, Q16 coefficients) and conserves water to the
   micrometre-cell. Its state goes in a versioned save chunk and in the state hash.
3. The visual layer lives in our `ec_render` crate as a Bevy plug-in (ADR-0002), WESL shaders,
   Metal first, no reliance on multi-draw indirect or GPU culling.
4. Visual simulation that does not matter to gameplay (ripples, small wakes, spray) may run on
   the GPU and may differ between machines.
5. Do not port Sierra Water. Use its published methods where they help (see REPORT.md).

## Alternatives considered

- **Port Sierra Water.** Rejected: JavaScript on WebGL2, a fixed valley with baked response
  tables, floats, no terrain editing. A rewrite would be the same work as our own code.
- **GPU shallow water for gameplay.** Rejected for G2: GPU floats differ between Metal, Vulkan
  and DirectX, which breaks determinism and saves. Fine for visual-only effects.
- **`bevy_water` crate.** Rejected: vertex-height ocean waves, last released for Bevy 0.16, no
  rivers or flow.
- **FFT ocean (Tessendorf).** Not needed: England's inland water is rivers, ponds and canals.
  Could be added later for a coast.
- **SPH / FLIP particles.** Too costly for a city builder; only for small effects.

## Consequences

- A **minimal terrain heightfield** must land before or together with G2 and T4. ADR-0002
  ordered water before terrain; this ADR proposes swapping or merging them.
- `water.rs` keeps its role and grows into G1; its existing tests and saves stay valid.
- New save chunk for active zones (versioned), a migration only when it lands.
- Measured cost (container, see REPORT.md): a 512 x 512 zone steps in about 3 ms on one
  slow CPU core; the 1x benchmark places step in 0.07 to 0.53 ms. M5 numbers still to come.
