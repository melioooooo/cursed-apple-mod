// The hero's night: one small fragment shader over a map of the city (scripts/scene-maps.py).
// It draws 640x360 art pixels at 12 frames a second, so it costs next to nothing beside a game,
// and it stops when the hero is off screen or the tab is hidden. Without WebGL 2, without JS or
// with movement switched off (src/motion.ts), the still picture underneath stays (scripts/stills.mjs makes it from here).

import { moving, onMotion } from "./motion";

export interface Scene {
  map: string; w: number; h: number; moon: [number, number, number]; tall: boolean;
  mast: [number, number]; // the spire that carries the aircraft light
  flue: [number, number]; // the roof that smokes
  sky: [number, number]; // where birds usually cross: highest and lowest
  leaf: [number, number, number, number]; // the apple's leaf, stem side first
}
// Keep moon, mast and flue in step with scripts/scene-maps.py.
export const SCENES: Record<"wide" | "tall", Scene> = {
  wide: { map: "wide", w: 640, h: 360, moon: [404, 200, 96], tall: false, mast: [298, 206], flue: [522, 251], sky: [130, 190], leaf: [407, 116, 452, 157] },
  tall: { map: "tall", w: 300, h: 460, moon: [150, 316, 74], tall: true, mast: [65, 324], flue: [209, 348], sky: [258, 292], leaf: [153, 262, 188, 294] },
};
const FPS = 12;

const VERT = `#version 300 es
in vec2 p; void main(){ gl_Position = vec4(p, 0., 1.); }`;

