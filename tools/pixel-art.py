"""Makes ui/pixel/*.png from the website's own drawings (branch feat/site-hero).
   python3 tools/pixel-art.py <checkout with site/>      needs pillow and numpy"""
import sys
from pathlib import Path

site = Path(sys.argv[1]) / "site"
sys.path.insert(0, str(site / "scripts"))
import motifs as M  # noqa: E402
from PIL import Image  # noqa: E402

out = Path(__file__).parent.parent / "ui" / "pixel"
out.mkdir(exist_ok=True)


def save(im, name):
    im.convert("RGB").quantize(64, dither=Image.Dither.NONE).save(out / f"{name}.png", optimize=True)


# The picture of a mod that has none, by type. Colours: Kinds in ui/theme.slint.
for seed, (kind, fn, colour) in enumerate([
    ("skin", M.coat, "#f29a2e"), ("audio", M.radio, "#7bd84a"), ("ui", M.crosshair, "#c43ad8"), ("qol", M.clock, "#60cde3"),
    ("model", M.hat, "#ff6f91"), ("map", M.streets, "#8f9bff"), ("other", M.lantern, "#cdbb98"),
]):
    t = M.tile(fn, colour, seed)
    save(t.resize((t.width // 4, t.height // 4), Image.NEAREST), kind)

# The six windows of the facade: dark when nothing is installed, lit at the first launch.
rooms = Image.open(site / "public/scene/rooms.webp").convert("RGB")
save(rooms.crop((0, 0, 336, 84)), "rooms-dark")
save(rooms.crop((0, 84, 336, 168)), "rooms-lit")
