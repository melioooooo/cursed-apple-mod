# Website

One-page site for Cursed Apple's Mods, in English (`/`) and French (`/fr/`). Vite and TypeScript; React only renders the HTML at build time and is not sent to the browser. Node 22.

    npm install
    npm run dev        # http://localhost:5199 and /fr/
    npm run build      # type check, build, prerender into dist/
    npm run preview    # serve dist/ on 5199

`dist/` is plain static files with relative paths: copy it to any host or sub-folder. `SITE_BASE=/path/ npm run build` forces an absolute base. `SITE_URL=https://example.org/ npm run build` also writes canonical, hreflang and absolute og:image URLs.

## Where things are

- `src/content.ts`: all the text, both languages. Every claim must hold in the root README or the release notes.
- `src/App.tsx`: the markup. `src/styles.css`: the look. `src/main.ts`: what runs in the browser (copy button, language memory, and the three files below). The download for the visitor's system is picked by a small script in the head (`src/entry-server.tsx`).
- `src/life.ts`: what moves in the scenes, and the camera moves between them. `src/travel.ts`: links inside the page. `src/lift.ts`: the lift, in the margin or along the bottom of a narrow window.
- `src/shots.ts`: app captures, one set per language.

## The way down

One trip, top to bottom. Each storey shows one thing the app does, on an object that belongs there: the city (what the app is, the app itself on a billboard, the downloads), its roofs (My mods, a second billboard), the top floor (six windows, each a mod one turns off and on), the street (the Store, on a stall), the station (Home and FPS, two posters), the machine room (install, FAQ), the apple's door. The moon lights it from the upper right, less and less on the way down; what is amber is the app's. Each `Place` has a scene that fills the window and sticks while its papers slide over it (`--view` in the CSS: how much scene one sees first). The next storey starts a whole window early, so two scenes are always there together and nothing is cut:

| From | To | How |
|---|---|---|
| city | roofs | towers rise in front (`city-edge`) |
| roofs | top floor | through the one lit window of the tower (`window`, and a hole in `roofs`, `roofs-near`, `roofs-close`) |
| top floor | street | past the balcony, down the wall, under the arch (`arch`) |
| street | station | through the ground and the broken vault (`earth`) |
| station | machine room | the fire climbs and eats the hall (`fire`, `fire-mask`) |
| machine room | door | back through a doorway whose leaves shut on it (`door`, `door-near`, `leaves`) |

Joints (`Joint`) are painted matter that simply scrolls by. Camera moves (`data-turn`) are functions of one number, 0 to 1, in `turns` (`src/life.ts`), and last `--T` windows. When nothing moves, `--T` is 0 and a stone ledge (`.still`) hides the join instead.

The lift (in the margin from 1100 px wide, lying along the bottom below that; hidden under 540 px high) is a list of links to the storeys plus a cage, a slider one drags or moves with the arrows. Links inside the page travel with `src/travel.ts`: eased, 0.9 to 2 s, dropped at the first wheel, touch, click or key.

What one reads never sits straight on a picture, except in the hero (dark sky): cream tag, dark plate, like the app (`ui/theme.slint`).

## The pictures

Scenes are **official Deadlock images, © Valve**, from the game's Steam page only: `public/decor/SOURCES.md` lists them, the footer credits them. This is the one exception to "no Valve pictures" and it is for the site only, never the app. Valve's fonts are still not used. `scripts/decor.py` cuts and compresses them. The originals are not in the repository, and none is larger than 1920 px: `decor.py` never enlarges one.

Everything else is painted by our scripts, from nothing (numpy, OpenCV, pycairo, Pillow): `scripts/city.py` the skyline and the tower with the lit window, `scripts/matter.py` what goes between the scenes and round the captures (balcony, wall, windows, arch, ground, fire, door, billboards, stall, moon), `scripts/paint.py` the brushes both share: heights, one light, then a brush filter. `python3 scripts/matter.py arch` or `python3 scripts/city.py roofs` redoes one piece (a minute or more each).

`PICS` in `src/App.tsx` lists the widths of each picture. A wide or dense screen gets the 3840 one, a phone always the small one, and one WebP is kept for browsers without AVIF. `sizes` count in rems of 16 px while the page's rem grows with the window: use the `rem()` helper there.

A scene is a stack of `Layer`s (same box, so what is laid over a painting lines up with it): `z` is how much it comes closer with the scroll, `d` how far it follows the pointer. What the camera goes through is painted two or three times, each closer (`.lod-1` to `.lod-3`), so its edges are never enlarged much. These places and the holes have their numbers in the scripts (`WINDOW`, `DOOR`, the parts), in `src/life.ts` and in the CSS: change them together.

Social picture: `PLAYWRIGHT=/folder/with/playwright node scripts/og.mjs` with the dev server running.

## Movement on or off

`<html data-motion="on|off">` is the only source: the head script sets it before paint from `localStorage.motion`, else the system's reduce-motion setting (many gamers turn animations off for speed). `src/motion.ts` runs the two "Animations" switches (header, and in the hero when the system asks for less motion) and sends a `motion` event; `life.ts` and the CSS follow it live. Off or without JS, every scene is a still picture, the door stands open, links jump and the lift still works.

## Checking

`npm run build` includes the type check. There is no test suite: look at each transition at several scroll positions, with animations on and off, in Firefox and Chromium.

## Captures

`scripts/crops.py` cuts `public/shots/` (2x and 1x) and explains how the captures were made. Then fix sizes in `src/shots.ts`. Never capture the real Store: it holds other people's pictures. `scripts/fake-store.py` serves the app a pretend one, with made-up mods and our own tiles.

## Fonts

Geist and Geist Mono (Vercel), self-hosted from `@fontsource-variable/*`, SIL Open Font License 1.1, see `public/fonts-licence.txt`. The logo wordmark is a picture. The game's fonts are not used.
