"""Cuts and compresses the backdrops of the site from official Steam images (public/decor/SOURCES.md says which).

    python3 scripts/decor.py /folder/with/the/downloads        (needs opencv-python-headless and pillow)

Each scene becomes a back layer and, where something stands in front, a cut-out of it, so they can slide apart.
What the cut-out hid is painted over in the back layer: it only ever shows by a few pixels.
"""
import sys
from pathlib import Path
import cv2
import numpy as np
from PIL import Image

src, out = Path(sys.argv[1]), Path(__file__).resolve().parent.parent / "public/decor"
load = lambda name: cv2.imread(str(src / name))


def save(name, img, widths=(1920, 960), q=82):
    mode = cv2.COLOR_BGRA2RGBA if img.shape[2] == 4 else cv2.COLOR_BGR2RGB
    pic = Image.fromarray(cv2.cvtColor(img, mode))
    for w in widths:
        im = pic if w == pic.width else pic.resize((w, round(pic.height * w / pic.width)), Image.LANCZOS)
        im.save(out / f"{name}-{w}.webp", quality=q, alpha_quality=80, method=6)


def polys(shape, shapes):
    m = np.zeros(shape[:2], np.uint8)
    for p in shapes:
        cv2.fillPoly(m, [np.array(p)], 255)
    return m


def cut(img, shapes, grow=7, shrink=9):
    """The rough outlines above, tightened on the real edges."""
    m = polys(img.shape, shapes)
    k = lambda n: cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (2 * n + 1, 2 * n + 1))
    gc = np.full(m.shape, cv2.GC_BGD, np.uint8)
    gc[cv2.dilate(m, k(grow)) > 0] = cv2.GC_PR_BGD
    gc[m > 0] = cv2.GC_PR_FGD
    gc[cv2.erode(m, k(shrink), borderValue=255) > 0] = cv2.GC_FGD
    cv2.grabCut(img, gc, None, np.zeros((1, 65)), np.zeros((1, 65)), 4, cv2.GC_INIT_WITH_MASK)
    a = np.where((gc == 1) | (gc == 3), 255, 0).astype(np.uint8)
    a = cv2.morphologyEx(a, cv2.MORPH_OPEN, k(1))
    return cv2.GaussianBlur(a, (0, 0), 0.9)


def fill(img, a):
    hole = cv2.dilate((a > 8).astype(np.uint8), np.ones((9, 9)))
    small = cv2.resize(img, None, fx=0.25, fy=0.25, interpolation=cv2.INTER_AREA)
    hs = cv2.dilate(cv2.resize(hole, small.shape[1::-1], interpolation=cv2.INTER_NEAREST), np.ones((3, 3)))
    big = cv2.resize(cv2.inpaint(small, hs, 5, cv2.INPAINT_TELEA), img.shape[1::-1], interpolation=cv2.INTER_CUBIC)
    soft = cv2.GaussianBlur(hole.astype(np.float32), (0, 0), 2)[..., None]
    return (img * (1 - soft) + big * soft).astype(np.uint8)


def layers(name, img, a):
    save(f"{name}-back", fill(img, a))
    save(f"{name}-front", np.dstack([img, a]))


