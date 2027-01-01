#!/usr/bin/env python3
"""Writes game/app/data/looks.json: what every townsperson looks like.

    python3 scripts/looks.py <shared project files> game/app/data

Every person has a painting, and every painting was made by a short program that
says who is broad or small, old or young, and what they wear. This reads those
programs, so that people look like their paintings. It keeps shapes and colours
only: no names of people, and nothing one could read a secret from."""
import ast
import glob
import json
import os
import re
import sys

SHARED = sys.argv[1]
PEOPLE = json.load(open(f"{SHARED}/game-design/people/people.json"))["towns"]
ART = f"{SHARED}/concept-art/round-10/source"
# How many cloths are dyed for everybody together.
CLOTHS = 36

# What people hold, by words in their description and by what their painting shows.
HOLDS = [
    ("broom", r"\bbroom|sweep"), ("ladle", r"ladle|spoon\b|soup|\bstir"), ("lantern", r"lantern|lamp|candle"), ("bucket", r"bucket|pail"),
    ("net", r"\bnet\b"), ("basket", r"basket|mushroom|berries|apples|eggs"), ("hammer", r"hammer|mallet|chisel|nails|trowel"), ("scythe", r"scythe|sickle|reaper"),
    ("spade", r"spade|shovel|digg"), ("ladder", r"ladder"), ("oar", r"\boars?\b|ferry|rower|paddle"), ("book", r"\bbook|ledger|notebook|librar|proofread|clerk"),
    ("paper", r"letter|paper|page|slip|map\b|list\b|ticket|stamp|envelope"), ("staff", r"\bstaff\b|stick\b|crook|cane\b|\bpole\b|shepherd"),
    ("sack", r"\bsack|\bbag\b|satchel|postman"), ("tray", r"\btray|plates?\b|\bpie|bread|cake"), ("flowers", r"flower|blossom|bouquet|herb"),
    ("cup", r"\bcup|\bmug|\btea\b|glass of|jug"), ("horn", r"\bhorn\b|pipe[rs]?\b|trumpet|flute"), ("rope", r"\brope"), ("brush", r"brush|paint"), ("fish", r"fish"),
]
CALLS = dict(broom="broom", lant="lantern", bucket="bucket", basket="basket", hammer="hammer", scythe="scythe", spade="spade", ladder="ladder", oars="oar", book="book",
             slate="paper", pole="staff", satchel="sack", tray2="tray", bloom="flowers", cup="cup", horn="horn", rope="rope", fish="fish")
HATS = dict(wide="brim", flatcap="cap", roundcap="round", kerchief="kerchief", helmet="helmet", crown="crown")

# Noonstead was painted before the others, so its nine are described by hand.
NOONSTEAD = {
    "Old blacksmith": dict(male=1, weight=.6, muscle=.95, skin="tan", hair="long", hc="grey", top="#6f9a6a", skirt="#4a4f6a", apron="#7a4a34", beard="long", eye="#5f8a9a", old=1, hold="hammer"),
    "Cobbler": dict(toon=1, male=1, weight=.6, muscle=.4, skin="rosy", hair="wild", hc="white", bald=1, top="#d8a83a", skirt="#4f6f9a", apron="#a8683a", beard="moustache", glasses=1, old=1, hold="boot"),
    "Pie maker": dict(toon=1, male=0, weight=.7, muscle=.3, skin="rosy", hair="bun", hc="copper", top="#c8503c", skirt="#3f5f9a", gown=1, apron="#fbf0d8", bib=1, mouth="grin", hold="pie"),
    "Clock mender": dict(toon=1, male=0, weight=.35, muscle=.3, skin="brown", hair="bob", hc="plum", top="#a83a4f", skirt="#e8dcc8", trousers="#3f5f9a", hat=["goggles", "#c8a040"], mouth="smile", hold="clock"),
    "Bell ringer": dict(male=1, weight=.5, muscle=.8, skin="olive", hair="crop", hc="dark", top="#8a3f5a", skirt="#4a4f6a", hat=["round", "#c8a040"], beard="short", eye="#6a5a3a", hold="rope"),
    "Sweeper": dict(toon=1, male=0, weight=.5, muscle=.3, skin="rosy", hair="curl", hc="grey", top="#2f8a7a", skirt="#7a3f7a", gown=1, apron="#fbf0d8", bib=1, hat=["kerchief", "#4467a2"], old=1, mouth="smile", hold="broom"),
    "Tailor": dict(male=0, weight=.25, muscle=.3, skin="fair", hair="short", hc="black", top="#f0e4cc", vest="#2f7a84", skirt="#5a4a9a", gown=1, scarf="#e8c040", eye="#4a8ab8", mouth="calm", hold="scissors"),
    "Baker": dict(male=1, weight=.6, muscle=.5, skin="fair", hair="short", hc="brown", top="#5f9ac8", skirt="#6a5a5a", apron="#fbf0d8", bib=1, hat=["chef", "#fbf4ec"], beard="moustache", eye="#4a8ab8", hold="tray"),
    "Ploughman": dict(male=1, weight=.4, muscle=.7, skin="tan", hair="short", hc="brown", top="#f0e4cc", skirt="#f0e4cc", trousers="#4f6f9a", brace="#7a4a34", scarf="#2f7a84", hat=["brim", "#e0b048"], eye="#5f8a5a", hold="spade"),
}

