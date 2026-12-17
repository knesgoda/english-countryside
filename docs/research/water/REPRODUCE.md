# Reproducing the water R&D results

Both crates are workspace members but not default members, so `cargo build` and
`cargo test` at the root do not build them.

## Tests (any machine)

    cargo test -p ec_water_core --release

## Whole ladder (hydraulics, five places x three views, 2x resolution)

    crates/water_lab/run_bench.sh                 # writes out/water/<os>/
    crates/water_lab/run_bench.sh out/water/m5    # or name the folder

Env: `EC_WATER_RES` (default 1920x1080), `EC_WATER_FRAMES` (600), `EC_WATER_WARMUP` (120).
In a headless Linux container add `WRAP=1` (needs `xvfb`, `libxkbcommon-x11-0`,
`mesa-vulkan-drivers`). The container run in `evidence/water/container` used
`WRAP=1 EC_WATER_RES=1280x720 EC_WATER_FRAMES=150 EC_WATER_WARMUP=40`.

Every run writes its own timestamped result file and a screenshot; nothing is overwritten.

## One place by hand

    cargo run --release -p ec_water_lab --bin water_lab -- b mid

Places `a` to `e`, views `near`, `mid`, `far`. Useful env:

| Variable | Effect |
|---|---|
| `EC_WATER_SCALE=2` | Half-size cells (four times as many) |
| `EC_WATER_SKIP=30` | Run the hydraulics 30 s ahead before drawing |
| `EC_WATER_GPU=1` | GPU timestamp queries per pass (the number to compare on a Mac) |
| `EC_WATER_FULL=1` | Borderless fullscreen |
| `EC_WATER_NOSHADOW=1` | Sun without shadows |
| `EC_WATER_SHOT=file.png` | Screenshot at the end |
| `EC_WATER_FRAMES_DIR=dir EC_WATER_EVERY=2` | Save frames for a video |
| `EC_WATER_DEBUG=1..8` | Shader debug views (reflection, refraction, hit mask, ...) |

Video from frames: `ffmpeg -framerate 30 -pattern_type glob -i 'dir/*.png' -c:v libx264 -pix_fmt yuv420p -crf 23 out.mp4`

## On the M5

macOS paces frames to the display, so `frame_ms` may sit at 16.7 ms. Compare `gpu_ms` and
the per-pass lines (water is `main_transmissive_pass_3d`). The screen must be unlocked for
the whole run. Record macOS version, resolution and power state in the result folder.
