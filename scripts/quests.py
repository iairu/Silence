#!/usr/bin/env python3
"""Writes what people say and ask: quests.json, rumours.json and talks.json.

    python3 scripts/quests.py <shared project files> game/core/data

The conversations come from the game design's `people.json`. What only the game
needs is below: where things are found, who waits there and what one gets.
Places count in metres from the middle of the town, as in `towns.py`."""
import json
import re
import sys

PEOPLE = json.load(open(f"{sys.argv[1]}/game-design/people/people.json"))
TALKS, TOWNS = {q["id"]: q for q in PEOPLE["quests"]}, PEOPLE["towns"]

# what to do now, where the finds are, and what comes of it
GAME = {
    "pie": dict(task="Taste all three pies", does=["Taste the first pie", "Taste the second pie", "Taste the third pie"],
                at=[(-25, -23), (-23, -24.5), (-21, -23)], gift="Charm"),
    "bell": dict(task="Wait for noon on the Square", does=["Wait for the bell"], at=[(3, 14)], here=True, gift="Charm"),
    "lines": dict(task="Find out what digs in the furrows", does=["Look at the digging", "Listen to the ground", "Lay the stone on it"],
                  at=[(31, -46), (35, -56), (36.5, -56)], hunt=["Boar", 33, -44, 20], nightly=True, gift="Charm", needs=[2, 0]),
    "hat": dict(place="highbrook-noonstead", task="Take the hat to the halfway stone on Bellmetal Road", does=["Lift a hand", "Look at the ruts", "Take the hat off"],
                at=[(8, 3), (3, 7), (3, -3)], gift="Armor"),
    "door": dict(task="Look for the right door", does=["Look at the step", "Touch the handle", "Look at the sill"],
                 at=[(-8, 8), (16, 8), (16, -6)], gift="Charm", who=[None, None, "Junia"]),
    "row": dict(task="Follow the crooked row", does=["Look along the row", "Look closer"], at=[(31, 47), (39, 50)], foes=[("Even", 36, 42)], gift="Armor", teaches=4),
    "coat": dict(task="Carry the plates to the tables", does=["Serve the first table", "Serve the next table"], at=[(-9, 9), (10, 9)], foes=[("Giftbearer", 43, -25)], gift="Armor", part="storehouse"),
    "flour": dict(task="Find out who brings the flour", does=["Look at the sack", "Wait for dawn", "Watch the steps"],
                  at=[(0, -27), (16, -27), (3, -15)],
                  foes=[("Flourling", -2, -33), ("Flourling", 25, -17)], gift="Charm", teaches=3),
    "spoon": dict(task="Look for Nib and the flour", does=["Look at the table", "Look at the clean bowl", "Look behind the steps"],
                  at=[(5, 3), (-5, 2), (-9, -46)],
                  foes=[("Flourling", -12, -38), ("Flourling", 6, -40)], gift="Charm"),
    "bees": dict(place="honeyfold-noonstead", task="Look for the bees on Orchard End. Walk slowly", does=["Watch the bees", "Look at the blossom"],
                 at=[(-18, 3), (22, 3)], foes=[("Cart", -12, 5), ("Cart", 4, -5), ("Cart", 28, 5), ("Boar", 12, 8)], gift="Armor", teaches=2),
    "page": dict(task="Look for the page at Reed Bank", does=["Look at the bird", "Wait for dusk"], at=[(39, 28), (42, 31)],
                 foes=[("Notekeeper", 47, 32)], gift="Charm"),
    "lamps": dict(place="ashmere-noonstead", task="Light the lamps along the road, the last one last",
                  does=["Light the first lamp", "Light the next lamp", "Light the next lamp", "Light the last lamp"],
                  at=[(-57, -3), (-32, -4), (-7, 0), (18, -5)], says=["The wick takes the flame at once.", 0, "It flares up, then it holds.", 1],
                  here=True, gift="Charm", teaches=1),
    "word": dict(task="Ask around on the barges", does=["Look through the slips", "Look at the last barge", "Turn the slip over"],
                 at=[(-28.5, 6), (-38, 36), (-36, 38)], foes=[("Giftbearer", -46, 32)], gift="Charm"),
    "tenth": dict(task="Look at the tracks on the road", does=["Count the tracks", "Look at the smallest track", "Look beside the broom"],
                  at=[(-30, 34), (-34, 31), (2, 5)], foes=[("Crow", -40, 40), ("Crow", -39, 41)], gift="Charm"),
    "minute": dict(task="Bring the herbs to Ama", does=["Listen to the drums", "Look at the drummer", "Open the plain door"],
                   at=[(6, 6), (-6, 6), (23, -18)], gift="Charm"),
    "notebook": dict(task="Hold the ruler for the cup keeper", does=["Hold the ruler", "Look at the last page", "Look up at the stone"],
                     at=[(-9, 1), (-15, 2), (-9, -5)], gift="Charm"),
    "page81": dict(task="Find out about page eighty-one", does=["Listen to the guide", "Look at the open book", "Ask about page eighty-one"],
                   at=[(4, -21), (3, 1), (-4, -21)], gift="Charm"),
    "report": dict(task="Take the report across the line", does=["Hand it over", "Look at the envelopes"], at=[(8, 14), (12, 11)], gift="Charm"),
}

