"""Copies the painting of each place for its loading screen, and cuts its sky out of it.

usage: screens.py <map kit folder> <shared project folder> <web folder>

Writes ui/places/, the skies in ui/land/ and places-list.js, all numbered in the
order of the game. A loading screen needs the painting, the parchment drawing it
starts as, and the order of the brush strokes. Several roads may share them.
"""
import json, os, sys
from PIL import Image
import towns

SHARED, WEB = sys.argv[2:4]
FROM = f"{SHARED}/ui/location-screens"
GIVEN = json.load(open(f"{FROM}/locations.json"))
# Where a painting shows only sky: left, right and lower edge, as shares of it.
OPEN = dict(
    evenlands=(0.0, 0.48, 0.36), greenmantle=(0.0, 0.48, 0.36), broadwater=(0.0, 0.48, 0.36), halden=(0.0, 0.48, 0.36), hushwood=(0.50, 0.73, 0.24),
    owlsmother=(0.50, 0.73, 0.24), veyra=(0.50, 0.73, 0.24), palewood=(0.0, 0.34, 0.27), saltglass=(0.0, 0.34, 0.27), thread=(0.0, 0.34, 0.27),
    thrum=(0.60, 0.80, 0.50), seam=(0.0, 1.0, 0.36), terraces=(0.0, 0.45, 0.24), patchwork=(0.0, 0.45, 0.24), windthrow=(0.45, 1.0, 0.36),
)
OPEN["tired-hills"] = OPEN["windthrow"]
TOWN = dict(
    noonstead=(0.0, 0.48, 0.36), cupfall=(0.0, 1.0, 0.28), highbrook=(0.0, 0.38, 0.22), highcrown=(0.0, 0.30, 0.38), honeyfold=(0.2, 0.75, 0.12),
    larkspire=(0.0, 0.22, 0.40), lowbrook=(0.3, 0.8, 0.22), mendwell=(0.0, 1.0, 0.18), mirrim=(0.0, 0.5, 0.36), oldthanks=(0.0, 1.0, 0.12),
    plumb=(0.0, 1.0, 0.30), quayle=(0.0, 1.0, 0.26), rootover=(0.0, 0.2, 0.40), sevenbridge=(0.0, 0.45, 0.28), sift=(0.0, 0.25, 0.30),
)
# Lands with a painting of their own. Their plain roads show it, and where a land has none, its overgrown ones.
OWN = dict(evenlands="passable", patchwork="passable", thread="passable", owlsmother="overgrown", saltglass="overgrown")
OWN["tired-hills"] = "overgrown"
# Towns painted from indoors or under trees take the sky of their land.
LAND = dict(ashmere="greenmantle", eavesdeep="road-owlsmother-overgrown", goldmere="terraces", kingsrest="hushwood", marrowby="palewood", merrin="greenmantle",
            ochrelle="road-saltglass-overgrown", tangle="thrum", tenley="hushwood", twain="seam")


def sky(picture, part, to):
    w, h = picture.size
    left, right, low = part
    cut = picture.crop((int(left * w), 0, int(right * w), int(low * h)))
    cut.resize((768, 330), Image.LANCZOS).save(to, quality=82)


names = {p["id"]: p["name"] for p in GIVEN["places"]}
roads = {frozenset((r["a"], r["b"])): r for r in GIVEN["roads"]}
os.makedirs(f"{WEB}/ui/places", exist_ok=True)
numbers, rows = {}, []


def keep(file, kind, wide, quality):
    """The number of this picture, which is stored the first time it is asked for."""
    if file not in numbers:
        numbers[file] = f"{kind}{sum(k[0] == kind for k in numbers.values()) + 1:02}"
        picture = Image.open(f"{FROM}/{file}").convert("RGB")
        picture.resize((wide, wide * 9 // 16), Image.LANCZOS).save(f"{WEB}/ui/places/{numbers[file]}.webp", quality=quality)
    return numbers[file]


for i, (name, _) in enumerate(towns.places()):
    road = towns.ROADS.get(name)
    road = road and roads[frozenset((road["a"], road["b"]))]
    painting = road["painting"] if road else name
    art = GIVEN["paintings"][painting]
    picture = Image.open(f"{FROM}/{art['file']}").convert("RGB")
    look = ("overgrown" if road["look"] == "passable" and road["overgrown"] else road["look"]) if road else None
    if road:
        part = OPEN[road["land"]]
        if OWN.get(road["land"]) == look:
            art = GIVEN["paintings"][road["land"]]
    elif name in TOWN:
        part = TOWN[name]
    else:
        picture, part = Image.open(f"{FROM}/{GIVEN['paintings'][LAND[name]]['file']}").convert("RGB"), OPEN[LAND[name].split("-")[1 if LAND[name].startswith("road") else 0]]
    sky(picture, part, f"{WEB}/ui/land/{i + 1:02}-sky.webp")
    rows.append([name, road["name"] if road else names[name], keep(art["file"], "p", 1600, 78), keep(art["concept"], "c", 1440, 66), keep(art["strokes"], "s", 1024, 72), art["focus"],
                 *(art[k].split(",")[1] for k in ("tiny", "tinyColour"))] + ([look] if road else []))
with open(f"{WEB}/places-list.js", "w") as f:
    f.write("// Written by scripts/screens.py. Each place in the order of the game: its key, its name,\n// its painting, drawing and brush strokes in ui/places, and the part of it to keep on narrow screens,\n// then tiny copies of the drawing and the painting for the first moment. Roads also say what they look like.\n")
    f.write("export const LIST = [\n" + "".join("  " + json.dumps(r, ensure_ascii=False) + ",\n" for r in rows) + "];\n")
