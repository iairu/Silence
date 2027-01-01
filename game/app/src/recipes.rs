//! How every kind of thing is coloured. This is the file to play with.
//!
//! Each recipe has its own gradient map, as many colours as it likes at any
//! spacing, and up to four large grey layers. The layers are all blended with
//! difference, which draws a line wherever two tones meet. That is the base.
//! The details lie on top of it: Ondrej's brush strokes, multiplied, and an
//! overlay that raises saturation.

use crate::dress::{HAIRS, LOOKS, SKINS};
use crate::face::colour;
use bevy::math::Vec3;
use std::sync::LazyLock;

/// The pattern a layer is cut from. The numbers match `blob.wesl`.
#[derive(Clone, Copy)]
pub enum Pattern {
    /// Noise under the widest and the middle blur.
    Wide = 0,
    Middle = 1,
    /// Thin lines where the wide and the middle blur meet.
    Cracks = 2,
    /// Bent stripes around the thing: strata, wood grain, fur.
    Bands = 3,
    /// Fine lines, pulled long like brushed metal or cloth.
    Brushed = 4,
    /// From the bottom to the top of the thing.
    Rise = 5,
}

/// Brush strokes cut from Ondrej's own art by `scripts/strokes.py`.
#[derive(Clone, Copy)]
pub enum Stroke {
    /// Slanted dabs, from the night sky over the balcony.
    Dabs = 0,
    /// Wood grain, from the table leg.
    Grain = 1,
    /// Rows of pencil, from the wall of the narrow street.
    Pencil = 2,
    /// Lines that run beside each other, from the drawing full of mazes.
    Maze = 3,
}

pub struct Brush {
    pub stroke: Stroke,
    /// How dark the multiplied strokes are.
    pub amount: f32,
    /// How often the strokes repeat.
    pub scale: f32,
}

const fn brush(stroke: Stroke, amount: f32, scale: f32) -> Brush {
    Brush { stroke, amount, scale }
}

use Pattern::*;
use Stroke::*;

pub struct Layer {
    pub pattern: Pattern,
    pub amount: f32,
    /// The curve over the blurred pattern: where it cuts, and how softly.
    pub cut: f32,
    pub soft: f32,
}

