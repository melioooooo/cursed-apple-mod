# Website

One-page site for Cursed Apple's Mods, in English (`/`) and French (`/fr/`). Vite and TypeScript; React only renders the HTML at build time and is not sent to the browser. Node 22.

    npm install
    npm run dev        # http://localhost:5199 and /fr/
    npm run build      # type check, build, prerender into dist/
    npm run preview    # serve dist/ on 5199

`dist/` is plain static files with relative paths: copy it to any host or sub-folder. `SITE_BASE=/path/ npm run build` forces an absolute base. `SITE_URL=https://example.org/ npm run build` also writes canonical, hreflang and absolute og:image URLs.

## Where things are

- `src/content.ts`: all the text, both languages. Every claim must hold in the root README or the release notes.
- `src/App.tsx`: the markup. `src/styles.css`: the look. `src/main.ts`: what runs in the browser (scene, copy button, language memory). The download for the visitor's system is picked by a small script in the head (`src/entry-server.tsx`).
- `src/scene.ts`: the hero's night, a WebGL 2 shader. Below it, every scene is a still from `scripts/places.py`.
- `src/life.ts`: what moves and answers in those scenes (see below). `scripts/sprites.py` draws it.
- `src/shots.ts`: app captures, one set per language.

## The hero

`scripts/scene-maps.py` draws the city (ours, from rectangles and `public/brand/symbol.svg`) into two maps: `wide`, and `tall` under 900 px. The shader adds moon, clouds, fog, searchlights and windows, and dithers it all to nine colours. It draws 640x360 pixels, 12 times a second, and stops off screen and in hidden tabs. `--k` in `styles.css` is how many screen pixels one art pixel takes: keep it whole.

Birds, the aircraft light, the chimney smoke and the windows a click switches are in the shader and `startScene`; their places are `sky`, `mast` and `flue` in `SCENES`. All of them are absent at time zero, so they do not touch the stills. `vite.config.ts` strips the shader's comments and spacing: keep the GLSL free of anything that needs a line break after `#version`.

The still underneath is the same picture at time zero. After any change to the shader or the maps:

    python3 scripts/scene-maps.py
    npm run dev                                                  # in another terminal
    PLAYWRIGHT=/folder/with/playwright node scripts/stills.mjs --og
    python3 scripts/pack.py

## The places below

`scripts/places.py` draws every scene under the hero in the same nine colours and dither: roof, facade, street, earth, tunnel, train, machine room and the door of the apple, plus the lamps, awning, tiles, panels and gauges. All are 640 art pixels wide, pinned to the bottom of their section and sized with `--k`. Text and pictures stay within 436 art pixels, so lamps, pipes and windows belong in x < 100 or x > 540 of a scene (1440 px shows x 80 to 560).

The six switches on the facade are real checkboxes, CSS lights the windows. `ROOMS` in `src/content.ts` follows the order of `rooms.webp`; the drawings are in `scripts/motifs.py`.

The train, the door's windows and lamp and the pilot light move in CSS. `src/main.ts` puts `.live` on every `[data-live]` element while it is near the screen; without it the train stands at the platform. `WINDOWS` in `src/App.tsx` follows `door()`: move one, move the other.

## What lives there

Cats, pigeons, the rat, moths, neighbours behind their windows, lamps, gauges, valves, steam, drips and the apple core. Each is an `<i>` placed by `S` in `src/App.tsx` (x from the middle, y from the bottom, in art pixels; from the top in the machine room) in a `.props` layer behind the content, and `src/life.ts` drives it at 10 steps a second, only while `.live`. Without JS they sit still; with reduced motion too, and nothing answers. Their homes follow the drawings in `scripts/places.py` (lamps, gauges, valves, windows): move one, move the other. A lamp that goes out is the same scene rendered without its light (`street-off-*.webp`, `bulbs-off.webp`). Keep them outside the middle 436 pixels or in the gaps between sections; a phone shows 97 pixels either side of the middle.

## Captures

`scripts/crops.py` cuts `public/shots/` and explains how the captures were made. Then fix sizes in `src/shots.ts`. Never capture the real Store: it holds other people's pictures. `scripts/fake-store.py` serves the app a pretend one, with made-up mods and our own tiles.

## Fonts

Geist and Geist Mono (Vercel), self-hosted from `@fontsource-variable/*`, SIL Open Font License 1.1, see `public/fonts-licence.txt`. The logo wordmark is a picture. The game's fonts are not used.