# Things nobody asks for. One comes across them, and the last find asks what to do.
GAME |= {
    "chest": dict(task="Get to the iron chest in the furrows", does=["Look at the corner of iron", "Open the lid", "Read the slip"],
                  at=[(40, -38), (40.8, -37.4), (41.2, -38.6)], foes=[("Boar", 45, -40)], here=True, gift="Blade"),
    "feast": dict(task="Sit down at the Long Tables", does=["Look at the wall of pudding", "Look at the belt", "Count the spoonfuls"],
                  at=[(-3, 14), (-1.6, 14), (-0.2, 14)], cast=[("Treasure hunter", -3.4, 12.4)], here=True, gift="Armor"),
    "form": dict(task="Get past the line on the bridge", does=["Talk to the one with the forms", "Look at the line", "Look into the tray"],
                 at=[(-55.5, 1), (-56.5, 2.4), (-54.5, 2.4)], cast=[("Clerk", -56.6, -0.4)], here=True, gift="Charm"),
}
# What an answer brings instead of the usual, by words in what the design gives for it.
GETS = [(r"^Nothing|mood|afternoon|sleep|knows your name|nobody asks", "Nothing"), (r"oins?|old|sell|reward for|price", dict(Scrap=12)),
        (r"pie, paid|fish|oney|ood", dict(Meals=2)), (r"blade", dict(Item=["Blade", "Rare"])), (r"belt|coat|hat|oots", dict(Item=["Armor", "Rare"])), (r"", dict(Item=["Charm", "Uncommon"]))]
gets = lambda what: what and next(g for sign, g in GETS if re.search(sign, what))