# The twelve one can play, after their paintings.
HEROES = {
    "fighter": dict(toon=1, male=1, weight=.5, muscle=.6, skin="rosy", hair="short", hc="brown", top="#efe2c6", skirt="#efe2c6", trousers="#3a3656", belt=1, mouth="grin"),
    "helper": dict(toon=1, male=0, weight=.4, muscle=.4, skin="rosy", hair="short", hc="copper", top="#efe2c6", skirt="#efe2c6", gown=1, hat=["hood", "#c9ae86"], belt=1, mouth="grin"),
    "traveller": dict(toon=1, male=1, weight=.4, muscle=.5, skin="brown", hair="short", hc="dark", top="#efe2c6", skirt="#efe2c6", trousers="#3a3656", hat=["brim", "#7c5b47"], brace="#7c5b47", belt=1, mouth="smile"),
    "warden": dict(male=0, weight=.4, muscle=.7, skin="fair", hair="long", hc="copper", top="#efe2c6", skirt="#883b50", trousers="#883b50", scarf="#cc533c", cape="#2c3c6a", belt=1, eye="#3f7fc0", brow=[-.2, .1], mouth="calm"),
    "linkbearer": dict(male=0, weight=.3, muscle=.4, skin="tan", hair="bob", hc="black", top="#3f6fb0", skirt="#6a4a94", hat=["hood", "#3f6fb0"], cape="#3f6fb0", belt=1, eye="#3f7fc0", brow=[-.1, -.1], mouth="calm"),
    "reckoner": dict(male=1, weight=.45, muscle=.6, old=1, skin="rosy", hair="short", hc="grey", top="#f5eddd", vest="#4a3a66", skirt="#f5eddd", gown=1, scarf="#a83a3a", hat=["top", "#4a3a66"], beard="short", belt=1, eye="#5a7a9a", brow=[-.3, -.3], mouth="calm"),
    "smith": dict(toon=1, male=1, weight=.75, muscle=.9, skin="rosy", hair="short", hc="copper", top="#476297", skirt="#3a3656", trousers="#3a3656", apron="#a8743c", bib=1, scarf="#cc533c", belt=1, brow=[.4, .5], mouth="smile"),
    "mender": dict(male=0, weight=.3, muscle=.3, skin="fair", hair="long", hc="white", top="#3f9a4a", skirt="#3f9a4a", gown=1, belt=2, eye="#4a9a7a", gaze=[0, -.2], mouth="calm"),
    "hearthkeeper": dict(toon=1, male=0, weight=.5, muscle=.5, skin="rosy", hair="long", hc="mint", top="#b83a3a", skirt="#f5eddd", trousers="#5a4a4a", apron="#f5eddd", scarf="#e0b048", belt=1, mouth="grin"),
    "bellringer": dict(male=0, weight=.35, muscle=.5, skin="fair", hair="long", hc="dark", top="#f5eddd", skirt="#4a7a84", gown=1, scarf="#e0b048", cape="#a83a3a", hat=["helmet", "#4fae98"], belt=1, eye="#3f9ab0", brow=[.1, .2], mouth="oh"),
    # Nobody to play: thin, sunburnt and under a hat too large for them.
    "nadir": dict(weight=.1, muscle=.35, wide=.9, skin="tan", hair="short", hc="straw", top="#e0cc9b", skirt="#ceae91", trousers="#a56a40", scarf="#c07696", vest="#8b3b4b", hat=["brim", "#f6eedf"], belt=1, eye="#85acb9", brow=[.3, .3], mouth="smile"),
    "storyteller": dict(male=0, weight=.4, muscle=.3, skin="tan", hair="long", hc="red", top="#f0e0c4", skirt="#b83a3a", gown=1, scarf="#e0b048", cape="#2f8a7a", hat=["witch", "#6a3f9a"], belt=1, eye="#a8702c", brow=[.1, .3], mouth="smirk"),
    "courier": dict(toon=1, male=0, weight=.35, muscle=.5, skin="brown", hair="bob", hc="straw", top="#c8402c", skirt="#c8402c", trousers="#3a4470", scarf="#e0a83c", hat=["brim", "#e8e4d4"], belt=1, mouth="grin"),
}


def value(node, default=None):
    try:
        return ast.literal_eval(node)
    except (ValueError, TypeError, SyntaxError):
        return default


def called(node):
    return getattr(node.func, "id", getattr(node.func, "attr", ""))


