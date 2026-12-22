"""Small pixel drawings of the made-up mods, shared by the facade's rooms (places.py) and by the
placeholder pictures of the test Store (fake-store.py). All drawn here, nothing traced.
Each motif paints level numbers on a transparent mask: 0 dark, 1 mid, 2 light, 3 shine."""
import numpy as np
from PIL import Image, ImageDraw


def bayer(h, w):
    """The same 8x8 ordered dither as src/scene.ts."""
    y, x = np.mgrid[0:h, 0:w] + 0.5
    y = h - y  # GL counts from the bottom
    b2 = lambda ax, ay: (np.floor(ax) / 2 + np.floor(ay) ** 2 * 0.75) % 1
    return (b2(x / 4, y / 4) * 0.25 + b2(x / 2, y / 2)) * 0.25 + b2(x, y)


def coat(d, o):
    d.line([(20, 2), (20, 46)], fill=0, width=2)
    d.line([(12, 46), (28, 46)], fill=0, width=2)
    d.polygon([(16, 7), (24, 7), (30, 12), (33, 38), (7, 38), (10, 12)], fill=1)
    d.polygon([(16, 7), (20, 14), (20, 38), (7, 38), (10, 12)], fill=2)
    d.polygon([(15, 6), (25, 6), (20, 15)], fill=3)
    d.line([(20, 15), (20, 38)], fill=0)
    d.rectangle((9, 24, 31, 26), fill=0)
    for y in (18, 21, 30):
        d.point((22, y), fill=3)


def radio(d, o):
    d.rectangle((3, 40, 37, 42), fill=0)
    d.pieslice((5, 6, 35, 36), 180, 360, fill=1)
    d.rectangle((5, 21, 35, 39), fill=1)
    d.arc((5, 6, 35, 36), 180, 360, fill=3)
    d.ellipse((12, 11, 28, 27), fill=0)
    d.ellipse((14, 13, 26, 25), fill=2)
    for x in range(15, 27, 3):
        d.line([(x, 13), (x, 25)], fill=0)
    d.rectangle((10, 31, 30, 33), fill=3)
    for x in (12, 27):
        d.rectangle((x, 35, x + 2, 37), fill=3)


def crosshair(d, o):
    d.ellipse((4, 6, 36, 38), outline=2, width=2)
    d.ellipse((13, 15, 27, 29), outline=1, width=2)
    for box in ((19, 1, 21, 13), (19, 31, 21, 43), (0, 21, 11, 23), (29, 21, 40, 23)):
        d.rectangle(box, fill=3)
    d.rectangle((19, 21, 21, 23), fill=3)


def hat(d, o):
    d.line([(20, 28), (20, 46)], fill=0, width=2)
    d.ellipse((13, 43, 27, 47), fill=0)
    d.pieslice((8, 6, 32, 42), 180, 360, fill=1)
    d.pieslice((8, 6, 26, 42), 180, 300, fill=2)
    d.ellipse((2, 22, 38, 30), fill=1)
    d.arc((2, 22, 38, 30), 180, 360, fill=3)
    d.rectangle((8, 19, 32, 23), fill=0)


def streets(d, o, lift=0):
    d.rectangle((2, 5, 38, 41), fill=2)
    for x in (10, 19, 30):
        d.line([(x, 5), (x, 41)], fill=0, width=2)
    for y in (13, 24, 34):
        d.line([(2, y), (38, y)], fill=0, width=2)
    d.line([(2, 40), (38, 8)], fill=1, width=3)
    d.ellipse((21, 15 - lift, 28, 22 - lift), fill=3)
    d.polygon([(22, 20 - lift), (27, 20 - lift), (24, 26 - lift)], fill=3)


def clock(d, o, turn=0):
    d.ellipse((3, 5, 37, 39), fill=0)
    d.ellipse((5, 7, 35, 37), fill=2)
    d.ellipse((9, 11, 31, 33), fill=3)
    for a in range(12):
        t = a * np.pi / 6
        d.point((20 + 13 * np.sin(t), 22 - 13 * np.cos(t)), fill=0)
    for t, n in ((turn * 1.6, 9), (2.1 + turn * 0.9, 8)):
        d.line([(20, 22), (20 + round(n * np.sin(t)), 22 - round(n * np.cos(t)))], fill=0, width=2)


def goggles(d, o):
    d.rectangle((0, 19, 40, 25), fill=0)
    for x in (2, 22):
        d.ellipse((x, 13, x + 16, 31), fill=1)
        d.ellipse((x + 3, 16, x + 13, 28), fill=3)
        d.polygon([(x + 5, 26), (x + 11, 17), (x + 13, 20), (x + 8, 28)], fill=2)
    d.rectangle((18, 20, 22, 23), fill=2)