RANK = {"in": ("Common", 20), "around": ("Uncommon", 45), "outside": ("Rare", 80)}
out = []
for key, own in GAME.items():
    t = TALKS[key]
    # One more find than places: the last two belong together.
    given = t["giver"] is not None
    finds = [t["find"][s] if isinstance(s, int) else s for s in own.get("says", range(len(t["find"])))]
    # What nobody asks for begins with what one sees.
    finds = finds if given else [t["begin"], *finds]
    while len(finds) > len(own["at"]):
        finds = [*finds[:-2], finds[-2] + " " + finds[-1]]
    assert len(finds) == len(own["at"]) == len(own["does"]), key
    n = len(t["choices"])
    who, needs = own.get("who", [None] * n), own.get("needs", [0] * n)
    speaks = lambda w, lines: [f"({w}) {l}" if w and not l.startswith("(") else l for l in lines]
    rarity, xp = RANK[t["where"]]
    out.append(dict(
        id=key, town=t["town"], place=own.get("place", t["town"]), giver=t["giver"] or "", begin=t["begin"], no=t.get("no") or "", task=own["task"],
        home=f"Go back to the {t['giver'].lower()}" if given else "", cast=own.get("cast", []),
        spots=[dict(x=a[0], y=a[1], does=d, says=s if isinstance(s, list) else [s]) for a, d, s in zip(own["at"], own["does"], finds)],
        back=t["back"], here=own.get("here", False), hunt=own.get("hunt"), nightly=own.get("nightly", False), foes=own.get("foes", []),
        choices=[dict(say=c["say"], then=speaks(w, c["then"]), needs=k, gets=gets(c.get("gets"))) for c, w, k in zip(t["choices"], who, needs)],
        later=t["later"], gift=own["gift"], rarity=rarity, xp=xp, teaches=own.get("teaches"), part=own.get("part", ""),
    ))
# Side quests: where each thing is looked at. Somebody's name means beside them, an id means
# that part of the town, and with a road everything lies along it. Enemies wait by the last thing.
SIDE = {
    "side-hay": "hayfield hayfield hayfield", "side-regatta": "race race mills", "side-tug": "granary granary granary", "side-late": "lake lake lake",
    "side-comma": "green walk low", "side-plates": "table table Lamplighter", "side-soon": "river river river", "side-bag": ["marrowby-rootover"],
    "side-wave": "farbank farbank farbank", "side-goat": ["lowbrook-mendwell"], "side-crossing": "green moorings moorings", "side-thief": "cottages cottages old",
    "side-tale": "fire fire fire", "side-dark": ["eavesdeep-tenley"], "side-fish": "rapids rapids rapids", "side-ladder": "roofs roofs roofs",
    "side-sleep": "west east inn", "side-stamps": "east east east", "side-sad": "Flower seller|Herald|Official", "side-roses": "gardens gardens gardens",
    "side-leak": "castle castle castle", "side-goose": "queue pond pond", "side-soup": "queue queue queue", "side-plate": "Fishwife|Porter|far",
    "side-word": "far far far", "side-bird": "canopy canopy canopy", "side-race": "ropes houses plank", "side-beat": "bigdrum ground ground",
    "side-paint": "stones stones huts", "side-lamp": "light light light", "side-jam": "north north north", "side-signs": "east hall west",
    "side-hundred": "Glass polisher|Star watcher|Camel driver", "side-sister": "dunes dunes dunes", "side-comb": "dunes dunes dunes", "side-sack": ["mirrim-sift"],
    "side-frog": "cup cup cup", "side-barrel": "Cart greaser|round|hay", "side-verse": "hall roots hall", "side-doors": "roots trunks trunks",
    "side-knock": "Owl feeder|Quiet woman|Shouting boy", "side-owl": "eyes eyes eyes", "side-tenth": "Washerman|Goat herder|Traveller", "side-kite": ["oldthanks-sift"],
    "side-curtain": "houses houses houses", "side-snow": "peaks peaks peaks", "side-stain": "Fountain keeper|court|court", "side-bench": "mansions mansions towers",
    "side-fern": "cliff cliff cliff", "side-general": "crag crag crag", "side-cake": "keep keep wall",
}
STANDS_IN = {"Furrow Boar": ["Boar"], "Boar": ["Boar"], "Evens": ["Even"], "Later": ["Spitter"], "Gleaners": ["Crow", "Crow"], "Say-again": ["Crow"], "Pretenders": ["Even"],
             "Shimmer": ["Flourling"], "Cartbees": ["Cart"], "Flourling": ["Flourling"], "Giftbearer": ["Giftbearer"], "Listener": ["Listener"]}
