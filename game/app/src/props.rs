//! The things quests are about, standing where one can look at them.

use bevy::prelude::*;

use crate::{
    actors::{Kit, turned},
    dress,
};

/// A mesh, its paint, where its middle is and how large it is. Slabs count in
/// whole sizes, balls and dots in half sizes, sticks are one wide and two long.
type Piece = (&'static str, &'static str, [f32; 3], [f32; 3]);

/// A table, four legs and a top, with this cloth over it.
fn table(cloth: &'static str) -> Vec<Piece> {
    let mut out = vec![
        ("slab", "wood", [0.0, 0.72, 0.0], [1.5, 0.08, 0.9]),
        ("slab", cloth, [0.0, 0.77, 0.0], [0.7, 0.03, 0.96]),
    ];
    for (x, z) in [(-0.66, -0.36), (0.66, -0.36), (-0.66, 0.36), (0.66, 0.36)] {
        out.push(("stick", "wood", [x, 0.35, z], [0.09, 0.35, 0.09]));
    }
    out
}

fn bowl(x: f32, y: f32, z: f32, inside: &'static str) -> [Piece; 2] {
    [
        ("dot", "crust", [x, y, z], [0.15, 0.08, 0.15]),
        ("dot", inside, [x, y + 0.05, z], [0.12, 0.035, 0.12]),
    ]
}

fn plate(x: f32, y: f32, z: f32, food: &'static str) -> [Piece; 2] {
    [
        ("dot", "flour", [x, y, z], [0.17, 0.02, 0.17]),
        ("dot", food, [x, y + 0.04, z], [0.09, 0.05, 0.07]),
    ]
}

fn sack(x: f32, z: f32) -> [Piece; 4] {
    [
        ("ball", "cream", [x, 0.30, z], [0.30, 0.34, 0.26]),
        ("ball", "cream", [x, 0.66, z], [0.13, 0.12, 0.12]),
        ("dot", "crimson", [x, 0.58, z], [0.12, 0.035, 0.11]),
        ("dot", "flour", [x + 0.22, 0.03, z + 0.22], [0.22, 0.03, 0.16]),
    ]
}

fn post(tall: f32, paint: &'static str) -> Piece {
    ("stick", paint, [0.0, tall / 2.0, 0.0], [0.11, tall / 2.0, 0.11])
}

/// A lamp on a post, `lit` or still dark.
fn lamp(lit: bool) -> Vec<Piece> {
    let glass = if lit { "fire" } else { "navy" };
    vec![
        post(1.7, "wood"),
        ("slab", "dark", [0.0, 1.72, 0.0], [0.38, 0.06, 0.38]),
        ("dot", glass, [0.0, 1.92, 0.0], [0.13, 0.18, 0.13]),
        ("stick", "dark", [-0.15, 1.92, -0.15], [0.03, 0.19, 0.03]),
        ("stick", "dark", [0.15, 1.92, -0.15], [0.03, 0.19, 0.03]),
        ("stick", "dark", [-0.15, 1.92, 0.15], [0.03, 0.19, 0.03]),
        ("stick", "dark", [0.15, 1.92, 0.15], [0.03, 0.19, 0.03]),
        ("cone", "dark", [0.0, 2.22, 0.0], [0.56, 0.24, 0.56]),
    ]
}

/// An open book on a stand.
fn book(ink: &'static str) -> Vec<Piece> {
    vec![
        post(0.9, "wood"),
        ("slab", "boot", [0.0, 0.93, 0.0], [0.62, 0.04, 0.44]),
        ("slab", "flour", [-0.15, 0.97, 0.0], [0.27, 0.05, 0.38]),
        ("slab", "flour", [0.15, 0.97, 0.0], [0.27, 0.05, 0.38]),
        ("slab", ink, [-0.15, 1.0, -0.08], [0.19, 0.01, 0.03]),
        ("slab", ink, [-0.15, 1.0, 0.02], [0.19, 0.01, 0.03]),
        ("slab", ink, [0.15, 1.0, -0.03], [0.19, 0.01, 0.03]),
    ]
}

fn drum(x: f32, z: f32, tall: f32, paint: &'static str) -> [Piece; 4] {
    [
        ("stick", paint, [x, tall / 2.0, z], [0.52, tall / 2.0, 0.52]),
        ("dot", "flour", [x, tall, z], [0.25, 0.03, 0.25]),
        ("stick", "gold", [x, tall - 0.06, z], [0.56, 0.03, 0.56]),
        ("stick", "gold", [x, 0.08, z], [0.56, 0.03, 0.56]),
    ]
}

/// Footprints in a row, `n` of them, `big` metres long.
fn tracks(n: usize, big: f32) -> Vec<Piece> {
    (0..n)
        .flat_map(|i| {
            let side = if i % 2 == 0 { 0.16 } else { -0.16 };
            let at = (i as f32 - n as f32 / 2.0) * big * 1.5;
            [
                ("mark", "rut", [at, 0.0, side], [big * 0.76, 0.02, big * 0.4]),
                ("mark", "rut", [at - big * 0.52, 0.0, side], [big * 0.34, 0.02, big * 0.3]),
            ]
        })
        .collect()
}

fn ruts(deep: f32) -> Vec<Piece> {
    // Two long marks of a wheel, broken here and there, pressed into the ground.
    (0..10)
        .map(|i| {
            let (x, side) = ((i / 2) as f32 * 0.95 - 1.9, if i % 2 == 0 { -0.5 } else { 0.5 });
            let (off, long) = (0.05 * (i as f32 * 2.3).sin(), 1.25 + 0.2 * (i as f32 * 1.7).cos());
            ("mark", "rut", [x, 0.0, side + off], [long, 0.02, deep])
        })
        .collect()
}

