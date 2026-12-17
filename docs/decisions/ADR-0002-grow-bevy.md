# ADR-0002: grow Bevy into our own engine, one measured plug-in at a time

Status: accepted (17 December 2026; Kevin chose "wait until we need it" on forking). M5 runs the same day. Extends ADR-0001; does not replace it. Research and an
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

### Reference Mac (Apple M5, 17 December 2026)

Two passes on Kevin's M5 (Metal, on mains power): 17 runs windowed at 1920x1080 and 8 in
borderless fullscreen at the native 3024x1898. **Most runs were held at exactly 60 fps by macOS**
even though no vsync was requested, windowed or fullscreen, so they measure the display, not the
renderer. Those runs are kept on the Mac (`out/engine_spike/mac_windowed_paced/`,
`out/engine_spike/mac_fullscreen/`) and not used here. The runs that escaped the cap:

| Run | Resolution | People mesh | Mean ms | p95 ms | fps |
|---|---|---|---|---|---|
| Bevy naive (today's pattern) | 1920x1080 | high (1,000 tris) | 5.57 | 8.49 | 180 |
| Bevy batched | 1920x1080 | high | 5.47 | 8.49 | 183 |
| Bevy batched | 3024x1898 | high | 5.62 | 7.98 | 178 |
| Raw wgpu | 3024x1898 | low (80 tris) | 3.98 | 8.62 | 251 |
| Our plug-in in Bevy | 1920x1080 | low | 8.55 (partly capped) | 17.61 | 117 |

All four renderers drew the town correctly on the M5 (screenshots on the Mac,
`out/engine_spike/mac_windowed_paced/*.png`). Summary: `evidence/engine_spike/mac/summary.md`.

**What the M5 says, honestly:**

- **Stock Bevy already clears ADR-0001's bar for drawing.** 30,000 moving people, 3,000 vehicles
  and 11,664 buildings ran at about 180 fps (5.5 ms) on the M5, even with today's
  one-mesh-per-building pattern and 1,000-triangle people, and at the Retina native resolution.
  The bar was 60 fps at 1080p. (Placeholder boxes, no shadows; real art will cost more.)
- **The container's ordering did not carry over.** On the M5, naive and batched were the same
  (5.57 vs 5.47 ms), and the uncapped runs do not show our plug-in ahead of stock Bevy. The
  ranking between renderers is not settled: it needs GPU timestamp queries or offscreen frames,
  which macOS cannot pace. That is the first job of `ec_render`, not a reason to wait.
- **Drawing is not the 30k bottleneck; the simulation is.** T-15 measured a worst tick of 86 ms
  at 30,000 residents on the same Mac. The speed pass (after the build-out, per Kevin's
  12 December call) belongs in the sim first.

## Decision

1. **Stay on Bevy and grow our engine inside it** as a new crate, `ec_render`, of our own render
   plug-ins. The order:
   1. A Mac-proof frame benchmark (GPU timestamp queries and offscreen frames, fixed 1920x1080),
      then city-scale instancing and level of detail for buildings, people and vehicles (the
      spike's plug-in, hardened: culling per chunk, 2 or 3 detail levels, shadows), adopted
      only if that benchmark shows it beating stock Bevy.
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
