// Fills dist/index.html (English) and dist/fr/index.html (French) with the
// server-rendered page, so text and links work without JS.
// SITE_URL=https://example.org/path/ (optional) adds absolute og:url, og:image,
// canonical and hreflang links, which crawlers need.
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const dist = join(root, "dist");
const { render, copy } = await import(pathToFileURL(join(root, "dist-ssr", "entry-server.js")).href);
const template = readFileSync(join(dist, "index.html"), "utf8");
const site = process.env.SITE_URL ? process.env.SITE_URL.replace(/\/?$/, "/") : "";
const esc = (s) => s.replace(/&/g, "&amp;").replace(/"/g, "&quot;").replace(/</g, "&lt;");

// Fonts: preload the Latin files only.
const preload = readdirSync(join(dist, "assets")).filter((f) => /-latin-(wght|standard)-normal.*\.woff2$/.test(f));

const REDIRECT = `try{var s=localStorage.getItem('lang'),l=s||(navigator.language||'').slice(0,2).toLowerCase();if(l==='fr')location.replace(location.pathname.replace(/[^/]*$/,'')+'fr/'+location.search+location.hash)}catch(e){}`;

for (const lang of ["en", "fr"]) {
  const c = copy[lang];
  const fr = lang === "fr";
  const rel = (p) => (fr ? "../" + p : "./" + p);
  let html = template;
  if (fr) html = html.replace(/(href|src)="\.\/(?!\/)/g, '$1="../');
  const url = site ? site + (fr ? "fr/" : "") : "";
  const head = [
    `<title>${esc(c.meta.title)}</title>`,
    `<meta name="description" content="${esc(c.meta.description)}" />`,
    `<meta property="og:type" content="website" />`,
    `<meta property="og:title" content="${esc(c.meta.title)}" />`,
    `<meta property="og:description" content="${esc(c.meta.description)}" />`,
    `<meta property="og:locale" content="${fr ? "fr_FR" : "en_US"}" />`,
    `<meta property="og:image" content="${site ? site + "brand/og.png" : rel("brand/og.png")}" />`,
    `<meta property="og:image:width" content="1200" /><meta property="og:image:height" content="630" />`,
    `<meta property="og:image:alt" content="${esc(c.meta.title)}" />`,
    `<meta name="twitter:card" content="summary_large_image" />`,
    url && `<link rel="canonical" href="${url}" /><meta property="og:url" content="${url}" />`,
    site && `<link rel="alternate" hreflang="en" href="${site}" /><link rel="alternate" hreflang="fr" href="${site}fr/" /><link rel="alternate" hreflang="x-default" href="${site}" />`,
    ...preload.map((f) => `<link rel="preload" href="${rel("assets/" + f)}" as="font" type="font/woff2" crossorigin />`),
  ].filter(Boolean).join("\n    ");
  html = html
    .replace("%LANG%", c.lang)
    .replace("%THEME%", process.env.SITE_VARIANT === "c" ? "#f3e7cf" : "#100e0e")
    .replace("<!--page-head-->", head)
    .replace("%LANGSCRIPT%", "document.documentElement.className='js';" + (fr ? "" : REDIRECT))
    .replace("<!--app-->", render(lang));
  const out = fr ? join(dist, "fr") : dist;
  mkdirSync(out, { recursive: true });
  writeFileSync(join(out, "index.html"), html);
}
console.log("prerendered en + fr");