NUMBERS = dict(one=1, two=2, three=3, four=4, six=6, ten=10)
KINDS = ["Charm", "Armor", "Blade"]
def side_gets(q, c):
    what = c.get("gets")
    if not what:
        return {"Meals": 1} if q["reward"] == "A travel meal" else None
    n = NUMBERS.get(what.split()[0].lower(), 1)
    return ({"Scrap": n} if "coins" in what else {"Scrap": 25} if what.startswith("Gold") else {"Meals": n if "meals" in what else 3} if re.search("meals|Soup", what)
            else {"Thing": what})
# What lies there: names from `shown` in game/app/src/props.rs.
SHOWS = {k: v.split() for k, v in (l.split(":") for l in """side-hay:tracks grass grass
side-regatta:water water boat
side-tug:rope rope rope
side-late:stone stone stone
side-comma:board board stone
side-plates:chair chair -
side-soon:boat boat boat
side-bag:trunk sack barrel
side-wave:- bowl chair
side-goat:bell bowl board
side-crossing:post barrel heap
side-thief:trunk trunk -
side-tale:- - trunk
side-dark:lantern - lantern
side-fish:stone rope water
side-ladder:ladder ladder ladder
side-sleep:- - cloth
side-stamps:trunk - coin
side-roses:flower coin chair
side-leak:bucket stone stone
side-goose:flour - -
side-word:paper - paper
side-bird:nest nest nest
side-race:paper rope paper
side-paint:- flower flower
side-lamp:lantern - post
side-jam:boat heap bowl
side-signs:board heap flour
side-sister:heap lantern -
side-comb:bone heap bone
side-sack:tracks - post
side-frog:water stone stone
side-barrel:barrel barrel tracks
side-verse:cloth sack -
side-doors:board board trunk
side-owl:- - trunk
side-kite:stone rope -
side-curtain:cloth cloth cloth
side-snow:stone stone paper
side-stain:cloth cloth cloth
side-bench:- bowl -
side-fern:grass coin coin
side-general:water - water""".split("\n"))}
ZONE = json.load(open(f"{sys.argv[1]}/concept-art/town-maps/town-maps.json"))["towns"]
ZONE = ZONE if isinstance(ZONE, dict) else {t["id"]: t for t in ZONE}
for n, q in enumerate(json.load(open(f"{sys.argv[1]}/game-design/side-quests/side-quests.json"))["towns"]):
    told, town = SIDE[q["id"]], q["town"]
    people, parts = set(PEOPLE["talk"][town]), {p["id"]: p for p in ZONE[town]["places"]}
    place = told[0] if isinstance(told, list) else town
    where = ["road"] * 3 if place != town else told.split("|") if "|" in told else told.split()
    spots = []
    for i, (w, f) in enumerate(zip(where, q["find"])):
        spot = dict(x=0, y=0, does=f["does"], says=[f["finds"]])
        if SHOWS.get(q["id"], "---")[i] != "-":
            spot["shows"] = SHOWS[q["id"]][i]
        if w == "road":
            spot |= dict(x=[-18, 6, 30][i], y=0)
        elif w in parts:
            # Near whoever knows that part: so far towards the middle of the town, and so far aside.
            spot |= dict(near=parts[w]["toldBy"], x=[5, 7.5, 4.5][i], y=[-4, 0.5, 4.5][i])
            if q["id"] == "side-lamp":  # little room between the banks
                spot |= dict(x=[2.6, 3.4, 2.6][i], y=[-1.8, 0, 1.8][i])
        else:
            assert w in people, (q["id"], w)
            spot["near"] = w
        spots.append(spot)
    last = spots[-1]
    foes = [] if place != town or not last["x"] else [f for e in q["enemies"] if e in STANDS_IN for f in STANDS_IN[e]]
    rarity = {"A rare item": "Rare", "An uncommon item": "Uncommon"}.get(q["reward"], "Common")
    out.append(dict(
        id=q["id"], town=town, place=place, giver=q["giver"], begin=q["begin"], no=q["no"], task=q["task"], home=f"Go back to the {q['giver'].lower()}", cast=[],
        spots=spots, back=q["back"], here=False, hunt=None, nightly=False, foes=[(f, 3 + 2 * i, 2) for i, f in enumerate(foes)],
        choices=[dict(say=c["say"], then=c["then"], needs=0, gets=side_gets(q, c)) for c in q["choices"]],
        later=q["later"], gift=KINDS[n % 3] if rarity != "Common" else "Charm", rarity=rarity, xp=RANK[q["where"]][1], teaches=None,
        part=where[0] if q["reward"].startswith("The name") else "", side=True,
    ))