def bars(d, o):
    for i, n in enumerate((34, 25, 12)):
        y = 8 + i * 12
        d.rectangle((1, y, 39, y + 8), fill=0)
        d.rectangle((3, y + 2, 3 + n, y + 6), fill=2)
        d.line([(3, y + 2), (3 + n, y + 2)], fill=3)
        for x in range(9, 39, 6):
            d.line([(x, y + 2), (x, y + 6)], fill=0)


def lantern(d, o):
    d.arc((12, 0, 28, 16), 180, 360, fill=0, width=2)
    d.polygon([(11, 14), (29, 14), (25, 8), (15, 8)], fill=0)
    d.rectangle((12, 15, 28, 38), fill=2)
    d.polygon([(20, 18), (25, 29), (20, 35), (15, 29)], fill=3)
    for x in (12, 28):
        d.line([(x, 14), (x, 40)], fill=0, width=2)
    d.rectangle((9, 39, 31, 43), fill=0)


def film(d, o):
    for i in range(3):
        x = 1 + i * 13
        d.rectangle((x, 6, x + 12, 40), fill=0)
        d.rectangle((x + 2, 12, x + 10, 34), fill=2 if i != 1 else 3)
        d.polygon([(x + 2, 34), (x + 6, 22 + i), (x + 10, 34)], fill=1)
        for k in range(3):
            for y in (8, 37):
                d.rectangle((x + 1 + k * 4, y, x + 2 + k * 4, y + 1), fill=3)


def record(d, o):
    d.ellipse((2, 4, 38, 40), fill=0)
    for r, c in ((14, 1), (11, 0), (9, 1), (7, 2)):
        d.ellipse((20 - r, 22 - r, 20 + r, 22 + r), outline=c)
    d.ellipse((15, 17, 25, 27), fill=3)
    d.point((20, 22), fill=0)
    d.line([(38, 2), (36, 16), (28, 26)], fill=2, width=2)


def rain(d, o):
    d.pieslice((2, 6, 38, 42), 180, 360, fill=2)
    d.pieslice((12, 6, 28, 42), 180, 360, fill=1)
    d.arc((2, 6, 38, 42), 180, 360, fill=3)
    d.line([(20, 24), (20, 42)], fill=0, width=2)
    d.arc((13, 37, 21, 46), 0, 180, fill=0, width=2)
    for x, y in ((6, 30), (12, 38), (29, 31), (34, 39)):
        d.line([(x, y), (x - 2, y + 5)], fill=3)


def motif(fn):
    """-1 where empty, else 0-3; 41 x 48."""
    im = Image.new("L", (41, 48), 255)
    fn(ImageDraw.Draw(im), None)
    a = np.asarray(im).astype(int)
    return np.where(a == 255, -1, a)


def ramp(hexa):
    c = np.array([int(hexa[i:i + 2], 16) for i in (1, 3, 5)], float)
    return np.array([c * 0.16 + (6, 8, 10), c * 0.42, c * 0.78, c * 0.55 + np.array([255, 236, 200]) * 0.45]).astype(np.uint8)


def tile(fn, colour, seed):
    """A 110 x 62 placeholder mod picture, four colours, enlarged four times."""
    h, w = 62, 110
    r = np.random.default_rng(seed)
    y, x = np.mgrid[0:h, 0:w].astype(float)
    cx, cy = r.uniform(35, 75), r.uniform(20, 42)
    a, dist = np.arctan2(y - cy, x - cx), np.hypot(x - cx, y - cy)
    back = [lambda: 1.9 - dist / 38 + 0.35 * (np.sin(a * 14) > 0), lambda: 0.4 + 1.5 * y / h + 0.3 * (np.sin((x + y) / 5) > 0.3),
            lambda: 1.9 * np.exp(-dist / 34) + 0.35 * (np.floor(x / 11) % 2)][seed % 3]()
    lv = np.clip(np.floor(back + bayer(h, w)), 0, 2).astype(int)
    m = motif(fn)
    oy, ox = (h - 48) // 2 + 1, (w - 41) // 2
    solid = np.zeros((h, w), bool)
    solid[oy:oy + 48, ox:ox + 41] = m >= 0
    edge = solid | np.roll(solid, 1, 0) | np.roll(solid, -1, 0) | np.roll(solid, 1, 1) | np.roll(solid, -1, 1)
    lv[edge] = 0
    sub = lv[oy:oy + 48, ox:ox + 41]
    sub[m >= 0] = m[m >= 0]
    return Image.fromarray(ramp(colour)[lv], "RGB").resize((w * 4, h * 4), Image.NEAREST)
