#!/usr/bin/env python3
"""Writes game/core/data/quests.json: what people ask of the player.

    python3 scripts/quests.py <shared project files> game/core/data

The conversations come from the game design's `people.json`. What only the game
needs is below: where things are found, who waits there and what one gets.
Places count in metres from the middle of the town, as in `towns.py`."""
import json
import sys

TALKS = {q["id"]: q for q in json.load(open(f"{sys.argv[1]}/game-design/people/people.json"))["quests"]}

# The opening has no conversations in `people.json`.
TALKS["lines"] = dict(
    town="noonstead", giver="Ploughman", where="around",
    begin=["Every evening I leave straight lines. Every morning there’s a crooked one.",
           "Something digs at night. It doesn’t even take the turnips.",
           "Would you find out what it is?"],
    find=["One long line of digging runs through all the furrows. It points north.",
          "The digging stops here. The ground hums, very faintly. A flat stone lies next to it.",
          "You lay the stone down. Not far off, a boar lifts its head, listens and wanders away."],
    choices=[dict(say="The ground hums out there.", then=["Hums? Fields don’t hum.", "…You laid a stone on it? Good. Leave it there."]),
             dict(say="It was nothing. Only boars.", then=["Only boars. Good. I can be angry with boars."])],
    later="Straight again. I walk out there in the evening, just to look.")
TALKS["bell"] = dict(
    town="noonstead", giver="Bell ringer", where="in",
    begin=["It’s nearly noon. I have to go up.",
           "Would you stand on the Square with the others when it rings?"],
    find=["Everybody stops and looks up at the tower. Brooms, hammers, even the dogs. You hear nothing at all."],
    choices=[dict(say="Nod, like everybody else.", then=["(Sweeper) Lovely today, wasn’t it?"]),
             dict(say="“I didn’t hear anything.”", then=["(The whole Square looks at you. Somebody laughs, kindly. Then the sweeping goes on.)"])],
    later="You stood very nicely. I can see everybody from up there.")

# what to do now, where the finds are, and what comes of it
GAME = {
    "bell": dict(task="Wait for noon on the Square", does=["Wait for the bell"], at=[(3, 14)], here=True, gift="Charm"),
    "lines": dict(task="Find out what digs in the furrows", does=["Look at the digging", "Listen to the ground", "Lay the stone on it"],
                  at=[(31, -46), (35, -56), (36.5, -56)], hunt=["Boar", 33, -44, 20], back="Well? What was it?", gift="Charm", needs=[2, 0]),
    "door": dict(task="Look for the right door", does=["Look at the step", "Touch the handle", "Look at the sill"],
                 at=[(-8, 8), (16, 8), (16, -6)], back="Well? Did you find the door?", gift="Charm", junk=True, who=[None, None, "Junia"]),
    "row": dict(task="Follow the crooked row", does=["Look along the row", "Look closer"], at=[(31, 47), (39, 50)],
                back="And? Was I leaning?", foes=[("Even", 36, 42)], gift="Armor", teaches=4),
    "coat": dict(task="Carry the plates to the tables", does=["Serve the first table", "Serve the next table"], at=[(-9, 9), (10, 9)],
                 back="You’re warmer already. Look at you.", gift="Armor", part="storehouse"),
    "flour": dict(task="Find out who brings the flour", does=["Look at the sack", "Wait for dawn", "Watch the steps"],
                  at=[(0, -27), (16, -27), (3, -15)], back="Well? Whose stitching is it?",
                  foes=[("Flourling", -2, -33), ("Flourling", 25, -17)], gift="Charm", teaches=3),
    "spoon": dict(task="Look for Nib and the flour", does=["Look at the table", "Look at the clean bowl", "Look behind the steps"],
                  at=[(5, 3), (-5, 2), (-9, -46)], back="Sit, sit! Have you eaten?",
                  foes=[("Flourling", -12, -38), ("Flourling", 6, -40)], gift="Charm"),
    "report": dict(task="Take the report across the line", does=["Hand it over", "Look at the envelopes"], at=[(8, 14), (12, 11)],
                   back="And? What did they say over there?", gift="Charm"),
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
        id=key, town=t["town"], giver=t["giver"], begin=t["begin"], task=own["task"], home=f"Go back to the {t['giver'].lower()}",
        spots=[dict(x=a[0], y=a[1], does=d, says=s) for a, d, s in zip(own["at"], own["does"], finds)],
        back=own.get("back", ""), here=own.get("here", False), hunt=own.get("hunt"), foes=own.get("foes", []),
        choices=[dict(say=c["say"], then=speaks(w, c["then"]), needs=k) for c, w, k in zip(t["choices"], who, needs)],
        later=t["later"], gift=own["gift"], rarity=rarity, xp=xp, teaches=own.get("teaches"), part=own.get("part", ""),
    ))
json.dump(out, open(f"{sys.argv[2]}/quests.json", "w"), ensure_ascii=False, indent=1)
print(len(out), "quests")
