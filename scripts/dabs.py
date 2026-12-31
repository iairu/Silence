#!/usr/bin/env python3
"""Cuts single brush strokes, with their real ragged ends, out of Ondrej's paintings.

Usage: python3 scripts/dabs.py <folder with the art>
Makes game/app/assets/dabs.png: 16 strokes, two in each row, all lying on their
side. Red is where the paint is, green the streaks the bristles left in it.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

from strokes import blur

W, H = 256, 64
LOGS, STAIRS, ROSE, RAIL = "cc365906", "fa976fe2", "e9f71843", "9c63b86c"
CRIB, SHELF, STREET, LEAF = "2a051d2c", "0efdd719", "image 2026-12-31 20.47.15", "71d2cb04"
# Painting, where the stroke starts and ends in it, and how wide to cut.
CUTS = [
    (LOGS, (255, 338), (470, 243), 50),
    (LOGS, (272, 368), (470, 298), 46),
    (ROSE, (228, 305), (385, 160), 66),
    (ROSE, (190, 330), (290, 190), 60),
    (STAIRS, (745, 295), (916, 301), 26),
    (STAIRS, (725, 379), (960, 382), 26),
    (STAIRS, (765, 327), (925, 330), 26),
    (RAIL, (827, 232), (827, 376), 34),
    (RAIL, (674, 240), (678, 420), 26),
    (CRIB, (392, 212), (402, 350), 22),
    (CRIB, (96, 200), (252, 252), 26),
    (CRIB, (302, 240), (313, 350), 20),
    (SHELF, (198, 256), (226, 415), 24),
    (SHELF, (383, 240), (378, 415), 32),
    (LEAF, (372, 450), (396, 325), 44),
    (STREET, (1080, 204), (1150, 158), 14),
]


def cut(image, start, end, wide):
    """A turned rectangle around the stroke, lying on its side."""
    start, end = np.array(start, float), np.array(end, float)
    along = end - start
    across = np.array([-along[1], along[0]]) / np.hypot(*along) * wide
    u, v = np.meshgrid((np.arange(W) + 0.5) / W, (np.arange(H) + 0.5) / H - 0.5)
    at = start + u[..., None] * along + v[..., None] * across
    x, y = at[..., 0], at[..., 1]
    x0, y0 = np.floor(x).astype(int), np.floor(y).astype(int)
    fx, fy = x - x0, y - y0
    return (image[y0, x0] * (1 - fx) * (1 - fy) + image[y0, x0 + 1] * fx * (1 - fy)
            + image[y0 + 1, x0] * (1 - fx) * fy + image[y0 + 1, x0 + 1] * fx * fy)


def smooth(low, high, a):
    t = np.clip((a - low) / (high - low), 0, 1)
    return t * t * (3 - 2 * t)


def main(folder):
    sheet = np.zeros((8 * H, 2 * W, 3), np.uint8)
    rng = np.random.default_rng(7)
    for i, (name, start, end, wide) in enumerate(CUTS):
        path = next(p for p in sorted(folder.rglob("*")) if p.name.startswith(name))
        rgb = np.asarray(Image.open(path).convert("RGB"), float) / 255
        # Paint is what is brighter and warmer than what lies beside it.
        grey = rgb @ np.array([0.6, 0.6, -0.2])
        a = cut(grey, start, end, wide)
        behind = np.percentile(np.r_[a[:6].ravel(), a[-6:].ravel()], 35)
        a = (a - behind) / max(np.percentile(a, 92) - behind, 0.02)
        # Every row of bristles runs dry at its own length.
        rows = np.convolve(rng.random(H + 8), np.ones(4) / 4, "valid")[:H, None]
        u = (np.arange(W)[None, :] + 0.5) / W
        v = np.abs((np.arange(H)[:, None] + 0.5) / H - 0.5) * 2
        ends = smooth(0, 0.05, u - 0.10 * rows) * smooth(0, 0.10, 1 - u - 0.28 * rows)
        paint = smooth(0.25, 0.55, a) * ends * smooth(0, 0.12, 1 - v)
        streaks = np.clip(0.5 + (a - blur(a, 6, wrap=False)[:H, :W]) * 0.9 + (a - 0.8) * 0.25, 0, 1)
        y, x = i // 2 * H, i % 2 * W
        sheet[y:y + H, x:x + W, 0] = paint * 255
        sheet[y:y + H, x:x + W, 1] = streaks * 255
    Image.fromarray(sheet).save("game/app/assets/dabs.png", optimize=True)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
