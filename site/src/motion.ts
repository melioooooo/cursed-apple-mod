// One source of truth for movement: <html data-motion="on|off">, set before paint by the head script
// (src/entry-server.tsx) from the visitor's remembered choice, else the system's "reduce motion".
const html = document.documentElement;
export const moving = () => html.dataset.motion === "on";
export const onMotion = (then: () => void) => addEventListener("motion", then);

export function startSwitches() {
  const system = matchMedia("(prefers-reduced-motion: reduce)");
  const switches = document.querySelectorAll("[data-motion-switch]");
  const set = (value: string) => {
    html.dataset.motion = value;
    for (const b of switches) b.setAttribute("aria-pressed", String(value === "on"));
    dispatchEvent(new Event("motion"));
  };
  set(html.dataset.motion!);
  for (const b of switches) {
    b.addEventListener("click", () => {
      const value = moving() ? "off" : "on";
      try { localStorage.setItem("motion", value); } catch { /* storage may be blocked */ }
      set(value);
    });
  }
  system.addEventListener("change", () => {
    try { if (localStorage.getItem("motion")) return; } catch { /* follow the system */ }
    set(system.matches ? "off" : "on");
  });
}
