// The social picture (1200x630), from the hero itself: public/brand/og.png
// The one kept is then brought down to 256 colours (Pillow, quantize): 450 KB to 184.
// Needs `npm run dev` and Playwright: PLAYWRIGHT=/folder/with/playwright [CHROME=/path] [URL=…] node scripts/og.mjs
import { createRequire } from "node:module";
const { chromium } = createRequire(`${process.env.PLAYWRIGHT ?? process.cwd()}/`)("playwright");
const browser = await chromium.launch({ headless: true, executablePath: process.env.CHROME });
const tab = await browser.newPage({ viewport: { width: 1200, height: 630 }, reducedMotion: "reduce", locale: "en-US" });
await tab.goto(process.env.URL ?? "http://localhost:5199/", { waitUntil: "networkidle" });
await tab.addStyleTag({ content: ".nav-links,.lang,.nav .btn,.dl,.hero-motion,.motion,.lift,.hero-foot{display:none!important}.nav{background:none!important}.hero-in{height:630px!important;padding:3rem 0 0!important;--bw:37rem!important;--foot:5%!important;--side:2.5rem!important}.wrap{width:calc(100% - 7rem)!important}h1{font-size:4.1rem!important}.lede{max-width:25rem!important}" });
await tab.evaluate(() => document.fonts.ready);
await tab.screenshot({ path: "public/brand/og.png" });
await browser.close();
