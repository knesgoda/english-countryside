# ADR-0002: grow Bevy into our own engine, one measured plug-in at a time

Status: proposed (17 December 2026). Extends ADR-0001; does not replace it. Research and an
isolated spike only: nothing in `crates/game` or the sim changed.

## Context

On 15 and 16 December 2026 Kevin asked to move to Unity and eventually build our own engine.
The plan he liked instead: keep Bevy and grow it piece by piece into our own engine, with Unity
only as a comparison. This ADR checks that plan against measurements and gives the build order,
the fork question, a time estimate and what the water work (Rowan's Sierra Water directive)
should target.

## What we measured

`crates/engine_spike` (not a default member, not used by the game) draws one synthetic town four
ways. The town is the T-15 "town" size: 30,000 people and 3,000 vehicles moving every frame, and
11,664 buildings on a 1.3 km grid, seen from a fixed orbit with a zoom pulse. Each run writes a
result file; `crates/engine_spike/run_bench.sh` runs the whole ladder.

| Renderer | What it is |
|---|---|
| `naive` | Bevy as the game uses it today: one mesh and one material per building, one entity per person and vehicle |
| `batched` | Stock Bevy used well: shared meshes, an 8-colour material palette, automatic instancing |
| `plugin` | **Our own render plug-in inside Bevy**: three instance buffers, three draw calls, no entity per mover (about 300 lines) |
| `wgpu` | A from-scratch renderer on wgpu and winit with no Bevy at run time (about 400 lines) |

People can be drawn with Bevy's default capsule (about 1,000 triangles, what the game uses now)
or a low-detail one (about 80 triangles, `EC_SPIKE_PERSON=low`).

### Cloud container (software GPU, relative only)

llvmpipe (CPU rasteriser), 4 cores, 640x360, low-detail people, 300 frames. Frame times here are
dominated by software rasterisation, so only the ordering means anything:

| Renderer | Mean ms | p95 ms | vs naive |
|---|---|---|---|
| naive | 111.0 | 171.0 | 1.00x |
| batched | 108.7 | 164.1 | 1.02x |
| plugin | 80.6 | 105.1 | 1.38x |
| raw wgpu | 70.4 | 107.2 | 1.58x |

Files: `evidence/engine_spike/container/`. The contact sheet shows the plug-in, batched and raw
wgpu views drawing the same town. (The sheet caught one real bug before any numbers were kept:
the plug-in's shader import path was wrong and it drew nothing.)

### Reference Mac (Apple M5, 1920x1080)

PENDING: needs a Remote Control run on Kevin's Mac (`crates/engine_spike/run_bench.sh`).

## Findings

1. **Our own plug-ins inside Bevy are the cheap, real win.** The plug-in path drops 33,000
   entities and draws the town in three calls, and it uses only Bevy's public API (pipelines,
   render phases, WESL shaders, the view bind group). No change to Bevy itself was needed.
2. **The Mac matters more than usual.** Bevy's GPU-driven rendering (multi-draw indirect and GPU
   culling) is not available on Metal; Bevy's platform table lists both as unsupported on macOS
   and iOS, and the wgpu change that would add Metal indirect command buffers was still under
   review when checked. On Kevin's M5, Bevy falls back to one draw per batch, so batching our own
   instances matters more on Mac than on Windows.
3. **Two cheap fixes for the game, when we do the speed pass** (Kevin, 12 December: build
   first, optimise after): the game creates a new mesh and a new material for nearly every
   building (`meshes.add(Cuboid::from_size(..))` per building), which defeats Bevy's batching;
   and people use the 1,000-triangle capsule at every distance. Shared meshes plus a
   low-detail person at town zoom are hours of work, not weeks.
4. **A from-scratch renderer is only a little faster at drawing, and is missing everything
   else.** The raw wgpu spike beat our Bevy plug-in by about 13% in the container. It has no UI,
   text, input mapping, asset loading, audio, shadows, culling or level of detail. The game's
   Bevy UI and tools alone are about 19,000 lines (`crates/game`). Rebuilding those before
   players see anything new is months, and it would not make the town look or run better.

## Decision (proposed)

