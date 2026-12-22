#!/usr/bin/env python3
"""Draws ui/brand/oracle.png, the chalk seal behind the app's pages: our logo
(ui/brand/symbol.svg), the moon's phases around. All ours, nothing from the
game's files.

    python3 tools/oracle.py            # needs ImageMagick (magick)
"""
import math, os, random, re, subprocess, tempfile

W, H = 1000, 960          # shown 1:1, in the window's bottom right corner
CX, CY = W - 300, H - 200  # the seal's middle; the corner cuts the rings
COAL = "#070b0d"           # Theme.coal
rnd = random.Random(5)
out = []


def noise(step):
    """Smooth 1-D noise, -1..1, one new value every `step` pixels."""
    seen = {}
    def at(x):
        i = math.floor(x / step)
        a, b = (seen.setdefault(k, rnd.uniform(-1, 1)) for k in (i, i + 1))
        f = x / step - i
        return a + (b - a) * f * f * (3 - 2 * f)
    return at


def chalk(pts, width, ink, wobble=1.5, closed=False, bite=1.0):
    """One stroke with torn edges and dry gaps. `ink`: 0..1 over the coal."""
    line, run = [], 0.0
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        d = math.hypot(x1 - x0, y1 - y0)
        n = max(1, round(d / 1.5))
        for i in range(n):
            line.append((x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n, run + d * i / n))
        run += d
    line.append((*pts[-1], run))
    sway, fat = noise(45), noise(28)
    edges = [(noise(2.2), noise(7)) for _ in range(2)]
    left, right = [], []
    for i, (x, y, t) in enumerate(line):
        (ax, ay, _), (bx, by, _) = line[max(0, i - 2)], line[min(len(line) - 1, i + 2)]
        d = math.hypot(bx - ax, by - ay) or 1
        nx, ny = -(by - ay) / d, (bx - ax) / d
        taper = 1 if closed else min(1, 0.25 + min(t, run - t) / (width * 2.2))
        off = sway(t) * wobble
        for side, (fine, rough), s in ((left, edges[0], 1), (right, edges[1], -1)):
            w = width / 2 * (1 + 0.25 * fat(t)) * taper
            w += bite * width * (0.13 * fine(t) + 0.16 * rough(t))
            if rnd.random() < 0.012 * bite:
                w += width * rnd.uniform(0.2, 0.6)  # a splinter
            w = max(0.25, w)
            side.append((x + nx * (off + s * w), y + ny * (off + s * w)))
    poly(left + right[::-1], ink)
    if width < 3:
        return
    for _ in range(int(run * width / 55)):  # the paper shows through, along the stroke
        i = rnd.randrange(1, len(line) - 1)
        x, y, _ = line[i]
        dx, dy = line[i + 1][0] - line[i - 1][0], line[i + 1][1] - line[i - 1][1]
        d = math.hypot(dx, dy) or 1
        dx, dy = dx / d, dy / d
        o, l, h = rnd.uniform(-.5, .5) * width, rnd.uniform(1.5, 7), rnd.uniform(.3, .9)
        x, y = x - dy * o, y + dx * o
        poly([(x - dx * l, y - dy * l), (x - dy * h, y + dx * h),
              (x + dx * l, y + dy * l), (x + dy * h, y - dx * h)], 0)


def poly(pts, ink):
    fill = "#f3ead6" if ink else COAL
    d = "M" + "L".join(f"{x:.2f} {y:.2f}" for x, y in pts) + "Z"
    out.append(f'<path d="{d}" fill="{mix(ink)}"/>' if ink else f'<path d="{d}" fill="{fill}"/>')


def mix(ink):
    """Cream over coal, flat: strokes that cross do not add up."""
    a, b = (0x07, 0x0b, 0x0d), (0xf3, 0xea, 0xd6)
    return "#%02x%02x%02x" % tuple(round(p + (q - p) * ink) for p, q in zip(a, b))


def at(r, deg, cx=CX, cy=CY):
    a = math.radians(deg - 90)
    return cx + r * math.cos(a), cy + r * math.sin(a)


def arc(r, a0, a1, cx=CX, cy=CY):
    n = max(8, int(abs(a1 - a0) * r / 180))
    return [at(r, a0 + (a1 - a0) * i / n, cx, cy) for i in range(n + 1)]


def ring(r, width, ink, **k):
    """Drawn by hand: the end runs past the start and misses it a little."""
    a = rnd.uniform(0, 360)
    n = 240
    drift = rnd.choice((-1, 1)) * width * 0.9
    chalk([at(r + drift * (i / n) ** 6, a + 366 * i / n) for i in range(n + 1)], width, ink, **k)


def moon(deg, r, size, phase, ink):
    """phase 0 new .. 1 full; lit on the side of the full moon at the top."""
    x, y = at(r, deg)
    chalk(arc(size, 0, 372, x, y), 2.2, ink, wobble=.8)
    if phase <= 0:
        return
    lit = -1 if 0 < deg < 180 else 1
    turn = math.radians(deg)
    def p(px, py):
        return x + px * math.cos(turn) - py * math.sin(turn), y + px * math.sin(turn) + py * math.cos(turn)
    # hatched by hand from the lit edge to the shadow
    s = size - 3
    k = -s
    while k < s:
        half = math.sqrt(s * s - k * k)
        edge = half * (1 - 2 * phase)
        if half - edge > 2:
            chalk([p(lit * half, k), p(lit * edge, k + rnd.uniform(-1, 1))], 2.4, ink, wobble=.4)
        k += 3.1


