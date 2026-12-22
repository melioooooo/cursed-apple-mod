"""The small things that move (needs numpy and Pillow; scripts/places.py runs it, or run it alone from site/).
Each sprite is a strip of frames side by side; a second row, when there is one, is the same facing left.
Drawings are text: '.' is see-through, a digit is one of the nine colours. All drawn here."""
import math

import numpy as np

from places import INK, Art, write


def strip(name, frames, mirror=False):
    h, w = len(frames[0]), len(frames[0][0])
    out = np.zeros((h, w * len(frames), 4), np.uint8)
    for i, f in enumerate(frames):
        assert len(f) == h and all(len(row) == w for row in f), f"{name} frame {i}: {[len(r) for r in f]}"
        for y, row in enumerate(f):
            for x, c in enumerate(row):
                if c != ".":
                    out[y, i * w + x] = (*INK[int(c)], 255)
    if mirror:
        left = np.concatenate([out[:, i * w:(i + 1) * w][:, ::-1] for i in range(len(frames))], axis=1)
        out = np.concatenate([out, left])
    write(out, name)


def rim(frame, colour, sides=((0, 1), (0, -1), (1, 0), (-1, 0))):
    """A one pixel edge around a drawing, so it reads against any wall; the frame grows by one column each side and a row on top."""
    g = [list("." + row + ".") for row in ["." * len(frame[0])] + frame]
    out = [row[:] for row in g]
    for y, row in enumerate(g):
        for x, c in enumerate(row):
            if c == "." and any(0 <= y + dy < len(g) and 0 <= x + dx < len(row) and g[y + dy][x + dx] != "." for dy, dx in sides):
                out[y][x] = colour
    return ["".join(r) for r in out]


def levels(a):
    """An Art (negative = see-through) as a text frame."""
    lv = np.clip(np.floor(a.a + 0.0), 0, 8)
    return ["".join("." if a.a[y, x] < 0 else str(int(lv[y, x])) for x in range(a.w)) for y in range(a.h)]


def rgba(a):
    return np.dstack([a.rgb(), np.where(a.a < 0, 0, 255).astype(np.uint8)])


# Sitting, facing us: the eyes are two dots laid on by the page, at (11, 6) and (14, 6).
CAT_BODY = [
    "..........4....4..",
    "..........00..00..",
    "..........040040..",
    ".........00000000.",
    ".........00000000.",
    ".........00000000.",
    ".........00000000.",
    "..........000000..",
    "..........00000...",
    ".........000000...",
    "........00000000..",
    "........00000000..",
    ".......000000000..",
    ".......000000000..",
    ".......000000000..",
    ".......000000000..",
    ".......000400400..",
    "........000000000.",
]


def cat_tail(pixels):
    rows = [list(r) for r in CAT_BODY]
    for x, y in pixels:
        rows[y][x] = "0"
        if rows[y - 1][x] == ".":
            rows[y - 1][x] = "3"  # the moon catches the top of the tail
    return ["".join(r) for r in rows]


