"""Paints the matter between two scenes and what stands in front of them: masonry, windows, earth, fire, the shop, the apple's door.
All ours, no picture goes in: heights are drawn, lit by the moon, then brushed flat like the game's own paintings (paint.py).

    nice -n 19 python3 scripts/matter.py [name...]        (needs opencv-python-headless, pillow, pycairo, and rsvg-convert for the emblem)
"""
import subprocess
import sys
import cv2
import numpy as np
from PIL import Image
from city import INK, box, cloth, gouache, hx, poly, ramp
from paint import Sheet, chips, decor, melt, mix, rgb, save, step, stones, strips

COLD, TAN, COAL = rgb("304b4a"), rgb("b98d63"), rgb("070b0d")
BIG = (3840, 2560, 1920, 1280)


def wide(s, c):
    return np.broadcast_to(rgb(c) if isinstance(c, str) else c, (s.H, s.W, 3))


def worn(s, base, tone, spread=0.15, k=0.2):
    return base * (1 + tone * spread + s.noise(220, 5) * k)[..., None]


def ring(s, x, y, cx, cy, rx, ry, thick, n, power=2.0):
    """An arch of n wedge stones round an opening: (0 inside .. outside), its mask, its height, tones, distance to a joint."""
    u, v = (x - cx) / rx, (y - cy) / ry
    d = ((np.abs(u) ** power + np.abs(v) ** power) ** (1 / power) - 1) * min(rx, ry)
    k = (np.arctan2(v, u) + np.float32(np.pi)) / (2 * np.pi) * n * 2
    f = np.abs(k - np.round(k)) / (n * 2) * 2 * np.pi * (rx + ry) / 2
    band = (d > 0) & (d < thick)
    j = np.minimum(np.minimum(d, thick - d), f)
    tones = s.rng.uniform(-1, 1, 2 * n + 2).astype(np.float32)[np.floor(k).astype(int)]
    return d, band, step(1, 8, j) * 13 + 6, tones, f


def soffit(s, d, joint, tones, deep, far, near):
    """The underside of an arch: brightest at its far edge, where the next scene lights it."""
    t = np.clip(-d / deep, 0, 1)
    c = mix(wide(s, far), rgb(near), 1 - t ** 0.8)
    return c * ((1 + tones * 0.12) * (0.5 + 0.5 * step(0, 3.5, joint)) * (1 + s.noise(70, 4) * 0.14))[..., None]


def moulding(s, x, y, H, y0, prof, dent=0.0):
    """A ledge: a run of rounds and flats, (height, how far out, how round)."""
    for size, up, bulge in prof:
        m = (y >= y0) & (y < y0 + size); t = np.clip((y - y0) / size, 0, 1)
        joint = step(0, 5, 209 - np.abs((x + y0 * 3) % 418 - 209))
        H = np.where(m, up + np.sin(t * np.pi) * bulge - (1 - joint) * 5, H)
        y0 += size
    if dent:
        m = (y >= y0) & (y < y0 + dent) & (np.abs((x % 40) - 20) < 12)
        H = np.where(m, 17 + step(0, 4, 12 - np.abs((x % 40) - 20)) * 5, H)
    return H


def balcony():
    """The balcony of the top floor: one sees the room between its balusters. Below its ledge the wall of `wall` goes on."""
    def paint(s):
        x, y = s.grid(); rail, foot, end = 46, 206, 276
        H = s.full()
        H = moulding(s, x, y, H, 0, [(9, 22, 3), (28, 32, 13), (9, 18, 2)])
        H = moulding(s, x, y, H, foot, [(20, 26, 4), (15, 40, 9), (11, 30, 4), (24, 24, 10)])
        a = step(-0.6, 0.6, y) * (y < end)
        # turned stone, and a square post now and then
        t = np.clip((y - rail) / (foot - rail), 0, 1)
        prof = 14 + 21 * np.exp(-((t - 0.66) / 0.19) ** 2) + 11 * np.exp(-((t - 0.05) / 0.06) ** 2) + 14 * np.exp(-((t - 0.985) / 0.05) ** 2) + 9 * np.exp(-((t - 0.2) / 0.03) ** 2)
        gap = 76.8
        bx = (x % gap) - gap / 2; px = np.abs(x % (gap * 5) - gap * 2.5)
        post, row = px < 47, (y >= rail) & (y < foot)
        pd = np.minimum(np.minimum(47 - px, y - rail), foot - y)
        pz = 16 + step(0, 7, pd) * 24 - step(14, 19, pd) * 8
        H = np.where(row, np.where(post, pz, np.sqrt(np.clip(prof ** 2 - bx ** 2, 0, None)) * 1.15), H)
        a = np.where(row, np.where(post, 1, np.clip((prof - np.abs(bx)) * s.K / 2 + 0.5, 0, 1)), a)
        img = s.tooth(s.light(chips(s, H, 0.7), worn(s, mix(wide(s, "3f625e"), rgb("74857a"), step(0, 270, y)), s.noise(300, 2)), r=2.4), 0.12)
        # the light of the room falls on it from behind, the wall under it stays in its shade
        shade = np.exp(-np.clip(y - end, 0, None) / 34) * 0.72 * (y >= end)
        return np.where((y >= end)[..., None], COAL, img), np.maximum(a, shade).astype(np.float32)
    img, a = strips(paint, 1920, 420, 2)
    save("balcony", img, a, widths=BIG, q=56, webp=1280)


def wall():
    """The front of the building, cold: a tile whose top meets its foot, in a joint between two courses."""
    def paint(s):
        x, y = s.grid(); H, tone = stones(s, 92, (150, 300), 3, 7, (0, 0, 1920, 1104), rows=12)
        H = chips(s, H + s.noise(110, 4) * 3)
        return s.tooth(s.light(H, worn(s, wide(s, COLD), tone), r=3), 0.12), s.full(1)
    img, _ = paint(Sheet(1920, 1104, 4 / 3, wrap=True))
    save("wall", img, widths=(2560, 1280), q=50, webp=1280)


