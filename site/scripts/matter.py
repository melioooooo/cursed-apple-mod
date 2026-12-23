"""Paints the matter between two scenes: masonry, earth, fire, the apple's door. All ours, no picture goes in:
heights are drawn, lit from one side, then brushed flat like the game's own paintings.

    python3 scripts/matter.py [name...]        (needs opencv-python-headless, pillow, and rsvg-convert for the emblem)
"""
import subprocess
import sys
from pathlib import Path
import cv2
import numpy as np
from PIL import Image

pub = Path(__file__).resolve().parent.parent / "public"
rng = np.random.default_rng(11)
rgb = lambda s: np.array([int(s[i:i + 2], 16) for i in (0, 2, 4)], np.float32) / 255
soft = lambda x, s: cv2.GaussianBlur(x, (0, 0), s)
step = lambda a, b, x: np.clip((x - a) / (b - a), 0, 1) ** 2 * (3 - 2 * np.clip((x - a) / (b - a), 0, 1))
mix = lambda a, b, t: a * (1 - t[..., None]) + b * t[..., None]


def grid(w, h):
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    return x, y


def noise(w, h, size, octaves=4, sx=1.0, sy=1.0):
    """Clouds between -1 and 1; `size` of the largest ones in pixels, stretched by sx, sy."""
    out, k = np.zeros((h, w), np.float32), 1.0
    for _ in range(octaves):
        g = rng.normal(0, 1, (max(2, int(h / size / sy) + 3), max(2, int(w / size / sx) + 3))).astype(np.float32)
        out += k * cv2.resize(g, (w, h), interpolation=cv2.INTER_CUBIC)
        size, k = max(size / 2, 1), k / 2
    return np.clip(out / 2, -1, 1)


def brush(img, r):
    """Kuwahara: each point takes the calmest of its four corners. Flat strokes, sharp edges."""
    n = r + 1
    mean, var = [], []
    for ax, ay in ((0, 0), (r, 0), (0, r), (r, r)):
        m = cv2.blur(img, (n, n), anchor=(ax, ay))
        mean.append(m)
        var.append((cv2.blur(img * img, (n, n), anchor=(ax, ay)) - m * m).sum(-1))
    best = np.argmin(var, 0)[None, ..., None]
    return np.take_along_axis(np.stack(mean), np.repeat(best, 3, -1), 0)[0]


def light(h, albedo, sun=(-0.45, -0.75, 0.6), key=1.15, fill=0.42, cool=(0.72, 0.92, 1.0), warm=(1.0, 0.93, 0.8), ao=0.05, r=5):
    h = h.astype(np.float32)
    dx, dy = cv2.Sobel(h, cv2.CV_32F, 1, 0, scale=1 / 8), cv2.Sobel(h, cv2.CV_32F, 0, 1, scale=1 / 8)
    s = np.array(sun) / np.linalg.norm(sun)
    lit = np.clip((-dx * s[0] - dy * s[1] + s[2]) / np.sqrt(dx * dx + dy * dy + 1), 0, 1)[..., None]
    shut = np.clip(1 - ao * np.maximum(soft(h, 9) - h, 0) - ao * 0.6 * np.maximum(soft(h, 28) - h, 0), 0.12, 1)[..., None]
    img = albedo * (lit * key * np.array(warm, np.float32) + fill * np.array(cool, np.float32)) * shut
    return brush(np.clip(img, 0, 1).astype(np.float32), r)


