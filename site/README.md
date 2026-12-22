# Website

One-page site for Cursed Apple's Mods, in English (`/`) and French (`/fr/`). Vite and TypeScript; React only renders the HTML at build time and is not sent to the browser. Node 22.

    npm install
    npm run dev        # http://localhost:5199 and /fr/
    npm run build      # type check, build, prerender into dist/
    npm run preview    # serve dist/ on 5199

`dist/` is plain static files with relative paths: copy it to any host or sub-folder. `SITE_BASE=/path/ npm run build` forces an absolute base. `SITE_URL=https://example.org/ npm run build` also writes canonical, hreflang and absolute og:image URLs.

## Where things are

- `src/content.ts`: all the text, both languages. Every claim must hold in the root README or the release notes.
- `src/App.tsx`: the markup. `src/drawn.tsx`: the drawn joints between two storeys. `src/styles.css`: the look. `src/main.ts`: what runs in the browser (scenes, copy button, language memory). The download for the visitor's system is picked by a small script in the head (`src/entry-server.tsx`).
- `src/life.ts`: what moves and answers in the scenes.
- `src/shots.ts`: app captures, one set per language.

## The way down

One trip, top to bottom: the city, its roofs (My mods on a billboard), the facade (top floor window, six switches), the street (the Store), the earth and the vaults, the station (train, Home, FPS), the machine room (install, FAQ), the apple's door. Each `Place` has a scene that fills the window and sticks while its papers slide over it (`--view` in the CSS: how much scene one sees first), and starts with a drawn joint (roof line, cornice, archway, earth, beams) that hides the cut. A lift goes down the right margin on wide windows.

What one reads never sits straight on a picture, except in the hero (dark sky): cream tag, dark plate, like the app (`ui/theme.slint`).

## The pictures

Scenes are **official Deadlock images, © Valve**, from the game's Steam page only: `public/decor/SOURCES.md` lists them, the footer credits them. This is the one exception to "no Valve pictures" and it is for the site only, never the app. Valve's fonts are still not used. `scripts/decor.py` cuts, retouches and compresses them, and sets the skyline of the hero up from one artwork. The originals are not in the repository.

A scene is a stack of `Layer`s (same box, so a cut-out always lines up with its background): `z` is how much it comes closer with the scroll, `d` how far it follows the pointer, `spots` its lamps in % of the picture. Lamps flicker now and then, get brighter under the pointer, and go out with a click.

Social picture: `PLAYWRIGHT=/folder/with/playwright node scripts/og.mjs` with the dev server running.

## Movement on or off

`<html data-motion="on|off">` is the only source: the head script sets it before paint from `localStorage.motion`, else the system's reduce-motion setting (many gamers turn animations off for speed). `src/motion.ts` runs the two "Animations" switches (header, and in the hero when the system asks for less motion) and sends a `motion` event; `life.ts` and the CSS follow it live. Off or without JS, every scene is a still picture, the train stands at the platform and the door is ajar.

## Captures

`scripts/crops.py` cuts `public/shots/` and explains how the captures were made. Then fix sizes in `src/shots.ts`. Never capture the real Store: it holds other people's pictures. `scripts/fake-store.py` serves the app a pretend one, with made-up mods and our own tiles.

## Fonts

Geist and Geist Mono (Vercel), self-hosted from `@fontsource-variable/*`, SIL Open Font License 1.1, see `public/fonts-licence.txt`. The logo wordmark is a picture. The game's fonts are not used.
