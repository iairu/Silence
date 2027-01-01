#!/usr/bin/env python3
"""Finds out how few corners each painted shape needs to look the same.

    models.py CONSOLE.txt game/app/data/models.json

CONSOLE.txt is what the game writes to the browser's console when it was built with
`--features measure`. Every shape is drawn from all around, in the proportions it is used
in. Then the strokes that show the least are taken away, and the solid body inside is
decimated, a little at a time, for as long as the pictures stay the same. So each shape
ends up at a limit of its own."""
import json, re, sys
from multiprocessing import Pool
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter

PX = 150
# What may change: the average brightness, and the outline.
TONE, OUTLINE = 0.022, 0.012
DABS = np.asarray(Image.open(Path(__file__).parent.parent / "game/app/assets/dabs.png").convert("RGB"), dtype=np.float32) / 255
SUN = np.array([0.45, 0.8, 0.4]) / np.linalg.norm([0.45, 0.8, 0.4])

# Shapes that are stretched: thin and long, or wide and flat.
LONG = [(1, 1, 1), (0.2, 0.2, 1), (0.2, 1, 0.2), (1, 0.15, 1)]


def read(line):
    """One shape from the console."""
    text = line[line.index("MODEL ") + 6 : line.rindex(")") + 1]
    head, rest = text[1:].split("[", 1)
    cover, edge, long, wide, body = [float(x) for x in head.split(",")[:5]]
    lists = re.findall(r"\[([^\[\]]*)\]", "[" + rest)
    number = lambda t: np.array(re.findall(r"-?\d+(?:\.\d+)?(?:e-?\d+)?", re.sub(r"Vec\d", "", t)), dtype=np.float64)
    points, normals, runs, cards, dabs, faces = [number(t) for t in lists[:6]]
    return dict(key="%d %d %g %g %d" % (cover, edge, long, wide, body), body=int(body), p=points.reshape(-1, 3), n=normals.reshape(-1, 3),
                run=runs.reshape(-1, 4)[:, :3], card=cards.reshape(-1, 4), dab=dabs.reshape(-1, 2), faces=faces.astype(int).reshape(-1, 3))


def views(count):
    i = np.arange(count) + 0.5
    up = 0.9 - 1.2 * i / count
    turn = i * 2.39996
    out = np.sqrt(1 - up**2)
    return np.stack([out * np.cos(turn), up, out * np.sin(turn)], 1)


def unit(v):
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)