const fn lay(pattern: Pattern, amount: f32, cut: f32, soft: f32) -> Layer {
    Layer { pattern, amount, cut, soft }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Place {
    /// Acts in the game: strong colour, dark rim, pattern moves with it.
    Actor,
    /// Scenery that stands: quiet colour.
    Scenery,
    /// The ground itself: quiet colour, pattern lies on the world.
    Ground,
    /// Stands in a town, in exactly the colours of the town's map.
    Town,
    /// Grows in a town, in exactly the colours of the town's map.
    Field,
    /// The ground of a town: its map's own painting.
    Picture,
}

pub struct Recipe {
    pub name: &'static str,
    pub place: Place,
    /// Tone from 0 to 1, and the colour it turns into.
    pub map: &'static [(f32, u32)],
    /// Laid over each other with difference blends. Large shapes only: the
    /// details come from the brush strokes.
    pub layers: &'static [Layer],
    pub brush: Brush,
    /// How much the overlay layer raises the saturation.
    pub rich: f32,
    /// Grey before any layer.
    pub base: f32,
    pub scale: f32,
    /// How strongly the opposite end of the gradient is laid over the first
    /// layer's shape with an exclusion blend.
    pub accent: f32,
    pub glow: f32,
    pub rough: f32,
    /// Strokes lie on the surface instead of facing the camera.
    pub flat: bool,
    pub metal: f32,
}

const BASE: Recipe = Recipe {
    name: "",
    place: Place::Actor,
    map: &[],
    layers: &[lay(Wide, 0.0, 0.5, 0.1), lay(Middle, 0.0, 0.5, 0.1)],
    brush: brush(Dabs, 0.0, 1.0),
    rich: 0.5,
    base: 0.6,
    scale: 0.5,
    accent: 0.0,
    glow: 0.0,
    rough: 0.75,
    metal: 0.0,
    flat: false,
};
const SCENERY: Recipe = Recipe { place: Place::Scenery, rough: 0.95, ..BASE };
const GROUND: Recipe = Recipe { place: Place::Ground, rough: 0.95, ..BASE };
const TOWN: Recipe = Recipe {
    place: Place::Town,
    rough: 0.95,
    base: 0.66,
    rich: 0.15,
    scale: 0.2,
    layers: &[lay(Wide, 0.16, 0.5, 0.12), lay(Middle, 0.08, 0.52, 0.05)],
    brush: brush(Pencil, 0.3, 0.6),
    ..BASE
};
/// Walls and roofs: strokes lie on them like paint.
const WALL: Recipe = Recipe { flat: true, ..TOWN };
const CLOTH: Recipe = Recipe {
    base: 0.6,
    scale: 0.22,
    layers: &[lay(Wide, 0.34, 0.5, 0.15), lay(Brushed, 0.16, 0.5, 0.15), lay(Rise, 0.3, 0.5, 0.5)],
    brush: brush(Pencil, 0.55, 0.5),
    ..BASE
};
const HAIR: Recipe = Recipe { base: 0.58, scale: 0.16, brush: brush(Grain, 0.5, 0.6), ..CLOTH };

#[rustfmt::skip]
const FIRST: [Recipe; 39] = [
    // Cold hollows, moss, lichen, then dry straw where the sun lies.
    Recipe {
        name: "ground", base: 0.64, scale: 0.022, accent: 0.04,
        map: &[(0.0, 0x1b2230), (0.28, 0x3a4a54), (0.46, 0x5f7066), (0.60, 0x8a9176), (0.74, 0xb9b08a), (1.0, 0xf3e6c4)],
        layers: &[lay(Wide, 0.26, 0.52, 0.14), lay(Middle, 0.14, 0.54, 0.05), lay(Wide, 0.16, 0.60, 0.10)],
        brush: brush(Dabs, 0.55, 0.11), rich: 0.55,
        ..GROUND
    },
    // Air between you and the hills: only blue-grey to pale rose.
    Recipe {
        name: "far", base: 0.62, scale: 0.14,
        map: &[(0.0, 0x4a5468), (0.5, 0x8590a0), (0.8, 0xb9b6b8), (1.0, 0xe6d8cc)],
        layers: &[lay(Wide, 0.5, 0.5, 0.25), lay(Rise, 0.2, 0.5, 0.5), lay(Middle, 0.06, 0.5, 0.2), lay(Middle, 0.10, 0.52, 0.03)],
        brush: brush(Dabs, 0.30, 0.8), rich: 0.2,
        ..SCENERY
    },
    // Wet to dry sand, with tide lines.
    Recipe {
        name: "sand", base: 0.74, scale: 0.09,
        map: &[(0.0, 0x2c3440), (0.35, 0x6d6a66), (0.55, 0xa8957a), (0.8, 0xdccba4), (1.0, 0xfff4da)],
        layers: &[lay(Cracks, 0.30, 0.45, 0.2), lay(Middle, 0.5, 0.5, 0.15), lay(Wide, 0.20, 0.5, 0.08)],
        brush: brush(Dabs, 0.55, 0.30), rich: 0.5,
        ..GROUND
    },
    // Blue shade under the crown, sage, then a pale yellow-green edge.
    Recipe {
        name: "leaf", base: 0.56, scale: 0.20, accent: 0.06,
        map: &[(0.0, 0x101c2c), (0.25, 0x28434e), (0.45, 0x4c6a5c), (0.65, 0x869667), (0.82, 0xc3c083), (1.0, 0xf6eebc)],
        layers: &[lay(Middle, 0.30, 0.52, 0.03), lay(Rise, 0.6, 0.5, 0.5), lay(Wide, 0.24, 0.5, 0.05)],
        brush: brush(Dabs, 0.80, 0.6), rich: 0.7,
        ..SCENERY
    },
    // The ground's own colours, a little greener, so tufts grow out of it.
    Recipe {
        name: "grass", base: 0.58, scale: 0.030,
        map: &[(0.0, 0x16222a), (0.28, 0x33483f), (0.46, 0x5b7048), (0.62, 0x8c9a58), (0.78, 0xc2bc7a), (1.0, 0xf6eebc)],
        layers: &[lay(Wide, 0.26, 0.52, 0.14), lay(Middle, 0.14, 0.54, 0.05)],
        rich: 0.6,
        ..GROUND
    },
    Recipe {
        name: "bark", base: 0.46, scale: 0.29,
        map: &[(0.0, 0x17131f), (0.35, 0x45363d), (0.6, 0x7d675c), (0.85, 0xb7a48b), (1.0, 0xe8dcc0)],
        layers: &[lay(Brushed, 0.40, 0.5, 0.12), lay(Wide, 0.5, 0.5, 0.2), lay(Middle, 0.20, 0.5, 0.08)],
        brush: brush(Grain, 0.85, 0.9), rich: 0.5,
        ..SCENERY
    },
    // Layers of stone: violet-grey, blue-grey, warm chalk.
    Recipe {
        name: "rock", base: 0.60, scale: 0.18, accent: 0.05,
        map: &[(0.0, 0x1a1a2a), (0.22, 0x3d3b52), (0.45, 0x6b7380), (0.62, 0x939894), (0.8, 0xc6beb0), (1.0, 0xfff8ea)],
        layers: &[lay(Bands, 0.26, 0.5, 0.12), lay(Cracks, 0.55, 0.60, 0.12), lay(Cracks, 0.22, 0.5, 0.08)],
        brush: brush(Pencil, 0.65, 0.6), rich: 0.4,
        ..SCENERY
    },
    // Dyed cloth: ink, ultramarine, then a turquoise sheen.
    Recipe {
        name: "cloth", base: 0.52, scale: 0.22, accent: 0.10,
        map: &[(0.0, 0x0c0a34), (0.3, 0x1f2f8f), (0.55, 0x2368d6), (0.75, 0x35b3dc), (1.0, 0xd9fff0)],
        layers: &[lay(Wide, 0.7, 0.5, 0.15), lay(Brushed, 0.16, 0.5, 0.15), lay(Rise, 0.4, 0.5, 0.5), lay(Middle, 0.20, 0.52, 0.04)],
        brush: brush(Pencil, 0.55, 0.50), rich: 0.7,
        ..BASE
    },
    // Red under the shade, as light does in real skin.
    Recipe {
        name: "skin", base: 0.72, scale: 0.11,
        map: &[(0.0, 0x4a1030), (0.35, 0xb0453f), (0.6, 0xe48f6c), (0.8, 0xf8c49c), (1.0, 0xfff0d8)],
        layers: &[lay(Wide, 0.07, 0.5, 0.25), lay(Rise, 0.06, 0.5, 0.5)],
        brush: brush(Pencil, 0.10, 0.40), rich: 0.1,
        ..BASE
    },
    // Dark and bright take turns, as in polished metal.
    Recipe {
        name: "steel", base: 0.78, scale: 0.18, rough: 0.3, metal: 0.6,
        map: &[(0.0, 0x10142c), (0.25, 0x4d5a86), (0.42, 0xa9bcd6), (0.52, 0x5f6d94), (0.72, 0xc4d6e8), (0.86, 0xf2ead6), (1.0, 0xffffff)],
        layers: &[lay(Brushed, 0.22, 0.5, 0.2), lay(Wide, 0.25, 0.55, 0.1), lay(Cracks, 0.2, 0.7, 0.1), lay(Middle, 0.14, 0.5, 0.1)],
        brush: brush(Pencil, 0.35, 0.40), rich: 0.3,
        ..BASE
    },
    Recipe {
        name: "wood", base: 0.56, scale: 0.25,
        map: &[(0.0, 0x260b16), (0.3, 0x6b2f1f), (0.5, 0xa8622f), (0.72, 0xd99a4e), (1.0, 0xffe6a8)],
        layers: &[lay(Bands, 0.28, 0.5, 0.15), lay(Brushed, 0.35, 0.5, 0.15), lay(Wide, 0.5, 0.5, 0.2), lay(Middle, 0.18, 0.5, 0.06)],
        brush: brush(Grain, 0.85, 0.40), rich: 0.6,
        ..BASE
    },
    // Striped hide: plum shade, rust, orange, cream bristles.
    Recipe {
        name: "boar", base: 0.68, scale: 0.22, accent: 0.10,
        map: &[(0.0, 0x26061f), (0.22, 0x6e1526), (0.45, 0xc4451f), (0.65, 0xf08a2c), (0.82, 0xffc766), (1.0, 0xfff3c9)],
        layers: &[lay(Bands, 0.30, 0.58, 0.04), lay(Brushed, 0.18, 0.5, 0.15), lay(Wide, 0.2, 0.5, 0.15), lay(Middle, 0.22, 0.55, 0.05)],
        brush: brush(Grain, 0.75, 0.45), rich: 0.8,
        ..BASE
    },
    // Poison skin: violet body, hot pink, and sick green in the brightest spots.
    Recipe {
        name: "spitter", base: 0.55, scale: 0.25, accent: 0.22,
        map: &[(0.0, 0x12062e), (0.3, 0x4b1a80), (0.52, 0xa92fae), (0.68, 0xff6bb0), (0.8, 0xe9f08a), (1.0, 0xc8ffcf)],
        layers: &[lay(Middle, 0.55, 0.60, 0.02), lay(Rise, 0.5, 0.5, 0.5), lay(Bands, 0.18, 0.6, 0.05)],
        brush: brush(Maze, 0.80, 0.40), rich: 0.3,
        ..BASE
    },
    // Cracked gold plates over dark olive.
    Recipe {
        name: "mauler", base: 0.62, scale: 0.22, accent: 0.06,
        map: &[(0.0, 0x161608), (0.25, 0x4a3a10), (0.45, 0x99701a), (0.65, 0xe0ac2c), (0.82, 0xffe27a), (1.0, 0xf4ffe0)],
        layers: &[lay(Cracks, 0.85, 0.45, 0.10), lay(Wide, 0.24, 0.52, 0.03), lay(Middle, 0.22, 0.5, 0.05)],
        brush: brush(Dabs, 0.80, 0.45), rich: 0.7,
        ..BASE
    },
    // Embers under black skin: the cracks run hot.
    Recipe {
        name: "warden", base: 0.34, scale: 0.22, accent: 0.12,
        map: &[(0.0, 0x07030f), (0.25, 0x2b0a35), (0.42, 0x6d0f3e), (0.58, 0xc91f35), (0.74, 0xff6a2e), (0.88, 0xffd15c), (1.0, 0xfffbe6)],
        layers: &[lay(Cracks, 0.75, 0.55, 0.12), lay(Wide, 0.30, 0.55, 0.03), lay(Middle, 0.5, 0.5, 0.1), lay(Middle, 0.24, 0.5, 0.05)],
        brush: brush(Maze, 0.85, 0.40), rich: 0.8,
        ..BASE
    },
    Recipe {
        name: "dark", base: 0.32, scale: 0.14,
        map: &[(0.0, 0x06060f), (0.35, 0x231f3a), (0.6, 0x4b4a72), (0.85, 0x8f9ac0), (1.0, 0xdfeaff)],
        layers: &[lay(Brushed, 0.16, 0.5, 0.15), lay(Wide, 0.5, 0.5, 0.2), lay(Rise, 0.12, 0.6, 0.4), lay(Cracks, 0.10, 0.5, 0.1)],
        brush: brush(Pencil, 0.60, 0.50), rich: 0.4,
        ..BASE
    },
    Recipe {
        name: "bone", base: 0.80, scale: 0.18,
        map: &[(0.0, 0x2e1d33), (0.35, 0x85626a), (0.6, 0xc9ab8f), (0.82, 0xf0e2c0), (1.0, 0xfffef2)],
        layers: &[lay(Cracks, 0.20, 0.65, 0.1), lay(Rise, 0.4, 0.5, 0.5), lay(Middle, 0.12, 0.5, 0.08)],
        brush: brush(Pencil, 0.45, 0.40), rich: 0.4,
        ..BASE
    },
    Recipe {
        name: "fire", base: 0.80, scale: 0.22, glow: 0.45, accent: 0.10,
        map: &[(0.0, 0x5a0618), (0.3, 0xd6240f), (0.55, 0xff7a14), (0.78, 0xffcf3f), (1.0, 0xfffbe0)],
        layers: &[lay(Middle, 0.40, 0.5, 0.10), lay(Wide, 0.45, 0.5, 0.15), lay(Cracks, 0.4, 0.6, 0.15)],
        brush: brush(Dabs, 0.25, 0.40), rich: 0.4,
        ..BASE
    },
    // A healer's robe: moth grey to faded rose. Says nothing about its wearer.
    Recipe {
        name: "robe", base: 0.62, scale: 0.20, accent: 0.06,
        map: &[(0.0, 0x1c1a2c), (0.3, 0x4c4658), (0.55, 0x8d8288), (0.78, 0xc9b9b0), (1.0, 0xf6ecdf)],
        layers: &[lay(Wide, 0.34, 0.5, 0.12), lay(Brushed, 0.18, 0.5, 0.15), lay(Rise, 0.3, 0.5, 0.5)],
        brush: brush(Pencil, 0.60, 0.50), rich: 0.3,
        ..BASE
    },
    // Cloth and hair of the twelve characters, after their drawings.
    Recipe { name: "cream", map: &[(0.0, 0x2a1a2c), (0.3, 0x7d6558), (0.55, 0xbfa583), (0.78, 0xe8d6b0), (1.0, 0xfff8e4)], ..CLOTH },
    // Fence posts that walk, and flour that does.
    Recipe { name: "post", map: &[(0.0, 0x141a34), (0.3, 0x33506e), (0.55, 0x58809c), (0.78, 0x86acbe), (1.0, 0xd8ecec)], ..CLOTH },
    Recipe { name: "flour", base: 0.82, map: &[(0.0, 0x3c3a5c), (0.35, 0x9a98bc), (0.6, 0xd4d2e4), (0.82, 0xf4f0ee), (1.0, 0xffffff)], ..CLOTH },
    Recipe { name: "crimson", map: &[(0.0, 0x1e0618), (0.3, 0x6e1424), (0.55, 0xb02a30), (0.78, 0xdc5a42), (1.0, 0xffc49a)], ..CLOTH },
    Recipe { name: "navy", map: &[(0.0, 0x080a2a), (0.3, 0x1c2c66), (0.55, 0x2f559c), (0.78, 0x5a8cc4), (1.0, 0xc4e4f4)], ..CLOTH },
    Recipe { name: "violet", map: &[(0.0, 0x120822), (0.3, 0x38205c), (0.55, 0x5d3a8c), (0.78, 0x8d68b8), (1.0, 0xdcc4f0)], ..CLOTH },
    Recipe { name: "green", map: &[(0.0, 0x06201c), (0.3, 0x14503a), (0.55, 0x2a864a), (0.78, 0x66b85c), (1.0, 0xdcf4a8)], ..CLOTH },
    Recipe { name: "teal", map: &[(0.0, 0x062028), (0.3, 0x12545c), (0.55, 0x229088), (0.78, 0x5accb0), (1.0, 0xd4ffe4)], ..CLOTH },
    Recipe { name: "gold", map: &[(0.0, 0x2c1210), (0.3, 0x7c4414), (0.55, 0xc8861e), (0.78, 0xf0be46), (1.0, 0xfff4b4)], ..CLOTH },
    Recipe { name: "ginger", map: &[(0.0, 0x2a0c10), (0.3, 0x7c2c12), (0.55, 0xc85e1e), (0.78, 0xee9840), (1.0, 0xffe0a0)], ..HAIR },
    Recipe { name: "brown", map: &[(0.0, 0x180c12), (0.3, 0x46281e), (0.55, 0x7a4c30), (0.78, 0xa87a50), (1.0, 0xe4c69a)], ..HAIR },
    Recipe { name: "silver", map: &[(0.0, 0x20222e), (0.3, 0x5c6474), (0.55, 0x98a4b0), (0.78, 0xccd6da), (1.0, 0xffffff)], ..HAIR },
    Recipe {
        name: "tan", base: 0.66, scale: 0.11,
        map: &[(0.0, 0x2c0c1c), (0.35, 0x6e3226), (0.6, 0xa8643e), (0.8, 0xce9060), (1.0, 0xf6d0a0)],
        layers: &[lay(Wide, 0.07, 0.5, 0.25), lay(Rise, 0.06, 0.5, 0.5)],
        brush: brush(Pencil, 0.10, 0.40), rich: 0.1,
        ..BASE
    },
    // The player after falling: breath on cold glass.
    Recipe {
        name: "spirit", base: 0.74, scale: 0.22, glow: 0.30, accent: 0.08,
        map: &[(0.0, 0x2a3560), (0.3, 0x5f7fb4), (0.55, 0x9fc4dc), (0.8, 0xd8efef), (1.0, 0xffffff)],
        layers: &[lay(Wide, 0.36, 0.5, 0.15), lay(Rise, 0.4, 0.5, 0.5)],
        brush: brush(Dabs, 0.35, 0.40), rich: 0.3,
        ..BASE
    },
    Recipe {
        name: "wave", base: 0.62, scale: 0.18, glow: 0.40, accent: 0.12,
        map: &[(0.0, 0x06145e), (0.3, 0x0f55d8), (0.52, 0x18c0f0), (0.7, 0x7dffe0), (1.0, 0xffffff)],
        layers: &[lay(Bands, 0.40, 0.5, 0.10), lay(Cracks, 0.50, 0.55, 0.1), lay(Wide, 0.5, 0.5, 0.1), lay(Middle, 0.25, 0.5, 0.06)],
        brush: brush(Maze, 0.40, 0.40), rich: 0.7,
        ..BASE
    },
    Recipe {
        name: "seeker", base: 0.62, scale: 0.18, glow: 0.40, accent: 0.20,
        map: &[(0.0, 0x1c0460), (0.3, 0x6a1be0), (0.52, 0xc45cff), (0.74, 0xffa8ec), (1.0, 0xfffbe8)],
        layers: &[lay(Middle, 0.50, 0.55, 0.04), lay(Cracks, 0.50, 0.55, 0.1), lay(Rise, 0.5, 0.5, 0.5), lay(Bands, 0.25, 0.5, 0.06)],
        brush: brush(Maze, 0.40, 0.40), rich: 0.7,
        ..BASE
    },
    // Only three things in the towns bring their own colours, measured on Noonstead's map.
    Recipe { name: "trunk", map: &[(0.0, 0x3e2820), (0.25, 0x64402c), (0.5, 0x805034), (0.7, 0x965d3c), (1.0, 0xbc7847)], ..TOWN },
    Recipe { name: "stone", map: &[(0.0, 0x3c3455), (0.25, 0x5f5b66), (0.5, 0x7d767a), (0.7, 0x958c8c), (1.0, 0xb9a892)], ..TOWN },
    // The tower on the hill, which one sees from far away.
    Recipe { name: "white", map: &[(0.0, 0x8c869c), (0.25, 0xb5afb8), (0.5, 0xd6cfcf), (0.7, 0xefe6d6), (1.0, 0xfffdf2)], ..TOWN },
    Recipe { name: "rut", map: &[(0.0, 0x2e2a26), (0.5, 0x544b40), (1.0, 0x746857)], ..TOWN },
];

/// The ground of a place is its map's own painting.
pub const PICTURE: Recipe = Recipe {
    place: Place::Picture,
    brush: brush(Dabs, 0.4, 0.06),
    scale: 0.022,
    layers: &[lay(Wide, 0.0, 0.5, 0.1), lay(Middle, 0.0, 0.5, 0.1)],
    ..GROUND
};
const CROWN: Recipe = Recipe {
    layers: &[lay(Middle, 0.22, 0.52, 0.03), lay(Rise, 0.35, 0.5, 0.5)],
    brush: brush(Dabs, 0.5, 0.6),
    ..TOWN
};
const LAMP: Recipe = Recipe { glow: 0.45, ..TOWN };
const FIELD: Recipe = Recipe { place: Place::Field, scale: 0.03, ..TOWN };

/// How the things of a place are painted. Their colours come with the place.
pub fn kind(name: &str) -> &'static Recipe {
    match name {
        "wall" => &WALL,
        "crown" => &CROWN,
        "lamp" => &LAMP,
        "field" => &FIELD,
        _ => &TOWN,
    }
}

