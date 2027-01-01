"""Where people work: a forge beside the smith, an oven beside the baker. towns.py places them."""
import math

# Who works at what, and where: first the person, then each thing and how far it is turned.
# All in metres from the middle of the town, x to the east and y to the south.
WORK = {
    "noonstead": {
        "Old blacksmith": ((3.4, -25.6), [("forge", 6.1, -27.0, 0), ("anvil", 4.9, -25.0, 0), ("tools", 8.6, -27.4, 0)]),
        "Pie maker": ((-23.4, -26.9), [("oven", -26.9, -27.4, 0), ("pies", -23.2, -25.5, 0), ("apples", -20.6, -27.2, 0)]),
        "Baker": ((-29.3, 6.6), [("oven", -31.9, 5.6, 0), ("loaves", -27.0, 6.2, 0)]),
        "Tailor": ((29.1, 6.2), [("clothes", 32.4, 5.6, 0), ("cloth", 26.3, 6.0, 0), ("dummy", 30.9, 7.4, 0)]),
        "Cobbler": ((41.4, 9.0), [("bench", 43.5, 9.6, 0), ("shoes", 41.3, 7.3, 0)]),
    },
}


class Crafts:
    def crafts(self, folk):
        """Puts everybody of this town to work. Call it before the yards."""
        for person, (at, things) in WORK.get(self.name, {}).items():
            who = next(p for p in folk if p["who"] == person)
            who["at"] = dict(x=at[0], y=at[1])
            for what, x, y, ang in things:
                out, room = getattr(self, "craft_" + what)()
                self.turned(out, ang)
                x, y = x * 10 + 720, y * 7 + 450
                self.thing(x, y, out)
                self.solid(x, y, *room)

    def legs(self, wide, deep, high, c="#6b4632"):
        wood = self.paint("thing", c)
        return [self.part("board", wood, (a * (wide / 2 - 0.08), high / 2, b * (deep / 2 - 0.08)), (0.12, high, 0.12)) for a in (-1, 1) for b in (-1, 1)]

    def bench_top(self, wide, deep, high, c="#a87f54"):
        return [*self.legs(wide, deep, high), self.part("board", self.paint("thing", c), (0, high, 0), (wide, 0.12, deep))]

    def fire(self, x, y, z, big=1.0):
        return [self.part("cone", self.paint("lamp", c), (x + px * big, y + h * big * 0.6, z + pz * big), (0.13 * big, h * big, 0.13 * big))
                for px, pz, h, c in ((-0.18, 0.0, 0.34, "#f08a2c"), (0.16, 0.05, 0.42, "#f7c04a"), (0.0, -0.08, 0.30, "#f5a83a"))]

    def craft_oven(self):
        """A round brick oven with a fire in its mouth."""
        brick, dark, clay = self.paint("thing", "#b0643f"), self.paint("thing", "#2e2430"), self.paint("thing", "#d8b48a")
        part = self.part
        out = [part("board", self.paint("thing", "stone"), (0, 0.35, 0), (2.1, 0.7, 1.9)), part("ball", clay, (0, 0.75, -0.05), (0.98, 0.98, 0.88))]
        out.append(part("board", dark, (0, 1.0, 0.80), (0.78, 0.56, 0.12)))
        for i in range(7):
            a = math.pi * i / 6
            out.append(part("board", brick, (math.cos(a) * 0.52, 0.98 + math.sin(a) * 0.42, 0.86), (0.20, 0.17, 0.18), 0, 0, a + math.pi / 2))
        out += self.fire(0, 0.76, 0.86, 0.9)
        out += [part("board", brick, (0.35, 1.9, -0.35), (0.42, 1.0, 0.42)), part("board", dark, (0.35, 2.42, -0.35), (0.28, 0.06, 0.28))]
        # The long shovel for the loaves leans against it.
        wood = self.paint("thing", "#a87f54")
        out += [part("stick", wood, (1.22, 1.05, 0.55), (0.06, 2.1, 0.06), 0, 0.12, 0.10), part("board", wood, (1.12, 2.1, 0.43), (0.36, 0.5, 0.05), 0, 0.12, 0.10)]
        return out, (1.15, 2)

    def craft_pies(self):
        """Pies on the go: some baked, one with its lid still open, and a rolling pin."""
        crust, dish, flour = self.paint("thing", "#d99a4a"), self.paint("thing", "#8a5a3c"), self.paint("thing", "#f0e6d2")
        part = self.part
        out = self.bench_top(2.6, 0.9, 0.84)
        for i, x in enumerate((-0.95, -0.32, 0.32)):
            out.append(part("round", dish, (x, 0.95, 0.05), (0.27, 0.12, 0.27)))
            if i == 2:
                out += [part("ball", self.paint("thing", c), (x + 0.1 * math.cos(a), 1.02, 0.05 + 0.1 * math.sin(a)), (0.08, 0.06, 0.08)) for a, c in ((0, "#c8402f"), (1.6, "#e0a63c"), (3.1, "#c8402f"), (4.7, "#9ab04a"))]
                continue
            out.append(part("ball", crust, (x, 1.0, 0.05), (0.26, 0.11, 0.26)))
            out += [part("board", self.paint("thing", "#f0c070"), (x, 1.11, 0.05), (0.42, 0.03, 0.05), t) for t in (0.5, 2.1)]
        out += [part("disc", flour, (0.95, 0.91, 0.08), (0.26, 0.6, 0.24)), part("round", self.paint("thing", "#c89a66"), (0.95, 1.0, -0.12), (0.07, 0.6, 0.07), 0, 0, math.pi / 2)]
        return out, (0.95, 0)

    def craft_apples(self):
        wood, part = self.paint("thing", "#8a5f3c"), self.part
        out = [part("board", wood, (0, 0.28, 0), (1.1, 0.56, 0.8)), part("board", self.paint("thing", "#4a3426"), (0, 0.57, 0), (0.96, 0.03, 0.66))]
        for i in range(8):
            c = self.paint("thing", ("#c8402f", "#9ab04a", "#d8702f")[i % 3])
            out.append(part("ball", c, (-0.36 + 0.24 * (i % 4), 0.63, -0.17 + 0.32 * (i // 4)), (0.13, 0.12, 0.13)))
        return out, (0.6, 0)

    def craft_loaves(self):
        """A rack with today's bread, and a sack of flour."""
        part, bread, pale = self.part, self.paint("thing", "#c98a45"), self.paint("thing", "#e0b070")
        out = self.legs(1.9, 0.8, 1.7)
        for row, y in enumerate((0.55, 1.05, 1.55)):
            out.append(part("board", self.paint("thing", "#a87f54"), (0, y, 0), (1.9, 0.07, 0.8)))
            for i in range(4):
                x = -0.68 + 0.45 * i
                out.append(part("ball", bread if (i + row) % 2 else pale, (x, y + 0.13, 0.08), (0.2, 0.13, 0.26) if row != 1 else (0.17, 0.15, 0.17)))
        sack = self.paint("thing", "#e6dcc4")
        out += [part("ball", sack, (1.35, 0.36, 0.1), (0.32, 0.4, 0.3)), part("ball", sack, (1.35, 0.78, 0.1), (0.14, 0.12, 0.13))]
        return out, (1.0, 0)

    def craft_forge(self):
        """An open hearth with coals, a hood above it and bellows at its side."""
        stone, iron, coal = self.paint("thing", "stone"), self.paint("thing", "#4a4650"), self.paint("thing", "#2e2430")
        part = self.part
        out = [part("board", stone, (0, 0.45, 0), (1.9, 0.9, 1.3)), part("board", coal, (0, 0.91, 0.05), (1.5, 0.08, 0.95))]
        for i in range(6):
            out.append(part("stone", self.paint("lamp", ("#f08a2c", "#d8502a", "#f7c04a")[i % 3]), (-0.45 + 0.18 * i, 0.98, 0.1 * (-1) ** i), (0.13, 0.1, 0.12), i))
        out += self.fire(0, 0.96, 0.0, 1.2)
        out += [part("board", stone, (x, 1.45, -0.5), (0.24, 1.1, 0.24)) for x in (-0.8, 0.8)]
        out += [part("cone", stone, (0, 2.45, -0.3), (0.95, 1.1, 0.75)), part("board", stone, (0, 3.2, -0.3), (0.5, 1.1, 0.5))]
        leather = self.paint("thing", "#8a4f35")
        out += [part("board", self.paint("thing", "#6b4632"), (-1.4, 0.75, 0), (0.75, 0.07, 0.6), 0, 0, 0.18), part("ball", leather, (-1.4, 0.62, 0), (0.36, 0.17, 0.27)), part("board", self.paint("thing", "#6b4632"), (-1.4, 0.45, 0), (0.75, 0.07, 0.6))]
        return out, (1.25, 2.6)

    def craft_anvil(self):
        iron, part = self.paint("thing", "#5a5866"), self.part
        out = [part("round", self.paint("thing", "#6b4632"), (0, 0.27, 0), (0.34, 0.54, 0.34)), part("board", iron, (0, 0.62, 0), (0.36, 0.18, 0.26)),
               part("board", iron, (0, 0.80, 0), (0.78, 0.2, 0.3)), part("cone", iron, (-0.55, 0.81, 0), (0.12, 0.4, 0.12), 0, 0, math.pi / 2)]
        out += [part("board", self.paint("lamp", "#f08a2c"), (0.16, 0.93, 0.02), (0.5, 0.05, 0.08), 0.5),
                part("board", iron, (0.05, 0.99, 0.26), (0.24, 0.14, 0.14), 0.3), part("stick", self.paint("thing", "#a87f54"), (0.16, 0.97, 0.5), (0.05, 0.05, 0.5), 0.3)]
        return out, (0.45, 0)

    def craft_tools(self):
        """A frame with horseshoes, hammers and a blade, and the bucket below."""
        iron, wood, part = self.paint("thing", "#6a6876"), self.paint("thing", "#6b4632"), self.part
        out = [part("board", wood, (x, 0.95, 0), (0.12, 1.9, 0.12)) for x in (-0.85, 0.85)] + [part("board", wood, (0, y, 0), (1.9, 0.12, 0.08)) for y in (1.0, 1.75)]
        for x in (-0.55, -0.15):
            out += [part("board", iron, (x + s * 0.11, 1.48, 0.08), (0.06, 0.28, 0.05), 0, 0, s * 0.12) for s in (-1, 1)] + [part("board", iron, (x, 1.34, 0.08), (0.2, 0.06, 0.05))]
        out += [part("stick", self.paint("thing", "#a87f54"), (0.25, 1.4, 0.08), (0.05, 0.6, 0.05)), part("board", iron, (0.25, 1.16, 0.08), (0.26, 0.14, 0.14))]
        out += [part("board", iron, (0.6, 1.3, 0.08), (0.1, 0.8, 0.04)), part("board", wood, (0.6, 1.72, 0.08), (0.3, 0.06, 0.08))]
        out += [part("round", wood, (-0.45, 0.25, 0.4), (0.27, 0.5, 0.27)), part("disc", self.paint("thing", "#5f93a8"), (-0.45, 0.5, 0.4), (0.22, 0.5, 0.22))]
        return out, (0.9, 0)

    def craft_clothes(self):
        """A rail with finished coats, shirts and a dress on it."""
        wood, part = self.paint("thing", "#6b4632"), self.part
        out = [part("board", wood, (s * 1.45, 1.0, 0), (0.12, 2.0, 0.12)) for s in (-1, 1)] + [part("board", wood, (s * 1.45, 0.06, 0), (0.12, 0.12, 0.9)) for s in (-1, 1)]
        out.append(part("stick", self.paint("thing", "#a87f54"), (0, 1.95, 0), (3.0, 0.08, 0.08)))
        for i, (c, tall, skirt) in enumerate((("#3f7f86", 1.15, 0), ("#c8503c", 1.3, 1), ("#e0a63c", 0.8, 0), ("#5f6aa0", 1.2, 0), ("#efe2c2", 1.35, 1))):
            x, cloth = -1.12 + 0.56 * i, self.paint("thing", c)
            out.append(part("board", cloth, (x, 1.84 - tall * 0.3, 0), (0.42, tall * 0.6, 0.2)))
            out.append(part("cone" if skirt else "board", cloth, (x, 1.84 - tall * 0.72, 0), (0.33, tall * 0.7, 0.2) if skirt else (0.46, tall * 0.5, 0.22)))
            out += [part("board", cloth, (x + s * 0.25, 1.52, 0), (0.13, 0.6, 0.16), 0, 0, s * 0.18) for s in (-1, 1)]
        return out, (1.0, 0)

    def craft_cloth(self):
        """The cutting table: rolls of cloth, a piece half cut, and shears."""
        part = self.part
        out = self.bench_top(2.0, 0.95, 0.84)
        for i, c in enumerate(("#c8503c", "#3f7f86", "#e0a63c")):
            out.append(part("round", self.paint("thing", c), (-0.62 + 0.13 * (i == 2), 1.0 + 0.2 * (i == 2), -0.24 + 0.27 * (i % 2)), (0.13, 0.85, 0.13), 0, 0, math.pi / 2))
        out += [part("board", self.paint("thing", "#5f6aa0"), (0.45, 0.915, 0.08), (0.85, 0.03, 0.8)), part("board", self.paint("thing", "#5f6aa0"), (0.45, 0.62, 0.5), (0.85, 0.6, 0.03))]
        iron = self.paint("thing", "#8a8898")
        out += [part("board", iron, (0.5, 0.95, 0.1), (0.4, 0.03, 0.05), t) for t in (0.4, 0.75)]
        return out, (0.95, 0)

    def craft_dummy(self):
        """A dummy that wears the coat not finished yet."""
        wood, part, cloth = self.paint("thing", "#6b4632"), self.part, self.paint("thing", "#8a4f6a")
        out = [part("round", wood, (0, 0.45, 0), (0.05, 0.9, 0.05)), part("disc", wood, (0, 0.06, 0), (0.28, 1, 0.28)), part("ball", cloth, (0, 1.28, 0), (0.25, 0.36, 0.19)),
               part("cone", cloth, (0, 0.95, 0), (0.36, 0.7, 0.3)), part("round", wood, (0, 1.68, 0), (0.06, 0.16, 0.06)), part("board", self.paint("thing", "#e0a63c"), (0.03, 1.25, 0.2), (0.05, 0.5, 0.03))]
        return out, (0.3, 0)

    def boot(self, x, y, z, c, turn=0.0):
        leather, sole = self.paint("thing", c), self.paint("thing", "#3b2a24")
        px, pz = math.sin(turn), math.cos(turn)
        return [self.part("round", leather, (x, y + 0.22, z), (0.085, 0.34, 0.085)), self.part("ball", leather, (x + px * 0.09, y + 0.08, z + pz * 0.09), (0.09, 0.08, 0.17), turn),
                self.part("board", sole, (x + px * 0.07, y + 0.015, z + pz * 0.07), (0.16, 0.035, 0.34), turn)]

    def craft_bench(self):
        """The cobbler's bench: a boot on the last, a hammer, nails, and leather over the side."""
        part = self.part
        out = self.bench_top(1.9, 0.85, 0.74)
        out += [part("round", self.paint("thing", "#5a5866"), (-0.45, 0.95, 0), (0.05, 0.34, 0.05)), *self.boot(-0.45, 1.08, -0.02, "#8a4f35", 1.2)]
        out += [part("stick", self.paint("thing", "#a87f54"), (0.1, 0.83, 0.15), (0.38, 0.05, 0.05), 0.4), part("board", self.paint("thing", "#5a5866"), (0.27, 0.85, 0.08), (0.1, 0.1, 0.2), 0.4)]
        out += [part("round", self.paint("thing", "#8a5a3c"), (0.02, 0.86, -0.22), (0.1, 0.12, 0.1)), part("board", self.paint("thing", "#a8623c"), (0.66, 0.815, 0.08), (0.42, 0.03, 0.72)), part("board", self.paint("thing", "#a8623c"), (0.66, 0.55, 0.45), (0.42, 0.52, 0.03))]
        out.append(part("round", self.paint("thing", "#6b4632"), (-0.5, 0.22, 0.85), (0.24, 0.44, 0.24)))
        return out, (0.9, 0)

    def craft_shoes(self):
        """Finished pairs on two shelves."""
        out = self.legs(1.9, 0.6, 1.3)
        for row, y in enumerate((0.45, 1.15)):
            out.append(self.part("board", self.paint("thing", "#a87f54"), (0, y, 0), (1.9, 0.08, 0.6)))
            for i, c in enumerate(("#8a4f35", "#c8503c", "#3f5f6a") if row else ("#4a3a34", "#c89a4a", "#7a5a86")):
                for s in (-0.11, 0.11):
                    out += self.boot(-0.6 + 0.6 * i + s, y + 0.04, 0.0, c)
        return out, (0.95, 0)
