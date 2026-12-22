import { renderToStaticMarkup } from "react-dom/server";
import { App } from "./App";
import { copy } from "./content";
import type { Lang } from "./shots";

const esc = (s: string) => s.replace(/&/g, "&amp;").replace(/"/g, "&quot;").replace(/</g, "&lt;");

// Runs before the first paint: marks JS, decides whether things move (src/motion.ts), picks the download for this system, sends French browsers to fr/.
const OS = `(function(d,n){d.classList.add('js');var u=(n.userAgentData&&n.userAgentData.platform||'')+' '+n.platform+' '+n.userAgent;d.dataset.os=(n.userAgentData&&n.userAgentData.mobile)||/Android|iPhone|iPad|iPod|Mobile/i.test(u)||(/Mac/i.test(u)&&n.maxTouchPoints>1)?'phone':/Win/i.test(u)?'windows':/Mac/i.test(u)?'mac':/Linux|X11|CrOS/i.test(u)?'linux':'other'})(document.documentElement,navigator);(function(d){var q=matchMedia('(prefers-reduced-motion: reduce)').matches,m;try{m=localStorage.getItem('motion')}catch(e){}d.dataset.motion=m==='on'||m==='off'?m:q?'off':'on';if(q)d.dataset.reduce=''})(document.documentElement);`;
const REDIRECT = `try{var s=localStorage.getItem('lang'),l=s||(navigator.language||'').slice(0,2).toLowerCase();if(l==='fr')location.replace(location.pathname.replace(/[^/]*$/,'')+'fr/'+location.search+location.hash)}catch(e){}`;

/** The whole document for one language. `root` leads from the page to the public files. */
export function page(template: string, lang: Lang, { root, site = "", fonts = [] }: { root: string; site?: string; fonts?: string[] }): string {
  const c = copy[lang];
  const url = site && (lang === "fr" ? `${site}fr/` : site);
  const og = `${site || root}brand/og.png`;
  const head = [
    `<title>${esc(c.meta.title)}</title>`,
    `<meta name="description" content="${esc(c.meta.description)}" />`,
    `<meta property="og:type" content="website" />`,
    `<meta property="og:title" content="${esc(c.meta.title)}" />`,
    `<meta property="og:description" content="${esc(c.meta.description)}" />`,
    `<meta property="og:locale" content="${lang === "fr" ? "fr_FR" : "en_US"}" />`,
    `<meta property="og:image" content="${og}" />`,
    `<meta property="og:image:width" content="1200" /><meta property="og:image:height" content="630" />`,
    `<meta property="og:image:alt" content="${esc(c.meta.title)}" />`,
    `<meta name="twitter:card" content="summary_large_image" />`,
    url && `<link rel="canonical" href="${url}" /><meta property="og:url" content="${url}" />`,
    site && `<link rel="alternate" hreflang="en" href="${site}" /><link rel="alternate" hreflang="fr" href="${site}fr/" /><link rel="alternate" hreflang="x-default" href="${site}" />`,
    ...fonts.map((f) => `<link rel="preload" href="${root}${f}" as="font" type="font/woff2" crossorigin />`),
  ].filter(Boolean).join("\n    ");
  // Function replacements: the text may hold "$" sequences.
  return template
    .replace("%LANG%", lang)
    .replace("<!--page-head-->", () => head)
    .replace("%HEADSCRIPT%", () => OS + (lang === "en" ? REDIRECT : ""))
    .replace("<!--app-->", () => renderToStaticMarkup(<App copy={c} root={root} />));
}