def seal():
    faint, soft, main = .065, .09, .135
    # rays, uneven, between the outer rings
    for i in range(60):
        a = i * 6 + rnd.uniform(-.6, .6)
        long = i % 5 == 0
        chalk([at(352, a), at((412 if long else 370) + rnd.uniform(-5, 5), a + rnd.uniform(-.4, .4))],
              3 if long else 2, soft if long else faint, wobble=.8)
    ring(344, 5, soft)
    ring(262, 3, soft)
    ring(250, 7, main * .85, wobble=2.5)
    # broken circle with two claws
    for a in (18, 138, 258):
        chalk(arc(452, a, a + 92), 4, faint * 1.15, wobble=3)
        chalk([at(452, a + 92), at(428, a + 97), at(476, a + 101)], 4, faint * 1.15)
        chalk(arc(476, a + 101, a + 117), 4, faint * 1.15)
    for a in range(0, 360, 9):
        chalk(arc(560, a, a + 5), 3, faint * .9, wobble=1)
    # the moon goes round
    for i, phase in enumerate((1, .72, .5, .25, 0, .25, .5, .72)):
        moon(i * 45, 303, 24 if i % 4 else 28, phase, soft * 1.1)
    for i in range(8):
        x, y = at(303, i * 45 + 22.5)
        for t in (0, 60, 120):
            c, s = 5 * math.cos(math.radians(t)), 5 * math.sin(math.radians(t))
            chalk([(x - c, y - s), (x + c, y + s)], 1.8, soft, wobble=.3)
    logo(main)


def outlines(d):
    """The closed shapes of a path made of M, h, v, l, c and z."""
    shapes, x, y = [], 0.0, 0.0
    for cmd, args in re.findall(r"([MmhvlcZz])([^MmhvlcZz]*)", d):
        n = [float(v) for v in re.findall(r"-?\d*\.?\d+", args)]
        if cmd == "M":
            x, y = n
            shapes.append([(x, y)])
        elif cmd in "Zz":
            shapes[-1].append(shapes[-1][0])
        elif cmd in "hv":
            x, y = (x + n[0], y) if cmd == "h" else (x, y + n[0])
            shapes[-1].append((x, y))
        elif cmd == "l":
            x, y = x + n[0], y + n[1]
            shapes[-1].append((x, y))
        else:
            for k in range(0, len(n), 6):
                p = [(0, 0)] + [(n[k + q], n[k + q + 1]) for q in (0, 2, 4)]
                for i in range(1, 13):
                    t = i / 12
                    w = ((1 - t) ** 3, 3 * t * (1 - t) ** 2, 3 * t * t * (1 - t), t ** 3)
                    shapes[-1].append((x + sum(a * b[0] for a, b in zip(w, p)), y + sum(a * b[1] for a, b in zip(w, p))))
                x, y = shapes[-1][-1]
    return shapes


def logo(ink):
    here = os.path.dirname(os.path.abspath(__file__))
    with open(os.path.join(here, "../ui/brand/symbol.svg")) as f:
        city, leaf = re.findall(r' d="([^"]+)"', f.read())
    k = 6.5
    put = lambda x, y: (CX + (x - 32) * k, CY + (y - 34.5) * k)
    body, *windows = outlines(city)
    # one stroke per wall, each a little too long
    walls = [put(x, 76.6 - y) for x, y in body]
    curve = []
    for a, b in zip(walls, walls[1:]):
        if a[0] != b[0] and a[1] != b[1]:
            curve = curve or [a]
            curve.append(b)
            continue
        if curve:
            chalk(curve, 11, ink, wobble=2.2, bite=1.3)
            curve = []
        d = math.hypot(b[0] - a[0], b[1] - a[1])
        if d < 1:
            continue
        ux, uy, o = (b[0] - a[0]) / d, (b[1] - a[1]) / d, rnd.uniform(2, 6)
        chalk([(a[0] - ux * o, a[1] - uy * o), (b[0] + ux * o, b[1] + uy * o)], 9, ink, wobble=1.6, bite=1.3)
    if curve:
        chalk(curve, 11, ink, wobble=2.2, bite=1.3)
    for w in windows:  # scribbled in
        (x0, y0), (x1, y1) = put(w[0][0], 76.6 - w[2][1]), put(w[2][0], 76.6 - w[0][1])
        for i in range(5):
            y = y0 + (y1 - y0) * (i + .5) / 5
            chalk([(x0 + rnd.uniform(-2, 2), y + 2), (x1 + rnd.uniform(-2, 2), y - 2)], 3, ink, wobble=.4)
    chalk([put(x - 1, y + 3.6) for x, y in outlines(leaf)[0]], 7, ink, wobble=1.2)
    chalk([put(34, 12), put(39, 9), put(46, 6.6)], 2.4, ink, wobble=1.5)


seal()
here = os.path.dirname(os.path.abspath(__file__))
with tempfile.TemporaryDirectory() as tmp:
    svg = os.path.join(tmp, "oracle.svg")
    with open(svg, "w") as f:
        f.write(f'<svg xmlns="http://www.w3.org/2000/svg" width="{W * 2}" height="{H * 2}" viewBox="0 0 {W} {H}">'
                f'<rect width="{W}" height="{H}" fill="{COAL}"/>{"".join(out)}</svg>')
    subprocess.run(["magick", svg, "-resize", f"{W}x{H}!", "-strip", "-dither", "None", "-colors", "48",
                    f"PNG8:{os.path.join(here, '../ui/brand/oracle.png')}"], check=True)