def arch():
    """The foot of the front: a ledge, courses of stone that warm up, and the wide arch the street begins under."""
    def paint(s):
        w, h = 1920, 1200; x, y = s.grid()
        H, tone = stones(s, 92, (150, 300), 3, 7, (0, 0, w, h)); H = H + s.noise(110, 4) * 3
        base = mix(wide(s, COLD), TAN, step(60, 760, y + s.noise(500, 2) * 130))
        d, band, rh, rt, jt = ring(s, x, y, w / 2, h + 40, 1010, 640, 118, 27, 2.25)
        H = np.where(band, rh + 14, H); tone = np.where(band, rt * 0.8, tone)
        hood = (d >= 118) & (d < 134); H = np.where(hood, 34 + np.sin((d - 118) / 16 * np.pi) * 6, H)
        key = (np.abs(x - w / 2) < 60 + (h - y - 480) * 0.10) & (d > -16) & (d < 172)
        kd = np.minimum(60 + (h - y - 480) * 0.10 - np.abs(x - w / 2), np.minimum(d + 16, 172 - d))
        H = np.where(key, 32 + step(0, 9, kd) * 12 - step(18, 24, kd) * 5, H); tone = np.where(key, 0.5, tone)
        H = moulding(s, x, y, H, 0, [(16, 24, 4), (30, 38, 13), (12, 26, 3)], dent=26)
        img = s.tooth(s.light(chips(s, H), worn(s, base, tone), r=3), 0.12)
        img *= 1 - 0.5 * (np.exp(-np.clip(y - 58, 0, None) / 40) * (y > 58) * (np.abs((x % 40) - 20) >= 12))[..., None]
        deep = 58
        img = np.where((d < 0)[..., None] & ~key[..., None], soffit(s, d, jt, rt, deep, "cb935c", "3a2415"), img)
        # lamps of the street, on the edge of the stones
        img *= 1 + (np.exp(-np.clip(d, 0, None) / 60) * (d >= 0))[..., None] * np.array([0.34, 0.2, 0.05], np.float32)
        a = np.where((d < 0) & ~key, step(-deep, -deep + 2, d), 1)
        return img * (1 - 0.34 * (np.abs(x / w - 0.5) * 2) ** 2.6)[..., None], a.astype(np.float32)
    img, a = strips(paint, 1920, 1200, 2)
    save("arch", img, a, widths=BIG, q=54, webp=1280)


def ledge():
    """What joins two scenes when nothing moves: the same ledge, alone."""
    def paint(s):
        x, y = s.grid(); H = moulding(s, x, y, s.full(), 0, [(16, 24, 4), (30, 38, 13), (12, 26, 3), (40, 16, 4), (12, 26, 5)])
        img = s.tooth(s.light(chips(s, H, 0.7), worn(s, mix(wide(s, "4a6a66"), rgb("7d7864"), step(0, 110, y)), s.noise(300, 2)), r=2.4), 0.1)
        shade = np.exp(-np.clip(y - 110, 0, None) / 18) * 0.8 * (y >= 110)
        return np.where((y >= 110)[..., None], COAL, img), np.where(y < 110, 1, shade).astype(np.float32)
    save("ledge", *strips(paint, 1920, 170, 2, n=1), widths=BIG, q=54, webp=1280)


FLAT = dict(cx=200, half=122, spring=192, foot=556)  # one of the six windows of the front, on a 400 x 640 sheet; src/styles.css has them in %


