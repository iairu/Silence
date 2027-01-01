"""The 43 roads between the towns, each laid out as a sheet of its own.

They are painted with the same kit as Ondrej's town maps, in the colours of the
lands they join on his world map: one end in the land of the first town, the
other end in the land of the second. A road looks tended, overgrown, devoted or
forbidden, as `roads.json` says. `ROADS` gives each one what its tale is about.
Every road runs from west to east.
"""
import inspect, math
import mapkit, numpy as np
from towns_a import Town

KINDS = ("field water road paved plaza cliff stairs house box tower tree rock rope post fence bridge boat tent well table "
         "cone statue log rootball crops island mound dune peak wheel mirror cup bow drum pot brolly stall stilt chair "
         "sledge sunk book banner bed blend").split()
SKIP = {"rough", "new", "line", "keep", "still", "shadow", "eyes", "s"}


def plain(v):
    if isinstance(v, np.ndarray):
        v = v.tolist()
    if isinstance(v, np.generic):
        v = v.item()
    if isinstance(v, (list, tuple)):
        return [plain(a) for a in v]
    return v if isinstance(v, (int, float, str, bool, type(None))) else None


class Sheet(Town):
    """Writes down what is built on it, in the form of `map-objects.json`."""

    def __init__(self, *a):
        self.objects, self.deep = [], 0
        super().__init__(*a)


def noted(kind):
    plainly = getattr(Town, kind)
    shape = inspect.signature(plainly)

    def build(self, *a, **k):
        if not self.deep:
            b = shape.bind(self, *a, **k)
            b.apply_defaults()
            self.objects.append(dict(what=kind, **{n: plain(v) for n, v in b.arguments.items() if n not in SKIP and v is not None}))
        self.deep += 1
        try:
            return plainly(self, *a, **k)
        finally:
            self.deep -= 1

    return build


for kind in KINDS:
    if hasattr(Town, kind):
        setattr(Sheet, kind, noted(kind))

# What grows in each land: how many, which kinds, which greens.
GROWS = dict(
    evenlands=(26, ["round"], ["gold", "gold", "meadow"]), broadwater=(44, ["round"], ["meadow", "leaf"]),
    hushwood=(90, ["fir", "fir", "round"], ["fir", "hush"]), greenmantle=(56, ["round"], ["leaf", "apple", "leaf"]),
    palewood=(40, ["bare"], ["tired", "grey"]), saltglass=(9, ["palm"], ["jungle"]), thrum=(80, ["palm", "round", "round"], ["jungle", "leaf"]),
    halden=(40, ["round"], ["leaf", "meadow"]), veyra=(44, ["round", "round", "fir"], ["grey"]), seam=(36, ["round"], ["autumn", "gold"]),
    tiredhills=(12, ["bare", "round"], ["tired"]), terraces=(22, ["fir"], ["snowfir"]), patchwork=(36, ["round"], ["autumn", "gold", "leaf"]),
    windthrow=(22, ["fir", "round"], ["fir", "leaf"]), owlsmother=(110, ["fir"], ["owl"]),
)
RIVER = 92  # width of the great river on a sheet; streams are narrower


def road_y(q, x):
    return float(np.interp(x, q[:, 0], q[:, 1]))


