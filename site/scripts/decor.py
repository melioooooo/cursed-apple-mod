"""Cuts and compresses the backdrops of the site from official Steam images (public/decor/SOURCES.md says which).

    python3 scripts/decor.py /folder/with/the/downloads        (needs pillow and numpy)

One flat picture per scene, never larger than what Steam gives: what is sharper than 1920 on the page is ours (city.py, matter.py).
"""
import sys
from pathlib import Path
import numpy as np
from PIL import Image

src, out = Path(sys.argv[1]), Path(__file__).resolve().parent.parent / "public/decor"
load = lambda name: Image.open(src / name).convert("RGB")


def save(name, pic, widths, q, webp):
    for w in widths:
        im = pic if w == pic.width else pic.resize((w, round(pic.height * w / pic.width)), Image.LANCZOS)
        im.save(out / f"{name}-{w}.avif", quality=q, speed=2, subsampling="4:2:0")
        if w == webp:
            im.save(out / f"{name}-{w}.webp", quality=80, method=6)
        print(f"{name}-{w}", im.size, (out / f"{name}-{w}.avif").stat().st_size // 1024, "KB")


# The top floor, the street, the hall under it, the machine room
for name, file in (("top", "ss0.jpg"), ("alley", "ss4.jpg"), ("hall", "ss3.jpg"), ("foundry", "ss2.jpg")):
    save(name, load(file), (1920, 1280), 66, 1280)

# The room by the fire, behind the last door: a corner of the top floor, its lamps lit for the visitor
room = np.asarray(load("ss0.jpg").crop((1150, 0, 1810, 1054))) / 255
save("room", Image.fromarray((np.clip(room ** 0.72 * (1.05, 1.03, 0.92), 0, 1) * 255).astype(np.uint8)), (660,), 72, 660)

# The six neighbours of the front, in the order of ROOMS (src/content.ts)
old, new = load("library_hero_2x.jpg"), load("hero_new_2x.jpg")
for i, (pic, x0, x1) in enumerate([(old, 40, 640), (new, 1262, 1902), (new, 604, 1240), (new, 1930, 2580), (old, 1945, 2530), (old, 3205, 3830)]):
    save(f"hero-{i}", pic.crop((x0, 0, x1, pic.height)), (x1 - x0, 320), 60, 320)
