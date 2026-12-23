"""Paints the city: the sky of the first screen, its towers, those that rise in front of it, and the roofs one goes down to.
All ours, after the look of the game's posters: dark towers that lean a little, floodlit blue then green, small lit windows.

    nice -n 19 python3 scripts/city.py [name...]        (needs opencv-python-headless, pillow, pycairo)
"""
import sys
import cairo
import cv2
import numpy as np
from paint import Sheet, chips, melt, mix, rgb, save, step, stones, strips

hx = lambda s: tuple(int(s[i:i + 2], 16) / 255 for i in (0, 2, 4))
INK = hx("0f1217")


def ramp(x0, y0, x1, y1, *stops):
    g = cairo.LinearGradient(x0, y0, x1, y1)
    for at, col, *al in stops:
        g.add_color_stop_rgba(at, *hx(col), al[0] if al else 1)
    return g


def poly(c, pts, paint):
    c.move_to(*pts[0])
    for p in pts[1:]:
        c.line_to(*p)
    c.close_path()
    c.set_source_rgba(*paint) if isinstance(paint, tuple) else c.set_source(paint)
    c.fill()


def box(c, x, y, w, h, paint):
    poly(c, [(x, y), (x + w, y), (x + w, y + h), (x, y + h)], paint)


# A tower, from the top down: (height, width, bays, floodlit panels (from, to, how high)), in units where it is 100 wide.
TOWERS = dict(
    empire=dict(spire=(60, 26), tiers=[(13, 34, 4, []), (12, 48, 6, []), (46, 68, 9, [(-0.94, -0.46, 1), (-0.72, -0.34, 0.72), (0.34, 0.76, 1), (0.66, 0.94, 0.66)]), (74, 82, 11, []), (400, 100, 13, [])]),
    slab=dict(tiers=[(44, 50, 6, [(-0.92, 0.12, 1)]), (92, 76, 10, [(-0.95, -0.36, 1), (0.44, 0.95, 0.6)]), (400, 100, 13, [])]),
    needle=dict(spire=(84, 17), tiers=[(24, 24, 3, [(-0.82, 0.82, 1)]), (44, 44, 6, [(-0.5, 0.5, 0.95)]), (400, 70, 9, [])]),
    steps=dict(tiers=[(9, 38, 5, []), (15, 56, 8, []), (56, 80, 11, [(-0.62, -0.04, 1), (0.14, 0.64, 0.78)]), (400, 100, 13, [])]),
    plain=dict(tank=True, tiers=[(34, 78, 10, []), (400, 100, 13, [])]),
)


def finial(c, x, y, h):
    poly(c, [(x - 2.4, y + 0.6), (x - 1.7, y - h * 0.18), (x - 1.0, y - h * 0.22), (x - 0.5, y - h * 0.5), (x, y - h), (x + 0.5, y - h * 0.5), (x + 1.0, y - h * 0.22), (x + 1.7, y - h * 0.18), (x + 2.4, y + 0.6)], (*INK, 1))


def tank(c, x, y, k=1.0):
    """A water tank on its legs, like on any roof there."""
    for dx in (-4.6, -1.6, 1.6, 4.6):
        box(c, x + dx * k - 0.35 * k, y - 9 * k, 0.7 * k, 9 * k, (*INK, 1))
    box(c, x - 5.6 * k, y - 9.6 * k, 11.2 * k, 1.1 * k, (*INK, 1))
    box(c, x - 5 * k, y - 20 * k, 10 * k, 10.6 * k, ramp(x - 5 * k, 0, x + 5 * k, 0, (0, "10151b"), (0.6, "1c2933"), (0.62, "2f4d59"), (1, "26404c")))
    for dy in (-18, -15, -12):
        box(c, x - 5.1 * k, y + dy * k, 10.2 * k, 0.45 * k, (*INK, 0.8))
    poly(c, [(x - 5.9 * k, y - 20 * k), (x, y - 25.5 * k), (x + 5.9 * k, y - 20 * k)], (*hx("151b22"), 1))
    poly(c, [(x, y - 25.5 * k), (x + 5.9 * k, y - 20 * k), (x + 1.4 * k, y - 20 * k)], (*hx("33525e"), 1))


