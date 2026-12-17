# Water R&D report (Rowan's directive)

17 December 2026. Branch `claude/project-thread-ezuzc1`. Research and isolated prototyping
only: nothing in `crates/sim`, `crates/game`, saves or the default build changed.

**Recommendation in one line:** do not adopt or port Sierra Water. Build our own two-layer
water (deterministic integer hydraulics in the sim, GPU shading in an `ec_render` plug-in) as
proposed in `docs/decisions/ADR-0003-water-architecture.md`, and put a minimal terrain
heightfield in front of it. The prototype in this branch shows the hydraulics are cheap and
exact; the shading is a first pass and has not yet been measured on the M5.

Status key used below: **Verified** = measured or read in this work. **Assumption** = reasoned
but not tested. **Not tested** = with the reason.

---

## 1. Sierra Water technical assessment

Source read in a browser at commit 263fa89 (16 Dec 2026): README, MODEL.md, CREDITS.md,
LICENSE and `finite-volume.js` in full; the module list (about 140 JavaScript modules).
**Verified** unless marked.

| Area | What Sierra Water does |
|---|---|
| Platform | Three.js r180 on WebGL2, Vite, Node 22. No WebGPU, no compute shaders |
| Main hydraulics | 44 x 460 grid of 1 m cells on a **fixed river planform**. Discharge is prescribed and split across the section by conveyance; updated at 8 Hz in a Web Worker |
| Local hydraulics | Optional finite-volume tile ("narrows"): HLL Riemann solver with Audusse 2004 hydrostatic reconstruction, Float64, adaptive CFL, semi-implicit drag. Otherwise a **baked response table** |
| Sediment | Three grain sizes (0.041 mm, 0.46 mm, 15 mm), bedload by Wilcock-Kenworthy 2002 |
| Reservoir | Level-pool Q = Cd A sqrt(2gH); drains 1.8 h compressed into 11 s |
| Whirlpool | Analytic vortex with fixed constants |
| Boats | Bow/stern/side probes on the surface; a 1,000-boat regatta with a spatial hash |
| Rendering | Planar reflection pass, refraction, Fresnel, three-band absorption; quality tiers `?low` / `?high` |
| Audio | Field recordings (WATER-AUDIO.md, not read) |

**Strengths:** careful, well-documented maths; real conservation accounting; good absorption
model; boats on probes are a sound cheap method.

**Why it does not fit us:** the valley is bespoke (fixed planform, baked tables), floats
everywhere (not deterministic across machines), no terrain editing, JavaScript and WebGL2
(we are Rust, Bevy, Metal). A planar reflection pass per water plane does not scale to a
region of rivers. Porting would mean rewriting every line in another language with different
assumptions; that is the same work as writing our own, without the fit.

**Not tested:** we did not run Sierra Water. The container's proxy blocks patch.gg and Kevin's
Mac was not in use. Its own performance claims are therefore not repeated here.

## 2. Licence audit

Full table: `docs/research/water/LICENSES.md`. Summary: code MIT; original art and captures
CC BY 4.0 (credit "Sierra Water by Rehan"); Poly Haven textures CC0; `patch-block.js`
excluded from any grant; audio stated CC0 but not checked file by file. **Nothing from Sierra
Water is in this branch**, and the prototype adds no new dependencies.

## 3. Alternatives compared

