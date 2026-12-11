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
   still misses, only `crates/game` is replaced (our own wgpu renderer, or Godot as a renderer over
   the same sim). The sim and the saves do not change.

## Consequences

- Determinism, accounting and the invariants are ours to keep and are tested without a window.
- The renderer trial goes on through G2 and G3 with placeholder art; frame benchmarks
  (`ec_game --bench-frames`) join the benchmark ladder as the scenes grow.
- Bevy upgrades can break the game crate, never the sim; Bevy is pinned (0.20.1) and upgraded on
  purpose.
- Big city builders take the same split: Cities: Skylines I and II run their own simulation on a
  general engine (Unity).
