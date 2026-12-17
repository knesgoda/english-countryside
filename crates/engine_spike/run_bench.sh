#!/bin/sh
# Engine spike benchmark ladder (ADR-0002). Runs every renderer twice at each
# person-mesh detail and writes one result file per run (never overwritten).
# Usage: crates/engine_spike/run_bench.sh [out_dir]   (default out/engine_spike/<os>)
set -e
cd "$(dirname "$0")/../.."
OUT="${1:-out/engine_spike/$(uname -s | tr A-Z a-z)}"
export EC_SPIKE_OUT="$OUT" EC_SPIKE_RES="${EC_SPIKE_RES:-1920x1080}"
export EC_SPIKE_FRAMES="${EC_SPIKE_FRAMES:-1200}" EC_SPIKE_WARMUP="${EC_SPIKE_WARMUP:-120}"
cargo build --release -p ec_engine_spike
for detail in low high; do
  export EC_SPIKE_PERSON=$detail
  for run in $(seq 1 "${EC_SPIKE_RUNS:-2}"); do
    for mode in naive batched plugin; do
      ./target/release/spike_bevy "$mode" 2>/dev/null | grep -E "^(mode|adapter|scene|frame_ms)"
    done
    ./target/release/spike_wgpu 2>/dev/null | grep -E "^(renderer|adapter|scene|frame_ms)"
  done
done
echo "Results in $OUT"
