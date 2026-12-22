// The small things that live in the scenes under the hero (drawn by scripts/sprites.py, placed by src/App.tsx).
// Each one is a generator: every yield is a tenth of a second, so all movement is stepped. A click or the pointer
// swaps in another generator. Only scenes marked .live move, hidden tabs rest, and with movement switched off
// (src/motion.ts) everything goes back to the still picture. Moves are whole art pixels: --dx to the right,
// --dy up, --f the frame, --d 1 to face left.
import { moving, onMotion } from "./motion";

type Act = Generator<undefined, void, unknown>;
interface Actor { el: Element; idle: () => Act; run: Act }

const rnd = (a: number, b: number) => a + Math.random() * (b - a);
const int = (a: number, b: number) => Math.floor(rnd(a, b + 1));
const pick = <T>(list: T[]) => list[int(0, list.length - 1)];
const all = (sel: string) => Array.from(document.querySelectorAll<HTMLElement>(sel));
const set = (el: HTMLElement, v: Record<string, number>) => { for (const k in v) el.style.setProperty(`--${k}`, String(v[k])); };
const flag = (el: Element, name: string, on: boolean) => el.toggleAttribute(`data-${name}`, on);
const show = (el: HTMLElement, on: boolean) => flag(el, "show", on);
function* wait(seconds: number): Act { for (let i = seconds * 10; i > 0; i--) yield; }
function* hold(ticks: number): Act { while (ticks-- > 0) yield; }
function* play(el: HTMLElement, frames: number[], ticks = 1): Act { for (const f of frames) { set(el, { f }); yield* hold(ticks); } }
const centre = (el: Element) => { const r = el.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2, r }; };
const artPx = (el: Element) => parseFloat(getComputedStyle(el).getPropertyValue("--k"));
/** Half the width of the scene an element lives in, in art pixels. */
const half = (el: HTMLElement) => Math.round(el.parentElement!.clientWidth / 2 / artPx(el));
const onScreen = (el: Element) => { const { x, y } = centre(el); return x > 0 && x < innerWidth && y > 0 && y < innerHeight; };

export function startLife() {
  let stop: (() => void) | undefined;
  const sync = () => { stop?.(); stop = moving() ? live() : undefined; };
  onMotion(sync);
  sync();
}

