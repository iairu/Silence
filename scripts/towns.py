"""Turns Ondrej's town maps into places in the game.

usage: towns.py <map kit folder> <shared project folder> <game/core/data folder>

Writes, packed with zlib, towns.json.z (what stands where, in the map's own
colours) and towns.bin.z (three grids per town: how high the ground is, how far the nearest water is and how far a
cliff). The map decides everything here; change the map, not the output.

Ten units of the 1440 by 900 sheet are one metre. The sheet is drawn squeezed to
0.70 from north to south; that is undone. Places count in metres from the middle.
"""
import importlib, json, math, multiprocessing, os, random, sys, zlib
import cv2, numpy as np

KIT, SHARED, OUT = sys.argv[1:4]
GIVEN = f"{SHARED}/concept-art/town-maps"
sys.path[:0] = [KIT, os.path.dirname(os.path.abspath(__file__))]
import mapkit, roads  # noqa: E401, E402
from houses import Houses  # noqa: E402
from crafts import Crafts
from curves import grade  # noqa: E402

OBJECTS = json.load(open(f"{GIVEN}/for-the-game/map-objects.json"))["towns"]
PALETTES = json.load(open(f"{GIVEN}/for-the-game/town-palettes.json"))
TOLD = json.load(open(f"{GIVEN}/town-maps.json"))["towns"]
TOLD = TOLD if isinstance(TOLD, dict) else {t["id"]: t for t in TOLD}
FOLK = json.load(open(f"{SHARED}/game-design/people/people.json"))["towns"]
ROADS = {f"{r['a']}-{r['b']}": r for r in json.load(open(f"{SHARED}/game-design/roads/roads.json"))["roads"]}
# What waits on the dangerous roads. On every other road there is nobody to fight.
# Where Ondrej has put trees, bushes and ridges on the placing page. Whole lists, for the places that were changed.
PLACED = json.load(open(f"{SHARED}/browser-game/layout.json"))
# Places whose ridges were moved as well. All others keep their own.
RAISED = ["noonstead"]
LEAVING = json.load(open(f"{SHARED}/game-design/leaving/leaving.json"))
DANGER = {k: d for k, r in ROADS.items() for d in LEAVING["dangerousRoads"] if d["road"] == r["name"]}
# Monsters the game does not have yet are stood in for by the nearest ones it has.
FOES = {"boar": "Boar", "listener": "Listener", "nodder": "Nodder", "notekeeper": "Notekeeper", "flourling": "Flourling", "giftbearer": "Giftbearer",
        "cartbees": "Cart", "gleaners": "Crow", "evens": "Even", "pretenders": "Even", "later": "Spitter", "shimmer": "Flourling",
        "say-again": "Crow", "long-shadow": "Mauler", "there-there": "Nodder"}
LEADERS = {"Old Tusk": "Boar", "The Proof": "Notekeeper", "The Deep Ear": "Listener", "The Bucket": "Listener", "The Choir": "Nodder", "Long Drop": "Crow",
           "The Rolling One": "Boar", "Seven at Noon": "Flourling", "The Wrong Way": "Nodder", "The Waver": "Spitter", "High Noon": "Mauler", "The Footman": "Mauler",
           "Who Said That": "Listener", "The Crack": "Boar", "The Drum Major": "Mauler", "The Last Milestone": "Mauler", "The Swallow": "Listener", "The Keel": "Mauler"}
LANDS = {t: o["land"] for t, o in OBJECTS.items()}
# Dark forests take Ondrej's curves more softly, as their maps do.
SOFT = dict.fromkeys("tenley lowbrook tangle ochrelle highcrown eavesdeep".split(), 0.6)
GROW = 1.24  # the painter draws houses this much larger than listed
# Ankle-deep from one bank to the other.
FORDS = {"lowbrook": (1300, 350), "tenley": (195, 600)}
COLS, ROWS = 145, 130  # one grid point per metre, edge to edge
START = "noonstead"

# Where quests need room, in metres. `quests.py` writes them.
try:
    QUESTS = json.load(open(f"{OUT}/quests.json"))
except FileNotFoundError:
    QUESTS = []
SPOTS = {}
for quest in QUESTS:
    SPOTS.setdefault(quest["place"], []).extend([*(s for s in quest["spots"] if "near" not in s), *(dict(x=c[1], y=c[2]) for c in quest["cast"]), *(dict(x=f[1], y=f[2]) for f in quest["foes"] if not quest.get("side"))])

# What only one town has: people, prey and prizes, and things no map shows.
OWN = {
    "noonstead": dict(
        camp=(400, 715), healers=[(765, 505), (1180, 500)], chests=[(190, 200), (1260, 690)],
        foes=[("Boar", 530, 712), ("Listener", 935, 145), ("Boar", 1110, 250), ("Crow", 1290, 185),
              ("Crow", 1300, 196), ("Nodder", 735, 75)],
        props=[("Rock", 775, 60, 1.1), ("Scarecrow", 860, 110, 0.35), ("Scarecrow", 1000, 90, 0.35),
               ("Scarecrow", 1035, 160, 0.35)],
    )
}


def plan(x, y):
    return (x - 720) / 10, (y - 450) / 7


def spot(p):
    return dict(x=round(float(p[0]), 2), y=round(float(p[1]), 2))


