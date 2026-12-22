"""Draws the places the page goes down through, below the hero (needs numpy and Pillow; run from site/).
   python3 scripts/places.py
Same nine colours and same dither as src/scene.ts. A whole level (0-8) is a flat colour; light added on
top of it falls between two levels, and that is what gets dithered."""
import math
import random

import numpy as np
from PIL import Image

import motifs as M

INK = np.array([(7, 11, 13), (10, 18, 21), (15, 29, 32), (24, 45, 46), (47, 66, 57), (104, 93, 54), (178, 128, 56), (234, 178, 88), (255, 226, 160)], np.uint8)
W = 640
KIND = {"skin": "#f29a2e", "audio": "#7bd84a", "ui": "#c43ad8", "qol": "#60cde3", "model": "#ff6f91", "map": "#8f9bff"}


class Art:
    def __init__(self, w, h, seed=1, base=0.0):
        self.w, self.h, self.r = w, h, random.Random(seed)
        self.a = np.full((h, w), float(base))
        self.y, self.x = np.mgrid[0:h, 0:w].astype(float)

    def rect(self, x0, y0, x1, y1, v):
        self.a[max(0, int(y0)):max(0, int(y1)), max(0, int(x0)):max(0, int(x1))] = v

    def add(self, amount, where=True):
        self.a = np.where(where, self.a + amount, self.a)

    def lamp(self, cx, cy, rx, ry, amp, where=True):
        d = np.hypot((self.x - cx) / rx, (self.y - cy) / ry)
        self.add(amp * np.clip(1 - d, 0, 1) ** 1.6, where)

    def disc(self, cx, cy, r, v):
        self.a[np.hypot(self.x - cx, self.y - cy) < r + 0.35] = v

    def line(self, x0, y0, x1, y1, v, t=1):
        n = int(max(abs(x1 - x0), abs(y1 - y0))) + 1
        for i in range(n + 1):
            x, y = x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n
            self.rect(round(x), round(y), round(x) + t, round(y) + t, v)

    def windows(self, x0, y0, x1, y1, ww, wh, gx, gy, lit, dark, vals=(5, 6, 6, 7)):
        for y in range(int(y0), int(y1) - wh + 1, wh + gy):
            for x in range(int(x0), int(x1) - ww + 1, ww + gx):
                self.rect(x, y, x + ww, y + wh, self.r.choice(vals) if self.r.random() < lit else dark)

    def bricks(self, x0, y0, x1, y1, base, joint):
        """12 x 6 bond, counted from the bottom so that a tile and a scene line up."""
        up = self.h - 1 - self.y
        row = up // 6
        j = (up % 6 == 0) | ((self.x + (row % 2) * 6) % 12 == 0)
        box = (self.x >= x0) & (self.x < x1) & (self.y >= y0) & (self.y < y1)
        self.a[box] = base
        self.a[box & j] = joint
        for _ in range(int((x1 - x0) * (y1 - y0) / 900)):  # a few odd bricks
            r_, c = self.r.randrange(0, self.h // 6), self.r.randrange(0, self.w // 12)
            here = box & ~j & (row == r_) & ((self.x + (r_ % 2) * 6) // 12 == c)
            self.a[here] = base + self.r.choice((-0.45, 0.4))

    def cloud(self, seed, sx, sy):
        """Soft value noise, 0-1."""
        g = np.random.default_rng(seed).random((64, 64))
        out = np.zeros_like(self.a)
        for f, k in ((1, 0.6), (2.1, 0.28), (4.3, 0.12)):
            u, v = self.x * f / sx, self.y * f / sy
            i, j = np.floor(u).astype(int), np.floor(v).astype(int)
            fu, fv = u - i, v - j
            fu, fv = fu * fu * (3 - 2 * fu), fv * fv * (3 - 2 * fv)
            p = lambda a, b: g[(j + b) % 64, (i + a) % 64]
            out += k * ((p(0, 0) * (1 - fu) + p(1, 0) * fu) * (1 - fv) + (p(0, 1) * (1 - fu) + p(1, 1) * fu) * fv)
        return out

    def rgb(self):
        return INK[np.clip(np.floor(self.a + M.bayer(self.h, self.w) * 0.999), 0, 8).astype(int)]

    def save(self, name):
        write(self.rgb(), name)


def write(rgb, name):
    p = f"public/scene/{name}.webp"
    im = Image.fromarray(rgb)
    im.save(p, lossless=True, quality=100, method=6)
    import os
    print(name, im.size, os.path.getsize(p))


def tank(s, x, y, k, v, rim):
    """A water tower standing on y; k is its half width."""
    top = y - int(k * 2.9)
    for lx in (x - k + 2, x - 1, x + k - 4):
        s.rect(lx, y - int(k * 1.0), lx + 3, y, v)
    s.line(x - k + 3, y - 2, x + k - 4, y - k, v, 1)
    s.line(x + k - 4, y - 2, x - k + 3, y - k, v, 1)
    s.rect(x - k - 2, y - k - 2, x + k + 2, y - k, rim)
    s.rect(x - k, top, x + k, y - k - 2, v)
    for bx in range(x - k + 4, x + k, 6):
        s.rect(bx, top, bx + 1, y - k - 2, v + 0.5)
    for by in (top + 6, y - k - 10):
        s.rect(x - k, by, x + k, by + 1, rim)
    for i in range(k // 2 + 3):
        s.rect(x - k - 2 + 2 * i, top - 1 - i, x + k + 2 - 2 * i, top - i, v)
    s.rect(x + k - 1, top, x + k, y - k - 2, rim)
    s.line(x, top - k // 2 - 2, x + k + 2, top, rim)


def roofs():
    """The billboard's roof. The page lays the billboard over the middle."""
    h, deck = 420, 392
    s = Art(W, h, 4)
    fall = np.clip((s.y - 30) / 330, 0, 1)
    s.add(fall ** 1.4 * (1.5 + 3.6 * s.cloud(3, 90, 26)))
    # the city behind, two depths
    for depth, (tops, v, lit) in enumerate((((150, 250), 1.0, 0.10), ((215, 310), 0.35, 0.16))):
        x = -10
        while x < W:
            w = s.r.randint(26, 54)
            t = s.r.randint(*tops) - int(46 * abs(x + w / 2 - 320) / 320)
            s.rect(x, t, x + w, h, 0)
            s.a[t:, max(x, 0):x + w] = v + 0.9 * np.clip((s.y[t:, max(x, 0):x + w] - 250) / 140, 0, 1)
            s.rect(x, t, x + w, t + 1, 3 - depth)
            if s.r.random() < 0.5:
                c = x + w // 2
                s.rect(c - 6, t - 8, c + 6, t, v)
                s.rect(c - 6, t - 8, c + 6, t - 7, 3 - depth)
                s.rect(c, t - 24, c + 1, t - 8, 2 - depth)
            # Lit windows only out in the margins: words and the billboard take the middle
            mid = x + w / 2
            s.windows(x + 4, t + 6, x + w - 3, deck, 2 + depth, 3 + depth, 4, 6, lit if abs(mid - 320) > 214 else 0, max(v - 0.6, 0), (4, 5, 5, 6))
            x += w + s.r.randint(-2, 5)
    s.lamp(560, 210, 250, 170, 1.7, s.a >= 0.1)
    s.add(2.2 * np.exp(-((s.y - deck) / 60) ** 2) * (0.5 + s.cloud(8, 60, 20)))
    # near: things standing on the roof
    # (the billboard hides x 102 to 538 on a wide screen, and 1440 px shows 80 to 560)
    tank(s, 42, deck, 24, 0, 4)
    s.rect(72, deck - 34, 101, deck, 0); s.rect(72, deck - 34, 101, deck - 33, 4)  # stair hut, door open
    s.rect(83, deck - 24, 95, deck, 6); s.rect(85, deck - 22, 93, deck, 7)
    for x in (596, 606, 616):  # chimney pots
        s.rect(x, deck - 26, x + 7, deck, 0); s.rect(x - 1, deck - 28, x + 8, deck - 26, 3)
    s.rect(592, deck - 14, 628, deck, 0); s.rect(592, deck - 14, 628, deck - 13, 3)
    for i in range(46):  # smoke
        s.lamp(610 + 5 * math.sin(i / 6) - i * 0.5, deck - 32 - i * 2.4, 5 + i * 0.35, 4 + i * 0.2, 0.75 * (1 - i / 46))
    s.rect(540, deck - 20, 587, deck, 0)  # skylight
    for i in range(12):
        s.rect(540 + i * 2, deck - 20 - i, 587 - i * 2, deck - 19 - i, 6 if i % 6 else 0)
    for x in (551, 563, 575):
        s.rect(x, deck - 32, x + 1, deck - 20, 0)
    s.line(8, deck, 8, deck - 70, 0, 2)  # aerial
    for i, n in enumerate((18, 14, 10, 7)):
        s.rect(8 - n, deck - 68 + i * 8, 10 + n, deck - 67 + i * 8, 0)
    for x, w in ((89, 60), (563, 56)):
        s.lamp(x, deck - 20, w, 44, 1.5, s.a >= 0.2)
    # the cornice the facade hangs from
    s.rect(0, deck, W, h, 1)
    s.rect(0, deck, W, deck + 2, 5); s.rect(0, deck + 2, W, deck + 6, 2); s.rect(0, deck + 6, W, deck + 7, 3)
    for x in range(4, W, 16):
        s.rect(x, deck + 7, x + 8, deck + 14, 2); s.rect(x, deck + 7, x + 1, deck + 14, 3); s.rect(x, deck + 14, x + 8, deck + 16, 0)
    s.rect(0, deck + 18, W, deck + 20, 2); s.rect(0, deck + 20, W, h, 0)
    s.save("roofs")


def facade():
    t = Art(24, 12)
    t.bricks(0, 0, 24, 12, 0.5, 0)
    t.a = np.where(t.a > 0, 1, 0).astype(float)
    t.save("brick")
    h = 420
    s = Art(W, h, 11)
    s.bricks(0, 0, W, h, 1, 0)
    for side in (0, 1):  # the neighbours' windows, out in the margins
        for x in (-6, 27, 60) if side == 0 else (556, 589, 622):
            for y in (144, 264):
                on = s.r.random() < 0.4
                s.rect(x - 3, y - 4, x + 27, y, 2); s.rect(x - 2, y, x + 26, y + 68, 0)
                s.rect(x, y + 2, x + 24, y + 66, 5.4 if on else 0.6)
                if on:
                    s.a[y + 2:y + 66, x:x + 24] += np.linspace(1.2, -0.8, 64)[:, None]
                    s.rect(x, y + 2, x + 7, y + 66, 5); s.rect(x + 17, y + 2, x + 24, y + 66, 5)
                s.rect(x, y + 33, x + 24, y + 35, 0); s.rect(x + 11, y + 2, x + 13, y + 66, 0)
                s.rect(x - 5, y + 68, x + 29, y + 71, 3)
    for x in (92, 543):  # drainpipes
        s.rect(x, 0, x + 5, h - 14, 0); s.rect(x + 1, 0, x + 3, h - 16, 2); s.rect(x + 1, 0, x + 2, h - 16, 3)
        s.rect(x - 3, h - 18, x + 8, h - 14, 2); s.rect(x - 3, h - 18, x + 8, h - 17, 3)
        for y in (70, 160, 250, 340):
            s.rect(x - 2, y, x + 7, y + 4, 2)
    s.save("facade")


def stirred(i, fn, m, s):
    """The thing in room i, halfway through what it does when hovered; s is -1 or 1."""
    out = m.copy()
    if i == 0:  # the coat sways on its stand
        for y in range(40):
            out[y] = np.roll(m[y], s * round(3 * y / 39))
    elif i == 1:  # the radio plays: it jumps and notes leave it
        out = np.roll(m, -1, 0)
        x, y = (2, 9) if s < 0 else (31, 4)
        for dx, dy in ((0, 5), (1, 5), (0, 6), (1, 6), (2, 0), (2, 1), (2, 2), (2, 3), (2, 4), (2, 5), (3, 1), (4, 2)):
            out[y + dy, x + dx] = 3
    elif i == 2:  # the crosshair tracks
        out = np.roll(np.roll(m, 3 * s, 1), 2 if s > 0 else -1, 0)
    elif i == 3:  # the hands go round
        out = M.motif(lambda d, o: M.clock(d, o, turn=s + 1.5))
    elif i == 4:  # the hat tips
        for x in range(41):
            out[:32, x] = np.roll(m[:32, x], s * round((x - 20) / 5))
    else:  # the pin hops
        out = M.motif(lambda d, o: M.streets(d, o, lift=4 if s < 0 else 7))
    return out


def rooms():
    """Six windows side by side. Rows: off, on, two moments of the lit room moving, two of the dark one."""
    w, h = 56, 84
    items = [(M.coat, "skin"), (M.radio, "audio"), (M.crosshair, "ui"), (M.clock, "qol"), (M.hat, "model"), (M.streets, "map")]
    out = np.zeros((6 * h, 6 * w, 3), np.uint8)
    for i, (fn, kind) in enumerate(items):
        still = M.motif(fn)
        for row, (on, move) in enumerate(((0, 0), (1, 0), (1, -1), (1, 1), (0, -1), (0, 1))):
            m = stirred(i, fn, still, move) if move else still
            s = Art(w, h, 20 + i)
            s.rect(4, 4, w - 4, h - 7, 5.1 if on else 0.35)
            inside = (s.x >= 4) & (s.x < w - 4) & (s.y >= 4) & (s.y < h - 7)
            if on:
                s.lamp(28, 8, 40, 80, 2.7, inside)
                if i % 2:  # wallpaper
                    s.add(-0.8, inside & (s.x % 8 < 3))
                else:
                    s.add(-0.7, inside & ((s.x + s.y) % 10 < 2))
            s.rect(4, 66, w - 4, h - 7, 2 if on else 0)  # floor
            s.rect(4, 66, w - 4, 67, 6 if on else 1)
            s.add(np.where(on, 2.2, 0) * np.exp(-((s.x - 28) / 14) ** 2), inside & (s.y > 67))
            if on:  # the lamp
                s.rect(27, 4, 29, 9, 0)
                for k in range(4):
                    s.rect(26 - k * 2, 9 + k, 30 + k * 2, 10 + k, 0)
                s.rect(25, 13, 31, 15, 8)
            rgb = s.rgb()
            oy, ox = 20, 7
            sub = rgb[oy:oy + 48, ox:ox + 41]
            solid = m >= 0
            ring = np.zeros_like(solid)
            for ax, st in ((0, 1), (0, -1), (1, 1), (1, -1)):
                ring |= np.roll(solid, st, ax)
            if on:
                sub[ring & ~solid] = INK[0]
                sub[solid] = M.ramp(KIND[kind])[m[solid]]
            else:
                sub[solid] = INK[2 + (m[solid] > 1)]
            # frame, glazing bars, sill
            f = rgb
            f[:, :3] = f[:, -3:] = f[:3] = INK[2]
            f[3, 3:-3] = f[3:h - 6, 3] = f[3:h - 6, w - 4] = INK[0]
            f[0] = INK[4]
            bar = INK[1] if on else INK[2]
            f[4:h - 7, 4] = f[4:h - 7, w - 5] = bar
            f[h - 7:h - 5] = INK[0]
            f[h - 5:h - 2] = INK[3]
            f[h - 5] = INK[7 if on else 4]
            f[h - 2:] = INK[0]
            out[row * h:(row + 1) * h, i * w:(i + 1) * w] = rgb
    write(out, "rooms")


def street(out=None):
    """out: the lamp (88 or 552) that is off; only the patch around it is then saved."""
    h, kerb = 400, 372
    s = Art(W, h, 31)
    s.bricks(0, 0, W, 330, 1, 0)
    # closed shops on both sides
    for x0, x1 in ((-40, 74), (566, 680)):
        s.rect(x0, 150, x1, 356, 0)
        s.rect(x0, 150, x1, 176, 2); s.rect(x0, 150, x1, 152, 4); s.rect(x0, 174, x1, 176, 1)
        for y in range(180, 352, 5):
            s.rect(x0 + 8, y, x1 - 8, y + 3, 1.3)
            s.rect(x0 + 8, y, x1 - 8, y + 1, 2)
        s.rect(x0 + 8, 346, x1 - 8, 352, 3)
    # pavement
    s.rect(0, 352, W, kerb, 1.4)
    for x in range(-60, W + 60, 44):
        s.line(x + (x - 320) * 0.05, 352, x + (x - 320) * 0.16, kerb, 0.4)
    s.rect(0, 352, W, 354, 0)
    s.rect(0, kerb, W, kerb + 3, 4); s.rect(0, kerb + 3, W, kerb + 8, 2); s.rect(0, kerb + 8, W, h, 0.5)
    ground = s.y >= 354
    s.lamp(320, 354, 240, 40, 4.2, ground)
    for x in (88, 552):  # street lamps
        s.rect(x - 1, 196, x + 2, 366, 0); s.rect(x + 2, 200, x + 3, 366, 3)
        s.rect(x - 4, 352, x + 5, 368, 0); s.rect(x - 6, 364, x + 7, 368, 0); s.rect(x - 4, 352, x + 5, 353, 3)
        lit = x != out
        s.lamp(x, 186, 66, 78, 2.6 * lit)
        s.rect(x - 6, 176, x + 7, 194, 7 if lit else 2); s.rect(x - 4, 178, x + 5, 192, 8 if lit else 1)
        s.rect(x - 8, 172, x + 9, 176, 0); s.rect(x - 4, 168, x + 5, 172, 0); s.rect(x, 164, x + 1, 168, 0)
        s.rect(x - 7, 194, x + 8, 197, 0); s.rect(x, 176, x + 1, 194, 5 if lit else 0)
        s.lamp(x, 368, 60, 16, 3.4 * lit, ground)
    # puddles keep the light a little longer
    for x, y, r in ((210, 386, 34), (436, 391, 44), (60, 389, 22)):
        d = np.hypot((s.x - x) / r, (s.y - y) / 4)
        s.a[(d < 1) & (s.y > kerb + 8)] = 2.2
        s.add(2.4 * (np.sin(s.x * 0.9) > 0.2), (d < 0.75) & (s.y > kerb + 8) & (abs(s.x - x) < r * 0.4))
    if out:
        write(s.rgb()[108:384, out - 66:out + 66], f"street-off-{'l' if out < 320 else 'r'}")
        return
    s.save("street")
    a = Art(16, 26, 1)  # awning, one stripe and a half
    for x in range(16):
        light = x < 8
        for y in range(22):
            a.a[y, x] = (7 if light else 3) - (0 if y < 3 else 0.02 * y * (1 if light else 0.6))
        end = 22 + round(3 * math.sin((x % 8 + 0.5) / 8 * math.pi))
        a.a[22:, x] = -1
        a.a[22:end, x] = 6 if light else 2
    a.a[0] = 8
    rgba = np.dstack([a.rgb(), np.where(a.a < 0, 0, 255).astype(np.uint8)])
    write(rgba, "awning")


def earth():
    """The road cut open, down to the vault of the station."""
    h, vault = 72, 84
    s = Art(W, h, 41)
    c = s.cloud(5, 34, 9)
    s.rect(0, 0, W, 8, 0.5)
    s.rect(0, 8, W, 11, 4)
    s.a = np.where(s.y >= 11, 0.7 + 1.5 * c, s.a)
    for _ in range(70):  # stones
        x, y, r = s.r.randrange(W), s.r.randrange(14, 60), s.r.choice((2, 2, 3, 4))
        s.a[np.hypot((s.x - x) / r, (s.y - y) / (r * 0.7)) <= 1] = 3
        s.a[np.hypot((s.x - x) / r, (s.y - y - 1) / (r * 0.7)) <= 0.8] = 2
    s.rect(0, 17, W, 26, 0); s.rect(0, 18, W, 24, 3); s.rect(0, 19, W, 20, 5); s.rect(0, 23, W, 24, 2)  # water main
    for x in range(36, W, 92):
        s.rect(x, 15, x + 5, 27, 2); s.rect(x, 15, x + 5, 16, 5)
    # something buried between two vaults: an apple core
    x, y = 240, 43
    for i in range(20):
        n = 3 + round(5 * abs(i - 9.5) / 9.5) if 1 < i < 18 else 5
        s.rect(x - n, y - 6 + i, x + n + 1, y - 5 + i, 6 if i < 4 or i > 15 else 7)
    s.line(x, y - 7, x + 3, y - 13, 5); s.rect(x - 1, y + 1, x, y + 4, 0); s.rect(x + 1, y + 4, x + 2, y + 7, 0)
    # vaults: a row of arches
    for cx in range(-0, W + 1, 160):
        d = np.hypot((s.x - cx) / 80, (s.y - vault) / 52)
        s.a[d < 1.0] = 0
        s.a[(d >= 0.86) & (d < 1.0)] = 3
        s.a[(d >= 0.98) & (d < 1.0)] = 5
        ang = np.arctan2(s.y - vault, (s.x - cx) / 80 * 52)
        s.a[(d >= 0.86) & (d < 0.98) & (np.sin(ang * 24) > 0.93)] = 1
        inside = d < 0.86
        s.a[inside] = 1
        s.lamp(cx, vault - 14, 60, 34, 2.4, inside)
    s.rect(0, h - 4, W, h - 2, 4); s.rect(0, h - 2, W, h, 0)
    s.save("earth")
    t = Art(24, 16)  # glazed tiles
    t.a[:] = 2
    t.a[7] = t.a[15] = 1
    t.a[:7, 11] = t.a[:7, 23] = 1
    t.a[8:15, 5] = t.a[8:15, 17] = 1
    t.save("tiles")


def tunnel():
    """What stays when the train leaves: the tunnel, the rails, the platform edge and its floor."""
    h = 120
    s = Art(W, h, 52)
    c = s.cloud(17, 60, 18)
    s.a = 0.5 + 0.9 * c
    s.rect(0, 0, W, 12, 1); s.rect(0, 0, W, 1, 4); s.rect(0, 12, W, 14, 0)
    for x in range(-20, W, 80):  # ribs of the vault
        s.rect(x, 12, x + 6, 90, 2); s.rect(x, 12, x + 1, 90, 3); s.rect(x + 6, 12, x + 8, 90, 0)
    for y in (24, 28):  # cables
        s.rect(0, y, W, y + 1, 3); s.rect(0, y + 1, W, y + 2, 0)
    for x in range(100, W, 160):  # work lights
        s.lamp(x + 3, 42, 46, 36, 2.6, s.y < 90)
        s.rect(x, 36, x + 7, 46, 0); s.rect(x + 1, 38, x + 6, 45, 7)
    s.rect(0, 90, W, 106, 0); s.rect(0, 92, W, 93, 4)
    for x in range(0, W, 16):
        s.rect(x, 94, x + 7, 96, 2)
    # platform edge, and the floor that leads to the next room
    s.rect(0, 96, W, 99, 7); s.rect(0, 99, W, h, 2)
    for x in range(0, W, 8):
        s.rect(x, 96, x + 2, 99, 5)
    s.lamp(320, 99, 420, 34, 2, s.y >= 99)
    for y in (105, 113):
        s.rect(0, y, W, y + 1, 0.6)
    s.rect(0, h - 3, W, h, 0)
    s.save("tunnel")


def train():
    """Four cars on their own see-through strip: src/styles.css drives them along the tunnel."""
    n, car, h = 4, 300, 86
    s = Art(n * car, h, 51, -1)
    s.rect(0, 0, s.w, 78, 3); s.rect(0, 0, s.w, 2, 5)
    s.rect(0, 50, s.w, 54, 7); s.rect(0, 54, s.w, 55, 5)
    s.rect(0, 74, s.w, 80, 1)
    for k in range(n):
        x0 = k * car + 14
        for x in (x0 + 8, x0 + 64, x0 + 108, x0 + 164, x0 + 208, x0 + 264):
            door = x in (x0 + 64, x0 + 164, x0 + 264)
            w = 26 if door else 36
            if k == n - 1 and x == x0 + 264:
                continue  # the driver's end
            if door:
                s.rect(x - 4, 6, x + w, 76, 2); s.rect(x - 4, 6, x - 3, 76, 0); s.rect(x + w, 6, x + w + 1, 76, 0)
                s.rect(x + 10, 6, x + 12, 76, 0)
                panes = ((x, x + 8), (x + 14, x + 22))
            else:
                panes = ((x, x + w),)
            for a, b in panes:
                s.rect(a - 1, 11, b + 1, 45, 0)
                s.rect(a, 12, b, 44, 6.6)
                box = (s.x >= a) & (s.x < b) & (s.y >= 12) & (s.y < 44)
                s.add(1.3 * np.clip((26 - s.y) / 14, 0, 1), box)
                if not door:
                    for px in range(a + 5, b - 6, 11):
                        r = s.r.random()
                        if r < 0.62:  # somebody
                            t = s.r.randint(22, 27)
                            col = s.r.choice((0, 1, 2))
                            s.rect(px - 3, t + 7, px + 6, 44, col); s.rect(px - 1, t, px + 4, t + 6, col)
                            if r < 0.3:  # with a hat
                                s.rect(px - 3, t, px + 6, t + 1, col); s.rect(px - 1, t - 3, px + 4, t, col)
                    s.rect(a, 16, b, 17, 4)
        if k:
            s.rect(x0 - 14, 0, x0 - 6, 78, 0)  # between the cars
            for gy in range(2, 78, 4):
                s.rect(x0 - 13, gy, x0 - 7, gy + 2, 1)
        for wx in (x0 + 24, x0 + 62, x0 + 206, x0 + 244):
            s.disc(wx, 80, 6, 0); s.disc(wx, 80, 5, 1); s.disc(wx, 80, 2, 3)
    # both ends: a slanted nose, the driver's window and a headlight in front
    e = s.w - 1
    s.rect(e - 24, 12, e - 9, 40, 0); s.rect(e - 23, 13, e - 10, 39, 5.5); s.rect(e - 6, 58, e, 66, 8); s.rect(e - 8, 57, e - 6, 67, 0)
    cut = np.clip((46 - s.y) * 0.2, 0, 9)
    s.a[(e - s.x < cut) | (s.x < cut)] = -1
    s.rect(0, 58, 4, 64, 6)
    rows = []
    wheels = [x0 + dx for x0 in (k * car + 14 for k in range(n)) for dx in (24, 62, 206, 244)]
    for dx, dy in ((0, -3), (3, 0), (0, 3), (-3, 0)):  # a mark on each wheel goes round
        for wx in wheels:
            s.disc(wx, 80, 5, 1); s.disc(wx, 80, 2, 3); s.disc(wx + dx, 80 + dy, 1, 5)
        rows.append(np.dstack([s.rgb(), np.where(s.a < 0, 0, 255).astype(np.uint8)]))
    write(np.concatenate(rows), "train")


def machines(out=False):
    """out: the two bulbs are off; only the patch around them is then saved."""
    h = 210
    s = Art(W, h, 61)
    wall = s.cloud(9, 70, 40)
    s.add(np.clip(0.2 + 0.9 * wall - 0.004 * s.y, 0, 1))
    def pipe(y, t, v=2):
        s.rect(0, y - 1, W, y + t + 1, 0); s.rect(0, y, W, y + t, v); s.rect(0, y + 1, W, y + 2, v + 2); s.rect(0, y + t - 1, W, y + t, v - 1)
    pipe(8, 12); pipe(26, 6, 1); pipe(36, 16)
    for x in range(26, W, 118):
        for y, t in ((8, 12), (36, 16)):
            s.rect(x, y - 3, x + 6, y + t + 3, 2); s.rect(x, y - 3, x + 6, y - 2, 5); s.rect(x + 5, y - 3, x + 6, y + t + 3, 0)
    for x, t in ((70, 13), (88, 6), (546, 6), (557, 13)):  # drops along the margins
        s.rect(x - 1, 30, x + t + 1, h, 0); s.rect(x, 30, x + t, h, 2); s.rect(x + 1, 30, x + 2, h, 4); s.rect(x + t - 1, 30, x + t, h, 1)
        for y in (74, 150):
            s.rect(x - 3, y, x + t + 3, y + 5, 2); s.rect(x - 3, y, x + t + 3, y + 1, 5); s.rect(x - 3, y + 5, x + t + 3, y + 6, 0)
    for x in (430, 462, 494):  # gauges (their needles move: scripts/sprites.py)
        s.rect(x, 50, x + 2, 66, 3)
        s.disc(x + 1, 74, 12, 0); s.disc(x + 1, 74, 11, 5); s.disc(x + 1, 74, 9, 8)
        for i in range(9):
            t = -2.3 + i * 0.57
            px, py = x + 1 + 7 * math.sin(t), 74 - 7 * math.cos(t)
            s.rect(px, py, px + 1, py + 1, 0)
    for x in (312, 364):  # bare bulbs
        s.rect(x - 1, 52, x + 2, 60, 0); s.lamp(x, 68, 74, 60, 0 if out else 1.5)
        s.rect(x - 3, 58, x + 4, 62, 4); s.disc(x, 67, 5, 3 if out else 8); s.rect(x - 2, 61, x + 3, 64, 2 if out else 7)
        s.rect(x - 7, 61, x + 8, 62, 5)
    s.a = np.where(s.y > h - 46, np.where((s.x < 97) | (s.x > 543), s.a, s.a * np.clip((h - s.y) / 46, 0, 1)), s.a)
    if out:
        write(s.rgb()[0:134, 232:444], "bulbs-off")
        return
    s.save("machines")
    t = Art(W, 40, 1)  # the pipes along the margins go on
    for x, tk in ((70, 13), (88, 6), (546, 6), (557, 13)):
        t.rect(x, 0, x + tk, 40, 2); t.rect(x + 1, 0, x + 2, 40, 4); t.rect(x + tk - 1, 0, x + tk, 40, 1)
    t.save("machines-wall")


def door():
    """The foot of the apple: the lit door the hero only shows from afar."""
    h, g, cx = 420, 344, 320
    s = Art(W, h, 71)
    # night and moon behind, on both sides of the great round body
    s.add(1.0 + 2.2 * s.cloud(12, 80, 24) + 1.2 * s.y / h)
    s.lamp(600, 90, 190, 190, 3.2); s.lamp(30, 150, 170, 190, 1.8)
    for x, w, t in ((-6, 34, 196), (30, 26, 236), (56, 40, 262), (560, 34, 250), (592, 30, 214), (620, 40, 240)):
        s.rect(x, t, x + w, g, 0.6); s.rect(x, t, x + w, t + 1, 3)
        s.windows(x + 4, t + 7, x + w - 3, g - 14, 3, 4, 4, 6, 0.3, 0, (5, 6))
    d = np.hypot((s.x - cx) / 286, (s.y - 40) / 330)
    body = (d < 1) & (s.y < g)
    s.a[body] = 0.7
    s.add(-0.7 * np.clip(1 - s.y / 130, 0, 1), body)  # it fades into the dark the words sit on
    rim = (d >= 0.988) & (d < 1) & (s.y < g)
    s.a[rim & (s.x > cx)] = 7; s.a[rim & (s.x <= cx)] = 5
    s.a[(d >= 0.975) & (d < 0.988) & (s.y < g) & (s.x > cx)] = 4
    # faint rooms, a few awake; none behind the words in the middle
    for y in range(18, g - 40, 24):
        for x in range(cx - 280, cx + 270, 22):
            if np.hypot((x + 5 - cx) / 286, (y + 7 - 40) / 330) < 0.93 and not (abs(x + 5 - cx) < 62 and y > 170) and abs(x + 5 - cx) > (186 if y < 242 else 0):
                on = s.r.random() < (0.16 if y > 190 else 0.1)
                s.rect(x, y, x + 10, y + 14, (s.r.choice((5, 6, 7)) if on else 1.7))
                s.rect(x, y + 6, x + 10, y + 7, 0); s.rect(x - 1, y + 14, x + 11, y + 15, 2)
    # ground
    s.rect(0, g, W, h, 1)
    for i, y in enumerate((g + 4, g + 11, g + 21, g + 35, g + 54)):
        s.rect(0, y, W, y + 1, 0)
    for x in range(-900, 1600, 60):
        s.line(cx + (x - cx) * 0.42, g, cx + (x - cx) * 0.95, h, 0)
    # light spilling out
    ground = s.y >= g
    spread = 40 + (s.y - g) * 1.5
    s.add(5.2 * np.clip(1 - np.abs(s.x - cx) / spread, 0, 1) ** 0.7 * np.clip(1 - (s.y - g) / 96, 0, 1), ground)
    s.lamp(cx, g - 40, 130, 120, 2.6, body)
    # portal: steps, stone surround, arch, two leaves standing open
    for i in range(4):
        s.rect(cx - 52 - i * 6, g - 8 + i * 4, cx + 52 + i * 6, g - 4 + i * 4, 3); s.rect(cx - 52 - i * 6, g - 8 + i * 4, cx + 52 + i * 6, g - 7 + i * 4, 7)
    base, spring = g - 8, g - 64
    def arch(r, v):
        s.rect(cx - r, spring, cx + r, base, v)
        s.a[(np.hypot(s.x - cx + 0.5, s.y - spring) <= r) & (s.y < spring)] = v
    arch(42, 0); arch(41, 4); arch(38, 2); arch(35, 5); arch(33, 0); arch(31, 7)
    inside = (np.abs(s.x - cx + 0.5) < 31) & (s.y < base) & ((s.y >= spring) | (np.hypot(s.x - cx + 0.5, s.y - spring) < 31))
    s.lamp(cx, spring + 6, 40, 60, 1.6, inside)
    s.a[inside & (s.y < spring) & (np.abs(np.sin(np.arctan2(s.y - spring, s.x - cx) * 5)) < 0.09)] = 1
    s.rect(cx - 31, spring - 1, cx + 31, spring + 1, 1)
    for side in (-1, 1):
        a, b = (cx - 31, cx - 20) if side < 0 else (cx + 20, cx + 31)
        s.rect(a, spring + 1, b, base, 1); s.rect(a + 2, spring + 6, b - 2, spring + 24, 3); s.rect(a + 2, spring + 30, b - 2, base - 5, 3)
        s.rect(b if side < 0 else a - 1, spring + 1, (b if side < 0 else a - 1) + 1, base, 8)
        lx = cx + side * 60  # wall lamps
        s.lamp(lx, g - 58, 34, 40, 3.2, body)
        s.rect(lx - 3, g - 64, lx + 4, g - 52, 8); s.rect(lx - 5, g - 66, lx + 6, g - 64, 0); s.rect(lx - 4, g - 52, lx + 5, g - 50, 0); s.rect(lx, g - 50, lx + 1, g - 42, 0)
    # hall beyond: a counter and a hanging lamp
    s.rect(cx - 1, spring + 1, cx + 1, spring + 9, 1); s.rect(cx - 6, spring + 9, cx + 6, spring + 11, 1); s.rect(cx - 4, spring + 11, cx + 4, spring + 13, 8)
    s.rect(cx - 13, base - 15, cx + 13, base, 5); s.rect(cx - 15, base - 17, cx + 15, base - 15, 1)
    s.rect(cx - 3, base - 26, cx + 4, base - 17, 1); s.rect(cx - 2, base - 32, cx + 3, base - 26, 1); s.rect(cx - 4, base - 33, cx + 5, base - 32, 1); s.rect(cx - 2, base - 36, cx + 3, base - 33, 1)
    s.a = np.where(s.y > h - 26, s.a * (h - s.y) / 26, s.a)
    s.a = s.a[110:] * np.clip((s.y[110:] - 110) / 55, 0, 1)  # the page fades in here
    s.h = h - 110
    s.save("door")


def cabinet():
    """The machine room's furniture: a riveted panel (nine slices of 10), a warning lamp, louvres, four gauges on a pipe."""
    s = Art(30, 30, 1, 1)
    s.rect(0, 0, 30, 30, 0); s.rect(1, 1, 29, 29, 3); s.rect(1, 1, 29, 2, 5); s.rect(1, 1, 2, 29, 4); s.rect(1, 28, 29, 29, 2)
    s.rect(5, 5, 25, 25, 0); s.rect(6, 6, 25, 25, 1)
    for x in (3, 26):
        for y in (3, 26):
            s.rect(x - 1, y - 1, x + 1, y + 1, 6); s.rect(x, y, x + 1, y + 1, 1)
    s.save("panel")
    s = Art(6, 12, 1, 1)
    s.rect(0, 1, 4, 11, 0); s.rect(4, 1, 5, 11, 3)
    s.save("louvre")
    s = Art(13, 13, 1, -1)
    s.disc(6, 6, 6, 4); s.disc(6, 6, 5, 0); s.disc(6, 6, 4, 7); s.disc(5, 5, 1, 8)
    lit = np.dstack([s.rgb(), np.where(s.a < 0, 0, 255).astype(np.uint8)])
    s.disc(6, 6, 4, 2); s.disc(5, 5, 1, 4)  # second frame: off
    write(np.concatenate([lit, np.dstack([s.rgb(), lit[..., 3]])], axis=1), "pilot")
    s = Art(27 * 4, 27, 1, -1)
    for i, a in enumerate((-1.5, -0.4, 0.8, 1.9)):
        cx = 27 * i + 13
        s.disc(cx, 13, 13, 0); s.disc(cx, 13, 12, 5); s.disc(cx, 13, 10, 8)
        for j in range(9):
            t = -2.3 + j * 0.57
            px, py = cx + 8 * math.sin(t), 13 - 8 * math.cos(t)
            s.rect(round(px), round(py), round(px) + 1, round(py) + 1, 0)
        s.line(cx, 13, cx + 7 * math.sin(a), 13 - 7 * math.cos(a), 0); s.disc(cx, 13, 1, 0)
    write(np.dstack([s.rgb(), np.where(s.a < 0, 0, 255).astype(np.uint8)]), "gauges")


def hardware():
    """The billboard's lamps (above) and trestle (below), repeated along its edges."""
    s = Art(80, 22, 1, -1)
    s.rect(39, 6, 41, 22, 3); s.rect(30, 4, 50, 6, 3)
    for i in range(6):
        s.rect(26 - i, 6 + i, 34 + i, 7 + i, 4)
        s.rect(46 - i, 6 + i, 54 + i, 7 + i, 4)
    s.rect(21, 12, 39, 14, 8); s.rect(41, 12, 59, 14, 8)
    write(np.dstack([s.rgb(), np.where(s.a < 0, 0, 255).astype(np.uint8)]), "lamps")
    s = Art(80, 34, 1, -1)
    s.line(0, 0, 40, 34, 0, 2); s.line(78, 0, 38, 34, 0, 2)
    s.rect(0, 0, 80, 3, 0); s.rect(0, 0, 80, 1, 3)
    s.rect(38, 0, 42, 34, 0); s.rect(41, 0, 42, 34, 3)
    s.rect(78, 0, 80, 34, 0); s.rect(0, 0, 2, 34, 0)
    write(np.dstack([s.rgb(), np.where(s.a < 0, 0, 255).astype(np.uint8)]), "trestle")


if __name__ == "__main__":
    roofs(); facade(); rooms(); street(); earth(); tunnel(); train(); machines(); cabinet(); door(); hardware()
    street(88); street(552); machines(out=True)
    import sprites
    sprites.main()