def draw(m, scale, eye, strokes, body, flat):
    """The picture, and which stroke each dot shows: 0 nothing, 1 the body."""
    right = unit(np.cross([0, 1, 0], eye))
    above = np.cross(eye, right)
    s = np.array(scale, dtype=float)
    at, normal = m["p"] * s, unit(m["n"] / s)
    far = np.abs(m["p"][: max(m["body"], 1)] * s).max() * 1.75 + m["card"][:, 0].max() * 0.3
    tone, depth, who = np.zeros((PX, PX)), np.full((PX, PX), -1e9), np.zeros((PX, PX), int)

    def place(c):
        return np.stack([c @ right, c @ above, c @ eye], -1) * [PX / 2 / far, -PX / 2 / far, 1] + [PX / 2, PX / 2, 0]

    def face(q, shade, name, uv=None):
        a, b, c = q
        lo = np.maximum(np.floor(q[:, :2].min(0)).astype(int), 0)
        hi = np.minimum(np.ceil(q[:, :2].max(0)).astype(int) + 1, PX)
        if (hi <= lo).any():
            return
        area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
        if abs(area) < 1e-9:
            return
        y, x = np.mgrid[lo[1] : hi[1], lo[0] : hi[0]] + 0.5
        u = ((x - a[0]) * (c[1] - a[1]) - (y - a[1]) * (c[0] - a[0])) / area
        v = ((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])) / area
        ok = (u >= 0) & (v >= 0) & (u + v <= 1)
        z = a[2] + u * (b[2] - a[2]) + v * (c[2] - a[2])
        cut = (slice(lo[1], hi[1]), slice(lo[0], hi[0]))
        ok &= z > depth[cut]
        light = shade
        if uv is not None:
            t = uv[0] + u[..., None] * (uv[1] - uv[0]) + v[..., None] * (uv[2] - uv[0])
            paint = DABS[np.clip((t[..., 1] * DABS.shape[0]).astype(int), 0, DABS.shape[0] - 1), np.clip((t[..., 0] * DABS.shape[1]).astype(int), 0, DABS.shape[1] - 1)]
            ok &= paint[..., 0] >= 0.2
            light = shade * (0.9 + 0.2 * paint[..., 1])
        tone[cut] = np.where(ok, light, tone[cut])
        depth[cut] = np.where(ok, z, depth[cut])
        who[cut] = np.where(ok, name, who[cut])

    lit = 0.45 + 0.55 * np.clip(normal @ SUN, 0, 1)
    seen = place(at)
    for f in map(list, body):
        if normal[f].mean(0) @ eye > -0.3:
            face(seen[f], lit[f].mean(), 1)
    for k in strokes:
        i = m["body"] + 4 * k
        nor, run, card = normal[i], m["run"][i] * s, m["card"][i : i + 4]
        side = np.cross(m["n"][i], m["run"][i]) * s
        kind, turning = card[0, 2], nor @ eye
        part = kind % 1
        if flat:
            if turning < 0:
                continue
            corners = at[i] + run * card[:, :1] + side * card[:, 1:2] + nor * (0.02 + 0.02 * part) * far * 0.15
        else:
            edge = kind > 2.5
            if turning < -0.3 or (edge and abs(turning) > 0.5):
                continue
            if np.linalg.norm(side) > 1.4 * np.linalg.norm(run):
                run, side = side, run
            lrun, lside = run - eye * (run @ eye), side - eye * (side @ eye)
            long = max(np.linalg.norm(lrun), 0.5 * np.linalg.norm(run))
            wide = max(np.linalg.norm(lside), 0.5 * np.linalg.norm(side), 0.24 * long)
            along = unit(lrun + 0.001 * (right + above))
            corners = at[i] + along * long * card[:, :1] + np.cross(eye, along) * wide * card[:, 1:2]
            corners = corners + eye * ((part - 0.5) * long * 0.15 - 0.2 * wide + (0.3 * wide if edge else 0))
        shade = lit[i] * (0.82 + 0.36 * ((part * 7.3) % 1)) * ({3: 1.2}.get(int(kind), 1))
        q = place(corners)
        uv = m["dab"][i : i + 4]
        face(q[[0, 1, 2]], shade, k + 2, uv[[0, 1, 2]])
        face(q[[0, 2, 3]], shade, k + 2, uv[[0, 2, 3]])
    return tone, who


def collapse(m, faces, target):
    """Takes corners out of the solid body, those first that change its form the least."""
    p = m["p"]
    _, weld = np.unique(np.round(p[: m["body"]], 4), axis=0, return_inverse=True)
    weld = weld.reshape(-1)
    faces = [tuple(f) for f in faces if len({weld[i] for i in f}) == 3]
    place = {w: p[np.nonzero(weld == w)[0][0]] for w in set(weld)}
    cost = {w: np.zeros((4, 4)) for w in place}
    for f in faces:
        a, b, c = (place[weld[i]] for i in f)
        n = np.cross(b - a, c - a)
        size = np.linalg.norm(n)
        if size > 1e-12:
            plane = np.append(n / size, -(n / size) @ a)
            for i in f:
                cost[weld[i]] += np.outer(plane, plane) * size
    while len({weld[i] for f in faces for i in f}) > target:
        best = None
        for a, b in {(weld[f[i]], weld[f[j]]) for f in faces for i in range(3) for j in range(3) if i != j}:
            at = np.append(place[b], 1)
            c = at @ (cost[a] + cost[b]) @ at + 1e-6 * np.linalg.norm(place[a] - place[b])
            if best is None or c < best[0]:
                # Nothing may turn inside out.
                good = True
                for f in faces:
                    w = [weld[i] for i in f]
                    if a in w and b not in w:
                        old = np.cross(place[w[1]] - place[w[0]], place[w[2]] - place[w[0]])
                        q = [place[b] if x == a else place[x] for x in w]
                        new = np.cross(q[1] - q[0], q[2] - q[0])
                        if old @ new <= 0.2 * np.linalg.norm(old) * np.linalg.norm(new):
                            good = False
                            break
                if good:
                    best = (c, a, b)
        if best is None:
            break
        _, a, b = best
        cost[b] += cost[a]
        others = [i for i in range(m["body"]) if weld[i] == b]
        # Of the corners at the new point, take the one that faces the same way.
        like = lambda i: max(others, key=lambda o: m["n"][o] @ m["n"][i])
        faces = [tuple(like(i) if weld[i] == a else i for i in f) for f in faces if not {a, b} <= {weld[i] for i in f}]
    return faces


