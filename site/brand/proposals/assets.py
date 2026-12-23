# App backgrounds for the three proposals, plus recoloured app captures for the boards.
#   python3 site/brand/proposals/assets.py
# Writes proposals/N/app-background*.png and N/app-mockup.webp (the capture recoloured, for the board).
import random
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw

here = Path(__file__).parent
hexrgb = lambda h: np.array([int(h[i:i + 2], 16) for i in (1, 3, 5)], float)

# 1 Chantier: 256x256 opaque tile, coal with a fine grain and a stencil-sheet registration cross every 128 px.
rng = np.random.default_rng(7)
base = hexrgb("#121110")
t = np.tile(base, (256, 256, 1)) + rng.normal(0, 2.2, (256, 256, 1))
img = Image.fromarray(np.clip(t, 0, 255).astype("uint8"))
d = ImageDraw.Draw(img)
for cx, cy in ((64, 64), (192, 192)):
    d.line((cx - 5, cy, cx + 5, cy), fill=(54, 50, 44)); d.line((cx, cy - 5, cx, cy + 5), fill=(54, 50, 44))
img.save(here / "1/app-background.png", optimize=True)

# 2 Enseigne: 1280x220 transparent skyline strip for the foot of the window (night gradient is done in Slint).
random.seed(3)
W, H = 1280, 220
img = Image.new("RGBA", (W, H), (0, 0, 0, 0)); d = ImageDraw.Draw(img)
x = 0
while x < W:
    w = random.randint(40, 110); h = random.randint(50, 200); w = min(w, W - x)
    d.rectangle((x, H - h, x + w - 1, H), fill=(22, 28, 40, 255))
    if random.random() < 0.35 and w > 50:  # a rooftop step, the symbol's own move
        d.rectangle((x + w // 3, H - h - 18, x + w // 3 + 14, H - h), fill=(22, 28, 40, 255))
    for wy in range(H - h + 14, H - 10, 22):
        for wx in range(x + 10, x + w - 14, 20):
            if random.random() < 0.07:
                d.rectangle((wx, wy, wx + 6, wy + 6), fill=(255, 107, 61, 150) if random.random() < 0.6 else (243, 236, 224, 90))
    x += w + random.randint(0, 6)
img.save(here / "2/app-background-skyline.png", optimize=True)

# 3 Pomme: no file; a Slint gradient (see README). A 256x256 preview of it for the board.
# Recoloured captures: blue action -> the proposal's action colour; neutrals nudged toward the proposal's ground.
src = np.asarray(Image.open(here / "../../public/shots/hero-app.webp").convert("RGB")).astype(float)
blue = hexrgb("#4d9de0")
lum = lambda a: a @ np.array([0.2126, 0.7152, 0.0722])
mx, mn = src.max(-1), src.min(-1)
sat = (mx - mn) / np.maximum(mx, 1)
r, g, b = src[..., 0], src[..., 1], src[..., 2]
is_blue = (b > r + 40) & (b > g + 5) & (sat > 0.35) & (g > r)
neutral = sat < 0.22
for n, accent, tint in ((1, "#ffc82e", (0, 0, 0)), (2, "#ff6b3d", (-4, 2, 12)), (3, "#ef4a3f", (6, -1, -1))):
    out = src.copy()
    k = (lum(src) / lum(blue[None]))[..., None]
    out[is_blue] = np.clip(hexrgb(accent) * k[is_blue], 0, 255)
    dark = (1 - lum(src) / 255)[..., None] ** 2
    out = np.where(neutral[..., None], out + np.array(tint) * dark, out)
    Image.fromarray(np.clip(out, 0, 255).astype("uint8")).save(here / f"{n}/app-mockup.webp", quality=88)
print("assets written")
