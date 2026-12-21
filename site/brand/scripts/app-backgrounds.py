"""Three calm backgrounds for the desktop app, plus mockups behind a real capture.
   python3 brand/scripts/app-backgrounds.py <mockup-out-dir>
Every file is small and tiles, so RAM stays low (a 2560x1400 RGBA image would cost ~14 MB decoded)."""
import random, sys, os
import numpy as np
from PIL import Image, ImageDraw

HERE = os.path.join(os.path.dirname(__file__), "..")
OUT = os.path.join(HERE, "app-background")
COAL = (16, 14, 14)
BRASS = (201, 164, 92)
os.makedirs(OUT, exist_ok=True)

# 1. Toits: a skyline along the bottom edge, one step lighter than coal, a few brass windows.
def skyline(w=1280, h=240, seed=7):
    rnd = random.Random(seed)
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    body, edge = (24, 21, 19, 255), (34, 30, 27, 255)
    x = 0
    towers = []
    while x < w:
        tw = rnd.choice([40, 48, 56, 64, 72, 88])
        tw = min(tw, w - x)
        th = rnd.randint(50, 200)
        towers.append((x, tw, th))
        x += tw + rnd.choice([0, 0, 4, 8])
    for x, tw, th in towers:
        top = h - th
        d.rectangle([x, top, x + tw - 1, h], fill=body)
        d.line([x, top, x + tw - 1, top], fill=edge)
        if th > 110 and tw >= 48 and rnd.random() < 0.6:  # setback, like the symbol's towers
            sw = tw // 2; sx = x + (tw - sw) // 2; sh = rnd.randint(12, 26)
            d.rectangle([sx, top - sh, sx + sw - 1, top], fill=body)
            d.line([sx, top - sh, sx + sw - 1, top - sh], fill=edge)
            if rnd.random() < 0.4:
                ax = sx + sw // 2; d.line([ax, top - sh - 18, ax, top - sh], fill=edge, width=2)
        for wy in range(top + 14, h - 10, 18):  # windows: mostly dark, rarely lit
            for wx in range(x + 8, x + tw - 12, 14):
                r = rnd.random()
                if r < 0.025:
                    d.rectangle([wx, wy, wx + 5, wy + 7], fill=BRASS + (60,))
                elif r < 0.2:
                    d.rectangle([wx, wy, wx + 5, wy + 7], fill=(29, 25, 23, 255))
    return im

# 2. Grain: coal with a fine warm grain. Opaque, tiles seamlessly (pure per-pixel noise).
def grain(n=256, seed=3):
    rng = np.random.default_rng(seed)
    noise = rng.normal(0, 1.6, (n, n))
    noise += 0.6 * np.repeat(np.repeat(rng.normal(0, 1, (n // 4, n // 4)), 4, 0), 4, 1)  # a little clumping
    base = np.array(COAL, dtype=float)
    px = np.clip(base[None, None, :] + noise[..., None] * np.array([1.0, 0.92, 0.85]), 0, 255)
    return Image.fromarray(px.astype(np.uint8), "RGB")

# 3. Plan: a street plan in hairlines, wide blocks and a few narrow streets. Tiles on 512.
def plan(n=512, seed=11):
    rnd = random.Random(seed)
    im = Image.new("RGB", (n, n), COAL)
    d = ImageDraw.Draw(im)
    minor, major = (23, 20, 19), (30, 26, 24)
    for v in range(0, n, 64):  # avenues every 64 px, both ways
        d.line([v, 0, v, n], fill=major); d.line([0, v, n, v], fill=major)
    for _ in range(26):  # streets inside some blocks, never crossing the tile edge
        bx, by = rnd.randrange(0, n, 64), rnd.randrange(0, n, 64)
        if rnd.random() < 0.5:
            x = bx + rnd.choice([21, 32, 43]); d.line([x, by, x, by + 64], fill=minor)
        else:
            y = by + rnd.choice([21, 32, 43]); d.line([bx, y, bx + 64, y], fill=minor)
    return im

sky = skyline(); sky.save(os.path.join(OUT, "1-toits-skyline.png"), optimize=True)
g = grain(); g.save(os.path.join(OUT, "2-grain-tile.png"), optimize=True)
p = plan(); p.save(os.path.join(OUT, "3-plan-tile.png"), optimize=True)

def full(option, W, H):
    """The background as the app would draw it, at W x H."""
    if option == 1:
        bg = Image.new("RGBA", (W, H), COAL + (255,))
        # Slint: @linear-gradient(180deg, coal 55%, #151211 100%)
        grad = np.linspace(0, 1, H); grad = np.clip((grad - 0.55) / 0.45, 0, 1)
        arr = np.array(bg).astype(float)
        arr[..., :3] += grad[:, None, None] * (np.array([21, 18, 17]) - np.array(COAL))
        bg = Image.fromarray(arr.astype(np.uint8), "RGBA")
        for x in range(0, W, sky.width):
            bg.alpha_composite(sky, (x, H - sky.height))
        return bg.convert("RGB")
    tile = g if option == 2 else p
    bg = Image.new("RGB", (W, H))
    for y in range(0, H, tile.height):
        for x in range(0, W, tile.width):
            bg.paste(tile, (x, y))
    return bg

if len(sys.argv) > 1:  # full-size previews go next to the mockups, not in the repo
    for o, name in [(1, "1-toits"), (2, "2-grain"), (3, "3-plan")]:
        full(o, 2560, 1400).save(os.path.join(sys.argv[1], f"app-bg-{o}-full-2560.png"), optimize=True)

# Mockups: replace the capture's coal pixels by the background (keeps panels, text, controls).
if len(sys.argv) > 1:
    cap = Image.open(os.path.join(HERE, "..", "public", "shots", "hero-app.webp")).convert("RGB")
    a = np.array(cap).astype(int)
    mask = (np.abs(a - np.array([17, 14, 15])).sum(-1) <= 4) | (np.abs(a - np.array([17, 15, 13])).sum(-1) <= 4)
    for o in (1, 2, 3):
        bg = np.array(full(o, cap.width, cap.height)).astype(int)
        outp = a.copy(); outp[mask] = bg[mask]
        Image.fromarray(outp.astype(np.uint8)).save(os.path.join(sys.argv[1], f"app-bg-{o}.png"))
print("done")
