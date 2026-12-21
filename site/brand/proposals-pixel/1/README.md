# 1 · Plein pixel (Jersey)

Every title goes pixel, from one family: Jersey 10, 15, 20 (Sarah Cadigan-Fried, The Soft Type Project, SIL OFL 1.1, `fonts/OFL-Jersey.txt`). The number in the name is the cap height in pixels. Body text, buttons, chips, switches stay Archivo; colours unchanged.

| Role | Face | Crisp sizes (px) | Cap |
|---|---|---|---|
| Name (`logo/`) | Jersey 20 | outlined | 20 cells |
| Descriptor "MODS POUR DEADLOCK" | Jersey 10, 1 cell tracking | outlined | 10 cells |
| Page titles (`text-title`, now 30) | Jersey 20 | **34**, 68 | 20 px at 34 |
| Paper tags, sections (`text-section`) | Jersey 15 | **27**, **54**, 81 | 15 px at 27 |
| Site hero | Jersey 15 | 81, 108, 135 | 45 px at 81 |
| Small titles | Jersey 10 | 18.667 x n: 37.333, 56 | 20 px at 37.333 |
| Jouer | Jersey 20 | 34 | |

Grids: Jersey 10 = 18.667 cells per em (75 units of 1400), Jersey 15 = 27 (50/1350), Jersey 20 = 34 (38/1292). Fractional font sizes are fine in CSS and Slint as long as size / em-cells is a whole number.

Lockup: 380 x (width) units, 38 cells high. Sharp at **38 px** (the app sidebar, 1 px per cell, 208 px wide), 76, 114, 152. Name and descriptor share the cell, so both stay sharp together.

Files: `logo/lockup-{en,fr}-{dark,light,mono}.svg`, `logo/wordmark.svg`, `logo/favicon.svg` (the current favicon, unchanged), `src/` (outlines), `fonts/jersey{10,15,20}-400.{ttf,woff2}`.

Watch: Jersey mixed case ("Choisis un héros") replaces today's all-caps titles; capitals also work but get wide.
