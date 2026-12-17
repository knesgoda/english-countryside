# Water R&D: licence audit

Audited 17 December 2026. Sources were read on patch.gg in a browser (the container's network
proxy blocks patch.gg, so nothing was downloaded or copied). Sierra Water's latest commit at
the time was 263fa89 (16 December 2026).

## Verdict

**Nothing from Sierra Water is in this branch.** No code, shader, texture, model, sound or
capture was copied. The prototype (`crates/water_core`, `crates/water_lab`) is original code
written for this project. It uses published, unpatented mathematics (shallow-water equations,
the virtual-pipes method, Fresnel/Schlick, Beer-Lambert absorption, Kelvin wake geometry) that
anyone may implement. No new third-party dependency was added: `water_core` has no
dependencies at all, and `water_lab` uses only Bevy 0.20.1, which the workspace already uses.

If we ever do take something from Sierra Water, the table below says what each part would cost
us in obligations.

## Sierra Water, part by part

| Part | Licence (as stated in the repo) | What using it would require | Safe for a paid offline game? |
|---|---|---|---|
| Source code (JavaScript modules, shaders in JS strings) | MIT, "Copyright (c) 2026 Rehan and Sierra Water contributors" (LICENSE) | Keep the copyright and licence text with any copied code | Yes |
| `patch-block.js` | Explicitly **excluded** from the licence grants (CREDITS.md) | Cannot be used | **No** |
| Original art: foliage atlas, boat models, data textures, captures/screenshots/video, sound design | CC BY 4.0 (CREDITS.md) | Credit "Sierra Water by Rehan" with a link, a link to the licence, and a note of what we changed, wherever the work is shown (credits screen is enough) | Yes, with attribution |
| Poly Haven textures (Dry River Pebbles by Amal Kumar; Aerial Grass Rock by Rob Tuytel; Rock Boulder Dry by Dimitrios Savva & Rico Cilliers; Marble Cliff 05 by Amal Kumar; Gravelly Sand by Dario Barresi) | CC0 (Poly Haven) | Nothing; credit is polite, not required. Better to fetch from Poly Haven directly than from a third-party copy | Yes |
| Audio field recordings (listed in WATER-AUDIO.md) | Stated as CC0 | Not audited file by file (WATER-AUDIO.md was not opened). **Assumption, not verified.** Check each recording's source page before use | Unverified |
| Three.js r180 (dependency) | MIT | Not relevant: we would not ship Three.js | n/a |

## Residual risks

1. **Licence statements are self-declared.** We read the repository's own LICENSE and
   CREDITS.md; we did not verify that every contributor had the right to license their work.
   That is normal for open source but worth knowing if we copy art.
2. **The repository is three days old and may change licence.** A licence applies to the copy
   you took. If we take anything, record the commit hash in `docs/research/water/` at the time.
3. **Captures are CC BY.** Do not put Sierra Water screenshots in our marketing or docs without
   the credit line.

## Our own new code

| Crate | Licence | Third-party code inside | New dependencies |
|---|---|---|---|
| `crates/water_core` (`ec_water_core`) | Same as the repo (private, Kevin's) | None | None |
| `crates/water_lab` (`ec_water_lab`) | Same as the repo | None | None (Bevy 0.20.1 already used) |

Method references (papers, not code) are listed at the end of `REPORT.md`.