def flat():
    """One of the six windows of the front, by night (`flat`) and with its lamp on (`flat-lit`)."""
    cx, half, spring, foot = FLAT.values()
    def paint(s, lamp):
        x, y = s.grid(); u = x - cx; au = np.abs(u)
        r = np.where(y < spring, np.hypot(u, y - spring), au)
        d = np.where(y > foot, np.maximum(r - half, y - foot), r - half)
        k = np.arctan2(spring - y, u) * 11 / np.float32(np.pi)
        course = 52.0
        j = np.where(y < spring, np.abs(k - np.round(k)) / 11 * np.pi * np.maximum(r, 1), np.minimum((y - spring) % course, course - (y - spring) % course))
        thick = np.where((y < spring) | (np.floor((y - spring) / course) % 2 == 0), np.float32(44), np.float32(32))
        H, a = s.full(), s.full(); alb = wide(s, "4d6c68").copy()
        tones = s.rng.uniform(-1, 1, 60).astype(np.float32)[np.clip(np.where(y < spring, np.floor(k + 0.5) + 30, np.floor((y - spring) / course) + (u > 0) * 10), 0, 59).astype(int)]
        def put(m, h, c):
            nonlocal H, a, alb
            H = np.where(m, h, H); a = np.where(m, 1, a); alb = np.where(m[..., None], c if isinstance(c, np.ndarray) and c.ndim == 3 else rgb(c), alb)
        rg = (d >= 0) & (d < thick) & (y < foot)
        put(rg, 12 + step(0.6, 5, np.minimum(np.minimum(d, thick - d), j)) * 9, wide(s, "5a7d78") * (1 + tones * 0.16)[..., None])
        hood = (d >= 44) & (d < 54) & (y < spring + 8); put(hood, 24 + np.sin((d - 44) / 10 * np.pi) * 6, "739690")
        kw = 17 + (spring - half - y) * 0.15; ky0, ky1 = spring - half - 62, spring - half + 4
        m = (au < kw) & (y > ky0) & (y < ky1); put(m, 32 + step(0, 4, np.minimum(np.minimum(kw - au, y - ky0), ky1 - y)) * 7, "86a49a")
        for ya, yb, over, up in ((foot, foot + 16, 60, 34), (foot + 16, foot + 27, 48, 24)):
            e = np.minimum(half + over - au, np.minimum(y - ya, yb - y)); put(e > 0, up + step(0, 3.4, e) * 6, "7c9c94")
        for sx in (-1, 1):
            bx = np.abs(u - sx * (half + 18)); e = np.minimum(13 - bx, np.minimum(y - foot - 27, 42 - bx * 0.7 - (y - foot - 27))); put(e > 0, 16 + step(0, 3.4, e) * 7, "5a7d78")
        img = s.tooth(s.light(chips(s, H, 0.5), alb * (1 + s.noise(60, 4) * 0.16)[..., None], r=1.8), 0.12)
        if lamp:
            warm = np.exp(-np.clip(d, 0, None) / 24) * (d >= 0) + 0.5 * np.exp(-np.clip(d, 0, None) / 90) * (d >= 0)
            img = img * (1 + warm[..., None] * np.array([1.5, 0.62, 0.0], np.float32)) + warm[..., None] * np.array([0.12, 0.05, 0.0], np.float32)
        deep = 15.0; t = np.clip(-d / deep, 0, 1)
        jamb = mix(wide(s, "ffc873" if lamp else "35504f"), rgb("7a4219" if lamp else "0d1719"), t ** 0.7) * ((0.5 + 0.5 * step(0, 2, j)) * (1 + s.noise(18, 3) * 0.12))[..., None]
        inside = d < 0; img = np.where(inside[..., None], jamb, img); a = np.where(inside, step(-deep, -deep + 0.8, d), a)
        # its own shade on the wall, and with the lamp on, its light
        out = (a < 0.5) & (d > 0)
        drop = np.where(d > 0, np.exp(-np.clip(d - 40, 0, None) / 22) * 0.5, 0)
        if lamp:
            return np.where(out[..., None], rgb("ffb24d"), img), np.where(out, np.exp(-np.clip(d, 0, None) / 48) * 0.62 * step(0, 30, np.minimum(np.minimum(x, 400 - x), np.minimum(y, 640 - y))), a).astype(np.float32)
        return np.where(out[..., None], COAL, img), np.where(out, drop * step(0, 26, np.minimum(np.minimum(x, 400 - x), np.minimum(y, 640 - y))), a).astype(np.float32)
    for name, lamp in (("flat", False), ("flat-lit", True)):
        save(name, *paint(Sheet(400, 640, 2.4), lamp), widths=(960, 480), q=56, webp=480)


