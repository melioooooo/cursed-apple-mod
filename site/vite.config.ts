import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import { fileURLToPath } from "node:url";

// Relative base by default: the built folder works from any path or host.
// SITE_BASE=/some/path/ forces an absolute base instead.
const base = process.env.SITE_BASE ?? "./";
// Three design proposals share the markup; SITE_VARIANT picks one (styles-<v>.css).
// `npm run build` ships the default; `npm run build:proposals` builds all three.
const variant = process.env.SITE_VARIANT || "a";
if (!["a", "b", "c"].includes(variant)) throw new Error(`SITE_VARIANT must be a, b or c, not ${variant}`);
// Three font options on top of any variant; SITE_FONT picks one (fonts-<n>.css).
const font = process.env.SITE_FONT || "1";
if (!["1", "2", "3"].includes(font)) throw new Error(`SITE_FONT must be 1, 2 or 3, not ${font}`);
export default defineConfig({
  base,
  define: { __BASE__: JSON.stringify(base), __V__: JSON.stringify(variant) },
  resolve: { alias: { "@style": fileURLToPath(new URL(`./src/styles-${variant}.css`, import.meta.url)), "@font": fileURLToPath(new URL(`./src/fonts-${font}.css`, import.meta.url)) } },
  plugins: [react()],
  build: { target: "es2022", assetsInlineLimit: 0 },
});