def tower(c, kind, x, top, k, lean=0.0, seed=1, lit=0.16, amber=0.0, flip=False, foot=1500):
    """x, top: the middle of its roof; k: its scale, 1 unit of TOWERS = k units of the sheet."""
    spec, r = TOWERS[kind], np.random.default_rng(seed)
    c.save(); c.translate(x, top); c.rotate(lean); c.scale(-k if flip else k, k)
    tiers, y = [], 0
    for t in spec["tiers"]:
        tiers.append([y, *t]); y += t[0]
    tiers[-1][1] = max(20, (foot - top) / k - tiers[-1][0])
    if "spire" in spec:
        sh, sw = spec["spire"]
        poly(c, [(-sw * 0.09, 0), (-0.45, -sh * 0.5), (0, -sh), (0.45, -sh * 0.5), (sw * 0.09, 0)], (*INK, 1))
        for a, b in ((0.16, 0.30), (0.08, 0.40), (0, 0.5)):
            yy, hh, ww = -sh * a, sh * 0.15, sw * b
            box(c, -ww, yy - hh, 2 * ww, hh + 0.5, (*hx("182029"), 1))
            box(c, -ww * 0.62, yy - hh, ww * 1.24, hh, ramp(0, yy - hh, 0, yy, (0, "1c3a50"), (0.45, "24607a"), (1, "66bd7e")))
            box(c, ww * 0.62, yy - hh, ww * 0.38, hh, (*hx("35586a"), 0.6))
            box(c, -ww - 0.5, yy - hh - 0.5, 2 * ww + 1, 1.1, (*INK, 1))
    if spec.get("tank"):
        tank(c, -tiers[0][2] * 0.2, 0, 1.15)
        box(c, tiers[0][2] * 0.12, -5.5, tiers[0][2] * 0.2, 6, (*hx("151b22"), 1))
        box(c, tiers[0][2] * 0.36, -12, 0.6, 12, (*INK, 1))
    for y0, h, w, bays, flood in tiers:
        hw = w / 2
        box(c, -hw, y0, w, h + 0.6, ramp(0, y0, 0, y0 + max(h, 90), (0, "26394a"), (0.35, "1d2835"), (1, "13161d")))
        box(c, -hw, y0, hw * 0.12, h + 0.6, (*INK, 0.6))
        box(c, hw * 0.8, y0, hw * 0.2, h + 0.6, ramp(0, y0, 0, y0 + 170, (0, "47798a", 0.75), (1, "1f3a49", 0.15)))
        # a flat pavilion stands a little forward in the middle
        box(c, -hw * 0.3, y0, hw * 0.6, h + 0.6, (1, 1, 1, 0.018)); box(c, -hw * 0.3 - 0.4, y0, 0.55, h + 0.6, (*INK, 0.8))
        bw, fh, wh, panels = w * 0.93 / bays, 5.3, 2.9, []
        for a, b, high in flood:  # lamps on the ledge below: green at their foot, blue higher
            hh = min(h, 62) * high; yb = y0 + min(h, 62); xa, xb = a * hw, b * hw
            box(c, xa, yb - hh, xb - xa, hh, ramp(0, yb - hh, 0, yb, (0, "1c3950"), (0.26, "215a75"), (0.6, "35907a"), (0.86, "62bd7c"), (1, "93d888")))
            box(c, xa + (xb - xa) * 0.64, yb - hh, (xb - xa) * 0.36, hh, (0.8, 1, 0.85, 0.09))
            box(c, xa, yb - 0.7, xb - xa, 0.8, (*hx("cdf3b4"), 1))
            panels.append((xa, xb, yb - hh, yb))
        for i in range(bays):
            bx = -hw + w * 0.035 + bw * (i + 0.5)
            box(c, bx - bw * 0.5 - 0.22, y0 + 1.5, 0.44, h, (*INK, 0.7)); box(c, bx - bw * 0.5 + 0.22, y0 + 1.5, 0.3, h, (*hx("5c8294"), 0.28))
            yy = y0 + 4.4
            while yy < y0 + h - 1.6 and yy * k + top < foot:
                lamp = any(a < bx < b and t - 1 < yy + 1 < u for a, b, t, u in panels)
                L, am, ww = r.random(), r.random() < amber, bw * 0.2
                for s in (-1, 1):
                    wx = bx + s * bw * 0.19 - ww / 2
                    if lamp:
                        box(c, wx, yy, ww, wh, (*hx("17364a" if L > 0.3 else "0f2230"), 1))
                    elif L < lit and not (L < lit * 0.4 and s > 0):
                        box(c, wx, yy, ww, wh, ramp(0, yy, 0, yy + wh, *(((0, "d08430"), (1, "ffe0a0")) if am else ((0, "3f9f8c"), (0.45, "7fdcb0"), (1, "c4f7d2")))))
                    else:
                        box(c, wx, yy, ww, wh, (*hx("24485a" if L < lit + 0.14 else "0b0d12"), 1))
                box(c, bx - bw * 0.31, yy + wh + 0.5, bw * 0.62, fh - wh - 1.1, (0, 0, 0, 0.2))
                yy += fh
        box(c, -hw - 1.2, y0 - 1.6, w + 2.4, 3.2, (*hx("12161c"), 1)); box(c, -hw - 1.2, y0 - 1.6, w + 2.4, 0.5, (*hx("4d7080"), 1))
        n = max(3, int(w / 4.4))
        for i in range(n + 1):
            box(c, -hw + i * w / n - 0.8, y0 - 2.7, 1.6, 1.3, (*hx("12161c"), 1))
        for s, z in ((-1, 1), (1, 1), (-0.76, 0.6), (0.76, 0.6)):
            if not spec.get("tank"):
                finial(c, s * hw, y0, (8.5 + 5 * r.random()) * z)
    c.restore()


