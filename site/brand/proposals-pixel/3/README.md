# 3 · Taillé (drawn on the symbol's grid)

The name is not a font: it is drawn cell by cell in `../grid.py` on the symbol's own step. Stems and bars are 2 cells (the symbol steps by 2 units), counters 2 cells so letters stand narrow like its towers, every corner loses one cell like its roofs, and the l carries the tower's spire (2 cells above the cap line). Cap 12 cells, x-height 9, descender 3; 76 x 17 cells. Titles go to Handjet (Rosetta Type, SIL OFL 1.1, `fonts/OFL-Handjet.txt`), a narrow dot-matrix face that holds long French words. The descriptor stays the current Archivo 800 outline.

| Role | Face | Crisp sizes (px) | Cap |
|---|---|---|---|
| Name (`logo/wordmark.svg`, `src/word.svg`, 1 unit = 1 cell) | drawn | 2 px per cell = 152 x 34 px | 12 cells |
| Page titles | Handjet 800, capitals | **34**, 51, 68 (17 x n) | 22 px at 34 |
| Paper tags, sections | Handjet 800 | **51**, 34 | |
| Site hero | Handjet 800 | 85, 102, 170 | |
| Text in Handjet | Handjet 500 | never under 34 | |

Handjet's elements sit on a 480-unit grid, 17 per em (8160 units), so whole-pixel elements come at 17 x n px. It is variable (wght 100-900, element shape and grid axes); keep the defaults (ELSH 2, ELGR 1).

Lockup: 220 units high, name on 10-unit cells. Sharp at **22**, 44, 66, 88, 132 px. In the app sidebar: symbol + name at 2 px per cell (34 px high, 152 px wide) + live Archivo 11 px descriptor.

Favicon: the symbol redrawn by hand on a 32 grid (`logo/pixel-32-{dark,light}.svg`, used at 64 and 32 px, `logo/favicon.svg`) and a 16 grid (`logo/pixel-16-*.svg`), windowless like today's favicon. Above 48 px the vector symbol stays.

Watch: Handjet's O and 0 are close ("Où", "40 Mo"), and its i/f are thin at 34 px; check long hero names in the app before adopting it for titles. The drawn name only spells "Cursed Apple"; any other word needs new letters in `grid.py`.
