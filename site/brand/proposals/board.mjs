// Writes proposals/N/board.html (a 1920x1080 brand board) for each proposal. Render it headless:
//   node site/brand/proposals/board.mjs   (after assets.py)
// then screenshot N/board.html at 1920x1080.
import { writeFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const poses = [-2, -1.4, -2.6, -1, -1.8, 1.2, -2.3];

const P = {
  1: {
    name: "Chantier", n: "01",
    mood: "L'atelier du quartier : caisse au pochoir, ruban jaune, béton brut. Rugueux dans la lettre, rangé dans la grille.",
    fonts: [["BSS", "big-shoulders-stencil-display-900", 900], ["BSD", "big-shoulders-display-800", 800], ["Barlow", "barlow-400", 400], ["Barlow", "barlow-700", 700], ["BarlowSC", "barlow-semi-condensed-700", 700]],
    display: "'BSS'", title: "'BSD'", text: "'Barlow'", label: "'BarlowSC'", titleCase: "uppercase", titleTrack: "0.02em", labelTrack: "0.12em",
    c: { ground: "#121110", panel: "#1c1a17", raised: "#2a2723", text: "#efe6d2", mute: "#a89f8c", accent: "#ffc82e", onAccent: "#121110", light: "#d9d2c3", ink: "#16130f", danger: "#ff7a4a", lightAccent: "#ffc82e" },
    swatches: [["Charbon", "#121110", "fond 55 %"], ["Établi", "#1c1a17", "panneaux 15 %"], ["Craie", "#efe6d2", "texte 12 %"], ["Ruban", "#ffc82e", "action + logo 10 %"], ["Béton", "#d9d2c3", "fond clair"], ["Rouille", "#ff7a4a", "cassé"]],
    pairs: [["#efe6d2", "#121110", "15.2"], ["#121110", "#ffc82e", "12.2"], ["#a89f8c", "#121110", "7.2"], ["#ff7a4a", "#1c1a17", "6.7"], ["#6a4f00", "#d9d2c3", "5.1"]],
    typeNote: ["Big Shoulders Stencil Display 900", "le nom, les titres héros", "Big Shoulders Display 800", "titres de page et de section", "Barlow 400 / 700 · Barlow Semi Condensed 700", "texte · boutons et étiquettes"],
    licences: "Big Shoulders (Patric King, XO Type) · Barlow (Jeremy Tribby) · SIL OFL 1.1",
    bg: { css: "background:#121110 url(app-background.png) repeat", note: "Tuile 256² opaque (grain + croix de repérage tous les 128 px) · Slint : Image, tiling repeat · ~0,25 Mo en RAM" },
    hero: { ground: "#121110", ink: "#efe6d2", lockup: "lockup-fr-dark.svg" },
    tag: { bg: "#d9d2c3", ink: "#16130f" },
  },
  2: {
    name: "Enseigne", n: "02",
    mood: "La façade de nuit : lettres de devanture, fenêtres allumées, bleu nuit. Franc, lisible de loin, un peu forain.",
    fonts: [["Bungee", "bungee-400", 400], ["Inst", "instrument-sans-400", 400], ["Inst", "instrument-sans-600", 600]],
    display: "'Bungee'", title: "'Bungee'", text: "'Inst'", label: "'Inst'", titleCase: "uppercase", titleTrack: "0.01em", labelTrack: "0.1em",
    c: { ground: "#0e121a", panel: "#171d28", raised: "#232b3a", text: "#f3ece0", mute: "#9aa3b5", accent: "#ff6b3d", onAccent: "#0e121a", light: "#f3ece0", ink: "#0e121a", danger: "#57d6b4", lightAccent: "#ff6b3d" },
    swatches: [["Nuit", "#0e121a", "fond 55 %"], ["Façade", "#171d28", "panneaux 15 %"], ["Néon froid", "#f3ece0", "texte 12 %"], ["Enseigne", "#ff6b3d", "action + logo 10 %"], ["Menthe", "#57d6b4", "actif, à jour"], ["Brique", "#a8341a", "orange sur clair"]],
    pairs: [["#f3ece0", "#0e121a", "16.0"], ["#0e121a", "#ff6b3d", "6.6"], ["#9aa3b5", "#0e121a", "7.4"], ["#57d6b4", "#171d28", "9.4"], ["#a8341a", "#f3ece0", "5.6"]],
    typeNote: ["Bungee 400", "le nom, les titres, les gros boutons", "Bungee 400 (capitales seules)", "titres de page, jamais sous 18 px", "Instrument Sans 400 / 600", "texte · étiquettes en capitales"],
    licences: "Bungee (David Jonathan Ross) · Instrument Sans (Instrument) · SIL OFL 1.1",
    bg: { css: "background:url(app-background-skyline.png) repeat-x left bottom / auto 110px, linear-gradient(180deg,#0e121a 40%,#151b29 100%)", note: "Dégradé Slint (2 arrêts) + bande skyline 1280×220 transparente en pied, tiling repeat-x · ~1,1 Mo" },
    hero: { ground: "#0e121a", ink: "#f3ece0", lockup: "lockup-fr-dark.svg", skyline: true },
    tag: { bg: "#f3ece0", ink: "#0e121a" },
  },
  3: {
    name: "Pomme", n: "03",
    mood: "La pomme d'abord : minuscules larges, rouge pomme et feuille, papier chaud. Plus pop, plus sympa, toujours net.",
    fonts: [["Unb", "unbounded-800", 800], ["Unb", "unbounded-600", 600], ["Fam", "familjen-grotesk-400", 400], ["Fam", "familjen-grotesk-500", 500], ["Fam", "familjen-grotesk-700", 700]],
    display: "'Unb'", title: "'Unb'", text: "'Fam'", label: "'Fam'", titleCase: "lowercase", titleTrack: "-0.02em", labelTrack: "0.06em",
    c: { ground: "#161112", panel: "#211a1a", raised: "#2e2424", text: "#f6efe3", mute: "#c9bba7", accent: "#ef4a3f", onAccent: "#161112", light: "#f2ebdd", ink: "#1a1414", danger: "#7fb35a", lightAccent: "#c42a22" },
    swatches: [["Papier", "#f2ebdd", "fond du site"], ["Encre", "#1a1414", "texte, fond appli"], ["Pomme", "#c42a22", "action sur papier"], ["Pomme vive", "#ef4a3f", "action sur sombre"], ["Feuille", "#376b2b", "actif sur papier"], ["Feuille vive", "#7fb35a", "actif sur sombre"]],
    pairs: [["#1a1414", "#f2ebdd", "15.3"], ["#f2ebdd", "#c42a22", "4.8"], ["#161112", "#ef4a3f", "5.1"], ["#376b2b", "#f2ebdd", "5.4"], ["#c9bba7", "#161112", "9.9"]],
    typeNote: ["Unbounded 800", "le nom, en minuscules", "Unbounded 600", "titres en minuscules", "Familjen Grotesk 400 / 500 / 700", "texte · étiquettes"],
    licences: "Unbounded (NaN, Google Fonts) · Familjen Grotesk (Familjen STHLM) · SIL OFL 1.1",
    bg: { css: "background:radial-gradient(120% 90% at 0% 0%,#3a1a19 0%,#161112 60%)", note: "Aucun fichier : un dégradé Slint (@radial-gradient, 2 arrêts) · 0 Mo" },
    hero: { ground: "#f2ebdd", ink: "#1a1414", lockup: "lockup-fr-light.svg", paper: true },
    tag: { bg: "#f2ebdd", ink: "#1a1414" },
  },
};
const sample = { 1: ["#191715", "#110e0f"], 2: ["#15181e", "#0d0f19"], 3: ["#1d1614", "#160d0e"] };

for (const [n, p] of Object.entries(P)) {
  const c = p.c;
  const face = p.fonts.map(([fam, file, w]) => `@font-face{font-family:${fam};src:url(fonts/${file}.ttf);font-weight:${w}}`).join("");
  const btn = (label, i, kind = "pri", extra = "") => `<span class="b ${kind}" style="--a:${poses[i % 7]}deg;${extra}">${label}</span>`;
  // The app capture (1600x900) with the new logo and titles laid over it.
  const app = (s) => `<div class="app" style="transform:scale(${s})">
    <img src="app-mockup.webp">
    <div style="position:absolute;left:0;top:0;width:234px;height:78px;background:${sample[n][0]}"></div>
    <img src="logo/lockup-fr-dark.svg" style="position:absolute;left:18px;top:20px;height:${n == 2 ? 50 : 40}px;max-width:200px">
    <div style="position:absolute;left:262px;top:34px;width:300px;height:46px;background:${sample[n][1]}"></div>
    <div class="t" style="position:absolute;left:272px;top:38px;font-size:${n == 3 ? 24 : 30}px">Choisis un héros</div>
    <div style="position:absolute;left:748px;top:82px;width:340px;height:82px;background:${sample[n][1]}"></div>
    <div class="tag" style="position:absolute;left:756px;top:92px">Tous mes mods</div>
  </div>`;
  const html = `<!doctype html><html lang="fr"><meta charset="utf-8"><title>Proposition ${p.n} · ${p.name}</title><style>${face}
*{box-sizing:border-box;margin:0}
body{width:1920px;height:1080px;background:#d8d3ca;font-family:${p.text};color:${c.text};padding:28px;display:grid;gap:16px;
 grid-template-columns:600px 780px 1fr;grid-template-rows:84px 448px 448px;grid-template-areas:"head head head" "logo app type" "pal hero kit";overflow:hidden}
.tile{position:relative;overflow:hidden;background:${c.ground}}
.cap{position:absolute;left:20px;bottom:14px;font:600 11px/1 ${p.label};letter-spacing:.14em;text-transform:uppercase;color:${c.mute}}
.head{grid-area:head;display:flex;align-items:center;gap:28px;color:#1b1816;padding:0 4px}
.head .num{font:800 64px/1 ${p.display};color:#1b1816}
.head h1{font:${n == 3 ? 800 : 400} 44px/1 ${p.display};letter-spacing:${p.titleTrack};text-transform:${p.titleCase}}
.head p{font:400 18px/1.35 ${p.text};max-width:820px;color:#3b352f;margin-left:auto}
.t{font-family:${p.title};font-weight:${n == 3 ? 600 : 800};text-transform:${p.titleCase};letter-spacing:${p.titleTrack};color:${c.text};line-height:1}
.tag{font:${n == 3 ? 600 : 800} 38px/1 ${p.title};text-transform:${p.titleCase};color:${p.tag.ink};padding:16px 26px;position:relative;isolation:isolate;letter-spacing:${p.titleTrack}}
.tag::before{content:"";position:absolute;inset:0;background:${p.tag.bg};transform:rotate(-2.6deg);z-index:-1}
.b{position:relative;isolation:isolate;display:inline-flex;align-items:center;gap:8px;padding:11px 18px;font:700 13px/1 ${p.label};letter-spacing:${p.labelTrack};text-transform:uppercase;white-space:nowrap}
.b::before{content:"";position:absolute;inset:0;transform:rotate(var(--a));z-index:-1;background:var(--bg)}
.b.pri{--bg:${c.accent};color:${c.onAccent}} .b.sec{--bg:${c.raised};color:${c.text}} .b.flat::before{transform:none}
.b.chip{padding:7px 11px;font-size:11px;--bg:${c.raised};color:${c.text}} .b.chip.on{--bg:${c.text};color:${c.ground}}
.b.big{font-size:22px;padding:16px 28px;${n == 2 ? `font-family:${p.display};font-weight:400` : ""}}
.app{position:absolute;left:0;top:0;width:1600px;height:900px;transform-origin:0 0}
.app>img:first-child{width:1600px;height:900px;display:block}
.sw{display:grid;grid-template-columns:repeat(3,1fr);gap:0;height:150px}
.sw div{padding:10px 12px;display:flex;flex-direction:column;justify-content:flex-end;font:600 11px/1.3 ${p.label};letter-spacing:.04em}
.sw b{font:700 14px/1.2 ${p.text}}
</style><body>
<div class="head"><span class="num">${p.n}</span><h1>${p.name}</h1><p>${p.mood}</p></div>

<section class="tile" style="grid-area:logo;display:flex;flex-direction:column;justify-content:center;padding:44px 40px 60px;gap:34px">
  <img src="logo/lockup-en-dark.svg" style="width:${n == 2 ? 360 : 500}px">
  <div style="display:flex;align-items:flex-end;gap:28px">
    <img src="logo/lockup-fr-dark.svg" style="height:${n == 2 ? 70 : 48}px">
  </div>
  <div style="display:flex;align-items:flex-end;gap:18px">
    <img src="logo/favicon.svg" width="64"><img src="logo/favicon.svg" width="32"><img src="logo/favicon.svg" width="16">
    <span style="width:64px;height:64px;background:${c.light};display:grid;place-items:center;margin-left:14px"><img src="logo/symbol-light.svg" style="height:48px"></span>
  </div>
  <span class="cap">Logo · symbole conservé · 64 / 32 / 16 px</span>
</section>

<section class="tile" style="grid-area:app;background:${sample[n][1]}">${app(780 / 1600)}<span class="cap" style="background:${c.ground};padding:6px 8px;left:12px;bottom:10px">Appli · Mes mods (capture recolorée)</span></section>

<section class="tile" style="grid-area:type;padding:26px 30px 16px;display:flex;flex-direction:column;gap:12px">
  <div style="display:flex;align-items:baseline;gap:16px"><span style="font:${n == 3 ? 800 : n == 1 ? 900 : 400} 104px/0.9 ${p.display};color:${c.accent}">Aa</span><span style="white-space:nowrap;font:${n == 3 ? 800 : n == 1 ? 900 : 400} ${n == 1 ? 34 : 24}px/1.05 ${p.display};text-transform:${n == 3 ? "lowercase" : "uppercase"};color:${c.text}">Héros<br>skins 60</span></div>
  <div class="t" style="font-size:30px">Tous mes mods</div>
  <div class="t" style="font-size:20px;color:${c.mute}">Profil · Partage · FPS</div>
  <p style="font:400 15px/1.45 ${p.text};color:${c.text}">Une appli native pour Windows et Linux, écrite en Rust. Fenêtre ouverte, elle tient dans 39 Mo de RAM.</p>
  <div style="font:700 11px/1 ${p.label};letter-spacing:${p.labelTrack};text-transform:uppercase;color:${c.accent}">Étiquette 11 · bouton 13 · texte 13–15</div>
  <div style="margin-top:auto;font:400 12px/1.5 ${p.text};color:${c.mute}">${p.typeNote.map((x, i) => (i % 2 ? `<span>${x}</span><br>` : `<b style="color:${c.text};font-weight:600">${x}</b> — `)).join("")}</div>
  <span style="font:600 10px/1.4 ${p.label};letter-spacing:.12em;text-transform:uppercase;color:${c.mute}">Type · ${p.licences}</span>
</section>

<section class="tile" style="grid-area:pal;background:${c.light};color:${c.ink};display:flex;flex-direction:column">
  <div style="flex:1;display:flex;align-items:center;justify-content:center;padding:20px 40px"><img src="logo/lockup-en-light.svg" style="width:${n == 2 ? 280 : 400}px"></div>
  <div class="sw">${p.swatches.map(([nm, hx, use]) => { const dark = !["#efe6d2", "#d9d2c3", "#f3ece0", "#f2ebdd", "#ffc82e", "#57d6b4", "#7fb35a", "#ff6b3d", "#ef4a3f"].includes(hx); return `<div style="background:${hx};color:${dark ? "#f3ece0" : "#16130f"};${hx === c.light ? "box-shadow:inset 0 0 0 1px #0002" : ""}"><b>${nm}</b>${hx} · ${use}</div>`; }).join("")}</div>
  <div style="display:flex;gap:6px;padding:10px 12px;background:${c.light};flex-wrap:wrap">${p.pairs.map(([fg, bg, r]) => `<span style="background:${bg};color:${fg};font:700 12px/1 ${p.text};padding:6px 8px">Aa ${r}:1</span>`).join("")}</div>
</section>

<section class="tile" style="grid-area:hero;background:${p.hero.ground}">
  <div style="position:absolute;left:0;top:0;width:1560px;height:896px;transform:scale(.5);transform-origin:0 0;color:${p.hero.ink};${p.hero.skyline ? "background:url(app-background-skyline.png) repeat-x left bottom / auto 200px, linear-gradient(180deg,#0e121a 40%,#151b29 100%)" : ""}">
    <div style="display:flex;align-items:center;gap:40px;padding:34px 60px">
      <img src="logo/${p.hero.lockup}" style="height:${n == 2 ? 70 : 50}px">
      <span style="margin-left:auto;font:600 19px/1 ${p.text};display:flex;gap:34px;opacity:.85"><span>Fonctions</span><span>Comment ça marche</span><span>Installer</span><span>FAQ</span></span>
      ${btn("FR", 5, "chip on", `font-size:14px;${p.hero.paper ? `--bg:${c.ink};color:${c.light}` : ""}`)}
    </div>
    <div style="position:absolute;left:60px;top:200px;width:660px">
      <h2 style="font:${n == 3 ? 800 : n == 1 ? 900 : 400} ${n == 2 ? 74 : n == 3 ? 66 : 104}px/${n == 1 ? 0.92 : 1.02} ${p.display};text-transform:${n == 3 ? "none" : "uppercase"};letter-spacing:${n == 3 ? "-0.03em" : "0"}">Tes mods<br>Deadlock, en<br><span style="white-space:nowrap;color:${p.hero.paper ? c.lightAccent : c.accent}">moins de 40&nbsp;Mo</span></h2>
      <p style="font:400 22px/1.45 ${p.text};margin:28px 0 34px;max-width:600px;opacity:.85">Une appli native pour Windows et Linux, écrite en Rust. Pas de navigateur embarqué. Gratuite, licence MIT, sans compte.</p>
      <div style="display:flex;gap:18px;align-items:center">${btn("Télécharger pour Windows", 0, "pri big", p.hero.paper ? `--bg:${c.lightAccent};color:${c.light}` : "")}${btn("Linux", 3, "sec big", p.hero.paper ? `--bg:${c.ink};color:${c.light}` : "")}</div>
      <p style="font:500 16px/1 ${p.text};margin-top:22px;opacity:.7">Choisi pour ton système.</p>
    </div>
    <div style="position:absolute;left:740px;top:200px;width:800px;height:450px;overflow:hidden;box-shadow:0 30px 60px #0006">${app(800 / 1600)}</div>
  </div>
  <span class="cap" style="${p.hero.paper ? `color:${c.ink}` : ""}">Site · haut de page</span>
</section>

<section class="tile" style="grid-area:kit;padding:28px 26px;display:flex;flex-direction:column;gap:18px">
  <div style="display:flex;gap:16px;flex-wrap:wrap;align-items:center">${btn("▶ Jouer", 0, "pri big")}${btn("Ajouter depuis mon PC", 3, "sec")}</div>
  <div style="display:flex;gap:10px;flex-wrap:wrap">${["Skins 9", "Audio 9", "Interface 9", "Confort 9", "Tous 60", "Actifs 12"].map((x, i) => btn(x, i + 1, i === 4 ? "chip on" : "chip")).join("")}</div>
  <div style="display:flex;gap:18px;align-items:center;font:600 12px/1 ${p.label};letter-spacing:.08em;text-transform:uppercase;color:${c.mute}">
    ${btn("Survol : à plat", 2, "pri flat")}
    <span style="position:relative;width:52px;height:24px;display:inline-block"><span style="position:absolute;inset:0;background:${c.accent};transform:rotate(-1.4deg)"></span><span style="position:absolute;right:5px;top:4px;width:16px;height:16px;background:${c.onAccent}"></span></span>
    <span style="position:relative;width:52px;height:24px;display:inline-block"><span style="position:absolute;inset:0;background:${c.raised};transform:rotate(1.2deg)"></span><span style="position:absolute;left:5px;top:4px;width:16px;height:16px;background:${c.text}"></span></span>
  </div>
  <div style="margin-top:auto;margin-bottom:26px;position:relative;height:200px;${p.bg.css};box-shadow:inset 0 0 0 1px #ffffff14">
    <span style="position:absolute;left:12px;top:10px;font:600 11px/1.35 ${p.label};letter-spacing:.04em;color:${c.mute};max-width:330px">Fond d'appli · ${p.bg.note}</span>
  </div>
  <span class="cap">Boutons · chaque contrôle a sa pente, à plat au survol</span>
</section>
</body></html>`;
  writeFileSync(join(here, n, "board.html"), html);
}
console.log("boards written");
