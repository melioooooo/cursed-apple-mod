import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// Relative base by default: the built folder works from any path or host.
// SITE_BASE=/some/path/ forces an absolute base instead.
const base = process.env.SITE_BASE ?? "./";
export default defineConfig({
  base,
  define: { __BASE__: JSON.stringify(base) },
  plugins: [react()],
  build: { target: "es2022", assetsInlineLimit: 0 },
});
