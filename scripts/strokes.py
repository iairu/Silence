#!/usr/bin/env python3
"""Cuts repeating brush strokes out of Ondrej's own art into one picture.

Usage: python3 scripts/strokes.py <folder with the art>
Needs numpy and Pillow. The art itself is not kept in this repository.
Red holds dabs, green wood grain, blue pencil streaks, alpha maze lines.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

SIZE = 256
# File name (its first letters), and the corner points of the strokes in it.
CUTS = [
    ("9c63b86c", (955, 50, 1165, 250)),
    ("image 2026-12-31 20.46.58", (480, 330, 680, 600)),
    ("image 2026-12-31 20.47.15", (1140, 250, 1366, 450)),
    ("95b09867", (20, 20, 132, 200)),
]


def blur(a, radius, wrap=True):
    """Gaussian blur. The edges wrap around, or repeat their last dot."""
    r = radius * 3
    weights = np.exp(-0.5 * (np.arange(-r, r + 1) / radius) ** 2)
    weights /= weights.sum()
    a = np.pad(a, r, mode="wrap" if wrap else "edge")
    for axis in (0, 1):
        a = np.apply_along_axis(np.convolve, axis, a, weights, "valid")
    return a


def tile(a, seed):
    """Hides the seams under a half-shifted copy, along a ragged edge."""
    n = a.shape[0]
    ramp = np.minimum(np.arange(n), np.arange(n)[::-1]) / n
    rough = blur(np.random.default_rng(seed).random((n, n)), 5)
    rough = (rough - rough.mean()) / rough.std() * 0.025
    for axis, away in ((0, ramp[:, None]), (1, ramp[None, :])):
        keep = np.clip((away + rough - 0.09) / 0.02, 0, 1)
        a = a * keep + np.roll(a, n // 2, axis) * (1 - keep)
    return a


def main(folder):
    out = []
    for i, (name, box) in enumerate(CUTS):
        path = next(p for p in sorted(folder.rglob("*")) if p.name.startswith(name))
        grey = Image.open(path).convert("RGB").crop(box).convert("L").resize((SIZE, SIZE), 3)
        a = np.asarray(grey, np.float32) / 255
        # Take the light of the painting away and keep only the strokes.
        a = a - blur(a, 22, wrap=False)
        a = tile(a, i)
        a = 0.5 + (a - a.mean()) / a.std() * 0.2
        out.append((np.clip(a, 0, 1) * 255).astype(np.uint8))
    Image.fromarray(np.dstack(out), "RGBA").save("game/app/assets/strokes.png", optimize=True)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
