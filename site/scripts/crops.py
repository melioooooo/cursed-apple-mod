"""Cuts public/shots/*.webp out of app captures, 1:1 pixels.
   python3 scripts/crops.py <folder holding en-open/ en-folded/ fr-open/ fr-folded/>
The captures come from the repo's own tool, on a fake game with made-up mods (never a real install):
   tools/shots.sh <dir> --size 1600x900,1200x680 --side open   --mods 12 --view mymods,fps
   tools/shots.sh <dir> --size 860x480,910x512   --side folded --mods 12 --view home,mymods
For the site its fixture got readable mod names, three mods switched off, a valid gameinfo.gi,
and a click on the "lean" FPS level (CURSED_INPUT="2:c:798,238"). Never publish Store captures:
they show other people's pictures."""
import sys

from PIL import Image

CROPS = {  # name: (side, capture, box)
    "mods": ("open", "1600x900-mymods", (0, 0, 1600, 880)),
    "mods-m": ("folded", "860x480-mymods", (366, 14, 830, 444)),
    "home": ("folded", "910x512-home", (84, 0, 890, 484)),
    "home-m": ("folded", "860x480-home", (104, 14, 700, 434)),
    "fps": ("open", "1200x680-fps", (236, 0, 1176, 590)),
    "fps-m": ("open", "1200x680-fps", (264, 338, 804, 590)),
}
for lang in ("en", "fr"):
    for name, (side, capture, box) in CROPS.items():
        im = Image.open(f"{sys.argv[1]}/{lang}-{side}/{capture}.png").convert("RGB").crop(box)
        im.save(f"public/shots/{name}-{lang}.webp", "WEBP", quality=88, method=6)
        print(name, lang, im.size)
