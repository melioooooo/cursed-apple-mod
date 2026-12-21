# How public/shots/*.webp were cut from the temporary captures (1:1 pixels, no scaling).
# Replace the SRC paths with real captures and re-run: python3 -I scripts/make-crops.py
# A crop is an honest part of a real capture; nothing is redrawn.
from PIL import Image
S = "/tmp/claude-1000/s/639635291501/scratchpad/"
A = S + "shots11/shots/60-mods/fr-open/"
B = S + "shots11/shots/60-mods/fr-folded/"
O = S + "shots11/shots/0-mods/fr-open/"
SRC = {
    "mymods1600": A + "1600x900-mymods.png",
    "home1920": A + "2560x1400-home.png",
    "mymods860": B + "860x480-mymods.png",
    "hero860": B + "860x480-hero.png",
    "hero1200": A + "1200x680-hero.png",
    "share860": B + "860x480-share.png",
    "fps860": S + "shots11-b/shots/60-mods/fr-folded/860x480-fps.png",
    "onboard": O + "1200x680-onboard2.png",
}
# name: (source, (x, y, w, h))   full image when None
CUTS = {
    "hero-app": ("mymods1600", None),
    "hero-app-m": ("mymods1600", (0, 0, 480, 400)),
    "home-loadout": ("home1920", (560, 205, 1010, 200)),
    "home-loadout-m": ("home1920", (560, 205, 400, 200)),
    "mods-list": ("mymods860", (370, 15, 480, 420)),
    "heroes": ("hero860", (100, 30, 250, 420)),
    "fps-slider": ("fps860", (95, 92, 750, 255)),
    "fps-slider-m": ("fps860", (95, 92, 335, 255)),
    "fps-modal": ("onboard", (290, 190, 620, 305)),
    "fps-modal-m": ("onboard", (308, 262, 420, 160)),
    "share-panels": ("share860", (110, 150, 725, 235)),
    "share-panel-m": ("share860", (118, 158, 350, 222)),
    "step-pick": ("hero860", None),
    "step-pick-m": ("hero860", (85, 25, 350, 250)),
    "step-switch": ("mymods860", None),
    "step-switch-m": ("mymods860", (370, 60, 420, 300)),
    "step-play": ("hero1200", None),
    "step-play-m": ("hero1200", (0, 440, 350, 250)),
    "step-first": ("onboard", (230, 138, 740, 416)),
    "step-first-m": ("onboard", (300, 215, 420, 300)),
}
for name, (src, box) in CUTS.items():
    im = Image.open(SRC[src]).convert("RGB")
    if box:
        x, y, w, h = box
        im = im.crop((x, y, x + w, y + h))
    im.save(f"public/shots/{name}.webp", "WEBP", quality=90, method=6)
    print(name, im.size)
