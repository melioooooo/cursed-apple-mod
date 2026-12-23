// Links inside the page: a trip one can feel, longer when it is further, dropped as soon as the visitor takes over.
// Our own because browsers drop smooth scrolling when the system's animations are off; here only the page's switch counts.
import { moving } from "./motion";

const HANDS = ["wheel", "touchstart", "pointerdown", "keydown"] as const;
const ease = (t: number) => (t < 0.5 ? 4 * t ** 3 : 1 - (2 - 2 * t) ** 3 / 2);
let frame = 0;

export const stop = () => {
  cancelAnimationFrame(frame);
  for (const h of HANDS) removeEventListener(h, stop, true);
};

/** Where the page stands once `el` is in its place (`scroll-margin-top` in the CSS). */
export function landing(el: Element) {
  const y = el.getBoundingClientRect().top + scrollY - parseFloat(getComputedStyle(el).scrollMarginTop);
  return Math.round(Math.min(Math.max(0, y), document.documentElement.scrollHeight - innerHeight));
}

export function travel(el: Element) {
  stop();
  const from = scrollY, to = landing(el), way = Math.abs(to - from);
  if (!moving() || way < 2) return scrollTo(0, to);
  const time = Math.min(2000, 900 + 110 * (way / innerHeight));
  let start = 0;
  const go = (now: number) => {
    start ||= now;
    const t = Math.min(1, (now - start) / time);
    scrollTo(0, from + (to - from) * ease(t));
    if (t < 1) frame = requestAnimationFrame(go);
    else { stop(); scrollTo(0, landing(el)); }
  };
  for (const h of HANDS) addEventListener(h, stop, { capture: true, passive: true });
  frame = requestAnimationFrame(go);
}

export function startTravel() {
  addEventListener("popstate", stop);
  document.addEventListener("click", (e) => {
    const a = (e.target as Element).closest<HTMLAnchorElement>('a[href^="#"]');
    if (!a || e.defaultPrevented || e.button || e.ctrlKey || e.metaKey || e.shiftKey || e.altKey) return;
    const to = document.getElementById(a.hash.slice(1));
    if (!to) return;
    e.preventDefault();
    if (location.hash !== a.hash) history.pushState(null, "", a.hash);
    if (!to.hasAttribute("tabindex")) to.tabIndex = -1;
    to.focus({ preventScroll: true });
    travel(to);
  });
}