json.dump(out, open(f"{sys.argv[2]}/quests.json", "w"), ensure_ascii=False, indent=1)
rumours = [dict(town=town, who=p["role"], about=p["rumour"]["about"], line=p["rumour"]["line"]) for town, t in TOWNS.items() for p in t["people"] if "rumour" in p]
json.dump(rumours, open(f"{sys.argv[2]}/rumours.json", "w"), ensure_ascii=False, indent=1)

# What one can talk about with everybody.
EDGES = json.load(open(f"{sys.argv[1]}/game-design/edges/edges.json"))
MAPS = json.load(open(f"{sys.argv[1]}/concept-art/town-maps/town-maps.json"))["towns"]
MAPS = MAPS if isinstance(MAPS, dict) else {t["id"]: t for t in MAPS}
NAMES = {k: m["name"] for k, m in MAPS.items()}
first = lambda line: line[0].upper() + line[1:]
ROADS = [f"{r['a']}-{r['b']}" for r in json.load(open(f"{sys.argv[1]}/game-design/roads/roads.json"))["roads"]]
road = lambda a, b: next(r for r in ROADS if set(r.split("-")) == {a, b})
talks = {}
for town, folk in PEOPLE["talk"].items():
    known = {p["role"]: p for p in TOWNS.get(town, {}).get("people", [])}
    for role, says in folk.items():
        t = talks.setdefault(town, {})[role] = dict(says=says)
        if role in known:
            t["greet"] = known[role]["greeting"]
            others = [f"{NAMES[r['town']]}? {first(r['thinks'])}{'' if r['thinks'][-1] in '.!?' else '.'}" for r in known[role].get("remembers", [])]
            if others:
                t["others"] = others
for town, m in MAPS.items():
    for w in m["whereAmI"]:
        if w["who"] in talks.get(town, {}):
            talks[town][w["who"]]["where"] = w["line"]
for c in PEOPLE["compass"]:
    if c["role"] in talks[c["town"]]:
        talks[c["town"]][c["role"]]["points"] = dict(line=c["line"], road=road(c["town"], c["about"]["road"]) if "road" in c["about"] else "")
for line in EDGES["gate"]["lines"]:
    talks[line["town"]][line["role"]]["arch"] = line["line"]
for town, e in EDGES["towns"].items():
    line = e.get("line")
    if line and line["role"] in talks.get(town, {}):
        talks[town][line["role"]]["edge"] = line["says"]
# After some answers there are two ways on, and only one of them can be taken. What is
# eaten goes to the meals, what grows to the seeds. Everything else is kept in a pocket.
EATEN = {"Travel loaf": 1, "Turnip pie": 1, "Pan of dumplings": 2, "Apples": 1, "Old cheese": 1, "Eggs": 1, "Fried fish": 1, "Big fish": 2,
         "Jam": 1, "Soup for three days": 3, "Dumpling": 1, "Pretty mushroom": 1}