def look(fn, shared, words):
    """One person's look out of the program that painted them. `shared` holds the
    colours that a town's people have in common."""
    calls = [n for n in ast.walk(fn) if isinstance(n, ast.Call)]
    names = [called(c) for c in calls]
    who = next((c for c in calls if called(c) == "who"), None)
    args, keys = (who.args, {k.arg: k.value for k in who.keywords}) if who else ([], {})
    made = next((c for c in calls if called(c) == "body"), None)
    colours, face, skin, hair = {}, None, None, None
    out = dict(toon=0, male=0, muscle=.4, weight=.5)
    if who:
        bld = value(args[4], (.4, .5))
        out.update(toon=int(value(args[2]) == "toon"), male=value(args[3], 0), muscle=bld[0], weight=bld[1], wide=bld[2] if len(bld) > 2 else 1)
        out.update(child=value(keys.get("child"), 0) or 0, old=value(keys.get("old"), 0) or 0, hair=value(keys.get("hair"), "short") or "none")
        skin, hair = value(keys.get("skin"), "rosy"), value(keys.get("hc"), "brown")
        out["gown"] = int(value(keys.get("wear"), "tunic") == "gown")
        face = keys.get("face")
    elif made:
        b = [value(a) for a in made.args]
        k = {k.arg: value(k.value) for k in made.keywords}
        out.update(toon=int(b[0] == "toon"), male=int((b[1] or 0) > .5), muscle=b[2], weight=b[3], wide=k.get("wide") or 1, child=k.get("child") or 0)
        out["gown"] = int("gown" in names)
        p = next(c for c in calls if called(c) == "paint")
        rest = [value(a) for a in p.args if isinstance(a, ast.Constant)]
        kws = {k.arg: k.value for k in p.keywords}
        skin, hair = (rest + ["rosy", "brown"])[:2]
        out["old"] = value(kws.get("old"), 0) or 0
        face = kws.get("face")
        cut = next((value(k.value) for c in calls if called(c) == "hair" for k in c.keywords if k.arg == "L"), None)
        out["hair"] = "up" if "bun" in names else "short" if not cut or cut < .1 else "bob" if cut < .2 else "long"
    for d in ast.walk(fn):
        if isinstance(d, ast.Dict):
            for k, v in zip(d.keys, d.values):
                v = shared.get(getattr(v, "id", None), v)
                if isinstance(k, ast.Constant):
                    hexes = [n.value for n in ast.walk(v) if isinstance(n, ast.Constant) and isinstance(n.value, str) and re.fullmatch("#[0-9a-fA-F]{6}", n.value)]
                    if hexes and k.value not in colours:
                        colours[k.value] = hexes[0]
        if isinstance(d, ast.Call) and called(d) == "fromkeys" and len(d.args) == 2:
            hexes = [n.value for n in ast.walk(d.args[1]) if isinstance(n, ast.Constant) and isinstance(n.value, str) and re.fullmatch("#[0-9a-fA-F]{6}", n.value)]
            for name in value(d.args[0], []):
                if hexes:
                    colours.setdefault(name, hexes[0])
        if isinstance(d, ast.keyword) and d.arg and d.arg not in colours:
            hexes = [n.value for n in ast.walk(d.value) if isinstance(n, ast.Constant) and isinstance(n.value, str) and re.fullmatch("#[0-9a-fA-F]{6}", n.value)]
            if hexes and isinstance(d.value, (ast.Tuple, ast.Call)):
                colours[d.arg] = hexes[0]
    for d in ast.walk(face) if face is not None else []:
        if isinstance(d, ast.keyword) and d.arg in ("mouth", "col", "brow", "gaze"):
            v = value(d.value)
            if v is not None:
                out[{"col": "eye"}.get(d.arg, d.arg)] = v
    out["skin"] = skin if isinstance(skin, str) else "rosy"
    out["hc"] = hair if isinstance(hair, str) and not hair.startswith("#") else "brown"
    if out["old"] and isinstance(hair, str) and out["hc"] not in ("white", "grey"):
        out["hc"] = "grey"
    if "shirt" not in colours:
        print(fn.name, "has no shirt in", list(colours))
        colours["shirt"] = "#a8a4a0"
    out["top"] = colours["shirt"]
    out["skirt"] = colours.get("gown", colours["shirt"])
    for key, name in dict(trousers="trou", apron="apron", vest="vest", scarf="scarf", cape="cape", brace="brace").items():
        if name in colours:
            out[key] = colours[name]
    if "mantle" in colours:
        out["cape"] = colours["mantle"]
    out["bib"] = int("bib" in colours)
    hats = [kind for call, kind in HATS.items() if call in names]
    if hats:
        out["hat"] = [hats[0], colours.get("kerchief", colours.get("hat", out["top"]))]
    out["beard"] = "long" if "whiskers" in names and any(called(c) == "whiskers" and any(k.arg == "L" and (value(k.value) or 0) > .07 for k in c.keywords) for c in calls) else "short" if "whiskers" in names else "moustache" if "moust" in names else ""
    out["glasses"] = int("glasses" in names)
    if "bun" in names:
        out["hair"] = "bun"
    if "braid" in names:
        out["hair"] = "braid"
    # Only what is in the painting, or in the first words written about somebody.
    held = [thing for call, thing in CALLS.items() if call in names]
    said = [thing for thing, sign in HOLDS if re.search(sign, words.lower())]
    both = [h for h in said if h in held] or said[:1] or held[:1]
    out["hold"] = both[0] if both else ""
    return out