def smooth(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


def raise_town(name):
    for m in "abcd":
        module = importlib.import_module("towns_" + m)
        if hasattr(module, name):
            return getattr(module, name)()
    raise SystemExit(f"no map draws {name}")


def blended(a, b):
    """The colours of a road lie between those of its two towns."""
    half = lambda p, q: "#%02x%02x%02x" % tuple((int(p[i : i + 2], 16) + int(q[i : i + 2], 16)) // 2 for i in (1, 3, 5))
    return dict(ground=[half(p, q) for p, q in zip(a["ground"], b["ground"])],
                shadowTimesLight=[(p + q) / 2 for p, q in zip(a["shadowTimesLight"], b["shadowTimesLight"])])


def far(closed):
    """Metres to the nearest closed point, negative inside."""
    flat = cv2.resize(closed.astype(np.uint8), (1440, 1286), interpolation=cv2.INTER_NEAREST)
    out, inn = (cv2.distanceTransform(m, cv2.DIST_L2, 5) / 10 for m in (1 - flat, flat))
    return cv2.resize((np.minimum(out, 99) - inn).astype(np.float32), (1440, 900))


class Place(Houses, Crafts):
    def __init__(self, name, hops):
        self.name, self.hops = name, hops
        self.rng = random.Random(name)
        self.road = ROADS.get(name)
        ends = (self.road["a"], self.road["b"]) if self.road else (name,)
        self.soft = min(SOFT.get(t, 1.0) for t in ends)
        if self.road:
            self.kit = roads.sheet(self.road, LANDS)[1]
            self.given = self.kit.objects
            self.look = blended(*(PALETTES[t] for t in ends))
        else:
            self.kit, self.given, self.look = raise_town(name), OBJECTS[name]["objects"], PALETTES[name]
        self.paints, self.paint_of = [], {}
        self.homes, self.greens = [], mapkit.Town.PL
        self.things, self.trees, self.rounds, self.boxes, self.bridges, self.grow = [], [], [], [], [], []
        self.ground()
        for o in self.given:
            build = getattr(self, "do_" + o["what"], None)
            if build:
                build(o)
        if self.name in PLACED:
            self.place(PLACED[self.name]["trees"])
        self.plants()

    # ---- colours -------------------------------------------------------------
    def graded(self, rgb):
        c = (np.clip(np.asarray(rgb, float), 0, 1) * 255).round().astype(np.uint8)[None, None]
        return "%02x%02x%02x" % tuple(int(v) for v in grade(c, self.soft)[0, 0])

    def paint(self, kind, colour):
        """The same gradient the map's painter used, seen through Ondrej's curves."""
        key = (kind, str(colour))
        if key not in self.paint_of:
            if kind == "crown":
                a, b, c = (mapkit.hexc(h) for h in mapkit.Town.PL[colour])
                mix = [a, (a + b) / 2, b, (b + c) / 2, c]
            else:
                mix = [mapkit.shade(mapkit.col(colour), t) for t in (0.14, 0.36, 0.56, 0.74, 0.96)]
            self.paint_of[key] = len(self.paints)
            self.paints.append([kind, [self.graded(c) for c in mix]])
        return self.paint_of[key]

    def field(self, name, ramp):
        if name not in self.paint_of:
            self.paint_of[name] = len(self.paints)
            self.paints.append(["field", [c.lstrip("#") for c in ramp]])
        return self.paint_of[name]

    # ---- the ground ----------------------------------------------------------
    def ridges(self, busy):
        """Ridges about as high as a chest, away from roads, water and houses."""
        busy = busy.astype(np.uint8)
        for o in self.given:
            if "x" in o and "y" in o and o["what"] != "tree":
                wide = max(float(o.get(k) or 0) for k in ("L", "r", "rx", "w", "l")) * 0.75 + 14
                cv2.ellipse(busy, (int(o["x"]), int(o["y"])), (int(wide), int(wide * 0.75)), 0, 0, 360, 1, -1)
            elif "a" in o and isinstance(o["a"], (list, tuple)) and len(o["a"]) == 2 and isinstance(o.get("b"), (list, tuple)):
                cv2.line(busy, *(tuple(int(v) for v in o[k]) for k in "ab"), 1, 40)
        away = cv2.distanceTransform(1 - busy, cv2.DIST_L2, 5)
        if self.name in RAISED:
            # A ridge over a ridge is a double ridge, and one below zero is a hole.
            steps = np.zeros((900, 1440), np.float32)
            for r in PLACED[self.name]["ridges"]:
                one = np.zeros((900, 1440), np.uint8)
                cv2.fillPoly(one, [np.int32([[x * 10 + 720, y * 7 + 450] for x, y in r["q"]])], 1)
                steps += one * r["h"]
            return steps * smooth((away - 8) / 22)
        noise = np.random.default_rng(sum(map(ord, self.name)) * 7919).normal(size=(900, 1440)).astype(np.float32)
        soft = cv2.GaussianBlur(noise, (0, 0), 52)
        soft = (soft - soft.mean()) / soft.std()
        # An edge is as good as sheer. Here and there a second one rises behind the first.
        edge = lambda at: smooth((soft - at) / 0.05)
        steps = edge(0.1) + 0.9 * edge(0.62) + 0.9 * smooth((-0.45 - soft) / 0.05) + 0.8 * smooth((-1.05 - soft) / 0.05)
        return 1.25 * steps * smooth((away - 8) / 22)

    def ground(self):
        kit = self.kit
        y, x = np.mgrid[0:900, 0:1440].astype(float)
        high = np.zeros((900, 1440))
        small = lambda m: cv2.resize(m.astype(np.uint8), (1440, 900), interpolation=cv2.INTER_AREA) > 0
        wet, road = small(kit.wet), small(kit.rdm)
        self.wet = wet
        steep = np.zeros((900, 1440), bool)
        for o in self.given:
            if o["what"] == "cliff":
                # The painted face hangs below its edge: the land behind lies higher.
                q = np.array(mapkit.smooth(o["Q"]))
                drop = o["drop"] if isinstance(o["drop"], list) else [o["drop"]] * 2
                along = np.argsort(q[:, 0])
                xs = np.arange(1440)
                top = np.interp(xs, q[along, 0], q[along, 1])
                face = np.interp(np.interp(xs, q[along, 0], np.linspace(0, 1, len(q))), np.linspace(0, 1, len(drop)), drop)
                side = smooth(np.minimum(xs - q[:, 0].min() + 90, q[:, 0].max() + 90 - xs) / 90)
                up = np.clip((top + face - y) / np.maximum(face, 1), 0, 1)
                high += up * face / 8 * side * 0.85
                steep |= (up > 0.08) & (up < 0.96) & (face > 24) & (side > 0.5)
            elif o["what"] == "mound":
                rx, hh = o["rx"], o["hh"]
                d = ((x - o["x"]) / (rx * 0.95)) ** 2 + ((y - o["y"] + hh * 0.35) / (hh * 0.85)) ** 2
                high = np.maximum(high, hh / 11 * np.sqrt(np.clip(1 - d, 0, 1)))
            elif o["what"] == "dune":
                q = np.array(mapkit.smooth(o["Q"]))
                crest = np.interp(np.arange(1440), q[:, 0], q[:, 1])
                part = np.clip((np.arange(1440) - q[0, 0]) / (q[-1, 0] - q[0, 0]), 0, 1)
                off = y - crest
                shape = np.where(off > 0, 1 - off / o["hh"] / 1.3, 1 + off / (o["hh"] * 2.4))
                high += smooth(shape) * np.sin(np.pi * part) ** 0.6 * o["hh"] / 15
            elif o["what"] == "island":
                rx = o["rx"]
                d = np.hypot((x - o["x"]) / rx, (y - o["y"]) / (o.get("ry") or rx * 0.7))
                high = np.maximum(high, o["hh"] / 8 * smooth((1.05 - d) * rx / 14))
                steep |= (d > 1.0) & (d < 1.0 + 12 / rx)
        ways = road.copy()
        for o in self.given:
            if o["what"] == "stairs":
                band = np.zeros((900, 1440), np.uint8)
                cv2.line(band, *(tuple(int(v) for v in o[k]) for k in "ab"), 1, int(o["w"] + 8))
                ways |= band > 0
        high = high + self.ridges(wet | road | steep)
        deep = cv2.GaussianBlur(wet.astype(np.float32), (0, 0), 5)
        high = high - 0.75 * deep
        over = np.zeros((900, 1440), np.uint8)
        for o in self.given:
            if o["what"] in ("bridge", "jetty"):
                # A few steps of bank at both ends belong to the bridge.
                a, b = np.array(o["a"], float), np.array(o["b"], float)
                u = (b - a) / max(1, np.hypot(*(b - a))) * 22
                cv2.line(over, *(tuple(int(v) for v in p) for p in (a - u, b + u)), 1, int(max(o["w"], 24)))
        closed = (wet | (steep & ~ways)) & ~(over > 0)
        # Nobody is ever cut off, but on Ondrej's word no road may lead through deep water.
        for o in self.given:
            if o["what"] == "road" and (o.get("to") or o["pal"] == "road"):
                band = np.zeros((900, 1440), np.uint8)
                cv2.polylines(band, [np.int32(mapkit.smooth(o["Q"]))], False, 1, 20)
                if o.get("to") and (closed & (band > 0)).any():
                    if (wet & (band > 0) & ~(over > 0)).sum() > 40:
                        print("a road goes through water:", self.name, o["to"], int((wet & (band > 0) & ~(over > 0)).sum()))
                    closed &= ~((band > 0) & ~wet)
        px, py = np.linspace(0, 1439, COLS).astype(int), np.linspace(0, 899, ROWS).astype(int)
        water, cliff = far(closed & wet), far(closed & ~wet)
        if self.name in FORDS:
            ford = np.zeros((900, 1440), np.float32)
            cv2.circle(ford, FORDS[self.name], 110, 1, -1)
            water = np.maximum(water, -0.8 - 7 * (1 - cv2.GaussianBlur(ford, (0, 0), 12)))
        self.free = np.minimum(water, cliff)
        self.high = cv2.GaussianBlur(high.astype(np.float32), (0, 0), 6)
        pick = lambda a: a[np.ix_(py, px)]
        self.grids = [
            np.clip((pick(self.high) + 5) * 10, 0, 255).round().astype(np.uint8),
            *(np.clip(pick(np.clip(a, -6, 6)) * 20 + 128, 0, 255).round().astype(np.uint8) for a in (water, cliff)),
        ]

    def rise(self, x, y):
        return float(self.high[int(np.clip(y, 0, 899)), int(np.clip(x, 0, 1439))])

    # ---- building blocks -----------------------------------------------------
    def thing(self, x, y, parts, level=None, lift=0.0, flat=False):
        """Parts stand around (x, y). `level` gives their zero instead of the
        ground, `lift` how high their middle hangs. Flat things lie on the map."""
        at = spot(plan(x, y))
        self.things.append(dict(at=at, level=level, lift=round(lift, 1), flat=flat, parts=[v for p in parts for v in p]))

    @staticmethod
    def part(shape, paint, at, size, yaw=0.0, pitch=0.0, roll=0.0):
        """`at` is east, up, south in metres."""
        # Few strokes are enough for something thin.
        if shape == "slab" and sorted(size)[1] < 0.45:
            shape = "stick"
        return [SHAPES.index(shape), paint, *(round(float(v), 2) for v in (*at, *size, yaw, pitch, roll))]

    def turned(self, parts, degrees):
        a = math.radians(degrees)
        c, s = math.cos(a), math.sin(a)
        for p in parts:
            p[2], p[4] = round(p[2] * c - p[4] * s, 2), round(p[2] * s + p[4] * c, 2)
            p[8] = round(p[8] - a, 2)
        return parts

    def solid(self, x, y, r, h):
        self.rounds.append([*(round(v, 2) for v in plan(x, y)), round(r, 2), round(h, 1)])

    # ---- houses stand in houses.py; these are the odd ones -----------------------
    def do_sunk(self, o):
        self.do_house(dict(x=o["x"], y=o["y"] + 4, L=o["w"], Wd=o["w"] * 0.72, h=0, r=o["w"] * 0.5, ang=o["ang"],
                           wall="cream", roof=o["c"]))

    def do_stilt(self, o):
        w, d, z = o["L"] * GROW / 10 * 1.15, o["Wd"] * GROW / 10 * 1.2, o["z"] / 10
        wood, pale = self.paint("thing", "#6b4a34"), self.paint("thing", "#a87f54")
        legs = [self.part("slab", wood, (a * w, z / 2 - 0.4, b * d), (0.3, z + 0.8, 0.3)) for a in (-0.45, 0, 0.45) for b in (-0.45, 0.45)]
        legs.append(self.part("slab", pale, (0, z - 0.12, 0), (w * 1.1, 0.24, d * 1.12)))
        legs += [self.part("slab", pale, (w * 0.6 + e, z / 2, d * 0.3), (0.1, z, 0.1)) for e in (0, 0.55)]
        legs += [self.part("slab", pale, (w * 0.6 + 0.27, z * t, d * 0.3), (0.6, 0.08, 0.1)) for t in (0.2, 0.4, 0.6, 0.8)]
        self.do_house(dict(x=o["x"], y=o["y"], L=o["L"], Wd=o["Wd"], h=22, r=18, ang=0, wall="wood", roof=o["roof"],
                           door=True, win=True, signs=o["notes"]), lift=z, extra=legs)

    def do_sledge(self, o):
        long, deep = o["L"] * GROW / 10 * 0.72, o["Wd"] * GROW / 10
        rail, pole = self.paint("thing", "#dcc088"), self.paint("thing", "#8a6a44")
        run = []
        for b in (-0.44, 0.44):
            run.append(self.part("slab", rail, (0.1, 0.16, b * deep), (long * 2.2, 0.2, 0.3)))
            run.append(self.part("slab", rail, (-long * 1.3, 0.55, b * deep), (1.3, 0.2, 0.28), roll=-0.8))
            run += [self.part("slab", pole, (t * long, 0.55, b * deep), (0.2, 0.8, 0.2)) for t in (-0.7, 0, 0.7)]
        run.append(self.part("slab", pole, (0, 1.0, 0), (long * 2.05, 0.25, deep * 1.02)))
        self.do_house(dict(x=o["x"], y=o["y"], L=o["L"], Wd=o["Wd"], h=22, r=20, ang=0, wall=o["wall"], roof=o["roof"],
                           door=True, win=True), lift=1.1, extra=run)

    # ---- towers and round things ----------------------------------------------
    def do_tower(self, o):
        r, h, up = o["r"] / 10, o["h"] / 10, o["z"] / 10
        if self.name == START:
            h = max(h, 12.0)
        wall = self.paint("wall", o["wall"])
        stone, glass, wood = self.paint("thing", "stone"), self.paint("thing", "#3c3448"), self.paint("thing", "#6b4632")
        part = self.part
        out = [part("round", wall, (0, up + h / 2 - 0.4, 0), (r, h + 0.8, r))]
        if o.get("band"):
            band = self.paint("wall", o["band"])
            out += [part("round", band, (0, up + h * (i + 0.5) / 6, 0), (r * 1.03, h / 6, r * 1.03)) for i in (1, 3, 5)]
        else:
            out += [part("band", stone, (0, up + y, 0), (r * 1.05, 1, r * 1.05)) for y in (0.2, h * 0.4, h * 0.72)]
        for i in range(o["win"]):
            x = r * (-0.3 if i % 2 else 0.22)
            out.append(part("slab", glass, (x, up + h * (0.25 + 0.55 * i / max(1, o["win"])), math.sqrt(r * r - x * x) + 0.02), (0.55, 1.0, 0.2)))
        if o.get("foot") and up == 0:
            out.append(part("slab", wood, (0, 1.05, r), (min(1.2, r), 2.1, 0.2)))
        top = up + h
        if o.get("roof"):
            roof, rh = self.paint("wall", o["roof"]), o["rh"] / 10
            if self.name == START:
                rh = max(rh, 4.8)
            out.append(part("cone", roof, (0, top + rh / 2 - 0.2, 0), (r * 1.38, rh, r * 1.38)))
            top += rh
        if o["cren"] or not o.get("roof"):
            out.append(part("band", wall, (0, up + h, 0), (r * 1.14, 2, r * 1.14)))
            for i in range(8):
                a = math.tau * i / 8
                out.append(part("slab", wall, (math.cos(a) * r, up + h + 0.7, math.sin(a) * r), (r * 0.42, 0.7, r * 0.3), -a + math.pi / 2))
        if o.get("flag"):
            out += self.flag(0, top, 0, o["flag"], 1.4)
        if self.name == START:
            gold = self.paint("thing", "#f0d070")
            for paint, size, far in ((stone, 1.35, 0.1), (gold, 1.1, 0.24)):
                out.append(part("disc", paint, (0, h * 0.79, r + far), (size, size, size), pitch=math.pi / 2))
            # It always says noon.
            out += [part("slab", glass, (x, h * 0.79 + long / 2, r + 0.38), (0.1, long, 0.08)) for x, long in ((-0.05, 0.85), (0.05, 0.6))]
            out.append(part("slab", self.paint("crown", "meadow"), (0, h * 0.93, r), (1.1, 1.5, 0.2)))
        self.thing(o["x"], o["y"], out)
        if up == 0:
            self.solid(o["x"], o["y"], r * 1.05, top)

    def flag(self, x, y, z, colour, tall):
        pole = self.paint("thing", "#3a2c30")
        return [self.part("slab", pole, (x, y + tall / 2, z), (0.1, tall, 0.1)),
                self.part("flag", self.paint("thing", colour), (x + 0.55, y + tall - 0.3, z), (0.6, 1.1, 0.06), roll=-math.pi / 2)]

    def do_well(self, o):
        r = o["r"] * GROW / 10
        stone, wood = self.paint("thing", o["c"]), self.paint("thing", "#5d4232")
        out = [self.part("round", stone, (0, 0.45, 0), (r, 0.9, r)), self.part("disc", self.paint("thing", "#1d4a60"), (0, 0.88, 0), (r * 0.75, 0.8, r * 0.75))]
        if o["roof"]:
            out += [self.part("slab", wood, (x * r, 1.2, 0), (0.16, 2.2, 0.16)) for x in (-0.9, 0.9)]
            out.append(self.part("roof", self.paint("wall", "brown"), (0, 2.1, 0), (r * 2.6, 0.8, r * 2.2)))
        self.thing(o["x"], o["y"], out)
        self.solid(o["x"], o["y"], r, 1)

    def do_cone(self, o):
        r, h, wh = o["r"] / 10, o["h"] / 10, o["wh"] / 10
        out = [self.part("cone", self.paint("wall", o["c"]), (0, wh + h / 2 - 0.1, 0), (r, h + 0.2, r))]
        if o.get("wall"):
            out.append(self.part("round", self.paint("wall", o["wall"]), (0, wh / 2 - 0.2, 0), (r * 0.82, wh + 0.6, r * 0.82)))
            if o["door"]:
                out.append(self.part("slab", self.paint("thing", "#4a2f28"), (0, 0.7, r * 0.82), (0.9, 1.5, 0.16)))
                out += [self.part("slab", self.paint("thing", "#4a4560"), (x * r, 1.1, r * 0.7), (0.5, 0.55, 0.14), -x * 1.1) for x in (-0.45, 0.45)]
        self.thing(o["x"], o["y"], out)
        self.solid(o["x"], o["y"], r * 0.86, wh + h)

    def stripes(self, r, h, up, colour, n):
        """Strips of a second colour down a cone."""
        slope, long = math.atan2(r, h), math.hypot(r, h)
        out = []
        for i in range(n):
            a = math.tau * (i + 0.5) / n
            # Leaning in from the rim to the tip.
            p = self.part("leaf", self.paint("thing", colour), (math.cos(a) * r * 0.5, up + h / 2, math.sin(a) * r * 0.5),
                          (r * 0.62, long, 0.1), math.pi / 2 - a, -slope)
            out.append(p)
        return out

    def do_tent(self, o):
        r, h = o["r"] / 10, o["h"] / 10
        out = [self.part("cone", self.paint("wall", o["cols"][0]), (0, h / 2, 0), (r, h, r))]
        out += self.stripes(r, h, 0.03, o["cols"][1], o["n"] // 2)
        out.append(self.part("slab", self.paint("thing", "#40303a"), (0.1, h * 0.14, r * 0.85), (r * 0.34, h * 0.3, 0.3), pitch=-0.5))
        out += self.flag(0, h - 0.2, 0, o.get("flag") or o["cols"][0], 1.5)
        self.thing(o["x"], o["y"], out)
        self.solid(o["x"], o["y"], r * 0.95, h)

    def do_brolly(self, o):
        r, h = o["r"] / 10, max(2.0, o["h"] / 10)
        out = [self.part("slab", self.paint("thing", "#4b3428"), (0, h / 2, 0), (0.12, h, 0.12))] if o["pole"] else []
        out.append(self.part("cone", self.paint("wall", o["cols"][0]), (0, h + r * 0.35, 0), (r, r * 0.7, r)))
        out += self.stripes(r, r * 0.7, h + 0.03, o["cols"][1 % len(o["cols"])], 4)
        self.thing(o["x"], o["y"], out)

    def do_drum(self, o):
        r, h = o["r"] / 10, o["h"] / 10
        out = [self.part("round", self.paint("wall", o["c"]), (0, h / 2, 0), (r * 0.96, h, r * 0.96)),
               self.part("disc", self.paint("thing", "#efdcae"), (0, h, 0), (r, 1, r)),
               self.part("band", self.paint("thing", "#7a4a2c"), (0, h - 0.1, 0), (r * 1.02, 0.5, r * 1.02))]
        for i in range(6):
            a = math.tau * i / 6 + 0.3
            out.append(self.part("flag", self.paint("thing", o["c2"]), (math.cos(a) * r, h * 0.55, math.sin(a) * r), (r * 0.3, h * 0.7, 0.08), math.pi / 2 - a, math.pi))
        self.thing(o["x"], o["y"], out)
        self.solid(o["x"], o["y"], r, h)

    def do_pot(self, o):
        r = o["r"] / 10
        out = [self.part("round", self.paint("thing", o["c"]), (0, 0.5, 0), (r, 1.0, r)), self.part("disc", self.paint("thing", o["soup"]), (0, 0.98, 0), (r * 0.9, 0.7, r * 0.9))]
        if o["fire"]:
            out += [self.part("stone", self.paint("lamp", c), (x, 0.3, r * 0.9), (0.22, 0.42, 0.2)) for x, c in ((-0.4, "#f08a2c"), (0.3, "#f7c04a"))]
        self.thing(o["x"], o["y"], out)
        self.solid(o["x"], o["y"], r, 1)

    def do_wheel(self, o):
        r = o["r"] / 10
        wood, dark = self.paint("thing", o["c"]), self.paint("thing", "#4b3428")
        out = [self.part("disc", wood, (0, r * 0.85, 0), (r * 0.2, 2, r * 0.2), pitch=math.pi / 2)]
        for i in range(12):
            a = math.tau * i / 12
            x, y = math.cos(a), math.sin(a)
            out.append(self.part("slab", dark if i % 2 else wood, (x * r * 0.94, r * 0.85 + y * r * 0.94, 0), (r * 0.5, 0.24, 0.8), roll=a + math.pi / 2))
            if i % 2 == 0:
                out.append(self.part("slab", wood, (x * r * 0.47, r * 0.85 + y * r * 0.47, 0), (r * 0.94, 0.16, 0.16), roll=a))
        self.thing(o["x"], o["y"], out)
        self.solid(o["x"], o["y"], r * 0.6, 2 * r)

    def do_peak(self, o):
        r, h = o["w"] / 20, o["h"] / 10
        rock = self.paint("wall", "#a88894")
        out = [self.part("cone", rock, (0, h / 2 - 0.6, 0), (r, h + 1.2, r * 0.85)),
               self.part("cone", self.paint("wall", "#8a6c80"), (r * 0.45, h * 0.3, r * 0.2), (r * 0.6, h * 0.6, r * 0.5)),
               self.part("cone", rock, (-r * 0.5, h * 0.22, r * 0.25), (r * 0.5, h * 0.45, r * 0.45))]
        if o["snow"]:
            out.append(self.part("cone", self.paint("wall", "#fbf3ea"), (0, h * 0.84 + 0.05, 0), (r * 0.36, h * 0.36, r * 0.32)))
        self.thing(o["x"], o["y"], out)
        self.solid(o["x"], o["y"], r * 0.85, h)

    # ---- small things ----------------------------------------------------------
    def do_rock(self, o):
        r, c = o["r"] / 10, self.paint("thing", o["c"])
        self.thing(o["x"], o["y"], [self.part("stone", c, (0, r * 0.45, 0), (r, r * 0.85, r)), self.part("stone", c, (r * 0.7, r * 0.25, r * 0.35), (r * 0.45,) * 3)])
        self.solid(o["x"], o["y"], r, r)

    def lamp(self, x, y, z):
        return [self.part("slab", self.paint("lamp", "#ffdd84"), (x, y, z), (0.5, 0.6, 0.5)), self.part("cone", self.paint("thing", "#3a2c30"), (x, y + 0.42, z), (0.42, 0.3, 0.42))]

    def do_post(self, o):
        h, w = o["h"] / 10, max(0.18, o["w"] / 14)
        out = [self.part("slab", self.paint("thing", o["c"]), (0, h / 2 - 0.2, 0), (w, h + 0.4, w))]
        if o.get("lamp"):
            out += self.lamp(0, h + 0.25, 0)
        if o.get("sign"):
            out.append(self.part("slab", self.paint("thing", o["sign"] if isinstance(o["sign"], str) else "#a87a4c"), (0, h - 0.3, 0.12), (1.5, 0.75, 0.1)))
        self.thing(o["x"], o["y"], out)
        self.solid(o["x"], o["y"], 0.22, 0)

    def do_rope(self, o):
        (ax, ay), (bx, by) = plan(*o["a"]), plan(*o["b"])
        mx, my = (o["a"][0] + o["b"][0]) / 2, (o["a"][1] + o["b"][1]) / 2
        cx, cy = plan(mx, my)
        za, zb = (self.rise(*o[k]) + o["z" + k] / 10 for k in "ab")
        at = lambda t: np.array([ax + (bx - ax) * t - cx, za + (zb - za) * t - 4 * t * (1 - t) * o["sag"] / 9, ay + (by - ay) * t - cy])
        line, out, n = self.paint("thing", o["c"]), [], 6
        for i in range(n):
            a, b = at(i / n), at((i + 1) / n)
            d = b - a
            flat = math.hypot(d[0], d[2])
            out.append(self.part("slab", line, (a + b) / 2, (np.linalg.norm(d) + 0.05, 0.07, 0.07), math.atan2(-d[2], d[0]), 0, math.atan2(d[1], flat)))
        yaw = math.atan2(-(by - ay), bx - ax)
        size = o["size"] / 10
        if o.get("flags"):
            k = o.get("n") or max(2, int(math.hypot(bx - ax, by - ay) / (size * 1.5)))
            k = min(k, 14)
            for i in range(k):
                p = at((i + 0.5) / k)
                c = self.paint("thing", o["flags"][i % len(o["flags"])])
                if o["cloth"]:
                    out.append(self.part("slab", c, p - [0, size * 0.75, 0], (size * 1.2, size * 1.45, 0.06), yaw))
                else:
                    out.append(self.part("flag", c, p - [0, size * 0.55, 0], (size * 0.5, size * 1.1, 0.06), yaw, math.pi))
        for i in range(o["lamps"]):
            p = at((i + 0.5) / o["lamps"])
            out += self.lamp(p[0], p[1] - 0.6, p[2])
        self.thing(mx, my, out, level=0, lift=(za + zb) / 2, flat=True)

    def do_fence(self, o):
        q = np.array(mapkit.smooth(o["Q"]) if len(o["Q"]) > 2 else np.linspace(*o["Q"], 60))
        far = np.r_[0, np.cumsum(np.hypot(*np.diff(q, axis=0).T))]
        n = max(2, int(far[-1] / max(o["gap"], 13)))
        on = np.linspace(0, far[-1], n + 1)
        posts = np.c_[np.interp(on, far, q[:, 0]), np.interp(on, far, q[:, 1])]
        wood, h = self.paint("thing", o["c"]), max(0.9, o["h"] / 10)
        for i, (x, y) in enumerate(posts):
            out = [self.part("slab", wood, (0, h / 2 - 0.1, 0), (0.17, h + 0.2, 0.17))]
            if i < n:
                (ax, ay), (bx, by) = plan(x, y), plan(*posts[i + 1])
                dx, dy = bx - ax, by - ay
                lean = self.rise(*posts[i + 1]) - self.rise(x, y)
                for k in range(o["rails"]):
                    out.append(self.part("slab", wood, (dx / 2, h * (0.45 + 0.42 * k) + lean / 2, dy / 2), (math.hypot(dx, dy) + 0.1, 0.13, 0.07), math.atan2(-dy, dx), 0, math.atan2(lean, math.hypot(dx, dy))))
            self.thing(x, y, out)
            self.solid(x, y, 0.3, 0)

    def do_boat(self, o):
        long, up, ang = o["l"] / 10, o["z"] / 10, o["ang"]
        hull, rim = self.paint("thing", o["c"]), self.paint("thing", o.get("rim") or o["c"])
        wood = self.paint("thing", "#4b3428")
        out = [self.part("hull", hull, (0, up - 0.1, 0), (long, 0.8, long * 0.42))]
        out.append(self.part("rim", rim, (0, up - 0.1, 0), (long * 1.01, 0.82, long * 0.43)))
        out += [self.part("slab", rim, (q * long / 2, up + 0.42, 0), (0.28, 0.1, long * 0.34)) for q in (-0.35, 0.15)]
        if o["cargo"]:
            for q in (-0.5, 0.1, 0.5):
                c = self.rng.choice(["#b9733c", "#c9a25a", "#9c4a3a", "#6d7c58"])
                out.append(self.part("slab", self.paint("thing", c), (q * long / 2, up + 0.6, self.rng.uniform(-0.05, 0.05) * long), (0.7, 0.6, 0.6), self.rng.uniform(0, 1)))
        if o.get("sail"):
            out.append(self.part("slab", wood, (long * 0.06, up + long * 0.5, 0), (0.16, long * 1.05, 0.16)))
            out.append(self.part("flag", self.paint("wall", o["sail"]), (long * 0.25, up + long * 0.55, 0), (long * 0.24, long * 0.85, 0.06)))
        self.turned(out, ang)
        self.thing(o["x"], o["y"], out)
        wet = self.wet[int(np.clip(o["y"], 0, 899)), int(np.clip(o["x"], 0, 1439))]
        if not wet:
            self.solid(o["x"], o["y"], long * 0.3, 1)

    def do_bridge(self, o):
        (ax, ay), (bx, by) = plan(*o["a"]), plan(*o["b"])
        mx, my = (o["a"][0] + o["b"][0]) / 2, (o["a"][1] + o["b"][1]) / 2
        long, w = math.hypot(bx - ax, by - ay), o["w"] / 10 * 1.05
        ends = [max(self.rise(*o[k]), -0.05) for k in "ab"]
        deck = lambda t: ends[0] + (ends[1] - ends[0]) * t + 0.12 + (o["z"] * 0.6 + o["arch"] * 1.4 * 4 * t * (1 - t)) / 10 * min(1, 8 * t, 8 - 8 * t)
        wood, dark = self.paint("thing", o["c"]), self.paint("thing", "#5d4232")
        yaw, n, out = math.atan2(-(by - ay), bx - ax), max(4, int(long / 0.8)), []
        ux, uy = (bx - ax) / long, (by - ay) / long
        for i in range(n):
            t = (i + 0.5) / n
            s, lean = (t - 0.5) * long, math.atan2(deck((i + 1) / n) - deck(i / n), long / n)
            thick = self.rng.uniform(0.12, 0.16)
            out.append(self.part("board", wood, (ux * s, deck(t) - thick / 2, uy * s), (long / n * 0.97, thick, w), yaw, 0, lean))
            # A beam along both sides keeps the edge of the bridge straight.
            for side in (-1, 1):
                out.append(self.part("board", dark, (ux * s - uy * side * w / 2, deck(t) - 0.1, uy * s + ux * side * w / 2), (long / n * 1.03, 0.26, 0.14), yaw, 0, lean))
        if o["rail"]:
            k = max(2, int(long / 2.2))
            for side in (-1, 1):
                ox, oy = -uy * side * w / 2, ux * side * w / 2
                for i in range(k + 1):
                    t = i / k
                    s = (t - 0.5) * long
                    ground = min(0.0, self.rise(mx + (ux * s + ox) * 10, my + (uy * s + oy) * 7)) - 0.3
                    top = deck(t) + 1.0
                    out.append(self.part("board", dark, (ux * s + ox, (top + ground) / 2, uy * s + oy), (0.16, top - ground, 0.16), yaw))
                    if i < k:
                        a, b = deck(t), deck(t + 1 / k)
                        s += long / k / 2
                        out.append(self.part("board", wood, (ux * s + ox, (a + b) / 2 + 0.9, uy * s + oy), (long / k + 0.1, 0.14, 0.12), yaw, 0, math.atan2(b - a, long / k)))
        self.thing(mx, my, out, level=0, flat=True)
        self.bridges.append([*(round(float(v), 2) for v in (ax, ay, bx, by, max(w, 2.2) / 2)), [round(float(deck(i / 8)), 2) for i in range(9)]])

    do_jetty = do_bridge  # starts on land and ends over the water, for boats and fishing

    def do_stairs(self, o):
        a, b, n = np.array(o["a"], float), np.array(o["b"], float), o["n"]
        mid = (a + b) / 2
        (ax, ay), (bx, by), (cx, cy) = plan(*a), plan(*b), plan(*mid)
        stone, out = self.paint("thing", "stone"), []
        yaw, step = math.atan2(-(by - ay), bx - ax), math.hypot(bx - ax, by - ay) / n
        for i in range(n):
            t = (i + 0.5) / n
            p = a + (b - a) * t
            out.append(self.part("slab", stone, (ax + (bx - ax) * t - cx, self.rise(*p) - 0.05, ay + (by - ay) * t - cy), (step * 1.05, 0.3, o["w"] / 10), yaw))
        self.thing(*mid, out, level=0, flat=True)

    def do_box(self, o):
        a, b, h = o["a"] / 10, o["b"] / 10, o["h"] / 10
        out = [self.part("walls" if a * h > 6 else "slab", self.paint("wall" if a * h > 6 else "thing", o["c"]), (0, o["z"] / 10 + h / 2, 0), (a, h, b))]
        if o.get("top"):
            out.append(self.part("slab", self.paint("thing", o["top"]), (0, o["z"] / 10 + h, 0), (a * 1.02, 0.12, b * 1.02)))
        self.turned(out, o["ang"])
        self.thing(o["x"], o["y"], out)
        if o["z"] == 0:
            self.boxes.append([*(round(v, 2) for v in plan(o["x"], o["y"])), round(a / 2, 2), round(b / 2, 2), round(math.radians(o["ang"]), 3), round(h, 1)])

    def do_table(self, o):
        long, wood = o["l"] / 10, self.paint("thing", o["c"])
        out = [self.part("slab", self.paint("thing", o["cloth"]) if o.get("cloth") else wood, (0, 0.86, 0), (long, 0.14, 1.2))]
        out += [self.part("slab", wood, (x * long, 0.4, 0), (0.16, 0.8, 0.8)) for x in (-0.42, 0.42)]
        if o["bench"]:
            out += [self.part("slab", wood, (0, 0.42, z), (long * 0.95, 0.12, 0.42)) for z in (-1.1, 1.1)]
        if o["food"]:
            n = max(3, int(long))
            for i in range(n):
                c = self.rng.choice(["#d8492f", "#f0dfb8", "#3f8a86", "#e0a63c", "#7c9a3c"])
                out.append(self.part("ball", self.paint("thing", c), ((i / (n - 1) - 0.5) * 0.88 * long, 1.0, self.rng.uniform(-0.3, 0.3)), (0.2, 0.15, 0.2)))
        self.turned(out, o["ang"])
        self.thing(o["x"], o["y"], out)
        self.boxes.append([*(round(v, 2) for v in plan(o["x"], o["y"])), round(long / 2, 2), 0.6, round(math.radians(o["ang"]), 3), 1])

    def do_chair(self, o):
        c = self.paint("thing", o["c"])
        self.thing(o["x"], o["y"], [self.part("slab", c, (0, 0.4, 0), (0.7, 0.75, 0.65)), self.part("slab", c, (0, 1.1, -0.28), (0.7, 0.9, 0.14))])
        self.solid(o["x"], o["y"], 0.4, 1)

    def do_stall(self, o):
        w, wood = o["w"] / 10, self.paint("thing", "#9a6c42")
        out = [self.part("slab", wood, (0, 0.5, 0.1), (w, 1.0, 1.5))]
        out += [self.part("slab", self.paint("thing", "#5d4232"), (x * w, h / 2, z), (0.16, h, 0.16)) for x in (-0.5, 0.5) for z, h in ((1.1, 2.7), (-1.1, 3.5))]
        n = 6
        for i in range(n):
            out.append(self.part("slab", self.paint("thing", o["cols"][i % len(o["cols"])]), ((i + 0.5 - n / 2) * w * 1.1 / n, 3.1, 0.05), (w * 1.1 / n, 0.1, 2.9), pitch=0.33))
        if o["goods"]:
            for i in range(6):
                c = self.rng.choice(["#d8492f", "#f0dfb8", "#3f8a86", "#e0a63c", "#7c9a3c"])
                out.append(self.part("ball", self.paint("thing", c), ((i / 5 - 0.5) * 0.84 * w, 1.1, 0.35), (0.24, 0.2, 0.24)))
        self.turned(out, o["ang"])
        self.thing(o["x"], o["y"], out)
        self.boxes.append([*(round(v, 2) for v in plan(o["x"], o["y"])), round(w / 2, 2), 0.9, round(math.radians(o["ang"]), 3), 3])

    def do_bed(self, o):
        rx = o["rx"] / 10
        out = [self.part("disc", self.paint("crown", "leaf"), (0, 0.06, 0), (rx, 1, rx))]
        for _ in range(int(rx * rx * 4)):
            a, d = self.rng.uniform(0, math.tau), rx * 0.88 * math.sqrt(self.rng.random())
            out.append(self.part("ball", self.paint("thing", self.rng.choice(o["cols"])), (d * math.cos(a), 0.3, d * math.sin(a)), (0.2, 0.2, 0.2)))
        self.thing(o["x"], o["y"], out, flat=True)

    def do_log(self, o):
        a, b, r = np.array(o["a"], float), np.array(o["b"], float), o["r"] / 10
        (ax, ay), (bx, by), mid = plan(*a), plan(*b), (a + b) / 2
        long, bark = math.hypot(bx - ax, by - ay), self.paint("wall", o["c"])
        yaw = math.atan2(-(by - ay), bx - ax)
        out = [self.part("round", bark, (0, r * 0.85, 0), (r, long, r), yaw, 0, math.pi / 2)]
        u = ((bx - ax) / long, (by - ay) / long)
        if not o["roots"]:
            out.append(self.part("disc", self.paint("thing", "#d8b27a"), (-u[0] * long / 2, r * 0.85, -u[1] * long / 2), (r * 0.9, 1, r * 0.9), yaw, 0, math.pi / 2))
        if o["stub"]:
            for t in (-0.1, 0.15, 0.35):
                out.append(self.part("slab", bark, (u[0] * long * t, r * 1.9, u[1] * long * t), (r * 0.35, r * 1.8, r * 0.35), yaw, self.rng.uniform(-0.8, 0.8), self.rng.uniform(-0.6, 0.1)))
        self.thing(*mid, out)
        self.boxes.append([*(round(v, 2) for v in plan(*mid)), round(long / 2, 2), round(r, 2), round(-yaw, 3), round(2 * r, 1)])

    def do_rootball(self, o):
        r, c, pale = o["r"] / 10, self.paint("wall", o["c"]), self.paint("thing", "#8c7466")
        out = [self.part("stone", c, (0, r * 0.72, 0), (r, r * 0.95, r * 0.8))]
        for i in range(11):
            a = math.pi * (i / 10 * 1.1 - 0.05)
            long = r * self.rng.uniform(0.8, 1.2)
            out.append(self.part("slab", pale, (math.cos(a) * r * 1.15, r * 0.72 + math.sin(a) * r * 1.1, self.rng.uniform(-0.3, 0.3) * r), (long, r * 0.14, r * 0.14), 0, 0, a + self.rng.uniform(-0.3, 0.3)))
        if o["door"]:
            out.append(self.part("disc", self.paint("thing", "#b5662f"), (-r * 0.06, r * 0.34, r * 0.78), (r * 0.36, 2, r * 0.36), pitch=math.pi / 2))
            out.append(self.part("disc", self.paint("lamp", "#ffd778"), (r * 0.48, r * 0.8, r * 0.7), (r * 0.17, 2, r * 0.17), pitch=math.pi / 2))
        self.thing(o["x"], o["y"], out)
        self.solid(o["x"], o["y"], r * 0.9, 2 * r)

    def do_statue(self, o):
        h, c = o["h"] / 10, self.paint("thing", o["c"])
        out = [self.part("slab", c, (0, 0.6, 0), (1.8, 1.2, 1.6)), self.part("slab", c, (0, 1.2 + h * 0.38, 0), (h * 0.24, h * 0.76, h * 0.2)),
               self.part("ball", c, (0, 1.2 + h * 0.88, 0), (h * 0.1, h * 0.12, h * 0.1))]
        x, y, roll = [(0.2, 1.05, 1.3), (0.28, 0.82, 0.25), (-0.2, 0.6, 0.9), (-0.22, 0.98, -1.2)][o["pose"] % 4]
        out.append(self.part("slab", c, (x * h, 1.2 + y * h * 0.9, 0), (h * 0.42, h * 0.09, h * 0.09), roll=roll))
        self.thing(o["x"], o["y"], out)
        self.solid(o["x"], o["y"], 1.1, h)

    def do_banner(self, o):
        h, w = o["h"] / 10, o["w"] / 10
        # Hung high: its foot is on the ground below.
        gold = self.paint("thing", "#d9a84a")
        out = [self.part("slab", gold, (0, (h + 1) / 2, -0.1), (0.14, h + 1.2, 0.14)), self.part("slab", gold, (0, h + 1, 0), (w * 1.5, 0.14, 0.14)),
               self.part("slab", self.paint("thing", o["c"]), (0, h / 2 + 1, 0.05), (w, h * 0.96, 0.08))]
        self.thing(o["x"], o["y"] + o["h"], out)
        self.solid(o["x"], o["y"] + o["h"], 0.25, 0)

    def do_bow(self, o):
        z, s = o["z"] / 10, o["sz"] / 10
        wood, pale, iron = self.paint("thing", "#7a4f32"), self.paint("thing", "#d9c9a0"), self.paint("thing", "#3a3440")
        out = [self.part("slab", self.paint("thing", "#4b3428"), (0, z + 0.3, 0), (s * 0.8, 0.5, 0.5))]
        out += [self.part("slab", wood, (x * s * 0.5, z + s * 0.75, 0), (s * 1.05, 0.2, 0.2), roll=-x * 0.35) for x in (-1, 1)]
        out += [self.part("slab", pale, (0, z + s, 0), (0.14, s * 1.6, 0.14)), self.part("cone", iron, (0, z + s * 1.9, 0), (0.22, 0.5, 0.22))]
        self.thing(o["x"], o["y"], out)

    def do_cup(self, o):
        wood, clay = self.paint("thing", "#6b4c36"), self.paint("wall", "#d9742f")
        out = [self.part("slab", wood, (0, 3.2, 0), (0.6, 6.6, 0.6)), self.part("slab", wood, (-1.5, 6.3, 0), (4.0, 0.45, 0.45), roll=-0.1),
               self.part("slab", wood, (-0.9, 5.2, 0), (2.2, 0.3, 0.3), roll=-0.8), self.part("slab", self.paint("thing", "#4f7f88"), (-2.9, 5.6, 0), (0.12, 1.2, 0.12)),
               self.part("round", clay, (-2.9, 4.1, 0), (0.85, 1.9, 0.85)), self.part("disc", self.paint("thing", "#4a2f28"), (-2.9, 5.02, 0), (0.7, 0.6, 0.7)),
               self.part("slab", clay, (-1.8, 4.2, 0), (0.55, 1.0, 0.25))]
        self.thing(o["x"], o["y"], out)
        self.solid(o["x"], o["y"], 0.6, 6)

    def do_book(self, o):
        page, ink = self.paint("thing", "#fdf4d8"), self.paint("thing", "#5a4638")
        out = [self.part("slab", self.paint("thing", "#c9bfb4"), (0, 0.65, 0), (2.6, 1.3, 1.8))]
        for s in (-1, 1):
            out.append(self.part("slab", page, (s * 0.85, 1.5, 0), (1.7, 0.14, 1.6), roll=-s * 0.16))
            out += [self.part("slab", ink, (s * 0.85, 1.6, z), (1.1, 0.06, 0.07), roll=-s * 0.16) for z in (-0.4, -0.1, 0.2, 0.5)]
        self.thing(o["x"], o["y"], out)
        self.solid(o["x"], o["y"], 1.4, 1)

    def do_mirror(self, o):
        w, h = o["w"] / 10, o["h"] / 10
        wood, gold, glass = self.paint("thing", "#7a5638"), self.paint("thing", "#d9982c"), self.paint("lamp", "#a9c8e0")
        out = [self.part("disc", glass, (0, h + 0.6, 0), (w * 0.92, 1, h * 0.93), pitch=math.pi / 2)]
        for i in range(20):
            a = math.tau * i / 20
            out.append(self.part("stone", gold, (math.cos(a) * w, h + 0.6 + math.sin(a) * h, 0), (0.62, 0.62, 0.5)))
        out += [self.part("slab", wood, (s * w * 1.1, h / 2, 0), (0.45, h + 0.8, 0.45), roll=s * 0.06) for s in (-1, 1)]
        out += [self.part("slab", wood, (s * w * 1.25, 1.0, 0.5), (0.35, 2.6, 0.35), pitch=-0.5) for s in (-1, 1)]
        self.thing(o["x"], o["y"], out)
        self.boxes.append([*(round(v, 2) for v in plan(o["x"], o["y"])), round(w * 1.2, 2), 0.5, 0, round(2 * h, 1)])

    # ---- what grows -------------------------------------------------------------
    def do_tree(self, o):
        size = o["sz"] * mapkit.TS / 10
        kind = {"round": 0, "fir": 1, "bare": 2, "palm": 3}[o["kind"]]
        x, y = plan(o["x"], o["y"])
        if abs(x) > 74 or abs(y) > 66:
            return
        self.trees.append([kind, self.paint("crown", o["pal"]), round(x, 2), round(y, 2), round(size, 2)])
        self.solid(o["x"], o["y"], size * 0.3, size * (2.2 if kind in (0, 2) else 2.5))

    def place(self, trees):
        """These trees instead of those on the map."""
        for _, _, x, y, size in self.trees:
            self.rounds = [r for r in self.rounds if r[:3] != [x, y, round(size * 0.3, 2)]]
        self.trees = []
        for t in trees:
            kind = ["round", "fir", "bare", "palm"].index(t["kind"])
            self.trees.append([kind, t["paint"], t["x"], t["y"], t["size"]])
            self.solid(t["x"] * 10 + 720, t["y"] * 7 + 450, t["size"] * 0.3, t["size"] * (2.2 if kind in (0, 2) else 2.5))

    def grassy(self):
        return cv2.resize(self.kit.tuftmask.astype(np.uint8), (1440, 900), interpolation=cv2.INTER_NEAREST) > 0

    def plants(self):
        """Grass and crops, wherever the map's painter dabs them."""
        rng, kit = self.rng, self.kit
        grass = self.field("grass", self.look["ground"])
        tufts = self.grassy()
        for i in range(170):
            x, y = rng.uniform(10, 1430), rng.uniform(10, 890)
            if not tufts[int(y), int(x)] or self.free[int(y), int(x)] < 2.5 or not self.clear(x, y, 1.6):
                continue
            spots = [round(rng.uniform(-2.2, 2.2), 1) for _ in range(2 * (4 + i % 5))]
            self.grow.append([grass, 0.9, *(round(v, 2) for v in plan(x, y)), spots])
        # Long grass grows in patches between all that.
        more = random.Random("grass " + self.name)
        for i in range(230):
            x, y = more.uniform(10, 1430), more.uniform(10, 890)
            if not tufts[int(y), int(x)] or self.free[int(y), int(x)] < 1.6 or not self.clear(x, y, 1.2):
                continue
            size = more.choice((0.8, 1.0, 1.35))
            spots = [round(more.gauss(0, 1.1 / size), 1) for _ in range(2 * more.randrange(7, 15))]
            self.grow.append([grass, size, *(round(v, 2) for v in plan(x, y)), spots])
        for line in kit.L:
            if line[0] == "crops":
                _, mask, a, gap, cols, size = line
            elif line[0] == "furrow" and line[4]:
                _, mask, a, gap, cols = line[:5]
                mask, a, size = mask.astype(np.uint8), math.radians(a), 3.0
            else:
                continue
            mask = cv2.resize(mask.astype(np.uint8), (1440, 900), interpolation=cv2.INTER_NEAREST)
            cols = [c for c in (cols if isinstance(cols, (list, tuple)) else [cols]) if isinstance(c, str)] or ["#8fb548"]
            c = mapkit.col(cols[0])
            crop = "crop" + cols[0]
            ramp = [self.graded(mapkit.shade(c, t)) for t in (0.14, 0.36, 0.56, 0.74, 0.96)]
            paint = self.field(crop, ramp)
            ys, xs = np.nonzero(mask)
            if not len(xs):
                continue
            tiles = {}
            u, v = (math.cos(a), math.sin(a)), (-math.sin(a), math.cos(a))
            reach = int(max(np.ptp(xs), np.ptp(ys)) / 2 + 20)
            cx, cy = xs.mean(), ys.mean()
            for r in np.arange(-reach, reach, max(gap, 11)):
                for s in np.arange(-reach, reach, 11):
                    x, y = cx + u[0] * s + v[0] * r, cy + u[1] * s + v[1] * r
                    if 0 <= x < 1440 and 0 <= y < 900 and mask[int(y), int(x)]:
                        tiles.setdefault((int(x // 72), int(y // 50)), []).append((x, y))
            for spots in tiles.values():
                mx, my = plan(*np.mean(spots, 0))
                flat = [round(w / 0.62, 1) for x, y in spots for w in (plan(x, y)[0] - mx + rng.uniform(-0.1, 0.1), plan(x, y)[1] - my)]
                self.grow.append([paint, 0.62, round(mx, 2), round(my, 2), flat])

    # ---- people and prey ----------------------------------------------------------
    def clear(self, x, y, room):
        px, py = plan(x, y)
        if any(math.hypot(px - r[0], py - r[1]) < r[2] + room for r in self.rounds):
            return False
        for b in self.boxes:
            dx, dy = px - b[0], py - b[1]
            c, s = math.cos(b[4]), math.sin(b[4])
            qx, qy = abs(dx * c + dy * s) - b[2], abs(-dx * s + dy * c) - b[3]
            if math.hypot(max(qx, 0), max(qy, 0)) < room:
                return False
        return True

    def reachable(self, *start):
        """Everywhere a walker of half a metre can go from here, or else the
        largest connected part of the place with the most roads in it."""
        open_ = cv2.resize((self.free > 0.6).astype(np.uint8), (720, 450), interpolation=cv2.INTER_NEAREST)
        for r in self.rounds:
            cv2.ellipse(open_, (int(r[0] * 5 + 360), int(r[1] * 3.5 + 225)), (int((r[2] + 0.5) * 5), int((r[2] + 0.5) * 3.5)), 0, 0, 360, 0, -1)
        for b in self.boxes:
            c, s = math.cos(b[4]), math.sin(b[4])
            w, d = b[2] + 0.5, b[3] + 0.5
            q = [((b[0] + p * c - k * s) * 5 + 360, (b[1] + p * s + k * c) * 3.5 + 225) for p, k in ((w, d), (-w, d), (-w, -d), (w, -d))]
            cv2.fillPoly(open_, [np.int32(q)], 0)
        _, part, stats, _ = cv2.connectedComponentsWithStats(open_, connectivity=4)
        if start:
            return part == part[int(start[0][1] / 2), int(start[0][0] / 2)]
        ends = [part[int(np.clip(y, 0, 899) / 2), int(np.clip(x, 0, 1439) / 2)] for x, y in self.roads]
        score = stats[:, 4] / stats[1:, 4].sum() + [ends.count(i) for i in range(len(stats))]
        return part == 1 + int(np.argmax(score[1:]))

    def people(self, exits):
        own = OWN.get(self.name, {})
        rng = self.rng
        roads = self.roads = [e["in"] for e in exits]
        spot = lambda x, y, room: 12 < x < 1428 and 12 < y < 888 and self.free[int(y), int(x)] > room + 0.3 and self.clear(x, y, room)
        dist = lambda a, b: math.hypot((a[0] - b[0]) / 10, (a[1] - b[1]) / 7)
        homes = [((b[0]) * 10 + 720, b[1] * 7 + 450) for b in self.boxes if b[5] > 3] + [(r[0] * 10 + 720, r[1] * 7 + 450) for r in self.rounds if r[3] > 3 and r[2] > 1.9]
        homes = homes or [(720, -900)]
        centre = tuple(np.median(homes, 0))

        def near(goal, room, why, reach=None, avoid=()):
            best, at = 1e9, None
            for _ in range(5000):
                x, y = goal[0] + rng.gauss(0, 120), goal[1] + rng.gauss(0, 90)
                if not spot(x, y, room) or any(dist((x, y), p) < far for p, far in avoid):
                    continue
                if reach is not None and not reach[int(y / 2), int(x / 2)]:
                    continue
                d = why((x, y))
                if d < best:
                    best, at = d, (x, y)
            if at is None:
                print(f"  {self.name}: nowhere near {[int(v) for v in goal]}")
                return goal
            return at

        first = roads[0] if roads else (720, 450)
        camp = first if self.road else own.get("camp") or near(tuple((np.array(first) * 0.45 + np.array(centre) * 0.55)), 2.2, lambda p: dist(p, tuple((np.array(first) * 0.4 + np.array(centre) * 0.6))), self.reachable())
        reach = self.reachable(camp)
        healers = own.get("healers") or []
        if not healers and not self.road:
            healers.append(near(centre, 1.0, lambda p: dist(p, centre), reach, [(camp, 6)]))
            goal = roads[-1] if len(roads) > 1 else (centre[0] + 200, centre[1])
            goal = tuple(np.array(goal) * 0.6 + np.array(centre) * 0.4)
            healers.append(near(goal, 1.0, lambda p: dist(p, goal), reach, [(camp, 6), (healers[0], 12)]))
        self.reach = reach
        lost = [e["to"] for e in exits if not reach[int(np.clip(e["in"][1], 0, 899) / 2), int(np.clip(e["in"][0], 0, 1439) / 2)]]
        foes = [] if self.road else own.get("foes")
        if self.name in DANGER:
            foes = self.packs(roads, spot, reach)
        if foes is None:
            easy = ["Boar", "Listener", "Crow", "Nodder", "Boar"]
            kinds = easy if self.hops < 2 else rng.sample(["Boar", "Listener", "Nodder", "Spitter", "Crow", "Mauler"], 5) if self.hops < 4 else ["Mauler", "Spitter", "Nodder", "Listener", "Crow", "Boar"]
            foes, used = [], []
            for kind in kinds:
                for room in (13, 10, 7, 5):
                    found = None
                    for _ in range(3000):
                        p = rng.uniform(40, 1400), rng.uniform(40, 860)
                        if not spot(*p, 1.3) or not reach[int(p[1] / 2), int(p[0] / 2)]:
                            continue
                        if min(dist(p, h) for h in homes) < room or dist(p, centre) < room + 8 or dist(p, camp) < 16 or any(dist(p, r) < 9 for r in roads) or any(dist(p, h) < 12 for h in healers) or any(dist(p, u) < 13 for u in used):
                            continue
                        found = p
                        break
                    if found:
                        used.append(found)
                        foes.append((kind, *found))
                        if kind == "Crow":
                            foes.append((kind, found[0] + 12, found[1] + 8))
                        break
        chests = own.get("chests")
        if self.name in DANGER:
            # What the leader guards.
            chests = [near(foes[-1][1:3], 1.2, lambda p: abs(dist(p, foes[-1][1:3]) - 4), reach)]
        if chests is None:
            chests = []
            for _ in range(1 if self.road else 2):
                far = lambda p: -min([dist(p, h) for h in homes] + [3 * dist(p, c) for c in chests])
                chests.append(near((rng.uniform(150, 1290), rng.uniform(120, 780)), 1.2, far, reach, [(camp, 18)]))
        return camp, healers, foes, chests, own.get("props", []), lost

    def packs(self, ends, spot, reach):
        """Groups that come one after another along a dangerous road, and a leader in its last third."""
        road, rng = DANGER[self.name], self.rng
        q = roads.Way(self.road, LANDS).q
        kinds = [FOES[k] for k, n in road["monsters"].items() if k != "cartbees" or self.name not in {x["place"] for x in QUESTS if x["id"] == "bees"} for _ in range(n)]
        count = 4 if road["kind"] == "overgrown" else 6
        threes = [k for k in kinds if k == "Even"]
        rest = [k for k in kinds if k != "Even"]
        rng.shuffle(rest)
        groups = [[] for _ in range(count)]
        for i in range(0, len(threes), 3):
            groups[(i // 3 * 2 + 1) % count] += threes[i : i + 3]
        for k in rest:
            min(groups, key=len).append(k)
        # The end nearer to the start comes first.
        east = HOPS[self.road["a"]] > HOPS[self.road["b"]]
        out, taken = [], []
        for g, pack in enumerate([*groups, [LEADERS[road["leader"]]]]):
            last = g == count
            part = 0.76 if last else 0.16 + 0.8 * g / count
            cx = 92 + (1 - part if east else part) * 1256
            cy = np.clip(roads.road_y(q, cx) + rng.choice([-1, 1]) * (10 if last else 34), 60, 840)
            for kind in pack:
                best, at = 1e9, None
                for _ in range(1500):
                    x, y = cx + rng.gauss(0, 42), cy + rng.gauss(0, 32)
                    if not spot(x, y, 1.0) or not reach[int(y / 2), int(x / 2)]:
                        continue
                    far = math.hypot((x - cx) / 10, (y - cy) / 7)
                    if any(math.hypot((x - u[0]) / 10, (y - u[1]) / 7) < 2.2 for u in taken) or any(math.hypot((x - e[0]) / 10, (y - e[1]) / 7) < 15 for e in ends):
                        continue
                    if far < best:
                        best, at = far, (x, y)
                if at is None:
                    print(f"  {self.name}: no room for a {kind}")
                    continue
                taken.append(at)
                out.append((kind, *at, 99 if last else g + 1))
        return out

    def folk(self, camp, healers):
        """Those who tell the names of the town's parts and the way to other towns,
        near what they talk about. Says what `town-maps.json` and `people.json` say."""
        if self.road:
            return []
        told, rng, out, taken = TOLD[self.name], self.rng, [], [camp, *healers]
        hello = {p["role"].lower(): p["greeting"] for p in FOLK.get(self.name, {}).get("people", [])}
        mid = np.array([720.0, 455.0])
        for p in [*told["roads"], *told["places"]]:
            way = "to" in p
            goal = np.array([p["sx"] * 1440, p["sy"] * 900] if way else [p["x"] * 1440, p["y"] * 900])
            # People who know a road stand on its way out of the town.
            goal = mid + (goal - mid) * (0.5 if way else 1)
            best, at = 1e9, None
            for _ in range(4000):
                x, y = goal[0] + rng.gauss(0, 90), goal[1] + rng.gauss(0, 65)
                if not (30 < x < 1410 and 24 < y < 876) or not self.reach[int(y / 2), int(x / 2)] or not self.clear(x, y, 0.9) or self.free[int(y), int(x)] < 1.2:
                    continue
                if any(math.hypot((x - q[0]) / 10, (y - q[1]) / 7) < 4 for q in taken):
                    continue
                d = math.hypot((x - goal[0]) / 10, (y - goal[1]) / 7)
                if d < best:
                    best, at = d, (x, y)
            if at is None:
                print(f"  {self.name}: no room for the {p['toldBy']}")
                continue
            taken.append(at)
            talk = [t for t in p["talk"]]
            if p["toldBy"].lower() in hello:
                talk.insert(0, hello[p["toldBy"].lower()])
            out.append(dict(who=p["toldBy"], at=spot(plan(*at)), talk=talk, **(dict(road=road_id(self.name, p["to"])) if way else dict(part=p["id"]))))
        # Everybody else one can talk to. They know no road and no name, or do not say so.
        here, calm = {p["who"] for p in out}, random.Random(self.name + " others")
        for p in FOLK.get(self.name, {}).get("people", []):
            if p["role"] in here:
                continue
            part = next((t for t in told["places"] if p["where"].startswith(t["name"])), None)
            goal = (part["x"] * 1440, part["y"] * 900) if part else (720 + calm.uniform(-260, 260), 455 + calm.uniform(-170, 170))
            best, at = 1e9, None
            for _ in range(3000):
                x, y = goal[0] + calm.gauss(0, 90), goal[1] + calm.gauss(0, 65)
                if not (30 < x < 1410 and 24 < y < 876) or not self.reach[int(y / 2), int(x / 2)] or not self.clear(x, y, 0.9) or self.free[int(y), int(x)] < 1.2:
                    continue
                if any(math.hypot((x - q[0]) / 10, (y - q[1]) / 7) < 4.5 for q in taken):
                    continue
                d = abs(math.hypot((x - goal[0]) / 10, (y - goal[1]) / 7) - 6)
                if d < best:
                    best, at = d, (x, y)
            if at is None:
                print(f"  {self.name}: no room for the {p['role']}")
                continue
            taken.append(at)
            out.append(dict(who=p["role"], at=spot(plan(*at)), talk=[p["greeting"]]))
        return out

    def edge_trees(self, exits):
        """Trees like the nearest ones on the map close the view, but not over water or roads."""
        rng, out = self.rng, []
        known = self.trees or []
        for i in range(84):
            a = math.tau * i / 84
            x, y = math.cos(a), math.sin(a)
            far = 1 / max(abs(x) / 77, abs(y) / 69.3) + rng.uniform(0, 7)
            px, py = x * far, y * far
            fold = lambda v, half: 1 - abs(((v / (2 * half) + 0.5) % 2) - 1)
            sx, sy = fold(px, 72) * 1439, fold(py, 64.3) * 899
            if self.free[int(sy), int(sx)] < 1 or any(math.hypot(px - plan(*e["at"])[0], py - plan(*e["at"])[1]) < 8 for e in exits):
                continue
            near = [t for t in known if math.hypot(t[2] - px, t[3] - py) < 45]
            if near:
                t = rng.choice(near)
                out.append([t[0], t[1], round(px, 1), round(py, 1), round(t[4] * rng.uniform(1, 1.2), 2)])
        return out

    def data(self, exits):
        camp, healers, foes, chests, props, lost = self.people(exits)
        at = lambda p: spot(plan(*p))
        if lost:
            print(f"  {self.name}: no dry way to {lost}")
        folk = self.folk(camp, healers)
        self.crafts(folk)
        sheet = lambda p: (p["x"] * 10 + 720, p["y"] * 7 + 450)
        busy = [camp, *healers, *(sheet(p["at"]) for p in folk), *(f[1:3] for f in foes), *chests, *(p[1:3] for p in props), *(e["in"] for e in exits)]
        self.yards([*busy, *(sheet(p) for p in SPOTS.get(self.name, []))])
        kinds = ["Greatsword", "Bow"] if self.name == START else [self.rng.choice(["Blade", "Greatsword", "Bow", "Armor", "Charm"]) for _ in chests]
        danger = {"overgrown": 1, "forbidden": 2}[DANGER[self.name]["kind"]] if self.name in DANGER else 0
        rarity = ["", "Rare", "Epic"][danger] if danger else "Uncommon" if self.hops < 2 else "Rare" if self.hops < 4 else "Epic"
        r, g, b = self.look["shadowTimesLight"]
        light = mapkit.hexc(self.look["ground"][4])
        light = 0.82 + 0.24 * light / light.max()
        return dict(
            id=self.name, hops=self.hops, road=bool(self.road), fire=not self.road,
            shade=[round(0.35 + 0.65 * v, 2) for v in (r, g, b)], sun=[round(float(v), 2) for v in light],
            camp=at(camp),
            # One spirit healer is enough for a town. Everybody else still leaves room for the other.
            healers=[at(h) for h in healers[:1]], people=folk, foes=[[f[0], *at(f[1:3]).values()] for f in foes],
            packs=[f[3] for f in foes] if danger else [], danger=danger,
            chests=[[at(c), k, rarity] for c, k in zip(chests, kinds)], props=[[p[0], *at(p[1:3]).values(), p[3]] for p in props],
            exits=[[e["to"] if self.road else road_id(self.name, e["to"]), at(e["at"]), at(e["in"])] for e in exits],
            paints=self.paints, things=self.things, trees=self.trees, border=self.edge_trees(exits), rounds=self.rounds,
            boxes=self.boxes, bridges=self.bridges, grow=[[*g[:4], letters(g[4])] for g in self.grow],
            **(dict(bushes=[[b["x"], b["y"], b["size"], b["paint"]] for b in PLACED[self.name]["bushes"]]) if self.name in PLACED else {}),
        )


def letters(spots):
    """One letter for each number, a tenth of a metre apart. It makes the download smaller."""
    return "".join(chr(0x400 + n if (n := round(v * 10) + 80) < 35 or n in (34, 92) or n > 126 else n) for v in spots)


def road_id(a, b):
    return next(r for r in ROADS if set(r.split("-")) == {a, b})


SHAPES = ["walls", "slab", "roof", "hip", "ends", "round", "cone", "disc", "band", "ball", "stone", "hull", "rim", "flag", "leaf", "stick", "board", "pane"]


def ways(name):
    """Where each road leaves the sheet, and where one stands after coming in by it."""
    if name in ROADS:
        q = roads.Way(ROADS[name], LANDS).q
        lake = name == "sevenbridge-tangle"
        y = lambda x: roads.road_y(q, 720 if lake else x)
        return [dict(to=ROADS[name][k], at=(a, y(a)), **{"in": (b, y(b))}) for k, a, b in (("a", 14, 92), ("b", 1426, 1348))]
    out = []
    for o in OBJECTS[name]["objects"]:
        if o["what"] in ("road", "bridge") and o.get("to"):
            q = np.array(mapkit.smooth(o["Q"]))
            inside = [p for p in q if 92 < p[0] < 1348 and 66 < p[1] < 834]
            end = np.clip(q[-1], [14, 10], [1426, 890])
            out.append(dict(to=o["to"], at=tuple(end), **{"in": tuple(inside[-1] if inside else end)}))
    # Two long bridges leave without a road of their own.
    known = {e["to"] for e in out}
    for e in raise_town(name).exits:
        if e["to"] not in known:
            x, y = np.clip(e["x"] * 1440, 14, 1426), np.clip(e["y"] * 900, 10, 890)
            ends = [p for o in OBJECTS[name]["objects"] if o["what"] == "bridge" for p in ((o["a"], o["b"]), (o["b"], o["a"]))]
            a, b = min(ends, key=lambda p: math.hypot(p[0][0] - x, p[0][1] - y))
            t = (100 - min(a[0], 1440 - a[0])) / abs(b[0] - a[0])
            out.append(dict(to=e["to"], at=(x, y), **{"in": (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)}))
    return out


def make(job):
    name, hops = job
    place = Place(name, hops)
    data = place.data(ways(name))
    return data, b"".join(g.tobytes() for g in place.grids)


def places():
    """Every place in the game with its distance from the start, in the order the game numbers them."""
    near = {t: [x for r in ROADS.values() for x in (r["a"], r["b"]) if t in (r["a"], r["b"]) and x != t] for t in OBJECTS}
    hops, edge = {START: 0}, [START]
    while edge:
        after = {n for t in edge for n in near[t] if n not in hops}
        hops.update((n, hops[edge[0]] + 1) for n in after)
        edge = sorted(after)
    towns = [START] + sorted(t for t in OBJECTS if t != START)
    return [(t, hops[t]) for t in towns] + [(r, min(hops[ROADS[r]["a"]], hops[ROADS[r]["b"]])) for r in ROADS]


HOPS = dict(places())


def main():
    with multiprocessing.Pool() as pool:
        made = pool.map(make, places(), 1)
    os.makedirs(OUT, exist_ok=True)
    text = json.dumps([m[0] for m in made], separators=(",", ":"), ensure_ascii=False).encode()
    for name, data in (("json", text), ("bin", b"".join(m[1] for m in made))):
        with open(f"{OUT}/towns.{name}.z", "wb") as f:
            f.write(zlib.compress(data, 9))
    print(len(made), "places, at most", max(len(m[0]["paints"]) for m in made), "paints and", max(sum(len(t["parts"]) for t in m[0]["things"]) // 11 for m in made), "parts")


if __name__ == "__main__":
    main()
