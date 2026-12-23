// Builds the logo files of the pixel proposals (proposals-pixel/{1,2,3}/logo/) from the app's symbol (ui/brand/symbol.svg)
// and the outlined words in N/src/ (fonts outlined with the brand skill's wordmark.mjs; 3/src/word.svg drawn by grid.py).
//   python3 site/brand/proposals-pixel/grid.py && node site/brand/proposals-pixel/build.mjs
// Every word is placed on a 10-unit cell grid: render a lockup so that 10 units = a whole number of pixels and the
// letters stay crisp (sizes in each README).
import { readFileSync, writeFileSync, copyFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const read = (p) => readFileSync(join(here, p), "utf8");
const paths = (svg) => [...svg.matchAll(/<path[^>]*?\sd="([^"]+)"/g)].map((m) => m[1]);
const vb = (svg) => svg.match(/viewBox="([^"]+)"/)[1].split(/\s+/).map(Number);
const f = (n) => +n.toFixed(3);

const symSrc = read("../../../ui/brand/symbol.svg");
const sym = [...symSrc.matchAll(/<path transform="([^"]+)" d="([^"]+)"/g)].map((m) => ({ t: m[1], d: m[2] }));
const [sx, sy, sw, sh] = vb(symSrc);
const symAt = (fill, x, y, h) => { const s = h / sh; return `<g transform="translate(${f(x - sx * s)} ${f(y - sy * s)}) scale(${f(s)})" fill="${fill}">${sym.map((p) => `<path transform="${p.t}" d="${p.d}"/>`).join("")}</g>`; };
// An outlined word with its viewBox origin (x0, baseline 0) moved to (x, y), scaled by s.
const word = (svg, fill, x, y, s = 1) => { const [wx] = vb(svg); return `<g transform="translate(${f(x - wx * s)} ${f(y)}) scale(${s})" fill="${fill}">${paths(svg).map((d) => `<path d="${d}"/>`).join("")}</g>`; };
const doc = (w, h, body, label = "Cursed Apple's Mods") => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${f(w)} ${f(h)}" role="img" aria-label="${label}">${body}</svg>\n`;
const cell = (n) => Math.ceil(n / 10) * 10;

const C = { cream: "#f7e9d5", coal: "#100e0e", brass: "#c9a45c", brassDeep: "#86662a", blue: "#4d9de0", blueDeep: "#1f5f9e" };
const archivo = { en: read("../src/desc-en.svg"), fr: read("../src/desc-fr.svg") }; // the current descriptor (Archivo 800, width 125), cap 138

// Each lockup: symbol as tall as the text block, then the text block starting on a whole cell.
const T = {
  1: (lang, c) => { // Jersey 20 name (cap 20 cells) over Jersey 10 descriptor (cap 10 cells), same cell
    const W = read("1/src/word.svg"), D = read(`1/src/desc-${lang}.svg`);
    const H = 380, x0 = cell(H * sw / sh + 90);
    return doc(x0 + vb(W)[2], H, symAt(c.sym, 0, 0, H) + word(W, c.word, x0, 200) + word(D, c.desc, x0, 380));
  },
  2: (lang, c) => { // Silkscreen Bold on two lines (cap 5 cells, 2 cells apart), Silkscreen descriptor at half the cell
    const A = read("2/src/word-1.svg"), B = read("2/src/word-2.svg"), D = read(`2/src/desc-${lang}.svg`);
    const H = 165, x0 = cell(H * sw / sh + 40);
    return doc(x0 + Math.max(vb(A)[2], vb(D)[2] / 2), H, symAt(c.sym, 0, 0, H) + word(A, c.word, x0, 50) + word(B, c.word, x0, 120) + word(D, c.desc, x0, 165, 0.5));
  },
  3: (lang, c) => { // the drawn word (cap 12 cells, spire 2 above) over the current Archivo descriptor
    const W = read("3/src/word.svg"), D = archivo[lang];
    const [, , ww] = vb(W), ds = 30 / 138, top = 20, H = 220 - top;
    const x0 = cell(H * sw / sh + 40);
    return doc(x0 + ww * 10, 220, symAt(c.sym, 0, top, H) + word(W, c.word, x0, 0, 10) + word(D, c.desc, x0, 220, ds));
  },
};
const dark = { sym: C.brass, word: C.cream, desc: C.blue };
const light = { sym: C.brassDeep, word: C.coal, desc: C.blueDeep };
const mono = { sym: "currentColor", word: "currentColor", desc: "currentColor" };
for (const [n, lockup] of Object.entries(T)) {
  const out = (name, s) => writeFileSync(join(here, n, "logo", name), s);
  for (const lang of ["en", "fr"]) {
    out(`lockup-${lang}-dark.svg`, lockup(lang, dark));
    out(`lockup-${lang}-light.svg`, lockup(lang, light));
    out(`lockup-${lang}-mono.svg`, lockup(lang, mono));
  }
}
// Wordmarks alone (currentColor).
const alone = (n, svgs, gaps) => { let y = 0, body = "", w = 0; svgs.forEach((s, i) => { const [x, top, ww, hh] = vb(s); y += -top; body += word(s, "currentColor", 0, y); y += hh + top + (gaps[i] || 0); w = Math.max(w, ww); }); writeFileSync(join(here, String(n), "logo/wordmark.svg"), doc(w, y, body, "Cursed Apple")); };
alone(1, [read("1/src/word.svg")], []);
alone(2, [read("2/src/word-1.svg"), read("2/src/word-2.svg")], [20]);
writeFileSync(join(here, "3/logo/wordmark.svg"), read("3/src/word.svg"));
// Favicons: 1 and 2 keep the current one (symbol unchanged); 3 uses the symbol redrawn on the pixel grid (grid.py).
for (const n of [1, 2]) copyFileSync(join(here, "../logo/favicon.svg"), join(here, String(n), "logo/favicon.svg"));
copyFileSync(join(here, "3/logo/pixel-32-dark.svg"), join(here, "3/logo/favicon.svg"));
console.log("pixel proposal logos written");
