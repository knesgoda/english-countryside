# Water lab on the M5 reference Mac (17 December 2026)

Run from a Remote Control session on Kevin's Mac, ~/ec-water detached at 406db73 (PR 78).
Raw bundle (result files, logs, 15 screenshots) stays on the Mac at ~/ec-water/water_m5.tgz
(16 MB); not pushed.

## Setup

- Apple M5, 10 CPU / 10 GPU cores, Metal 4, 16 GB, macOS 27.2.1 (26B131), rustc 1.100.1, on AC
- Displays: built-in 3024x1964 Retina XDR (120 Hz ProMotion, main) plus a 60 Hz Dell P2423DE
- 1920x1080 windowed unless marked; 601 frames after 120 warm-up; settings as REPORT.md section 7
- `cargo test --release -p ec_water_core`: 8 pass

## Determinism across machines

All headless hashes match the Linux container: A1x ede90bd9b4b2661f, B1x 6fc14edb6f780f75,
C1x e83ae4a8c2bd636d, D1x 5cd8e7fead407eb9, E1x 2185f7a92cb4fa3e, 2x hashes too; E twice
7f6a48c5d5bc8863; save/load mid-run matches. Residual 0 everywhere.

## Hydraulics alone (one core)

| Zone | ms/step | model s per real s | vs container |
|---|---|---|---|
| 128² | 0.107 | 751 | 2.8x |
| 256² | 0.351 | 228 | 2.7x |
| 512² | 1.192 | 67 | 2.5x |
| 1024² | 4.792 | 16.7 | 2.4x |
| 2048² (4 km²) | 24.3 | 3.3 | 2.9x |

Places at 1x: 0.031 to 0.245 ms/step; at 2x: 0.125 to 0.952 ms. 2 h run of D: 10.6 s wall.

## Frames

fps / 1% low / frame ms / sim ms / mesh ms / RSS MB. "paced" = sits on a display refresh
(8.33 ms = 120 Hz, 16.67 ms = 60 Hz) so the true cost is lower.

| Place | near | mid | far | mid at 2x cells |
|---|---|---|---|---|
| A chalk | paced 60 Hz | 344 / 115 / 2.91 / 0.03 / 0.13 / 261 | 360 / 115 / 2.78 | 86 / 45 / 11.7 (ran at 960x540, not comparable) |
| B village | 276 / 121 / 3.63 / 0.02 / 0.16 / 257 | 334 / 114 / 3.00 / 0.02 / 0.19 / 256 | 363 / 116 / 2.76 | 163 / 110 / 6.15 / 0.16 / 0.67 / 295 |
| C pond | 215 / 102 / 4.64 / 0.01 / 0.09 / 261 | 208 / 114 / 4.82 / 0.01 / 0.10 / 256 | 365 / 115 / 2.74 | 201 / 80 / 4.98 / 0.07 / 0.34 / 273 |
| D navigable | paced 120 Hz | 220 / 107 / 4.54 / 0.03 / 0.25 / 261 | paced 120 Hz | 200 / 94 / 5.01 / 0.23 / 1.05 / 321 |
| E stress | paced 120 Hz | 179 / 111 / 5.60 / 0.07 / 0.21 / 200 | paced 60 Hz | 141 / 52 / 7.10 / 0.53 / 0.90 / 296 |
| D mid, Retina fullscreen 3024x1898 | | paced 60 Hz (16.67) | | |
| C mid, Retina fullscreen 3024x1898 | | 90 / 85 / 11.1 / 0.01 / 0.09 / 221 | | |

## What did not work, and fixes

1. **No per-pass GPU times on Apple Silicon.** The M5 reports TIMESTAMP_QUERY but not
   TIMESTAMP_QUERY_INSIDE_ENCODERS / INSIDE_PASSES; Bevy 0.20's RenderDiagnosticsPlugin needs
   INSIDE_ENCODERS. Frame time is the measure here; a pass split needs pass-level
   `timestamp_writes` or Xcode Metal System Trace. The result line now says so.
2. **6 screenshots not saved, 2 black.** The app exited 4 frames after asking for the shot.
   Fixed: it now waits for the file (up to 600 frames). Black shots were windows on the 60 Hz
   external display or hidden.
3. **Display pacing** on some runs despite no-vsync; re-run with the external display
   unplugged for clean figures.
4. Render-side state hashes vary with frame timing (the lab steps in real time); the headless
   hashes are the deterministic ones.

## Look

No black speckles on Metal (checked full-resolution crops of B, E and D Retina): the speckle
was the Linux software renderer. Water reads soft and stylised, not glossy. The visual target
(RDR2/KCD) is far off: placeholder scenery, flat sky, no textures under or around the water.
