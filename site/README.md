# Website

One-page site for Cursed Apple's Mods. Vite + React + TypeScript, prerendered to static HTML in English (`/`) and French (`/fr/`). Node 22.

    npm install
    npm run dev        # http://localhost:5199
    npm run build      # type check, build, prerender into dist/
    npm run preview    # serve dist/ on 5199

`dist/` is plain static files with relative paths: copy it to any host or sub-folder. `SITE_BASE=/path/ npm run build` forces an absolute base. `SITE_URL=https://example.org/ npm run build` also writes canonical, hreflang and absolute og:image URLs.

## Swapping captures and recordings

Everything is declared in `src/shots.ts`. Overwrite the files in `public/shots/` (`<name>-<width>.webp`, one per entry of `widths`), fix `width`/`height`, and set `sample: false` once a capture shows real data (this removes the "sample data" note). The alt texts, in both languages, are in the same file. A screen recording goes in `walkthroughRecording` (file and poster in `public/shots/`); while it is `null` nothing is shown. `public/brand/og.png` (1200x630) is the social picture and also uses a capture.

## Copy

All text, English and French, is in `src/content.ts`. Download file names are in `FILES`.

## Fonts

Inter and Archivo, self-hosted from `@fontsource-variable/*` (SIL Open Font License 1.1, see `public/fonts-licence.txt`). The game's fonts are not used.
