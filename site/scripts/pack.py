"""Shrinks the pictures scripts/stills.mjs wrote, without changing a pixel (needs numpy and Pillow)."""
import os

import numpy as np
from PIL import Image

for path in ("public/scene/wide-still.png", "public/scene/tall-still.png", "brand/app-background/4-night.png"):
    im = Image.open(path).convert("RGB")
    a = np.asarray(im)
    colours, index = np.unique(a.reshape(-1, 3), axis=0, return_inverse=True)
    out = Image.fromarray(index.reshape(a.shape[:2]).astype(np.uint8), "P")
    out.putpalette(colours.astype(np.uint8).tobytes())
    assert (np.asarray(out.convert("RGB")) == a).all(), path
    if path.startswith("public"):
        im.save(path[:-3] + "webp", lossless=True, quality=100, method=6)
        os.remove(path)
        path = path[:-3] + "webp"
    else:
        out.save(path, optimize=True)
    print(path, len(colours), "colours", os.path.getsize(path), "bytes")
