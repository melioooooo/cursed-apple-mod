// Builds the three design proposals side by side: proposals/a/, proposals/b/, proposals/c/
// (each with its French page in fr/), then the default build again in dist/.
//   npm run build:proposals    then e.g.  npx vite preview --outDir proposals --port 5199
import { execSync } from "node:child_process";
import { cpSync, rmSync } from "node:fs";

rmSync("proposals", { recursive: true, force: true });
for (const v of ["a", "b", "c"]) {
  execSync("npm run build --silent", { stdio: "inherit", env: { ...process.env, SITE_VARIANT: v } });
  cpSync("dist", `proposals/${v}`, { recursive: true });
}
execSync("npm run build --silent", { stdio: "inherit", env: { ...process.env, SITE_VARIANT: "" } });
console.log("proposals/a, proposals/b, proposals/c built; dist/ holds the default");
