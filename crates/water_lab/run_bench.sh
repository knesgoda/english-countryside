#!/bin/sh
# Water R&D benchmark ladder (Rowan's directive). Every run writes its own
# result file (never overwritten) and a screenshot.
#
# Usage: crates/water_lab/run_bench.sh [out_dir]   (default out/water/<os>)
# Env: EC_WATER_RES (default 1920x1080), EC_WATER_FRAMES (600), EC_WATER_WARMUP (120)
#      WRAP=1 runs each app under a virtual X display (the cloud container)
#
# On the Mac: macOS paces windowed and fullscreen frames to the display, so
# the frame_ms figures may sit at 16.7 ms; the gpu_ms line (timestamp
# queries) is the number to compare. EC_WATER_GPU=1 is set below.
set -e
cd "$(dirname "$0")/../.."
OUT="${1:-out/water/$(uname -s | tr A-Z a-z)}"
mkdir -p "$OUT/shots"
export EC_WATER_OUT="$OUT" EC_WATER_GPU=1
export EC_WATER_RES="${EC_WATER_RES:-1920x1080}"
export EC_WATER_FRAMES="${EC_WATER_FRAMES:-600}" EC_WATER_WARMUP="${EC_WATER_WARMUP:-120}"
cargo build --release -p ec_water_core -p ec_water_lab
# 1. Hydraulics alone (CPU): scaling ladder, places, determinism, long run.
./target/release/water_sim_bench "$OUT"
# 2. Every place from three camera distances.
for scene in a b c d e; do
  for view in near mid far; do
    skip=0; [ "$scene" = e ] && skip=30
    EC_WATER_SKIP=$skip EC_WATER_SHOT="$OUT/shots/${scene}_${view}.png" \
      ${WRAP:+xvfb-run -a -s "-screen 0 2000x1200x24"} ./target/release/water_lab $scene $view 2>/dev/null | grep -E "^(scene|view|adapter|resolution|hydraulics|frame_ms|fps|sim_ms|water_mesh|gpu_ms|gpu_water_pass)"
  done
done
# 3. Hydraulic resolution: half-size cells (four times the cells).
for scene in a b c d e; do
  skip=0; [ "$scene" = e ] && skip=30
  EC_WATER_SCALE=2 EC_WATER_SKIP=$skip EC_WATER_SHOT="$OUT/shots/${scene}_mid_fine.png" \
    ${WRAP:+xvfb-run -a -s "-screen 0 2000x1200x24"} ./target/release/water_lab $scene mid 2>/dev/null | grep -E "^(scene|hydraulics|frame_ms|sim_ms|water_mesh|gpu_ms)"
done
echo "Results in $OUT"
