// What moves in the scenes: depth with the scroll and the pointer, the lift, the door.
// Nothing here is needed to read the page: with movement off (src/motion.ts) or without JS every scene is a still picture.
import { moving, onMotion } from "./motion";

const clamp = (v: number) => Math.min(1, Math.max(0, v));

export function startLife() {
  const all = (q: string, from: ParentNode = document) => [...from.querySelectorAll<HTMLElement>(q)];
  const scenes = all("[data-live]").map((el) => ({
    el,
    door: el.dataset.door !== undefined,
    box: el.closest<HTMLElement>("section, header, .place")!, // a sticky scene stands still: its storey is what scrolls
    layers: all("[data-z]", el).map((n) => ({ n, z: +n.dataset.z!, d: +n.dataset.d! })),
  }));
  const lift = document.querySelector<HTMLElement>("[data-lift]")!;

  // Depth. The pointer is followed with a lag; the loop stops as soon as everything has settled.
  let x = 0, y = 0, toX = 0, toY = 0, frame = 0;
  const draw = () => {
    frame = 0;
    if (!moving()) return;
    x += (toX - x) * 0.09;
    y += (toY - y) * 0.09;
    const vh = innerHeight, down = clamp(scrollY / (document.documentElement.scrollHeight - vh));
    // Measure first, then write: no forced layout between two scenes.
    const seen = scenes.filter((s) => s.el.classList.contains("live")).map((s) => ({ s, top: (s.door ? s.el : s.box).getBoundingClientRect().top }));
    lift.style.transform = `translate3d(0, ${(down * 100).toFixed(2)}%, 0)`;
    for (const { s, top } of seen) {
      const p = clamp((vh - top) / (2 * vh)); // 0 as the storey comes in at the bottom, 1 a whole window after it has reached the top
      for (const { n, z, d } of s.layers) n.style.transform = `translate3d(${(x * d).toFixed(2)}px, ${(y * d * 0.6).toFixed(2)}px, 0) scale(${(1 + z * p).toFixed(4)})`;
      if (s.door) s.el.style.setProperty("--open", clamp((vh * 0.7 - top) / (vh * 0.55)).toFixed(3));
    }
    if (Math.abs(toX - x) + Math.abs(toY - y) > 0.002) kick();
  };
  const kick = () => { frame ||= requestAnimationFrame(draw); };
  addEventListener("scroll", kick, { passive: true });
  addEventListener("resize", kick);
  if (matchMedia("(hover: hover) and (pointer: fine)").matches) {
    addEventListener("pointermove", (e) => { toX = (e.clientX / innerWidth) * 2 - 1; toY = (e.clientY / innerHeight) * 2 - 1; kick(); }, { passive: true });
  }

  onMotion(() => {
    if (moving()) return kick();
    lift.style.transform = "";
    for (const { el, layers } of scenes) {
      for (const { n } of layers) n.style.transform = "";
      el.style.removeProperty("--open");
    }
  });
  // A scene that has just come near needs its first drawing even if nothing scrolls after it.
  const near = new IntersectionObserver(kick, { rootMargin: "160px 0px" });
  for (const { el } of scenes) near.observe(el);
}
