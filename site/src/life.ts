// The small things that live in the scenes under the hero (drawn by scripts/sprites.py, placed by src/App.tsx).
// Each one is a generator: every yield is a tenth of a second, so all movement is stepped. A click or the pointer
// swaps in another generator. Only scenes marked .live move, hidden tabs rest, reduced motion gets none of it.
// Moves are whole art pixels: --dx to the right, --dy up, --f the frame, --d 1 to face left.

type Act = Generator<undefined, void, unknown>;
interface Actor { el: HTMLElement; idle: () => Act; run: Act }

const rnd = (a: number, b: number) => a + Math.random() * (b - a);
const int = (a: number, b: number) => Math.floor(rnd(a, b + 1));
const all = (sel: string) => Array.from(document.querySelectorAll<HTMLElement>(sel));
const set = (el: HTMLElement, v: Record<string, number>) => { for (const k in v) el.style.setProperty(`--${k}`, String(v[k])); };
const show = (el: HTMLElement, on: boolean) => el.toggleAttribute("data-show", on);
function* wait(seconds: number): Act { for (let i = seconds * 10; i > 0; i--) yield; }
function* play(el: HTMLElement, frames: number[], ticks = 1): Act { for (const f of frames) { set(el, { f }); for (let i = 0; i < ticks; i++) yield; } }

