# Pixel proposals (2026-12-22)

Same DA as today: colours and tokens (`ui/theme.slint`, `../tokens.css`), the symbol, the per-control lean, the paper tags, Archivo for everything read or clicked. Only the display face changes: Purple Purse goes, a pixel face comes in, at three doses.

| | Name | Name (wordmark) | Titles | Small labels | Favicon |
|---|---|---|---|---|---|
| [1](1/) | Plein pixel | Jersey 20 | Jersey 20 / 15 | descriptor in Jersey 10 | current |
| [2](2/) | Borne | Silkscreen Bold, two lines | Archivo 900 wide (unchanged) | Silkscreen (eyebrows, version) | current |
| [3](3/) | Taillé | drawn on the symbol's grid (`grid.py`) | Handjet 800 | Archivo descriptor (unchanged) | redrawn on a 32 and 16 grid |

All fonts are on Google Fonts, SIL OFL 1.1 (licence next to each font), with full French accents (checked: É È À Ç Ô é è à ç ô ê â î û œ « »). Nothing is wired into the app or the site.

Each folder: `board.png` (+ `board.html`), `logo/` (lockups EN/FR dark/light/mono, `wordmark.svg`, favicon), `fonts/` (TTF + WOFF2 + OFL), `src/` (outlined words), `README.md` (sizes that stay crisp).

**Crisp rule.** A pixel face is sharp only when one of its pixels lands on a whole number of screen pixels: font size = (its em in pixels) x n. Each README lists those sizes. In the logos every word sits on a 10-unit cell, so a lockup is sharp at the heights listed. In Slint, logical px are multiplied by the window's scale factor: at 125 % or 150 % nothing lands on the grid. Ship the sidebar name as PNGs at 1x and 2x (`image-rendering: pixelated`) and accept slightly soft titles at fractional scales, or round the title size per scale factor.

Rebuild: `python3 grid.py && node build.mjs && node board.mjs` (words outlined with the brand skill's `wordmark.mjs`, no `<text>` in any logo), then screenshot `N/board.html` at 1920x1080, device scale 1, headless Chromium. `board.html` takes Archivo from `site/node_modules`.
