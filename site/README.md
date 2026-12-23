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

One trip, top to bottom: the city, its roofs (My mods on a billboard), the top floor (six switches), the street (the Store), the station (Home, FPS), the machine room (install, FAQ), the apple's door. Each `Place` has a scene that fills the window and sticks while its papers slide over it (`--view` in the CSS: how much scene one sees first). The next storey starts a whole window early, so two scenes are always there together and nothing is cut:

| From | To | How |
|---|---|---|
| city | roofs | towers rise in front (`city-edge`) |
| roofs | top floor | through the one lit window of the middle tower (`window`, and a hole in `roofs`) |
| top floor | street | past the balcony, down the wall, under the arch (`arch`) |
| street | station | through the ground and the broken vault (`earth`) |
| station | machine room | the fire climbs and eats the hall (`fire`, `fire-mask`) |
| machine room | door | back through a doorway whose leaves shut on it (`door`, `leaves`) |

Joints (`Joint`) are painted matter that simply scrolls by. Camera moves (`data-turn`) are functions of one number, 0 to 1, in `turns` (`src/life.ts`), and last `--T` windows. When nothing moves, `--T` is 0 and a stone ledge (`.still`) hides the join instead.

The lift (in the margin from 1100 px wide, lying along the bottom below that; hidden under 540 px high) is a list of links to the storeys plus a cage, a slider one drags or moves with the arrows. Links inside the page travel with `src/travel.ts`: eased, 0.9 to 2 s, dropped at the first wheel, touch, click or key.

What one reads never sits straight on a picture, except in the hero (dark sky): cream tag, dark plate, like the app (`ui/theme.slint`).

## The pictures

Scenes are **official Deadlock images, © Valve**, from the game's Steam page only: `public/decor/SOURCES.md` lists them, the footer credits them. This is the one exception to "no Valve pictures" and it is for the site only, never the app. Valve's fonts are still not used. `scripts/decor.py` cuts, retouches and compresses them, and sets the skyline of the hero up from one artwork. The originals are not in the repository. `scripts/matter.py` paints what goes between the scenes, from nothing: heights, one light, then a brush filter; `python3 scripts/matter.py arch` redoes one piece. The holes and the doorway have their numbers in both the script and `src/life.ts`.

A scene is a stack of `Layer`s (same box, so a cut-out always lines up with its background): `z` is how much it comes closer with the scroll, `d` how far it follows the pointer.

Social picture: `PLAYWRIGHT=/folder/with/playwright node scripts/og.mjs` with the dev server running.

## Movement on or off

`<html data-motion="on|off">` is the only source: the head script sets it before paint from `localStorage.motion`, else the system's reduce-motion setting (many gamers turn animations off for speed). `src/motion.ts` runs the two "Animations" switches (header, and in the hero when the system asks for less motion) and sends a `motion` event; `life.ts` and the CSS follow it live. Off or without JS, every scene is a still picture, the door stands open, links jump and the lift still works.

## Checking

`npm run build` includes the type check. There is no test suite: look at each transition at several scroll positions, with animations on and off, in Firefox and Chromium.

## Captures

`scripts/crops.py` cuts `public/shots/` and explains how the captures were made. Then fix sizes in `src/shots.ts`. Never capture the real Store: it holds other people's pictures. `scripts/fake-store.py` serves the app a pretend one, with made-up mods and our own tiles.

## Fonts

Geist and Geist Mono (Vercel), self-hosted from `@fontsource-variable/*`, SIL Open Font License 1.1, see `public/fonts-licence.txt`. The logo wordmark is a picture. The game's fonts are not used.