SEEDS = {"Pepperpods": "Pepperpod", "Drum beans": "DrumBean", "Glass thistles": "GlassThistle"}
PIECE = dict(sign="Sign", need="Need", direction="Direction", name="Name")
def brings(g):
    kind, what = g["kind"], g.get("item")
    return ({"Coins": g["coins"]} if kind == "coins" else {"Road": [next(f"{r['a']}-{r['b']}" for r in ALL_ROADS if r["name"] == g["road"]), PIECE[g["piece"]]]} if kind == "road"
            else {"Find": [g["what"], g["part"]]} if kind == "find" else "Mood" if kind == "mood" else "Word" if kind != "item"
            else {"Food": [what, EATEN[what]]} if what in EATEN else {"Seed": SEEDS[what]} if what in SEEDS else {"Thing": what})
ALL_ROADS = json.load(open(f"{sys.argv[1]}/game-design/roads/roads.json"))["roads"]
for town, folk in json.load(open(f"{sys.argv[1]}/game-design/people/routes/routes.json")).items():
    for role, forks in folk.items():
        for n, ways in forks.items():
            talks[town][role]["says"][int(n) - 1]["ways"] = [dict(say=w["say"], then=w["then"], gets=brings(w["gets"])) for w in ways]
json.dump(talks, open(f"{sys.argv[2]}/talks.json", "w"), ensure_ascii=False, separators=(",", ":"))
print(len(out), "quests,", len(rumours), "rumours,", sum(map(len, talks.values())), "people to talk with")

# How one gets out of a town, and where one lands when thrown out.
LEAVING = json.load(open(f"{sys.argv[1]}/game-design/leaving/leaving.json"))
LOOKS = {r["name"]: f"{r['a']}-{r['b']}" for r in json.load(open(f"{sys.argv[1]}/game-design/roads/roads.json"))["roads"]}
# Several voices keep their quotes.
quoted = lambda s: s if s.count("“") > 1 else s.strip().removeprefix("“").removesuffix("”")
stop = lambda s: s if s[-1] in ".!?…" else s + "."
json.dump(dict(
    roads={LOOKS[s["road"]]: dict(name=s["road"], see=stop(s["see"]), hear=s["hear"]) for s in LEAVING["signs"]},
    towns={t["id"]: dict(mood=t["attitude"], deflects=quoted(t["deflects"]), banished=LOOKS[t["banishedTo"]], cart=t["byCart"]) for t in LEAVING["towns"]},
), open(f"{sys.argv[2]}/leaving.json", "w"), ensure_ascii=False, indent=1)

# How each kind of weapon moves, in the order of `WEAPONS` in `items.rs`.
MOVES = json.load(open(f"{sys.argv[1]}/game-design/weapons/moves.json"))["weapons"]
json.dump([dict(name=w["name"], idea=w["idea"], normal=w["normal"], charged=w["charged"], sprinting=w["sprinting"], **w["numbers"]) for w in MOVES],
          open(f"{sys.argv[2]}/weapons.json", "w"), ensure_ascii=False, indent=1)

# What appears on the screen when one walks into a town, a road, or a part of either.
ZONES = json.load(open(f"{sys.argv[1]}/game-design/zones/zones.json"))
zones = {}
for town, z in ZONES["towns"].items():
    spots = {p["id"]: p for p in MAPS[town]["places"]}
    parts = [dict(id=p["id"], name=p["name"], before=p["untilTold"], **{k: round(v, 1) for k, v in
             dict(x=spots[p["id"]]["x"] * 144 - 72, y=(spots[p["id"]]["y"] - 0.5) * 900 / 7, r=spots[p["id"]]["r"] * 144).items()})
             for p in z["parts"] if p["id"] in spots]
    zones[town] = dict(under=z["land"], parts=parts)
for z in ZONES["roads"]:
    names = {p["at"]: p["name"] for p in z["parts"]}
    zones[road(z["a"], z["b"])] = dict(under=z["underneath"], a=z["a"], along=[names["nearA"], names["middle"], names["nearB"]])
json.dump(zones, open(f"{sys.argv[2]}/zones.json", "w"), ensure_ascii=False, indent=1)