class Way:
    """One road being laid out."""

    def __init__(self, road, lands):
        self.road = road
        a, b = lands[road["a"]], lands[road["b"]]
        self.id = f"{road['a']}-{road['b']}"
        seed = sum(ord(c) * (i + 3) for i, c in enumerate(self.id))
        t = self.t = Sheet(self.id, a, seed)
        self.r = np.random.default_rng(seed)
        self.look, self.old = road["look"], road["overgrown"]
        if b != a:
            x = self.r.uniform(620, 800)
            t.blend([(x + 60, -60), (1500, -60), (1500, 960), (x - 50, 960), (x + 40, 560), (x - 30, 260)], b, 60)
        if self.look == "forbidden":
            # The light goes out of the ground around the middle.
            t.blend([(470, 250), (760, 180), (1010, 270), (1060, 520), (900, 690), (600, 680), (430, 480)], "under", 130)
        sway = {"passable": 45, "devotable": 24, "forbidden": 120}[self.look] * (1.9 if self.old else 1)
        if road["name"] == "The Straight":
            sway = 0
        base = self.r.uniform(430, 500)
        xs = [-12, 90, 300, 520, 720, 930, 1150, 1350, 1452]
        ys = [base + sway * math.sin(i * 1.9 + seed) * (0.35 if i in (0, 1, 7, 8) else 1) for i in range(len(xs))]
        self.q = np.array(mapkit.smooth(list(zip(map(float, xs), ys))))
        self.feature, self.water = ROADS[self.id], None

    def y(self, x):
        return road_y(self.q, x)

    def beside(self, x, off):
        return x, self.y(x) + off

    def build(self, a, b):
        t = self.t
        for f in self.feature:
            if f[0] in GROUND:
                GROUND[f[0]](self, *f[1:])
        if not any(f[0] == "lake" for f in self.feature):
            t.road([tuple(p) for p in self.q[::8]] + [tuple(self.q[-1])], 15 if self.look == "forbidden" else 18 if self.old else 25, "road", "lost" if self.old else "kept")
        for f in self.feature:
            if f[0] not in GROUND:
                THINGS[f[0]](self, *f[1:])
        self.sides()
        for land, (x0, x1) in ((a, (10, 690)), (b, (750, 1430))):
            self.grow(land, x0, x1)
        return t

    def sides(self):
        """What lines the road says what kind of road it is."""
        t, r = self.t, self.r
        dry = lambda x, y: t.free(x, y, 9)
        lake = any(f[0] == "lake" for f in self.feature)
        if lake:
            return
        if self.look == "passable" and not self.old:
            for x in range(150, 1400, 250):
                p = self.beside(x, -34)
                if dry(*p):
                    t.post(*p, 30, lamp=1)
            for x0, x1, off in ((180, 420, 42), (980, 1240, 42)):
                line = [self.beside(x, off) for x in np.linspace(x0, x1, 7)]
                if all(dry(*p) for p in line):
                    t.fence(line, 16, 10)
            for x in (110, 1330):
                p = self.beside(x, 34)
                if dry(*p):
                    t.post(*p, 26, 3, sign="#b98a58")
        elif self.look == "devotable":
            # Pale stones all along, and lamps where people stop.
            for x in range(120, 1400, 62):
                for off in (-27, 27):
                    p = self.beside(x + off * 0.5, off)
                    if dry(*p):
                        t.rock(*p, 4.5, "#e6dfd2")
            for x in (590, 850):
                for off in (-44, 44):
                    p = self.beside(x, off)
                    if dry(*p):
                        t.post(*p, 34, 3, "#8d8784", lamp=1)
        elif self.look == "forbidden":
            # Ropes with pale rags hang beside the way in, never across it.
            for x in (210, 1230):
                for off in (-40, 40):
                    p, q = self.beside(x - 70, off), self.beside(x + 70, off)
                    if dry(*p) and dry(*q):
                        t.post(*p, 30, 3, "#3a2c30")
                        t.post(*q, 24, 3, "#3a2c30")
                        t.rope(p, q, 29, 23, 8, ["#cfc6bb", "#a9a09c"], size=8, cloth=True, n=5)
            for x in range(330, 1180, 105):
                for off in (-58, 60):
                    p = x + r.uniform(-25, 25), 0
                    p = self.beside(p[0], off + r.uniform(-16, 16))
                    if dry(*p):
                        t.tree(*p, r.uniform(26, 36), "bare", "tired")
            for _ in range(16):
                p = self.beside(r.uniform(260, 1200), r.choice([-1, 1]) * r.uniform(28, 60))
                if dry(*p):
                    t.rock(*p, r.uniform(6, 12), "#5b5058")
        if self.old:
            for _ in range(9):
                p = self.beside(r.uniform(200, 1260), r.uniform(-26, 26))
                t.rock(*p, r.uniform(4, 7), "#8d8784")

    def grow(self, land, x0, x1):
        t, r = self.t, self.r
        part = [(x0, 20), (x1, 20), (x1, 880), (x0, 880)]
        if land == "saltglass":
            for _ in range(7):
                x, y = r.uniform(x0 + 90, x1 - 90), r.uniform(70, 830)
                if abs(y - self.y(x)) > 75:
                    t.dune([(x - 95, y + 8), (x - 30, y - 15), (x + 40, y - 9), (x + 95, y + 12)], 30)
        elif land == "tiredhills":
            for _ in range(14):
                x, y = r.uniform(x0 + 60, x1 - 60), r.uniform(90, 850)
                if abs(y - self.y(x)) > 85 and t.free(x, y - 10, 50):
                    z = r.uniform(44, 72)
                    t.mound(x, y, z, z * 0.55)
        elif land == "windthrow":
            for _ in range(16):
                x, y = r.uniform(x0 + 30, x1 - 120), r.uniform(50, 850)
                if t.free(x + 45, y - 10, 46) and abs(y - self.y(x + 40)) > 48:
                    t.log((x, y), (x + 92, y - 24), 9, "#85654a")
        elif land == "terraces":
            for x in np.arange(x0 + 50, x1, 128):
                t.peak(x + r.uniform(-20, 20), r.uniform(95, 130), r.uniform(85, 120), r.uniform(90, 125))
        n, kinds, pals = GROWS[land]
        t.scatter(int(n * (1.25 if self.old else 1) * (0.7 if self.look == "forbidden" else 1)), part, (20, 34), kinds, pals, clump=-1.2 if n > 60 else None)