/// What lies there on a small errand, by the word it has for it.
fn shown(what: &str, i: usize) -> Vec<Piece> {
    let paint = ["crimson", "teal", "gold", "violet"][i % 4];
    let mut out = vec![];
    match what {
        "apple" => {
            out.push(post(1.3, "trunk"));
            for (x, y, z) in [(0.0, 1.55, 0.0), (0.3, 1.35, 0.1), (-0.28, 1.4, -0.1)] {
                out.push(("ball", "green", [x, y, z], [0.34, 0.26, 0.32]));
                out.push(("dot", "crimson", [x + 0.1, y - 0.16, z + 0.28], [0.08, 0.08, 0.08]));
            }
        }
        "barrel" => out.extend([
            ("stick", "wood", [0.0, 0.45, 0.0], [0.72, 0.45, 0.72]),
            ("stick", "steel", [0.0, 0.2, 0.0], [0.76, 0.04, 0.76]),
            ("stick", "steel", [0.0, 0.7, 0.0], [0.76, 0.04, 0.76]),
        ]),
        "basket" => out.extend([
            ("stick", "straw", [0.0, 0.2, 0.0], [0.5, 0.2, 0.5]),
            ("dot", "cream", [0.0, 0.38, 0.0], [0.2, 0.08, 0.2]),
            ("slab", "straw", [0.0, 0.62, 0.0], [0.46, 0.04, 0.05]),
        ]),
        "bell" => out.extend([
            ("slab", "wood", [-0.4, 0.7, 0.0], [0.1, 1.4, 0.1]),
            ("slab", "wood", [0.4, 0.7, 0.0], [0.1, 1.4, 0.1]),
            ("slab", "wood", [0.0, 1.42, 0.0], [1.0, 0.1, 0.12]),
            ("cone", "gold", [0.0, 1.12, 0.0], [0.42, 0.46, 0.42]),
            ("dot", "dark", [0.0, 0.86, 0.0], [0.06, 0.06, 0.06]),
        ]),
        "board" => out.extend([
            post(1.5, "wood"),
            ("slab", "cream", [0.1, 1.3, 0.04], [0.95, 0.2, 0.06]),
            ("slab", "wood", [-0.08, 1.02, 0.04], [0.8, 0.18, 0.06]),
            ("slab", "navy", [0.1, 1.3, 0.08], [0.6, 0.04, 0.02]),
        ]),
        "boat" => out.extend([
            ("slab", "wood", [0.0, 0.1, 0.0], [2.2, 0.1, 0.7]),
            ("slab", "crimson", [0.0, 0.32, 0.38], [2.4, 0.4, 0.08]),
            ("slab", "crimson", [0.0, 0.32, -0.38], [2.4, 0.4, 0.08]),
            ("slab", "crimson", [1.2, 0.34, 0.0], [0.1, 0.44, 0.76]),
            ("slab", "crimson", [-1.2, 0.34, 0.0], [0.1, 0.44, 0.76]),
            ("slab", "wood", [0.0, 0.36, 0.0], [0.24, 0.06, 0.72]),
        ]),
        "bone" => {
            for n in 0..4 {
                let (x, tall) = (0.55 * n as f32 - 0.8, 1.9 - 0.25 * n as f32);
                out.push(("stick", "flour", [x, tall / 2.0, 0.0], [0.14, tall / 2.0, 0.14]));
                out.push(("slab", "flour", [x, tall, 0.2], [0.13, 0.13, 0.5]));
            }
        }
        "boot" => out.extend([
            ("ball", "boot", [0.0, 0.10, 0.10], [0.11, 0.10, 0.22]),
            ("ball", "boot", [0.0, 0.32, 0.0], [0.11, 0.24, 0.11]),
            ("slab", "crimson", [0.0, 0.4, 0.11], [0.12, 0.03, 0.02]),
        ]),
        "bowl" => {
            out = table(paint);
            out.extend(bowl(-0.2, 0.86, 0.0, "cream"));
            out.extend(bowl(0.25, 0.86, 0.1, "gold"));
        }
        "bucket" => out.extend([
            ("stick", "wood", [0.0, 0.2, 0.0], [0.42, 0.2, 0.42]),
            ("stick", "steel", [0.0, 0.3, 0.0], [0.45, 0.03, 0.45]),
            ("dot", "navy", [0.0, 0.4, 0.0], [0.18, 0.02, 0.18]),
            ("slab", "steel", [0.0, 0.62, 0.0], [0.4, 0.03, 0.03]),
        ]),
        "chair" => out.extend([
            ("slab", "wood", [0.0, 0.45, 0.0], [0.5, 0.06, 0.45]),
            ("slab", "wood", [0.0, 0.75, -0.22], [0.5, 0.5, 0.05]),
            ("slab", "wood", [-0.2, 0.22, 0.0], [0.05, 0.44, 0.4]),
            ("slab", "wood", [0.2, 0.22, 0.0], [0.05, 0.44, 0.4]),
            ("slab", paint, [0.0, 0.5, 0.02], [0.42, 0.06, 0.36]),
        ]),
        "cloth" => out.extend([
            ("slab", paint, [0.0, 0.06, 0.0], [0.7, 0.12, 0.5]),
            ("slab", "cream", [0.05, 0.15, 0.02], [0.56, 0.08, 0.4]),
        ]),
        "coin" => {
            for n in 0..6 {
                let (s, c) = (n as f32 * 2.1).sin_cos();
                let at = [s * 0.05 * n as f32, 0.05 + 0.02 * n as f32, c * 0.05 * n as f32];
                out.push(("dot", "gold", at, [0.12, 0.025, 0.12]));
            }
        }
        "drum" => out.extend(drum(0.0, 0.0, 0.8, paint)),
        "face" => out.extend([
            ("slab", "stone", [0.0, 0.5, 0.0], [0.62, 1.0, 0.3]),
            ("dot", "stone", [0.0, 1.0, 0.0], [0.31, 0.24, 0.15]),
            ("dot", "dark", [-0.12, 0.88, 0.16], [0.04, 0.06, 0.02]),
            ("dot", "dark", [0.12, 0.88, 0.16], [0.04, 0.06, 0.02]),
            ("slab", "crimson", [0.0, 0.66, 0.16], [0.24, 0.04, 0.02]),
            ("slab", "crimson", [-0.14, 0.70, 0.16], [0.05, 0.07, 0.02]),
            ("slab", "crimson", [0.14, 0.70, 0.16], [0.05, 0.07, 0.02]),
        ]),
        "flag" => out.extend([
            post(2.0, "wood"),
            ("slab", "crimson", [0.36, 1.74, 0.0], [0.66, 0.42, 0.03]),
            ("slab", "cream", [0.36, 1.74, 0.0], [0.66, 0.1, 0.04]),
        ]),
        "flour" => {
            for n in 0..7 {
                let n = n as f32;
                let at = [0.34 * n - 1.0, 0.02, 0.12 * (n * 1.9).sin()];
                out.push(("dot", "flour", at, [0.18, 0.02, 0.1 + 0.02 * (n * 1.3).cos()]));
            }
        }
        "flower" => {
            for (n, paint) in ["crimson", "gold", "violet", "cream"].into_iter().enumerate() {
                let (s, c) = (n as f32 * 1.57).sin_cos();
                let (x, z, tall) = (s * 0.2, c * 0.2, 0.4 + 0.07 * n as f32);
                out.push(("stick", "green", [x, tall / 2.0, z], [0.04, tall / 2.0, 0.04]));
                out.push(("dot", paint, [x, tall, z], [0.1, 0.06, 0.1]));
            }
        }
        "grass" => {
            for n in 0..9 {
                let (s, c) = (n as f32 * 2.4).sin_cos();
                let far = 0.13 * (n as f32).sqrt();
                let at = [s * far, 0.34, c * far];
                out.push(("cone", "straw", at, [0.12, 0.6 + 0.1 * s, 0.12]));
            }
        }
        "heap" => out.extend([
            ("ball", "boot", [0.0, 0.08, 0.0], [0.5, 0.2, 0.42]),
            ("slab", "wood", [0.5, 0.55, 0.0], [0.05, 1.1, 0.05]),
            ("slab", "steel", [0.5, 0.12, 0.0], [0.22, 0.26, 0.03]),
        ]),
        "hive" => {
            out.push(("slab", "wood", [0.0, 0.2, 0.0], [0.9, 0.4, 0.7]));
            for (y, wide) in [(0.55, 0.38), (0.78, 0.33), (0.99, 0.24), (1.14, 0.12)] {
                out.push(("dot", "straw", [0.0, y, 0.0], [wide, 0.15, wide]));
            }
            out.push(("dot", "dark", [0.0, 0.6, 0.36], [0.07, 0.06, 0.03]));
        }
        "knob" => out.extend([
            post(1.0, "stone"),
            ("dot", "gold", [0.0, 1.08, 0.0], [0.15, 0.15, 0.15]),
            ("slab", "wood", [0.0, 0.9, 0.0], [1.6, 0.08, 0.14]),
        ]),
        "ladder" => {
            for x in [-0.25, 0.25] {
                out.push(("slab", "wood", [x, 1.1, 0.0], [0.07, 2.2, 0.07]));
            }
            for n in 0..6 {
                out.push(("slab", "wood", [0.0, 0.3 + 0.34 * n as f32, 0.0], [0.5, 0.06, 0.06]));
            }
        }
        "lantern" => out = lamp(true),
        "nest" => {
            for n in 0..8 {
                let (s, c) = (n as f32 * 0.785).sin_cos();
                out.push(("slab", "wood", [s * 0.3, 0.12, c * 0.3], [0.4, 0.08, 0.1]));
            }
            out.push(("dot", "cream", [0.0, 0.14, 0.0], [0.1, 0.12, 0.1]));
            out.push(("dot", "steel", [0.16, 0.12, 0.08], [0.08, 0.05, 0.05]));
        }
        "paper" => out.extend([
            ("dot", "stone", [0.0, 0.14, 0.0], [0.34, 0.18, 0.28]),
            ("slab", "flour", [0.0, 0.34, 0.0], [0.36, 0.02, 0.26]),
            ("slab", "navy", [0.0, 0.355, -0.05], [0.24, 0.008, 0.02]),
            ("slab", "navy", [0.0, 0.355, 0.04], [0.24, 0.008, 0.02]),
        ]),
        "post" => out.push(post(1.4, "wood")),
        "ribbon" => {
            out.push(post(1.6, "trunk"));
            for (y, x) in [(1.4, 0.0), (1.3, 0.14)] {
                out.push(("slab", "dark", [x, y - 0.2, 0.12], [0.06, 0.5, 0.03]));
            }
        }
        "rope" => {
            for (y, wide) in [(0.06, 0.34), (0.15, 0.3), (0.23, 0.24)] {
                out.push(("stick", "straw", [0.0, y, 0.0], [wide * 2.0, 0.045, wide * 2.0]));
            }
            out.push(("slab", "straw", [0.5, 0.03, 0.1], [0.7, 0.05, 0.06]));
        }
        "sack" => out.extend(sack(0.0, 0.0)),
        "shell" => out.extend([
            ("dot", "cream", [0.0, 0.14, 0.0], [0.24, 0.16, 0.18]),
            ("dot", "straw", [0.2, 0.12, 0.0], [0.13, 0.11, 0.12]),
            ("dot", "crimson", [-0.16, 0.12, 0.1], [0.08, 0.07, 0.06]),
        ]),
        "stone" => out.push(("ball", "stone", [0.0, 0.2, 0.0], [0.42, 0.3, 0.34])),
        "tracks" => out = tracks(7, 0.36),
        "trunk" => out.extend([
            ("stick", "trunk", [0.0, 0.3, 0.0], [0.8, 0.3, 0.8]),
            ("dot", "straw", [0.0, 0.6, 0.0], [0.36, 0.03, 0.36]),
            ("dot", "trunk", [0.0, 0.62, 0.0], [0.16, 0.02, 0.16]),
        ]),
        "vine" => {
            for n in 0..5 {
                let n = n as f32;
                let at = [0.22 * n - 0.44, 0.9, 0.05 * (n * 2.0).sin()];
                out.push(("stick", "green", at, [0.07, 0.9, 0.07]));
            }
            out.push(("dot", "green", [0.0, 1.1, 0.06], [0.3, 0.1, 0.1]));
        }
        "water" => out.extend([
            ("dot", "navy", [0.0, 0.01, 0.0], [0.7, 0.02, 0.5]),
            ("dot", "stone", [0.66, 0.08, 0.1], [0.16, 0.12, 0.14]),
            ("dot", "stone", [-0.6, 0.06, -0.2], [0.13, 0.1, 0.12]),
        ]),
        "well" => {
            for n in 0..10 {
                let (s, c) = (n as f32 * 0.628).sin_cos();
                out.push(("dot", "stone", [s * 0.62, 0.3, c * 0.62], [0.24, 0.32, 0.24]));
            }
            out.push(("dot", "dark", [0.0, 0.5, 0.0], [0.5, 0.02, 0.5]));
        }
        _ => {}
    }
    out
}

