"""The brushes shared by matter.py and city.py. Everything is drawn in the units of its sheet (a scene is 1920 x 1080), at any
sharpness and for any part of it: the same sheet at K = 2, or one corner of it at K = 16, is the same painting seen closer."""
import os
os.environ.setdefault("OPENBLAS_NUM_THREADS", "4")
from pathlib import Path
import cv2
import numpy as np
from PIL import Image

cv2.setNumThreads(4)
decor = Path(__file__).resolve().parent.parent / "public/decor"
rgb = lambda s: np.array([int(s[i:i + 2], 16) for i in (0, 2, 4)], np.float32) / 255
step = lambda a, b, x: np.clip((x - a) / (b - a), 0, 1) ** 2 * (3 - 2 * np.clip((x - a) / (b - a), 0, 1))
mix = lambda a, b, t: a * (1 - t[..., None]) + b * t[..., None]


class Sheet:
    """w, h: the whole painting. part: (x, y, w, h) of it that is really painted, with K pixels to a unit. wrap: its top meets its foot."""

    def __init__(self, w, h, K=1.0, part=None, seed=11, wrap=False):
        self.w, self.h, self.K, self.wrap = w, h, K, wrap
        self.part = part or (0, 0, w, h)
        self.W, self.H = round(self.part[2] * K), round(self.part[3] * K)
        self.x = (np.arange(self.W, dtype=np.float32) + 0.5) / K + self.part[0]
        self.y = (np.arange(self.H, dtype=np.float32) + 0.5) / K + self.part[1]
        self.rng = np.random.default_rng(seed)

    def grid(self):
        return np.broadcast_to(self.x, (self.H, self.W)), np.broadcast_to(self.y[:, None], (self.H, self.W))

    def full(self, v=0.0):
        return np.full((self.H, self.W), v, np.float32)

    def noise(self, size, octaves=4, sx=1.0, sy=1.0):
        """Clouds between -1 and 1; `size` of the largest ones, stretched by sx, sy."""
        def weights(at, step, n, wrap):
            t = at / step + 1; i = np.floor(t).astype(int); f = t - i
            w = np.zeros((len(at), n), np.float32); rows = np.arange(len(at))
            for k, v in ((-1, ((-0.5 * f + 1) * f - 0.5) * f), (0, (1.5 * f - 2.5) * f * f + 1), (1, ((-1.5 * f + 2) * f + 0.5) * f), (2, (0.5 * f - 0.5) * f * f)):
                np.add.at(w, (rows, (i + k) % n if wrap else np.clip(i + k, 0, n - 1)), v)
            return w
        out, k = self.full(), 1.0
        for _ in range(octaves):
            nx, ny, dy = int(self.w / size / sx) + 4, int(self.h / size / sy) + 4, size * sy
            if self.wrap:
                ny = max(2, round(self.h / dy)); dy = self.h / ny
            g = self.rng.normal(0, 1, (ny, nx)).astype(np.float32)
            if size * min(sx, sy) * self.K > 0.7:  # finer than a pixel: only its dice are thrown
                out += k * (weights(self.y, dy, ny, self.wrap) @ (g @ weights(self.x, size * sx, nx, False).T))
            size, k = size / 2, k / 2
        return np.clip(out / 2, -1, 1)

    def soft(self, a, s):
        s *= self.K
        if s < 6:
            return cv2.GaussianBlur(a, (0, 0), s)
        n = int(s // 3)  # a wide blur is the same on a small copy
        small = cv2.resize(a, (max(4, self.W // n), max(4, self.H // n)), interpolation=cv2.INTER_AREA)
        return cv2.resize(cv2.GaussianBlur(small, (0, 0), s / n), (self.W, self.H), interpolation=cv2.INTER_CUBIC)

    def brush(self, img, r):
        """Kuwahara: each point takes the calmest of its four corners. Flat strokes, sharp edges."""
        r = max(1, round(r * self.K)); n = r + 1
        out = best = None
        for at in ((0, 0), (r, 0), (0, r), (r, r)):
            m = cv2.blur(img, (n, n), anchor=at)
            v = (cv2.blur(img * img, (n, n), anchor=at) - m * m).sum(-1)
            if best is None:
                out, best = m, v
            else:
                on = v < best
                out[on] = m[on]; best[on] = v[on]
        return out

    def light(self, h, albedo, sun=(0.42, -0.75, 0.6), key=1.15, fill=0.42, cool=(0.72, 0.92, 1.0), warm=(1.0, 0.93, 0.8), ao=0.05, r=5):
        """Heights lit by the moon, up on the right in every painting, then brushed twice: broad strokes, and fine ones for what is close."""
        h, albedo = h.astype(np.float32), albedo.astype(np.float32)
        dx = cv2.Sobel(h, cv2.CV_32F, 1, 0, scale=self.K / 8); dy = cv2.Sobel(h, cv2.CV_32F, 0, 1, scale=self.K / 8)
        s = np.array(sun, np.float32) / np.linalg.norm(sun)
        lit = np.clip((-dx * s[0] - dy * s[1] + s[2]) / np.sqrt(dx * dx + dy * dy + 1), 0, 1)
        shut = np.clip(1 - ao * np.maximum(self.soft(h, 9) - h, 0) - ao * 0.6 * np.maximum(self.soft(h, 28) - h, 0), 0.12, 1)
        img = np.empty((*h.shape, 3), np.float32)
        for i in range(3):
            img[..., i] = np.clip(albedo[..., i] * (lit * key * warm[i] + fill * cool[i]) * shut, 0, 1)
        broad = self.brush(img, r)
        return broad if self.K < 1.5 else broad * 0.55 + self.brush(img, r * 0.3) * 0.45

    def tooth(self, img, k=0.05):
        """The dry brush: what one only sees from close."""
        return img * (1 + (self.noise(14, 3, 2.2, 0.7) * 0.7 + self.noise(3.2, 2, 1.6, 0.8) * 0.5) * k)[..., None]


def chips(s, h, k=1.0, size=1.0):
    """Knocks and hairlines, `size` times as large: nobody sees them, everybody sees when they are missing."""
    crack = 1 - step(0.0, 0.035, np.abs(s.noise(170 * size, 4, 1.3, 1)))
    return h - step(0.42, 0.7, s.noise(13 * size, 3)) * 1.6 * k - crack * step(0.1, 0.5, s.noise(240 * size, 2)) * 2.2 * k + s.noise(5 * size, 2) * 0.35 * k


def stones(s, course, long, gap, deep, inside, rows=0):
    """Courses of cut stone inside (x0, y0, x1, y1): height, and one tone per stone. rows: that many equal courses, for a tile."""
    height, tone = s.full(), s.full()
    px, py, pw, ph = s.part
    x0, y0, x1, y1 = inside
    wob = s.noise(course * 0.7, 3) * gap * 0.8
    y = y0
    while y < y1 - 0.5:
        ch = (y1 - y0) / rows if rows else course * s.rng.uniform(0.9, 1.1); x = x0 - s.rng.uniform(0, long[0])
        while x < x1:
            bw, tilt, up, t = s.rng.uniform(*long), s.rng.uniform(-1, 1, 2).tolist(), s.rng.uniform(-0.5, 0.9), s.rng.uniform(-1, 1)
            i0, i1 = np.searchsorted(s.y, (y, min(y + ch, y1))); j0, j1 = np.searchsorted(s.x, (max(x, x0), min(x + bw, x1)))
            if i1 > i0 and j1 > j0:
                gx, gy = np.meshgrid(s.x[j0:j1] - np.float32(x), s.y[i0:i1] - np.float32(y))
                d = np.minimum(np.minimum(gx, bw - gx), np.minimum(gy, ch - gy)) + wob[i0:i1, j0:j1]
                face = (gx / bw - 0.5) * tilt[0] * deep * 1.7 + (gy / ch - 0.5) * tilt[1] * deep * 1.2
                height[i0:i1, j0:j1] = step(gap * 0.2, gap * 1.6, d) * deep + face * step(gap, gap * 4, d) + up * deep * 0.3
                tone[i0:i1, j0:j1] = t
            x += bw
        y += ch
    return height, tone


def strips(paint, w, h, K, part=None, seed=11, n=4, margin=56, **more):
    """A big painting in n bands, each with a margin that is thrown away: the same picture, a quarter of the memory."""
    px, py, pw, ph = part or (0, 0, w, h)
    cuts = [round(ph * i / n * K) for i in range(n + 1)]
    img, a = np.empty((cuts[-1], round(pw * K), 3), np.float32), np.empty((cuts[-1], round(pw * K)), np.float32)
    for c0, c1 in zip(cuts, cuts[1:]):
        m0 = min(c0, round(margin * K)); m1 = min(cuts[-1] - c1, round(margin * K))
        band = Sheet(w, h, K, (px, py + (c0 - m0) / K, pw, (c1 + m1 - c0 + m0) / K), seed, **more)
        i, al = paint(band)
        img[c0:c1] = i[m0:m0 + c1 - c0]; a[c0:c1] = al[m0:m0 + c1 - c0]
    return img, a


def melt(a, K, soft):
    """What a part painted closer is multiplied by: gone at its border, whole `soft` units further in."""
    y, x = (np.mgrid[0:a.shape[0], 0:a.shape[1]].astype(np.float32) + 0.5) / K
    return step(0, soft, np.minimum(np.minimum(x, a.shape[1] / K - x), np.minimum(y, a.shape[0] / K - y)))


def save(name, img, a=None, widths=(1920,), q=58, qa=70, webp=None):
    """AVIF at each width; `webp`: the one width also written for browsers that have no AVIF."""
    pic = np.clip(img, 0, 1) * 255 + 0.5
    if a is not None:
        pic = np.dstack([pic, np.clip(a, 0, 1) * 255 + 0.5])
    pic = Image.fromarray(np.clip(pic, 0, 255).astype(np.uint8))
    for w in sorted(widths, reverse=True):
        im = pic if w == pic.width else pic.resize((w, round(pic.height * w / pic.width)), Image.LANCZOS)
        out = decor / f"{name}-{w}.avif"
        im.save(out, quality=q, alpha_quality=qa, speed=4, max_threads=4)
        print(f"{name}-{w}", im.size, out.stat().st_size // 1024, "KB", flush=True)
        if w == webp:
            im.save(out.with_suffix(".webp"), quality=74, alpha_quality=80, method=6)
