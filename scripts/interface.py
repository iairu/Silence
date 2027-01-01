#!/usr/bin/env python3
"""Shrinks the drawn interface kit into the small pictures the page uses.

Usage: python3 -B scripts/interface.py <elements folder of the kit>
"""
import sys
from pathlib import Path
from PIL import Image

# name in web/ui: (folder in the kit, picture, width in pixels)
B, W, G, S = ("buttons-slots-and-controls", "windows-and-boards", "gear", "skill-pictures-and-skill-tree")
E, I = "empty-gear-places", "items"
PICTURES = {
    "window": (W, "window-inventory", 636), "header": (W, "header-small", 400),
    "card": (B, "card-stats", 300), "card-known": (B, "button-hover", 240), "slot": (B, "slot", 128),
    "tab": (B, "tab", 82), "tab-open": (B, "tab-selected", 90),
    "button": (B, "button-small", 140), "button-lit": (B, "button-hover", 168), "close": (B, "button-close", 116),
    "banner": (W, "title-banner", 900), "panel": (W, "tooltip", 280), "plate": (B, "field-gold", 130),
    "big": (B, "button-red", 240), "badge": (B, "badge-key", 54), "track": (B, "bar-frame", 250),
    "health": (B, "bar-health-fill", 231), "energy": (B, "bar-cast-fill", 231), "thumb": (B, "scroll-thumb", 73),
    "on": (B, "toggle-on", 186), "off": (B, "toggle-off", 186),
    "inventory": (B, "tab-bag", 112), "skills": (B, "tab-spells", 112),
    "settings": (B, "tab-runes", 112), "controls": (B, "tab-journal", 112),
    "sword": (G, "gear-sword", 160), "bow": (G, "gear-bow", 160), "tunic": (G, "gear-tunic", 160),
    "amulet": (G, "gear-amulet", 160), "no-tunic": (E, "ghost-tunic", 160), "no-amulet": (E, "ghost-amulet", 160),
    "spin": (S, "skill-blade", 160), "let-go": (S, "skill-arrow", 160), "leap": (S, "skill-claws", 160),
    "shout": (S, "skill-ember", 160), "ward": (S, "skill-crossed", 160), "mend": (I, "healing-herb", 160),
    "chorus": (S, "skill-meteor", 160), "strike": (S, "node-fire", 120), "echo": (S, "node-dream", 120),
    "body": (S, "node-heart", 120), "unknown": (S, "node-empty", 120),
}

kit, out = Path(sys.argv[1]), Path(__file__).parent.parent / "web/ui"
out.mkdir(exist_ok=True)
for name, (folder, picture, wide) in PICTURES.items():
    image = Image.open(kit / folder / f"{picture}.png").convert("RGBA")
    # Frames lose their clear margin, so the page can fit them exactly.
    if folder in (B, W):
        image = image.crop(image.getchannel("A").point(lambda a: 255 * (a > 40)).getbbox())
    image = image.resize((wide, round(image.height * wide / image.width)), Image.LANCZOS)
    image.save(out / f"{name}.webp", quality=86, method=6)
print(sum(f.stat().st_size for f in out.glob("*.webp")) // 1000, "kB")