| Option | Fits rivers/ponds/floods? | Deterministic gameplay? | Metal + Bevy? | Verdict |
|---|---|---|---|---|
| Sierra Water port | Its one valley | No (floats) | No (JS/WebGL2) | Learn from, do not port |
| `bevy_water` 0.16 (MIT/Apache) | No: vertex ocean waves | n/a | Bevy 0.16 only (May 2025) | Not suitable |
| FFT ocean (Tessendorf) | Coast only | n/a (visual) | Yes, compute | Later, if we get a coastline |
| Crest / Unity HDRP water / Unreal Water | Yes, very good | No | Not Bevy | Reference for looks only |
| Virtual pipes shallow water (O'Brien & Hodgins 1995; Mei et al. 2007) | Yes | **Yes, in integers** (we built it) | CPU, engine-free | **Chosen for G2 zones** |
| Finite-volume HLL / Kurganov-Petrova | Yes, better shocks | Possible in fixed point, harder | CPU | Upgrade path if pipes look wrong at fronts |
| GPU shallow water (Chentanez & Müller 2010) | Yes | No (GPU floats vary) | Compute on Metal | Visual-only detail later |
| Water surface wavelets / wave packets (Jeschke 2017/2018) | Ripples, wakes | n/a (visual) | Compute | Later T3/T4 detail |
| SPH / FLIP particles | Splashes | No | Costly | Small effects only |

## 4. Proposed architecture

`docs/decisions/ADR-0003-water-architecture.md` (status **accepted** 17 Dec 2026, terrain first). Gameplay layer: G1
region reach network (today's `water.rs`, generalised) plus G2 integer active hydraulic zones.
Visual layer, render only: T1 distant, T2 regional, T3 near, T4 active zone. Sim never reads
the renderer; renderer reads a snapshot.

## 5. Integration dependency map

What production integration would touch, in order. **Assumption** (from reading the code; no
integration was attempted).

| # | System | File(s) | What changes | Risk |
|---|---|---|---|---|
| 1 | **Terrain heightfield** | none yet | Needed first: water needs ground with height. Blocker | High (new system, saves) |
| 2 | Brook model | `crates/sim/src/water.rs` | Becomes G1; supplies zone boundaries; reads zone outflow back | Medium |
| 3 | Flood defences | `defences.rs` | Defences become walls/bed raises in G2 zones; `at_flood_risk` from zone depth | Medium |
| 4 | Flood harm | `damage.rs` | Harm from zone depth and speed per building | Medium |
| 5 | Weather | `weather.rs` | Rain into G1 and open zones (prototype already takes µm/h rain) | Low |
| 6 | Fords, bridges, closures | `water.rs` (`Under`, WADE_MM, DRIVE_MM) | Read zone depth where a zone is open | Low |
| 7 | Pathfinding | walk/wheel water bits | Flooded cells close links with a reason | Medium |
| 8 | Building placement | placement validation | Block or warn on flood-prone ground | Low |
| 9 | Mills, farms, wildlife, utilities, transport (boats), economy, eras, emergency response | various | Consumers of G1/G2 outputs | Low each |
| 10 | Saves | save chunks | New versioned zone chunk (prototype has one: "ECWZ" v1) | Low |
| 11 | Views | `crates/game/src/water_view.rs`, `wet_view.rs` | Replaced by `ec_render` water plug-in T1-T4 | Medium |

## 6. Prototypes (the five benchmark places)

Two crates, neither a default member, neither used by the game:

- `crates/water_core` (`ec_water_core`, no dependencies): integer virtual-pipes zone. Depths
  in micrometres, Q16 coefficients, outflow scaled so no cell goes negative, exact mass budget,
  walls on cell faces, bed edits that keep water, rain with carried remainder, outlets and
  sources, FNV state hash, versioned save bytes. 8 tests. Scenes and scripts in `scenes.rs`.
- `crates/water_lab` (`ec_water_lab`, Bevy 0.20.1): draws a zone with our own water material
  (`assets/shaders/water.wesl`): Schlick Fresnel, three-band Beer-Lambert absorption,
  screen-space reflection (28-step ray march), screen-space refraction, two-phase flow-mapped
  ripples, foam from velocity shear, analytic Kelvin wakes, shore fade. Placeholder props.

| Place | Zone | What it shows |
|---|---|---|
| A. Chalk stream | 64 x 160 at 0.5 m, 0.5 m³/s | Clear water over pale bed, flint stones, gentle flow |
| B. Village river | 96 x 160 at 1 m, 6 m³/s | Stone bridge piers, weir, mill race and turning wheel |
| C. Woodland pond | 96 x 96 at 1 m, 20 L/s spring | Still dark water, tree reflections, outlet lip |
| D. Navigable river | 96 x 256 at 1 m, 40 m³/s | Rowing boat, narrowboat, barge on buoyancy springs with wakes |
| E. Stress test | 128 x 128 at 1 m | Scripted: 40 mm/h rain from 2 s, dam gate opens 10 s, player bund 25 s, relief channel cut 40 s, flood wall breached 55 s, rain stops 70 s |

Note: **D's boats are not two-way coupled**; their wakes are drawn in the shader, not pushed
into the hydraulics. That is a deliberate split (gameplay boats should ride G1/G2, not push
them), but it means hull-water interaction is visual only.

## 7. Measured benchmarks

### Hardware and settings (**Verified**)

| | Cloud container (this run) | M5 reference Mac |
|---|---|---|
| CPU | Intel Xeon @ 2.10 GHz, hydraulics on 1 thread | Apple M5, 10 CPU cores |
| GPU | **None: llvmpipe software rasteriser** (Mesa, Vulkan on CPU) | 10-core Apple GPU, Metal |
| OS | Linux x86_64 | macOS 27.2.1 |
| Resolution | 1280 x 720 | 3024 x 1964 Retina (planned) |
| Settings | HDR, default tonemapping, sun with shadows, MSAA off, depth prepass, screen-space transmission + SSR 28 steps, no vsync requested | same |
| Status | Done | Done 17 Dec 2026: `evidence/water/m5/RESULTS.md` |

Because the container has no GPU, its frame rates say nothing about the game on a Mac. They
are recorded to show the method works and to give relative costs between scenes, views and
resolutions. The hydraulics numbers are real CPU numbers and should be faster on the M5.

### M5 summary **Verified** (details `evidence/water/m5/RESULTS.md`)

- Same hashes as Linux for every place, both resolutions, determinism and save/load.
- Hydraulics 2.4 to 2.9 times faster than the container: a 1 km² zone steps in 4.8 ms.
- At 1080p every place draws in 2.7 to 5.6 ms (180 to 365 fps) where not held to the display
  refresh; at 2x cells 5.0 to 7.1 ms. The pond at full Retina fullscreen: 11.1 ms (90 fps).
- No speckle on Metal. Per-pass GPU timing is unavailable on Apple Silicon through Bevy's
  diagnostics plugin, so the water pass alone was not separated.

### Hydraulics alone (CPU, headless, container) **Verified**

From `evidence/water/container/water_sim_1797537124.md`.

| Zone | ms per step | Model seconds per real second | Memory |
|---|---|---|---|
| 128² (0.02 km²) | 0.30 | 269 | 0.8 MB |
| 256² | 0.94 | 85 | 3.1 MB |
| 512² (0.26 km²) | 2.96 | 27 | 12.5 MB |
| 1024² (1 km²) | 11.6 | 6.9 | 50 MB |
| 2048² (4 km²) | 69.2 | 1.2 | 200 MB |

The five places at 1x step in 0.07 to 0.53 ms; at 2x resolution (half-size cells, four times
the cells, half the step) 0.31 to 2.2 ms. Every run ends with a mass residual of exactly 0.
Every place stays inside the Courant limit at both resolutions.

**Determinism and stability:** scene E (all scripted edits, 90 s) run twice gives the same
hash. Save at 45 s (784 KB), load, continue: same hash as an unbroken run. A 2-hour model run
of D holds stored volume at 31,912.7 m³ from minute 20 to 120 with residual 0 (27 s wall).

### Frames, all places and views (llvmpipe, 1280 x 720) **Verified**

150 measured frames after 40 warm-up. GPU = sum of render passes by timestamp queries.
Water = `main_transmissive_pass_3d`, where the water draws. Note: the result files label a
line `gpu_transparent_pass_ms` that reads 0; the water moved to the transmissive pass and
that label was wrong. It is fixed in the code; the per-pass lines in each file are correct.

| Place | View | Cells | fps | 1% low | frame ms | GPU ms | opaque ms | water ms | sim ms | mesh ms | RSS MB | residual |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| A | near | 64x160 | 7.7 | 6.7 | 129.4 | 84.6 | 33.2 | 30.6 | 0.08 | 0.48 | 454 | 0 |
| A | mid | 64x160 | 7.6 | 6.5 | 131.6 | 86.5 | 43.9 | 21.2 | 0.08 | 0.47 | 454 | 0 |
| A | far | 64x160 | 12.0 | 9.8 | 83.7 | 55.7 | 24.4 | 12.8 | 0.07 | 0.37 | 461 | 0 |
| A | mid, 2x | 128x320 | 4.6 | 4.0 | 216.5 | 138.2 | 71.2 | 37.9 | 0.67 | 1.95 | 514 | 0 |
| B | near | 96x160 | 5.6 | 4.7 | 177.2 | 123.0 | 34.1 | 68.5 | 0.06 | 0.74 | 460 | 0 |
| B | mid | 96x160 | 5.8 | 4.9 | 173.9 | 117.5 | 51.6 | 42.5 | 0.07 | 0.78 | 470 | 0 |
| B | far | 96x160 | 9.9 | 8.9 | 101.4 | 70.1 | 26.1 | 21.9 | 0.06 | 0.71 | 475 | 0 |
| B | mid, 2x | 192x320 | 3.2 | 2.9 | 310.2 | 205.2 | 93.4 | 75.3 | 0.55 | 3.02 | 534 | 0 |
| C | near | 96x96 | 4.5 | 3.9 | 223.3 | 167.2 | 45.9 | 99.7 | 0.05 | 0.52 | 457 | 0 |
| C | mid | 96x96 | 4.0 | 3.5 | 250.3 | 187.7 | 56.9 | 106.9 | 0.05 | 0.55 | 456 | 0 |
| C | far | 96x96 | 7.1 | 6.4 | 140.5 | 98.5 | 55.4 | 17.2 | 0.05 | 0.45 | 468 | 0 |
| C | mid, 2x | 192x192 | 3.0 | 2.6 | 337.7 | 246.2 | 78.5 | 138.7 | 0.30 | 1.79 | 503 | 0 |
| D | near | 96x256 | 4.8 | 4.2 | 209.3 | 149.3 | 37.1 | 89.4 | 0.13 | 1.22 | 475 | 0 |
| D | mid | 96x256 | 3.9 | 3.4 | 257.9 | 190.6 | 59.1 | 106.4 | 0.14 | 1.32 | 477 | 0 |
| D | far | 96x256 | 5.4 | 4.8 | 185.4 | 144.8 | 43.4 | 76.2 | 0.11 | 1.18 | 500 | 0 |
| D | mid, 2x | 192x512 | 2.4 | 1.9 | 422.5 | 302.9 | 100.4 | 164.3 | 0.90 | 4.38 | 601 | 0 |
| E | near | 128x128 | 5.6 | 5.1 | 178.8 | 118.1 | 39.0 | 55.4 | 0.20 | 0.98 | 466 | 0 |
| E | mid | 128x128 | 4.7 | 4.1 | 212.2 | 151.6 | 58.2 | 68.3 | 0.22 | 0.99 | 476 | 0 |
| E | far | 128x128 | 10.9 | 9.5 | 91.8 | 66.8 | 18.8 | 25.7 | 0.20 | 0.83 | 477 | 0 |
| E | mid, 2x | 256x256 | 2.6 | 2.2 | 379.6 | 268.0 | 111.2 | 116.1 | 1.38 | 3.21 | 545 | 0 |

What this shows (**Verified** for this machine):
- Hydraulics cost under 1.4 ms per frame in every case and are never the bottleneck.
- The CPU mesh update (interpolate, foam, normals) costs 0.4 to 4.4 ms and grows with cells.
  On the real build it should move to the GPU (a compute pass or vertex shader reading a depth
  texture). **Assumption:** that removes it from the CPU budget.
- The water pass costs about as much as the whole opaque scene, more where water fills the
  screen (C, D). The SSR march is the likely cost; on a real GPU it is normally a small
  fraction of a frame. **Not tested:** needs the M5.

**Not tested in this run** and why:
- M5 / Metal numbers: Mac not in use; needs Kevin's time window.
- Terrain modification at large scale: covered only by E's scripted edits on a 128² zone.
- Long frame runs (hours): long runs were done headless for the hydraulics only; a long
  rendered run on llvmpipe would take hours and prove little.
- Windows / DirectX: out of scope (Metal first).

## 8. Screenshots and video

- `evidence/water/container/contact_sheet.jpg`: all five places from near, mid and far.
- `evidence/water/container/contact_sheet_fine.jpg`: the five places at 2x resolution.
- `evidence/water/container/shots/*.png`: every shot full size.
- `evidence/water/container/video/*.mp4`: B, C, D and E (E covers the flood wall breach).

Honest look: the **pond (C) is closest to the RDR2/KCD target**: dark, still, tree
reflections. Rivers read as muddy grey-green, not blue, which is right. The chalk stream (A)
is too milky and the banks are saw-toothed by the 0.5 m grid. Everything else is placeholder
geometry, flat sky, no time of day.

## 9. Risks and limitations

| Risk | Impact | Mitigation |
|---|---|---|
| No terrain heightfield | Water cannot be integrated into the game at all beyond ribbons | Build a minimal heightfield first (ADR-0003 proposes reordering ADR-0002) |
| Black speckle pixels in refraction on llvmpipe | Visible dots in every shot | Ruled out shadows, NaN, coverage gaps, branches. Likely a software-rasteriser depth/precision issue. **Check on the M5 first**; if it shows there, fix before anything else |
| Screen-space reflections only reflect what is on screen | Bridges and trees off screen vanish from reflections; edges fade to sky | Add a cheap reflection probe or planar pass for the hero river near the camera only |
| Saw-tooth banks on coarse grids | Visible stair steps at the shore | Shore fade, sub-cell surface from depth gradient, finer zones where the camera is |
| Virtual pipes smear sharp flood fronts | Fronts look softer than reality | Finite-volume upgrade (Audusse/HLL) in fixed point if testers notice |
| Determinism holds only on the CPU path | GPU water cannot drive gameplay | Already in the design: GPU is visual only |
| Zone cost grows with area | Huge floods (4 km² at 1 m) run near real time on one slow core | Coarser cells for big zones, threads by stripe, zone count limits |
| Sierra Water licence changes | None while we copy nothing | Record commit hash if anything is ever taken |

## 10. Roadmap (four phases)

Each phase needs Kevin's approval before it touches production.

1. **Ground and proof (about 2 weeks).** Minimal terrain heightfield in the sim. M5 run of
   this lab with GPU timestamps. Fix the speckle if it shows on Metal. Move the water mesh
   update to the GPU. Gate: each place under 2 ms of water GPU time at 1080p on the M5.
2. **Gameplay water (about 3 weeks).** G1 reach network from `water.rs`; G2 zones in the sim
   with a save chunk, opened by floods and player edits; defences, harm and closures read
   zones. Gate: existing water tests pass, determinism and save round trip, residual 0.
3. **Visual tiers (about 3 weeks).** `ec_render` water plug-in with T1-T4, flow from G1/G2,
   time-of-day sky, near-camera reflection probe, caustics on shallow beds, Rowan's art
   review against RDR2/KCD references. Gate: Rowan signs off the look on the M5.
4. **Polish and scale (ongoing).** Boats on G1/G2, mills that need head, sediment (later,
   optional), audio, Windows/DirectX path, large-region profiling.

Estimates are **assumptions**: they are working time with Claude doing the build, not tested.

## 11. Recommendation

1. **Do not use Sierra Water code or art.** Use its published methods as reference.
2. **Approve ADR-0003 in principle** (two layers, four tiers), still without production
   integration.
3. **Build a minimal terrain heightfield before water** (a change of order from ADR-0002;
   I think water without height is wasted work).
4. **Give a time window on the M5** so the lab can be measured on Metal; the frame numbers
   here are from a software renderer and should not be used for decisions.

## 12. Experimental branch and reproduction

Branch `claude/project-thread-ezuzc1`. Steps: `docs/research/water/REPRODUCE.md`.

## References (methods, not code)

- O'Brien, Hodgins (1995), Dynamic simulation of splashing fluids (virtual pipes).
- Mei, Decaudin, Hu (2007), Fast hydraulic erosion simulation and visualization on GPU.
- Audusse et al. (2004), A fast and stable well-balanced scheme with hydrostatic reconstruction.
- Kurganov, Petrova (2007), A second-order well-balanced positivity preserving central-upwind scheme.
- Chentanez, Müller (2010), Real-time simulation of large bodies of water with small scale details.
- Vlachos (2010), Water flow in Portal 2 (flow maps).
- Jeschke, Wojtan (2017), Water wave packets; Jeschke et al. (2018), Water surface wavelets.
- Tessendorf (2001), Simulating ocean water.
- Wilcock, Kenworthy (2002), A two-fraction model for the transport of sand/gravel mixtures.