def cloth(s, draw):
    """Draws with cairo on the part of the sheet that is painted: colour and mask."""
    surf = cairo.ImageSurface(cairo.FORMAT_ARGB32, s.W, s.H); c = cairo.Context(surf)
    c.scale(s.K, s.K); c.translate(-s.part[0], -s.part[1])
    draw(c)
    px = np.ndarray((s.H, s.W, 4), np.uint8, surf.get_data()).astype(np.float32) / 255
    a = px[..., 3]
    return px[..., 2::-1] / np.maximum(a, 1e-4)[..., None], a.copy()


def gouache(s, img, a=None, wobble=0.55, k=0.16):
    """Takes the ruler out of it: edges cut by hand, paint that is thicker here and thinner there."""
    img = img * (1 + s.noise(150, 4, 1, 2.2) * k + s.noise(11, 3, 0.7, 3) * k * 0.7)[..., None]
    if a is not None:
        img = np.where((a > 0.02)[..., None], img, 0)
    gx, gy = np.meshgrid(np.arange(s.W, dtype=np.float32), np.arange(s.H, dtype=np.float32))
    gx += s.noise(16, 3) * wobble * s.K; gy += s.noise(16, 3) * wobble * s.K
    warp = lambda p: cv2.remap(p, gx, gy, cv2.INTER_LINEAR, borderMode=cv2.BORDER_REPLICATE)
    if a is None:
        return s.brush(warp(img.astype(np.float32)), 0.9)
    pre = s.brush(warp((img * a[..., None]).astype(np.float32)), 0.7); al = warp(a)
    return pre / np.maximum(al, 0.02)[..., None], al


def beams(s, w, h):
    """The sky of the posters: flat, cut by broad beams."""
    def draw(c):
        box(c, 0, 0, w, h, ramp(0, 0, w, h * 0.6, (0, "12262b"), (0.45, "1b4a47"), (1, "2f8069")))
        for pts, col, al in [([(980, -10), (1290, -10), (830, 1100), (640, 1100)], "0f3033", 0.55), ([(1520, -10), (1770, -10), (1900, 900), (1690, 1100)], "123a40", 0.5), ([(250, -10), (610, -10), (430, 760)], "0d2529", 0.6),
                             ([(1930, 160), (1930, 820), (1560, 1100), (1380, 1100)], "56b184", 0.30), ([(640, -10), (900, -10), (250, 1100), (60, 1100)], "2f7f6c", 0.16)]:
            poly(c, pts, (*hx(col), al))
    img, _ = cloth(s, draw)
    return img


