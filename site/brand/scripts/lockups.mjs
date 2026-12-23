// Builds every logo file in brand/logo/ from three sources: the app's symbol
// (ui/brand/symbol.svg), the outlined wordmark (Purple Purse) and the outlined
// descriptor (Archivo 800, width 125: brand/src/desc-*.svg, made with the brand skill's wordmark.mjs). Re-run after changing any of them:
//   node brand/scripts/lockups.mjs
import { readFileSync, writeFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const here = join(dirname(fileURLToPath(import.meta.url)), "..");
const read = (p) => readFileSync(join(here, p), "utf8");
const paths = (svg) => [...svg.matchAll(/<path[^>]*?\sd="([^"]+)"/g)].map((m) => m[1]);
const vb = (svg) => svg.match(/viewBox="([^"]+)"/)[1].split(/\s+/).map(Number);

const C = { coal: "#100e0e", cream: "#f7e9d5", brass: "#c9a45c", brassDeep: "#86662a", blue: "#4d9de0", blueDeep: "#1f5f9e", paper: "#f3e7cf" };

// Symbol: two paths (city-apple with window holes, leaf). Windows are the small "M..v3h3v-3z" sub-paths.
const symSrc = read("../../ui/brand/symbol.svg");
const symPaths = [...symSrc.matchAll(/<path transform="([^"]+)" d="([^"]+)"/g)].map((m) => ({ t: m[1], d: m[2] }));
const [sx, sy, sw, sh] = vb(symSrc);
const solid = (d) => d.split(/(?=M)/).filter((p) => !/^M[\d.]+,[\d.]+v3h3v-3z$/.test(p)).join("");
const symbolG = (fill, noWindows = false) =>
  `<g fill="${fill}">${symPaths.map((p, i) => `<path transform="${p.t}" d="${noWindows && i === 0 ? solid(p.d) : p.d}"/>`).join("")}</g>`;

const word = read("logo/wordmark.svg"); const [wx, wy, ww, wh] = vb(word); const wordD = paths(word);
const desc = { en: read("src/desc-en.svg"), fr: read("src/desc-fr.svg") };

const svg = (w, h, body, label = "Cursed Apple's Mods") =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${+w.toFixed(1)} ${+h.toFixed(1)}" role="img" aria-label="${label}">${body}</svg>\n`;
const place = (ds, fill, tx, ty, s) => `<g transform="translate(${+tx.toFixed(2)} ${+ty.toFixed(2)}) scale(${+s.toFixed(4)})" fill="${fill}">${ds.map((d) => `<path d="${d}"/>`).join("")}</g>`;

// Horizontal lockup: symbol as tall as cap height + descriptor, wordmark, descriptor under it at the wordmark's width.
function horizontal(lang, col) {
  const capTop = -143.16, gapWD = 62; // wordmark baseline to descriptor top
  const [dx, dy, dw, dh] = vb(desc[lang]);
  const ds = (ww * 0.94) / dw; // descriptor slightly narrower than the name
  const descTop = gapWD, descH = 138 * ds;
  const total = descTop + descH - capTop; // from cap top to descriptor bottom
  const s = total / sh; const symW = sw * s; const gap = 58;
  const x0 = symW + gap - wx;
  const body =
    `<g transform="translate(${-sx * s} ${-sy * s}) scale(${s.toFixed(4)})">${symbolG(col.sym)}</g>` +
    place(wordD, col.word, x0, -capTop, 1) +
    place(paths(desc[lang]), col.desc, x0 + wx - dx * ds + 4, -capTop + descTop + 140 * ds, ds);
  return svg(symW + gap + ww, total, body);
}
// Stacked: symbol centred above the name and descriptor.
function stacked(lang, col) {
  const [dx, , dw] = vb(desc[lang]);
  const ds = (ww * 0.94) / dw; const s = 300 / sh; const symW = sw * s;
  const W = ww, symTop = 0, wordBase = 300 + 70 + 143.16, descTop = wordBase + 62;
  const body =
    `<g transform="translate(${(W - symW) / 2 - sx * s} ${symTop - sy * s}) scale(${s.toFixed(4)})">${symbolG(col.sym)}</g>` +
    place(wordD, col.word, -wx, wordBase, 1) +
    place(paths(desc[lang]), col.desc, (W - dw * ds) / 2 - dx * ds, descTop + 140 * ds, ds);
  return svg(W, descTop + 138 * ds + 4, body);
}
const dark = { sym: C.brass, word: C.cream, desc: C.blue };
const light = { sym: C.brassDeep, word: C.coal, desc: C.blueDeep };
const mono = { sym: "currentColor", word: "currentColor", desc: "currentColor" };
const out = (f, s) => writeFileSync(join(here, "logo", f), s);

out("symbol.svg", svg(sw, sh, `<g transform="translate(${-sx} ${-sy})">${symbolG(C.brass)}</g>`));
out("symbol-mono.svg", svg(sw, sh, `<g transform="translate(${-sx} ${-sy})">${symbolG("currentColor")}</g>`));
out("symbol-solid.svg", svg(sw, sh, `<g transform="translate(${-sx} ${-sy})">${symbolG(C.brass, true)}</g>`));
for (const lang of ["en", "fr"]) {
  out(`lockup-${lang}-dark.svg`, horizontal(lang, dark));
  out(`lockup-${lang}-light.svg`, horizontal(lang, light));
  out(`lockup-${lang}-mono.svg`, horizontal(lang, mono));
  out(`stacked-${lang}-dark.svg`, stacked(lang, dark));
  out(`stacked-${lang}-light.svg`, stacked(lang, light));
}
// Favicon: square coal tile, windowless symbol (windows vanish under 48 px), no rounding.
const fs = 0.78 * 64 / sh;
out("favicon.svg", svg(64, 64, `<rect width="64" height="64" fill="${C.coal}"/><g transform="translate(${(64 - sw * fs) / 2 - sx * fs} ${(64 - sh * fs) / 2 - sy * fs}) scale(${fs.toFixed(4)})">${symbolG(C.brass, true)}</g>`));
// App icon size (with windows), 256 and up.
const is = 0.74 * 64 / sh;
out("icon.svg", svg(64, 64, `<rect width="64" height="64" fill="${C.coal}"/><g transform="translate(${(64 - sw * is) / 2 - sx * is} ${(64 - sh * is) / 2 + 1 - sy * is}) scale(${is.toFixed(4)})">${symbolG(C.brass)}</g>`));
console.log("logo files written");
