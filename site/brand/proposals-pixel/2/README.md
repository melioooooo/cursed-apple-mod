# 2 · Borne (Silkscreen)

Smallest dose. Only the name goes pixel: Silkscreen Bold on two lines, like an arcade cabinet's marquee. Titles stay Archivo 900 wide, as today. Silkscreen (Jason Kottke, SIL OFL 1.1, `fonts/OFL-Silkscreen.txt`, capitals only) comes back small for eyebrows and the version number.

| Role | Face | Crisp sizes (px) | Cap |
|---|---|---|---|
| Name (`logo/`), two lines 2 cells apart | Silkscreen Bold | outlined | 5 cells |
| Descriptor in the logo files | Silkscreen, half the name's cell | outlined | 5 cells |
| Eyebrows ("WINDOWS ET LINUX · V0.3.4"), version | Silkscreen | **16**, 24, 32 (8 x n) | 10 px at 16 |
| Titles, tags, hero | Archivo 900 width 125 | unchanged | |

Silkscreen's em is 8 cells (125 units of 1000), so it is sharp at any multiple of 8 px.

Lockup: 165 units high (name 12 cells + descriptor at half a cell). Sharp when 5 units = whole px: **33**, 66, **99**, 132 px. In the app sidebar the name goes at 3 px per cell (36 px, 117 px wide) next to the symbol, and the descriptor stays live Archivo 11 px text: at that size a pixel descriptor would be 7.5 px tall, under `text-label`.

Files: `logo/lockup-{en,fr}-{dark,light,mono}.svg`, `logo/wordmark.svg` (two lines), `logo/favicon.svg` (current), `src/word-{1,2}.svg`, `src/desc-{en,fr}.svg`, `fonts/silkscreen-{400,700}.{ttf,woff2}`.

Watch: Silkscreen is very wide, so the name can't sit on one line next to the symbol in a 234 px sidebar; hence two lines.
