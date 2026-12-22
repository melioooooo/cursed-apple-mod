# Brand

Source files for the Cursed Apple's Mods identity, refreshed around the new symbol (`ui/brand/symbol.svg`) and the app's look (`ui/theme.slint`). Decisions are in `brand.json`, CSS values in `tokens.css`, the overview in `board.png` (`board.html`). Logo files: `logo/` (rebuild with `node brand/scripts/lockups.mjs`). Fonts: `fonts/` (Purple Purse, OFL). Social picture: made from the site by `../scripts/og.mjs` (`og.html` is an older one).

## App background (four options; the app uses 4)

Files in `app-background/`, mockups of the first three behind a real capture in `mockup-1..3.webp`. All are small: a full 2560x1400 picture would cost about 14 MB of RAM decoded, these cost 0.25 to 1.2 MB.

1. **Toits** (`1-toits-skyline.png`, 1280x240, transparent): a skyline one step lighter than coal along the foot of the window, a few brass windows.
   ```slint
   // in AppWindow, first child, behind everything
   background: @linear-gradient(180deg, Theme.coal 55%, #151211 100%);
   Image {
       source: @image-url("brand/bg-toits.png");
       x: 0; y: parent.height - self.height; width: parent.width; height: 240px;
       horizontal-tiling: repeat;
   }
   ```
2. **Grain** (`2-grain-tile.png`, 256x256, opaque): coal with a fine warm grain.
3. **Plan** (`3-plan-tile.png`, 512x512, opaque): a street plan in hairlines.
   ```slint
   Image { source: @image-url("brand/bg-plan.png"); width: parent.width; height: parent.height;
           horizontal-tiling: repeat; vertical-tiling: repeat; }
   ```
4. **Night** (`4-night.png`, 640x360, four colours, 11 KB, about 0.9 MB decoded as RGBA): a dimmed still of the earlier website's hero, in the app's coal and brass. Made by `scripts/stills.mjs` of the earlier pixel-art site (branch `feat/site-hero`). Since v0.3.6 it is the app's own background, the same file as `ui/brand/night.png`, drawn at a whole number of screen pixels per picture pixel (`ui/app.slint`).

Keep the window's `background: Theme.coal` as the fallback. Check tiling under both renderers (femtovg and software) and measure RSS before and after.