def near(a, b):
    rgb = lambda c: [int(c[i:i + 2], 16) for i in (1, 3, 5)]
    (r, g, bl), (r2, g2, b2) = rgb(a), rgb(b)
    m = (r + r2) / 2
    return (2 + m / 256) * (r - r2) ** 2 + 4 * (g - g2) ** 2 + (2 + (255 - m) / 256) * (bl - b2) ** 2


# Two who stand somewhere only for a quest.
GUESTS = {
    ("honeyfold", "Treasure hunter"): dict(male=1, weight=.35, muscle=.5, skin="tan", hair="wild", hc="dark", top="#a8683a", vest="#2f7a84", skirt="#3a3656", trousers="#3a3656", cape="#7a4a34", scarf="#c8503c", hat=["brim", "#7c5b47"], beard="short", eye="#6a5a3a", brow=[-.2, .2], mouth="smirk"),
    ("plumb", "Clerk"): dict(toon=1, male=0, weight=.35, muscle=.3, skin="fair", hair="bun", hc="grey", top="#4b6fae", skirt="#3a3656", gown=1, scarf="#f0e4cc", glasses=1, mouth="calm", hold="paper"),
}

towns = {"noonstead": {role: dict(d) for role, d in NOONSTEAD.items()}}
for town, t in PEOPLE.items():
    source, program = {}, ast.parse(open(f"{ART}/t_{town}.py").read()).body
    shared = {t.id: a.value for a in program if isinstance(a, ast.Assign) for t in a.targets if isinstance(t, ast.Name)}
    for fn in program:
        if isinstance(fn, ast.FunctionDef):
            done = [value(c.args[1]) for c in ast.walk(fn) if isinstance(c, ast.Call) and called(c) == "finish"]
            done += [value(c.args[0]) for c in ast.walk(fn) if isinstance(c, ast.Call) and called(c) == "who"]
            source[next((d for d in done if d), fn.name)] = fn
    for p in t["people"]:
        name = re.sub(r"^(old|big) ", "", p["name"].lower()).strip()
        fn = source.get(name) or source.get(name.replace(" ", "-")) or source.get(name.split()[0]) or source.get(name.split()[-1])
        if not fn:
            sys.exit(f"{town}: no painting of {p['name']}")
        towns.setdefault(town, {})[p["role"]] = look(fn, shared, f"{p['role']}. {p['look']}")

for (town, role), d in GUESTS.items():
    towns.setdefault(town, {}).setdefault(role, dict(d))

# Everybody's cloth comes from a few dyed rolls, so that the phone's memory holds them.
CLOTH = ["top", "skirt", "trousers", "apron", "vest", "scarf", "cape", "brace"]
used = [d[k] for t in [*towns.values(), HEROES] for d in t.values() for k in CLOTH if k in d] + [d["hat"][1] for t in [*towns.values(), HEROES] for d in t.values() if "hat" in d]
rolls = [max(set(used), key=used.count)]
while len(rolls) < CLOTHS:
    rolls.append(max(used, key=lambda c: min(near(c, r) for r in rolls)))
