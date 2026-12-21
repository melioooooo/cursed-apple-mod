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
export default defineConfig({
  base,
  define: { __BASE__: JSON.stringify(base), __V__: JSON.stringify(variant) },
  resolve: { alias: { "@style": fileURLToPath(new URL(`./src/styles-${variant}.css`, import.meta.url)) } },
  plugins: [react()],
  build: { target: "es2022", assetsInlineLimit: 0 },
});