# ---- ground that has to lie below the road
def river(w, x=720, wide=RIVER, broken=False):
    """Water across the road, with a bridge over it."""
    t = w.t
    lean = w.r.uniform(-40, 40)
    line = [(x - lean, -30), (x + 22, 150), (x - 8, 340), (x + 6, w.y(x)), (x + lean, 700), (x + lean * 1.5, 930)]
    t.water(line, wide)
    w.water = (x, wide)
    a, b = x - wide / 2 - 16, x + wide / 2 + 18
    t.bridge((a, w.y(a)), (b, w.y(b)), 30, 3 if broken else 8, "#7c5a3e" if broken else "#9a6c42", rail=not broken)


def stream(w, x=720):
    river(w, x, 42)


def lake(w):
    """One long bridge, from shore to shore."""
    t = w.t
    t.water([(95, -40), (1340, -40), (1392, 300), (1362, 560), (1400, 940), (70, 940), (120, 620), (78, 330)], lake=True, flow=0.05)
    y = w.y(720)
    w.q = np.array([(x, y) for x in np.linspace(-12, 1452, 200)])
    t.road([(-12, y), (66, y), (104, y)], 25)
    t.road([(1352, y), (1400, y), (1452, y)], 25)
    n = 9
    xs = np.linspace(84, 1378, n + 1)
    for i in range(n):
        t.bridge((xs[i], y), (xs[i + 1], y), 32, 3)


def above(w, drop=70, pal="rock"):
    """A cliff looks down on the road."""
    w.t.cliff([(-20, 150), (200, 128), (430, 160), (720, 120), (980, 152), (1240, 118), (1460, 150)], [drop * k for k in (1, 1.1, 0.9, 1.15, 1, 1.1, 0.9)], pal)


def below(w, drop=90, pal="rock"):
    """The road runs along the edge of a drop."""
    w.t.cliff([(x, w.y(x) + 62 + 10 * math.sin(x / 90)) for x in range(-20, 1470, 124)], drop, pal)


def rest(w, rx=92, pal="stone", rings=2, x=720):
    """A round place to stop at, halfway."""
    w.t.plaza(x, w.y(x), rx, None, pal, rings)


def fields(w, pal="soil", crop=None):
    for x0, x1, y0 in ((160, 480, 620), (900, 1260, 90)):
        w.t.field([(x0, y0), (x1, y0 - 8), (x1 + 6, y0 + 120), (x0 - 8, y0 + 126)], pal, 3, 12, crop)


GROUND = dict(river=river, stream=stream, lake=lake, above=above, below=below, rest=rest, fields=fields)


# ---- what the tale of a road is about
def put(w, what, x, off, *a, **k):
    getattr(w.t, what)(*w.beside(x, off), *a, **k)


def line(w, what, xs, off, *a, **k):
    for i, x in enumerate(xs):
        put(w, what, x, off if i % 2 == 0 or k.pop("one", False) else -off, *a, **k)


def lamps(w, n=12):
    for x in np.linspace(140, 1300, n):
        for off in (-36, 36):
            p = w.beside(x, off)
            if w.t.free(*p, 6):
                w.t.post(*p, 26, 2.6, "#4b3428", lamp=1)