def few(m):
    flat = m["card"][-1, 3] > 3.5 or m["key"] in FLATS
    count = (len(m["p"]) - m["body"]) // 4
    body = [tuple(f) for f in m["faces"] if f[0] < m["body"]]
    looks = [(s, e) for s in (LONG if m["key"] in STRETCHED else [(1, 1, 1)]) for e in views(6 if m["key"] in STRETCHED else 12)]

    def pictures(strokes, body):
        return [draw(m, s, e, strokes, body, flat) for s, e in looks]

    soft = lambda t: gaussian_filter(t, 1.0)
    full = pictures(range(count), body)
    want = [(soft(t), w > 0) for t, w in full]

    def same(now):
        worst = [0, 0]
        for (t, w), (was, out) in zip(now, want):
            size = max(out.sum(), 1)
            worst[0] = max(worst[0], np.abs(soft(t) - was)[out].mean() / max(was[out].mean(), 1e-3))
            worst[1] = max(worst[1], ((w > 0) != out).sum() / size)
        return worst[0] < TONE and worst[1] < OUTLINE

    # The body first: it only shows where no stroke lies.
    corners = len({tuple(np.round(m["p"][i], 4)) for f in body for i in f})
    if corners > 30:
        for part in (0.25, 0.35, 0.5, 0.7):
            less = collapse(m, body, int(corners * part))
            if same(pictures(range(count), less)):
                body = less
                break
    kept, now = list(range(count)), pictures(range(count), body)
    while len(kept) > 6:
        shows = np.zeros(count)
        for _, w in now:
            share = np.bincount(w.ravel(), minlength=count + 2)[2:] / max((w > 0).sum(), 1)
            shows = np.maximum(shows, share)
        order = sorted(kept, key=lambda k: shows[k])
        for part in (0.12, 0.04):
            gone = set(order[: max(1, int(len(kept) * part))])
            less = [k for k in kept if k not in gone]
            next_ = pictures(less, body)
            if same(next_):
                break
        else:
            break
        kept, now = less, next_
    used = lambda faces: len({i for f in faces for i in f})
    before, after = used([f for f in m["faces"] if f[0] < m["body"]]) + 4 * count, used(body) + 4 * len(kept)
    print(f"{m['key']:28} {before:5} -> {after:5} corners, {100 * after / before:.0f} %  (body {used(body)}, strokes {len(kept)} of {count})", flush=True)
    return m["key"], dict(body=[int(i) for f in body for i in f], strokes=kept)


# Roofs, gables and walls: their strokes lie flat on them.
FLATS = {"210 50 0.15 0.1 12", "44 10 0.2 0.12 6", "210 50 0.15 0.1 18", "190 46 0.2 0.11 24", "190 46 0.2 0.11 124", "190 46 0.2 0.11 41"}
STRETCHED = {"50 16 0.38 0.3 24", "70 24 0.45 0.2 102", "70 24 0.45 0.2 82", "70 24 0.45 0.2 65", "46 14 0.62 0.46 150"}

if __name__ == "__main__":
    shapes = {}
    for line in open(sys.argv[1], errors="replace"):
        if "MODEL " in line:
            m = read(line)
            shapes.setdefault(m["key"], m)
    # A blade of grass or a mark on the ground has nothing to spare.
    shapes = [m for m in shapes.values() if len(m["p"]) > 80]
    only = sys.argv[3:]
    shapes = [m for m in shapes if not only or m["key"] in only]
    with Pool(4) as pool:
        done = dict(pool.imap_unordered(few, sorted(shapes, key=lambda m: -len(m["p"]))))
    json.dump(dict(sorted(done.items())), open(sys.argv[2], "w"), separators=(",", ":"))
