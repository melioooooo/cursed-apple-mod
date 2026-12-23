"""Cuts public/shots/*.webp out of app captures.
   python3 scripts/crops.py <folder holding en-open/ en-folded/ fr-open/ fr-folded/> [names]
The captures come from the repo's own tool, tools/shots.sh, on a fake game (never a real install):
   --side open   --size 1600x900 --view mymods,store
   --side folded --size 860x620  --view home,store,fps   and 860x700 --view mymods, at SLINT_SCALE_FACTOR=2
   the phone crops (-m) come from narrower windows still, so their text stays readable at 342 css px:
   824x700 mymods, 520x900 home, 400x1000 fps. The app stops at 860 px; the throwaway binary had that minimum lowered.
Changed in a throwaway copy of that tool: mods from `fake-store.py --library`, each with its picture at the
fake's /l/<n>.png; the Store and the pictures from `fake-store.py` (made-up mods, our own tiles), the gameinfo.gi
of tests/fixtures. For Home ONLY, one missing file and one conflict (Thin Crosshair and Clear Timers sharing a
file): elsewhere they would show on My mods. A click on the "lean" FPS level, in logical px: 535,181 at 860x620;
230,278 at 400x1000 (230,297 in French), where the points overlap and only that spot is lean's.
SHOTS_ASSETS pointed at a copy of the game's FONTS only:
no hero portraits, and neither the fonts nor that copy ever go in this repo."""
import sys

from PIL import Image

CROPS = {  # name: (side, capture, box, width in the page's file)
    "mods": ("open", "1600x900-mymods", (0, 0, 1600, 880), 1600),
    "mods-t": ("folded", "860x700-mymods", (170, 14, 1720, 1290), 1240),
    "mods-m": ("folded", "824x700-mymods", (782, 492, 1530, 1290), 748),
    "home": ("folded", "860x620-homerich", (222, 30, 1662, 1030), 1080),
    "home-m": ("folded", "520x900-homerich", (226, 440, 952, 1424), 726),
    "store": ("open", "1600x900-store", (246, 34, 1566, 718), 1320),
    "store-m": ("folded", "860x620-store", (376, 372, 1282, 1152), 906),
    "fps": ("folded", "860x620-fpslean", (190, 30, 1676, 1059), 1260),
    "fps-m": ("folded", "400x1000-fpslean", (270, 870, 723, 1505), 453),
}
for lang in ("en", "fr"):
    for name, (side, capture, box, width) in CROPS.items():
        if len(sys.argv) > 2 and name not in sys.argv[2:]:
            continue
        if name == "fps-m" and lang == "fr":  # one more line of French above the panel
            box = (box[0], box[1] + 38, box[2], box[3] + 38)
        im = Image.open(f"{sys.argv[1]}/{lang}-{side}/{capture}.png").convert("RGB").crop(box)
        if im.width != width:
            im = im.resize((width, round(im.height * width / im.width)), Image.LANCZOS)
        im.save(f"public/shots/{name}-{lang}.webp", "WEBP", quality=72, method=6)
        print(name, lang, im.size)
