"""Turns a drawn town map into a place in the game.

usage: town.py <map-objects.json> <town id> > game/core/src/<town id>.rs

The map decides where everything stands. Ten of its units are one metre, and its
slant is undone: the ground is drawn squeezed to 0.70.
"""
import json
import sys

town = json.load(open(sys.argv[1]))["towns"][sys.argv[2]]
GROW = 1.24  # the painter draws houses this much larger than it lists them


def at(o):
    return f"at({o['x']:.1f}, {o['y']:.1f})"


props, homes = [], []
for o in town["objects"]:
    if o["what"] == "tree":
        kind = "GoldTree" if o["pal"] == "gold" else "Tree"
        props.append(f"    (Prop::{kind}, {at(o)}, {o['sz'] / 15:.2f}),")
    elif o["what"] == "tower":
        props.append(f"    (Prop::Tower, {at(o)}, {o['r'] / 10:.1f}),")
    elif o["what"] == "well":
        props.append(f"    (Prop::Well, {at(o)}, {o['r'] * GROW / 10:.2f}),")
    elif o["what"] == "house":
        long, deep = o["L"] * GROW / 20, o["Wd"] * GROW / 20
        homes.append(
            f"    Home {{ at: {at(o)}, half: v2({long:.2f}, {deep:.2f}), wall: {o['h'] * GROW / 10:.2f}, "
            f"roof: {o['r'] * GROW / 10:.2f}, paint: [\"{o['wall']}\", \"{o['roof']}\"] }},"
        )

print(f"//! What stands in this town, exactly where its map shows it.")
print(f"//! Written by `scripts/town.py` from the map. Change the map, not this file.\n")
print("use crate::land::{Home, Prop, at};\nuse crate::math::{V2, v2};\n")
print(f"pub const PROPS: [(Prop, V2, f32); {len(props)}] = [\n" + "\n".join(props) + "\n];\n")
print(f"#[rustfmt::skip]\npub const HOMES: [Home; {len(homes)}] = [\n" + "\n".join(homes) + "\n];")
