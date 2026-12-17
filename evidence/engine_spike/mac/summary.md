# Engine spike on the reference Mac (Apple M5), 17 December 2026

Adapter: Apple M5 (Metal, IntegratedGpu), macOS, mains power. Commits e467f75 (windowed pass)
and c4e27ae (fullscreen pass). Raw result files stay on the Mac in
`~/Documents/ChatGPT/EnglishCountryside-spike/out/engine_spike/` (`mac_windowed_paced/`,
`mac_fullscreen/`), with one screenshot per renderer in `mac_windowed_paced/`.

## Display pacing

macOS held most runs at 60 fps (mean 16.67 ms) although `AutoNoVsync` was requested: 12 of 17
windowed runs (some while the window was behind Chrome) and 5 of 8 borderless fullscreen runs.
Those runs measure the display and are not used. One raw wgpu run also wrote a duplicate file
(fixed in c4e27ae) and one ran at 2048x1152 instead of native.

## Uncapped runs

| Pass | Renderer | Resolution | People | Mean | p50 | p95 | p99 | fps |
|---|---|---|---|---|---|---|---|---|
| windowed | Bevy naive | 1920x1080 | high | 5.569 | 4.941 | 8.492 | 11.752 | 179.6 |
| windowed | Bevy batched | 1920x1080 | high | 5.474 | 4.815 | 8.488 | 9.336 | 182.7 |
| windowed | Bevy plugin | 1920x1080 | high | 11.481 | 8.542 | 17.825 | 18.817 | 87.1 (partly capped) |
| windowed | Bevy plugin | 1920x1080 | low | 8.546 | 7.928 | 17.610 | 18.712 | 117.0 (partly capped) |
| windowed | raw wgpu | 1920x1080 | low | 2.569 | 2.206 | 6.289 | 9.327 | 389.2 (window possibly hidden) |
| windowed | raw wgpu | 1920x1080 | high | 8.274 | 8.312 | 13.859 | 14.933 | 120.9 (window possibly hidden) |
| fullscreen | Bevy batched | 3024x1898 | high | 5.621 | 5.507 | 7.982 | 8.638 | 177.9 |
| fullscreen | raw wgpu | 3024x1898 | low | 3.980 | 2.808 | 8.618 | 11.919 | 251.2 |
| fullscreen | raw wgpu | 2048x1152 | high | 8.158 | 11.870 | 16.574 | 16.978 | 122.6 (mixed rates) |

Scene in every run: 30,000 people, 3,000 vehicles, 11,664 buildings; fixed orbit, 1,200 frames
after 120 warm-up. Next: GPU timestamp queries or offscreen frames to rank renderers on macOS.
