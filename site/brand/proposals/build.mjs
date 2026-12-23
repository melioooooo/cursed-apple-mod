// Builds the logo files of the three brand proposals (proposals/{1,2,3}/logo/) from the app's symbol
// (ui/brand/symbol.svg) and the outlined words in proposals/N/src/ (made with the brand skill's wordmark.mjs).
//   node site/brand/proposals/build.mjs
import { readFileSync, writeFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const read = (p) => readFileSync(join(here, p), "utf8");
const paths = (svg) => [...svg.matchAll(/<path[^>]*?\sd="([^"]+)"/g)].map((m) => m[1]);
const vb = (svg) => svg.match(/viewBox="([^"]+)"/)[1].split(/\s+/).map(Number);
const f = (n) => +n.toFixed(2);

// Symbol: city-apple (with window holes) + leaf.
const symSrc = read("../../../ui/brand/symbol.svg");
const sym = [...symSrc.matchAll(/<path transform="([^"]+)" d="([^"]+)"/g)].map((m) => ({ t: m[1], d: m[2] }));
const [sx, sy, sw, sh] = vb(symSrc);
const solid = (d) => d.split(/(?=M)/).filter((p) => !/^M[\d.]+,[\d.]+v3h3v-3z$/.test(p)).join("");
// c = { body, leaf }; noWin drops the windows (they vanish under 48 px).
const symbolG = (c, noWin = false) =>
  `<path fill="${c.body}" transform="${sym[0].t}" d="${noWin ? solid(sym[0].d) : sym[0].d}"/>` +
  `<path fill="${c.leaf}" transform="${sym[1].t}" d="${sym[1].d}"/>`;
const symAt = (c, x, y, h, noWin) => { const s = h / sh; return `<g transform="translate(${f(x - sx * s)} ${f(y - sy * s)}) scale(${f(s * 1e4) / 1e4})">${symbolG(c, noWin)}</g>`; };
// Outlined word placed with its cap top at y, left edge at x, scaled to height h of its viewBox.
const word = (svg, fill, x, y, s) => { const [wx, wy] = vb(svg); return `<g transform="translate(${f(x - wx * s)} ${f(y - wy * s)}) scale(${f(s * 1e4) / 1e4})" fill="${fill}">${paths(svg).map((d) => `<path d="${d}"/>`).join("")}</g>`; };
const doc = (w, h, body, bg) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${f(w)} ${f(h)}" role="img" aria-label="Cursed Apple's Mods">${bg ? `<rect width="100%" height="100%" fill="${bg}"/>` : ""}${body}</svg>\n`;

const P = {
  1: { // Chantier: stencil caps, hazard yellow
    dark: { sym: { body: "#ffc82e", leaf: "#ffc82e" }, word: "#efe6d2", tag: "#ffc82e" },
    light: { sym: { body: "#16130f", leaf: "#16130f" }, word: "#16130f", tag: "#6a4f00" },
    favBg: "#121110",
    lockup(lang, c) {
      const W = read("1/src/word.svg"), T = read(`1/src/tag-${lang}.svg`);
      const [, , ww, wh] = vb(W), [, , tw, th] = vb(T);
      const ts = (ww * (lang === "en" ? 0.62 : 0.66)) / tw, gap = 34, H = wh + gap + th * ts;
      const symW = sw * (H / sh), x0 = symW + 44;
      return doc(x0 + ww, H, symAt(c.sym, 0, 0, H) + word(W, c.word, x0, 0, 1) + word(T, c.tag, x0 + 3, wh + gap, ts));
    },
  },
  2: { // Enseigne: shop-sign block, two lines
    dark: { sym: { body: "#ff6b3d", leaf: "#ff6b3d", }, word: "#f3ece0", tag: "#ff6b3d" },
    light: { sym: { body: "#c8401a", leaf: "#c8401a" }, word: "#0e121a", tag: "#a8341a" },
    favBg: "#0e121a",
    lockup(lang, c) {
      const A = read("2/src/word-1.svg"), B = read("2/src/word-2.svg"), T = read(`2/src/tag-${lang}.svg`);
      const [, , aw, ah] = vb(A), [, , bw, bh] = vb(B), [, , tw, th] = vb(T);
      const lead = 26, gap = 30, ts = Math.min(aw / tw, 0.34), th0 = 148.2, H = ah + lead + bh + gap + th0 * ts;
      const symH = ah + lead + bh, symW = sw * (symH / sh), x0 = symW + 40;
      return doc(x0 + aw, H, symAt(c.sym, 0, 0, symH) + word(A, c.word, x0, 0, 1) + word(B, c.word, x0, ah + lead, 1) + word(T, c.tag, x0, ah + lead + bh + gap, ts));
    },
  },
  3: { // Pomme: lowercase wide, red apple, green leaf
    dark: { sym: { body: "#ef4a3f", leaf: "#7fb35a" }, word: "#f6efe3", tag: "#c9bba7" },
    light: { sym: { body: "#c42a22", leaf: "#376b2b" }, word: "#1a1414", tag: "#5e534a" },
    favBg: "#1a1414",
    lockup(lang, c) {
      const W = read("3/src/word.svg"), T = read(`3/src/tag-${lang}.svg`);
      const [, wy, ww, wh] = vb(W), [, , tw, th] = vb(T);
      const ts = 50 / 133.67, gap = 22, H = wh + gap + 136.17 * ts; // tag height from its cap+x band, same for EN and FR
      const symH = wh + 6, symW = sw * (symH / sh), x0 = symW + 36;
      return doc(x0 + ww, H, symAt(c.sym, 0, 0, symH) + word(W, c.word, x0, 0, 1) + word(T, c.tag, x0 + 6, wh + gap, ts));
    },
  },
};

for (const [n, p] of Object.entries(P)) {
  const out = (name, s) => writeFileSync(join(here, n, "logo", name), s);
  for (const lang of ["en", "fr"]) {
    out(`lockup-${lang}-dark.svg`, p.lockup(lang, p.dark));
    out(`lockup-${lang}-light.svg`, p.lockup(lang, p.light));
    out(`lockup-${lang}-mono.svg`, p.lockup(lang, { sym: { body: "currentColor", leaf: "currentColor" }, word: "currentColor", tag: "currentColor" }));
  }
  out("symbol.svg", doc(sw, sh, symAt(p.dark.sym, 0, 0, sh)));
  out("symbol-light.svg", doc(sw, sh, symAt(p.light.sym, 0, 0, sh)));
  // Favicon: square ground, windowless symbol (windows vanish under 48 px), no rounding.
  const h = 64 * 0.8;
  out("favicon.svg", doc(64, 64, symAt(p.dark.sym, (64 - sw * h / sh) / 2, (64 - h) / 2, h, true), p.favBg));
}
console.log("proposal logos written");