def cat():
    curl = [(7, 17), (6, 17), (5, 17), (4, 17), (3, 16), (2, 15), (2, 14), (3, 13)]
    lift = [(7, 17), (6, 16), (5, 15), (4, 15), (3, 14), (2, 13), (2, 12), (2, 11)]
    up = [(7, 16), (6, 15), (5, 14), (5, 13), (4, 12), (4, 11), (4, 10), (5, 9)]
    arch = [  # clicked: back up, fur on end, tail straight
        "..4...............",
        "..0...............",
        ".000..............",
        ".000...4.4.4......",
        "..00..0000000.....",
        "..00.000000000....",
        "..00000000000004.4",
        "...000000000000000",
        "...000000000000000",
        "...00000000000E00E",
        "...000000000000000",
        "...0000.....000000",
        "...000.......0000.",
        "...00.00....00.00.",
        "...00..00...00..00",
        "...00...0...00...0",
        "...00...00..00...0",
        "..000..000.000..00",
    ]
    hiss = [r.replace("E", "8") for r in arch]
    half = [r.replace("E", "7") for r in arch[:3]] + [r.replace("E", "7") for r in arch[3:]]
    def turned(by):
        """Head and ears towards one side, the far ear half folded."""
        rows = cat_tail(curl)
        for y in range(7):
            r = rows[y]
            rows[y] = r[-by:] + "." * -by if by < 0 else "." * by + r[:-by]
        rows[0] = rows[0].replace("4", ".", 1) if by > 0 else rows[0][::-1].replace("4", ".", 1)[::-1]
        return rows

    stand = [  # up on four legs, tail high: hello
        "..................",
        "..00..............",
        "...00.............",
        "...00.............",
        "...00.............",
        "...00.......0...0.",
        "...00.......00.00.",
        "...00.......00000.",
        "...00......000E0E.",
        "...0000000000000..",
        "...00000000000....",
        "...00000000000....",
        "...00000000000....",
        "...00.00...00.00..",
        "...00.00...00.00..",
        "...00.00...00.00..",
        "...00.00...00.00..",
        "..000.000.000.000.",
    ]
    stretch = [  # front low, rump up
        "..................",
        "..................",
        "..0...............",
        "..0...............",
        "...0..............",
        "...00.............",
        "....0.............",
        "...00000..........",
        "..00000000........",
        "..000000000.......",
        "..0000000000.0..0.",
        "..00000000000000..",
        "..000.000000000000",
        "..00....0000000E0E",
        "..00......000000..",
        "..00.......000....",
        "..00.......000000.",
        ".000......0000000.",
    ]
    swipe = [  # sitting side on, one paw out
        "..................",
        "..................",
        "..........0...0...",
        "..........00.00...",
        "..........00000...",
        ".........000E0E...",
        ".........000000...",
        "..........0000..00",
        ".........00000.000",
        "........00000000..",
        "........000000....",
        ".......0000000....",
        "......00000000....",
        "......00000000....",
        ".....000000.00....",
        ".0...000000.00....",
        ".0...000000.00....",
        "..000000000.000...",
    ]
    baked = [hiss, half] + [[r.replace("E", "7") for r in f] for f in (stretch, stand, swipe)]
    hiss, half, stretch, stand, swipe = baked
    frames = [cat_tail(curl), cat_tail(lift), cat_tail(up), hiss, half, turned(-2), turned(2), stretch, stand, swipe]
    # the moon is up and to the right: its light runs along that side
    strip("cat", [rim(f, "4", ((1, 0), (0, -1))) for f in frames], mirror=True)


def pigeon():
    stand = [
        "...............",
        ".........555...",
        "........44480..",
        "........444466.",
        "........444....",
        "..555554444....",
        ".4433334444....",
        "4444444444.....",
        "22..444444.....",
        "......6.6......",
        ".....66.66.....",
    ]
    dip = [
        "...............",
        "...............",
        "...............",
        "..5555.........",
        ".44333455555...",
        "44443344444455.",
        "22.4444444444805",
        "....44444.4444.",
        ".....444.....66",
        "......6.6......",
        ".....66.66.....",
    ]
    dip = [r[:15] for r in dip]
    peck = [
        "...............",
        "...............",
        "...............",
        "55.............",
        "44555..........",
        "2443334555.....",
        ".44443344445...",
        "...44444444444.",
        ".....4444..4480",
        "......6.6...446",
        ".....66.66...6.",
    ]
    step = stand[:9] + [".....6...6.....", "....66...66...."]
    up = [
        "..55...........",
        "..4455.........",
        "...4445........",
        "....4445.555...",
        ".....44444480..",
        "22...444444466.",
        "24444444444....",
        "..44444444.....",
        "....4444.......",
        "...............",
        "...............",
    ]
    mid = [
        "...............",
        "...............",
        "55.............",
        "2555.....555...",
        ".22555..44480..",
        "4422255544444 ".replace(" ", "66"),
        "44444444444....",
        "..44444444.....",
        "....4444.......",
        "...............",
        "...............",
    ]
    down = [
        "...............",
        "...............",
        "...............",
        ".........555...",
        "........44480..",
        "22..55554444466",
        "244444444444...",
        "..44433334.....",
        "....4333.......",
        "...4332........",
        "..433..........",
    ]
    strip("pigeon", [rim(f, "0") for f in (stand, dip, peck, step, up, mid, down)], mirror=True)