/** Brings everything to life; what it returns puts the still picture back. */
function live() {
  const ac = new AbortController(), signal = ac.signal;
  const before = all(".props .s, .flat").map((el) => [el, Array.from(el.attributes, (a) => [a.name, a.value])] as const);
  const actors: Actor[] = [];
  const mouse = { x: -1e4, y: -1e4 };

  /** Adds an actor; what it returns interrupts it with something else. */
  const actor = (el: Element, idle: () => Act) => {
    const a: Actor = { el, idle, run: idle() };
    actors.push(a);
    return (now: () => Act) => { a.run = now(); };
  };
  const tap = (el: Element, then: () => void) => el.addEventListener("click", then, { signal });
  const hover = (el: Element, then: () => void) => el.addEventListener("pointerenter", (e) => { if ((e as PointerEvent).pointerType === "mouse") then(); }, { signal });
  const watchers: (() => void)[] = []; // called when the mouse moves
  const dist = (el: Element) => { const c = centre(el); return Math.hypot(c.x - mouse.x, c.y - mouse.y) / c.r.width; };

  // Pigeons peck and shuffle; they hop when the pointer comes, and come too close and they are gone for a while.
  for (const el of all(".pigeon")) {
    let dx = 0, dy = 0, gone = false, wary = false;
    const react = actor(el, function* () {
      const r = Math.random();
      if (r < 0.55) yield* play(el, [1, 2, 1, 2, 1, 0], 2);
      else if (r < 0.7) set(el, { d: +(Math.random() < 0.5) });
      else if (Math.abs(dx) < 8) {
        const step = dx > 0 ? -1 : 1;
        set(el, { d: +(step < 0) });
        for (let i = 0; i < 6; i++) { set(el, { f: i % 2 ? 0 : 3, dx: (dx += i % 2 ? 0 : step) }); yield* hold(2); }
      }
      yield* wait(rnd(0.6, 3));
    });
    const flee = () => {
      if (gone) return;
      gone = true;
      const away = centre(el).x < mouse.x ? -1 : 1;
      react(function* () {
        set(el, { d: +(away < 0) });
        flag(el, "fly", true);
        const box = el.parentElement!.getBoundingClientRect();
        for (let i = 0; i < 90; i++) {
          set(el, { f: [4, 5, 6, 5][i % 4], dx: (dx += away * 4), dy: (dy += i < 3 ? 1 : 3) });
          yield;
          const { r } = centre(el);
          if (r.bottom < box.top || r.right < box.left || r.left > box.right) break;
        }
        show(el, false);
        yield* wait(rnd(4, 9));
        const side = Math.random() < 0.5 ? -1 : 1;
        dx = side * 116; dy = 87;
        set(el, { d: +(side > 0), dx, dy });
        show(el, true);
        for (let i = 0; dy > 0; i++) { set(el, { f: [4, 5, 6, 5][i % 4], dx: (dx -= side * 4), dy: (dy -= 3) }); yield; }
        set(el, { f: 0, dy: 0 });
        flag(el, "fly", false);
        gone = wary = false;
      });
    };
    show(el, true);
    tap(el, flee);
    watchers.push(() => {
      const d = dist(el);
      if (d < 1.4) flee();
      else if (d < 3.5 && !gone && !wary) {
        wary = true;
        react(function* () { set(el, { d: +(mouse.x < centre(el).x), f: 4 }); yield* play(el, [4, 5]); for (const y of [3, 5, 3, 0]) { set(el, { dy: y }); yield; } set(el, { f: 0 }); yield* wait(1); });
      } else if (d > 5) wary = false;
    });
  }

  // The cats blink and flick their tails, turn their head to the pointer, get up under it, swipe at it if it
  // stays, and do not like being clicked.
  const cats = all(".cat");
  for (const el of cats) {
    let over = false, side = 1;
    const sit = () => { flag(el, "up", false); set(el, { f: 0, d: 0, dx: 0 }); };
    function* idle(): Act {
      sit();
      for (let i = int(8, 25); i > 0; i--) {
        const c = centre(el), dx = mouse.x - c.x;
        const look = Math.abs(dx) > c.r.width * 1.2 && mouse.x > 0 ? (dx < 0 ? 5 : 6) : 0;
        set(el, { f: look, hx: look === 5 ? -2 : look === 6 ? 2 : 0 });
        yield;
      }
      set(el, { hx: 0 });
      if (Math.random() < 0.45) { flag(el, "shut", true); yield* hold(2); flag(el, "shut", false); }
      else yield* play(el, Math.random() < 0.3 ? [1, 2, 1, 0, 1, 2, 1, 0] : [1, 2, 2, 1, 0], 2);
    }
    const react = actor(el, idle);
    const pose = (f: number) => { flag(el, "up", true); flag(el, "shut", false); set(el, { f, d: +(side < 0), hx: 0 }); };
    hover(el, () => {
      over = true;
      react(function* () {
        side = mouse.x < centre(el).x ? -1 : 1;
        pose(7); yield* hold(8);
        pose(8); yield* hold(8);
        while (over) {
          side = mouse.x < centre(el).x ? -1 : 1;
          for (let i = 0; i < 2 && over; i++) { pose(9); yield* hold(2); pose(8); set(el, { dx: side }); yield; set(el, { dx: 0 }); yield; }
          pose(8);
          for (let i = 0; i < 10 && over; i++) { set(el, { dx: i % 2 }); yield* hold(2); } // purring
        }
        yield* idle();
      });
    });
    el.addEventListener("pointerleave", () => { over = false; }, { signal });
    tap(el, () => react(function* () {
      over = false;
      flag(el, "shut", false);
      flag(el, "up", true);
      set(el, { d: 0, dx: 0 });
      yield* play(el, [4, 3, 4, 3], 2);
      yield* wait(0.8);
      yield* play(el, [4], 3);
      yield* idle();
    }));
  }

  // Rats: on the platform, and along the gutter of the street.
  for (const el of all(".rat")) {
    let x = 0, going = false;
    const react = actor(el, function* () {
      yield* wait(rnd(0.5, 5));
      const side = Math.random() < 0.5 ? 1 : -1, end = half(el) + 20;
      x = side * end; going = true;
      set(el, { d: +(side > 0), dx: x });
      show(el, true);
      for (let i = 0, pause = int(12, 40); x * side > -end; i++) {
        if (i === pause) {
          for (let j = int(4, 12); j > 0; j--) { set(el, { f: j % 4 < 2 ? 2 : 3 }); yield* hold(2); }
          pause += int(20, 60);
        }
        set(el, { f: i % 2, dx: (x -= side * 3) });
        yield;
      }
      going = false;
      show(el, false);
    });
    const bolt = () => {
      if (!going) return;
      going = false;
      const away = centre(el).x < mouse.x ? -1 : 1;
      react(function* () {
        set(el, { d: +(away < 0), f: 2 });
        yield* hold(4);
        for (let i = 0; Math.abs(x) < half(el) + 20; i++) { set(el, { f: i % 2, dx: (x += away * 8) }); yield; }
        show(el, false);
      });
    };
    tap(el, bolt);
    watchers.push(() => { if (dist(el) < 2) bolt(); });
  }

  // Moths about the street lamps; a pointer nearby is a better lamp.
  for (const el of all(".moth")) {
    let x = int(-10, 10), y = int(-8, 8), i = 0;
    actor(el, function* () {
      const c = centre(el), k = artPx(el), near = Math.hypot(mouse.x - c.x, mouse.y - c.y) < 70 * k;
      const tx = near ? x + (mouse.x - c.x) / k : 0, ty = near ? y - (mouse.y - c.y) / k : 0;
      x += int(-3, 3) + Math.sign(Math.round(tx - x)) * (near ? 2 : +(Math.random() < 0.3));
      y += int(-2, 2) + Math.sign(Math.round(ty - y)) * (near ? 2 : +(Math.random() < 0.2));
      set(el, { f: ++i % 2, dx: x, dy: y });
      yield;
    });
  }

  // Lamps: a click switches them, the pointer makes them stutter, and now and then one does on its own.
  for (const el of all("[data-lamp]")) {
    let off = false;
    const hits = all(`[data-switch="${el.dataset.lamp}"]`);
    const put = (dark: boolean) => flag(el, "off", dark);
    function* stutter(): Act { for (const [dark, ticks] of [[1, 2], [0, 4], [1, 3], [0, 1]]) { if (off) return; put(!!dark); yield* hold(ticks); } }
    const react = actor(el, function* () { yield* wait(rnd(4, 14)); yield* stutter(); });
    for (const h of hits) {
      tap(h, () => { off = !off; put(off); react(function* () {}); });
      hover(h, () => react(stutter));
    }
  }

  // Windows next door and in the far city go on and off; somebody walks past a lit one.
  const wins = all(".win");
  const isLit = (w: HTMLElement) => (w.dataset.on ?? w.dataset.lit) === "1";
  const flipWin = (w: HTMLElement) => { w.dataset.on = isLit(w) ? "0" : "1"; };
  for (const w of wins) tap(w, () => flipWin(w));
  if (wins.length) {
    const facade = wins[0].parentElement!;
    actor(facade, function* () {
      yield* wait(rnd(0.8, 3));
      const seen = wins.filter((w) => onScreen(w) && !w.querySelector("[data-show]"));
      if (seen.length) flipWin(pick(seen));
    });
    actor(facade, function* () {
      yield* wait(rnd(1.5, 6));
      const lit = wins.filter((w) => onScreen(w) && isLit(w));
      if (!lit.length) return;
      const man = pick(lit).firstElementChild as HTMLElement;
      const dir = Math.random() < 0.5 ? 1 : -1, stop = Math.random() < 0.4 ? int(-2, 6) : 99;
      show(man, true);
      for (let x = dir > 0 ? -18 : 26, i = 0; x >= -18 && x <= 26; x += dir, i++) {
        set(man, { dx: x, f: (i >> 2) % 2 });
        yield* hold(2);
        if (x === stop) yield* wait(rnd(1, 3));
      }
      show(man, false);
    });
  }
  for (const layer of all(".props")) {
    const lights = Array.from(layer.querySelectorAll(".light"));
    if (lights.length) actor(layer, function* () {
      yield* wait(rnd(0.4, 1.4));
      const seen = lights.filter(onScreen);
      if (seen.length) pick(seen).toggleAttribute("data-out");
    });
  }

  // The rooms on the facade do their little thing on their own too (CSS does it under the pointer).
  const rooms = all(".flat");
  if (rooms.length) actor(rooms[0], function* () {
    yield* wait(rnd(1, 3.5));
    const room = pick(rooms);
    room.classList.add("play");
    yield* wait(1.6);
    room.classList.remove("play");
  });

  // Somebody walks along the street, behind the shop.
  for (const el of all(".walker")) {
    actor(el, function* () {
      yield* wait(rnd(1, 6));
      const side = Math.random() < 0.5 ? 1 : -1, end = half(el) + 16;
      set(el, { d: +(side > 0) });
      show(el, true);
      for (let x = side * end, i = 0; x * side > -end; x -= side * 2, i++) { set(el, { dx: x, f: i % 4 }); yield* hold(2); }
      show(el, false);
    });
  }

  // Behind the counter at the door, a wave.
  for (const el of all(".wave")) {
    function* hello(): Act { show(el, true); yield* play(el, [0, 1, 0, 1, 0, 1, 0], 2); show(el, false); }
    const react = actor(el, function* () { yield* wait(rnd(4, 9)); yield* hello(); });
    for (const d of all(".doorway")) { hover(d, () => react(hello)); tap(d, () => react(hello)); }
  }

  // The machine room: needles that tremble, wheels that turn, steam.
  const needleEls = all(".needle");
  const needles = needleEls.map((el) => {
    let base = Number(el.style.getPropertyValue("--f"));
    return actor(el, function* () {
      if (Math.random() < 0.02) base = Math.max(3, Math.min(11, base + (Math.random() < 0.5 ? -1 : 1)));
      set(el, { f: base + (Math.random() < 0.18 ? int(-1, 1) : 0) });
      yield* hold(2);
    });
  });
  const jump = (i: number) => {
    const el = needleEls[i], base = Number(el.style.getPropertyValue("--f"));
    needles[i](function* () { yield* wait(i * 0.2); yield* play(el, [10, 12, 12, 11, 12, 11, 12, 10, 8, base - 2, base + 1, base], 2); });
  };
  needleEls.forEach((el, i) => { hover(el, () => jump(i)); tap(el, () => jump(i)); });
  const puffs = all(".puff").map((el) => {
    function* blow(): Act {
      show(el, true);
      for (let f = 0; f < 6; f++) { set(el, { f, dy: f * 2 }); yield* hold(2); }
      show(el, false);
    }
    const react = actor(el, function* () { yield* wait(rnd(2, 8)); yield* blow(); });
    return () => react(blow);
  });
  for (const el of all(".wheel")) {
    let f = 0;
    const turn = () => set(el, { f: (f = (f + 1) % 4) });
    const react = actor(el, function* () { yield* wait(rnd(4, 14)); turn(); });
    tap(el, () => {
      needleEls.forEach((_, i) => jump(i));
      puffs[Number(el.dataset.puff)]?.();
      react(function* () { for (let i = 0; i < 14; i++) { turn(); yield* hold(i > 9 ? 2 : 1); } });
    });
    hover(el, () => {
      jump(int(0, 2));
      react(function* () { for (let i = 0; i < 3; i++) { turn(); yield* hold(2); } });
    });
  }

  // Under the street a worm looks out of the buried core; water the core and it sprouts.
  for (const el of all(".core")) {
    let busy = false;
    const worm = [1, 2, 3, 3, 3, 3, 2, 3, 3, 1, 0];
    const react = actor(el, function* () { yield* wait(rnd(1.5, 5)); yield* play(el, worm, 3); });
    hover(el, () => { if (!busy) react(() => play(el, worm, 2)); });
    tap(el, () => {
      if (busy) return;
      busy = true;
      react(function* () {
        yield* play(el, [4, 5, 6, 7, 8], 4);
        yield* wait(7);
        yield* play(el, [7, 6, 5, 4, 0], 2);
        busy = false;
      });
    });
  }

  // Drips off the vaults.
  for (const el of all(".drip")) {
    const fall = Number(el.dataset.fall);
    actor(el, function* () {
      yield* wait(rnd(0.5, 3));
      set(el, { f: 0, dy: 0, dx: pick([-176, -132, -58, 66, 128, 204]) });
      show(el, true);
      for (let y = 0, v = 1; y > -fall; v++) { set(el, { dy: (y = Math.max(-fall, y - v)) }); yield; }
      yield* play(el, [1, 2], 2);
      show(el, false);
    });
  }

  addEventListener("pointermove", (e) => {
    if (e.pointerType !== "mouse") return;
    mouse.x = e.clientX; mouse.y = e.clientY;
    for (const watch of watchers) watch();
    for (const el of cats) {
      const c = centre(el), dead = c.r.width; // eyes go one art pixel towards the pointer
      set(el, { ex: Math.abs(mouse.x - c.x) < dead / 2 ? 0 : Math.sign(mouse.x - c.x), ey: Math.abs(mouse.y - c.y) < dead ? 0 : Math.sign(mouse.y - c.y) });
    }
  }, { passive: true, signal });

  // The train comes and goes with the scroll: down brings it in and out the other side, up runs it back.
  // Layout is only read when the page changes size; scrolling uses scrollY alone.
  const train = document.querySelector<HTMLElement>(".train");
  if (train) {
    const tunnel = train.parentElement!;
    let middle = 0, range = 1, reach = 0, at = 0, to = 0, raf = 0;
    const aim = () => {
      const u = Math.max(-1, Math.min(1, (middle - scrollY) / range));
      to = -reach * u * (0.3 + 0.7 * u * u); // lingers at the platform, hurries at both ends
    };
    // settles towards where the scroll left it, in whole art pixels
    const roll = () => {
      at += (to - at) * 0.16;
      if (Math.abs(to - at) < 0.5) at = to;
      const x = Math.round(at);
      set(train, { tx: x, f: ((Math.round(x / 3) % 4) + 4) % 4 });
      raf = at === to ? 0 : requestAnimationFrame(roll);
    };
    const move = () => { aim(); raf ||= requestAnimationFrame(roll); };
    const measure = () => {
      const r = tunnel.getBoundingClientRect();
      middle = r.top + scrollY + r.height / 2 - innerHeight / 2;
      range = (innerHeight + r.height) / 2;
      reach = 600 + half(train);
      aim(); at = to; roll();
    };
    const resized = new ResizeObserver(measure);
    resized.observe(document.body);
    addEventListener("resize", measure, { signal });
    addEventListener("scroll", move, { passive: true, signal });
    signal.addEventListener("abort", () => { resized.disconnect(); cancelAnimationFrame(raf); train.removeAttribute("style"); });
  }

  const timer = setInterval(() => {
    if (document.hidden) return;
    for (const a of actors) if (a.el.closest(".live") && a.run.next().done) a.run = a.idle();
  }, 100);

  return () => {
    ac.abort();
    clearInterval(timer);
    for (const [el, attributes] of before) {
      for (const name of el.getAttributeNames()) el.removeAttribute(name);
      for (const [name, value] of attributes) el.setAttribute(name, value);
    }
  };
}
