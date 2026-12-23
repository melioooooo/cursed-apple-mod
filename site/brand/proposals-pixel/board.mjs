// Writes proposals-pixel/N/board.html (a 1920x1080 board) for each pixel proposal. After grid.py and build.mjs:
//   node site/brand/proposals-pixel/board.mjs
// then screenshot N/board.html at 1920x1080 in headless Chromium (device scale 1: pixel faces are set on their grid).
// Archivo comes from the site's node_modules (@fontsource-variable/archivo), so run `npm i` in site/ first.
import { writeFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const poses = [-2, -1.4, -2.6, -1, -1.8, 1.2, -2.3];
const K = { coal: "#100e0e", char: "#1a1715", ash: "#2c2926", smoke: "#3d3833", cream: "#f7e9d5", mute: "#b3a692", blue: "#4d9de0", blueDeep: "#1f5f9e", paper: "#f3e7cf", brass: "#c9a45c", ink: "#100e0e" };
const archivo = "../../node_modules/@fontsource-variable/archivo/files/archivo-latin";

// Per track: faces, and how each role is set. A "role" is [css font shorthand without size, size in px, transform].
// Sizes are whole multiples of the face's pixel grid (see README); the hero is drawn at 2x and scaled by 0.5.
const P = {
  1: {
    n: "01", name: "Plein pixel",
    pitch: "Jersey partout où il y a un titre : le nom, le descripteur, les titres de page, les étiquettes papier, le haut du site. Archivo garde le texte et les boutons. Une famille, quatre grilles : le chiffre du nom est la hauteur des capitales en pixels.",
    faces: [["J10", "1/fonts/jersey10-400.woff2"], ["J15", "1/fonts/jersey15-400.woff2"], ["J20", "1/fonts/jersey20-400.woff2"]],
    title: ["400 34px/1 J20", "none"], tag: ["400 54px/1 J15", "none"], hero: ["400 162px/0.86 J15", "none", 0], big: "400 34px/1 J20",
    spec: [["Héros épinglés", "400 68px/1 J20", "Jersey 20 · 68 px (2 px par pixel) · titres de page à 34"], ["Réglages · À vérifier", "400 54px/1 J15", "Jersey 15 · 54 px (2×) · étiquettes papier à 27 ou 54"], ["MODS POUR DEADLOCK", "400 37.333px/1 J10", "Jersey 10 · 37,33 px (2×) · descripteur, petits titres"]],
    eyebrow: null,
    app: { lockup: "1/logo/lockup-fr-dark.svg", h: 38, titleText: "Choisis un héros" },
    lockupH: { big: 114, small: 76, light: 76, hero: 76 },
    licence: "Jersey 10 / 15 / 20 (Sarah Cadigan-Fried, The Soft Type Project) · SIL OFL 1.1 · accents français complets",
  },
  2: {
    n: "02", name: "Borne",
    pitch: "Seul le nom passe en pixel : Silkscreen Gras sur deux lignes, comme le fronton d'une borne d'arcade. Les titres restent en Archivo large et noir, comme aujourd'hui. Silkscreen revient en petit, pour les surtitres et le numéro de version.",
    faces: [["SK", "2/fonts/silkscreen-400.woff2"], ["SKB", "2/fonts/silkscreen-700.woff2"]],
    title: ["900 30px/1 Archivo", "uppercase", "font-stretch:125%"], tag: ["900 30px/1 Archivo", "uppercase", "font-stretch:125%"], hero: ["900 84px/1 Archivo", "uppercase", 0, "font-stretch:125%"], big: "800 24px/1 Archivo",
    spec: [["CURSED APPLE", "700 40px/1 SKB", "Silkscreen Gras · 40 px (5 px par pixel) · le nom seulement"], ["Choisis un héros", "900 34px/1 Archivo;font-stretch:125%;text-transform:uppercase", "Archivo 900 large · titres inchangés"], ["MODS POUR DEADLOCK · VERSION 0.3.4 · ÇA MARCHE, À JOUR", "400 16px/1.3 SK", "Silkscreen · 16 px (2 px par pixel) · surtitres, version"]],
    eyebrow: "WINDOWS ET LINUX · V0.3.4",
    app: { name: true, h: 36, titleText: null },
    lockupH: { big: 132, small: 66, light: 99, hero: 99 },
    licence: "Silkscreen (Jason Kottke) · SIL OFL 1.1 · capitales seules, accents complets",
  },
  3: {
    n: "03", name: "Taillé",
    pitch: "Le nom est dessiné à la main sur la grille du symbole : fûts de 2 cases, coins coupés d'une case comme ses toits, et le l porte la flèche de la tour. Les titres passent en Handjet, étroit et en points, qui tient les longs mots français.",
    faces: [["HJ", "3/fonts/handjet-var.woff2"]],
    title: ["800 34px/1 HJ", "uppercase"], tag: ["800 51px/1 HJ", "uppercase"], hero: ["800 170px/0.84 HJ", "uppercase", 0], big: "800 34px/1 HJ",
    spec: [["Choisis un héros", "800 51px/1 HJ;text-transform:uppercase", "Handjet 800 · 51 px (3 px par point) · titres de page à 34"], ["Réglages · À vérifier · Ça marche", "800 34px/1 HJ", "Handjet 800 · 34 px (2 px par point) · étiquettes, sections"], ["Où est mon héros ? Déjà installé, épinglé.", "500 34px/1 HJ", "Handjet 500 · 34 px · jamais sous 34"]],
    eyebrow: null,
    app: { word: true, h: 34, titleText: "Choisis un héros" },
    lockupH: { big: 132, small: 88, light: 88, hero: 66 },
    licence: "Nom : dessin original (grid.py) · Handjet (Rosetta Type) · SIL OFL 1.1 · accents complets",
  },
};

for (const [n, p] of Object.entries(P)) {
  const face = p.faces.map(([fam, file]) => `@font-face{font-family:${fam};src:url(${file})}`).join("") +
    `@font-face{font-family:Archivo;src:url(${archivo}-wdth-normal.woff2);font-weight:100 900;font-stretch:62% 125%}` +
    `@font-face{font-family:Archivo;src:url(${archivo}-ext-wdth-normal.woff2);font-weight:100 900;font-stretch:62% 125%;unicode-range:U+0100-024F,U+1E00-1EFF}`;
  const btn = (label, i, kind = "pri", extra = "") => `<span class="b ${kind}" style="--a:${poses[i % 7]}deg;${extra}">${label}</span>`;
  const role = (r) => `font:${r[0]};text-transform:${r[1]};${r[3] || r[2] || ""}`.replace(/;0$/, "");
  const sideDesc = `<div style="font:800 11px/1 Archivo;font-stretch:104%;letter-spacing:.05em;color:${K.blue};margin-top:6px">MODS POUR DEADLOCK</div>`;
  // The app's sidebar head, redrawn at the app's real size (1 px of capture = 1 px here).
  const sidebar = p.app.lockup
    ? `<img src="${p.app.lockup}" style="position:absolute;left:18px;top:22px;height:${p.app.h}px">`
    : p.app.name
      ? `<div style="position:absolute;left:16px;top:14px;display:flex;gap:8px;align-items:center"><img src="../logo/symbol.svg" style="height:38px"><div><img src="2/logo/wordmark.svg" style="height:36px;display:block;filter:invert(93%) sepia(9%) saturate(500%) hue-rotate(330deg)">${sideDesc}</div></div>`
      : `<div style="position:absolute;left:18px;top:14px;display:flex;gap:10px;align-items:flex-end"><img src="../logo/symbol.svg" style="height:40px;margin-bottom:2px"><div><img src="3/logo/wordmark.svg" style="height:34px;display:block;filter:invert(93%) sepia(9%) saturate(500%) hue-rotate(330deg)">${sideDesc}</div></div>`;
  const appTitle = p.app.titleText ? `<div style="position:absolute;left:262px;top:36px;width:300px;height:44px;background:#110e0f"></div><div style="position:absolute;left:272px;top:${n == 1 ? 45 : 44}px;${role(p.title)};color:${K.cream};letter-spacing:${n == 3 ? ".02em" : "0"}">${p.app.titleText}</div>` : "";
  const tag = (text, i = 2, bg = K.cream, ink = K.ink, extra = "") => `<span class="tag" style="--a:${poses[i]}deg;--bg:${bg};color:${ink};${role(p.tag)};${extra}">${text}</span>`;
  const html = `<!doctype html><html lang="fr"><meta charset="utf-8"><base href="../"><title>Pixel ${p.n} · ${p.name}</title><style>${face}
*{box-sizing:border-box;margin:0}
body{width:1920px;height:1080px;background:#2a2622;font-family:Archivo;color:${K.cream};padding:28px;display:grid;gap:16px;
 grid-template-columns:600px 780px 1fr;grid-template-rows:84px 448px 448px;grid-template-areas:"head head head" "logo app type" "fav hero kit";overflow:hidden;-webkit-font-smoothing:antialiased}
.tile{position:relative;overflow:hidden;background:${K.coal}}
.cap{position:absolute;left:20px;bottom:14px;font:800 11px/1 Archivo;font-stretch:118%;letter-spacing:.1em;text-transform:uppercase;color:${K.mute}}
.head{grid-area:head;display:flex;align-items:center;gap:26px;padding:0 4px}
.head .num{font:800 56px/1 Archivo;font-stretch:125%;color:${K.brass}}
.head h1{font:900 40px/1 Archivo;font-stretch:125%;text-transform:uppercase;white-space:nowrap}
.head p{font:400 16px/1.4 Archivo;max-width:1080px;color:#d9cdb9;margin-left:auto}
.b{position:relative;isolation:isolate;display:inline-flex;align-items:center;gap:8px;padding:11px 18px;font:800 13px/1 Archivo;font-stretch:118%;letter-spacing:.08em;text-transform:uppercase;white-space:nowrap}
.b::before{content:"";position:absolute;inset:0;transform:rotate(var(--a));z-index:-1;background:var(--bg)}
.b.pri{--bg:${K.blue};color:${K.ink}} .b.sec{--bg:${K.smoke};color:${K.cream}} .b.flat::before{transform:none}
.b.chip{padding:7px 11px;font-size:11px;--bg:${K.ash};color:${K.cream}} .b.chip.on{--bg:${K.cream};color:${K.ink}}
.tag{position:relative;isolation:isolate;display:inline-block;padding:14px 24px 12px;white-space:nowrap}
.tag::before{content:"";position:absolute;inset:0;background:var(--bg);transform:rotate(var(--a));z-index:-1}
.sp{display:flex;flex-direction:column;gap:5px}.sp small{font:700 11px/1.3 Archivo;letter-spacing:.04em;color:${K.mute}}
</style><body>
<div class="head"><span class="num">${p.n}</span><h1>${p.name}</h1><p>${p.pitch}</p></div>

<section class="tile" style="grid-area:logo;display:flex;flex-direction:column;justify-content:center;gap:38px;padding:30px 36px 50px">
  <img src="${n}/logo/lockup-en-dark.svg" style="height:${p.lockupH.big}px;align-self:flex-start;max-width:528px;object-fit:contain;object-position:left">
  <img src="${n}/logo/lockup-fr-dark.svg" style="height:${p.lockupH.small}px;align-self:flex-start">
  <span class="cap">Logo · symbole et couleurs inchangés · tout en contours</span>
</section>

<section class="tile" style="grid-area:app;background:#110e0f url(../../public/shots/hero-app.webp) 0 0 / 1600px 900px no-repeat">
  <div style="position:absolute;left:0;top:0;width:234px;height:78px;background:#191715"></div>
  ${sidebar}${appTitle}
  <span class="cap" style="background:${K.coal};padding:6px 8px;left:10px;bottom:10px">Appli · capture à taille réelle, nom${p.app.titleText ? " et titre" : ""} remplacés</span>
</section>

<section class="tile" style="grid-area:type;padding:26px 26px 40px;display:flex;flex-direction:column;gap:18px">
  ${p.spec.map(([t, f, s]) => `<div class="sp"><span style="font:${f};color:${K.cream}">${t}</span><small>${s}</small></div>`).join("")}
  <div style="margin-top:2px">${tag("Tous mes mods", 2)}</div>
  <small style="margin-top:auto;font:600 11px/1.4 Archivo;color:${K.mute}">${p.licence}</small>
</section>

<section class="tile" style="grid-area:fav;background:${K.paper};display:flex;flex-direction:column;justify-content:center;gap:40px;padding:36px 36px 50px">
  <img src="${n}/logo/lockup-fr-light.svg" style="height:${p.lockupH.light}px;align-self:flex-start">
  <div style="display:flex;align-items:flex-end;gap:16px">
    ${n == 3
      ? `<img src="3/logo/pixel-32-dark.svg" width="64" style="image-rendering:pixelated"><img src="3/logo/pixel-32-dark.svg" width="32"><img src="3/logo/pixel-16-dark.svg" width="16"><img src="3/logo/pixel-16-light.svg" width="16" style="margin-left:10px;outline:1px solid #0002"><img src="3/logo/pixel-32-light.svg" width="32" style="outline:1px solid #0002"><span style="font:700 11px/1.35 Archivo;color:#5e5446;margin-left:14px;max-width:200px">Favicon redessiné sur la grille : 32 cases (à 64 et 32 px) et 16 cases. Le symbole vectoriel reste au-dessus de 48 px.</span>`
      : `<img src="${n}/logo/favicon.svg" width="64"><img src="${n}/logo/favicon.svg" width="32"><img src="${n}/logo/favicon.svg" width="16"><span style="font:700 11px/1.35 Archivo;color:#5e5446;margin-left:14px;max-width:230px">Favicon actuel, inchangé : le symbole n'est pas touché, sans fenêtres sous 48 px.</span>`}
  </div>
  <span class="cap" style="color:#5e5446">Sur papier · favicon 64 / 32 / 16</span>
</section>

<section class="tile" style="grid-area:hero">
  <div style="position:absolute;left:0;top:0;width:1560px;height:896px;transform:scale(.5);transform-origin:0 0">
    <div style="display:flex;align-items:center;gap:28px;padding:28px 60px;border-bottom:2px solid #ffffff14">
      <img src="${n}/logo/lockup-fr-dark.svg" style="height:${p.lockupH.hero}px">
      <span style="margin-left:10px;font:800 20px/1 Archivo;font-stretch:118%;letter-spacing:.06em;display:flex;gap:28px;color:#d9cdb9;white-space:nowrap"><span>FONCTIONS</span><span>INSTALLER</span><span>FAQ</span></span>
      <span style="margin-left:auto;display:flex;gap:14px">${btn("EN", 3, "chip", "font-size:22px;padding:14px 20px")}${btn("FR", 5, "chip on", "font-size:22px;padding:14px 20px")}${btn("Télécharger", 0, "pri", "font-size:24px;padding:18px 26px")}</span>
    </div>
    ${p.eyebrow ? `<div style="position:absolute;left:84px;top:224px;font:400 32px/1 SK;color:${K.blue}">${p.eyebrow}</div>` : ""}
    <div style="position:absolute;left:64px;top:${p.eyebrow ? 276 : 196}px;display:flex;flex-direction:column;align-items:flex-start;gap:${n == 2 ? 16 : 10}px">
      ${["Tes mods", "Deadlock, en", "moins de 40 Mo"].map((l, i) => `<span class="tag" style="--a:${[-1.4, 1.2, -1][i]}deg;--bg:${i == 2 ? K.blue : K.cream};color:${K.ink};font:${p.hero[0]};text-transform:${p.hero[1]};${p.hero[3] || ""};padding:${n == 2 ? "14px 36px 10px" : "18px 40px 8px"};margin-left:${[0, 56, 16][i]}px">${l}</span>`).join("")}
    </div>
    <div style="position:absolute;left:1140px;top:${p.eyebrow ? 250 : 220}px;width:380px;display:flex;flex-direction:column;align-items:flex-start;gap:28px">
      <p style="font:400 28px/1.42 Archivo;color:${K.cream}">Une appli native pour Windows et Linux, écrite en Rust. Pas de navigateur embarqué, 39 Mo de RAM.</p>
      ${btn("Pour Linux", 0, "pri", "font-size:24px;padding:20px 30px")}${btn("Pour Windows", 3, "sec", "font-size:24px;padding:20px 30px")}
      <p style="font:400 22px/1.3 Archivo;color:#d9cdb9">Choisi pour ton système. <u style="color:#6db3ee">Tous les fichiers</u></p>
    </div>
  </div>
  <span class="cap">Site · haut de page (réduit de moitié)</span>
</section>

<section class="tile" style="grid-area:kit;padding:28px 26px;display:flex;flex-direction:column;gap:20px">
  <div style="display:flex;gap:18px;align-items:center">${btn(`<span style="font-size:.8em">▶</span>&nbsp;Jouer`, 0, "pri", `font:${p.big};${n == 2 ? "font-stretch:118%;letter-spacing:.06em;" : n == 3 ? "letter-spacing:.04em;" : ""}padding:${n == 2 ? "16px 34px" : "12px 34px 10px"}`)}${btn("Sans mods", 3, "sec")}</div>
  <div style="display:flex;gap:16px;flex-wrap:wrap">${btn("Ajouter depuis mon PC", 2, "sec")}${btn("Utiliser", 5, "pri")}${btn("Survol : à plat", 4, "pri flat")}</div>
  <div style="display:flex;gap:10px;flex-wrap:wrap">${["Skins 9", "Audio 9", "Interface 9", "Tous 60", "Actifs 12", "À vérifier 0"].map((x, i) => btn(x, i + 1, i === 3 ? "chip on" : "chip")).join("")}</div>
  <div style="display:flex;gap:18px;align-items:center">
    <span style="position:relative;width:52px;height:24px;display:inline-block"><span style="position:absolute;inset:0;background:${K.blue};transform:rotate(-1.4deg)"></span><span style="position:absolute;right:5px;top:4px;width:16px;height:16px;background:${K.ink}"></span></span>
    <span style="position:relative;width:52px;height:24px;display:inline-block"><span style="position:absolute;inset:0;background:${K.smoke};transform:rotate(1.2deg)"></span><span style="position:absolute;left:5px;top:4px;width:16px;height:16px;background:${K.cream}"></span></span>
    ${p.eyebrow ? `<span style="font:400 16px/1 SK;color:${K.mute}">V0.3.4 · À JOUR</span>` : ""}
  </div>
  <span class="cap">Boutons · chaque contrôle a sa pente, à plat au survol${n == 2 ? "" : " · Jouer prend la face des titres"}</span>
</section>
</body></html>`;
  writeFileSync(join(here, n, "board.html"), html);
}
console.log("pixel boards written");