def fade(s, img, col, a, b, top=1.0):
    t = step(a, b, s.y)[:, None] * top
    return img * (1 - t[..., None]) + rgb(col) * t[..., None]


def haze(img, col, k):
    return img * (1 - k) + rgb(col) * k


COAL = "070b0d"


def sky():
    s = Sheet(1920, 1080, 4 / 3)
    img = gouache(s, beams(s, 1920, 1080), wobble=2, k=0.045)
    save("city-sky", img, widths=(2560, 1280), q=50, webp=1280)


def far():
    s = Sheet(1920, 1080, 2)
    def back(c):
        for kind, x, y, k, lean, seed in [("plain", 60, 700, 1.5, 0.01, 3), ("needle", 210, 690, 1.35, -0.02, 4), ("slab", 360, 730, 1.4, 0.02, 5), ("steps", 520, 720, 1.5, -0.02, 6), ("empire", 700, 690, 1.5, 0.015, 7), ("plain", 850, 740, 1.4, 0, 8),
                                          ("slab", 1000, 690, 1.5, -0.02, 9), ("needle", 1160, 640, 1.6, 0.02, 10), ("steps", 1330, 650, 1.6, 0.02, 11), ("empire", 1530, 590, 1.7, -0.02, 12), ("slab", 1700, 600, 1.7, 0.03, 13), ("needle", 1860, 560, 1.8, 0.02, 14)]:
            tower(c, kind, x, y, k, lean, seed, lit=0.10)
    def front(c):
        for kind, x, y, k, lean, seed, f in [("steps", 120, 790, 1.9, 0.02, 21, 0), ("slab", 330, 850, 1.8, -0.03, 22, 1), ("plain", 560, 860, 2.0, 0.01, 23, 0), ("plain", 800, 850, 1.9, -0.02, 24, 1), ("empire", 1040, 800, 2.1, 0.02, 25, 0), ("slab", 1270, 780, 2.1, 0.03, 26, 1), ("needle", 1450, 720, 2.3, -0.02, 27, 0), ("empire", 1660, 690, 2.4, 0.03, 28, 0), ("steps", 1880, 660, 2.4, -0.02, 29, 1)]:
            tower(c, kind, x, y, k, lean, seed, lit=0.14, flip=bool(f))
    a_img, a = cloth(s, back); b_img, b = cloth(s, front)
    a_img = haze(a_img, "24685f", 0.66); b_img = haze(b_img, "1d5550", 0.34)
    img = mix(a_img, b_img, b); a = np.maximum(a, b)
    img, a = gouache(s, img, a)
    save("city-far", fade(s, img, "0a1a1c", 760, 1080), a, widths=(3840, 2560, 1920, 1080), q=52, webp=1920)


def near():
    s = Sheet(1920, 1080, 2)
    def draw(c):
        for kind, x, y, k, lean, seed, f in [("plain", 40, 850, 2.9, 0.02, 31, 0), ("steps", 300, 930, 3.0, -0.02, 32, 0), ("plain", 640, 960, 3.2, 0.01, 33, 1), ("slab", 960, 930, 3.0, -0.03, 34, 0), ("plain", 1250, 900, 3.4, 0.015, 35, 0), ("empire", 1810, 470, 4.1, 0.05, 36, 0), ("steps", 1560, 850, 3.2, -0.02, 37, 1)]:
            tower(c, kind, x, y, k, lean, seed, lit=0.15, amber=0.12, flip=bool(f))
    img, a = gouache(s, *cloth(s, draw))
    save("city-near", fade(s, img, COAL, 800, 1070), a, widths=(3840, 2560, 1920, 1080), q=54, webp=1920)


# The window one goes in through: its middle, half its width, where its arch springs, its sill. The page has the same numbers (src/life.ts).
WINDOW = dict(cx=1344, half=88, spring=430, foot=640)


