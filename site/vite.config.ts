import { defineConfig, type Plugin } from "vite";
import react from "@vitejs/plugin-react";

// `npm run dev` renders the page on the server like the build does (the browser never runs React).
const devPages: Plugin = {
  name: "dev-pages",
  apply: "serve",
  transformIndexHtml: {
    order: "pre",
    async handler(html, { server, originalUrl }) {
      if (!server) return html;
      const { page } = await server.ssrLoadModule("/src/entry-server.tsx");
      return page(html.replaceAll('"./', '"/'), originalUrl?.startsWith("/fr") ? "fr" : "en", { root: "/" });
    },
  },
};

// Minifiers leave strings alone: take the comments and spacing out of the hero's shader.
const shader: Plugin = {
  name: "shader",
  transform(code, id) {
    if (!id.endsWith("/src/scene.ts")) return;
    return code.replace(/(`#version [^\n]*\n)([^`]*)`/g, (_, version: string, body: string) =>
      `${version}${body.replace(/\/\/.*$/gm, "").replace(/\s*([-+*/=<>?:&|,;(){}[\]])\s*/g, "$1").replace(/\s+/g, " ")}\``);
  },
};

// Relative base by default: the built folder works from any path or host.
// SITE_BASE=/some/path/ forces an absolute base instead.
export default defineConfig(({ isPreview }) => ({
  base: process.env.SITE_BASE ?? "./",
  plugins: isPreview ? [] : [react(), shader, devPages],
  build: { target: "es2022", assetsInlineLimit: 0 },
}));
