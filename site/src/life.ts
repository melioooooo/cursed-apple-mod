// What moves in the scenes: depth with the scroll and the pointer, lamps with loose wires, the train, the lift, the door.
// Nothing here is needed to read the page: with movement off (src/motion.ts) or without JS every scene is a still picture.
import { moving, onMotion } from "./motion";

const clamp = (v: number) => Math.min(1, Math.max(0, v));
const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));

export function startLife() {
  const all = (q: string, from: ParentNode = document) => [...from.querySelectorAll<HTMLElement>(q)];
  const scenes = all("[data-live]").map((el) => ({
    el,
    door: el.dataset.door !== undefined,
    box: el.closest<HTMLElement>("section, header, .place")!, // a sticky scene stands still: its storey is what scrolls
    train: el.querySelector<HTMLElement>("[data-train]"),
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
    const seen = scenes.filter((s) => s.el.classList.contains("live")).map((s) => ({ s, top: (s.door ? s.el : s.box).getBoundingClientRect().top, wide: s.train ? s.train.offsetWidth : 0, room: s.el.clientWidth }));
    lift.style.transform = `translate3d(0, ${(down * 100).toFixed(2)}%, 0)`;
    for (const { s, top, wide, room } of seen) {
      const p = clamp((vh - top) / (2 * vh)); // 0 as the storey comes in at the bottom, 1 a whole window after it has reached the top
      for (const { n, z, d } of s.layers) n.style.transform = `translate3d(${(x * d).toFixed(2)}px, ${(y * d * 0.6).toFixed(2)}px, 0) scale(${(1 + z * p).toFixed(4)})`;
      // The train comes in from the right as the earth clears, and has left before the posters arrive.
      if (s.train) s.train.style.transform = `translate3d(${(room - (room + wide) * clamp((vh * 0.1 - top) / (vh * 1.25))).toFixed(1)}px, 0, 0)`;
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

  // Lamps. data-spot is "" (as in the picture), "off" or "hot"; data-out marks one somebody has put out.
  const spots = all("[data-spot]");
  const busy = new WeakSet<HTMLElement>();
  const rest = (el: HTMLElement) => { el.dataset.spot = !moving() ? "" : el.dataset.out ? "off" : el.matches(":hover") ? "hot" : ""; };
  const flicker = async (el: HTMLElement) => {
    if (busy.has(el)) return;
    busy.add(el);
    for (const ms of [60, 90, 40, 130, 50]) {
      el.dataset.spot = el.dataset.spot === "off" ? "" : "off";
      await wait(ms + Math.random() * 60);
    }
    busy.delete(el);
    rest(el);
  };
  for (const el of spots) {
    el.addEventListener("pointerenter", () => { if (moving()) void flicker(el); });
    el.addEventListener("pointerleave", () => { if (!busy.has(el)) rest(el); });
    // A click puts it out, another lights it again.
    el.addEventListener("click", () => {
      if (el.dataset.out) delete el.dataset.out; else el.dataset.out = "1";
      if (!busy.has(el)) rest(el);
    });
  }
  // Now and then, one of those on screen has a bad contact.
  const loose = () => {
    const near = document.hidden || !moving() ? [] : spots.filter((el) => !el.dataset.out && el.closest(".live") && !el.matches(":hover"));
    if (near.length) void flicker(near[Math.floor(Math.random() * near.length)]);
    setTimeout(loose, 1400 + Math.random() * 2600);
  };
  setTimeout(loose, 1500);

  onMotion(() => {
    if (moving()) return kick();
    lift.style.transform = "";
    for (const { el, train, layers } of scenes) {
      for (const { n } of layers) n.style.transform = "";
      if (train) train.style.transform = "";
      el.style.removeProperty("--open");
    }
    for (const el of spots) { delete el.dataset.out; el.dataset.spot = ""; }
  });
  // A scene that has just come near needs its first drawing even if nothing scrolls after it.
  const near = new IntersectionObserver(kick, { rootMargin: "160px 0px" });
  for (const { el } of scenes) near.observe(el);
}