def crown(s):
    """The top of the tower with the one lit window. Heights and light, not flat paint: the page goes right up to it."""
    x, y = s.grid()
    cx, half, spring, foot = WINDOW.values()
    u = x - cx; au = np.abs(u)
    tiers = [(-60, 40, 62), (40, 92, 104), (92, 150, 152), (150, 250, 214), (250, 720, 282), (720, 1200, 392)]  # from, to, half width
    H, alb, a = s.full(-30), np.broadcast_to(rgb("1a2531"), (s.H, s.W, 3)).copy(), s.full()
    sh, tone = stones(s, 21, (34, 74), 1.1, 2.1, (cx - 392, 92, cx + 392, 1090))
    rock = rgb("35505f") * (1 + tone * 0.17 + s.noise(120, 4) * 0.2)[..., None]
    bodies = [(np.abs(u) <= hw + 0.0) & (y >= y0) & (y < y1) for y0, y1, hw in tiers]
    for n, m in enumerate(bodies):
        H = np.where(m, sh + (-14 + n * 3), H); a = np.where(m, 1, a); alb = np.where(m[..., None], rock, alb)
    under = s.full(1)
    for (y0, y1, hw), m in zip(tiers, bodies):  # each storey goes dark toward its foot, and under the ledge above it
        under = np.where(m, (1 - 0.42 * step(y0 + 30, min(y1, y0 + 420), y)) * (1 - 0.5 * np.exp(-np.clip(y - y0 - 12, 0, None) / 13)), under)

    worn = (1 + s.noise(60, 3) * 0.16)[..., None]

    def slab(m, h, c, d=None, bevel=2.0, clear=False):
        nonlocal H, alb, a, under
        if not m.any():
            return
        H = np.where(m, h if d is None else h - bevel * 1.6 + step(0, bevel, d) * bevel * 1.6, H); a = np.where(m, 1, a)
        if clear:
            under = np.where(m, 0.86, under)
        alb = np.where(m[..., None], rgb(c) * worn, alb)

    def rect(x0, y0, x1, y1):
        d = np.minimum(np.minimum(x - x0, x1 - x), np.minimum(y - y0, y1 - y))
        return d > 0, d
    floods = [(-272, -150, 706, 330), (-272, -206, 706, 416), (150, 272, 706, 330), (206, 272, 706, 416), (-150, -36, 240, 78), (36, 150, 240, 78), (-380, -300, 1090, 270), (300, 380, 1090, 270)]  # from, to, foot, how high
    flooded = np.zeros((s.H, s.W), bool)
    for x0, x1, yb, high in floods:
        flooded |= (u > x0 - 8) & (u < x1 + 8) & (y < yb) & (y > yb - high - 12)
    # piers up the storeys, two by two, and slits of windows between them
    lamps = np.zeros((s.H, s.W, 3), np.float32)
    dice = s.rng.random((400, 400), dtype=np.float32)
    for (y0, y1, hw), m, pitch in zip(tiers[3:], bodies[3:], (36, 43.4, 49)):
        if not m.any():
            continue
        q = (au - (pitch * 0.5 if y0 != 250 else 0)) / pitch; near = np.abs(q - np.round(q)) * pitch
        pier = m & (near < pitch * 0.13)
        if y0 == 250:
            pier &= au > 150
        slab(pier, 9, "45636f", pitch * 0.13 - near, 1.6)
        fy = 34.0; row = np.floor((y - y0 - 18) / fy); ty = (y - y0 - 18) - row * fy
        cell = np.abs(q - np.floor(q) - 0.5) * pitch
        for side in (-1, 1):
            off = np.abs((q - np.floor(q) - 0.5) * pitch - side * pitch * 0.155)
            w2, h2 = pitch * 0.095, 19.0
            win = m & (off < w2 + 1.3) & (ty > 0) & (ty < h2 + 2.6) & (row >= 0) & (y - ty + h2 + 6 < y1 - 10)
            if y0 == 250:
                win &= au > 150
            slab(win, 3.4, "3f5a66")
            hole = win & (off < w2) & (ty > 1.3) & (ty < h2 + 1.3)
            H = np.where(hole, -6, H); alb = np.where(hole[..., None], rgb("10161e"), alb)
            key = dice[np.clip(row, 0, 60).astype(int), (np.clip(np.floor(q), 0, 60) + (u > 0) * 70 + side * 0).astype(int)]
            on = hole & ~flooded & (key < (0.20 if y0 != 250 else 0.10))
            glow = mix(np.broadcast_to(rgb("3f9f8c"), alb.shape), rgb("c9fad6"), step(0, h2, ty))
            warm = mix(np.broadcast_to(rgb("c9792b"), alb.shape), rgb("ffe2a4"), step(0, h2, ty))
            lamps = np.where(on[..., None], np.where((key < 0.035)[..., None], warm, glow) * (0.55 + 0.45 * (np.abs(off - 0) > 0.7) * (np.abs(ty - 10) > 0.7))[..., None], lamps)
    # the ledges: a round, a hollow, teeth under it, and small spires on the corners
    for (y0, y1, hw), big in zip(tiers[1:], (0.6, 0.7, 0.85, 1.15, 1.5)):
        t = 9 * big
        m, d = rect(cx - hw - 7 * big, y0 - t, cx + hw + 7 * big, y0 + t * 0.55); slab(m, 15 * big + 6, "4d6b76", d, 2.2 * big, True)
        m, d = rect(cx - hw - 3 * big, y0 + t * 0.55, cx + hw + 3 * big, y0 + t * 1.2); slab(m, 10 * big, "3c5763", d, 1.6 * big, True)
        tooth = np.abs(((u / (11 * big)) % 1) - 0.5) < 0.27
        m, d = rect(cx - hw, y0 + t * 1.2, cx + hw, y0 + t * 1.95); slab(m & tooth, 8 * big, "45626e", d, 1.2 * big)
        for sx, z in ((-1, 1.0), (1, 1.0), (-0.66, 0.62), (0.66, 0.62)):
            px, top = cx + sx * (hw - 2), y0 - t; tall = 46 * big * z; v = np.clip((top - y) / tall, 0, 1)
            wide = np.where(v < 0.24, 9 - 8 * v, np.where(v < 0.3, 8.2, 5.4 * (1 - v) ** 1.25 + 0.4)) * big * z
            m = (y <= top) & (y > top - tall) & (np.abs(x - px) < wide)
            slab(m, 12 * big, "3c5561", clear=True); H = np.where(m, 12 * big + np.sqrt(np.clip(wide ** 2 - (x - px) ** 2, 0, None)) * 1.1, H)
    # the needle at the very top
    v = np.clip((40 - y) / 230, 0, 1); wide = np.where(y < 40, 17 * (1 - v) ** 1.4 + 1.6, 0)
    m = (y < 32) & (au < wide); slab(m, 20, "3a5360"); H = np.where(m, 20 + np.sqrt(np.clip(wide ** 2 - u ** 2, 0, None)), H)

    # the window: wedge stones over the arch, dressed ones down the sides, a sill on two brackets
    r = np.where(y < spring, np.hypot(u, y - spring), au)
    d = np.where(y > foot, np.maximum(r - half, y - foot), r - half)
    k = np.arctan2(spring - y, u) * 15 / np.pi
    j = np.where(y < spring, np.abs(k - np.round(k)) / 15 * np.pi * np.maximum(r, 1), np.minimum((y - spring) % 35, 35 - (y - spring) % 35))
    thick = np.where((y < spring) | (np.floor((y - spring) / 35) % 2 == 0), np.float32(30), np.float32(23))
    ring = (d >= 0) & (d < thick) & (y < foot)
    which = np.where(y < spring, np.floor(k + 0.5) + 30, np.floor((y - spring) / 35) + (u > 0) * 10).astype(int)
    tones = s.rng.uniform(-1, 1, 60).astype(np.float32)
    slab(ring, 0, "567680"); H = np.where(ring, 9 + step(0.4, 3.2, np.minimum(np.minimum(d, thick - d), j)) * 6, H)
    alb = np.where(ring[..., None], alb * (1 + tones[np.clip(which, 0, 59)] * 0.17)[..., None], alb)
    hood = (d >= 30) & (d < 37) & (y < spring + 6); slab(hood, 0, "6a8a8d"); H = np.where(hood, 17 + np.sin((d - 30) / 7 * np.pi) * 4, H)
    kw = 12 + (spring - half - y) * 0.16
    m = (au < kw) & (y > spring - half - 47) & (y < spring - half + 3); slab(m, 27, "7b9a98", np.minimum(np.minimum(kw - au, y - spring + half + 47), spring - half + 3 - y), 2.4)
    for ya, yb, over, up in ((foot, foot + 11, 44, 27), (foot + 11, foot + 18, 35, 18)):
        m, dd = rect(cx - half - over, ya, cx + half + over, yb); slab(m, up, "6f8f8f", dd, 2.2)
    for sx in (-1, 1):
        m, dd = rect(cx + sx * (half + 12) - 9, foot + 18, cx + sx * (half + 12) + 9, foot + 46); m &= (y - foot - 18) < 28 - np.abs(x - cx - sx * (half + 12)) * 0.6
        slab(m, 14, "567680", dd, 2.4)
    img = s.light(chips(s, H, 0.45, 0.34), alb, key=1.0, fill=0.40, r=min(1.6, 11 / s.K), ao=0.06)
    img = s.tooth(img, 0.12) * under[..., None]

    # lamps on the ledges: they light the wall from below, green at their foot and blue higher, like all over this city
    for x0, x1, yb, high in floods:
        m = (u > x0) & (u < x1) & (y < yb) & (y > yb - high)
        t = np.clip((yb - y) / high, 0, 1)
        col = np.broadcast_to(rgb("c3e8a4"), img.shape)
        for at, c in ((0.03, "79bd7c"), (0.22, "469a75"), (0.46, "2a7470"), (0.72, "21536c"), (1.0, "1b364a")):
            col = mix(col, rgb(c), step(at - 0.14, at + 0.1, t))
        relief = np.clip(img.mean(-1) / np.maximum(s.soft(img.mean(-1), 30), 0.03), 0.18, 1.75) ** 0.85
        img = mix(img, col * (0.18 + 0.57 * relief)[..., None], m * (1 - step(0.62, 1.0, t)))
    img = np.where((lamps.sum(-1) > 0)[..., None], lamps, img)
    # and the window's own light: on its stones, on its sill, and on what stands close
    warm = np.exp(-np.clip(d, 0, None) / 17) * (d >= 0) + 0.55 * np.exp(-np.clip(d, 0, None) / 62) * (d >= 0)
    img = img * (1 + warm[..., None] * np.array([1.35, 0.55, 0.0], np.float32)) + warm[..., None] * np.array([0.10, 0.045, 0.006], np.float32)
    # the thickness of the wall, seen inside the opening
    deep = 9.0
    t = np.clip(-d / deep, 0, 1)
    jamb = mix(np.broadcast_to(rgb("ffc66f"), img.shape), rgb("6d3a16"), t ** 0.7) * (0.45 + 0.55 * step(0, 1.4, j))[..., None] * (1 + s.noise(13, 3)[..., None] * 0.14)
    img = np.where((d < 0)[..., None], jamb, img)
    a = np.where(d < 0, step(-deep, -deep + 1.2 / min(s.K, 4), d), a)
    return img.astype(np.float32), a.astype(np.float32)