def rat():
    run = [
        "..................",
        "...........55.....",
        "..........5445....",
        ".....444444444....",
        "...44444444444844.",
        "..4444444444444445",
        "55.4444444444.....",
        "..555.55...55.....",
    ]
    run2 = run[:6] + ["5..4444444444.....", ".555...55.55......"]
    sit = [
        "...........55.....",
        "..........5445....",
        "..........444844..",
        ".........44444445.",
        "......44444444....",
        "....444444445.....",
        "...4444444444.....",
        "555555555.555.....",
    ]
    sniff = [
        "............55....",
        "...........5445..5",
        "..........44484445",
        ".........4444444..",
        "......44444444....",
        "....444444445.....",
        "...4444444444.....",
        "555555555.555.....",
    ]
    strip("rat", [run, run2, sit, sniff], mirror=True)


def person():
    """Somebody crossing a lit window, seen from the sill up."""
    head = [
        "......0000......",
        ".....000000.....",
        ".....000000.....",
        "....00000000....",
        ".....000000.....",
        ".....000000.....",
        "......0000......",
        ".......00.......",
    ]
    coat = [
        "....00000000....",
        "..000000000000..",
        ".00000000000000.",
    ] + [".00000000000000."] * 5 + ["..000000000000.."] * 6 + ["..000000000000..", "...0000000000..."] + ["...0000000000..."] * 8
    legs = ["...0000..0000..."] * 5
    a = head + coat + legs
    b = ["." * 16] + head + coat + ["....000..000...."] * 4
    strip("person", [a, b[:len(a)]])


def walker():
    """A passer-by in a hat and a long coat, side on."""
    def row(x, n):
        return "." * x + "0" * n + "." * (18 - x - n)

    body = [row(x, n) for x, n in (
        (7, 4), (6, 6), (6, 6), (4, 11),  # hat
        (7, 5), (7, 6), (7, 5), (8, 3), (8, 2),  # face and neck
        (6, 6), (5, 8), (4, 9), (4, 10), (4, 10), (4, 10), (4, 10), (4, 11),  # shoulders, the arm ahead
        (5, 9), (5, 7), (5, 7), (5, 7), (5, 8), (4, 9), (4, 9), (3, 11), (3, 11),  # the coat flares
    )]
    stride = [  # feet apart, then passing
        ["......00.00.......", "......00..00......", ".....00...00......", ".....00....00.....", "....00.....00.....", "....00......00....",
         "...00.......00....", "...00........00...", "..00.........00...", "..00.........00...", "..000........000..", ".................."],
        [".......000........"] * 3 + [".......00........."] * 7 + [".......0000.......", ".................."],
    ]
    other = [["......00.00.......", "......00..00......", "......0....00.....", ".....00....00.....", ".....00.....00....", ".....0......00....",
              "....00.......0....", "....00.......00...", "...00........00...", "...00........00...", "...000.......000..", ".................."],
             [".......000........", ".......0000.......", ".......00.0.......", ".......00.00......", ".......00..00.....", ".......00...0.....",
              ".......00..00.....", ".......00.00......", ".......00.........", ".......00.........", ".......0000.......", ".................."]]
    frames = [rim(body + legs[:11], "4") for legs in (stride[0], stride[1], other[0], other[1])]
    strip("walker", frames, mirror=True)


def wave():
    """The one behind the counter at the door raises an arm."""
    strip("wave", [
        ["..........", "..........", ".......11.", "......11..", ".....11...", "....11....", "...11.....", "..11......", ".11.......", "11........"],
        ["..........", "....11....", "....11....", "....11....", "....11....", "....11....", "...11.....", "..11......", ".11.......", "11........"],
    ])


def moth():
    strip("moth", [["8..8", ".66.", "....", "...."], ["....", "6886", "....", "...."]])


def drip():
    strip("drip", [
        [".....", ".....", "..4..", "..5..", "..8.."],
        [".....", ".....", ".....", "5...5", ".555."],
        [".....", ".....", ".....", ".....", "4.4.4"],
    ])