const FRAG = `#version 300 es
precision highp float;
uniform sampler2D map; uniform vec2 size; uniform vec3 moon; uniform float t, tall, calm, stir; uniform vec2 aim, mast, flue; uniform vec4 leaf;
uniform vec4 birds[14]; // x, y, wings (-1 up, 0 flat, 1 down)
uniform vec4 flip[16]; uniform float lit[16]; // windows the visitor switched
out vec4 o;
const vec3 ink[9] = vec3[9](
  vec3(7,11,13), vec3(10,18,21), vec3(15,29,32), vec3(24,45,46), vec3(47,66,57),
  vec3(104,93,54), vec3(178,128,56), vec3(234,178,88), vec3(255,226,160));
float hash(vec2 p){ p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float noise(vec2 p){ vec2 i = floor(p), f = fract(p); f = f*f*(3.-2.*f);
  return mix(mix(hash(i), hash(i+vec2(1,0)), f.x), mix(hash(i+vec2(0,1)), hash(i+vec2(1,1)), f.x), f.y); }
float fbm(vec2 p){ return noise(p)*.5 + noise(p*2.03+7.)*.3 + noise(p*4.1+3.)*.2; }
// 8x8 ordered dither
float b2(vec2 a){ a = floor(a); return fract(a.x/2. + a.y*a.y*.75); }
float bayer(vec2 a){ return ((b2(.25*a)*.25 + b2(.5*a))*.25 + b2(a)); }
float beam(vec2 p, vec2 from, float ang, float wide){
  vec2 d = p - from; float a = atan(d.x, -d.y) - ang;
  return smoothstep(wide, wide*.35, abs(a)) * smoothstep(420., 20., length(d));
}
void main(){
  vec2 p = vec2(gl_FragCoord.x, size.y - gl_FragCoord.y);
  // The apple's leaf stirs: the further from the stem, the further it moves
  vec2 from = p;
  if (stir != 0. && all(greaterThan(p, leaf.xy)) && all(lessThan(p, leaf.zw))) from.y -= floor(stir * (p.x - leaf.x) / 14. + .5);
  vec3 m = texelFetch(map, ivec2(from), 0).rgb;
  vec2 d = p - moon.xy; float r = length(d), R = moon.z, a = atan(d.y, d.x);
  float near = exp(-max(r - R, 0.) / (R * .62));
  // Clouds: long flat banks sliding slowly past
  float cloud = fbm(vec2(p.x*.011 - t*.06, p.y*.045 + t*.006));
  float bank = smoothstep(.46, .72, cloud);
  // Where the text sits the sky stays low
  float open = tall > .5 ? smoothstep(150., 270., p.y) : smoothstep(190., 330., p.x);

  // Sky, halo, sunburst
  float l = .07 + .10 * p.y / size.y + near * .34;
  float ray = step(0., sin(a * 16. + t * .02));
  l += ray * .07 * smoothstep(R*3.6, R*1.1, r) * step(R, r);
  // Two thin rings with marks, the outer one turning
  float q = floor(r + .5);
  float marks = step(.86, cos((a + t*.012) * 36.)), big = step(.985, cos((a + t*.012) * 6.));
  float ring = step(abs(q - floor(R + 9.)), .5) + step(abs(q - floor(R + 20.)), .5) * .8;
  ring += step(R + 9., r) * step(r, R + 13. + 7. * big) * max(marks, big) * .8;
  l = mix(l, l * .72 + .05, bank * .6);
  // Lamp-lit haze behind the apple, so its round body reads against the city
  float haze = exp(-pow((p.y - (moon.y + R * .95)) / (R * .42), 2.)) * exp(-pow(d.x / (R * 1.35), 2.));
  l += haze * (.26 + .16 * fbm(vec2(p.x*.02 - t*.04, p.y*.07)));
  // The moon, stained, with cloud banks crossing it
  float stain = fbm(d * .035 + 11.);
  float disc = .93 - smoothstep(.45, .75, stain) * .16 - smoothstep(-R, R, d.y) * .16;
  disc = mix(disc, .50, smoothstep(.50, .74, cloud) * .8);
  l = mix(l, disc, step(r, R));
  // Searchlights behind the city; one follows the pointer
  float sweep = .5 + sin(t * .11) * .35;
  vec2 A = tall > .5 ? vec2(size.x * .12, size.y - 60.) : vec2(size.x * .86, size.y - 62.);
  vec2 B = tall > .5 ? vec2(size.x * .9, size.y - 60.) : vec2(size.x * .36, size.y - 62.);
  float dir = tall > .5 ? 1. : -1.;
  l += (beam(p, A, dir * sweep, .055) * .17 + beam(p, B, aim.x, .05) * .22) * step(R, r);
  l *= mix(.62, 1., open);
  l = max(l, .03 * step(.9975, hash(p)) * 9. * step(R + 24., r) * (1. - bank)); // stars

  float plain = -1.;
  if (ring > .5 && r > R) plain = bank > .7 || near < .3 ? 4. : 5.;

  // The city: dark, then fog by distance, lit from the moon's side
  if (m.b > 0.) {
    plain = -1.;
    float mist = fbm(vec2(p.x*.014 + t*.05*m.b, p.y*.05)) ;
    float low = smoothstep(size.y - 175., size.y - 45., p.y);
    float fog = (1. - m.b) * (.10 + .34 * exp(-r / (R * 1.5))) * (.35 + 1.1 * mist * low);
    if (m.b < .35) fog += haze * .34;
    l = m.r * (.35 + .5 * near) * smoothstep(1.05, .5, m.b) + fog;
    l *= mix(.75, 1., open);
    if (m.g > 0.) {
      float id = m.g * 255.;
      float on = step(.16, hash(vec2(id, floor(t / 5. + id * .37))));
      // People coming and going: block by block the lights go out and come back, one window after another
      vec2 block = floor(p / vec2(34., 26.));
      float cycle = fract(t / (9. + 8. * hash(block)) + hash(block + 7.));
      float gone = (smoothstep(0., .2, cycle) - smoothstep(.4, .65, cycle)) * smoothstep(2., 6., t);
      if (hash(vec2(id, 3.)) < gone * .8) on = 0.;
      for (int k = 0; k < 16; k++) if (all(greaterThan(p, flip[k].xy)) && all(lessThan(p, flip[k].zw))) on = lit[k];
      if (on > .5) plain = floor((m.b < .35 ? 5. : 6.) + step(.45, fract(id * .137)) * step(.4, m.b) - (1. - open) * 1.5 + .5);
    }
  }
  // Thin smoke off one roof; it starts after the first seconds, so the still picture has none
  float up = flue.y - p.y;
  if (up > 0. && up < 40. && abs(p.x - flue.x - up*.22 - sin(up*.17 - t*1.3)*2.) < 1. + up*.09) {
    float puff = smoothstep(.35, .7, noise(vec2(up*.16 - t*.9, p.x*.2))) * (1. - up/40.) * smoothstep(1., 5., t);
    if (puff > 0.) { l += .3 * puff; plain = -1.; }
  }
  // Aircraft light
  if (step(2., mod(t, 2.8)) > .5 && all(lessThan(abs(p - mast), vec2(1.)))) plain = 7.;
  // Birds, behind the buildings
  if (m.b == 0.) for (int k = 0; k < 14; k++) {
    vec2 q = floor(p) - birds[k].xy;
    float wing = floor(birds[k].z * abs(q.x) * .7 + .5);
    if (birds[k].w > 0. && abs(q.x) <= 3. && (q.y == wing || (q.x == 0. && q.y == 1.))) plain = r < R ? 0. : 5.;
  }
  l = mix(l, l * .27, calm);
  float lv = plain < 0. ? floor(l * 8. + bayer(p)) : mix(plain, min(plain, 3.), calm);
  int i = int(clamp(lv, 0., 8.));
  o = vec4(ink[i] / 255., 1.);
}`;

