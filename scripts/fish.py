"""Small square pictures of what one fishes with, and of what comes out of the water.

python3 scripts/fish.py <concept-art/fishing> web/ui/fish
"""
import sys
from pathlib import Path

from PIL import Image

source, to = map(Path, sys.argv[1:])
to.mkdir(exist_ok=True)
GEAR = ["rod", "hand-net", "long-pole", "fish-basket", "bait-tin"]
for f in [*(source / "fish").glob("*.png"), *(source / "finds").glob("*.png"), *(source / "gear" / f"{g}.png" for g in GEAR)]:
    img = Image.open(f).convert("RGBA")
    img = img.crop(img.getbbox())
    if f.stem == "long-pole":
        # Across the square, or one would see only a thin line.
        img = img.rotate(-42, Image.Resampling.BICUBIC, expand=True)
    img.thumbnail((152, 152), Image.Resampling.LANCZOS)
    out = Image.new("RGBA", (160, 160))
    out.paste(img, ((160 - img.width) // 2, (160 - img.height) // 2))
    out.save(to / f"{f.stem}.webp", quality=82, method=6)