def ribbons(w, cols):
    """Lines of ribbons between posts, high over the road's edges."""
    for off in (-52, 52):
        xs = np.linspace(440, 1000, 6)
        ps = [w.beside(x, off) for x in xs]
        for p in ps:
            w.t.post(*p, 42, 3, "#8a6a44")
        for i in range(5):
            w.t.rope(ps[i], ps[i + 1], 41, 41, 10, cols[i % len(cols):] + cols[: i % len(cols)], size=9, cloth=True, n=8)


def queue(w, cols):
    for i, x in enumerate(range(700, 1340, 34)):
        put(w, "brolly", x, -30 + (i * 7) % 9, 12, cols[i % len(cols)], 20)


def heap(w, x, off, n=9, c="#a9a6a4"):
    """A cairn that everyone adds a stone to."""
    for i in range(n):
        a = i * 2.4
        put(w, "rock", x + math.cos(a) * 4 * math.sqrt(i) * 1.6, off + math.sin(a) * 3 * math.sqrt(i) * 1.3, 8 - i * 0.4, c)


def hives(w):
    for x, off in ((380, 48), (470, -52), (900, 50), (1010, -50), (1100, 54)):
        put(w, "box", x, off, 26, 18, 16, "#a87a4c", 8)
        put(w, "cone", x, off - 1, 9, 12, "#d9b24a", None, 16, False)


def bones(w):
    for x, off, d in ((360, -70, 1), (560, 66, -1), (830, -62, 1), (1030, 70, -1)):
        for i in range(6):
            a = w.beside(x + i * 15, off)
            w.t.rope((a[0], a[1] - 16), (a[0] + 4, a[1] + 16), 4, 4, -22 + abs(i - 2.5) * 4, None, w=3.2, c="#eadfca")


def buried(w, n=6):
    for i in range(n):
        x = 300 + i * 160
        put(w, "sunk", x, (64 if i % 2 else -66), 34, ["teal", "red", "plum"][i % 3], w.r.uniform(-16, 16))


def planks(w):
    """Boats and lights along the long bridge."""
    y = w.y(720)
    for i, x in enumerate((210, 380, 560, 760, 930, 1120, 1260)):
        w.t.boat(x, y + (110 if i % 2 else -130) + 30 * math.sin(i * 2), 40, 12 * (-1) ** i, ["#c8432f", "#e0a030", "#2e7f8c"][i % 3], sail=["#f0e3c8", None, "#d8452e"][i % 3])
    for i, (x, dy) in enumerate(((330, 260), (1080, -250), (700, 300))):
        w.t.island(x, y + dy, 62, hh=14)
        w.t.tree(x - 14, y + dy, 24, "round", "leaf")
        w.t.tree(x + 20, y + dy + 8, 19, "round", "meadow")


THINGS = dict(put=put, lamps=lamps, ribbons=ribbons, queue=queue, heap=heap, hives=hives, bones=bones, buried=buried, planks=planks)
SKY, BRIGHT = ["#f0e3c8", "#3f8a86", "#e0a63c"], [("#e0a030", "#f4ead0"), ("#3f9a9c", "#f4ead0"), ("#7d4a8c", "#e9dcc0")]
INN = dict(L=54, Wd=36, h=28, r=22)