def roofs():
    """The roofs, then the same tower from closer, twice: each takes over while the page goes to the window."""
    s = Sheet(1920, 1080, 2)
    back = gouache(s, beams(s, 1920, 1080), wobble=2, k=0.035)
    back = fade(s, back, "2b7462", 620, 0, 0.75)  # the mist the towers in front leave behind
    def city(c):
        for kind, x, y, k, lean, seed, f in [("slab", 30, 560, 2.2, 0.02, 41, 0), ("needle", 250, 500, 2.3, -0.02, 42, 0), ("plain", 440, 640, 2.3, 0.01, 43, 1), ("steps", 640, 590, 2.4, 0.02, 44, 0), ("empire", 850, 560, 2.5, -0.02, 45, 0), ("slab", 1010, 640, 2.2, 0.01, 46, 1), ("needle", 1770, 470, 2.6, 0.02, 47, 0), ("plain", 1880, 600, 2.4, -0.01, 48, 0)]:
            tower(c, kind, x, y, k, lean, seed, lit=0.12, flip=bool(f))
    def close(c):
        for kind, x, y, k, lean, seed, f in [("empire", 170, 700, 4.6, -0.035, 51, 0), ("plain", 560, 830, 3.9, 0.02, 52, 1), ("steps", 900, 860, 3.6, -0.015, 53, 0), ("slab", 1890, 720, 3.7, 0.03, 54, 1)]:
            tower(c, kind, x, y, k, lean, seed, lit=0.17, amber=0.10, flip=bool(f))
    f_img, f = cloth(s, city); n_img, n = cloth(s, close)
    img = mix(mix(back, haze(f_img, "1f5d57", 0.5), f), n_img, n)
    img = gouache(s, fade(s, img, "0d1a1e", 760, 1090, 0.8), wobble=0.5, k=0.10)
    t_img, t = strips(crown, 1920, 1080, 2, seed=7)
    del back, f_img, f, n_img, n; x, y = s.grid(); inside = (t < 1) & (np.abs(x - WINDOW["cx"]) < WINDOW["half"] + 2) & (np.abs(y - 490) < 160)
    save("roofs", mix(img, t_img, np.where(inside, 1, t)), np.where(inside, t, 1), widths=(3840, 2560, 1920, 1080), q=54, webp=1920)
    for name, part, K, soft, sizes in (("roofs-near", (1024, 171, 640, 640), 4, 26, (2560, 1280)), ("roofs-close", (1206, 322, 276, 330), 12, 14, (3312, 1656))):
        img, a = strips(crown, 1920, 1080, K, part, seed=7, n=8)  # n: by its memory
        save(name, img, a * melt(a, K, soft), widths=sizes, q=54, webp=min(sizes))