def save(name, img, a=None, widths=(1920, 960), q=78):
    pic = np.clip(img, 0, 1) * 255
    if a is not None:
        pic = np.dstack([pic, np.clip(a, 0, 1) * 255])
    pic = Image.fromarray(pic.astype(np.uint8))
    for w in widths:
        im = pic if w == pic.width else pic.resize((w, round(pic.height * w / pic.width)), Image.LANCZOS)
        im.save(pub / f"decor/{name}-{w}.webp", quality=q, alpha_quality=80, method=6)
        print(f"{name}-{w}", im.size, (pub / f"decor/{name}-{w}.webp").stat().st_size // 1024, "KB")


def blocks(w, h, course=92, long=(150, 300), gap=3, deep=7):
    """Courses of cut stone: height, and one tone per stone."""
    height, tone = np.zeros((h, w), np.float32), np.zeros((h, w), np.float32)
    y = -int(rng.integers(0, course // 2))
    while y < h:
        ch = int(course * rng.uniform(0.86, 1.16))
        x = -int(rng.integers(0, long[0]))
        while x < w:
            bw = int(rng.integers(*long))
            ya, yb, xa, xb = max(y, 0), min(y + ch, h), max(x, 0), min(x + bw, w)
            if yb > ya and xb > xa:
                gx, gy = grid(xb - xa, yb - ya)
                gx += xa - x; gy += ya - y
                d = np.minimum(np.minimum(gx, bw - gx), np.minimum(gy, ch - gy)) + noise(xb - xa, yb - ya, 60, 3) * 2.2
                face = (gx / bw - 0.5) * rng.uniform(-13, 13) + (gy / ch - 0.5) * rng.uniform(-9, 9)
                height[ya:yb, xa:xb] = step(gap * 0.2, gap + 5, d) * deep + face * step(gap, gap + 12, d) + rng.uniform(-1.5, 2.5)
                tone[ya:yb, xa:xb] = rng.uniform(-1, 1)
            x += bw
        y += ch
    return height + noise(w, h, 110, 4) * 3, tone


def stone(w, h, base, tone, spread=0.16):
    return np.clip(base * (1 + tone[..., None] * spread + noise(w, h, 220, 4)[..., None] * 0.2), 0, 1)


def soffit(d, joint, tones, deep, far, near):
    """The underside of an arch: brightest at its far edge, where the next scene lights it."""
    t = np.clip(-d / deep, 0, 1)
    c = mix(np.broadcast_to(far, (*d.shape, 3)), near, 1 - t ** 0.8)
    return c * (1 + tones * 0.12)[..., None] * (0.5 + 0.5 * step(0, 3.5, joint))[..., None] * (1 + noise(*d.shape[::-1], 70, 3)[..., None] * 0.12)


def ring(x, y, cx, cy, rx, ry, thick, n, power=2.0):
    """An arch of n wedge stones around an ellipse: (0 inside .. 1 outside of the opening), its mask, its height, tones, distance to a joint."""
    u, v = (x - cx) / rx, (y - cy) / ry
    d = ((np.abs(u) ** power + np.abs(v) ** power) ** (1 / power) - 1) * min(rx, ry)
    ang = np.arctan2(v, u)
    k = (ang + np.pi) / (2 * np.pi) * n * 2
    f = np.abs(k - np.round(k)) / (n * 2) * 2 * np.pi * (rx + ry) / 2
    band = (d > 0) & (d < thick)
    j = np.minimum(np.minimum(d, thick - d), f)
    tones = rng.uniform(-1, 1, 2 * n + 2)[np.floor(k).astype(int)]
    return d, band, step(1, 8, j) * 13 + 6, tones.astype(np.float32), f


TAN, COAL = rgb("b58a62"), rgb("070b0d")


def arch():
    """From the balcony of the top floor down to the street: balusters, a ledge, courses of stone, a wide arch."""
    w, h = 1920, 1560
    x, y = grid(w, h)
    H, tone = blocks(w, h)
    # cold light of the room above, warm light of the street below
    base = mix(np.broadcast_to(rgb("38524f"), (h, w, 3)), TAN, step(250, 1050, y + noise(w, h, 500, 2) * 160))
    # the arch: its springers leave by the sides of the window
    d, band, rh, rt, jt = ring(x, y, w / 2, h + 40, 1010, 640, 118, 27, 2.25)
    H = np.where(band, rh + 14, H); tone = np.where(band, rt * 0.8, tone)
    key = np.abs(x - w / 2) < 62 + (h - y - 500) * 0.10
    key &= (d > -16) & (d < 165)
    H = np.where(key, 38 + (x - w / 2) * 0.09, H); tone = np.where(key, 0.5, tone)
    alb = stone(w, h, base, tone)
    # handrail and ledges, a profile of rounds and hollows
    def moulding(y0, prof):
        nonlocal H, alb
        for size, up, bulge in prof:
            m = (y >= y0) & (y < y0 + size)
            t = np.clip((y - y0) / size, 0, 1)
            joint = step(0, 7, np.abs((x + y0 * 3) % 418 - 209) * -1 + 209)
            H = np.where(m, up + np.sin(t * np.pi) * bulge - (1 - joint) * 6 + noise(w, h, 90, 3) * 1.6, H)
            y0 += size
        return y0
    a = np.ones((h, w), np.float32)
    top = 226
    moulding(0, [(10, 20, 3), (30, 30, 12), (12, 16, 2)])
    moulding(top - 24, [(24, 24, 4), (16, 38, 8), (44, 30, 14), (12, 14, 2)])
    # balusters: turned stone, one sees the room between them; a square post now and then
    rail, foot = 52, top - 24
    t = np.clip((y - rail) / (foot - rail), 0, 1)
    prof = 15 + 21 * np.exp(-((t - 0.66) / 0.19) ** 2) + 11 * np.exp(-((t - 0.05) / 0.06) ** 2) + 14 * np.exp(-((t - 0.985) / 0.05) ** 2) + 9 * np.exp(-((t - 0.2) / 0.03) ** 2)
    gap = 76.8
    bx = (x % gap) - gap / 2
    turned = np.sqrt(np.clip(prof ** 2 - bx ** 2, 0, None)) * 1.15
    post = np.abs(x % (gap * 5) - gap * 2.5) < 47
    pz = np.minimum(step(0, 10, 47 - np.abs(x % (gap * 5) - gap * 2.5)) * 26, 26) + 14
    inrow = (y >= rail) & (y < foot)
    H = np.where(inrow, np.where(post, pz, turned), H)
    a = np.where(inrow, np.where(post, 1, np.clip(prof - np.abs(bx) + 0.5, 0, 1)), a)
    alb = np.where((y < top + 48)[..., None], stone(w, h, mix(np.broadcast_to(rgb("3d5a57"), (h, w, 3)), rgb("6d7263"), step(40, 420, y)), noise(w, h, 300, 2), 0.2), alb)
    img = light(H, alb)
    img *= 1 - 0.45 * (np.exp(-np.clip(y - top - 48, 0, None) / 70) * (y > top + 48))[..., None]  # shade under the ledge
    # the underside of the arch, lit by the street
    deep = 58
    under = step(-deep, -deep + 3, d)
    img = np.where((d < 0)[..., None], soffit(d, jt, rt, deep, rgb("c08a55"), rgb("3a2415")), img)
    a = np.where(d < 0, under, a)
    # the sides fall in the dark
    img *= (1 - 0.34 * (np.abs(x / w - 0.5) * 2) ** 2.6)[..., None]
    save("arch", img, a, q=74)
    # the same ledge, alone: what joins two scenes when nothing moves
    cutoff = 372
    save("ledge", img[top - 24:cutoff] * np.array([1, 0.97, 0.9]), step(0, 1, (cutoff - y[top - 24:cutoff]) / 8), widths=(1920, 960), q=70)


def stones(w, h, count, size, zone):
    """Boulders and pebbles pressed in the ground: height, tone and mask."""
    H, tone, M = (np.zeros((h, w), np.float32) for _ in range(3))
    x, y = grid(w, h)
    wob = noise(w, h, 46, 3)
    for _ in range(count):
        s = size[0] * (size[1] / size[0]) ** (rng.random() ** 2.2)
        cx, cy = rng.uniform(0, w), rng.uniform(*zone)
        R = int(s * 3)
        ya, yb, xa, xb = int(max(cy - R, 0)), int(min(cy + R, h)), int(max(cx - R, 0)), int(min(cx + R, w))
        if yb - ya < 4 or xb - xa < 4 or M[ya:yb, xa:xb].mean() > 0.06:
            continue
        gx, gy, ang = x[ya:yb, xa:xb] - cx, y[ya:yb, xa:xb] - cy, rng.uniform(-0.5, 0.5)
        u, v = (gx * np.cos(ang) + gy * np.sin(ang)) / (s * 1.35), (-gx * np.sin(ang) + gy * np.cos(ang)) / (s * 0.8)
        # planes cut round a lump: faceted, like the rocks of the game
        cuts = [(np.cos(t), np.sin(t), rng.uniform(0.72, 1.0)) for t in (np.arange(9) + rng.uniform(0, 0.9, 9)) * 2 * np.pi / 9]
        r = np.max([(u * c + v * q) / k for c, q, k in cuts], 0) + wob[ya:yb, xa:xb] * 0.07
        m = r < 1
        lump = np.min([np.full_like(r, 0.62)] + [(1 - (u * c + v * q) / k) * rng.uniform(0.9, 2.2) for c, q, k in cuts], 0) * s * 0.75
        H[ya:yb, xa:xb] = np.where(m, lump + 5, H[ya:yb, xa:xb]); M[ya:yb, xa:xb] = np.maximum(M[ya:yb, xa:xb], m); tone[ya:yb, xa:xb] = np.where(m, rng.uniform(-1, 1), tone[ya:yb, xa:xb])
    return H, tone, M


def roots(w, h, starts, long):
    pts_h = np.zeros((h, w), np.float32)
    def grow(x, y, ang, r, left):
        while left > 0 and r > 1.6:
            nx, ny = x + np.cos(ang) * 9, y + np.sin(ang) * 9
            cv2.line(pts_h, (int(x), int(y)), (int(nx), int(ny)), float(r), int(max(2, r * 2)), cv2.LINE_AA)
            x, y, left = nx, ny, left - 9
            ang += rng.normal(0, 0.17) + (np.pi / 2 - ang) * 0.035
            r *= 0.985
            if rng.random() < 0.055:
                grow(x, y, ang + rng.choice([-1, 1]) * rng.uniform(0.5, 1.0), r * 0.62, left * 0.6)
    for x, r in starts:
        grow(x, 60, np.pi / 2 + rng.uniform(-0.5, 0.5), r, long)
    return pts_h


def earth():
    """Under the pavement: turf, a layer of slabs, ground and boulders, then the vault of the station, broken open."""
    w, h = 1920, 1800
    x, y = grid(w, h)
    warp = noise(w, h, 420, 3)
    lay = y + warp * 90 + (x - w / 2) * 0.05
    # beds of ground: each its colour and grain
    beds = [(0, "7a5636"), (230, "5b3b25"), (420, "6e4a2e"), (560, "48301f"), (800, "573a28"), (960, "35281f"), (1180, "2c2a2b"), (1500, "2b3644")]
    base = np.broadcast_to(rgb(beds[0][1]), (h, w, 3)).copy()
    H = noise(w, h, 130, 5, 2.4, 0.8) * 26 + noise(w, h, 26, 3, 1.6, 0.8) * 7
    for at, c in beds[1:]:
        t = step(at - 7, at + 7, lay)
        base = mix(base, rgb(c), t); H -= t * 7
    alb = np.clip(base * (1 + noise(w, h, 90, 4, 2.2, 0.7)[..., None] * 0.34), 0, 1)
    sh, st, sm = stones(w, h, 420, (9, 104), (190, 1330))
    H = np.where(sm > 0, H * 0.25 + sh, H - soft(sm, 7) * 8)
    alb = np.where((sm > 0)[..., None], mix(np.broadcast_to(rgb("8a6a4c"), (h, w, 3)), rgb("4a5560"), step(350, 1250, y)) * (1 + st * 0.2)[..., None], alb)
    rt = soft(roots(w, h, [(170, 13), (480, 7), (760, 17), (1130, 8), (1420, 14), (1770, 9)], 760), 1.2)
    H = np.where(rt > 0.6, H + rt * 2.2, H)
    alb = np.where((rt > 0.6)[..., None], rgb("8d6a47"), alb)
    # slabs of the path, seen from the side
    ground = 74 + noise(w, 1, 300, 3)[0] * 16
    k = -60
    while k < w:
        bw = int(rng.integers(170, 330)); tilt = rng.uniform(-0.03, 0.03); y0 = 62 + rng.uniform(-5, 9)
        m = (x > k + 5) & (x < k + bw - 5) & (y > y0 + (x - k) * tilt) & (y < y0 + 46 + (x - k) * tilt * 0.4 + warp * 9)
        e = np.minimum(np.minimum(x - k - 5, k + bw - 5 - x), np.minimum(y - y0 - (x - k) * tilt, y0 + 46 - y))
        H = np.where(m, 24 + step(0, 9, e) * 10 + (y - y0) * -0.12, H); alb = np.where(m[..., None], rgb("a98c69") * rng.uniform(0.82, 1.08), alb)
        k += bw
    # the vault: a ring of cut stone, bitten by the fall
    cx, cy, rx, ry = w / 2, h + 60, 1060, 520
    d, band, rh, rtone, jt = ring(x, y, cx, cy, rx, ry, 104, 31, 2.2)
    _, band2, rh2, rtone2, _ = ring(x, y, cx, cy, rx + 112, ry + 112, 86, 37, 2.2)
    band2 &= rtone2 > -0.15  # whole stones have come away
    H = np.where(band, rh + 16, np.where(band2, rh2 + 6, H))
    alb = np.where(band[..., None], rgb("62727f") * (1 + rtone * 0.17)[..., None], np.where(band2[..., None], rgb("4d5a64") * (1 + rtone2 * 0.2)[..., None], alb))
    img = light(H, alb, r=5)
    # blue light of the hall comes up from the hole
    glow = np.exp(-np.clip(d, 0, None) / 210)[..., None]
    img = img * (1 - 0.35 * glow) + (img * 1.2 + 0.02) * np.array([0.45, 0.8, 1.15]) * glow * 0.45
    img *= (1 - 0.38 * np.exp(-((y - 760) / 330) ** 2))[..., None]  # darkest halfway down
    deep = 56
    img = np.where((d < 0)[..., None], soffit(d, jt, rtone, deep, rgb("5d86a8"), rgb("142230")), img)
    a = np.where(d < 0, step(-deep, -deep + 3, d), 1).astype(np.float32)
    # turf: blades standing on the edge
    top = np.minimum(ground, 66)
    tuft = np.zeros((h, w), np.float32); col = np.zeros((h, w, 3), np.float32)
    for _ in range(5200):
        gx = rng.uniform(-10, w + 10); clump = 0.35 + 0.65 * np.clip(noise_at(gx), 0, 1)
        L = rng.uniform(12, 58) * clump; lean = rng.normal(0, 0.35)
        gy = top[int(np.clip(gx, 0, w - 1))] + rng.uniform(0, 16)
        p = np.array([(gx - 2.6, gy), (gx + 2.6, gy), (gx + lean * L, gy - L)], np.float32)
        c = mixc(rgb("4c4a22"), rgb("b08b3c"), rng.random() ** 1.6) * rng.uniform(0.6, 1.1)
        cv2.fillConvexPoly(col, (p * 16).astype(np.int32), tuple(map(float, c)), cv2.LINE_AA, 4)
        cv2.fillConvexPoly(tuft, (p * 16).astype(np.int32), 1.0, cv2.LINE_AA, 4)
    a = np.where(y < top[None], 0, a)
    img = mix(img, col, np.clip(tuft, 0, 1)); a = np.maximum(a, tuft)
    img *= (1 - 0.3 * (np.abs(x / w - 0.5) * 2) ** 2.6)[..., None]
    save("earth", img, a, q=70)


_clumps = noise(2200, 1, 120, 3)[0]
noise_at = lambda x: _clumps[int(np.clip(x + 20, 0, 2199))] * 1.6 + 0.35
mixc = lambda a, b, t: a * (1 - t) + b * t


def fire():
    """The edge of the fire that eats the hall: `fire-mask` cuts the machine room, `fire` is the burning rim on it."""
    w, h = 1600, 640
    x, y = grid(w, h)
    wx, wy = noise(w, h, 260, 3) * 46, noise(w, h, 260, 3) * 40
    n = cv2.remap(noise(w, h, 150, 5, 0.6, 2.9), x + wx, y + wy, cv2.INTER_LINEAR, borderMode=cv2.BORDER_REFLECT)
    big = noise(w, h, 520, 2, 1, 4)
    v = (y / h - 0.52) * 3.6 + n * 0.8 + big * 0.34 + 0.34 * np.cos((x / w - 0.5) * np.pi * 2)  # it climbs higher in the middle
    v = np.where(y < 60, v - (60 - y) / 18, v); v += step(h - 260, h - 40, y) * 1.6
    a = step(-0.06, 0.06, v)
    Image.fromarray(np.dstack([np.zeros((h, w, 3), np.uint8), (a * 255).astype(np.uint8)])).save(pub / "decor/fire-mask.webp", quality=1, alpha_quality=60, method=6)
    # the rim: charred ahead of it, then embers, then flame that thins out
    v = brush(np.repeat(v[..., None], 3, -1).astype(np.float32), 5)[..., 0]
    col = np.zeros((h, w, 3), np.float32)
    for at, c in [(-0.6, "0b0a0c"), (-0.14, "2a120a"), (-0.05, "a8340f"), (0.03, "f08a2c"), (0.12, "ffd58a"), (0.26, "f4a043"), (0.55, "c4581e"), (0.95, "4a2010")]:
        col = mix(col, rgb(c), step(at - 0.06, at + 0.05, v))
    al = np.maximum(step(-0.55, -0.02, v) * (v < 0) * 0.92, (v >= 0) * (1 - step(0.16, 1.0, v)))
    al *= step(0, 40, y) * step(10, 230, h - y)
    sparks = np.zeros((h, w), np.float32)
    for _ in range(170):
        sx, sy = rng.uniform(0, w), rng.uniform(20, h * 0.62)
        cv2.ellipse(sparks, (int(sx), int(sy)), (int(rng.integers(1, 4)), int(rng.integers(2, 7))), rng.uniform(-30, 30), 0, 360, 1.0, -1, cv2.LINE_AA)
    sparks *= step(-1.7, -0.2, v) * (v < 0)
    save("fire", mix(col, rgb("ffb347"), sparks), np.maximum(al, sparks), widths=(1600, 800), q=66)


def window():
    """The one lit window of the city, big enough to go through."""
    w, h = 1200, 1500
    x, y = grid(w, h)
    ox, oy, hw, spring, foot = w / 2, 520, 270, 560, 1130  # opening: centre, half width, spring line, sill
    H, tone = blocks(w, h, 84, (120, 230))
    alb = stone(w, h, rgb("2f4a55"), tone, 0.18)
    r = np.where(y < spring, np.hypot(x - ox, y - spring), np.abs(x - ox))
    d = np.where(y > foot, np.maximum(r - hw, y - foot), r - hw)
    arc = np.arctan2(y - spring, x - ox); k = arc * 17 / np.pi
    f = np.abs(k - np.round(k)) / 17 * np.pi * hw
    j = np.where(y < spring, f, np.minimum((y - spring) % 95, 95 - (y - spring) % 95))
    band = (d >= 0) & (d < 74) & (y < foot)
    H = np.where(band, 14 + step(1, 9, np.minimum(np.minimum(d, 74 - d), j)) * 14, H); alb = np.where(band[..., None], stone(w, h, rgb("4a6a70"), noise(w, h, 200, 2)), alb)
    for a0, a1, over, up in [(foot, foot + 34, 116, 44), (foot + 34, foot + 60, 92, 28)]:
        m = (y >= a0) & (y < a1) & (np.abs(x - ox) < hw + over)
        H = np.where(m, up + step(0, 8, np.minimum(y - a0, a1 - y)) * 8, H); alb = np.where(m[..., None], rgb("5b7a7c"), alb)
    img = light(H, alb, key=0.9)
    # warm light on the inside of the opening
    img = np.where((d < 0)[..., None], soffit(d, j, tone * 0, 34, rgb("f0ae5a"), rgb("4a2611")), img)
    img = np.where(((d >= 0) & (d < 90))[..., None], img * (1 + np.exp(-np.clip(d, 0, None) / 26)[..., None] * np.array([0.9, 0.45, 0.05])), img)
    a = step(-34, -31, d).astype(np.float32)
    # outside, it goes back into the painted tower
    q = np.maximum(np.abs(x - ox) / (w / 2), np.abs(y - 760) / 740) + noise(w, h, 260, 2) * 0.05
    save("window", img, a * (1 - step(0.62, 0.96, q)), widths=(1200,), q=72)


def emblem(size):
    png = subprocess.run(["rsvg-convert", "-h", str(size), pub / "brand/symbol.svg"], capture_output=True, check=True).stdout
    return cv2.imdecode(np.frombuffer(png, np.uint8), cv2.IMREAD_UNCHANGED)[..., 3].astype(np.float32) / 255


DOOR = dict(cx=1344, half=205, spring=455, crown=250, floor=905)  # on a 1920x1080 sheet; the page uses the same numbers


def door():
    """The apple's door: the wall and floor round it, then its two leaves."""
    w, h = 1920, 1080
    x, y = grid(w, h)
    c, half, spring, crown, floor = DOOR.values()
    ry = spring - crown
    H, tone = blocks(w, h, 104, (190, 340))
    base = mix(np.broadcast_to(rgb("22363a"), (h, w, 3)), rgb("3d3a30"), np.exp(-((x - c) / 520) ** 2))
    alb = stone(w, h, base, tone, 0.12)
    e = np.where(y < spring, (np.hypot((x - c) / half, (y - spring) / ry) - 1) * min(half, ry), np.abs(x - c) - half)
    # surround: wedge stones over the arch, dressed blocks down the sides, a keystone
    ang = np.arctan2((y - spring) / ry, (x - c) / half); k = ang * 13 / np.pi
    j = np.where(y < spring, np.abs(k - np.round(k)) / 13 * np.pi * half, np.minimum((y - spring) % 97, 97 - (y - spring) % 97))
    row = np.where(y < spring, np.floor(k + 0.5) + 40, np.floor((y - spring) / 97) + (x > c) * 9)
    band = (e >= 0) & (e < 62) & (y < floor)
    H = np.where(band, 22 + step(1, 8, np.minimum(np.minimum(e, 62 - e), j)) * 12, H)
    tones = rng.uniform(-1, 1, 200)
    alb = np.where(band[..., None], stone(w, h, rgb("6b6553"), tones[np.clip(row.astype(int) + 60, 0, 199)].astype(np.float32), 0.14), alb)
    rim = (e >= 62) & (e < 80) & (y < floor)
    H = np.where(rim, 34 + np.sin((e - 62) / 18 * np.pi) * 7, H); alb = np.where(rim[..., None], rgb("7a705a"), alb)
    keym = (np.abs(x - c) < 34 + (spring - y - ry) * 0.12) & (y > crown - 96) & (y < crown + 10)
    H = np.where(keym, 50 + step(0, 8, np.minimum(y - crown + 96, 34 - np.abs(x - c) + 10)) * 8, H); alb = np.where(keym[..., None], rgb("857a60"), alb)
    # plinth
    pl = (y > floor - 62) & (y < floor) & (e >= 80)
    H = np.where(pl, 20 + step(0, 12, y - floor + 62) * 12, H); alb = np.where(pl[..., None], rgb("2f3f3f"), alb)
    img = light(H, alb, sun=(0.3, -0.75, 0.6), key=0.95, fill=0.4)
    img *= (0.42 + 0.58 * np.exp(-((x - c) / 560) ** 2) * (0.45 + 0.55 * step(-120, 380, y)))[..., None]  # calm and dark where the words are
    # the floor: big worn flags, in perspective
    t = np.clip((y - floor) / (h - floor), 1e-3, 1); z = 1 / (0.24 + t * 0.9)
    fx, fz = (x - c) * z / 230, z * 2.6
    rowf = np.floor(fz); fx = fx + (rowf % 2) * 0.5
    gx, gz = np.abs(fx - np.round(fx)), np.abs(fz - np.round(fz))
    fh = np.minimum(step(0.0, 0.035, gx), step(0.0, 0.07, gz))
    tid = ((np.round(fx + 0.5) * 7 + rowf * 13) % 97).astype(int)
    flo = rgb("35403d") * (1 + rng.uniform(-1, 1, 100)[np.clip(tid, 0, 99)] * 0.16)[..., None] * (0.35 + 0.65 * fh)[..., None]
    flo = flo * (0.9 + noise(w, h, 130, 4, 3, 0.7)[..., None] * 0.22) * (0.55 + 0.5 * np.exp(-((x - c) / 620) ** 2))[..., None]
    img = np.where((y >= floor)[..., None], brush(flo.astype(np.float32), 5), img)
    img *= (1 - 0.5 * np.exp(-np.abs(y - floor) / 12) * (e > 0))[..., None]
    img = mix(img, COAL, 1 - step(0, 210, y))  # its top is lost in the page's night
    # the thickness of the wall, seen inside the doorway
    deep = 24
    jamb = (e < 0) & (y < floor)
    img = np.where(jamb[..., None], soffit(e, j, np.zeros_like(e), deep, rgb("8d7450"), rgb("241c14")), img)
    save("door", img, np.where(jamb, step(-deep, -deep + 2, e), 1), q=76)

    # The leaves, side by side: black iron over oak, a brass apple across both
    k = 2.3
    W, HH = int(2 * half * k), int((floor - crown) * k)
    x, y = grid(W, HH)
    sp, m = ry * k, W / 2
    top = np.where(y < sp, (1 - np.hypot((x - m) / m, (y - sp) / sp)) * min(m, sp), 1e3)
    side = np.minimum(x, W - x)
    d = np.minimum(np.minimum(top, side), np.minimum(HH - y, np.abs(x - m)))
    H = step(0, 8, d) * 14
    grain = noise(W, HH, 26, 4, 0.5, 9) * 0.5 + noise(W, HH, 240, 3, 0.5, 3) * 0.5
    alb = rgb("5a3a22") * (1 + grain * 0.5)[..., None]
    frame = d < 46
    alb = np.where(frame[..., None], rgb("3c4a48") * (1 + noise(W, HH, 80, 4) * 0.18)[..., None], alb)
    H = np.where(frame, 24 + step(0, 7, np.minimum(d, 46 - d)) * 10, H - 6 + grain * 3)
    planks = np.abs(((np.abs(x - m) - 46) % 88) - 44) > 41
    H = np.where(planks & ~frame, H - 7, H)
    for yy in (0.30, 0.66, 0.885):  # iron bands
        b = np.abs(y - HH * yy); s = b < 27
        H = np.where(s & (d > 6), 32 + step(0, 6, 27 - b) * 9, H); alb = np.where((s & (d > 6))[..., None], rgb("43524f") * (1 + noise(W, HH, 60, 3) * 0.18)[..., None], alb)
        for q in np.arange(60, m, 74):
            for sx in (m - q, m + q):
                r = np.hypot(x - sx, y - HH * yy)
                H = np.where(r < 11, 44 + np.sqrt(np.clip(121 - r * r, 0, None)), H); alb = np.where((r < 11)[..., None], rgb("8d7a4c"), alb)
    ap = np.zeros((HH, W), np.float32); em = emblem(int(HH * 0.27)); y0, x0 = int(HH * 0.345), int(m - em.shape[1] / 2)
    disc = 1 - np.hypot(x - m, y - (y0 + em.shape[0] / 2)) / (em.shape[0] * 0.66)
    on = disc > 0
    rr = disc * em.shape[0] * 0.66
    H = np.where(on, 40 + step(0, 8, rr) * 8 - step(16, 24, rr) * 9, H); alb = np.where(on[..., None], np.where((rr < 22)[..., None], rgb("a8874a"), rgb("253230")), alb)
    ap[y0:y0 + em.shape[0], x0:x0 + em.shape[1]] = em
    H += soft(ap, 2.2) * 20; alb = mix(alb, rgb("c99a48"), np.clip(ap, 0, 1)); alb = np.where((ap > 0.5)[..., None], alb * (1 + noise(W, HH, 70, 5) * 0.4)[..., None], alb)
    seam = np.abs(x - m) < 3
    H = np.where(seam, 0, H)
    for sx in (m - 26, m + 26):  # handles
        r = np.minimum(np.abs(x - sx), 40); on = (r < 9) & (np.abs(y - HH * 0.775) < 78)
        H = np.where(on, 60 + np.sqrt(np.clip(81 - r * r, 0, None)) * 1.6, H); alb = np.where(on[..., None], rgb("d8a850"), alb)
    img = light(H, alb, sun=(0.25, -0.8, 0.55), key=1.1, fill=0.42, ao=0.04, r=4)
    img *= np.where(seam, 0.2, 1)[..., None]
    save("leaves", img, np.clip(top + 0.5, 0, 1), widths=(W,), q=78)


ALL = dict(arch=arch, earth=earth, fire=fire, window=window, door=door)
for n in sys.argv[1:] or ALL:
    rng = np.random.default_rng(11)
    ALL[n]()