ROADS = {
    "ashmere-marrowby": [("river",), ("rest", 74, "stone", 2, 560), ("lamps", 15), ("put", "statue", 560, -30, 30, 2)],
    "ashmere-noonstead": [("stream",), ("fields",), ("put", "table", 420, 52, 50, 0), ("put", "table", 1020, -46, 50, 0)],
    "ashmere-quayle": [("river", 960), ("put", "boat", 960, 130, 60, 80, "#8a5a3a", None, True), ("put", "boat", 975, -150, 56, 84, "#2e7f8c", None, True), ("put", "box", 820, -52, 40, 24, 16, "#a87a4c")],
    "ashmere-tangle": [("put", "post", 420, -30, 40, 3, "#5d4232", None, "#d8c09a"), ("put", "post", 640, 30, 40, 3, "#5d4232", None, "#d8c09a"), ("put", "post", 900, -30, 40, 3, "#5d4232", None, "#d8c09a"), ("put", "book", 720, 62)],
    "cupfall-marrowby": [("stream", 720), ("put", "boat", 600, 70, 44, 20, "#85654a"), ("put", "boat", 850, -76, 40, -30, "#7a5a40")],
    "cupfall-mirrim": [("put", "mirror", 720, -74, 24, 44), ("put", "mirror", 500, 92, 17, 32), ("put", "mirror", 960, 96, 17, 32)],
    "cupfall-quayle": [("stream", 860), ("put", "drum", 420, -52, 10, 15, "#8a5a3a", "#b98a58"), ("put", "drum", 448, -46, 10, 15, "#8a5a3a", "#b98a58"), ("put", "drum", 434, -62, 10, 15, "#a87a4c", "#b98a58"), ("put", "house", 1120, -90, 50, 34, 26, 20, 4, "wood", "brown")],
    "cupfall-sift": [("above", 76, "rockbrown"), *[("put", "well", x, 52 if i % 2 else -52, 13, i == 3) for i, x in enumerate((270, 400, 540, 690, 830, 980, 1120))]],
    "eavesdeep-larkspire": [("put", "tower", 720, -96, 16, 62, None, 0, "stone", True), ("put", "box", 620, 76, 60, 12, 12, "#8d8784", 12)],
    "eavesdeep-rootover": [("put", "rootball", 560, -86, 30, "#5c3c2e", False), ("put", "rootball", 900, 90, 32, "#5c3c2e", False)],
    "eavesdeep-tenley": [("above",), ("put", "chair", 700, -40), ("put", "chair", 740, 44)],
    "goldmere-larkspire": [("river",), ("put", "statue", 560, -48, 36, 0), ("put", "statue", 880, -48, 36, 3), ("put", "post", 480, -40, 46, 3, "#c98a24", 1)],
    "goldmere-merrin": [("put", "house", 420, -92, 54, 36, 28, 22, 0, "cream", "red"), ("put", "house", 1010, -92, 54, 36, 28, 22, 0, "pink", "teal"), ("put", "bed", 300, 60, 42), ("put", "bed", 620, -64, 42), ("put", "bed", 800, 64, 46), ("put", "bed", 1180, 62, 42)],
    "highbrook-honeyfold": [("fields", "soil", None), ("put", "table", 720, 58, 60, 0), ("put", "sledge", 560, -70, 40, 24, "thatch", "wood")],
    "highbrook-lowbrook": [("river", 720, 110, True), ("put", "post", 636, -34, 30, 3, "#3a2c30", None, "#8a8078"), ("put", "boat", 690, 190, 50, 70, "#4b4050"), ("put", "rock", 830, 50, 16, "#8a8078")],
    "highbrook-mendwell": [("river", 760), ("put", "sledge", 520, -66, 36, 22, "teal", "cream"), ("put", "wheel", 660, 96, 26)],
    "highbrook-noonstead": [("rest", 86, "stone", 2), ("put", "rock", 720, -30, 19, "#a9a6a4"), ("put", "bow", 720, 64, 4, 14)],
    "honeyfold-mendwell": [("river", 780), ("put", "table", 420, 52, 60, 0), ("put", "stall", 1060, -64, 50, 0, ("#d8452e", "#f4ead0"))],
    "honeyfold-merrin": [("above",), ("rest", 92, "stone", 2), ("ribbons", ["#f0e3c8", "#d98a9a", "#7fae6a", "#8fb2cc"]), ("put", "bed", 640, -76, 40), ("put", "bed", 800, 76, 40)],
    "honeyfold-noonstead": [("hives",), ("put", "sledge", 720, 74, 36, 22, "moss", "wood")],
    "honeyfold-plumb": [("fields",), ("put", "bed", 1060, 36, 16)],
    "honeyfold-twain": [("stream", 640), ("put", "house", 480, -76, 36, 28, 24, 18, 0, "white", "red"), ("put", "house", 850, -76, 36, 28, 24, 18, 0, "sky", "blue"), ("put", "banner", 480, 44, 40, "#c8432f", 16), ("put", "banner", 850, 44, 40, "#4b6fae", 16)],
    "kingsrest-plumb": [("stream", 1000), ("queue", BRIGHT), ("put", "stall", 560, -66, 50, 0, ("#7d4a8c", "#e9dcc0")), ("put", "pot", 640, 54, 10, True)],
    "kingsrest-sevenbridge": [("rest", 80, "stone", 2, 620), ("put", "statue", 620, -26, 56, 1), ("put", "banner", 560, 40, 46, "#7d4470", 16), ("put", "banner", 680, 40, 46, "#7d4470", 16)],
    "sevenbridge-tangle": [("lake",), ("planks",)],
    "larkspire-highcrown": [("put", "tower", 430, -70, 15, 56, "plum", 28, "white"), ("put", "tower", 1000, -70, 15, 56, "plum", 28, "white"), ("put", "pot", 720, 40, 9, False, "#5b4a40", "#d9a84a")],
    "kingsrest-twain": [("below", 46, "rock"), ("put", "drum", 620, -46, 12, 14, "#7d4470", "#a9a09c"), ("put", "drum", 840, 34, 12, 14, "#4b6fae", "#a9a09c"), ("put", "banner", 720, -56, 44, "#8a8078", 16)],
    "larkspire-mendwell": [("above",), ("rest", 78, "stone", 3), ("put", "statue", 720, -24, 40, 2)],
    "lowbrook-mendwell": [("above", 90), ("below", 96), ("put", "box", 560, -46, 44, 30, 24, "#8d6442", 6)],
    "lowbrook-tenley": [("stream", 760), ("lamps", 5)],
    "marrowby-rootover": [("stream", 520), ("put", "sledge", 880, 66, 36, 22, "brown", "wood"), ("put", "rootball", 1010, -80, 30, "#5c3c2e", False)],
    "marrowby-tenley": [("stream", 900), ("rest", 74, "stone", 2, 600), ("put", "post", 575, -30, 32, 4, "#8a6a44", 1), ("put", "post", 575, 32, 32, 4, "#8a6a44", 1), ("put", "chair", 640, -40)],
    "merrin-twain": [("above",), *[("put", "bed", x, 62 if i % 2 else -62, 30) for i, x in enumerate((420, 560, 700, 850, 1000))], ("put", "house", 720, -120, 36, 40, 36, 24, 90, "pink", "red")],
    "mirrim-ochrelle": [("put", "tent", 480, -84, 28, 46), ("put", "cone", 1000, -80, 28, 28, "#b6a04e", "#a8442e", 18)],
    "mirrim-sift": [("above", 76, "rockbrown"), ("buried", 6)],
    "noonstead-plumb": [("fields",), ("put", "post", 720, -36, 50, 4, "#8a6a44", None, "#e0c070"), ("put", "table", 760, 54, 50, 0)],
    "ochrelle-quayle": [("river", 980), ("put", "drum", 620, -56, 16, 20, "#3f9a7c", "#d8452e"), ("put", "boat", 990, 150, 56, 82, "#c8432f", "#f0e3c8"), ("put", "drum", 800, 56, 14, 18, "#d9a84a", "#4b6fae")],
    "ochrelle-tangle": [("put", "drum", 560, 50, 13, 16, "#3f7a6c", "#8a8078"), ("put", "drum", 860, -50, 13, 16, "#3f7a6c", "#8a8078"), ("put", "banner", 720, -48, 40, "#5c7a50", 15)],
    "oldthanks-rootover": [("rest", 84, "stone", 2), ("heap", 720, -24, 11), *[("put", "statue", 560 + i * 46, -70, 34, i) for i in (0, 1, 6, 7)]],
    "oldthanks-sift": [("above", 70, "rockrose"), ("heap", 500, -48, 7), ("heap", 760, 50, 9), ("heap", 1010, -46, 7)],
    "quayle-tangle": [("put", "stall", 480, -66, 50, 0, ("#3f9a9c", "#f4ead0")), ("put", "stall", 560, -66, 50, 0, ("#e0a030", "#f4ead0")), ("put", "table", 900, 54, 60, 0), ("put", "boat", 1040, -70, 46, 10, "#7d4a8c")],
    "rootover-sift": [("bones",), ("put", "boat", 690, 92, 56, 30, "#8a7a68")],
    "rootover-tenley": [("above",), ("rest", 82, "stone", 2), ("heap", 720, -26, 14, "#c6beb0")],
}


def sheet(road, lands):
    w = Way(road, lands)
    return w.id, w.build(lands[road["a"]], lands[road["b"]])
