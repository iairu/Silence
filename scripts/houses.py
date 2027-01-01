"""Houses, and what lies around them.

A town's map says where each house stands, how large it is and which colours it has. What
kind of house it is comes from here: `STYLES` holds what the town's loading painting shows.
Every house picks a model, and then roof rooms, porches, shutters and the like, so that
no two beside each other are the same. Small signs of daily life fill the grass between them.
"""
import math
import random

import numpy as np

# floors: how many storeys the houses have, one after the other. models: how often each is built.
# roof: how steep. door, shutters: colours to choose from. rooms: how many roofs have a room in them.
COMMON = dict(models="long gable cross shed", roof=1.0, door=["#6b4632", "#4d6a4a", "#7a3f34"], shutters=[], rooms=0.45, boxes=0.6, floors="12213121", round=0, beams=0, lit=0, patch=0, lamps=0)
STYLES = {
    "noonstead": dict(floors="12113121", models="gable gable long cross shed", door=["#6b4632", "#5b3a2a", "#4d6a4a"], shutters=["#7c5a3c", "#5f7f6c", "#a5583c"], rooms=0.5, boxes=1),
    "highbrook": dict(floors="23132213", models="gable gable tall cross", roof=1.15, door=["#2f8a6a", "#2a7a72"], round=0.8, beams=0.35, boxes=0.3),
    "lowbrook": dict(floors="21231221", models="gable gable gable tall", door=["#2f6ea8", "#3a84b8"], boxes=0.5, rooms=0.2),
    "merrin": dict(floors="32123132", models="gable gable tall cross", door=["#3f62b0", "#4a7f5e", "#8a3f4a"], shutters=["#b5443a", "#4f9a62", "#6a5aa8"], boxes=1, rooms=0.35),
    "tenley": dict(floors="22312232", models="over over gable", door=["#3c3430"], beams=1, lamps=1, boxes=0, rooms=0.3),
    "mendwell": dict(floors="12131121", models="gable cross shed long", roof=1.25, door=["#b5543c", "#3f7f86", "#c89a3c", "#7a5a96"], patch=1, round=0.3),
    "plumb": dict(floors="11212131", models="long gable", door=["#4d6a7a", "#6b4632"], shutters=["#5f7886"], rooms=0.35, boxes=1),
    "sevenbridge": dict(floors="32312231", models="gable gable tall", roof=1.1, door=["#b5443a", "#2f6ea8", "#3f8a5a", "#c89a3c"], rooms=0.25, boxes=0.4),
    "quayle": dict(floors="32132321", models="gable tall gable", roof=1.1, door=["#33415e", "#4a3a58"], lit=0.6, boxes=0, rooms=0.3),
    "eavesdeep": dict(floors="12213121", models="gable cross over", roof=1.3, door=["#3a2e5a"], lit=1, round=0.5, lamps=0.7, boxes=0),
    "honeyfold": dict(floors="11211213", models="long cross shed gable", door=["#8a5a2c", "#5f7f3c"], shutters=["#8a6a2c", "#5f7f3c"], boxes=1, rooms=0.55),
    "ashmere": dict(floors="21231132", models="cross long gable tall", door=["#54305e", "#3c5a3a"], round=0.6, rooms=0.6, boxes=0.3),
    "kingsrest": dict(floors="23213221", models="long gable tall", door=["#4a4f58", "#8a3a34"], boxes=0, rooms=0.15, round=0.2),
    "marrowby": dict(floors="11211121", models="long shed cross", door=["#6b4632", "#7a6a4a"], boxes=0.3, patch=0.2, rooms=0.3),
    "cupfall": dict(floors="11112111", models="shed long", door=["#6b4632"], boxes=0, rooms=0.1),
    "twain": dict(floors="12312213", models="gable long cross", door=["#2f6ea8", "#a8443a"], beams=0.4, rooms=0.4, boxes=0.7),
    "oldthanks": dict(floors="11121112", models="long shed gable", door=["#6a5a5e", "#7a4f58"], boxes=0.2, rooms=0.25),
}


