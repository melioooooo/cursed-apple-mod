# Website

One-page site for Cursed Apple's Mods. Vite + React + TypeScript, prerendered to static HTML in English (`/`) and French (`/fr/`). Node 22.

    npm install
    npm run dev        # http://localhost:5199
    npm run build      # type check, build, prerender into dist/
    npm run preview    # serve dist/ on 5199

## Three design proposals

The markup is shared; the look comes from one stylesheet per proposal: `src/styles-a.css` (A, "Nuit": calm editorial dark), `src/styles-b.css` (B, "La planque, en sourdine": paper tags and tilted controls, like the app), `src/styles-c.css` (C, "Papier": light paper). `SITE_VARIANT=a|b|c npm run build` builds one; plain `npm run build` builds A. To see all three:

    npm run build:proposals                       # proposals/a, proposals/b, proposals/c (+ fr/)
    npx vite preview --outDir proposals --port 5199   # then /a/, /b/, /c/ and /a/fr/ ...

Brand files (logo, colours, fonts, board, app backgrounds) are in `brand/`.

`dist/` is plain static files with relative paths: copy it to any host or sub-folder. `SITE_BASE=/path/ npm run build` forces an absolute base. `SITE_URL=https://example.org/ npm run build` also writes canonical, hreflang and absolute og:image URLs.

## Swapping captures and recordings

Every picture is a real capture or a 1:1 crop of one. They are declared in `src/shots.ts` (file, size, alt text in both languages, optional phone crop, `focus` boxes that outline a control). `scripts/make-crops.py` documents how each file in `public/shots/` was cut from the temporary captures: point its paths at real captures and re-run it, then fix sizes and `focus` boxes in `src/shots.ts`. Set `sample: false` once a capture shows real data (this removes the "sample data" notes). A screen recording goes in `walkthroughRecording`; while it is `null` nothing is shown. `public/brand/og.png` (1200x630) is the social picture and uses a capture.

## Copy

All text, English and French, is in `src/content.ts` (mod-kind colours come from `Kinds` in `ui/theme.slint`). Download file names are in `FILES`.

## Fonts

Three font options, on top of any variant: `SITE_FONT=1|2|3` picks `src/fonts-<n>.css` (faces and numbers) over `src/type.css` (shared rules). Plain `npm run build` uses 1. One family for titles and text, a mono for counters, labels, file names and code. All self-hosted from `@fontsource-variable/*` (Latin and Latin Extended only), all SIL Open Font License 1.1, see `public/fonts-licence.txt`.

- 1 (default): Geist + Geist Mono (Vercel).
- 2: Figtree + Martian Mono (a free geometric grotesk near paper.design's Matter, which is paid).
- 3: Bricolage Grotesque + JetBrains Mono.

    SITE_FONT=2 SITE_VARIANT=b npm run build
    SITE_FONT=3 npm run build:proposals    # all three variants in font 3

The logo wordmark is a picture (brand/), not a web font. The game's fonts are not used.
