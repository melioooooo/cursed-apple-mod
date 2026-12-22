"""Draws the hero's city as two small maps read by src/scene.ts.
   python3 scripts/scene-maps.py      (needs numpy and Pillow; run from site/)
Every shape here is ours: the symbol is public/brand/symbol.svg, the rest is rectangles.
Channels, one map pixel = one art pixel:
  R  how light the material is, before fog
  G  0 = no window; 1-255 = a lit window and the seed that decides when it goes out
  B  0 = sky; higher = nearer (less fog)"""
import random
import re

import numpy as np
from PIL import Image, ImageDraw

SKYLINE_FAR, APPLE, MID, NEAR = 70, 110, 170, 255


class Map:
    def __init__(self, w, h, seed):
        self.w, self.h, self.rnd = w, h, random.Random(seed)
        self.a = np.zeros((h, w, 3), np.uint8)

    def rect(self, x0, y0, x1, y1, lum, depth):
        x0, x1 = max(0, x0), min(self.w, x1)
        y0, y1 = max(0, y0), min(self.h, y1)
        if x0 < x1 and y0 < y1:
            self.a[y0:y1, x0:x1] = (lum, 0, depth)

    def window(self, x, y, w, h):
        if 0 <= x and x + w <= self.w and 0 <= y and y + h <= self.h:
            self.a[y:y + h, x:x + w, 1] = self.rnd.randint(1, 255)

    def tower(self, x, w, top, depth, lum, win=None, lit=0.3, crown=None, bottom=None):
        """A 1930s block: optional setbacks and crown, a lit left or right edge, a window grid."""
        r = self.rnd
        bottom = bottom or self.h
        steps = [(x, w, top)]
        if crown in ("steps", "spire"):
            sx, sw, st = x, w, top
            for _ in range(3 if w > 26 else 2):
                cut = max(2, sw // 7)
                sx, sw, st = sx + cut, sw - 2 * cut, st - r.randint(4, 9)
                steps.append((sx, sw, st))
        for sx, sw, st in steps:
            self.rect(sx, st, sx + sw, bottom, lum, depth)
            self.rect(sx, st, sx + sw, st + 1, lum + 34, depth)  # the ledge catches the moon
        sx, sw, st = steps[-1]
        cx = sx + sw // 2
        if crown == "spire":
            for i in range(5):
                self.rect(cx - 4 + i, st - 3 * i - 3, cx + 4 - i, st - 3 * i, lum, depth)
            self.rect(cx, st - 34, cx + 1, st - 14, lum + 20, depth)
        if crown == "tank":  # the water tower on its legs
            tx = x + r.randint(3, max(3, w - 17))
            self.rect(tx + 1, top - 7, tx + 2, top, lum + 10, depth)
            self.rect(tx + 11, top - 7, tx + 12, top, lum + 10, depth)
            self.rect(tx + 6, top - 7, tx + 7, top, lum + 10, depth)
            self.rect(tx, top - 8, tx + 13, top - 7, lum + 24, depth)
            self.rect(tx, top - 19, tx + 13, top - 8, lum, depth)
            self.rect(tx, top - 15, tx + 13, top - 14, lum + 14, depth)
            for i in range(6):
                self.rect(tx + i, top - 20 - i, tx + 13 - i, top - 19 - i, lum + (26 if i == 0 else 0), depth)
        if win:
            ww, wh, gx, gy = win
            for sx, sw, st in steps:
                n = (sw - 4 + gx) // (ww + gx)
                pad = (sw - (n * (ww + gx) - gx)) // 2
                limit = min(bottom, self.h - 8) if (sx, sw, st) == steps[0] else top
                for wy in range(st + 5, limit - wh, wh + gy):
                    row = r.random() < 0.12  # a floor still at work
                    for i in range(n):
                        wx = sx + pad + i * (ww + gx)
                        if r.random() < (0.8 if row else lit):
                            self.window(wx, wy, ww, wh)
                        elif 0 <= wx and wx + ww <= self.w:
                            self.a[max(wy, 0):wy + wh, wx:wx + ww, 0] = max(lum - 14, 0)

    def row(self, tops, widths, depth, lum, win, lit, crowns, gap=0, skip=None):
        x = -self.rnd.randint(0, 14)
        while x < self.w:
            w = self.rnd.randint(*widths)
            if not (skip and skip(x + w / 2)):
                self.tower(x, w, tops(x + w / 2) + self.rnd.randint(-9, 9), depth, lum + self.rnd.randint(-5, 5), win, lit, self.rnd.choice(crowns))
            x += w + self.rnd.randint(0, gap)

    def apple(self, cx, bottom, scale):
        """The brand symbol as a building; its windows are lit."""
        svg = open("public/brand/symbol.svg").read()
        paths = re.findall(r' d="([^"]+)"', svg)
        ss = 4
        im = Image.new("1", (self.w * ss, self.h * ss), 0)
        body, holes = [], []
        for i, d in enumerate(paths):
            for poly in flatten(d):
                # Same transforms as the file: the city is flipped, the leaf is moved.
                pts = [(x, 76.6 - y) for x, y in poly] if i == 0 else [(x - 1, y + 3.6) for x, y in poly]
                box = (min(p[0] for p in pts), max(p[0] for p in pts))
                (holes if i == 0 and box[1] - box[0] < 4 else body).append(pts)
        to = lambda p: ((cx + (p[0] - 32) * scale) * ss, (bottom + (p[1] - 64.5) * scale) * ss)
        dr = ImageDraw.Draw(im)
        for pts in body:
            dr.polygon([to(p) for p in pts], fill=1)
        mask = np.asarray(im.convert("L").resize((self.w, self.h), Image.BOX)) > 127
        self.a[mask] = (16, 0, APPLE)
        sides = mask & ~(np.roll(mask, 1, 1) & np.roll(mask, -1, 1))
        # Rows of rooms in the round body: nearly all dark, a few awake
        own = random.Random(3)  # its own dice: the skyline around it stays as it was
        foot = max(y for y in range(self.h) if mask[y, cx])  # where the body lifts off the ground, in the middle
        room = lambda x, y: mask[y - 3:y + 8, x - 4:x + 8].all() and not (abs(x + 1 - cx) < 13 and y > foot - 24)
        for wy in range(round(bottom - 32 * scale) + 12, bottom - 8, 9):
            for wx in range(cx - 1 - 8 * 14, cx + 8 * 14, 8):
                if room(wx, wy) and all(not (round(min(p[1] for p in map(to, h)) / ss) - 6 < wy < round(max(p[1] for p in map(to, h)) / ss) + 4) for h in holes):
                    self.a[wy:wy + 5, wx:wx + 4, 0] = 58
                    self.a[wy + 2, wx:wx + 4, 0] = 10
                    if own.random() < 0.07:
                        self.a[wy:wy + 5, wx:wx + 4, 1] = own.randint(1, 255)
                        self.a[wy + 2, wx:wx + 4, 1] = 0
        self.a[sides] = (110, 0, APPLE)  # rim light, stronger on what faces up
        self.a[mask & ~np.roll(mask, 1, 0)] = (170, 0, APPLE)
        # Moonlight wraps the lower body, two pixels deep
        low = np.arange(self.h)[:, None] > bottom - 22 * scale
        for i, lum in ((1, 215), (2, 90)):
            shell = mask & ~(np.roll(mask, i, 1) & np.roll(mask, -i, 1) & np.roll(mask, -i, 0))
            self.a[shell & low & (self.a[..., 0] < lum) & (self.a[..., 1] == 0), 0] = lum
        # The door, lit: the last scene of the page stands in front of it
        for y in range(foot - 15, foot - 1):
            half = 5 if y > foot - 11 else {foot - 15: 2, foot - 14: 3, foot - 13: 4}.get(y, 5)
            self.a[y - 1:y + 1, cx - half - 1:cx + half + 1] = (190, 0, APPLE)
        for y in range(foot - 14, foot - 1):
            half = 4 if y > foot - 12 else {foot - 14: 2, foot - 13: 3}.get(y, 4)
            self.a[y, cx - half:cx + half] = (16, 255, APPLE)
        self.a[foot - 10, cx - 4:cx + 4, 1] = 0
        for pts in holes:
            xs, ys = zip(*[to(p) for p in pts])
            x0, x1, y0, y1 = (round(v / ss) for v in (min(xs), max(xs), min(ys), max(ys)))
            for wy in range(y0, y1, 4):  # each opening becomes small panes
                for wx in range(x0, x1, 3):
                    self.window(wx, wy, 2, 3)

    def save(self, name):
        Image.fromarray(self.a, "RGB").save(f"public/scene/{name}.png", optimize=True)


def flatten(d):
    """Absolute/relative M V H C Z path to polygons (all symbol.svg uses)."""
    tok = re.findall(r"[MmVvHhCcZz]|-?\d*\.?\d+", d)
    out, cur, i, x, y, cmd = [], [], 0, 0.0, 0.0, ""
    num = lambda n: [float(v) for v in tok[i:i + n]]
    while i < len(tok):
        if tok[i].isalpha():
            cmd = tok[i]
            i += 1
            if cmd in "Zz":
                out.append(cur)
                x, y = cur[0]
                cur = []
                continue
        rel = cmd.islower()
        c = cmd.upper()
        if c == "M":
            (a, b), i = num(2), i + 2
            x, y = (x + a, y + b) if rel else (a, b)
            cur = [(x, y)]
        elif c in "VH":
            (a,), i = num(1), i + 1
            if c == "V":
                y = y + a if rel else a
            else:
                x = x + a if rel else a
            cur.append((x, y))
        elif c == "C":
            v, i = num(6), i + 6
            p = [(v[k] + (x if rel else 0), v[k + 1] + (y if rel else 0)) for k in (0, 2, 4)]
            for s in range(1, 25):
                t = s / 24
                u = 1 - t
                cur.append(tuple(u**3 * q0 + 3 * u * u * t * q1 + 3 * u * t * t * q2 + t**3 * q3
                                 for q0, q1, q2, q3 in zip((x, y), *p)))
            x, y = p[2]
    return out


def scene(name, w, h, seed, moon, scale, ground):
    m = Map(w, h, seed)
    cx = moon[0]
    near_moon = lambda x: max(0.0, 1 - abs(x - cx) / (w * 0.42))
    low = lambda x: 20 * max(0.0, 1 - x / (w * 0.4)) if w > h else 0  # leave room under the words
    m.row(lambda x: int(ground - 26 - 30 * near_moon(x) + low(x)), (12, 26), SKYLINE_FAR, 30, (1, 2, 2, 3), 0.16, ["steps", "spire", None, None], 0)
    m.apple(cx, ground - 8, scale)
    m.row(lambda x: int(ground + 12 - 30 * min(1, abs(x - cx) / (w * 0.4)) * (1 if x > cx else 0.55) + low(x) * 0.6), (24, 44), MID, 22, (2, 3, 2, 3), 0.24, ["steps", None, "tank", None], 3)
    m.row(lambda x: h - 26, (46, 84), NEAR, 6, (3, 5, 4, 6), 0.05, ["tank", None, None], 0)
    m.a[h - 6:] = (0, 0, NEAR)
    m.save(name)


if __name__ == "__main__":
    # Keep moon and size in step with SCENES in src/scene.ts.
    scene("wide", 640, 360, 12, (404, 200), 2.8, 300)
    scene("tall", 300, 460, 5, (150, 316), 2.1, 402)
