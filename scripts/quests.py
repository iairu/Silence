#!/usr/bin/env python3
"""Writes game/core/data/quests.json: what people ask of the player.

    python3 scripts/quests.py <shared project files> game/core/data

The conversations come from the game design's `people.json`. What only the game
needs is below: where things are found, who waits there and what one gets.
Places count in metres from the middle of the town, as in `towns.py`."""
import json
import sys

TALKS = {q["id"]: q for q in json.load(open(f"{sys.argv[1]}/game-design/people/people.json"))["quests"]}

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
    "coat": dict(task="Carry the plates to the tables", does=["Serve the first table", "Serve the next table"], at=[(-9, 9), (10, 9)], gift="Armor", part="storehouse"),
    "flour": dict(task="Find out who brings the flour", does=["Look at the sack", "Wait for dawn", "Watch the steps"],
                  at=[(0, -27), (16, -27), (3, -15)],
                  foes=[("Flourling", -2, -33), ("Flourling", 25, -17)], gift="Charm", teaches=3),
    "spoon": dict(task="Look for Nib and the flour", does=["Look at the table", "Look at the clean bowl", "Look behind the steps"],
                  at=[(5, 3), (-5, 2), (-9, -46)],
                  foes=[("Flourling", -12, -38), ("Flourling", 6, -40)], gift="Charm"),
    "report": dict(task="Take the report across the line", does=["Hand it over", "Look at the envelopes"], at=[(8, 14), (12, 11)], gift="Charm"),
}

RANK = {"in": ("Common", 20), "around": ("Uncommon", 45), "outside": ("Rare", 80)}
out = []
for key, own in GAME.items():
    t = TALKS[key]
    # One more find than places: the last two belong together.
    finds = t["find"]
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
print(len(out), "quests")
