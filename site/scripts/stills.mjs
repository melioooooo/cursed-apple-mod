// Makes the still pictures from the running scene, so the still and the moving hero match pixel for pixel:
//   public/scene/{wide,tall}-still.webp  what shows before the canvas, without JS and with reduced motion
//   brand/app-background/4-night.png     the same night, dimmed, for the desktop app (see brand/README.md)
//   public/brand/og.png                  the social picture (1200x630)
// Run scripts/pack.py after it to shrink them.
// Needs `npm run dev` running and Playwright: PLAYWRIGHT=/path/to/a/folder/with/playwright node scripts/stills.mjs
import { createRequire } from "node:module";
import { writeFileSync } from "node:fs";
const { chromium } = createRequire(`${process.env.PLAYWRIGHT ?? process.cwd()}/`)("playwright");
const URL = process.env.URL ?? "http://localhost:5199/";

const browser = await chromium.launch({ headless: true });
const tab = await browser.newPage({ viewport: { width: 1200, height: 630 }, reducedMotion: "reduce", locale: "en-US" });
await tab.goto(URL, { waitUntil: "networkidle" });
const grab = (name, calm) => tab.evaluate(async ([name, calm]) => {
  const { painter, SCENES, REST } = await import("/src/scene.ts");
  const p = await painter(SCENES[name], "/");
  p.draw(0, REST, calm);
  if (calm) { // in the app's own coal and brass instead of the site's petrol
    const c = document.createElement("canvas"), g = c.getContext("2d");
    [c.width, c.height] = [p.canvas.width, p.canvas.height];
    g.drawImage(p.canvas, 0, 0);
    const im = g.getImageData(0, 0, c.width, c.height), d = im.data;
    const coal = { 7: [16, 14, 14], 10: [20, 18, 16], 15: [27, 24, 21], 24: [40, 34, 25] };
    for (let i = 0; i < d.length; i += 4) d.set(coal[d[i]], i);
    g.putImageData(im, 0, 0);
    return c.toDataURL("image/png").split(",")[1];
  }
  return p.canvas.toDataURL("image/png").split(",")[1];
}, [name, calm]);
for (const [name, calm, out] of [["wide", 0, "public/scene/wide-still.png"], ["tall", 0, "public/scene/tall-still.png"], ["wide", 1, "brand/app-background/4-night.png"]]) {
  writeFileSync(out, Buffer.from(await grab(name, calm), "base64"));
  console.log(out);
}
if (process.argv.includes("--og")) {
  await tab.reload({ waitUntil: "networkidle" });
  await tab.addStyleTag({ content: ".nav-links,.lang,.nav .btn,.dl,.hero-foot,.hero-motion,.motion{display:none!important}:root{--k:2!important}html{font-size:19px!important}.wrap{width:1080px!important}h1{font-size:4.2rem!important}.lede{max-width:22rem!important}.hero{height:630px!important;min-height:0!important;padding:0 0 1rem!important}" });
  await tab.evaluate(() => document.fonts.ready);
  await tab.screenshot({ path: "public/brand/og.png" });
  console.log("public/brand/og.png");
}
await browser.close();