for _ in range(12):
    heaps = [[c for c in used if min(range(CLOTHS), key=lambda i: near(c, rolls[i])) == k] for k in range(CLOTHS)]
    rolls = ["#%02x%02x%02x" % tuple(sum(int(c[i:i + 2], 16) for c in h) // len(h) for i in (1, 3, 5)) if h else r for h, r in zip(heaps, rolls)]
dye = lambda c: min(range(CLOTHS), key=lambda i: near(c, rolls[i]))

# Who waits with an errand on a safe road. They wear what is dyed already, so nobody in a town changes.
M = dict(male=1)
ROADSIDE = {
    "ashmere-noonstead": ("Odo", dict(M, weight=0.35, muscle=0.3, skin="fair", hair="short", hc="grey", old=1, top="#5c988c", skirt="#4f4c5a", trousers="#4f4c5a", scarf="#d8dfe9", mouth="calm", glasses=1)),
    "ashmere-quayle": ("Tilly", dict(toon=1, weight=0.4, muscle=0.5, skin="tan", hair="braid", hc="copper", top="#f6eedf", vest="#4467a2", skirt="#7d5e4b", trousers="#7d5e4b", mouth="oh", hold="paper")),
    "cupfall-quayle": ("Gregor", dict(M, toon=1, weight=0.85, muscle=0.8, wide=1.1, skin="rosy", hair="short", hc="red", beard="short", top="#dc9a3c", skirt="#784c37", trousers="#784c37", brace="#3a395c", mouth="oh")),
    "goldmere-larkspire": ("Amelie", dict(weight=0.35, muscle=0.3, skin="fair", hair="bun", hc="straw", top="#3a395c", skirt="#3a395c", gown=1, apron="#f6eedf", bib=1, hat=["cap", "#f6eedf"], eye="#5a7a9a", mouth="worry", hold="bucket")),
    "goldmere-merrin": ("Lucien", dict(M, weight=0.25, muscle=0.3, skin="olive", hair="crop", hc="black", beard="moustache", top="#f6eedf", vest="#8b3b4b", skirt="#3a395c", trousers="#3a395c", brow=[0.5, 0.2], mouth="smirk", hold="tray")),
    "highbrook-honeyfold": ("Hilda", dict(weight=0.55, muscle=0.5, skin="old", hair="bun", hc="white", old=1, top="#829b5c", skirt="#56605e", gown=1, scarf="#dc9a3c", hat=["kerchief", "#dc9a3c"], eye="#6a8a4a", mouth="calm", hold="staff")),
    "highbrook-mendwell": ("Pavel", dict(M, toon=1, weight=0.3, muscle=0.4, skin="fair", hair="wild", hc="straw", top="#ebdec6", skirt="#a56a40", trousers="#a56a40", apron="#f6eedf", bib=1, mouth="grin", hold="sack")),
    "honeyfold-mendwell": ("Greta", dict(toon=1, weight=0.65, muscle=0.5, skin="rosy", hair="curl", hc="brown", top="#e8607e", skirt="#54815e", gown=1, apron="#e0cc9b", mouth="wobble", hold="basket")),
    "honeyfold-plumb": ("Quentin", dict(M, weight=0.12, muscle=0.25, skin="fair", hair="short", hc="dark", top="#a5a2a6", skirt="#606987", trousers="#606987", brace="#3a395c", glasses=1, brow=[-0.3, -0.3], mouth="calm", hold="rope")),
    "honeyfold-twain": ("Beata", dict(weight=0.6, muscle=0.6, skin="tan", hair="long", hc="red", top="#cc543d", skirt="#7d5e4b", gown=1, vest="#54815e", hat=["brim", "#e9b94f"], mouth="smirk", hold="staff")),
    "kingsrest-plumb": ("Ottokar", dict(M, weight=0.5, muscle=0.3, skin="old", hair="long", hc="grey", beard="long", old=1, top="#805a8f", skirt="#4f4c5a", trousers="#4f4c5a", brow=[0.5, 0.5], hold="paper")),
    "sevenbridge-tangle": ("Merete", dict(toon=1, weight=0.4, muscle=0.45, skin="fair", hair="short", hc="copper", top="#3f828a", skirt="#4467a2", trousers="#4467a2", apron="#a5a2a6", bib=1, mouth="smirk", hold="brush")),
    "larkspire-highcrown": ("Ambrose", dict(M, weight=0.35, muscle=0.35, skin="brown", hair="crop", hc="black", beard="short", top="#793d6e", skirt="#3a395c", trousers="#3a395c", cape="#793d6e", hat=["brim", "#3a395c"], brow=[0.5, 0.1], mouth="smirk")),
    "lowbrook-tenley": ("Ilona", dict(weight=0.35, muscle=0.3, skin="olive", hair="long", hc="dark", top="#49577e", skirt="#49577e", gown=1, scarf="#e9b94f", eye="#8a6a3a", mouth="calm", hold="lantern")),
    "noonstead-plumb": ("Hugo", dict(M, toon=1, weight=0.2, muscle=0.5, skin="deep", hair="crop", hc="black", top="#e9b94f", skirt="#598bb6", trousers="#598bb6", mouth="grin")),
    "ochrelle-quayle": ("Kesi", dict(weight=0.55, muscle=0.5, skin="deep", hair="up", hc="black", top="#ca7e46", skirt="#3f828a", gown=1, scarf="#e8607e", eye="#6a4a3a", mouth="smile")),
    "quayle-tangle": ("Dario", dict(M, weight=0.4, muscle=0.6, skin="olive", hair="wild", hc="dark", beard="short", top="#f6eedf", vest="#bc3b33", skirt="#56605e", trousers="#56605e", belt=1, mouth="smirk")),
    "ashmere-marrowby": ("Irma", dict(toon=1, weight=0.6, muscle=0.35, skin="old", hair="curl", hc="white", old=1, top="#c07696", skirt="#8b3b4b", gown=1, apron="#e0cc9b", mouth="smile", hold="basket")),
    "highbrook-noonstead": ("Anders", dict(M, weight=0.5, muscle=0.6, skin="tan", hair="short", hc="grey", beard="short", old=1, top="#7f859b", skirt="#7d5e4b", trousers="#7d5e4b", vest="#7d5e4b", brow=[0.3, 0.3], mouth="calm")),
    "honeyfold-merrin": ("Coralie", dict(weight=0.45, muscle=0.3, skin="rosy", hair="bun", hc="grey", old=1, glasses=1, top="#c0add2", skirt="#805a8f", gown=1, cape="#f6eedf", mouth="calm")),
    "kingsrest-sevenbridge": ("Barend", dict(M, weight=0.45, muscle=0.35, skin="fair", hair="wild", hc="white", beard="moustache", glasses=1, old=1, top="#a56a40", skirt="#56605e", trousers="#56605e", hat=["brim", "#784c37"], brow=[-0.2, -0.2])),
    "larkspire-mendwell": ("Estelle", dict(weight=0.3, muscle=0.6, skin="brown", hair="bob", hc="black", top="#d8dfe9", skirt="#5c988c", trousers="#5c988c", scarf="#cc543d", brow=[0.6, 0.6], mouth="worry", hold="paper")),
    "marrowby-tenley": ("Jorunn", dict(weight=0.55, muscle=0.85, wide=1.06, skin="tan", hair="braid", hc="straw", top="#ae5347", skirt="#928064", trousers="#928064", belt=1, mouth="calm", hold="hammer")),
    "oldthanks-rootover": ("Tadeo", dict(M, toon=1, weight=0.6, muscle=0.4, skin="olive", hair="curl", hc="dark", beard="moustache", top="#829b5c", skirt="#ceae91", trousers="#ceae91", hat=["brim", "#e8607e"], mouth="smile", hold="flowers")),
    "rootover-tenley": ("Mikkel", dict(M, weight=0.6, muscle=1.0, wide=1.13, skin="tan", hair="crop", hc="copper", beard="long", top="#4467a2", skirt="#784c37", trousers="#784c37", brace="#784c37", mouth="smile")),
}
# The second one beside each road, and who comes along once a dangerous one is quiet.
SECOND = {
    "ashmere-noonstead": ("Mechtild", dict(weight=.45, muscle=.3, skin="fair", hair="bun", hc="grey", top="#4f4c5a", skirt="#606987", gown=1, apron="#e0cc9b", bib=1, glasses=1, mouth="calm")),
    "ashmere-quayle": ("Jip", dict(M, toon=1, weight=.2, muscle=.3, skin="brown", hair="curl", hc="dark", top="#ebdec6", skirt="#4467a2", trousers="#4467a2", scarf="#cc543d", mouth="oh", hold="paper")),
    "cupfall-quayle": ("Zelma", dict(toon=1, weight=.6, muscle=.7, skin="tan", hair="braid", hc="brown", top="#829b5c", skirt="#784c37", gown=1, belt=1, mouth="smirk", hold="sack")),
    "goldmere-larkspire": ("Leander", dict(M, weight=.2, muscle=.35, skin="rosy", hair="wild", hc="straw", top="#d8dfe9", vest="#8b3b4b", skirt="#3a395c", trousers="#3a395c", mouth="grin", hold="brush")),
    "goldmere-merrin": ("Oriana", dict(toon=1, weight=.7, muscle=.3, skin="fair", hair="curl", hc="copper", top="#f6eedf", skirt="#c07696", gown=1, apron="#f6eedf", mouth="wobble")),
    "highbrook-honeyfold": ("Fritjof", dict(M, weight=.3, muscle=.3, skin="fair", hair="short", hc="grey", beard="short", old=1, top="#829b5c", skirt="#7d5e4b", trousers="#7d5e4b", brow=[.4, .4], mouth="worry")),
    "highbrook-mendwell": ("Zdenka", dict(weight=.45, muscle=.5, skin="olive", hair="up", hc="black", top="#f6eedf", skirt="#a5a2a6", gown=1, scarf="#dc9a3c", apron="#f6eedf", bib=1, mouth="calm", hold="sack")),
    "honeyfold-mendwell": ("Vilmos", dict(M, weight=.55, muscle=.6, skin="tan", hair="crop", hc="grey", beard="moustache", old=1, top="#54815e", skirt="#784c37", trousers="#784c37", brace="#784c37", brow=[-.4, -.4])),
    "honeyfold-plumb": ("Ottfried", dict(M, toon=1, weight=.5, muscle=.3, skin="rosy", hair="wild", hc="white", old=1, top="#dc9a3c", skirt="#606987", trousers="#606987", hat=["brim", "#54815e"], mouth="smile")),
    "honeyfold-twain": ("Renske", dict(weight=.4, muscle=.45, skin="rosy", hair="braid", hc="straw", top="#4467a2", skirt="#8b3b4b", gown=1, apron="#f6eedf", hat=["kerchief", "#cc543d"], mouth="worry", hold="basket")),
    "kingsrest-plumb": ("Gundel", dict(weight=.65, muscle=.35, skin="old", hair="bun", hc="white", old=1, top="#606987", skirt="#4f4c5a", gown=1, cape="#829b5c", glasses=1, mouth="calm")),
    "sevenbridge-tangle": ("Sietse", dict(M, toon=1, weight=.3, muscle=.6, skin="tan", hair="short", hc="copper", top="#598bb6", skirt="#3f828a", trousers="#3f828a", mouth="grin", hold="ladle")),
    "larkspire-highcrown": ("Lothar", dict(M, weight=.35, muscle=.25, skin="fair", hair="crop", hc="brown", top="#3a395c", vest="#a5a2a6", skirt="#3a395c", trousers="#3a395c", glasses=1, brow=[.5, -.2], mouth="worry", hold="book")),
    "lowbrook-tenley": ("Aafke", dict(weight=.45, muscle=.5, skin="deep", hair="crop", hc="black", top="#3f828a", skirt="#49577e", trousers="#49577e", hat=["round", "#8b3b4b"], mouth="smile", hold="lantern")),
    "noonstead-plumb": ("Cosima", dict(toon=1, weight=.2, muscle=.3, skin="olive", hair="bob", hc="dark", top="#e9b94f", skirt="#a56a40", gown=1, glasses=1, brow=[.3, .3], mouth="calm", hold="staff")),
    "ochrelle-quayle": ("Babak", dict(M, weight=.7, muscle=.6, skin="brown", hair="short", hc="black", beard="long", top="#cc543d", skirt="#ceae91", trousers="#ceae91", belt=1, mouth="smile")),
    "quayle-tangle": ("Philomena", dict(weight=.5, muscle=.3, skin="fair", hair="up", hc="white", old=1, top="#793d6e", skirt="#793d6e", gown=1, scarf="#e9b94f", mouth="oh")),
    "ashmere-marrowby": ("Hendrik", dict(M, weight=.3, muscle=.3, skin="old", hair="short", hc="white", beard="short", old=1, top="#4f4c5a", skirt="#4f4c5a", gown=1, hat=["hood", "#606987"], mouth="calm", hold="ladder")),
    "highbrook-noonstead": ("Sibylle", dict(weight=.6, muscle=.75, skin="tan", hair="braid", hc="grey", top="#a56a40", skirt="#56605e", trousers="#56605e", hat=["kerchief", "#598bb6"], mouth="calm", hold="bucket")),
    "honeyfold-merrin": ("Lavinia", dict(weight=.3, muscle=.3, skin="fair", hair="long", hc="black", top="#c0add2", skirt="#49577e", gown=1, apron="#606987", eye="#5a7a9a", mouth="calm")),
    "kingsrest-sevenbridge": ("Wenzel", dict(M, toon=1, weight=.4, muscle=.4, skin="rosy", hair="long", hc="copper", beard="moustache", top="#829b5c", skirt="#a56a40", trousers="#a56a40", hat=["cap", "#7d5e4b"], mouth="smile")),
    "larkspire-mendwell": ("Bogdan", dict(M, weight=.65, muscle=.85, skin="tan", hair="crop", hc="grey", beard="long", top="#a5a2a6", skirt="#56605e", trousers="#56605e", apron="#7d5e4b", bib=1, mouth="calm", hold="hammer")),
    "marrowby-tenley": ("Femke", dict(weight=.4, muscle=.65, skin="rosy", hair="long", hc="red", top="#ebdec6", skirt="#54815e", trousers="#54815e", belt=1, mouth="smile", hold="scythe")),
    "oldthanks-rootover": ("Ottmar", dict(M, weight=.6, muscle=.4, skin="old", hair="short", hc="white", bald=1, beard="short", old=1, top="#7d5e4b", skirt="#4f4c5a", trousers="#4f4c5a", scarf="#3f828a", mouth="calm", hold="cup")),
    "rootover-tenley": ("Sunna", dict(toon=1, weight=.3, muscle=.3, skin="brown", hair="curl", hc="black", top="#dc9a3c", skirt="#8b3b4b", gown=1, scarf="#829b5c", mouth="worry", hold="broom")),
    "honeyfold-noonstead": ("Beekeeper’s helper", dict(M, toon=1, weight=.35, muscle=.3, skin="rosy", hair="wild", hc="straw", top="#f6eedf", skirt="#a56a40", trousers="#a56a40", hat=["brim", "#e0cc9b"], mouth="wobble")),
    "ashmere-tangle": ("Signpost carrier", dict(weight=.4, muscle=.7, skin="olive", hair="short", hc="brown", top="#598bb6", skirt="#784c37", trousers="#784c37", brow=[.5, .1], mouth="oh", hold="staff")),
    "cupfall-marrowby": ("Old man with a long staff", dict(M, weight=.25, muscle=.3, skin="old", hair="long", hc="white", beard="long", old=1, top="#606987", skirt="#606987", gown=1, mouth="oh", hold="staff")),
    "cupfall-sift": ("Woman at the well", dict(weight=.5, muscle=.5, skin="deep", hair="up", hc="black", top="#ca7e46", skirt="#8b3b4b", gown=1, mouth="calm", hold="cup")),
    "eavesdeep-rootover": ("Boy with wax in his ears", dict(M, toon=1, weight=.25, muscle=.25, skin="fair", hair="curl", hc="copper", top="#829b5c", skirt="#606987", trousers="#606987", brace="#784c37", mouth="grin")),
    "lowbrook-mendwell": ("Ledge mender", dict(weight=.45, muscle=.8, skin="brown", hair="bob", hc="dark", top="#cc543d", skirt="#56605e", trousers="#56605e", belt=1, mouth="smirk", hold="hammer")),
    "marrowby-rootover": ("Sawyer", dict(M, weight=.7, muscle=.9, skin="rosy", hair="crop", hc="red", beard="long", top="#bc3b33", skirt="#4467a2", trousers="#4467a2", brow=[-.4, -.2], mouth="calm")),
    "mirrim-ochrelle": ("Snake charmer’s little brother", dict(M, toon=1, weight=.2, muscle=.3, skin="brown", hair="wild", hc="black", top="#e9b94f", skirt="#3f828a", trousers="#3f828a", mouth="worry", hold="rope")),
    "mirrim-sift": ("Star watcher’s pupil", dict(toon=1, weight=.2, muscle=.25, skin="tan", hair="bun", hc="dark", top="#3a395c", skirt="#3a395c", gown=1, scarf="#e9b94f", glasses=1, mouth="oh", hold="book")),
    "oldthanks-sift": ("Woman who has come for her letter", dict(weight=.45, muscle=.3, skin="fair", hair="long", hc="brown", top="#c07696", skirt="#606987", gown=1, cape="#606987", mouth="worry", hold="sack")),
    "cupfall-mirrim": ("Water seller under a large hat", dict(M, weight=.6, muscle=.5, skin="deep", hair="short", hc="grey", beard="short", top="#f6eedf", skirt="#f6eedf", gown=1, hat=["brim", "#e9b94f"], mouth="grin", hold="bucket")),
    "eavesdeep-larkspire": ("Very young tree", dict(toon=1, weight=.1, muscle=.1, skin="brown", hair="wild", hc="mint", top="#784c37", skirt="#7d5e4b", gown=1, mouth="oh")),
    "eavesdeep-tenley": ("Lantern lighter", dict(weight=.35, muscle=.3, skin="olive", hair="short", hc="plum", top="#49577e", skirt="#4f4c5a", trousers="#4f4c5a", hat=["hood", "#49577e"], mouth="oh", hold="lantern")),
    "highbrook-lowbrook": ("Fisher with their back turned", dict(M, weight=.55, muscle=.5, skin="tan", hair="short", hc="grey", beard="short", old=1, top="#3f828a", skirt="#784c37", trousers="#784c37", hat=["round", "#3a395c"], brow=[-.5, -.5], mouth="calm", hold="fish")),
    "kingsrest-twain": ("Soup soldier", dict(M, weight=.5, muscle=.6, skin="fair", hair="crop", hc="white", beard="moustache", old=1, top="#56605e", skirt="#56605e", trousers="#56605e", belt=1, mouth="smile", hold="ladle")),
    "ochrelle-tangle": ("Child with a flower", dict(toon=1, weight=.25, muscle=.2, skin="brown", hair="long", hc="black", top="#54815e", skirt="#e8607e", gown=1, mouth="smile", hold="flowers")),
    "rootover-sift": ("Shell collector", dict(weight=.4, muscle=.3, skin="old", hair="braid", hc="white", old=1, top="#d8dfe9", skirt="#5c988c", gown=1, scarf="#c07696", mouth="calm", hold="basket")),
}
for road in ROADSIDE | SECOND:
    towns[road] = {who: dict(d) for who, d in (r[road] for r in (ROADSIDE, SECOND) if road in r)}
# He has only come out of his town.
towns["merrin-twain"] = {"Milestone painter": dict(towns["merrin"]["Milestone painter"])}
# The one by the fence of the training yard, with a towel.
towns["meadow"] = {"Bertil": dict(M, weight=.8, muscle=.65, skin="rosy", hair="crop", hc="grey", beard="moustache", old=1, top="#a5a2a6", skirt="#4f4c5a", trousers="#4f4c5a", scarf="#f6eedf", brace="#8b3b4b", brow=[.5, -.3], mouth="smirk")}

for town, folk in [*towns.items(), ("", HEROES)]:
    seen = {}
    for role, d in folk.items():
        for k in CLOTH:
            if k in d:
                d[k] = dye(d[k])
        if "hat" in d:
            d["hat"] = [d["hat"][0], dye(d["hat"][1])]
        for k in [k for k, v in d.items() if v in (0, "", None) and k not in CLOTH and k != "weight"]:
            del d[k]
        # Nobody in a town may be taken for somebody else.
        sign = json.dumps([d.get(k) for k in ("top", "skirt", "hair", "hc", "hat", "skin", "apron", "hold", "beard", "child")])
        assert sign not in seen, (town, role, seen[sign])
        seen[sign] = role
json.dump(dict(cloths=rolls, heroes=HEROES, towns=towns), open(f"{sys.argv[2]}/looks.json", "w"), ensure_ascii=False, separators=(",", ":"))
print(sum(map(len, towns.values())), "people")
