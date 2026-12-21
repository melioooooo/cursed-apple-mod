# Brand proposals v3 (2026-12-22)

Three directions to replace Purple Purse (dropped everywhere, wordmark included). All three keep the app's symbol (`ui/brand/symbol.svg`, the city as the top of the apple), the per-control lean, and "nothing moves at rest". None is wired into the app or the site yet.

| | Name | Type | Colour | Mood |
|---|---|---|---|---|
| [1](1/) | Chantier | Big Shoulders Stencil / Display + Barlow | ribbon yellow on coal | workshop, stencil crate, raw |
| [2](2/) | Enseigne | Bungee + Instrument Sans | sign orange on night blue | shop front at night, readable from afar |
| [3](3/) | Pomme | Unbounded + Familjen Grotesk | apple red + leaf green, paper or ink | pop, warm, lowercase |

Each folder: `board.png` (+ `board.html`), `logo/` (lockups EN/FR dark/light/mono, symbol, favicon), `tokens.css`, `fonts/` (TTF + WOFF2 + OFL licence), app background, `app-mockup.webp` (the site's hero capture recoloured), `src/` (outlined words).

Rebuild: `python3 assets.py && node build.mjs && node board.mjs`, then screenshot `N/board.html` at 1920x1080 in headless Chromium. Words are outlined with the brand skill's `wordmark.mjs` (no `<text>` in any logo).