# Top floor: the big window over the city, and the one standing at it
im = load("ss0.jpg")
a = cut(im, [[(437, 521), (485, 520), (505, 470), (540, 430), (600, 395), (683, 372), (676, 408), (757, 414), (715, 470), (706, 500), (735, 520), (750, 580), (735, 605), (765, 622), (803, 632), (795, 650), (765, 642), (755, 665), (752, 690), (750, 750), (800, 800), (853, 868), (828, 900), (822, 925), (808, 925), (810, 990), (775, 965), (768, 1079), (636, 1079), (640, 935), (568, 1048), (545, 1000), (545, 920), (505, 962), (503, 915), (465, 910), (540, 812), (500, 760), (470, 690), (460, 600), (478, 545)]])
g, r = im[..., 1].astype(int), im[..., 2].astype(int)
seen_through = ((g > 72) & (g * 5 > r * 6)).astype(np.uint8) * 255  # lit floor between the coat, the umbrella and the legs
seen_through = cv2.morphologyEx(seen_through, cv2.MORPH_OPEN, np.ones((3, 3), np.uint8))
layers("window", im, np.minimum(a, cv2.GaussianBlur(255 - cv2.dilate(seen_through, np.ones((3, 3), np.uint8)), (0, 0), 0.9)))
# The room by the fire, behind the last door: the bench stands in front
room = np.clip((im[0:1054, 1150:1810] / 255.0) ** 0.72 * np.array([0.92, 1.03, 1.05]) * 255, 0, 255).astype(np.uint8)  # its lamps are lit for the visitor
a = cut(room, [[(262, 632), (272, 620), (290, 630), (300, 652), (420, 655), (470, 650), (476, 625), (500, 618), (535, 626), (540, 650), (528, 712), (510, 716), (500, 704), (300, 692), (290, 700), (276, 690)]], grow=5, shrink=6)
save("room-back", fill(room, a), (660,))
save("room-front", np.dstack([room, a]), (660,), 74)

# Street: the alley, and the arch, railings and leaves one looks through
im = load("ss4.jpg")
layers("alley", im, cut(im, [
    [(195, 222), (298, 600), (295, 690), (230, 760), (295, 880), (290, 1079), (0, 1079), (0, 600)],
    [(0, 0), (370, 0), (300, 90), (180, 150), (90, 300), (40, 480), (0, 640)],
    [(1580, 0), (1919, 0), (1919, 520), (1890, 380), (1800, 200), (1700, 80)],
    [(312, 1079), (312, 1000), (380, 960), (400, 990), (470, 985), (470, 900), (560, 858), (600, 890), (650, 905), (690, 940), (695, 985), (780, 1030), (865, 1079)],
    [(1352, 418), (1412, 600), (1385, 665), (1425, 745), (1438, 1079), (1315, 1079), (1308, 745), (1335, 665), (1308, 605)],
    [(1732, 472), (1785, 600), (1760, 635), (1795, 690), (1808, 960), (1800, 1010), (1660, 1079), (1702, 1000), (1698, 690), (1725, 630), (1697, 600)],
    [(1165, 972), (1205, 1079), (1128, 1079)],
    [(1513, 870), (1555, 975), (1540, 1079), (1497, 1079), (1483, 970)],
    [(1665, 828), (1703, 890), (1695, 1060), (1650, 1060), (1642, 890)],
    [(1817, 785), (1848, 850), (1840, 950), (1919, 900), (1919, 800), (1895, 765), (1878, 810), (1885, 910), (1815, 930), (1804, 850)],
], grow=5, shrink=5))

# Under the street: the hall, and the two dark chests in front
im = load("ss3.jpg")
layers("hall", im, cut(im, [
    [(0, 1015), (250, 955), (290, 935), (305, 908), (320, 935), (430, 926), (555, 938), (545, 1079), (0, 1079)],
    [(1919, 1015), (1700, 955), (1662, 935), (1647, 908), (1632, 935), (1510, 926), (1392, 938), (1405, 1079), (1919, 1079)],
]))

# Machine room: the foundry, and the king over it
im = load("ss2.jpg")
a = cut(im, [[(885, 208), (940, 250), (962, 200), (1000, 240), (1025, 180), (1015, 240), (975, 262), (975, 292), (1025, 325), (1022, 345), (1052, 338), (1072, 520), (1078, 640), (1090, 765), (1040, 700), (865, 700), (845, 745), (850, 640), (815, 640), (840, 480), (860, 335), (890, 342), (885, 320), (942, 292), (942, 265)]])
antlers = np.zeros_like(a)
antlers[172:300, 880:1035] = np.clip((62 - cv2.cvtColor(im, cv2.COLOR_BGR2GRAY)[172:300, 880:1035].astype(int)) * 14, 0, 255)
a = np.maximum(a, antlers)
fade = np.clip((730 - np.arange(1080)) / 90, 0, 1)[:, None]
layers("foundry", im, (a * fade).astype(np.uint8))