/// What stands at the `i`th spot of a quest. `lit` says its lamp burns.
fn pieces(id: &str, i: usize, lit: bool) -> Vec<Piece> {
    let quest = rpg_core::quest::QUESTS.iter().find(|q| q.id == id);
    if let Some(spot) = quest.and_then(|q| q.spots.get(i)).filter(|s| !s.shows.is_empty()) {
        return shown(&spot.shows, i);
    }
    let mut out = vec![];
    match (id, i) {
        ("pie", _) => out = table(["cream", "teal", "crimson"][i % 3]),
        // A bench, a bucket, and a fence to hang a towel on.
        ("yard", _) => {
            out.extend([
                ("slab", "wood", [0.0, 0.42, 0.0], [1.7, 0.10, 0.42]),
                ("slab", "wood", [-0.7, 0.2, 0.0], [0.12, 0.4, 0.36]),
                ("slab", "wood", [0.7, 0.2, 0.0], [0.12, 0.4, 0.36]),
                ("stick", "wood", [-1.3, 0.2, 0.25], [0.44, 0.2, 0.44]),
                ("stick", "steel", [-1.3, 0.3, 0.25], [0.47, 0.03, 0.47]),
                ("slab", "wood", [0.3, 0.62, -0.8], [4.2, 0.12, 0.07]),
                ("slab", "wood", [0.3, 1.02, -0.8], [4.2, 0.12, 0.07]),
                ("slab", "cream", [-0.6, 0.86, -0.74], [0.5, 0.5, 0.05]),
            ]);
            for x in [-1.6, -0.3, 1.0, 2.3] {
                out.push(("slab", "wood", [x, 0.6, -0.8], [0.13, 1.25, 0.13]));
            }
        }
        ("bell", _) => out.extend([
            ("slab", "wood", [0.0, 0.42, 0.0], [1.5, 0.10, 0.42]),
            ("slab", "wood", [-0.6, 0.2, 0.0], [0.12, 0.4, 0.36]),
            ("slab", "wood", [0.6, 0.2, 0.0], [0.12, 0.4, 0.36]),
            ("stick", "straw", [0.95, 0.66, 0.0], [0.05, 0.66, 0.05]),
            ("cone", "straw", [0.95, 0.16, 0.0], [0.34, 0.34, 0.2]),
        ]),
        ("lines", 0) => {
            for n in 0..6 {
                let at = n as f32 * 0.42 - 1.0;
                out.push(("ball", "boot", [0.2 * (at * 3.0).sin(), 0.05, at], [0.32, 0.16, 0.26]));
            }
        }
        ("lines", _) => out.extend([
            ("dot", "dark", [0.0, 0.0, 0.0], [0.5, 0.02, 0.4]),
            ("ball", "boot", [0.1, 0.05, -0.5], [0.5, 0.18, 0.22]),
            ("ball", "stone", [0.75, 0.10, 0.2], [0.42, 0.10, 0.34]),
        ]),
        // The halfway stone stands there already.
        ("hat", 0 | 2) => out.extend([
            ("mark", "rut", [0.0, 0.0, 0.1], [0.7, 0.02, 0.2]),
            ("mark", "rut", [0.15, 0.0, -0.14], [0.5, 0.02, 0.16]),
        ]),
        ("hat", _) => out = ruts(0.2),
        ("door", 0) => out.extend([
            ("slab", "stone", [0.0, 0.10, 0.0], [1.3, 0.20, 0.6]),
            ("dot", "steel", [0.0, 0.205, 0.1], [0.36, 0.012, 0.16]),
        ]),
        ("door", 1) => out.extend([
            ("slab", "wood", [0.0, 1.0, 0.0], [1.0, 2.0, 0.14]),
            ("slab", "stone", [0.0, 2.06, 0.0], [1.3, 0.16, 0.22]),
            ("dot", "gold", [0.34, 1.0, 0.13], [0.07, 0.07, 0.07]),
        ]),
        ("door", _) => out.extend([
            ("slab", "stone", [0.0, 0.5, 0.0], [1.1, 1.0, 0.34]),
            ("slab", "cream", [0.0, 1.04, 0.04], [1.3, 0.10, 0.46]),
            ("dot", "navy", [0.3, 1.10, 0.14], [0.07, 0.012, 0.05]),
        ]),
        ("row", 0) => {
            for n in 0..5 {
                let (x, bent) = (n as f32 * 0.6 - 1.2, if n > 2 { 0.3 } else { 0.0 });
                out.push(("ball", "green", [x, 0.16, bent], [0.2, 0.2, 0.2]));
                out.push(("ball", "boot", [x, 0.02, bent], [0.34, 0.07, 0.24]));
            }
        }
        ("row", _) => {
            out.push(("stick", "green", [0.0, 0.18, 0.0], [0.03, 0.18, 0.03]));
            out.push(("dot", "gold", [0.0, 0.38, 0.0], [0.05, 0.05, 0.05]));
            for n in 0..6 {
                let (s, c) = (n as f32 * 1.047).sin_cos();
                out.push(("dot", "violet", [s * 0.09, 0.37, c * 0.09], [0.05, 0.02, 0.05]));
            }
            out.push(("dot", "navy", [0.0, 0.01, 0.0], [0.24, 0.012, 0.2]));
        }
        ("chest", 0) => out.extend([
            ("dot", "dark", [0.0, 0.0, 0.0], [1.3, 0.03, 1.0]),
            ("slab", "dark", [0.0, 0.16, 0.0], [1.1, 0.5, 0.7]),
            ("slab", "steel", [0.0, 0.43, 0.0], [1.16, 0.08, 0.76]),
            ("slab", "steel", [0.0, 0.26, 0.36], [0.2, 0.22, 0.06]),
            ("ball", "boot", [0.9, 0.05, 0.3], [0.5, 0.22, 0.4]),
            ("ball", "boot", [-0.8, 0.05, -0.4], [0.5, 0.2, 0.4]),
        ]),
        ("chest", _) => out.push(("ball", "boot", [0.0, 0.02, 0.0], [0.3, 0.1, 0.3])),
        ("feast", 0) => {
            out = table("crimson");
            for n in 0..7 {
                let n = n as f32;
                let at = [0.2 * (n * 2.1).sin(), 0.92 + 0.09 * n, 0.12 * (n * 1.3).cos()];
                out.push((
                    "dot",
                    ["cream", "crust"][n as usize % 2],
                    at,
                    [0.46 - 0.05 * n, 0.09, 0.32 - 0.03 * n],
                ));
            }
            out.extend(bowl(-0.55, 0.84, 0.1, "cream"));
            out.extend(bowl(0.58, 0.84, 0.1, "cream"));
        }
        ("feast", 1) => out.extend([
            ("slab", "wood", [0.0, 0.3, 0.0], [0.7, 0.6, 0.5]),
            ("dot", "belt", [0.0, 0.66, 0.0], [0.36, 0.06, 0.24]),
            ("dot", "cream", [0.0, 0.70, 0.22], [0.11, 0.09, 0.05]),
        ]),
        ("feast", _) => out.extend([
            ("ball", "ginger", [0.0, 0.2, 0.0], [0.17, 0.18, 0.28]),
            ("ball", "ginger", [0.0, 0.42, 0.26], [0.14, 0.13, 0.13]),
            ("cone", "ginger", [-0.08, 0.58, 0.26], [0.08, 0.12, 0.06]),
            ("cone", "ginger", [0.08, 0.58, 0.26], [0.08, 0.12, 0.06]),
            ("stick", "ginger", [0.0, 0.36, -0.28], [0.06, 0.24, 0.06]),
            ("dot", "cream", [0.0, 0.03, 0.55], [0.16, 0.03, 0.13]),
        ]),
        ("form", 1) => out.push(("slab", "crimson", [0.0, 0.05, 0.0], [0.14, 0.03, 3.0])),
        ("form", 2) => {
            out = table("teal");
            for n in 0..6 {
                let n = n as f32;
                out.push((
                    "slab",
                    "flour",
                    [0.04 * (n * 2.0).sin(), 0.81 + 0.03 * n, 0.0],
                    [0.34, 0.025, 0.46],
                ));
            }
        }
        ("coat", _) => {
            out = table("crimson");
            out.extend(plate(-0.42, 0.79, 0.1, "crust"));
            out.extend(plate(0.42, 0.79, -0.1, "green"));
            out.extend(bowl(0.0, 0.84, 0.0, "gold"));
        }
        ("flour", 0 | 1) => {
            out.extend(sack(0.0, 0.0));
            if i == 1 {
                out.extend(sack(0.62, -0.2));
            }
        }
        ("flour", _) => {
            for n in 0..3 {
                let n = n as f32;
                let size = [1.5, 0.2 + 0.2 * n, 0.4];
                out.push(("slab", "stone", [0.0, 0.1 + 0.1 * n, 0.4 - 0.4 * n], size));
            }
            out.push(("dot", "flour", [0.3, 0.21, 0.42], [0.3, 0.02, 0.14]));
        }
        ("spoon", 0) => {
            out = table("gold");
            for n in 0..6 {
                let (x, z) = ((n % 3) as f32 * 0.46 - 0.46, if n < 3 { -0.24 } else { 0.24 });
                out.extend(bowl(x, 0.84, z, if n < 2 { "ginger" } else { "cream" }));
            }
            out.push(("stick", "wood", [-0.3, 0.92, -0.1], [0.03, 0.03, 0.14]));
        }
        ("spoon", 1) => {
            out = table("flour");
            out.extend(bowl(0.0, 0.84, 0.0, "flour"));
        }
        ("spoon", _) => out.extend([
            ("slab", "stone", [-0.5, 0.35, 0.0], [0.9, 0.7, 0.5]),
            ("slab", "stone", [-0.5, 0.15, 0.5], [0.9, 0.3, 0.5]),
            ("dot", "flour", [0.3, 0.02, 0.2], [0.4, 0.02, 0.3]),
        ]),
        ("bees", _) => {
            out.push(post(0.9, "trunk"));
            for n in 0..9 {
                let (s, c) = (n as f32 * 2.4).sin_cos();
                let far = 0.18 + 0.03 * n as f32;
                let at = [s * far, 0.95 + 0.07 * (n % 4) as f32, c * far];
                let paint = if n % 3 == 0 { "green" } else { "cloth2" };
                out.push((
                    "ball",
                    if n % 3 == 1 { "flour" } else { paint },
                    at,
                    [0.13, 0.11, 0.13],
                ));
            }
            if i == 0 {
                for n in 0..8 {
                    let (s, c) = (n as f32 * 1.9).sin_cos();
                    let at = [s * 0.6, 1.1 + 0.1 * (n % 5) as f32, c * 0.6];
                    out.push(("dot", "gold", at, [0.05, 0.035, 0.035]));
                    out.push(("dot", "flour", [at[0], at[1] + 0.04, at[2]], [0.02, 0.012, 0.05]));
                }
            }
        }
        ("page", _) => out.extend([
            ("ball", "stone", [0.0, 0.18, 0.0], [0.5, 0.22, 0.4]),
            ("slab", "flour", [0.0, 0.41, 0.0], [0.34, 0.012, 0.44]),
            ("slab", "navy", [0.0, 0.42, -0.1], [0.22, 0.008, 0.03]),
            ("slab", "navy", [0.0, 0.42, 0.0], [0.22, 0.008, 0.03]),
            ("slab", "navy", [-0.04, 0.42, 0.1], [0.14, 0.008, 0.03]),
        ]),
        ("lamps", _) => out = lamp(lit),
        ("word", 0) => {
            out = table("navy");
            for n in 0..8 {
                let size = 0.10 + 0.02 * n as f32;
                let at = [n as f32 * 0.17 - 0.6, 0.81, 0.0];
                out.push(("slab", ["flour", "cream"][n % 2], at, [size * 0.7, 0.05, size]));
            }
        }
        ("word", 1) => out.extend([
            ("slab", "wood", [0.0, 0.25, 0.0], [0.8, 0.5, 0.6]),
            ("slab", "tan", [0.0, 0.62, 0.0], [0.42, 0.22, 0.32]),
            ("slab", "crimson", [0.0, 0.62, 0.0], [0.06, 0.24, 0.34]),
            ("slab", "crimson", [0.0, 0.62, 0.0], [0.44, 0.24, 0.05]),
        ]),
        ("word", _) => out.extend([
            ("slab", "wood", [0.0, 0.25, 0.0], [0.8, 0.5, 0.6]),
            ("slab", "flour", [0.0, 0.52, 0.0], [0.34, 0.015, 0.26]),
            ("slab", "navy", [0.0, 0.53, -0.05], [0.24, 0.008, 0.02]),
            ("slab", "navy", [0.0, 0.53, 0.04], [0.24, 0.008, 0.02]),
        ]),
        ("tenth", 0) => out = tracks(9, 0.5),
        ("tenth", 1) => {
            out = tracks(5, 0.5);
            out.extend(
                tracks(7, 0.26).into_iter().map(|(m, p, a, s)| (m, p, [a[0], a[1], a[2] + 0.5], s)),
            );
        }
        ("tenth", _) => out.extend([
            ("stick", "straw", [0.0, 0.75, 0.0], [0.05, 0.75, 0.05]),
            ("cone", "straw", [0.0, 0.18, 0.0], [0.36, 0.36, 0.22]),
            ("ball", "boot", [0.4, 0.10, 0.12], [0.10, 0.10, 0.20]),
            ("ball", "boot", [0.4, 0.28, 0.02], [0.10, 0.18, 0.10]),
            ("ball", "boot", [0.66, 0.10, 0.12], [0.10, 0.10, 0.20]),
            ("ball", "boot", [0.66, 0.28, 0.02], [0.10, 0.18, 0.10]),
            ("dot", "gold", [0.68, 0.2, 0.2], [0.05, 0.04, 0.05]),
        ]),
        ("minute", 0 | 1) => {
            out.extend(drum(0.0, 0.0, 0.8, "crimson"));
            out.extend(drum(0.55, 0.2, 0.55, "teal"));
            if i == 1 {
                out.extend(drum(-0.5, 0.25, 0.45, "violet"));
            }
        }
        ("minute", _) => {
            out.push(("slab", "wood", [0.0, 0.45, 0.0], [0.7, 0.9, 0.7]));
            for x in [-0.15, 0.15] {
                out.push(("stick", "flour", [x, 0.98, 0.0], [0.15, 0.08, 0.15]));
                out.push(("dot", "boot", [x, 1.06, 0.0], [0.065, 0.01, 0.065]));
            }
        }
        ("notebook", 2) => {
            out.push(("ball", "stone", [0.0, 1.2, 0.0], [0.5, 1.5, 0.4]));
            for n in 0..6 {
                let y = 1.3 + 0.2 * n as f32;
                let out_by = 0.40 * (1.0 - ((y - 1.2) / 1.5_f32).powi(2)).max(0.0).sqrt() + 0.02;
                out.push(("slab", "flour", [0.0, y, out_by], [0.26, 0.03, 0.03]));
            }
        }
        ("notebook", _) => {
            out = book("navy");
            if i == 1 {
                out.push(("dot", "crimson", [0.15, 1.0, 0.08], [0.07, 0.008, 0.06]));
            } else {
                out.push(("slab", "gold", [0.0, 1.02, 0.14], [0.6, 0.015, 0.05]));
            }
        }
        ("page81", 1) => {
            out = book("boot");
            out.push(("slab", "flour", [0.0, 1.04, 0.0], [0.015, 0.10, 0.38]));
        }
        ("page81", _) => {
            out.extend([
                post(1.2, "wood"),
                ("slab", "cream", [0.0, 1.35, 0.03], [0.8, 0.5, 0.06]),
                ("slab", "boot", [0.0, 1.48, 0.07], [0.56, 0.04, 0.02]),
                ("slab", "boot", [0.0, 1.38, 0.07], [0.56, 0.04, 0.02]),
                ("slab", "boot", [0.0, 1.28, 0.07], [0.36, 0.04, 0.02]),
            ]);
        }
        ("report", _) => {
            out = table("green");
            for n in 0..2 + i {
                let at = [n as f32 * 0.42 - 0.3, 0.80, 0.05 * n as f32];
                out.push(("slab", ["flour", "cream"][n % 2], at, [0.34, 0.02, 0.22]));
                out.push(("dot", "crimson", [at[0], 0.815, at[2]], [0.035, 0.012, 0.035]));
            }
        }
        // ---- what people on the safe roads ask about
        ("odo", _) => {
            out = vec![post(1.1, "wood"), ("dot", "flour", [0.0, 1.14, 0.0], [0.2, 0.03, 0.2])]
        }
        ("tilly", _) => {
            for n in 0..1 + usize::from(i == 3) {
                let n = n as f32;
                out.push(("slab", "flour", [0.3 * n, 0.5 + 0.2 * n, 0.1 * n], [0.34, 0.02, 0.44]));
                out.push(("slab", "navy", [0.3 * n, 0.515 + 0.2 * n, 0.1 * n], [0.22, 0.01, 0.2]));
            }
        }
        ("gregor", _) => out.extend([
            ("stick", "wood", [0.0, 0.45, 0.0], [0.72, 0.45, 0.72]),
            ("stick", "steel", [0.0, 0.2, 0.0], [0.76, 0.04, 0.76]),
            ("stick", "steel", [0.0, 0.7, 0.0], [0.76, 0.04, 0.76]),
        ]),
        ("amelie", 3) => {
            out = table("navy");
            out.extend(bowl(0.0, 0.86, 0.0, "flour"));
        }
        ("lucien", 2) => {
            out = table("crimson");
            for x in [-0.5, -0.17, 0.17, 0.5] {
                out.extend(bowl(x, 0.85, 0.0, "gold"));
            }
        }
        ("hilda", 0) => out.push(("dot", "dark", [0.0, 0.0, 0.0], [0.3, 0.03, 0.24])),
        ("hilda" | "jorunn" | "mikkel", _) => {
            let big = if id == "mikkel" { 1.6 } else { 0.8 + 0.25 * i as f32 };
            out.push((
                "ball",
                "stone",
                [0.0, 0.18 * big, 0.0],
                [0.36 * big, 0.22 * big, 0.3 * big],
            ));
        }
        ("pavel", _) => out.extend([
            ("slab", "stone", [0.0, 0.1, 0.0], [1.2, 0.2, 0.7]),
            (
                "slab",
                ["crimson", "teal", "navy", "gold"][i % 4],
                [0.0, 1.15, -0.2],
                [0.95, 1.9, 0.12],
            ),
            ("dot", "steel", [0.32, 1.1, -0.1], [0.05, 0.05, 0.05]),
        ]),
        ("greta", _) => out.extend([
            ("stick", "straw", [0.0, 0.2, 0.0], [0.5, 0.2, 0.5]),
            ("dot", ["boot", "steel", "cream"][i % 3], [0.0, 0.38, 0.0], [0.2, 0.08, 0.2]),
            ("slab", "straw", [0.0, 0.62, 0.0], [0.46, 0.04, 0.05]),
        ]),
        ("quentin", _) => {
            for x in [-0.6, 0.6] {
                out.push(("dot", "boot", [x, 0.02, 0.0], [0.2, 0.05, 0.16]));
            }
            out.push(("slab", "cream", [0.0, 0.25, 0.0], [2.6, 0.015, 0.015]));
            out.push(("slab", "wood", [-1.3, 0.2, 0.0], [0.06, 0.4, 0.06]));
            out.push(("slab", "wood", [1.3, 0.2, 0.0], [0.06, 0.4, 0.06]));
        }
        ("beata", 1) => out.extend([
            ("dot", "boot", [0.0, 0.04, 0.0], [0.3, 0.03, 0.26]),
            ("dot", "boot", [0.05, 0.13, 0.0], [0.15, 0.1, 0.14]),
        ]),
        ("beata", _) => {
            for x in [-1.0, 1.0] {
                out.push(("slab", "wood", [x, 0.7, 0.0], [0.14, 1.4, 0.14]));
            }
            out.push(("slab", "crimson", [0.0, 0.95, 0.0], [2.0, 0.1, 0.08]));
        }
        ("ottokar", 2) => out.extend([
            ("slab", "stone", [0.0, 1.2, -0.1], [2.0, 2.4, 0.2]),
            ("slab", "green", [0.0, 1.0, 0.01], [0.9, 1.9, 0.03]),
            ("dot", "stone", [0.3, 1.0, 0.03], [0.06, 0.06, 0.02]),
        ]),
        ("ottokar", _) => out.extend([
            ("slab", "wood", [0.0, 0.45, 0.0], [0.5, 0.06, 0.45]),
            ("slab", "wood", [0.0, 0.75, -0.22], [0.5, 0.5, 0.05]),
            ("slab", "wood", [-0.2, 0.22, 0.0], [0.05, 0.44, 0.4]),
            ("slab", "wood", [0.2, 0.22, 0.0], [0.05, 0.44, 0.4]),
        ]),
        ("merete", _) => out.extend([
            ("dot", ["crimson", "green", "teal"][i % 3], [0.0, 0.02, 0.0], [0.34, 0.014, 0.13]),
            ("dot", ["crimson", "green", "teal"][i % 3], [-0.38, 0.02, 0.0], [0.09, 0.014, 0.14]),
            ("dot", "flour", [0.2, 0.036, 0.03], [0.03, 0.008, 0.03]),
        ]),
        ("ambrose", _) => out.push(("dot", "gold", [0.0, 0.1, 0.0], [0.1, 0.1, 0.02])),
        ("ilona", _) => {
            for n in 0..6 {
                let (s, c) = (n as f32 * 2.4).sin_cos();
                let at = [s * 0.5, 0.4 + 0.13 * (n % 4) as f32, c * 0.5];
                out.push(("dot", "fire", at, [0.035, 0.035, 0.035]));
            }
        }
        ("kesi", _) => {
            out.extend(drum(0.0, 0.0, 0.9, ["crimson", "teal", "violet"][i % 3]));
        }
        ("dario", _) => out.extend([
            ("slab", "wood", [0.0, 0.4, 0.0], [1.2, 0.08, 0.4]),
            ("slab", "wood", [-0.45, 0.2, 0.0], [0.1, 0.4, 0.34]),
            ("slab", "wood", [0.45, 0.2, 0.0], [0.1, 0.4, 0.34]),
        ]),
        ("irma", _) => {
            for n in 0..3 {
                let (s, c) = (n as f32 * 2.1).sin_cos();
                let tall = 0.05 + 0.02 * n as f32;
                out.push(("stick", "cream", [s * 0.22, tall, c * 0.22], [0.09, tall, 0.09]));
                out.push(("dot", "dark", [s * 0.22, tall * 2.0, c * 0.22], [0.008, 0.03, 0.008]));
            }
        }
        ("coralie", _) => {
            out.push(post(1.5, "trunk"));
            for (n, paint) in ["crimson", "gold", "teal", "violet"].into_iter().enumerate() {
                let (s, c) = (n as f32 * 1.57).sin_cos();
                let y = 1.2 - 0.12 * n as f32;
                out.push(("slab", paint, [s * 0.12, y, c * 0.12], [0.05, 0.44, 0.05]));
            }
        }
        ("barend", _) => out = tracks(3 + i, 0.4),
        ("estelle", _) => {
            for n in 0..3 {
                let n = n as f32;
                out.push(("slab", "stone", [0.0, 0.06 + 0.1 * n, -0.36 * n], [1.3, 0.2, 0.4]));
            }
        }
        _ => {}
    }
    out
}