export interface Painter {
  draw(t: number, aim: number, calm?: number): void;
  birds(flat: Float32Array): void;
  /** The window at or next to this art pixel, as [x0, y0, x1, y1]. */
  window(x: number, y: number): number[] | null;
  /** Switch that window the other way from how it looks now. */
  toggle(rect: number[]): void;
  /** Keep these windows lit (the pointer's path); an empty list lets them go. */
  trail(rects: number[][]): void;
  stir(by: number): void;
  canvas: HTMLCanvasElement;
}

export async function painter(scene: Scene, root: string): Promise<Painter | null> {
  const canvas = document.createElement("canvas");
  canvas.width = scene.w; canvas.height = scene.h;
  const gl = canvas.getContext("webgl2", { alpha: false, antialias: false, depth: false, powerPreference: "low-power" });
  if (!gl) return null;
  const img = new Image();
  img.src = `${root}scene/${scene.map}.png`;
  await img.decode();
  const prog = gl.createProgram()!;
  for (const [type, src] of [[gl.VERTEX_SHADER, VERT], [gl.FRAGMENT_SHADER, FRAG]] as const) {
    const s = gl.createShader(type)!;
    gl.shaderSource(s, src); gl.compileShader(s); gl.attachShader(prog, s);
  }
  gl.linkProgram(prog);
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) return null;
  gl.useProgram(prog);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  const loc = gl.getAttribLocation(prog, "p");
  gl.enableVertexAttribArray(loc);
  gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);
  gl.pixelStorei(gl.UNPACK_COLORSPACE_CONVERSION_WEBGL, gl.NONE);
  gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGB, gl.RGB, gl.UNSIGNED_BYTE, img);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  const u = (n: string) => gl.getUniformLocation(prog, n);
  gl.uniform2f(u("size"), scene.w, scene.h);
  gl.uniform3f(u("moon"), ...scene.moon);
  gl.uniform1f(u("tall"), scene.tall ? 1 : 0);
  gl.uniform2f(u("mast"), ...scene.mast);
  gl.uniform2f(u("flue"), ...scene.flue);
  const [ut, ua, uc, ub, uf, ul, us] = [u("t"), u("aim"), u("calm"), u("birds"), u("flip"), u("lit"), u("stir")];
  gl.uniform4f(u("leaf"), ...scene.leaf);
  // The map again, on the CPU, to know where the windows are
  const read = Object.assign(document.createElement("canvas"), { width: scene.w, height: scene.h }).getContext("2d", { willReadFrequently: true })!;
  read.drawImage(img, 0, 0);
  const map = read.getImageData(0, 0, scene.w, scene.h).data;
  const glass = (x: number, y: number) => x >= 0 && x < scene.w && y >= 0 && y < scene.h && map[(y * scene.w + x) * 4 + 1] > 0;
  let switched: { rect: number[]; on: number }[] = [];
  let path: number[][] = [];
  const send = () => {
    const rects = new Float32Array(64), on = new Float32Array(16);
    // what was clicked wins over the trail
    [...path.map((rect) => ({ rect, on: 1 })), ...switched].slice(-16).forEach((s, i) => { rects.set(s.rect, i * 4); on[i] = s.on; });
    gl.uniform4fv(uf, rects); gl.uniform1fv(ul, on);
  };
  let now: [number, number, number] = [0, REST, 0];
  const draw = (t: number, aim: number, calm = 0) => {
    now = [t, aim, calm];
    gl.uniform1f(ut, t); gl.uniform2f(ua, aim, 0); gl.uniform1f(uc, calm);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  };
  return {
    canvas,
    draw,
    birds(flat) { gl.uniform4fv(ub, flat); },
    trail(rects) { path = rects; send(); },
    stir(by) { gl.uniform1f(us, by); },
    window(x, y) {
      for (const [dx, dy] of [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1], [2, 0], [-2, 0], [0, 2], [0, -2], [2, 2], [-2, -2], [2, -2], [-2, 2]]) {
        let x0 = Math.floor(x) + dx, y0 = Math.floor(y) + dy;
        if (!glass(x0, y0)) continue;
        while (glass(x0 - 1, y0)) x0--;
        while (glass(x0, y0 - 1)) y0--;
        let x1 = x0 + 1, y1 = y0 + 1;
        while (glass(x1, y0)) x1++;
        while (glass(x0, y1)) y1++;
        return [x0, y0, x1, y1];
      }
      return null;
    },
    toggle(rect) {
      // How does it look right now? Draw and read one of its pixels back: amber is on.
      draw(...now);
      const px = new Uint8Array(4);
      gl.readPixels(rect[0], scene.h - 1 - rect[1], 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px);
      switched = switched.filter((s) => s.rect[0] !== rect[0] || s.rect[1] !== rect[1]).slice(-15);
      switched.push({ rect, on: px[0] > 40 ? 0 : 1 });
      send();
      draw(...now);
    },
  };
}

