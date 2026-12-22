// Everything the page runs in the browser. The page itself is static HTML: it reads and downloads without this.
import { startLife } from "./life";
import { startSwitches } from "./motion";
import { startScene } from "./scene";

const sky = document.querySelector<HTMLElement>("[data-scene]");
if (sky) void startScene(sky, sky.dataset.scene!);

startSwitches();

// The door's lights and everything in src/life.ts only move while they are (nearly) on screen.
const live = new IntersectionObserver((all) => { for (const e of all) e.target.classList.toggle("live", e.isIntersecting); }, { rootMargin: "160px 0px" });
for (const el of document.querySelectorAll("[data-live]")) live.observe(el);
startLife();

// On a phone nobody installs: fold the install panels and the facts, one tap opens them.
if (matchMedia("(max-width: 599px)").matches) for (const d of document.querySelectorAll<HTMLDetailsElement>("[data-os-panel], .fold")) d.open = false;

for (const a of document.querySelectorAll<HTMLAnchorElement>("[data-lang]")) {
  a.addEventListener("click", () => { try { localStorage.setItem("lang", a.dataset.lang!); } catch { /* storage may be blocked */ } });
}

for (const b of document.querySelectorAll<HTMLButtonElement>("[data-copy]")) {
  const label = b.querySelector("span")!, idle = label.textContent, status = b.nextElementSibling!;
  let timer = 0;
  b.addEventListener("click", async () => {
    const code = document.getElementById(b.dataset.copy!)!;
    try {
      await navigator.clipboard.writeText(code.textContent!);
    } catch {
      // Clipboard blocked (plain http, permissions): select the commands so Ctrl+C works.
      getSelection()!.selectAllChildren(code);
      return;
    }
    label.textContent = status.textContent = b.dataset.done!;
    clearTimeout(timer);
    timer = window.setTimeout(() => { label.textContent = idle; status.textContent = ""; }, 2500);
  });
}
