"""Cuts public/shots/*.webp out of app captures.
   python3 scripts/crops.py <folder holding en-open/ en-folded/ fr-open/ fr-folded/>
The captures come from the repo's own tool, tools/shots.sh, on a fake game (never a real install):
   --side open   --size 1600x900 --view mymods,store
   --side folded --size 860x620  --view mymods,home,store,fps   at SLINT_SCALE_FACTOR=2
Changed in a throwaway copy of that tool: mods from `fake-store.py --library`, the Store and the pictures
from `fake-store.py` (made-up mods, our own tiles), a valid gameinfo.gi, one missing file and one conflict
for Home, a click on the "lean" FPS level. SHOTS_ASSETS pointed at a copy of the game's FONTS only:
no hero portraits, and neither the fonts nor that copy ever go in this repo."""
import sys

from PIL import Image

CROPS = {  # name: (side, capture, box, width in the page's file)
    "mods": ("open", "1600x900-mymods", (0, 0, 1600, 880), 1600),
    "mods-m": ("folded", "860x620-mymods", (736, 130, 1656, 890), 920),
    "home": ("folded", "860x620-homerich", (222, 30, 1662, 1030), 1080),
    "home-m": ("folded", "860x620-homerich", (222, 250, 1262, 1030), 1040),
    "store": ("open", "1600x900-store", (246, 34, 1566, 718), 1320),
    "store-m": ("folded", "860x620-store", (376, 372, 1282, 1152), 906),
    "fps": ("folded", "860x620-fpslean", (190, 30, 1676, 1059), 1260),
    "fps-m": ("folded", "860x620-fpslean", (222, 580, 1162, 1066), 940),
}
for lang in ("en", "fr"):
    for name, (side, capture, box, width) in CROPS.items():
        im = Image.open(f"{sys.argv[1]}/{lang}-{side}/{capture}.png").convert("RGB").crop(box)
        if im.width != width:
            im = im.resize((width, round(im.height * width / im.width)), Image.LANCZOS)
        im.save(f"public/shots/{name}-{lang}.webp", "WEBP", quality=72 if name.startswith("store") else 78, method=6)
        print(name, lang, im.size)