export const REST = 0.24; // where the second searchlight points when nobody moves the pointer

interface Bird { x: number; y: number; vx: number; vy: number; beat: number }
const rnd = (a: number, b: number) => a + Math.random() * (b - a);

/** Loose flocks that come in from the edges of the screen every so often, and break up when the pointer gets close. */
function flock() {
  let birds: Bird[] = [], next = 0.3, first = true; // the first comes from the right, close to the moon
  const flat = new Float32Array(56);
  return {
    step([top, low]: number[], left: number, right: number, dt: number) {
      if ((next -= dt) <= 0 && birds.length < 8) {
        // now and then one flies higher up than the moon
        const dir = !first && Math.random() < 0.5 ? 1 : -1, y = !first && Math.random() < 0.35 ? rnd(top - 75, top - 30) : rnd(top, low), vy = rnd(-0.2, 0.2);
        birds.push(...Array.from({ length: Math.floor(rnd(4, 7)) }, (_, i) => ({ x: (dir > 0 ? left : right) - dir * (i * 7 + rnd(-6, 2)), y: y + rnd(-4, 4) + (i % 2 ? i * 2 : -i * 2), vx: dir * rnd(1.8, 2.3), vy, beat: i * 1.7 })));
        next = rnd(8, 15); first = false;
      }
      birds = birds.filter((b) => {
        b.x += b.vx; b.y += b.vy; b.beat++;
        return b.y > -8 && (b.vx > 0 ? b.x < right + 60 : b.x > left - 60);
      });
      flat.fill(0);
      birds.forEach((b, i) => flat.set([Math.round(b.x), Math.round(b.y), [-1, -1, 0, 1, 1, 0][Math.floor(b.beat / 1.5) % 6], 1], i * 4));
      return flat;
    },
    scare(x: number, y: number) {
      if (!birds.some((b) => Math.hypot(b.x - x, b.y - y) < 26)) return;
      for (const b of birds) {
        if (Math.hypot(b.x - x, b.y - y) > 60) continue;
        b.vx = Math.sign(b.vx) * rnd(2.5, 4.5);
        b.vy = (b.y < y ? -1 : 1) * rnd(1, 2.6) - 0.5;
      }
    },
  };
}

