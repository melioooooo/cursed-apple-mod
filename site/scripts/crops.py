"""Cuts public/shots/ out of app captures: AVIF at the width a 2x screen needs and at half of it, WebP for old browsers.
   python3 scripts/crops.py <folder holding fr-hero.png, en-hero.png, ...>        (needs pillow)
The captures are the debug build's own snapshots (CURSED_SNAPSHOT, see tools/shots.sh) at SLINT_SCALE_FACTOR=2, in a virtual screen
(kwin_wayland --virtual), on a fake game, never a real install, inside a sandbox without internet:
   hero    1120x680, sidebar open, My mods             mods, mods-m  1180x680 and 860x700, folded, Abrams picked (click at 150,100)
   store, store-m  1180x800 and 860x720                 home, fps  860x620, folded (fps: a click on the lean level, 535,181)
The player's mods come from `fake-store.py --library`, each with its picture at the fake's /l/<n>.png, Brass Goggles and Paper Umbrella
both skins of Abrams; the Store and all pictures from `fake-store.py` (made-up mods, our own tiles); gameinfo.gi from tests/fixtures.
For home ONLY, one missing file and one conflict (Thin Crosshair and Clear Timers share a file): elsewhere they would show on My mods.
home-m and fps-m were taken in narrower windows, 520x900 and 400x1000 (the app stops at 860: a throwaway binary had that minimum lowered).
The game's FONTS were there, its portraits were not; neither ever goes in this repo."""
import sys

from PIL import Image

CROPS = {  # name: (capture, box, widths)
    "hero": ("hero", (0, 0, 2240, 1360), (2240, 1120)),
    "hero-m": ("hero", (1030, 150, 2200, 884), (1170, 585)),
    "mods": ("pick", (180, 24, 2360, 1320), (2180, 1090)),
    "mods-m": ("pickm", (740, 150, 1660, 1110), (920, 460)),
    "store": ("store", (186, 66, 2292, 1372), (2106, 1053)),
    "store-m": ("storem", (370, 484, 1290, 1296), (920, 460)),
    "home": ("home", (200, 20, 1700, 1040), (1500, 750)),
    "fps": ("fps", (190, 10, 1720, 1186), (1530, 765)),
}
for lang in ("en", "fr"):
    for name, (capture, box, widths) in CROPS.items():
        if len(sys.argv) > 2 and name not in sys.argv[2:]:
            continue
        im = Image.open(f"{sys.argv[1]}/{lang}-{capture}.png").convert("RGB").crop(box)
        for w in widths:
            pic = im if w == im.width else im.resize((w, round(im.height * w / im.width)), Image.LANCZOS)
            pic.save(f"public/shots/{name}-{lang}-{w}.avif", quality=60, speed=2, subsampling="4:4:4")
        pic.save(f"public/shots/{name}-{lang}-{w}.webp", quality=82, method=6)
        print(name, lang, im.size)
