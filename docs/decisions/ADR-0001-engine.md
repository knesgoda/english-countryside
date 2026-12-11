# ADR-0001: our own simulation in Rust, Bevy as a replaceable renderer

Status: accepted (11 December 2026, G1 decision 12). Replaces the engine choice in PRD v0.18
SYS-05 and its ADR-01/02 (Godot 4, GDScript); the PRD text is updated when the renderer trial ends.

## Context

English Countryside is a regional city builder whose people, money, transport, water and farms
must actually work, at sizes from a hamlet to a metropolis, deterministically (same seed and
commands, same result). The founder's direction (10 December 2026) was Rust on Bevy instead of the
PRD's Godot. On 11 December Kevin asked whether the game is ambitious enough to need its own
engine.

## Decision

1. **The simulation is our own engine.** Everything that decides what happens (residents and
   households, the ledgers, roads and junctions, vehicles, weather, water, farms, services, saves
   and replay) lives in our Rust crates (`sim_core`, `sim_geography`, `sim_folk`, `sim_economy`,
   `sim_logistics`, `sim`, `headless`), uses only the Rust standard library and has no Bevy
   dependency. It runs and is tested headless.
2. **Bevy is the renderer and input layer, and is replaceable.** `crates/game` reads the sim's
   state and submits the same validated commands the headless runner does. Nothing in a save,
   a hash or a rule depends on Bevy.
3. **No engine written from scratch now.** A new engine would have to bring rendering, shaders,
   input, UI, audio, asset loading and Mac/Windows builds back to where Bevy already is before
   players saw anything new, and none of that makes the simulation deeper.
4. **When to revisit, by measurement.** Bevy's renderer is replaced only if it misses a measured
   bar on the reference Mac (Apple M5, 16 GB). For example, a town of 30,000 people with its
   buildings, people and vehicles drawn at 60 fps at 1920x1080. Before replacing it, we try GPU
   instancing, levels of detail and our own render passes inside Bevy (it is built on wgpu). If it
   still misses, only `crates/game` is replaced (our own wgpu renderer, or Unity, Unreal or Godot
   as a renderer over the same sim). The sim and the saves do not change.

## Unity and Unreal (Kevin asked, 11 December 2026)

Both could host the sim as a native plugin (a C interface over the Rust crates), so choosing one
later would redo only the drawing and UI layer. Not chosen now:

| | Unity | Unreal | Bevy (now) |
|---|---|---|---|
| Cost | Free under $200K a year revenue or funding; Pro $2,310 a year above | Free until a game earns $1M, then 5% above that | Free (MIT/Apache) |
| Language | C# (sim through a native plugin) | C++ and Blueprints (sim through a native plugin) | Rust, same as the sim |
| How work is done | Editor-centred: scenes, prefabs, inspector | Editor-centred: levels, Blueprints, binary assets | All code: written, reviewed and tested from the command line |
| On the 16 GB reference Mac | Comfortable | Heavy editor | Light |
| Strengths | Mature tools, big asset store, large hiring pool; Cities: Skylines I and II use it | Best visuals out of the box, large hiring pool | One language, everything testable headless |

Scale is not bought with the engine: Cities: Skylines II runs on Unity and launched with serious
performance problems. If the bar in point 4 is missed, Unity is the first renderer to try for a
top-down builder, and Unreal if close-up visuals matter most. A switch is also worth weighing if a
team of human developers or artists joins, since far more of them know Unity or Unreal.

Sources (checked 11 December 2026): [Unity plans and pricing](https://unity.com/products/pricing-updates),
[Unreal Engine licence](https://www.unrealengine.com/license).

## Consequences

- Determinism, accounting and the invariants are ours to keep and are tested without a window.
- The renderer trial goes on through G2 and G3 with placeholder art; frame benchmarks
  (`ec_game --bench-frames`) join the benchmark ladder as the scenes grow.
- Bevy upgrades can break the game crate, never the sim; Bevy is pinned (0.20.1) and upgraded on
  purpose.
- Big city builders take the same split: Cities: Skylines I and II run their own simulation on a
  general engine (Unity).
