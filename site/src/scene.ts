// The hero's night: one small fragment shader over a map of the city (scripts/scene-maps.py).
// It draws 640x360 art pixels at 12 frames a second, so it costs next to nothing beside a game,
// and it stops when the hero is off screen or the tab is hidden. Without WebGL 2, without JS or
// with reduced motion, the still picture underneath stays (scripts/stills.mjs makes it from here).

export interface Scene { map: string; w: number; h: number; moon: [number, number, number]; tall: boolean }
// Keep moon in step with scripts/scene-maps.py.
export const SCENES: Record<"wide" | "tall", Scene> = {
  wide: { map: "wide", w: 640, h: 360, moon: [404, 200, 96], tall: false },
  tall: { map: "tall", w: 300, h: 460, moon: [150, 316, 74], tall: true },
};
const FPS = 12;

const VERT = `#version 300 es
in vec2 p; void main(){ gl_Position = vec4(p, 0., 1.); }`;

const FRAG = `#version 300 es
precision highp float;
uniform sampler2D map; uniform vec2 size; uniform vec3 moon; uniform float t, tall, calm; uniform vec2 aim;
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
  vec3 m = texelFetch(map, ivec2(p), 0).rgb;
  vec2 d = p - moon.xy; float r = length(d), R = moon.z, a = atan(d.y, d.x);
  float near = exp(-max(r - R, 0.) / (R * .62));
  // Clouds: long flat banks sliding slowly past
  float cloud = fbm(vec2(p.x*.011 - t*.035, p.y*.045 + t*.006));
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
      float on = step(.16, hash(vec2(id, floor(t / 7. + id * .37))));
      if (on > .5) plain = floor((m.b < .35 ? 5. : 6.) + step(.45, fract(id * .137)) * step(.4, m.b) - (1. - open) * 1.5 + .5);
    }
  }
  l = mix(l, l * .27, calm);
  float lv = plain < 0. ? floor(l * 8. + bayer(p)) : mix(plain, min(plain, 3.), calm);
  int i = int(clamp(lv, 0., 8.));
  o = vec4(ink[i] / 255., 1.);
}`;

export interface Painter { draw(t: number, aim: number, calm?: number): void; canvas: HTMLCanvasElement }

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
  const [ut, ua, uc] = [u("t"), u("aim"), u("calm")];
  return {
    canvas,
    draw(t, aim, calm = 0) {
      gl.uniform1f(ut, t); gl.uniform2f(ua, aim, 0); gl.uniform1f(uc, calm);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    },
  };
}

export const REST = 0.24; // where the second searchlight points when nobody moves the pointer

/** Puts the moving scene over the still inside `box`. */
export async function startScene(box: HTMLElement, root: string) {
  const narrow = matchMedia("(max-width: 899px)");
  const still = matchMedia("(prefers-reduced-motion: reduce)");
  let art: Painter | null = null, clock = 0, last = 0, raf = 0, seen = true, aim = REST, want = REST;

  const load = async () => {
    const next = await painter(narrow.matches ? SCENES.tall : SCENES.wide, root).catch(() => null);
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
    clock += Math.min(now - last, 250) / 1000;
    last = now;
    aim += (want - aim) * 0.12;
    art?.draw(clock, aim);
  };
  const run = async () => {
    cancelAnimationFrame(raf);
    if (still.matches) { art?.canvas.remove(); art = null; return; }
    if (!art) await load();
    cancelAnimationFrame(raf);
    if (art && seen && !document.hidden) raf = requestAnimationFrame(frame);
  };
  new IntersectionObserver(([e]) => { seen = e.isIntersecting; void run(); }).observe(box);
  document.addEventListener("visibilitychange", run);
  still.addEventListener("change", run);
  narrow.addEventListener("change", async () => { if (art) { await load(); void run(); } });
  box.parentElement!.addEventListener("pointermove", (e) => {
    if (e.pointerType !== "mouse" || !art) return;
    const r = art.canvas.getBoundingClientRect();
    const s = narrow.matches ? SCENES.tall : SCENES.wide;
    const x = ((e.clientX - r.left) / r.width) * s.w, y = ((e.clientY - r.top) / r.height) * s.h;
    const from = s.tall ? [s.w * 0.9, s.h - 60] : [s.w * 0.36, s.h - 62];
    want = Math.max(-1.2, Math.min(1.2, Math.atan2(x - from[0], Math.max(from[1] - y, 1))));
  }, { passive: true });
}
