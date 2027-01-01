"""Paints the ground of every place: its map without the things that stand on it.

usage: SC=2 ground.py <map kit folder> <shared project folder> <web/ui/land folder> [place ...]

The files are numbered in the order of the game, so no file name gives a place away.
"""
import os, sys, tempfile
from PIL import Image
import numpy as np
import towns
from curves import grade

names = [p[0] for p in towns.places()]
for name in sys.argv[4:] or names:
    place = towns.ROADS.get(name)
    kit = towns.roads.sheet(place, towns.LANDS)[1] if place else towns.raise_town(name)
    ends = (place["a"], place["b"]) if place else (name,)
    kit.O, kit.eyep, kit.glows = [], None, []
    kit.L = [line for line in kit.L if not (line[0] in ("ink", "dot") and line[1])]
    with tempfile.TemporaryDirectory() as folder:
        kit.render(f"{folder}/ground", rim=0.0)
        picture = np.array(Image.open(f"{folder}/ground.png").convert("RGB"))
    soft = min(towns.SOFT.get(t, 1.0) for t in ends)
    wide = 1536 if place else 2304
    picture = Image.fromarray(grade(picture, soft)).resize((wide, round(wide * 2057 / 2304)), Image.LANCZOS)
    picture.save(f"{sys.argv[3]}/{names.index(name) + 1:02}.webp", quality=76 if place else 80, method=5)
    print(name, flush=True)