def boulders(s, count, size, zone):
    """Boulders and pebbles pressed in the ground: height, tone and mask."""
    H, tone, M = s.full(), s.full(), s.full(); x, y = s.grid(); wob = s.noise(46, 3)
    taken = np.zeros((s.h // 4 + 1, s.w // 4 + 1), bool)
    for _ in range(count):
        z = size[0] * (size[1] / size[0]) ** (s.rng.random() ** 2.2)
        cx, cy, ang = s.rng.uniform(0, s.w), s.rng.uniform(*zone), s.rng.uniform(-0.5, 0.5)
        cuts = [(float(np.cos(t)), float(np.sin(t)), s.rng.uniform(0.72, 1.0), s.rng.uniform(0.9, 2.2)) for t in (np.arange(9) + s.rng.uniform(0, 0.9, 9)) * 2 * np.pi / 9]
        tn, R = s.rng.uniform(-1, 1), z * 1.7
        spot = taken[max(0, int((cy - z) / 4)):int((cy + z) / 4) + 1, max(0, int((cx - z * 1.4) / 4)):int((cx + z * 1.4) / 4) + 1]
        if spot.mean() > 0.05:
            continue
        spot[:] = True
        i0, i1 = np.searchsorted(s.y, (cy - R, cy + R)); j0, j1 = np.searchsorted(s.x, (cx - R, cx + R))
        if i1 - i0 < 2 or j1 - j0 < 2:
            continue
        gx, gy = x[i0:i1, j0:j1] - np.float32(cx), y[i0:i1, j0:j1] - np.float32(cy)
        ca, sa = float(np.cos(ang)), float(np.sin(ang))
        u, v = (gx * ca + gy * sa) / (z * 1.35), (-gx * sa + gy * ca) / (z * 0.8)
        r = np.max([(u * c + v * q) / k for c, q, k, _ in cuts], 0) + wob[i0:i1, j0:j1] * 0.07
        lump = np.min([np.full_like(r, 0.62)] + [(1 - (u * c + v * q) / k) * g for c, q, k, g in cuts], 0) * z * 0.75
        m = r < 1
        H[i0:i1, j0:j1][m] = lump[m] + 5; M[i0:i1, j0:j1][m] = 1; tone[i0:i1, j0:j1][m] = tn
    return H, tone, M


def roots(starts, long, seed):
    """Lines of (x, y, x, y, thickness), found once for the whole sheet."""
    rng, out = np.random.default_rng(seed), []
    def grow(x, y, ang, r, left):
        while left > 0 and r > 1.2:
            nx, ny = x + np.cos(ang) * 9, y + np.sin(ang) * 9; out.append((x, y, nx, ny, r))
            x, y, left = nx, ny, left - 9
            ang += rng.normal(0, 0.17) + (np.pi / 2 - ang) * 0.035; r *= 0.985
            if rng.random() < 0.06:
                grow(x, y, ang + rng.choice([-1, 1]) * rng.uniform(0.5, 1.0), r * 0.62, left * 0.6)
    for x, r in starts:
        grow(x, 60, np.pi / 2 + rng.uniform(-0.5, 0.5), r, long)
    return out


def earth():
    """Under the pavement: turf, slabs, ground, boulders, the pipes of the city, then the vault of the station, broken open."""
    w, h = 1920, 1800
    lines = roots([(170, 13), (480, 7), (760, 17), (1130, 8), (1420, 14), (1770, 9)], 760, 5)
    turf = np.random.default_rng(8)
    blades = [(turf.uniform(-10, w + 10), turf.random(), turf.normal(0, 0.35), turf.random() ** 1.6, turf.uniform(0.6, 1.1), turf.uniform(0, 16)) for _ in range(6200)]
    clumps = np.interp(np.arange(w + 40), np.linspace(0, w + 40, 24), turf.uniform(0.2, 1, 24))

    def paint(s):
        x, y = s.grid(); warp = s.noise(420, 3); lay = y + warp * 90 + (x - w / 2) * 0.05
        beds = [(0, "7a5636"), (230, "5b3b25"), (420, "6e4a2e"), (560, "48301f"), (800, "573a28"), (960, "35281f"), (1180, "2c2a2b"), (1500, "2b3644")]  # each its colour and grain
        base = wide(s, beds[0][1]).copy(); H = s.noise(130, 6, 2.4, 0.8) * 26 + s.noise(26, 4, 1.6, 0.8) * 7
        for at, c in beds[1:]:
            t = step(at - 7, at + 7, lay); base = mix(base, rgb(c), t); H = H - t * 7
        alb = base * (1 + s.noise(90, 5, 2.2, 0.7) * 0.34)[..., None]
        sh, st, sm = boulders(s, 460, (8, 104), (190, 1330))
        H = np.where(sm > 0, H * 0.25 + sh, H - s.soft(sm, 7) * 8)
        alb = np.where((sm > 0)[..., None], mix(wide(s, "8a6a4c"), rgb("4a5560"), step(350, 1250, y)) * (1 + st * 0.2 + s.noise(40, 3) * 0.16)[..., None], alb)
        # two pipes of the city: cast iron, bolted flanges, a drop at the join
        for run, rad, col in (([(-40, 700), (560, 700), (640, 780), (640, 1500)], 34, "4c5a58"), ([(1960, 560), (1330, 560), (1262, 628), (1262, 1500)], 21, "8a5a34")):
            far = s.full(1e4); along = s.full(); done = 0.0
            for (xa, ya), (xb, yb) in zip(run, run[1:]):
                L = float(np.hypot(xb - xa, yb - ya)); t = np.clip(((x - xa) * (xb - xa) + (y - ya) * (yb - ya)) / L ** 2, 0, 1)
                e = np.hypot(x - xa - t * (xb - xa), y - ya - t * (yb - ya)); nearer = e < far
                far = np.where(nearer, e, far); along = np.where(nearer, done + t * L, along); done += L
            fl = np.abs((along % 210) - 105) < 9; R = np.where(fl, rad * 1.32, rad); m = far < R
            H = np.where(m, 30 + np.sqrt(np.clip(R * R - far * far, 0, None)) * 0.9, H - np.exp(-np.clip(far - R, 0, None) / 16) * 14)
            bolt = fl & (np.abs((far % 13) - 6.5) < 3.4); H = np.where(m & bolt, H + 4, H)
            alb = np.where(m[..., None], rgb(col) * (1 + s.noise(50, 4) * 0.26 + s.noise(9, 2) * 0.1)[..., None], alb)
        rt = np.zeros((s.H, s.W), np.float32); px, py = s.part[:2]
        for xa, ya, xb, yb, r in lines:
            if yb > py - 20 and ya < py + s.part[3] + 20:
                cv2.line(rt, (round((xa - px) * s.K * 16), round((ya - py) * s.K * 16)), (round((xb - px) * s.K * 16), round((yb - py) * s.K * 16)), float(r), max(1, round(r * 2 * s.K)), cv2.LINE_AA, 4)
        rt = s.soft(rt, 1.2); on = rt > 0.6
        H = np.where(on, H * 0.6 + rt * 2.4 + 4, H); alb = np.where(on[..., None], rgb("8d6a47") * (1 + s.noise(12, 3, 0.6, 3) * 0.3)[..., None], alb)
        # slabs of the path, seen from the side
        rng, k = np.random.default_rng(3), -60
        while k < w:
            bw, tilt, y0, tn = int(rng.integers(170, 330)), rng.uniform(-0.03, 0.03), 62 + rng.uniform(-5, 9), rng.uniform(0.82, 1.08)
            m = (x > k + 5) & (x < k + bw - 5) & (y > y0 + (x - k) * tilt) & (y < y0 + 46 + (x - k) * tilt * 0.4 + warp * 9)
            e = np.minimum(np.minimum(x - k - 5, k + bw - 5 - x), np.minimum(y - y0 - (x - k) * tilt, y0 + 46 - y))
            H = np.where(m, 24 + step(0, 9, e) * 10 + (y - y0) * -0.12, H); alb = np.where(m[..., None], rgb("a98c69") * tn, alb); k += bw
        # the vault: a ring of cut stone, bitten by the fall
        cx, cy, rx, ry = w / 2, h + 60, 1060, 520
        d, band, rh, rtone, jt = ring(s, x, y, cx, cy, rx, ry, 104, 31, 2.2)
        _, band2, rh2, rtone2, _ = ring(s, x, y, cx, cy, rx + 112, ry + 112, 86, 37, 2.2)
        band2 &= rtone2 > -0.15  # whole stones have come away
        H = np.where(band, rh + 16, np.where(band2, rh2 + 6, H))
        alb = np.where(band[..., None], rgb("62727f") * (1 + rtone * 0.17 + s.noise(120, 4) * 0.16)[..., None], np.where(band2[..., None], rgb("4d5a64") * (1 + rtone2 * 0.2 + s.noise(120, 4) * 0.16)[..., None], alb))
        img = s.tooth(s.light(chips(s, H, 0.8), alb, r=3), 0.14)
        glow = np.exp(-np.clip(d, 0, None) / 210)[..., None]  # blue light of the hall comes up from the hole
        img = img * (1 - 0.35 * glow) + (img * 1.2 + 0.02) * np.array([0.45, 0.8, 1.15], np.float32) * glow * 0.45
        img *= (1 - 0.38 * np.exp(-((y - 760) / 330) ** 2))[..., None]  # darkest halfway down
        deep = 56
        img = np.where((d < 0)[..., None], soffit(s, d, jt, rtone, deep, "6a96bb", "142230"), img)
        a = np.where(d < 0, step(-deep, -deep + 2, d), 1).astype(np.float32)
        # turf: blades standing on the edge
        top = np.minimum(74 + np.interp(s.x, np.linspace(0, w, 9), np.random.default_rng(4).uniform(-14, 6, 9)), 66).astype(np.float32)
        a = np.where(y < top[None], 0, a)
        if py < 90:
            tuft, col = np.zeros((s.H, s.W), np.float32), np.zeros((s.H, s.W, 3), np.float32)
            for gx, L, lean, t, br, dy in blades:
                L = (12 + 46 * L) * clumps[int(gx + 15)]; gy = 60 + dy
                p = (np.array([(gx - 2.4, gy), (gx + 2.4, gy), (gx + lean * L * 0.4 + 0.8, gy - L * 0.6), (gx + lean * L, gy - L), (gx + lean * L * 0.4 - 0.9, gy - L * 0.6)]) - (px, py)) * s.K * 16
                c = (rgb("474a25") * (1 - t) + rgb("b9933f") * t) * br
                cv2.fillPoly(col, [p.astype(np.int32)], tuple(map(float, c)), cv2.LINE_AA, 4); cv2.fillPoly(tuft, [p.astype(np.int32)], 1.0, cv2.LINE_AA, 4)
            img = mix(img, col / np.maximum(tuft, 0.05)[..., None], np.clip(tuft, 0, 1)); a = np.maximum(a, tuft)
        return img * (1 - 0.3 * (np.abs(x / w - 0.5) * 2) ** 2.6)[..., None], a
    img, a = strips(paint, w, h, 2, n=6)
    save("earth", img, a, widths=BIG, q=50, webp=1280)


def fire(seed=5, K=2):
    """The edge of the fire that eats the hall: `fire-mask` cuts the machine room, `fire` is the burning rim on it."""
    w, h = 1600, 640; s = Sheet(w, h, K, seed=seed); x, y = s.grid()
    gx, gy = np.meshgrid(np.arange(s.W, dtype=np.float32), np.arange(s.H, dtype=np.float32))
    wx, wy = s.noise(260, 4) * 46 * s.K, s.noise(260, 4) * 40 * s.K
    n = cv2.remap(s.noise(150, 6, 0.6, 2.9), gx + wx, gy + wy, cv2.INTER_LINEAR, borderMode=cv2.BORDER_REFLECT)
    big = s.noise(520, 2, 1, 4)
    v = (y / h - 0.50) * 3.0 + n * 0.72 + big * 0.16 + 0.16 * np.cos((x / w - 0.5) * np.pi * 2)  # it climbs higher in the middle
    v = np.where(y < 60, v - (60 - y) / 18, v) + step(h - 210, h - 30, y) * 1.6
    a = step(-0.05, 0.05, v)
    mask = np.dstack([np.zeros((*a.shape, 3), np.uint8), (a * 255).astype(np.uint8)])
    Image.fromarray(mask).resize((1600, 640), Image.LANCZOS).save(decor / "fire-mask.webp", quality=1, alpha_quality=70, method=6)
    # the rim: charred ahead of it, then embers, then flame that thins out, with hotter threads in it
    v = s.brush(np.repeat(v[..., None], 3, -1).astype(np.float32), 2.6)[..., 0]
    thread = cv2.remap(s.noise(46, 4, 0.35, 3.2), gx + wx * 1.4, gy + wy, cv2.INTER_LINEAR, borderMode=cv2.BORDER_REFLECT)
    q = v + thread * (0.10 * step(0, 0.2, v) + 0.42 * step(0.15, 0.9, v))
    col = np.zeros((s.H, s.W, 3), np.float32)
    for at, c in [(-0.6, "0b0a0c"), (-0.14, "2a120a"), (-0.05, "a8340f"), (0.04, "ee7f22"), (0.15, "ffdc97"), (0.36, "f6a544"), (0.8, "cb5c1f"), (1.5, "5a2410")]:
        col = mix(col, rgb(c), step(at - 0.05, at + 0.035, q))
    al = np.maximum(step(-0.55, -0.02, v) * (v < 0) * 0.92, (v >= 0) * (1 - step(0.3, 1.75, q)))
    al *= step(0, 40, y) * step(10, 230, h - y)
    sparks = np.zeros((s.H, s.W), np.float32)
    for _ in range(230):
        sx, sy, k = s.rng.uniform(0, w), s.rng.uniform(20, h * 0.62), s.rng.uniform(0.7, 2.6)
        cv2.ellipse(sparks, (int(sx * s.K), int(sy * s.K)), (max(1, int(k * s.K * 0.6)), max(1, int(k * s.K * 1.5))), s.rng.uniform(-30, 30), 0, 360, 1.0, -1, cv2.LINE_AA)
    sparks *= step(-1.7, -0.2, v) * (v < 0)
    save("fire", mix(col, rgb("ffb347"), sparks), np.maximum(al, sparks), widths=(3200, 1600, 800), q=56, webp=1600)


def emblem(size):
    png = subprocess.run(["rsvg-convert", "-h", str(size), decor.parent / "brand/symbol.svg"], capture_output=True, check=True).stdout
    return cv2.imdecode(np.frombuffer(png, np.uint8), cv2.IMREAD_UNCHANGED)[..., 3].astype(np.float32) / 255


def moon():
    """The moon of the first screen: a plate of old paper with its seas, and two pale rings of night round it."""
    s = Sheet(1000, 1000, 1.8); x, y = s.grid(); r = np.hypot(x - 500, y - 500)
    sea = step(0.02, 0.10, s.noise(420, 4) + 0.10) * 0.55 + step(0.14, 0.2, s.noise(210, 4)) * 0.35
    img = mix(mix(wide(s, "f3e6cb"), rgb("e2cda2"), sea), rgb("fff6e0"), step(0.25, 0.32, s.noise(150, 4)) * 0.5)
    for _ in range(26):
        cx, cy, cr = s.rng.uniform(120, 880), s.rng.uniform(120, 880), 6 + 26 * s.rng.random() ** 2.4
        e = np.hypot(x - cx, y - cy) / cr
        img = mix(img, rgb("d3bb8c"), (e < 1) * 0.45 * step(-0.6, 0.6, (x - cx - y + cy) / cr)); img = mix(img, rgb("fffaf0"), ((e > 1) & (e < 1.16)) * 0.6 * step(-0.2, 0.8, (y - cy - x + cx) / cr))
    img = img * (1 - 0.22 * step(250, 420, np.hypot(x - 540, y - 455) * 0.94))[..., None]
    disc = step(400.6, 399.4, r)
    halo = (r < 442) * 0.17 + (r < 492) * 0.10
    img = gouache(s, img, wobble=0.5, k=0.03)
    save("moon", mix(wide(s, "bfe0b8"), img, disc), np.maximum(disc, halo * step(499, 480, r)), widths=(1800, 900), q=60, webp=900)


def girders():
    """The billboards of the roofs: `truss`, the steel they stand on, and `lamps`, the row of lights that lean over them.
    `lamps-roof` is the same row for the tower: it leaves the lit window free."""
    def beam(c, x0, y0, x1, y1, t):
        L = float(np.hypot(x1 - x0, y1 - y0)); nx, ny = -(y1 - y0) / L * t / 2, (x1 - x0) / L * t / 2
        poly(c, [(x0 + nx, y0 + ny), (x1 + nx, y1 + ny), (x1 - nx, y1 - ny), (x0 - nx, y0 - ny)], (*hx("16222a"), 1))
        poly(c, [(x0 - nx, y0 - ny), (x1 - nx, y1 - ny), (x1 - nx * 0.45, y1 - ny * 0.45), (x0 - nx * 0.45, y0 - ny * 0.45)], (*hx("4d7280"), 1))
    def steel(c):
        for x0 in range(150, 1800, 270):
            x1 = x0 + 270
            if x1 < 1800:
                beam(c, x0, 24, x1, 236, 7); beam(c, x1, 24, x0, 236, 7); beam(c, x0, 236, x1, 448, 7); beam(c, x1, 236, x0, 448, 7)
        beam(c, 120, 236, 1800, 236, 11); beam(c, 90, 12, 1830, 12, 22)
        for x0 in range(150, 1800, 270):
            beam(c, x0, 0, x0, 560, 15)
            for yy in (24, 236, 448):
                box(c, x0 - 17, yy - 13, 34, 26, (*hx("22333c"), 1)); box(c, x0 - 17, yy - 13, 34, 3, (*hx("5d8492"), 1))
                for bx, by in ((-10, -5), (10, -5), (-10, 7), (10, 7)):
                    box(c, x0 + bx - 1.6, yy + by - 1.6, 3.2, 3.2, (*hx("7ea2a8"), 1))
    s = Sheet(1920, 480, 1); img, a = gouache(s, *cloth(s, steel), wobble=0.4, k=0.14)
    save("truss", img, a * step(480, 250, s.y)[:, None], widths=(1920, 960), q=52, webp=960)
    def lights(c, at):
        import cairo
        for x in at:
            g = cairo.RadialGradient(x + 46, 84, 4, x + 46, 84, 82); g.add_color_stop_rgba(0, 1, 0.84, 0.52, 0.8); g.add_color_stop_rgba(0.35, 1, 0.7, 0.32, 0.26); g.add_color_stop_rgba(1, 1, 0.62, 0.25, 0)
            c.arc(x + 46, 84, 82, 0, 7); c.set_source(g); c.fill()
            c.set_line_width(7); c.set_source_rgb(*hx("16222a")); c.move_to(x, 200); c.line_to(x, 58); c.curve_to(x, 6, x + 46, 6, x + 46, 44); c.stroke()
            c.set_line_width(2); c.set_source_rgb(*hx("5d8492")); c.move_to(x + 2.4, 200); c.line_to(x + 2.4, 58); c.stroke()
            poly(c, [(x + 34, 40), (x + 58, 40), (x + 82, 76), (x + 10, 76)], (*hx("1c2b33"), 1)); poly(c, [(x + 50, 40), (x + 58, 40), (x + 82, 76), (x + 62, 76)], (*hx("5d8492"), 1))
            c.save(); c.translate(x + 46, 76); c.scale(1, 0.26); c.arc(0, 0, 34, 0, 7); c.restore(); c.set_source_rgb(*hx("ffe7b0")); c.fill()
    for name, at in (("lamps", (192, 576, 960, 1344, 1728)), ("lamps-roof", (154, 432, 710, 988, 1790))):
        s = Sheet(1920, 200, 1); img, a = cloth(s, lambda c: lights(c, at)); save(name, img, a, widths=(1920, 960), q=60, webp=960)


def shop():
    """The front of the shop in the street: `awning`, striped cloth over it, and `counter`, the wood it stands on."""
    s = Sheet(1920, 330, 1.35); x, y = s.grid(); n, slope = 16, 214
    t = np.clip(y / slope, 0, 1); q = (x - 960) / (0.925 + 0.075 * t) + 960  # it widens as it comes forward
    k = q / (1920 / n); band = np.floor(k); f = k - band
    drop = slope + 58 + 34 * np.sqrt(np.clip(1 - (2 * f - 1) ** 2, 0, 1))
    m = (q > 0) & (q < 1920) & (y < drop)
    H = np.sin(f * np.pi) * 9 + s.noise(150, 3, 0.7, 3) * 5 + np.where(y > slope, 26 + np.sin(f * np.pi) * 5, 0) + np.exp(-((y - slope) / 5) ** 2) * 10
    trim = m & (y > drop - 9); alb = np.where((band % 2 == 0)[..., None], rgb("e6d5b2"), rgb("23504a")); alb = np.where(trim[..., None], rgb("c9a45c"), alb)
    weave = 1 + s.noise(4, 2, 4, 0.6) * 0.07 + s.noise(200, 4) * 0.12
    img = s.tooth(s.light(H, alb * weave[..., None], key=1.0, fill=0.42, r=2), 0.04) * np.where(y < slope, 0.66 + 0.42 * t, 0.86)[..., None]
    img = img * np.array([1.06, 0.98, 0.86], np.float32)
    save("awning", img, m * np.clip((drop - y) * s.K, 0, 1), widths=(2592, 1296), q=56, webp=1296)
    s = Sheet(1920, 300, 1.35); x, y = s.grid()
    grain = s.noise(60, 5, 6, 0.3); H = grain * 3.4; alb = wide(s, "5d3d26") * (1 + grain * 0.34 + s.noise(260, 3) * 0.16)[..., None]
    for ya, yb, up in ((0, 30, 34), (30, 46, 22), (262, 300, 24)):
        e = np.minimum(y - ya, yb - y); H = np.where(e > 0, up + step(0, 7, e) * 8 + grain * 1.6, H); alb = np.where((e > 0)[..., None], alb * 1.16, alb)
    px = np.abs((x % 320) - 160); e = np.minimum(138 - px, np.minimum(y - 68, 242 - y)); H = np.where(e > 0, H - step(0, 5, e) * 9 + step(16, 26, e) * 8, H)
    img = s.tooth(s.light(H, alb, key=1.05, fill=0.4, r=2), 0.1) * (1 - 0.42 * step(40, 300, y))[..., None]
    save("counter", img * np.array([1.08, 0.97, 0.86], np.float32), widths=(2592, 1296), q=52, webp=1296)


DOOR = dict(cx=1344, half=205, spring=455, crown=250, floor=905)  # on a 1920x1080 sheet; the page uses the same numbers


def door():
    """The apple's door: the wall and floor round it, then its two leaves."""
    w, h = 1920, 1080
    c, half, spring, crown, floor = DOOR.values(); ry = spring - crown
    def front(s):
        x, y = s.grid(); H, tone = stones(s, 104, (190, 340), 3, 7, (0, 0, w, h)); H = H + s.noise(110, 4) * 3
        base = mix(wide(s, "22363a"), rgb("3d3a30"), np.exp(-((x - c) / 520) ** 2)); alb = worn(s, base, tone, 0.12)
        e = np.where(y < spring, (np.hypot((x - c) / half, (y - spring) / ry) - 1) * min(half, ry), np.abs(x - c) - half)
        # surround: wedge stones over the arch, dressed blocks down the sides, a keystone
        k = np.arctan2((y - spring) / ry, (x - c) / half) * 13 / np.float32(np.pi)
        j = np.where(y < spring, np.abs(k - np.round(k)) / 13 * np.pi * half, np.minimum((y - spring) % 97, 97 - (y - spring) % 97))
        row = np.where(y < spring, np.floor(k + 0.5) + 40, np.floor((y - spring) / 97) + (x > c) * 9)
        band = (e >= 0) & (e < 62) & (y < floor); H = np.where(band, 22 + step(1, 8, np.minimum(np.minimum(e, 62 - e), j)) * 12, H)
        tones = s.rng.uniform(-1, 1, 200).astype(np.float32)[np.clip(row.astype(int) + 60, 0, 199)]
        alb = np.where(band[..., None], rgb("6b6553") * (1 + tones * 0.14 + s.noise(120, 4) * 0.18)[..., None], alb)
        rim = (e >= 62) & (e < 80) & (y < floor); H = np.where(rim, 34 + np.sin((e - 62) / 18 * np.pi) * 7, H); alb = np.where(rim[..., None], rgb("7a705a"), alb)
        kw = 34 + (spring - y - ry) * 0.12; keym = (np.abs(x - c) < kw) & (y > crown - 96) & (y < crown + 10)
        H = np.where(keym, 50 + step(0, 8, np.minimum(np.minimum(y - crown + 96, crown + 10 - y), kw - np.abs(x - c))) * 8, H); alb = np.where(keym[..., None], rgb("857a60"), alb)
        pl = (y > floor - 62) & (y < floor) & (e >= 80); H = np.where(pl, 20 + step(0, 12, y - floor + 62) * 12, H); alb = np.where(pl[..., None], rgb("2f3f3f"), alb)
        img = s.tooth(s.light(chips(s, H), alb, key=0.95, fill=0.4, r=3), 0.12)
        img *= (0.42 + 0.58 * np.exp(-((x - c) / 560) ** 2) * (0.45 + 0.55 * step(-120, 380, y)))[..., None]  # calm and dark where the words are
        # the floor: big worn flags, in perspective
        t = np.clip((y - floor) / (h - floor), 1e-3, 1); z = 1 / (0.24 + t * 0.9); fx, fz = (x - c) * z / 230, z * 2.6
        rowf = np.floor(fz); fx = fx + (rowf % 2) * 0.5; gx, gz = np.abs(fx - np.round(fx)), np.abs(fz - np.round(fz))
        fh = np.minimum(step(0.0, 0.03, gx), step(0.0, 0.06, gz)); tid = ((np.round(fx + 0.5) * 7 + rowf * 13) % 97).astype(int)
        flo = rgb("35403d") * ((1 + s.rng.uniform(-1, 1, 100).astype(np.float32)[np.clip(tid, 0, 99)] * 0.16) * (0.35 + 0.65 * fh) * (0.9 + s.noise(130, 5, 3, 0.7) * 0.24) * (0.55 + 0.5 * np.exp(-((x - c) / 620) ** 2)))[..., None]
        img = np.where((y >= floor)[..., None], s.brush(flo.astype(np.float32), 2.4), img)
        img *= (1 - 0.5 * np.exp(-np.abs(y - floor) / 12) * (e > 0))[..., None]
        img = mix(img, COAL, 1 - step(0, 210, y))  # its top is lost in the page's night
        deep = 24; jamb = (e < 0) & (y < floor)  # the thickness of the wall, seen inside the doorway
        img = np.where(jamb[..., None], soffit(s, e, j, np.zeros_like(e), deep, "a5834f", "241c14"), img)
        return img, np.where(jamb, step(-deep, -deep + 1, e), 1).astype(np.float32)
    img, a = strips(front, w, h, 2)
    save("door", img, a, widths=(3840, 2560, 1920, 1080), q=54, webp=1920)
    img, a = strips(front, w, h, 4.8, (944, 300, 800, 700))  # its frame again, closer: the page comes out through it
    save("door-near", img, a * melt(a, 4.8, 26), widths=(3840, 2560, 1280), q=54, webp=1280)

    # The leaves, side by side: black iron over oak, a brass apple across both
    W, HH = 2 * half, floor - crown; sc = 2.3  # its own units are 2.3 finer than the wall's
    s = Sheet(W * sc, HH * sc, 2, seed=5); x, y = s.grid(); W, HH, sp = s.w, s.h, ry * sc; m = W / 2
    top = np.where(y < sp, (1 - np.hypot((x - m) / m, (y - sp) / sp)) * min(m, sp), 1e3)
    d = np.minimum(np.minimum(top, np.minimum(x, W - x)), np.minimum(HH - y, np.abs(x - m)))
    H = step(0, 8, d) * 14; grain = s.noise(26, 5, 0.5, 9) * 0.5 + s.noise(240, 4, 0.5, 3) * 0.5
    alb = rgb("5f3d24") * (1 + grain * 0.55)[..., None]; frame = d < 46
    iron = lambda c, size: rgb(c) * (1 + s.noise(size, 4) * 0.2 + s.noise(8, 2) * 0.08)[..., None]
    alb = np.where(frame[..., None], iron("3c4a48", 80), alb); H = np.where(frame, 24 + step(0, 7, np.minimum(d, 46 - d)) * 10, H - 6 + grain * 3.4)
    planks = np.abs(((np.abs(x - m) - 46) % 88) - 44) > 41.5; H = np.where(planks & ~frame, H - 7, H)
    for yy in (0.30, 0.66, 0.885):  # iron bands
        b = np.abs(y - HH * yy); on = (b < 27) & (d > 6); H = np.where(on, 32 + step(0, 6, 27 - b) * 9, H); alb = np.where(on[..., None], iron("43524f", 60), alb)
        for q in np.arange(60, m, 74):
            for sx in (m - q, m + q):
                r = np.hypot(x - sx, y - HH * yy); H = np.where(r < 11, 44 + np.sqrt(np.clip(121 - r * r, 0, None)), H); alb = np.where((r < 11)[..., None], rgb("9c8650"), alb)
    em = emblem(round(HH * 0.27 * s.K)); y0 = HH * 0.345; eh, ew = em.shape[0] / s.K, em.shape[1] / s.K
    rr = eh * 0.66 - np.hypot(x - m, y - (y0 + eh / 2)); on = rr > 0
    H = np.where(on, 40 + step(0, 8, rr) * 8 - step(16, 24, rr) * 9, H); alb = np.where(on[..., None], np.where((rr < 22)[..., None], rgb("a8874a"), rgb("253230")), alb)
    ap = s.full(); i0, j0 = round(y0 * s.K), round((m - ew / 2) * s.K); ap[i0:i0 + em.shape[0], j0:j0 + em.shape[1]] = em
    H = H + s.soft(ap, 2) * 20; alb = mix(alb, rgb("d0a04c") * (1 + s.noise(70, 5) * 0.4)[..., None], ap)
    seam = np.abs(x - m) < 3; H = np.where(seam, 0, H)
    for sx in (m - 26, m + 26):  # handles
        r = np.minimum(np.abs(x - sx), 40); on = (r < 9) & (np.abs(y - HH * 0.775) < 78)
        H = np.where(on, 60 + np.sqrt(np.clip(81 - r * r, 0, None)) * 1.6, H); alb = np.where(on[..., None], rgb("d8a850"), alb)
    img = s.tooth(s.light(H, alb, sun=(0.25, -0.8, 0.55), key=1.1, fill=0.42, ao=0.04, r=2), 0.1) * np.where(seam, 0.2, 1)[..., None]
    save("leaves", img, np.clip(top * s.K + 0.5, 0, 1), widths=(s.W, s.W // 2), q=58, webp=s.W // 2)
    # their edge, lit by the room: oak, crossed by the iron
    s = Sheet(60, HH, 1.4, seed=5); x, y = s.grid(); g = s.noise(16, 4, 0.5, 12); H = g * 2; alb = rgb("8a5c33") * (1 + g * 0.5)[..., None]
    for yy in (0.30, 0.66, 0.885):
        b = np.abs(y - HH * yy); on = b < 27; H = np.where(on, 10 + step(0, 6, 27 - b) * 6, H); alb = np.where(on[..., None], rgb("4a5a56"), alb)
    img = s.tooth(s.light(H, alb, r=1.6), 0.12) * mix(wide(s, "8a8a94"), np.array([1.7, 1.25, 0.8], np.float32), step(8, 60, x))
    save("edge", img, widths=(84,), q=60, webp=84)


ALL = dict(moon=moon, girders=girders, balcony=balcony, wall=wall, flat=flat, arch=arch, ledge=ledge, shop=shop, earth=earth, fire=fire, door=door)
if __name__ == "__main__":
    for n in sys.argv[1:] or ALL:
        ALL[n]()
