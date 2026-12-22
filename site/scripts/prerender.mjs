// Fills dist/index.html (English) and dist/fr/index.html (French).
// SITE_URL=https://example.org/path/ (optional) adds canonical, hreflang and absolute og: URLs.
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const here = join(import.meta.dirname, "..");
const dist = join(here, "dist");
const { page } = await import(pathToFileURL(join(here, "dist-ssr", "entry-server.js")).href);
const template = readFileSync(join(dist, "index.html"), "utf8");
const site = process.env.SITE_URL ? process.env.SITE_URL.replace(/\/?$/, "/") : "";
const base = process.env.SITE_BASE ?? "./";
const fonts = readdirSync(join(dist, "assets")).filter((f) => /-latin-wght-normal.*\.woff2$/.test(f)).map((f) => `assets/${f}`);

for (const lang of ["en", "fr"]) {
  const up = lang === "fr" && base === "./";
  const root = up ? "../" : base;
  const html = page(up ? template.replaceAll('"./', '"../') : template, lang, { root, site, fonts });
  const left = html.match(/%[A-Z]+%|<!--(page-head|app)-->/);
  if (left) throw new Error(`placeholder left in ${lang}: ${left[0]}`);
  const out = lang === "fr" ? join(dist, "fr") : dist;
  mkdirSync(out, { recursive: true });
  writeFileSync(join(out, "index.html"), html);
}
console.log("prerendered en + fr");
