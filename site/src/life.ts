// What moves in the scenes: depth with the scroll and the pointer, the camera moves between storeys, the last door.
// Nothing here is needed to read the page: with movement off (src/motion.ts) or without JS every scene is a still picture.
import { moving, onMotion } from "./motion";

const clamp = (v: number) => Math.min(1, Math.max(0, v));
const smooth = (v: number) => v * v * (3 - 2 * v);
const put = (el: HTMLElement, x: number, y: number, s = 1) => { el.style.transform = `translate3d(${x.toFixed(2)}px, ${y.toFixed(2)}px, 0) scale(${s.toFixed(5)})`; };

export function startLife() {
  const all = (q: string, from: ParentNode = document) => [...from.querySelectorAll<HTMLElement>(q)];
  const one = (q: string) => document.querySelector<HTMLElement>(q)!;
  const scenes = all("[data-live]").map((el) => {
    const box = el.closest<HTMLElement>(".place, .hero")!; // a sticky scene stands still: its storey is what scrolls
    return {
      el, box, turn: box.dataset.turn, cam: el.querySelector<HTMLElement>(".cam"), joint: box.querySelector<HTMLElement>("[data-joint]"),
      layers: all("[data-z]", el).map((n) => ({ n, z: +n.dataset.z!, d: +n.dataset.d! })),
      top: 0, pin: 0, away: 0, // on the page: its start, how long its camera move lasts, how far that of the next one is (0 to 1)
    };
  });
  type Scene = (typeof scenes)[number];
  const roof = scenes[1], machines = scenes.find((s) => s.turn === "fire")!, door = scenes.at(-1)!;
  const gate = one(".gate"), fire = one(".fire"), pane = one(".pane"), leaves = all(".leaf"), room = all("[data-in]"), roomIn = one(".room-in");

  let w = 0, h = 0, fireH = 0, end = 0, pinned = false; // pinned: the hero stays while the roofs rise
  /** An opening in a scene: its middle, and how much to grow it until the window is inside. */
  let hole = { x: 0, y: 0, s: 1 }, way = { x: 0, y: 0, s: 1 };
  const opening = (layer: HTMLElement, size: number, x: number, y: number, halfW: number, halfH: number) => {
    const k = layer.offsetWidth / size;
    return { x: layer.offsetLeft + x * k, y: layer.offsetTop + y * k, s: 1.06 * Math.max(w / 2 / (halfW * k), h / 2 / (halfH * k)) };
  };
  const measure = () => {
    w = roof.el.clientWidth; h = roof.el.offsetHeight; fireH = fire.offsetHeight; end = document.documentElement.scrollHeight - innerHeight;
    pinned = scenes[0].box.offsetHeight > scenes[0].el.offsetHeight + h / 2;
    for (const s of scenes) {
      s.top = s.box.getBoundingClientRect().top + scrollY;
      s.pin = (parseFloat(getComputedStyle(s.box).getPropertyValue("--T")) || 0) * h;
    }
    // the numbers of scripts/decor.py (`hole`) and scripts/matter.py (DOOR)
    hole = opening(roof.layers[0].n, 1496, 688, 259, 20, 23.5);
    way = opening(door.layers[0].n, 1920, 1344, 680, 180, 205);
    roof.cam!.style.transformOrigin = `${hole.x}px ${hole.y}px`;
    door.cam!.style.transformOrigin = `${way.x}px ${way.y}px`;
  };

  // The leaves have weight: they run after the scroll like on a spring, and stop on their frame.
  let angle = 0, speed = 0, aim = 0, reach = 0;
  const swing = (dt: number) => {
    speed += ((aim - angle) * 60 - speed * 11) * dt;
    angle += speed * dt;
    if (angle < 0) { angle = 0; speed *= -0.18; }
    const open = clamp(angle);
    leaves[0].style.transform = `rotateY(${(-angle * 80).toFixed(2)}deg)`;
    leaves[1].style.transform = `rotateY(${(angle * 80).toFixed(2)}deg)`;
    door.el.style.setProperty("--o", open.toFixed(3));
    room.forEach((n, i) => put(n, -x * (3 + i * 7), 0, 1.16 - open * (0.09 - i * 0.035)));
    return Math.abs(aim - angle) + Math.abs(speed) > 0.002;
  };

  const turns: Record<string, (p: number, s: Scene) => void> = {
    // Into the lit window: the roofs come at us, the room behind it grows more slowly.
    window(p, s) {
      const e = p ** 1.1, grown = 0.62 + 0.38 * e ** 1.5, off = 1 - e;
      put(roof.cam!, (w / 2 - hole.x) * e, (h / 2 - hole.y) * e, hole.s ** e);
      put(s.cam!, (hole.x - w / 2) * off, (hole.y - h / 2) * off, grown);
      pane.style.opacity = String(1 - clamp(p / 0.3));
      roof.el.style.visibility = p >= 1 ? "hidden" : "";
    },
    // The fire climbs over the hall and uncovers the machine room, which stands still behind its edge.
    fire(p, s) {
      const y = (1 - p) * (h + fireH);
      put(gate, 0, y);
      put(s.cam!, 0, -y);
      put(fire, 0, y);
    },
    // Back through a doorway: the machine room gets small in it, the leaves shut on it.
    door(p, s) {
      const e = 1 - (1 - p) ** 1.5, off = 1 - e;
      put(s.cam!, (w / 2 - way.x) * off, (h / 2 - way.y) * off, way.s ** off);
      const shut = p >= 0.97;
      if (p > 0) put(machines.cam!, (way.x - w / 2) * e, 0, 1 - 0.18 * e);
      roomIn.style.visibility = shut ? "" : "hidden";
      for (const l of leaves) l.style.visibility = p > 0.42 ? "" : "hidden";
      const opened = clamp((scrollY - s.top - s.pin) / Math.max(1, Math.min(end, s.top + s.box.offsetHeight - h) - s.top - s.pin));
      aim = p < 1 ? 1.15 * (1 - smooth(clamp((p - 0.45) / 0.42))) : Math.max(0, smooth(opened) * 0.88 + reach * 0.12 * opened);
    },
  };

  // The pointer is followed with a lag; the loop stops as soon as everything has settled.
  let x = 0, y = 0, toX = 0, toY = 0, frame = 0, last = 0;
  const draw = (now: number) => {
    frame = 0;
    if (!moving()) return;
    const dt = Math.min(0.032, (now - last) / 1000 || 0.016);
    last = now;
    x += (toX - x) * 0.09;
    y += (toY - y) * 0.09;
    let busy = Math.abs(toX - x) + Math.abs(toY - y) > 0.002;
    scenes.forEach((s, i) => { const next = scenes[i + 1]; s.away = next ? clamp((scrollY - next.top) / (next.pin || 1)) * +!!next.pin : 0; });
    for (const s of scenes) {
      const top = s.top - scrollY;
      // even far away: after a jump it must not keep the size it had
      if (s.joint && s !== roof) s.joint.style.transform = `translate3d(-50%, 0, 0) scale(${(1 + 0.22 * clamp((h - top) / (2 * h))).toFixed(4)})`;
      if (!s.el.classList.contains("live")) continue;
      const p = clamp((h - top) / (2 * h + s.pin)); // 0 as the storey comes in at the bottom, 1 a whole window after it has settled
      for (const { n, z, d } of s.layers) put(n, x * d * (1 - s.away), y * d * 0.6 * (1 - s.away), 1 + z * p);
      if (s.turn) turns[s.turn](clamp(-top / s.pin), s);
      else if (s.joint) put(s.cam!, 0, s === roof ? 0 : Math.max(0, top) * -0.4); // comes up more slowly than the joint before it
      else if (s === scenes[0] && pinned) s.layers.forEach(({ n, z, d }) => put(n, x * d, y * d * 0.6 - clamp(-top / h) * h * (z * 1.1 + 0.02), 1 + z * p));
      if (s === door && top < h) { if (swing(dt)) busy = true; }
    }
    if (busy) kick();
  };
  const kick = () => { frame ||= requestAnimationFrame(draw); };
  addEventListener("scroll", kick, { passive: true });
  if (matchMedia("(hover: hover) and (pointer: fine)").matches) {
    addEventListener("pointermove", (e) => { toX = (e.clientX / innerWidth) * 2 - 1; toY = (e.clientY / innerHeight) * 2 - 1; kick(); }, { passive: true });
  }
  for (const b of all(".words .btn")) {
    for (const on of ["pointerenter", "focus"]) b.addEventListener(on, () => { reach = 1; kick(); });
    for (const off of ["pointerleave", "blur"]) b.addEventListener(off, () => { reach = 0; kick(); });
  }

  const moved = [...all(".cam, .gate, .fire, .pane, .leaf, .room-in, [data-in], [data-joint], [data-z]"), ...scenes.map((s) => s.el)];
  onMotion(() => {
    measure();
    if (moving()) return kick();
    for (const n of moved) n.style.transform = n.style.visibility = n.style.opacity = "";
    door.el.style.removeProperty("--o");
  });
  new ResizeObserver(() => { measure(); kick(); }).observe(document.body);
  addEventListener("resize", () => { measure(); kick(); });
  // A scene that has just come near needs its first drawing even if nothing scrolls after it.
  const near = new IntersectionObserver(kick, { rootMargin: "160px 0px" });
  for (const { el } of scenes) near.observe(el);
}