# Rooftops: the foot of the store artwork, below its title. A hole in the middle tower: `window` (scripts/matter.py) stands
# there, and the page goes in through it.
art = load("herocap_2x.jpg")[548:, :]
roofs = cv2.resize(art, None, fx=2, fy=2, interpolation=cv2.INTER_LANCZOS4)
hole = np.zeros((roofs.shape[0] * 8, roofs.shape[1] * 8), np.uint8)
cv2.circle(hole, (688 * 8, 235 * 8), 23 * 8, 255, -1)
cv2.rectangle(hole, (665 * 8, 235 * 8), (711 * 8, 284 * 8), 255, -1)
save("roofs", np.dstack([roofs, 255 - cv2.resize(hole, roofs.shape[1::-1], interpolation=cv2.INTER_AREA)]), (1496, 748), 70)

# The panorama: the same artwork taken apart, tower by tower, and set up again as a wider city, in three depths.
# Ours: the sky, the placing, the two roof lines and the spire the title hid. The moon and the apple are in the page.
big = cv2.copyMakeBorder(cv2.resize(art, None, fx=2, fy=2, interpolation=cv2.INTER_LANCZOS4), 150, 0, 0, 0, cv2.BORDER_CONSTANT)
big[:154] = big[156:158].mean(0) * 0.8
at = lambda pts: [(x * 2, y * 2 + 150) for x, y in pts]
TOWERS = [
    at([(309, 0), (313, -16), (320, -20), (322, -74), (324, -74), (326, -20), (333, -16), (337, 0), (341, 39), (361, 49), (408, 74), (414, 134), (433, 159), (443, 236), (458, 244), (468, 347), (271, 347), (271, 254), (271, 149), (274, 94), (306, 54)]),
    at([(486, 347), (521, 264), (526, 240), (541, 239), (586, 84), (606, 54), (615, 25), (747, 62), (747, 347)]),
    at([(0, 30), (50, 8), (101, 144), (111, 128), (118, 159), (141, 169), (136, 194), (121, 206), (156, 264), (181, 347), (0, 347)]),
    at([(216, 347), (221, 289), (231, 279), (258, 279), (266, 294), (271, 347)]),
]
masks = [cut(big, [t], grow=4, shrink=5) for t in TOWERS]
masks[0][:150] = cv2.GaussianBlur(polys(big.shape, [TOWERS[0]]), (0, 0), 0.9)[:150]


def city(places, haze=0.0, tone=(98, 104, 42), dark=(760, 1060)):
    """places: (tower, x of its left edge, y of its top, scale, mirrored), on a 1920x1080 sheet, all standing past its foot."""
    sheet = np.zeros((1080, 1920, 4), np.float32)
    for n, x, y, k, flip in places:
        px = np.array(TOWERS[n]); x0, y0 = np.maximum(px.min(0), 0); x1, y1 = px.max(0)
        piece = np.dstack([big, masks[n]])[y0:y1, x0:x1]
        if n == 3:  # the small dark one: only its outline
            piece[..., :3] = np.minimum(piece[..., :3], (34, 32, 22))
        piece = cv2.resize(piece, None, fx=k, fy=k, interpolation=cv2.INTER_AREA if k < 1 else cv2.INTER_CUBIC)
        if flip:
            piece = piece[:, ::-1]
        # its foot goes on down into the dark
        if y + piece.shape[0] < 1080:
            piece = np.vstack([piece, np.repeat(piece[-3:-2], 1080 - y - piece.shape[0], 0)])
        ax, ay = max(x, 0), max(y, 0)
        piece = piece[ay - y:1080 - y, ax - x:1920 - x].astype(np.float32)
        h, w = piece.shape[:2]
        al = piece[..., 3:] / 255
        area = sheet[ay:ay + h, ax:ax + w]
        area[..., :3] = area[..., :3] * (1 - al) + piece[..., :3] * al
        area[..., 3:] = np.maximum(area[..., 3:], piece[..., 3:])
    sheet[..., :3] = sheet[..., :3] * (1 - haze) + np.array(tone, np.float32) * haze
    # the street is lost in the coal of the page
    down = np.clip((np.arange(1080) - dark[0]) / (dark[1] - dark[0]), 0, 1)[:, None, None]
    sheet[..., :3] = sheet[..., :3] * (1 - down) + np.array((13, 11, 7), np.float32) * down
    return np.clip(sheet, 0, 255).astype(np.uint8)