def edge():
    """The towers that rise in front of the first screen when one goes down. Their feet are lost in the mist of the roofs; the join is line 690."""
    s = Sheet(1920, 900, 2)
    def back(c):
        for kind, x, y, k, lean, seed, f in [("slab", 90, 330, 3.0, -0.03, 61, 0), ("needle", 420, 340, 3.0, 0.03, 62, 0), ("steps", 800, 330, 3.0, -0.02, 63, 0), ("slab", 1080, 340, 3.0, 0.02, 64, 1), ("needle", 1390, 330, 3.1, -0.03, 65, 0), ("empire", 1700, 330, 3.0, 0.03, 66, 0)]:
            tower(c, kind, x, y, k, lean, seed, lit=0.14, flip=bool(f))
    def front(c):
        for kind, x, y, k, lean, seed, f in [("steps", 230, 270, 4.0, 0.04, 71, 0), ("empire", 640, 250, 4.2, -0.035, 72, 0), ("slab", 1235, 260, 4.2, 0.045, 73, 1), ("plain", 960, 470, 3.6, 0.01, 74, 0), ("steps", 1560, 390, 3.4, -0.03, 75, 1), ("slab", 1900, 210, 4.2, 0.05, 76, 0), ("plain", 10, 430, 3.4, -0.02, 77, 1)]:
            tower(c, kind, x, y, k, lean, seed, lit=0.18, amber=0.10, flip=bool(f))
    b_img, b = cloth(s, back); f_img, f = cloth(s, front)
    img, a = gouache(s, mix(haze(b_img, "1f5d57", 0.42), f_img, f), np.maximum(f, b))
    mist = step(420, 640, s.y)[:, None] * np.ones_like(a)
    img = mix(mix(np.broadcast_to(rgb("2b7462"), img.shape), img, a), np.broadcast_to(rgb("2b7462"), img.shape), mist * 0.97)
    a = np.maximum(a, step(420, 640, s.y)[:, None]) * (1 - step(700, 895, s.y))[:, None]
    save("city-edge", img, a, widths=(3840, 2560, 1920, 1080), q=54, webp=1920)


ALL = dict(sky=sky, far=far, near=near, roofs=roofs, edge=edge)
if __name__ == "__main__":
    for n in sys.argv[1:] or ALL:
        ALL[n]()