/// Leather, straw, baked dough and the like, which many people carry or wear.
#[rustfmt::skip]
const USED: [(&str, [u32; 5]); 4] = [
    ("boot", [0x140c14, 0x3a2220, 0x5c3a2c, 0x805640, 0xb89070]),
    ("belt", [0x1a0c10, 0x4a281c, 0x74442a, 0xa06a40, 0xdcb080]),
    ("straw", [0x3a2018, 0x7c5228, 0xbc8c44, 0xe4c070, 0xfff0b8]),
    ("crust", [0x3c1810, 0x84441c, 0xc47c34, 0xe8b060, 0xffe4a4]),
];

/// Every recipe: those above, and one for each cloth, skin and colour of hair.
pub static RECIPES: LazyLock<Vec<Recipe>> = LazyLock::new(|| {
    let name = |n: String| -> &'static str { n.leak() };
    let map = |colours: &[u32], stops: &[f32]| -> &'static [(f32, u32)] {
        stops.iter().copied().zip(colours.iter().copied()).collect::<Vec<_>>().leak()
    };
    const FIVE: [f32; 5] = [0.0, 0.3, 0.55, 0.78, 1.0];
    let hex = |c: Vec3| {
        let c = (c.clamp(Vec3::ZERO, Vec3::ONE) * 255.0).as_uvec3();
        c.x << 16 | c.y << 8 | c.z
    };
    let all = |names: &[&str]| names.iter().map(|c| hex(colour(c))).collect::<Vec<u32>>();
    const SOFT: &[Layer] =
        &[lay(Wide, 0.16, 0.5, 0.2), lay(Brushed, 0.10, 0.5, 0.2), lay(Rise, 0.16, 0.5, 0.5)];
    let cloths = LOOKS.cloths.iter().enumerate().map(|(i, c)| {
        let c = colour(c);
        let (shade, sun) = (Vec3::new(0.10, 0.05, 0.16), Vec3::new(1.0, 0.94, 0.80));
        let tones = [shade.lerp(c, 0.12), c * 0.5 + shade * 0.22, c * 0.84, c, c.lerp(sun, 0.5)];
        Recipe {
            name: name(format!("cloth{i}")),
            base: 0.72,
            layers: SOFT,
            map: map(&tones.map(hex), &FIVE),
            brush: brush(Pencil, 0.35, 0.5),
            rich: 0.3,
            ..CLOTH
        }
    });
    let skins = SKINS.iter().map(|(n, c)| Recipe {
        name: name(format!("skin-{n}")),
        base: 0.72,
        scale: 0.11,
        map: map(&all(c), &FIVE),
        layers: const { &[lay(Wide, 0.05, 0.5, 0.25), lay(Rise, 0.05, 0.5, 0.5)] },
        rich: 0.1,
        ..BASE
    });
    let hairs = HAIRS.iter().map(|(n, c)| Recipe {
        name: name(format!("hair-{n}")),
        base: 0.66,
        layers: SOFT,
        map: map(&all(c), &[0.0, 0.3, 0.62, 1.0]),
        rich: 0.3,
        ..HAIR
    });
    let used = USED.iter().map(|(n, c)| Recipe { name: n, map: map(c, &FIVE), ..CLOTH });
    FIRST.into_iter().chain(cloths).chain(skins).chain(hairs).chain(used).collect()
});
