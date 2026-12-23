// Everything the page runs in the browser. The page itself is static HTML: it reads and downloads without this.
import { startLife } from "./life";
import { startLift } from "./lift";
import { startSwitches } from "./motion";
import { startTravel } from "./travel";

startSwitches();

// The scenes only move (src/life.ts) while they are (nearly) on screen.
const live = new IntersectionObserver((all) => { for (const e of all) e.target.classList.toggle("live", e.isIntersecting); }, { rootMargin: "160px 0px" });
for (const el of document.querySelectorAll("[data-live]")) live.observe(el);
startLife();

// A title tag arrives askew and settles once it is well in the window.
const seen = new IntersectionObserver((all) => { for (const e of all) if (e.isIntersecting) { e.target.classList.add("in"); seen.unobserve(e.target); } }, { rootMargin: "0px 0px -12% 0px" });
for (const el of document.querySelectorAll(".tag")) seen.observe(el);

startLift();
startTravel();

// On a phone nobody installs: fold the install panels and the facts, one tap opens them.
if (matchMedia("(max-width: 599px)").matches) for (const d of document.querySelectorAll<HTMLDetailsElement>("[data-os-panel], .fold")) d.open = false;

for (const a of document.querySelectorAll<HTMLAnchorElement>("[data-lang]")) {
  a.addEventListener("click", () => { try { localStorage.setItem("lang", a.dataset.lang!); } catch { /* storage may be blocked */ } });
}

for (const b of document.querySelectorAll<HTMLButtonElement>("[data-share]")) {
  const label = b.querySelector("span")!, idle = label.textContent;
  b.addEventListener("click", async () => {
    const url = location.origin + location.pathname;
    if (navigator.share) return navigator.share({ title: document.title, url }).catch(() => {}); // closed without sending
    try { await navigator.clipboard.writeText(url); } catch { return; }
    label.textContent = b.dataset.share!;
    setTimeout(() => { label.textContent = idle; }, 2500);
  });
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