def puff():
    """Steam: it swells, thins out and is gone."""
    frames = []
    bay = __import__("motifs").bayer(24, 24)
    for i, (r, dens, lift) in enumerate(((3, 1.0, 0), (5, 0.9, 1), (7, 0.7, 3), (9, 0.5, 5), (10, 0.3, 6), (11, 0.14, 7))):
        a = Art(24, 24, 1, -1)
        cy = 17 - lift
        for dx, dy, k in ((0, 0, 1.0), (-0.6, 0.35, 0.7), (0.55, 0.4, 0.65), (0.15, -0.65, 0.7)):
            d = np.hypot(a.x - 12 - dx * r, a.y - cy - dy * r)
            inside = (d < r * k) & (bay < dens)
            a.a[inside] = 3
            a.a[inside & (d < r * k * 0.6) & (i < 4)] = 4
        frames.append(levels(a))
    strip("puff", frames)


def wheel():
    """The valve wheels, a quarter of a spoke further in each frame."""
    frames = []
    for k in range(4):
        a = Art(27, 27, 1, -1)
        a.disc(13, 13, 13, 0); a.disc(13, 13, 12, 6); a.disc(13, 13, 9, 1)
        for j in range(3):
            t = j * math.pi / 3 + 0.3 + k * math.pi / 12
            a.line(13 - 10 * math.cos(t), 13 - 10 * math.sin(t), 13 + 10 * math.cos(t), 13 + 10 * math.sin(t), 6)
        a.disc(13, 13, 3, 7)
        frames.append(levels(a))
    strip("wheel", frames)


def needle():
    """Thirteen positions of a gauge needle, -2.4 to 2.4 radians."""
    frames = []
    for i in range(13):
        t = -2.4 + i * 0.4
        a = Art(15, 15, 1, -1)
        a.line(7, 7, 7 + 6 * math.sin(t), 7 - 6 * math.cos(t), 0)
        frames.append(levels(a))
    strip("needle", frames)


def core():
    """Over the buried apple core (24 x 44): a worm looks out, and a click makes it sprout."""
    W_, H = 24, 44
    blank = lambda: [["."] * W_ for _ in range(H)]

    def put(f, pts, c):
        for x, y in pts:
            f[y][x] = c

    frames = [blank()]  # 0: nothing, the core itself is in the picture
    worm = [(13, 30), (14, 30), (15, 29), (16, 28), (16, 27), (17, 26)]
    for n in (2, 4, 6):  # 1-3: the worm
        f = blank()
        put(f, worm[:n], "5")
        put(f, [(x, y + 1) for x, y in worm[:n]], "4")
        hx, hy = worm[n - 1]
        put(f, [(hx, hy), (hx, hy - 1)], "6")
        frames.append(f)
    # 4-8: a shoot from the stem (the stem of the core ends at (15, 16))
    stem = [(15, 15), (15, 14), (15, 13), (14, 12), (14, 11), (14, 10), (13, 9), (13, 8), (13, 7), (13, 6)]
    for n, leaf in ((2, 0), (4, 1), (6, 2), (8, 2), (10, 3)):
        f = blank()
        put(f, stem[:n], "5")
        hx, hy = stem[n - 1]
        if leaf >= 1:
            put(f, [(hx - 1, hy), (hx + 1, hy - 1)], "7")
        if leaf >= 2:
            put(f, [(15, 11), (16, 10), (17, 10), (16, 11), (12, 13), (11, 12), (10, 12), (11, 13), (13, 13)], "6")
            put(f, [(17, 9), (10, 11), (16, 9), (11, 11)], "7")
        if leaf >= 3:  # and a flower
            put(f, [(12, 4), (13, 3), (14, 4), (12, 5), (14, 5), (13, 6), (11, 4), (15, 4), (13, 2)], "8")
            put(f, [(13, 4), (13, 5)], "6")
        frames.append(f)
    strip("core", [["".join(r) for r in f] for f in frames])


def windows():
    """A neighbour's window, dark then lit, to lay over facade.webp."""
    frames = []
    for on in (False, True):
        s = Art(24, 64, 1, 5.4 if on else 0.6)
        if on:
            s.a += np.linspace(1.2, -0.8, 64)[:, None]
            s.rect(0, 0, 7, 64, 5); s.rect(17, 0, 24, 64, 5)
        s.rect(0, 31, 24, 33, 0); s.rect(11, 0, 13, 64, 0)
        frames.append(s.rgb())
    write(np.concatenate(frames, axis=1), "window")


def main():
    cat(); pigeon(); rat(); person(); moth(); drip(); puff(); wheel(); needle(); core(); windows(); walker(); wave()


if __name__ == "__main__":
    main()