export function startLife() {
  const still = matchMedia("(prefers-reduced-motion: reduce)");
  const actors: Actor[] = [];
  const mouse = { x: -1e4, y: -1e4 };
  const alive = () => !still.matches;

  /** Adds an actor; what it returns interrupts it with something else. */
  const actor = (el: HTMLElement, idle: () => Act) => {
    const a: Actor = { el, idle, run: idle() };
    actors.push(a);
    return (now: () => Act) => { if (alive()) a.run = now(); };
  };
  const tap = (el: HTMLElement, then: () => void) => el.addEventListener("click", () => { if (alive()) then(); });
  const centre = (el: Element) => { const r = el.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2, r }; };
  const half = (el: HTMLElement) => Math.round(el.parentElement!.clientWidth / 2 / parseFloat(getComputedStyle(el).getPropertyValue("--k")));

  // Pigeons peck and shuffle; come too close and they are gone for a while.
  const shy: { el: HTMLElement; flee: () => void }[] = [];
  for (const el of all(".pigeon")) {
    let dx = 0, dy = 0, gone = false;
    const react = actor(el, function* () {
      const r = Math.random();
      if (r < 0.55) yield* play(el, [1, 2, 1, 2, 1, 0], 2);
      else if (r < 0.7) set(el, { d: +(Math.random() < 0.5) });
      else if (r < 0.85 && Math.abs(dx) < 8) {
        const step = dx > 0 ? -1 : 1;
        set(el, { d: +(step < 0) });
        for (let i = 0; i < 6; i++) { set(el, { f: i % 2 ? 0 : 3, dx: (dx += i % 2 ? 0 : step) }); yield; yield; }
      }
      yield* wait(rnd(0.6, 4));
    });
    const flee = () => {
      if (gone) return;
      gone = true;
      const away = centre(el).x < mouse.x ? -1 : 1;
      react(function* () {
        set(el, { d: +(away < 0) });
        el.toggleAttribute("data-fly", true);
        const box = el.parentElement!.getBoundingClientRect();
        for (let i = 0; i < 90; i++) {
          set(el, { f: [4, 5, 6, 5][i % 4], dx: (dx += away * 4), dy: (dy += i < 3 ? 1 : 3) });
          yield;
          const { r } = centre(el);
          if (r.bottom < box.top || r.right < box.left || r.left > box.right) break;
        }
        show(el, false);
        yield* wait(rnd(7, 16));
        const side = Math.random() < 0.5 ? -1 : 1;
        dx = side * 116; dy = 87;
        set(el, { d: +(side > 0), dx, dy });
        show(el, true);
        for (let i = 0; dy > 0; i++) { set(el, { f: [4, 5, 6, 5][i % 4], dx: (dx -= side * 4), dy: (dy -= 3) }); yield; }
        set(el, { f: 0 });
        el.toggleAttribute("data-fly", false);
        gone = false;
      });
    };
    show(el, true);
    tap(el, flee);
    shy.push({ el, flee });
  }

  // The cats blink, flick their tails, watch the pointer and do not like being touched.
  const cats = all(".cat");
  for (const el of cats) {
    const react = actor(el, function* () {
      yield* wait(rnd(1.5, 6));
      if (Math.random() < 0.55) {
        el.toggleAttribute("data-shut", true); yield; yield; el.toggleAttribute("data-shut", false);
      } else yield* play(el, Math.random() < 0.3 ? [1, 2, 1, 0, 1, 2, 1, 0] : [1, 2, 2, 1, 0], 2);
    });
    tap(el, () => react(function* () {
      el.toggleAttribute("data-shut", false);
      el.toggleAttribute("data-arch", true);
      yield* play(el, [4, 3, 4, 3], 2);
      yield* wait(0.8);
      yield* play(el, [4], 3);
      el.toggleAttribute("data-arch", false);
      set(el, { f: 0 });
    }));
  }

  // A rat on the platform, when nobody is looking.
  for (const el of all(".rat")) {
    let x = 0, going = false;
    const react = actor(el, function* rest() {
      yield* wait(rnd(2, 12));
      const side = Math.random() < 0.5 ? 1 : -1, end = half(el) + 20;
      x = side * end; going = true;
      set(el, { d: +(side > 0), dx: x });
      show(el, true);
      for (let i = 0, pause = int(12, 40); x * side > -end; i++) {
        if (i === pause) {
          for (let j = int(4, 12); j > 0; j--) { set(el, { f: j % 4 < 2 ? 2 : 3 }); yield; yield; }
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
        set(el, { d: +(away < 0) });
        for (let i = 0; Math.abs(x) < half(el) + 20; i++) { set(el, { f: i % 2, dx: (x += away * 8) }); yield; }
        show(el, false);
      });
    };
    tap(el, bolt);
    shy.push({ el, flee: bolt });
  }

  // Moths about the street lamps.
  for (const el of all(".moth")) {
    let x = int(-10, 10), y = int(-8, 8), i = 0;
    actor(el, function* () {
      x = Math.max(-15, Math.min(15, x + int(-3, 3) - Math.sign(x) * +(Math.random() < 0.3)));
      y = Math.max(-12, Math.min(12, y + int(-2, 2)));
      set(el, { f: ++i % 2, dx: x, dy: y });
      yield;
    });
  }

  // Lamps: a tap switches them, and now and then one fails for a moment.
  for (const el of all("[data-lamp]")) {
    let off = false;
    const hits = all(`[data-switch="${el.dataset.lamp}"]`);
    const put = (dark: boolean) => el.toggleAttribute("data-off", dark);
    const react = actor(el, function* () {
      yield* wait(rnd(9, 30));
      for (const [dark, ticks] of [[1, 2], [0, 4], [1, 3], [0, 1]]) { if (off) return; put(!!dark); for (let i = 0; i < ticks; i++) yield; }
    });
    for (const h of hits) tap(h, () => { off = !off; put(off); react(function* () {}); });
  }

  // Windows next door: a tap switches them, sometimes somebody walks past.
  const wins = all(".win");
  const isLit = (w: HTMLElement) => (w.dataset.on ?? w.dataset.lit) === "1";
  const flipWin = (w: HTMLElement) => { w.dataset.on = isLit(w) ? "0" : "1"; };
  for (const w of wins) tap(w, () => flipWin(w));
  if (wins.length) actor(wins[0].parentElement!, function* () {
    yield* wait(rnd(5, 18));
    const seen = wins.filter((w) => { const { x } = centre(w); return x > 0 && x < innerWidth; });
    const lit = seen.filter(isLit);
    if (!lit.length || Math.random() < 0.25) { if (seen.length) flipWin(seen[int(0, seen.length - 1)]); return; }
    const man = lit[int(0, lit.length - 1)].firstElementChild as HTMLElement;
    const dir = Math.random() < 0.5 ? 1 : -1, stop = Math.random() < 0.4 ? int(-2, 6) : 99;
    show(man, true);
    for (let x = dir > 0 ? -18 : 26, i = 0; x >= -18 && x <= 26; x += dir, i++) {
      set(man, { dx: x, f: (i >> 2) % 2 });
      yield; yield;
      if (x === stop) yield* wait(rnd(1, 3));
    }
    show(man, false);
  });

  // The machine room: needles that tremble, wheels that turn, steam.
  const needleEls = all(".needle");
  const needles = needleEls.map((el) => {
    let base = Number(el.style.getPropertyValue("--f"));
    return actor(el, function* () {
      if (Math.random() < 0.02) base = Math.max(3, Math.min(11, base + (Math.random() < 0.5 ? -1 : 1)));
      set(el, { f: base + (Math.random() < 0.18 ? int(-1, 1) : 0) });
      yield; yield;
    });
  });
  const surge = () => needles.forEach((react, i) => {
    const el = needleEls[i], base = Number(el.style.getPropertyValue("--f"));
    react(function* () { yield* wait(i * 0.2); yield* play(el, [10, 12, 12, 11, 12, 11, 12, 10, 8, base - 2, base + 1, base], 2); });
  });
  const puffs = all(".puff").map((el) => {
    function* blow(): Act {
      show(el, true);
      for (let f = 0; f < 6; f++) { set(el, { f, dy: f * 2 }); yield; yield; }
      show(el, false);
    }
    const react = actor(el, function* () { yield* wait(rnd(4, 20)); yield* blow(); });
    return () => react(blow);
  });
  for (const el of all(".wheel")) {
    let f = 0;
    const react = actor(el, function* () { yield* wait(rnd(8, 28)); set(el, { f: (f = (f + 1) % 4) }); });
    tap(el, () => {
      surge();
      puffs[Number(el.dataset.puff)]?.();
      react(function* () { for (let i = 0; i < 14; i++) { set(el, { f: (f = (f + 1) % 4) }); yield; if (i > 9) yield; } });
    });
  }

  // Under the street a worm looks out of the buried core; water the core and it sprouts.
  for (const el of all(".core")) {
    let busy = false;
    const react = actor(el, function* () {
      yield* wait(rnd(5, 18));
      yield* play(el, [1, 2, 3, 3, 3, 3, 2, 3, 3, 1, 0], 3);
    });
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

  // Drips off the tunnel's vault.
  for (const el of all(".drip")) {
    actor(el, function* () {
      yield* wait(rnd(1.5, 8));
      set(el, { f: 0, dy: 0, dx: [-176, -132, -58, 66, 128, 204][int(0, 5)] });
      show(el, true);
      for (let y = 0, v = 1; y > -74; v++) { set(el, { dy: (y = Math.max(-74, y - v)) }); yield; }
      yield* play(el, [1, 2], 2);
      show(el, false);
    });
  }

  addEventListener("pointermove", (e) => {
    if (e.pointerType !== "mouse" || !alive()) return;
    mouse.x = e.clientX; mouse.y = e.clientY;
    for (const { el, flee } of shy) { const c = centre(el); if (Math.hypot(c.x - mouse.x, c.y - mouse.y) < c.r.width * 1.5) flee(); }
    for (const el of cats) {
      const c = centre(el), dead = c.r.width; // eyes go one art pixel towards the pointer
      set(el, { ex: Math.abs(mouse.x - c.x) < dead / 2 ? 0 : Math.sign(mouse.x - c.x), ey: Math.abs(mouse.y - c.y) < dead ? 0 : Math.sign(mouse.y - c.y) });
    }
  }, { passive: true });

  const mark = () => document.documentElement.classList.toggle("alive", alive()); // the cursor turns over what answers
  mark();
  still.addEventListener("change", mark);
  setInterval(() => {
    if (document.hidden || !alive()) return;
    for (const a of actors) if (a.el.closest(".live") && a.run.next().done) a.run = a.idle();
  }, 100);
}