/// Builds it. True if there is anything to see.
pub fn stand(p: &mut ChildSpawnerCommands, kit: &Kit, id: &str, i: usize, lit: bool) {
    for (n, (mesh, paint, at, size)) in pieces(id, i, lit).into_iter().enumerate() {
        // Nothing made by hand stands quite straight.
        let lean = Quat::from_rotation_y(if mesh == "slab" { 0.02 * (n % 3) as f32 } else { 0.0 });
        let mesh = match mesh {
            "slab" => "beam",
            // A cat, a plant and a heap of earth are not made by hand.
            "ball" if !["ginger", "green", "boot"].contains(&paint) => "pot",
            other => other,
        };
        p.spawn(turned(kit.part(mesh, paint, at, size), lean));
    }
    if id == "pie" {
        dress::pie(kit, p, Vec3::new(0.0, 0.87, 0.0), 0.30);
        if i == 1 {
            for (x, z) in [(-0.5, 0.18), (-0.42, -0.14), (0.52, 0.1)] {
                p.spawn(kit.part("ball", "violet", [x, 0.88, z], [0.10, 0.10, 0.10]));
                p.spawn(kit.part("ball", "flour", [x, 0.83, z], [0.09, 0.07, 0.09]));
                p.spawn(kit.part("cone", "green", [x, 1.04, z], [0.10, 0.18, 0.10]));
            }
        }
    }
}
