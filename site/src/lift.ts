// The lift, upright in the margin or lying along the bottom of a narrow window. Its stops are plain links (src/travel.ts takes them there); the cage is a slider: drag it, or use the arrows.
// The stops are evenly spread on the cable, so the cage's place is read between the two storeys the page stands between.
import { landing, stop, travel } from "./travel";

export function startLift() {
  const lift = document.querySelector<HTMLElement>("[data-lift]")!;
  const cage = lift.querySelector<HTMLElement>(".cage")!, links = [...lift.querySelectorAll<HTMLAnchorElement>("a")];
  const storeys = links.map((a) => document.getElementById(a.hash.slice(1))!);
  const last = storeys.length - 1;
  let stops: number[] = [], run = 0, here = -1, held = false, lying = false;

  /** Page to cable, 0 to `last`. */
  const place = (y: number) => {
    let i = 0;
    while (i < last - 1 && y >= stops[i + 1]) i++;
    return i + Math.min(1, Math.max(0, (y - stops[i]) / (stops[i + 1] - stops[i] || 1)));
  };
  const draw = () => {
    if (!run) return;
    const p = place(scrollY), now = Math.min(last, Math.floor(p + 0.4));
    const at = `${(p / last * run).toFixed(1)}px`;
    cage.style.transform = lying ? `translate3d(${at}, 0, 0)` : `translate3d(0, ${at}, 0)`;
    if (now === here) return;
    if (held) navigator.vibrate?.(8);
    here = now;
    links.forEach((a, i) => (i === now ? a.setAttribute("aria-current", "location") : a.removeAttribute("aria-current")));
    cage.setAttribute("aria-valuenow", String(now + 1));
    cage.setAttribute("aria-valuetext", links[now].textContent!);
  };
  const measure = () => {
    stops = storeys.map(landing);
    lying = lift.clientWidth > lift.clientHeight;
    run = lying ? lift.clientWidth - cage.offsetWidth : lift.clientHeight - cage.offsetHeight; // 0 when the lift is hidden
    cage.setAttribute("aria-orientation", lying ? "horizontal" : "vertical");
    here = -1;
    draw();
  };

  let grab = 0;
  cage.addEventListener("pointerdown", (e) => {
    if (e.button) return;
    stop();
    held = true;
    grab = lying ? e.clientX - cage.getBoundingClientRect().left : e.clientY - cage.getBoundingClientRect().top;
    cage.setPointerCapture(e.pointerId);
    lift.classList.add("held");
  });
  cage.addEventListener("pointermove", (e) => {
    if (!held) return;
    const box = lift.getBoundingClientRect(), at = lying ? e.clientX - box.left : e.clientY - box.top;
    const p = Math.min(1, Math.max(0, (at - grab) / run)) * last, i = Math.min(last - 1, Math.floor(p));
    scrollTo(0, stops[i] + (p - i) * (stops[i + 1] - stops[i]));
  });
  const drop = () => { held = false; lift.classList.remove("held"); };
  cage.addEventListener("pointerup", drop);
  cage.addEventListener("pointercancel", drop);
  cage.addEventListener("keydown", (e) => {
    const to = { ArrowDown: here + 1, ArrowRight: here + 1, ArrowUp: here - 1, ArrowLeft: here - 1, PageDown: here + 1, PageUp: here - 1, Home: 0, End: last }[e.key];
    if (to === undefined || e.ctrlKey || e.metaKey || e.altKey) return;
    e.preventDefault();
    travel(storeys[Math.min(last, Math.max(0, to))]);
  });

  addEventListener("scroll", draw, { passive: true });
  new ResizeObserver(measure).observe(document.body);
  addEventListener("resize", measure);
  addEventListener("motion", measure);
}
