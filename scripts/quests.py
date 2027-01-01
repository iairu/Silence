#!/usr/bin/env python3
"""Writes game/core/data/quests.json: what people ask of the player.

    python3 scripts/quests.py <shared project files> game/core/data

The conversations come from the game design's `people.json`. What only the game
needs is below: where things are found, who waits there and what one gets.
Places count in metres from the middle of the town, as in `towns.py`."""
import json
import sys

PEOPLE = json.load(open(f"{sys.argv[1]}/game-design/people/people.json"))
TALKS, TOWNS = {q["id"]: q for q in PEOPLE["quests"]}, PEOPLE["towns"]

# what to do now, where the finds are, and what comes of it
GAME = {
    "pie": dict(task="Taste all three pies", does=["Taste the first pie", "Taste the second pie", "Taste the third pie"],
                at=[(-25, -23), (-23, -24.5), (-21, -23)], gift="Charm"),
    "bell": dict(task="Wait for noon on the Square", does=["Wait for the bell"], at=[(3, 14)], here=True, gift="Charm"),
    "lines": dict(task="Find out what digs in the furrows", does=["Look at the digging", "Listen to the ground", "Lay the stone on it"],
                  at=[(31, -46), (35, -56), (36.5, -56)], hunt=["Boar", 33, -44, 20], gift="Charm", needs=[2, 0]),
    "hat": dict(place="highbrook-noonstead", task="Take the hat to the halfway stone on Bellmetal Road", does=["Lift a hand", "Look at the ruts", "Take the hat off"],
                at=[(8, 3), (3, 7), (3, -3)], foes=[("Nodder", -8, 4)], gift="Armor"),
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
                  foes=[("Crow", -20, 4), ("Crow", -19, 5)], here=True, gift="Charm", teaches=1),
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

RANK = {"in": ("Common", 20), "around": ("Uncommon", 45), "outside": ("Rare", 80)}
out = []
for key, own in GAME.items():
    t = TALKS[key]
    # One more find than places: the last two belong together.
    finds = [t["find"][s] if isinstance(s, int) else s for s in own.get("says", range(len(t["find"])))]
    while len(finds) > len(own["at"]):
        finds = [*finds[:-2], finds[-2] + " " + finds[-1]]
    assert len(finds) == len(own["at"]) == len(own["does"]), key
    n = len(t["choices"])
    who, needs = own.get("who", [None] * n), own.get("needs", [0] * n)
    speaks = lambda w, lines: [f"({w}) {l}" if w and not l.startswith("(") else l for l in lines]
    rarity, xp = RANK[t["where"]]
    out.append(dict(
        id=key, town=t["town"], place=own.get("place", t["town"]), giver=t["giver"], begin=t["begin"], task=own["task"], home=f"Go back to the {t['giver'].lower()}",
        spots=[dict(x=a[0], y=a[1], does=d, says=s) for a, d, s in zip(own["at"], own["does"], finds)],
        back=t["back"], here=own.get("here", False), hunt=own.get("hunt"), foes=own.get("foes", []),
        choices=[dict(say=c["say"], then=speaks(w, c["then"]), needs=k) for c, w, k in zip(t["choices"], who, needs)],
        later=t["later"], gift=own["gift"], rarity=rarity, xp=xp, teaches=own.get("teaches"), part=own.get("part", ""),
    ))
json.dump(out, open(f"{sys.argv[2]}/quests.json", "w"), ensure_ascii=False, indent=1)
rumours = [dict(town=town, who=p["role"], about=p["rumour"]["about"], line=p["rumour"]["line"]) for town, t in TOWNS.items() for p in t["people"] if "rumour" in p]
json.dump(rumours, open(f"{sys.argv[2]}/rumours.json", "w"), ensure_ascii=False, indent=1)
print(len(out), "quests,", len(rumours), "rumours")