/** Puts the moving scene over the still inside `box`. */
export async function startScene(box: HTMLElement, root: string) {
  const narrow = matchMedia("(max-width: 899px)");
  let art: Painter | null = null, clock = 0, last = 0, raf = 0, seen = true, aim = REST, want = REST;
  const birds = flock();
  let path: { rect: number[]; until: number }[] = [], stirs = 3, beat = 0;
  const scene = () => (narrow.matches ? SCENES.tall : SCENES.wide);

  const load = async () => {
    const next = await painter(scene(), root).catch(() => null);
    art?.canvas.remove();
    art = next;
    if (!art) return;
    art.canvas.setAttribute("aria-hidden", "true");
    art.canvas.addEventListener("webglcontextlost", () => { art?.canvas.remove(); art = null; });
    art.draw(clock, aim);
    box.append(art.canvas);
  };
  const frame = (now: number) => {
    raf = requestAnimationFrame(frame);
    if (now - last < 1000 / FPS - 2) return;
    const dt = Math.min(now - last, 250) / 1000;
    clock += dt;
    last = now;
    aim += (want - aim) * 0.12;
    if (!art) return;
    // the edges of what is on screen, in art pixels, so birds come in from there
    const s = scene(), k = art.canvas.offsetWidth / s.w, x = art.canvas.offsetLeft;
    art.birds(birds.step(s.sky, Math.max(0, -x / k) - 4, Math.min(s.w, (box.offsetWidth - x) / k) + 4, dt));
    if (path.length && clock > path[0].until) { path.shift(); art.trail(path.map((p) => p.rect)); }
    if ((stirs -= dt) <= 0) { art.stir([1, 1, 0, -1, 0][beat] ?? 0); if (++beat > 8) { beat = 0; stirs = rnd(4, 10); } else stirs = 0.18; }
    art?.draw(clock, aim);
  };
  const run = async () => {
    cancelAnimationFrame(raf);
    if (!moving()) { art?.canvas.remove(); art = null; return; }
    if (!art) await load();
    cancelAnimationFrame(raf);
    if (art && seen && !document.hidden) raf = requestAnimationFrame(frame);
  };
  new IntersectionObserver(([e]) => { seen = e.isIntersecting; void run(); }).observe(box);
  document.addEventListener("visibilitychange", run);
  onMotion(run);
  narrow.addEventListener("change", async () => { if (art) { await load(); void run(); } });
  // The pointer in art pixels; nothing over words, links or buttons
  const hero = box.parentElement!;
  const at = (e: MouseEvent) => {
    if (!art || (e.target as Element).closest("a, button, h1, p")) return null;
    const r = art.canvas.getBoundingClientRect(), s = scene();
    return { s, x: ((e.clientX - r.left) / r.width) * s.w, y: ((e.clientY - r.top) / r.height) * s.h };
  };
  hero.addEventListener("pointermove", (e) => {
    const p = e.pointerType === "mouse" ? at(e) : null;
    const w = p && art!.window(p.x, p.y);
    hero.style.cursor = w ? "pointer" : "";
    if (!p) return;
    if (w) {
      // the windows the pointer passes wake up, and stay awake a moment
      path = [...path.filter((q) => q.rect[0] !== w[0] || q.rect[1] !== w[1]).slice(-9), { rect: w, until: clock + 2.5 }];
      art!.trail(path.map((q) => q.rect));
    }
    birds.scare(p.x, p.y);
    const from = p.s.tall ? [p.s.w * 0.9, p.s.h - 60] : [p.s.w * 0.36, p.s.h - 62];
    want = Math.max(-1.2, Math.min(1.2, Math.atan2(p.x - from[0], Math.max(from[1] - p.y, 1))));
  }, { passive: true });
  hero.addEventListener("click", (e) => {
    const p = at(e);
    if (!p) return;
    birds.scare(p.x, p.y);
    const w = art!.window(p.x, p.y);
    if (w) art!.toggle(w);
  });
}