save("city-far", city([(3, 40, 800, 1.5, 0), (0, 185, 660, 0.62, 0), (2, 430, 740, 0.7, 1), (1, 560, 700, 0.6, 0), (3, 800, 690, 1.9, 1), (2, 1120, 700, 0.75, 0), (0, 1000, 640, 0.6, 1), (1, 1290, 690, 0.62, 0), (0, 1560, 600, 0.66, 0), (3, 1760, 700, 1.8, 0)], haze=0.42))
save("city-near", city([(2, -60, 720, 0.95, 0), (3, 250, 900, 1.6, 0), (3, 640, 860, 2.0, 1), (0, 770, 560, 0.86, 0), (3, 1110, 880, 1.7, 0), (3, 1300, 850, 1.9, 1), (1, 1500, 470, 0.98, 0)]))
# The towers that rise in front of it when one goes down; their feet melt into the roofs
edge = city([(3, 380, 420, 2.4, 0), (3, 1010, 430, 2.6, 1), (3, 1410, 400, 2.2, 0), (0, 1180, 270, 0.72, 1), (0, 330, 330, 0.66, 0), (1, -120, 170, 1.12, 1), (2, 1500, 190, 1.25, 1), (0, 620, 60, 1.05, 0)], dark=(620, 1250))
mist = np.clip((np.arange(1080) - 540) / 120, 0, 1)[:, None] * 255.0  # nothing shows between them at the join (line 690)
al = np.maximum(edge[..., 3], mist)
edge[..., :3] = np.where(edge[..., 3:] > 0, edge[..., :3] * (edge[..., 3:] / 255.0) + np.array((58, 58, 26)) * (1 - edge[..., 3:] / 255.0), (58, 58, 26))
edge[..., 3] = al * np.clip((890 - np.arange(1080)) / 170, 0, 1)[:, None]
save("city-edge", edge[:900])
rng = np.random.default_rng(5)
yy, xx = np.mgrid[0:1080, 0:1920].astype(np.float32)
t = np.clip(0.15 + 0.75 * xx / 1920 + 0.25 * yy / 1080, 0, 1)[..., None]
sky = np.array((38, 34, 18)) * (1 - t) + np.array((98, 112, 40)) * t
for pts, k in [([(1010, 0), (1300, 0), (820, 900), (700, 700)], 0.86), ([(1500, 0), (1760, 0), (1850, 800), (1660, 560)], 0.82), ([(300, 0), (640, 0), (420, 620)], 0.84), ([(1920, 180), (1920, 760), (1560, 700)], 1.12)]:
    m = polys(sky.shape, [pts])[..., None] / 255
    sky = sky * (1 - m) + sky * k * m
sky += cv2.GaussianBlur(rng.normal(0, 1, sky.shape[:2]), (0, 0), 0.8)[..., None] * 9
save("city-sky", np.clip(sky, 0, 255).astype(np.uint8), q=60)

# The six neighbours of the facade, in the order of ROOMS (src/content.ts)
old, new = load("library_hero_2x.jpg"), load("hero_new_2x.jpg")
for i, (pic, x0, x1) in enumerate([(old, 40, 640), (new, 1262, 1902), (new, 604, 1240), (new, 1930, 2580), (old, 1945, 2530), (old, 3205, 3830)]):
    save(f"hero-{i}", cv2.resize(pic[:, x0:x1], None, fx=0.8, fy=0.8, interpolation=cv2.INTER_AREA), (480,), 76)