1. **Stay on Bevy and grow our engine inside it** as a new crate, `ec_render`, of our own render
   plug-ins. The order:
   1. City-scale instancing and level of detail: buildings, people, vehicles (the spike's
      plug-in, hardened: frustum culling per chunk, 2 or 3 detail levels, shadows).
   2. Water (Rowan's directive; see below).
   3. Terrain (heightfield chunks, chalk, clay and stone ground).
   4. Sky, weather and lighting (time of day, overcast English light, rain, mist).
   5. Vegetation (hedgerows, trees and fields, instanced with wind).
2. **Every replacement must beat what it replaces** on the M5, measured with `run_bench.sh`
   style result files and a screenshot of both, before the game uses it.
3. **The sim stays engine-agnostic.** `ec_render` reads sim state; it never decides anything.
4. **Do not fork Bevy yet** (a change from the plan Kevin saw; reason below). Pin the crates.io
   release and keep our code in our own crates. Fork only on the day we need to change Bevy's
   own code, and then as narrowly as possible.
5. **Upgrade Bevy on purpose, once per release.** Bevy ships a minor release every three to four
   months (0.20 on 8 October 2026). Wait for the first patch release, upgrade in one dedicated
   PR, and pass the frame ladder and the screenshot set before merging.

### Why not fork Bevy now

A fork is worth it when you change the engine's own code. The spike needed no such change. A fork
we are not changing still has to be merged with about 800 upstream PRs every release, and every
merge risks conflicts in code we did not write. The same "it is our engine" result comes from our
own crates on top of Bevy's plug-in API, which survive upgrades with a migration guide instead of
a merge. When a real Bevy change is needed:

1. Fork `bevyengine/bevy` into Kevin's GitHub (Kevin confirms first, since it is a new repo).
2. Branch from the exact release tag we use (for example `v0.20.1`), make the one change, and
   point the game at it with `[patch.crates-io]` in `Cargo.toml`.
3. Offer the change upstream as a Bevy PR, so the fork can be dropped at the next upgrade.
4. Each upgrade: rebase only our patches on the new tag, rerun the ladder.

## Time estimate

Kevin is right that writing code is fast: most of the PRD was built in five days. The slow parts
of renderer work are different: each step has to be seen and measured on the M5, and look right
to Rowan. Working days of Claude's time, assuming Mac runs are available when needed:

| Step | Coding | Includes |
|---|---|---|
| Game speed fixes (shared meshes, person LOD) | 0.5 to 1 day | before/after on the M5 |
| `ec_render` instancing, culling, LOD, shadows | 2 to 4 days | the spike, hardened |
| Water plug-in | 5 to 10 days | after the Sierra Water research and its 5 benchmarks |
| Terrain | 3 to 5 days | |
| Sky, weather, lighting | 3 to 5 days | |
| Vegetation | 3 to 5 days | |

That is about 17 to 30 working days of coding, so **about 3 to 6 weeks on the calendar** for a
renderer that is mostly ours, with Bevy still doing windows, input, UI, assets and audio.
Waiting on Mac runs and art reviews is most of the spread. A from-scratch engine that also
replaces Bevy's UI, input, assets and audio would be several months on top, for little gain.

## Unity, compared

| | Grow Bevy (proposed) | Unity 6 |
|---|---|---|
| Cost | Free (MIT/Apache) | Personal free under $200K revenue or funding; Pro from $2,310 a year above that; no runtime fee |
| Work to switch | None | Rewrite `crates/game` (about 19,000 lines) in C#, plus a C bridge to the Rust sim |
| City-scale drawing | Our plug-ins (this spike) | Entities Graphics / GPU instancing, mature |
| How Claude works | All code, built, tested and benchmarked from the command line | Editor-centred; scenes and prefabs are harder to review and test headless |
| Reason to choose it | | A team of human Unity developers joins, or our plug-ins miss the bar |

Unity stays the fallback named in ADR-0001; nothing measured here calls for it.

## What the water work should target

The Sierra Water research (queued) should aim at a **Bevy render plug-in inside `ec_render`**:

- WESL shaders and our own pipelines through Bevy's render graph, as in the spike; compute passes
  for the visual water surface.
- Metal first (the M5), with no reliance on multi-draw indirect or GPU culling, which Metal lacks
  in Bevy today; Windows/Vulkan/DX12 later.
- Reads water levels, flows and flood extents from the deterministic sim (`sim_geography`) as a
  per-frame snapshot buffer. The visual simulation never feeds back into gameplay.
- No Bevy fork: if Sierra Water needs an engine change, it goes through the fork rule above.
- Each of the 5 benchmark scenes reports with the same result-file format as this spike.

## Sources (checked 17 December 2026)

- [Bevy 0.20 release notes](https://bevy.org/news/bevy-0-20/) (8 October 2026: WESL shaders, mesh shaders, Solari on macOS)
- [Bevy 0.16 release notes](https://bevy.org/news/bevy-0-16/) (GPU-driven rendering and its platform table: multi-draw and GPU culling unsupported on macOS)
- [Bevy release process](https://bevy.org/learn/contribute/project-information/release-process/) (a release every three to four months)
- [wgpu PR 9640](https://github.com/gfx-rs/wgpu/pull/9640) (Metal indirect command buffers for multi-draw; open when checked)
- [Unity plans and pricing](https://unity.com/products/pricing-updates)
- Bevy 0.20.1's `custom_shader_instancing` example, which the plug-in path is based on