class Houses:
    """A part of `Place` in `towns.py`."""

    def house(self, o, lift=0.0, scale=0.124):
        st, rng = {**COMMON, **STYLES.get(self.name, {})}, random.Random(f"{self.name} {o['x']:.0f} {o['y']:.0f}")
        w, d, h, r = (o[k] * scale for k in ("L", "Wd", "h", "r"))
        paint, part = self.paint, self.part
        # Halls, houses on legs and roofs that lean to all sides stay as the map has them.
        plain = lift != 0 or o.get("hip") or h <= 0 or w > 12 or isinstance(o.get("frame"), str)
        model = "long" if plain else rng.choice(st["models"].split())
        if not plain:
            # One, two or three storeys, never the same on both sides.
            floors = int(st["floors"][len(self.homes) % len(st["floors"])])
            if w < 4.2 or d < 3.4:
                floors = min(floors, 2)
            if model == "over":
                floors = max(floors, 2)
            h = (2.35 * floors + 0.3) * rng.uniform(0.96, 1.07)
            r *= st["roof"] * rng.uniform(0.94, 1.1)
        wall, roof = paint("wall", o["wall"]), paint("wall", o["roof"])
        wood, stone = paint("thing", "#6b4632"), paint("thing", "stone")
        beam = paint("thing", o["frame"] if isinstance(o.get("frame"), str) else "#4b382c")
        door = paint("thing", rng.choice(st["door"])) if not plain else wood
        shutter = paint("thing", rng.choice(st["shutters"])) if st["shutters"] and not plain else None
        glow = paint("lamp", "#ffdf8c") if o.get("lit") or rng.random() < st["lit"] else paint("thing", "#3c3d6a")
        out, up = [], lift
        ahead = {"s": 0.0, "n": math.pi, "e": math.pi / 2, "w": -math.pi / 2}

        def on(side, c, along, y, off, wide, tall, deep, shape="pane", half=None):
            """Something flat on a wall. `along` runs to the right as one looks at that wall."""
            a = ahead[side]
            far = (half if half is not None else (d / 2 if side in "ns" else w / 2)) + off
            x, z = math.cos(a) * along + math.sin(a) * far, -math.sin(a) * along + math.cos(a) * far
            size = (wide, tall, deep)
            if shape == "disc":
                out.append(part("disc", c, (x, up + y, z), (wide, deep * 8, tall), a, math.pi / 2))
            else:
                out.append(part(shape, c, (x, up + y, z), size, a))

        def window(side, along, y, size, rich=True, half=None):
            on(side, stone, along, y, 0.02, size + 0.2, size * 1.2 + 0.2, 0.08, half=half)
            on(side, glow, along, y, 0.06, size, size * 1.2, 0.08, half=half)
            on(side, wood, along, y, 0.1, 0.06, size * 1.2, 0.05, half=half)
            if shutter is not None and rich:
                for s in (-1, 1):
                    on(side, shutter, along + s * (size * 0.5 + 0.1 + size * 0.24), y, 0.07, size * 0.44, size * 1.2 + 0.1, 0.07, half=half)
            if rich and o.get("win") and rng.random() < st["boxes"]:
                low = y - size * 0.6 - 0.14
                on(side, paint("thing", "moss"), along, low, 0.16, size + 0.2, 0.18, 0.2, half=half)
                for k, c in ((-0.2, "#d8455a"), (0.0, "#f6ead2"), (0.22, "#f0c04a")):
                    on(side, paint("thing", c), along + k * size * 1.4, low + 0.11, 0.2, 0.17, 0.14, 0.14, "slab", half=half)

        def block(x, z, wide, tall, deep, low=0.8):
            out.append(part("walls", wall, (x, up + (tall - low) / 2, z), (wide, tall + low, deep)))

        def ridge(x, z, wide, deep, y, rise, across, over=0.35):
            """A roof over a part of the house. `across`: its ridge runs from front to back."""
            turn, a, b = (math.pi / 2, deep, wide) if across else (0.0, wide, deep)
            out.append(part("roof", roof, (x, up + y - 0.18, z), (a + 2 * over, rise + 0.25, b + 2 * over + 0.1), turn))
            out.append(part("ends", wall, (x, up + y, z), (a, rise, b), turn))

        low = 0.8 if lift == 0 else 0
        # Where the upper floors begin to stand out.
        cut = 2.5 / h if model == "over" else 0
        across = model in ("gable", "tall", "over")
        rise = r if not across else max(r, 0.52 * w * st["roof"])
        main = (0.0, 0.0, w, d)
        if model == "shed":
            # A lower part leans against one end.
            side = rng.choice((-1, 1))
            lean, low_h = w * 0.3, min(h * 0.68, 2.6)
            main = (-side * lean / 2, 0.0, w - lean, d)
            block(side * (w - lean) / 2, d * 0.04, lean, low_h, d * 0.86)
            out.append(part("board", roof, (side * (w - lean) / 2, up + low_h + h * 0.12, d * 0.04), (lean * 1.28, 0.16, d * 0.98), 0, 0, -side * 0.34))
        elif model == "over":
            # The upper floor stands out over the lower one.
            block(0, 0, w * 0.9, h * (cut + 0.02), d * 0.86)
            out.append(part("walls", wall, (0, up + h * (1 + cut) / 2, 0), (w, h * (1 - cut), d)))
            for z in (-d / 2, d / 2):
                out.append(part("board", beam, (0, up + h * cut, z), (w + 0.12, 0.2, 0.2)))
        x0, z0, mw, md = main
        if h > 0 and model != "over":
            block(x0, z0, mw, h, md, low)
        if o.get("hip"):
            out.append(part("hip", roof, (0, up + h - 0.18, 0), (w + 0.7, r + 0.25, d + 0.8)))
        else:
            ridge(x0, z0, mw, md, h, rise, across)
        if model == "cross":
            # A gable in the middle of the long side, with its own door or window below it.
            gx, gw = rng.choice((-0.22, 0.0, 0.22)) * w, min(w * 0.42, 2.9)
            deep = d * 0.5 + 0.5
            block(gx, deep / 2, gw, h + 0.25, deep)
            ridge(gx, deep / 2, gw, deep, h + 0.25, gw * 0.55, True, 0.25)
            window("s", gx, h * 0.72, min(0.72, gw * 0.3), half=deep)
            on("s", door, gx, 0.95, 0.03, 0.95, 1.9, 0.12, half=deep)
            on("s", stone, gx, 1.98, 0.05, 1.25, 0.14, 0.2, half=deep)
        front = d * 0.43 if model == "over" else d / 2
        step = min(1.0, h / 2.5)
        storeys = [1.45 * step] if h < 4.2 else [1.45, *(min(h - 0.95, 1.45 + 2.4 * k) for k in range(1, max(2, round(h / 2.45))))]
        size = min(0.78, w * 0.15)
        if h > 1 and o.get("door", True) and model != "cross":
            dx = x0 + (0 if model == "gable" and rng.random() < 0.3 else rng.choice((-0.16, 0.14)) * mw)
            on("s", door, dx, 0.95 * step, 0.03, 0.98, 1.9 * step, 0.12, half=front)
            on("s", stone, dx, 1.98 * step, 0.05, 1.3, 0.16, 0.2, half=front)
            on("s", paint("thing", "#e0b04a"), dx + 0.32, 0.95 * step, 0.1, 0.1, 0.1, 0.08, half=front)
            out.append(part("board", stone, (dx, up + 0.02, front + 0.35), (1.4, 0.16, 0.6)))
            if not plain and rng.random() < 0.35 and h > 2.6:
                # A small roof over the door, on two posts.
                out.append(part("board", roof, (dx, up + 2.35, front + 0.6), (1.9, 0.12, 1.5), 0, 0.32))
                out += [part("board", wood, (dx + s * 0.8, up + 1.05, front + 1.15), (0.13, 2.2, 0.13)) for s in (-1, 1)]
            if rng.random() < st["lamps"]:
                on("s", paint("lamp", "#ffdf8c"), dx + 0.85, 1.85, 0.25, 0.22, 0.32, 0.22, half=front)
        elif model == "cross":
            dx = gx
        else:
            dx = 99
        if h > 1 and o.get("win"):
            for k, y in enumerate(storeys):
                wide = d * 0.43 if model == "over" and k == 0 else d / 2
                for x in (x0 - mw * 0.33, x0 + mw * 0.33):
                    if abs(x - dx) > 0.95 + size / 2 or (k > 0 and model != "cross"):
                        window("s", x, y, size, half=wide)
                # The back has windows too, and often a door.
                back = [x for x in (-mw * 0.32, mw * 0.3)]
                for n, x in enumerate(back):
                    if k == 0 and n == 0 and not plain and rng.random() < 0.6:
                        on("n", door, x - x0, 0.95 * step, 0.03, 0.95, 1.9 * step, 0.12, half=wide)
                        on("n", stone, x - x0, 1.98 * step, 0.05, 1.25, 0.14, 0.18, half=wide)
                    else:
                        window("n", x - x0, y, size, False, half=wide)
                for side in "ew":
                    at = x0 + mw / 2 if side == "e" else mw / 2 - x0
                    if model == "shed" and (side == "e") == (x0 < 0):
                        continue
                    for z in ((-0.26, 0.26) if d > 5.5 else (0.0,)):
                        window(side, z * d, y, size * 0.9, rng.random() < 0.5, half=at)
        # Under the roof.
        ends = "ns" if across else "ew"
        for side in ends:
            at = d / 2 if across else (x0 + mw / 2 if side == "e" else mw / 2 - x0)
            if h > 1 and rise > 1.1:
                if rng.random() < st["round"]:
                    on(side, stone, 0, h + rise * 0.3, 0.02, 0.42, 0.42, 0.08, "disc", half=at)
                    on(side, glow, 0, h + rise * 0.3, 0.07, 0.3, 0.3, 0.08, "disc", half=at)
                else:
                    window(side, 0, h + rise * 0.3, min(0.6, rise * 0.24), False, half=at)
        if not plain and model != "cross" and rise > 1.5 and rng.random() < st["rooms"]:
            # A room in the roof, with a window that looks out over the slope.
            sides = rng.choice((("e",), ("w",), ("e", "w"))) if across else rng.choice((("s",), ("s", "n"), ("s",)))
            for side in sides:
                span = w if across else md
                out_, t = 0.27, rise * (1 - 2 * 0.27)
                a, far = ahead[side], span * out_
                off = 0 if across else x0 + rng.choice((-0.2, 0.0, 0.2)) * mw
                x, z = math.cos(a) * off * (1 if side != "n" else -1) + math.sin(a) * far, math.cos(a) * far
                x = off if side in "sn" else math.sin(a) * far
                y = h + t
                box = (1.25, 1.35, span * 0.3)
                out.append(part("walls", wall, (x, up + y + 0.1, z), box, a))
                out.append(part("roof", roof, (x, up + y + 0.72, z), (box[2] + 0.35, 0.62, 1.7), a + math.pi / 2))
                out.append(part("ends", wall, (x, up + y + 0.76, z), (box[2], 0.5, 1.25), a + math.pi / 2))
                fx, fz = x + math.sin(a) * box[2] / 2, z + math.cos(a) * box[2] / 2
                for c, s, deep in ((stone, 0.84, 0.03), (glow, 0.66, 0.07)):
                    out.append(part("pane", c, (fx + math.sin(a) * deep, up + y + 0.28, fz + math.cos(a) * deep), (s, s, 0.08), a))
                out.append(part("pane", wood, (fx + math.sin(a) * 0.12, up + y + 0.28, fz + math.cos(a) * 0.12), (0.06, 0.66, 0.05), a))
        if o.get("frame") or rng.random() < st["beams"]:
            for side in "sn":
                low_ = h * cut
                for x in (-0.485, -0.17, 0.17, 0.485):
                    on(side, beam, x * mw, (h + low_) / 2, 0.0, 0.16, h - low_, 0.1)
                on(side, beam, 0, h - 0.08, 0.0, mw, 0.16, 0.1)
                if across:
                    on(side, beam, 0, h + rise * 0.45, 0.0, 0.14, rise * 0.85, 0.08)
        for i in range(int(rng.random() < st["patch"]) * 5):
            c = paint("thing", rng.choice(["#c8503c", "#3f7f86", "#e0a63c", "#7a5a96", "#f0dfb8", "#5f8a4a"]))
            s, along, t = rng.choice((-1, 1)), rng.uniform(-0.38, 0.38), rng.uniform(0.15, 0.75)
            half, long = (w / 2 + 0.3, d) if across else (md / 2 + 0.3, mw)
            lean, wide = math.atan2(rise, half), rng.uniform(0.7, 1.2)
            y, off = h + rise * (1 - t) + 0.14, s * half * t
            if across:
                out.append(part("board", c, (off, up + y, along * long), (wide, 0.06, wide * 0.9), 0, 0, -s * lean))
            else:
                out.append(part("board", c, (x0 + along * long, up + y, off), (wide, 0.06, wide * 0.9), 0, s * lean))
        for i in range(int(o.get("signs") or 0)):
            out.append(part("slab", paint("thing", ["#f0dfb8", "#e0a63c", "#3f8a86", "#d8492f"][i % 4]),
                            (self.rng.uniform(-0.45, 0.45) * w, up + self.rng.uniform(0.5, 0.95) * h, d / 2 + 0.09), (0.42, 0.32, 0.05)))
        if o.get("chim"):
            x, z = (x0 + mw * 0.27, -d * 0.16) if not across else (rng.choice((-1, 1)) * w * 0.17, -d * 0.24)
            out.append(part("slab", stone, (x, up + h + rise * 0.82, z), (0.56, rise * 0.9 + 0.4, 0.56)))
            out.append(part("board", stone, (x, up + h + rise * 1.27 + 0.2, z), (0.74, 0.16, 0.74)))
        return out, (w, d, h + rise + lift)

    def do_house(self, o, lift=0.0, extra=()):
        parts, (w, d, top) = self.house(o, lift + o.get("z", 0) / 10)
        self.turned(parts, o["ang"])
        x, y = o["x"], o["y"]
        self.thing(x, y, [*parts, *extra])
        px, py = (x - 720) / 10, (y - 450) / 7
        self.boxes.append([round(px, 2), round(py, 2), round(w / 2, 2), round(d / 2, 2), round(math.radians(o["ang"]), 3), round(top, 1)])
        if o.get("h", 0) > 0 and lift == 0:
            self.homes.append((x, y, w, d, o["ang"]))

    # ---- around the houses -------------------------------------------------------
    def yards(self, taken):
        """Fences, woodpiles, washing and something on the fire. They stand on grass, clear of
        everybody and of every road, and never close off a part of the town."""
        rng = random.Random("yards " + self.name)
        grass = self.grassy()
        before = self.reachable(taken[0]) if taken else None
        wood, pale = self.paint("thing", "#7a5638"), self.paint("thing", "#a87f54")

        def free(x, y, room, apart):
            return (20 < x < 1420 and 20 < y < 880 and grass[int(y), int(x)] and self.free[int(y), int(x)] > room + 0.4 and self.clear(x, y, room)
                    and all(math.hypot((x - p[0]) / 10, (y - p[1]) / 7) > apart for p in taken))

        homes = [h for h in self.homes if h[2] < 12]
        rng.shuffle(homes)
        cooking = 0
        for n, (x, y, w, d, ang) in enumerate(homes[:16]):
            a = math.radians(ang)
            c, s = math.cos(a), math.sin(a)
            # A point beside the house: metres to its right, and metres in front of it.
            to = lambda u, v: (x + (u * c - v * s) * 10, y + (u * s + v * c) * 7)
            side = rng.choice((-1, 1))
            front = rng.choice((1, 1, -1))
            far = front * (d / 2 + rng.uniform(2.6, 3.4))
            kept = len(self.rounds), len(self.things)
            # A fence along the garden, with a gap where one walks in.
            posts = [to(u, far) for u in np.arange(-w / 2 - 1.2, w / 2 + 1.3, 1.5)]
            gap = rng.randrange(len(posts))
            high = rng.choice((0.85, 1.0))
            stand = [free(*p, 0.5, 2.6) and i != gap for i, p in enumerate(posts)]
            for i, p in enumerate(posts):
                if not stand[i]:
                    continue
                out = [self.part("board", wood, (0, high / 2 - 0.15, 0), (0.15, high + 0.5, 0.15))]
                if i + 1 < len(posts) and stand[i + 1]:
                    q = posts[i + 1]
                    dx, dz = (q[0] - p[0]) / 10, (q[1] - p[1]) / 7
                    lean = self.rise(*q) - self.rise(*p)
                    long = math.hypot(dx, dz)
                    for t in (0.42, 0.82):
                        out.append(self.part("board", pale, (dx / 2, high * t + lean / 2, dz / 2), (long + 0.16, 0.13, 0.07), math.atan2(-dz, dx), 0, math.atan2(lean, long)))
                self.thing(*p, out)
                self.solid(*p, 0.2, 0)
            if before is not None:
                after = self.reachable(taken[0])
                if after.sum() < before.sum() * 0.985 - 40 or any(not after[int(q[1] / 2), int(q[0] / 2)] for q in taken):
                    # It closed something off.
                    del self.rounds[kept[0]:]
                    del self.things[kept[1]:]
            # Something in the garden.
            spot = to(rng.uniform(-0.3, 0.3) * w, far - front * 1.5)
            if cooking < 4 and free(*spot, 0.9, 2.6):
                cooking += 1
                self.cooking(*spot, rng)
            beside = to(side * (w / 2 + 0.55), rng.uniform(-0.25, 0.2) * d)
            if free(*beside, 0.05, 1.8):
                self.pile(*beside, ang, rng)
            line = to(-side * (w / 2 + 2.6), 0)
            if n % 3 == 0 and free(*line, 1.2, 2.8):
                self.washing(*line, rng)

    def cooking(self, x, y, rng):
        iron, stone, wood = self.paint("thing", "#3b3844"), self.paint("thing", "stone"), self.paint("thing", "#6b4632")
        part = self.part
        out = [part("ball", iron, (0, 0.72, 0), (0.44, 0.36, 0.44)), part("disc", self.paint("thing", rng.choice(["#c8643c", "#d8a83c", "#8a9a4a"])), (0, 0.98, 0), (0.37, 0.6, 0.37))]
        for i in range(3):
            a = math.tau * i / 3 + 0.5
            out.append(part("stick", wood, (math.cos(a) * 0.42, 1.0, math.sin(a) * 0.42), (0.09, 2.2, 0.09), -a, 0, 0.36))
        out.append(part("stick", iron, (0, 1.45, 0), (0.05, 0.9, 0.05)))
        for i in range(6):
            a = math.tau * i / 6
            out.append(part("stone", stone, (math.cos(a) * 0.62, 0.08, math.sin(a) * 0.62), (0.2, 0.15, 0.18), a))
        for px, h, c in ((-0.15, 0.3, "#f08a2c"), (0.14, 0.36, "#f7c04a"), (0.0, 0.26, "#f5a83a")):
            out.append(part("cone", self.paint("lamp", c), (px, h * 0.6, 0.12 - px), (0.13, h, 0.13)))
        # Steam, and two stools for whoever waits.
        for i in range(3):
            out.append(part("ball", self.paint("thing", "#e6e2da"), (0.1 * math.sin(i * 2), 1.25 + 0.3 * i, 0.06 * i), (0.14 + 0.05 * i, 0.09 + 0.02 * i, 0.12 + 0.04 * i)))
        for a in (0.6, 2.7):
            out.append(part("round", wood, (math.cos(a) * 1.35, 0.2, math.sin(a) * 1.35), (0.26, 0.46, 0.26)))
        self.thing(x, y, out)
        self.solid(x, y, 0.55, 0)

    def pile(self, x, y, ang, rng):
        kind, part = rng.randrange(3), self.part
        bark, cut = self.paint("thing", "#6b4632"), self.paint("thing", "#d8b27a")
        out = []
        if kind == 0:
            for row in range(3):
                for i in range(5 - row):
                    z = (i - (4 - row) / 2) * 0.3
                    out.append(part("round", bark, (0, 0.15 + row * 0.26, z), (0.14, 0.9, 0.14), 0, 0, math.pi / 2))
                    out.append(part("disc", cut, (0.46, 0.15 + row * 0.26, z), (0.11, 0.3, 0.11), 0, 0, math.pi / 2))
        elif kind == 1:
            hoop = self.paint("thing", "#4a4650")
            for z, r in ((-0.35, 0.36), (0.42, 0.3)):
                out.append(part("round", bark, (0, r * 1.15, z), (r, r * 2.3, r)))
                out += [part("band", hoop, (0, r * t, z), (r * 1.06, 0.25, r * 1.06)) for t in (0.5, 1.8)]
        else:
            leaf = self.paint("crown", "meadow") if "meadow" in self.greens else self.paint("thing", "moss")
            out.append(part("board", bark, (0, 0.25, 0), (0.6, 0.5, 1.5)))
            out += [part("ball", leaf, (0, 0.58, z), (0.26, 0.24, 0.26)) for z in (-0.5, 0.0, 0.5)]
        self.turned(out, ang)
        self.thing(x, y, out)
        self.solid(x, y, 0.4, 0)

    def washing(self, x, y, rng):
        wood, rope, part = self.paint("thing", "#6b4632"), self.paint("thing", "#cbb890"), self.part
        out = [part("board", wood, (s * 1.5, 0.95, 0), (0.12, 2.1, 0.12)) for s in (-1, 1)]
        out.append(part("stick", rope, (0, 1.85, 0), (3.0, 0.04, 0.04)))
        for i in range(4):
            c = self.paint("thing", rng.choice(["#f0dfb8", "#c8503c", "#3f7f86", "#e0a63c", "#7a8fc0"]))
            tall = rng.uniform(0.6, 0.95)
            out.append(part("board", c, (-1.05 + 0.7 * i, 1.84 - tall / 2, 0.0), (0.52, tall, 0.05), rng.uniform(-0.12, 0.12)))
        self.turned(out, rng.choice((0, 20, -25, 60)))
        self.thing(x, y, out)
