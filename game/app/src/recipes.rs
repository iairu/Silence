//! How every kind of thing is coloured. This is the file to play with.
//!
//! Each recipe has its own gradient map, as many colours as it likes at any
//! spacing, and four grey layers, each with its own pattern and blend mode.
//! Every recipe mixes difference, which draws lines where tones meet, with
//! exclusion, which turns them softly. Then come two layers of colour:
//! Ondrej's brush strokes, multiplied, and an overlay that raises saturation.

/// The pattern a layer is cut from. The numbers match `blob.wesl`.
#[derive(Clone, Copy)]
pub enum Pattern {
    /// Noise under the widest, the middle and the narrowest blur.
    Wide = 0,
    Middle = 1,
    Narrow = 2,
    /// Thin lines where the wide and the middle blur meet.
    Cracks = 3,
    /// Bent stripes around the thing: strata, wood grain, fur.
    Bands = 4,
    /// Fine lines, pulled long like brushed metal or cloth.
    Brushed = 5,
    /// From the bottom to the top of the thing.
    Rise = 6,
}

/// The same names as in a paint program.
#[derive(Clone, Copy)]
pub enum Mode {
    Multiply = 1,
    Screen = 2,
    Overlay = 3,
    SoftLight = 4,
    Difference = 5,
    Exclusion = 6,
    Dodge = 7,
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

use Mode::*;
use Pattern::*;
use Stroke::*;

pub struct Layer {
    pub pattern: Pattern,
    pub mode: Mode,
    pub amount: f32,
    /// The curve over the blurred pattern: where it cuts, and how softly.
    pub cut: f32,
    pub soft: f32,
}

const fn lay(pattern: Pattern, mode: Mode, amount: f32, cut: f32, soft: f32) -> Layer {
    Layer { pattern, mode, amount, cut, soft }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Place {
    /// Acts in the game: strong colour, dark rim, pattern moves with it.
    Actor,
    /// Scenery that stands: quiet colour.
    Scenery,
    /// The ground itself: quiet colour, pattern lies on the world.
    Ground,
}

pub struct Recipe {
    pub name: &'static str,
    pub place: Place,
    /// Tone from 0 to 1, and the colour it turns into.
    pub map: &'static [(f32, u32)],
    pub layers: [Layer; 4],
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
    pub metal: f32,
}

const BASE: Recipe = Recipe {
    name: "",
    place: Place::Actor,
    map: &[],
    layers: [
        lay(Wide, SoftLight, 0.0, 0.5, 0.1),
        lay(Middle, SoftLight, 0.0, 0.5, 0.1),
        lay(Narrow, SoftLight, 0.0, 0.5, 0.1),
        lay(Narrow, SoftLight, 0.0, 0.5, 0.1),
    ],
    brush: brush(Dabs, 0.0, 1.0),
    rich: 0.5,
    base: 0.6,
    scale: 0.5,
    accent: 0.0,
    glow: 0.0,
    rough: 0.75,
    metal: 0.0,
};
const SCENERY: Recipe = Recipe { place: Place::Scenery, rough: 0.95, ..BASE };
const GROUND: Recipe = Recipe { place: Place::Ground, rough: 0.95, ..BASE };

#[rustfmt::skip]
pub const RECIPES: [Recipe; 19] = [
    // Cold hollows, moss, lichen, then dry straw where the sun lies.
    Recipe {
        name: "ground", base: 0.64, scale: 0.022, accent: 0.04,
        map: &[(0.0, 0x1b2230), (0.28, 0x3a4a54), (0.46, 0x5f7066), (0.60, 0x8a9176), (0.74, 0xb9b08a), (1.0, 0xf3e6c4)],
        layers: [lay(Wide, Difference, 0.26, 0.52, 0.14), lay(Middle, Difference, 0.14, 0.54, 0.05), lay(Narrow, SoftLight, 0.09, 0.62, 0.16), lay(Wide, Exclusion, 0.16, 0.60, 0.10)],
        brush: brush(Dabs, 0.55, 0.11), rich: 0.55,
        ..GROUND
    },
    // Air between you and the hills: only blue-grey to pale rose.
    Recipe {
        name: "far", base: 0.62, scale: 0.14,
        map: &[(0.0, 0x4a5468), (0.5, 0x8590a0), (0.8, 0xb9b6b8), (1.0, 0xe6d8cc)],
        layers: [lay(Wide, SoftLight, 0.5, 0.5, 0.25), lay(Rise, Screen, 0.2, 0.5, 0.5), lay(Middle, Exclusion, 0.06, 0.5, 0.2), lay(Middle, Difference, 0.10, 0.52, 0.03)],
        brush: brush(Dabs, 0.30, 0.8), rich: 0.2,
        ..SCENERY
    },
    // Wet to dry sand, with tide lines.
    Recipe {
        name: "sand", base: 0.74, scale: 0.09,
        map: &[(0.0, 0x2c3440), (0.35, 0x6d6a66), (0.55, 0xa8957a), (0.8, 0xdccba4), (1.0, 0xfff4da)],
        layers: [lay(Cracks, Difference, 0.30, 0.45, 0.2), lay(Middle, SoftLight, 0.5, 0.5, 0.15), lay(Narrow, Overlay, 0.35, 0.6, 0.06), lay(Wide, Exclusion, 0.20, 0.5, 0.08)],
        brush: brush(Dabs, 0.55, 0.30), rich: 0.5,
        ..GROUND
    },
    // Blue shade under the crown, sage, then a pale yellow-green edge.
    Recipe {
        name: "leaf", base: 0.56, scale: 0.20, accent: 0.06,
        map: &[(0.0, 0x101c2c), (0.25, 0x28434e), (0.45, 0x4c6a5c), (0.65, 0x869667), (0.82, 0xc3c083), (1.0, 0xf6eebc)],
        layers: [lay(Middle, Difference, 0.30, 0.52, 0.03), lay(Narrow, Overlay, 0.28, 0.55, 0.12), lay(Rise, SoftLight, 0.6, 0.5, 0.5), lay(Wide, Exclusion, 0.24, 0.5, 0.05)],
        brush: brush(Dabs, 0.80, 0.6), rich: 0.7,
        ..SCENERY
    },
    Recipe {
        name: "bark", base: 0.46, scale: 0.29,
        map: &[(0.0, 0x17131f), (0.35, 0x45363d), (0.6, 0x7d675c), (0.85, 0xb7a48b), (1.0, 0xe8dcc0)],
        layers: [lay(Brushed, Difference, 0.40, 0.5, 0.12), lay(Wide, SoftLight, 0.5, 0.5, 0.2), lay(Narrow, Multiply, 0.3, 0.6, 0.05), lay(Middle, Exclusion, 0.20, 0.5, 0.08)],
        brush: brush(Grain, 0.85, 0.9), rich: 0.5,
        ..SCENERY
    },
    // Layers of stone: violet-grey, blue-grey, warm chalk.
    Recipe {
        name: "rock", base: 0.60, scale: 0.18, accent: 0.05,
        map: &[(0.0, 0x1a1a2a), (0.22, 0x3d3b52), (0.45, 0x6b7380), (0.62, 0x939894), (0.8, 0xc6beb0), (1.0, 0xfff8ea)],
        layers: [lay(Bands, Exclusion, 0.26, 0.5, 0.12), lay(Cracks, Multiply, 0.55, 0.60, 0.12), lay(Narrow, Overlay, 0.4, 0.55, 0.08), lay(Cracks, Difference, 0.22, 0.5, 0.08)],
        brush: brush(Pencil, 0.65, 0.6), rich: 0.4,
        ..SCENERY
    },
    // Dyed cloth: ink, ultramarine, then a turquoise sheen.
    Recipe {
        name: "cloth", base: 0.52, scale: 0.22, accent: 0.10,
        map: &[(0.0, 0x0c0a34), (0.3, 0x1f2f8f), (0.55, 0x2368d6), (0.75, 0x35b3dc), (1.0, 0xd9fff0)],
        layers: [lay(Wide, SoftLight, 0.7, 0.5, 0.15), lay(Brushed, Difference, 0.16, 0.5, 0.15), lay(Rise, Overlay, 0.4, 0.5, 0.5), lay(Middle, Exclusion, 0.20, 0.52, 0.04)],
        brush: brush(Pencil, 0.55, 0.50), rich: 0.7,
        ..BASE
    },
    // Red under the shade, as light does in real skin.
    Recipe {
        name: "skin", base: 0.72, scale: 0.11,
        map: &[(0.0, 0x4a1030), (0.35, 0xb0453f), (0.6, 0xe48f6c), (0.8, 0xf8c49c), (1.0, 0xfff0d8)],
        layers: [lay(Wide, SoftLight, 0.25, 0.5, 0.25), lay(Rise, SoftLight, 0.25, 0.5, 0.5), lay(Middle, Exclusion, 0.03, 0.5, 0.2), lay(Cracks, Difference, 0.05, 0.7, 0.1)],
        brush: brush(Pencil, 0.10, 0.40), rich: 0.1,
        ..BASE
    },
    // Dark and bright take turns, as in polished metal.
    Recipe {
        name: "steel", base: 0.78, scale: 0.18, rough: 0.3, metal: 0.6,
        map: &[(0.0, 0x10142c), (0.25, 0x4d5a86), (0.42, 0xa9bcd6), (0.52, 0x5f6d94), (0.72, 0xc4d6e8), (0.86, 0xf2ead6), (1.0, 0xffffff)],
        layers: [lay(Brushed, Difference, 0.22, 0.5, 0.2), lay(Wide, Dodge, 0.25, 0.55, 0.1), lay(Cracks, Multiply, 0.2, 0.7, 0.1), lay(Middle, Exclusion, 0.14, 0.5, 0.1)],
        brush: brush(Pencil, 0.35, 0.40), rich: 0.3,
        ..BASE
    },
    Recipe {
        name: "wood", base: 0.56, scale: 0.25,
        map: &[(0.0, 0x260b16), (0.3, 0x6b2f1f), (0.5, 0xa8622f), (0.72, 0xd99a4e), (1.0, 0xffe6a8)],
        layers: [lay(Bands, Difference, 0.28, 0.5, 0.15), lay(Brushed, Multiply, 0.35, 0.5, 0.15), lay(Wide, SoftLight, 0.5, 0.5, 0.2), lay(Middle, Exclusion, 0.18, 0.5, 0.06)],
        brush: brush(Grain, 0.85, 0.40), rich: 0.6,
        ..BASE
    },
    // Striped hide: plum shade, rust, orange, cream bristles.
    Recipe {
        name: "boar", base: 0.60, scale: 0.22, accent: 0.10,
        map: &[(0.0, 0x26061f), (0.22, 0x6e1526), (0.45, 0xc4451f), (0.65, 0xf08a2c), (0.82, 0xffc766), (1.0, 0xfff3c9)],
        layers: [lay(Bands, Difference, 0.34, 0.58, 0.04), lay(Brushed, Overlay, 0.45, 0.5, 0.15), lay(Wide, SoftLight, 0.5, 0.5, 0.15), lay(Middle, Exclusion, 0.22, 0.55, 0.05)],
        brush: brush(Grain, 0.75, 0.45), rich: 0.8,
        ..BASE
    },
    // Poison skin: violet body, hot pink, and sick green in the brightest spots.
    Recipe {
        name: "spitter", base: 0.55, scale: 0.25, accent: 0.22,
        map: &[(0.0, 0x12062e), (0.3, 0x4b1a80), (0.52, 0xa92fae), (0.68, 0xff6bb0), (0.8, 0xe9f08a), (1.0, 0xc8ffcf)],
        layers: [lay(Middle, Exclusion, 0.55, 0.60, 0.02), lay(Narrow, Dodge, 0.35, 0.62, 0.03), lay(Rise, SoftLight, 0.5, 0.5, 0.5), lay(Bands, Difference, 0.18, 0.6, 0.05)],
        brush: brush(Maze, 0.80, 0.40), rich: 0.3,
        ..BASE
    },
    // Cracked gold plates over dark olive.
    Recipe {
        name: "mauler", base: 0.62, scale: 0.22, accent: 0.06,
        map: &[(0.0, 0x161608), (0.25, 0x4a3a10), (0.45, 0x99701a), (0.65, 0xe0ac2c), (0.82, 0xffe27a), (1.0, 0xf4ffe0)],
        layers: [lay(Cracks, Multiply, 0.85, 0.45, 0.10), lay(Wide, Difference, 0.24, 0.52, 0.03), lay(Narrow, Overlay, 0.4, 0.55, 0.08), lay(Middle, Exclusion, 0.22, 0.5, 0.05)],
        brush: brush(Dabs, 0.80, 0.45), rich: 0.7,
        ..BASE
    },
    // Embers under black skin: the cracks run hot.
    Recipe {
        name: "warden", base: 0.34, scale: 0.22, accent: 0.12,
        map: &[(0.0, 0x07030f), (0.25, 0x2b0a35), (0.42, 0x6d0f3e), (0.58, 0xc91f35), (0.74, 0xff6a2e), (0.88, 0xffd15c), (1.0, 0xfffbe6)],
        layers: [lay(Cracks, Screen, 0.75, 0.55, 0.12), lay(Wide, Difference, 0.30, 0.55, 0.03), lay(Middle, SoftLight, 0.5, 0.5, 0.1), lay(Middle, Exclusion, 0.24, 0.5, 0.05)],
        brush: brush(Maze, 0.85, 0.40), rich: 0.8,
        ..BASE
    },
    Recipe {
        name: "dark", base: 0.32, scale: 0.14,
        map: &[(0.0, 0x06060f), (0.35, 0x231f3a), (0.6, 0x4b4a72), (0.85, 0x8f9ac0), (1.0, 0xdfeaff)],
        layers: [lay(Brushed, Exclusion, 0.16, 0.5, 0.15), lay(Wide, SoftLight, 0.5, 0.5, 0.2), lay(Rise, Screen, 0.12, 0.6, 0.4), lay(Cracks, Difference, 0.10, 0.5, 0.1)],
        brush: brush(Pencil, 0.60, 0.50), rich: 0.4,
        ..BASE
    },
    Recipe {
        name: "bone", base: 0.80, scale: 0.18,
        map: &[(0.0, 0x2e1d33), (0.35, 0x85626a), (0.6, 0xc9ab8f), (0.82, 0xf0e2c0), (1.0, 0xfffef2)],
        layers: [lay(Cracks, Difference, 0.20, 0.65, 0.1), lay(Rise, SoftLight, 0.4, 0.5, 0.5), lay(Narrow, Multiply, 0.15, 0.6, 0.08), lay(Middle, Exclusion, 0.12, 0.5, 0.08)],
        brush: brush(Pencil, 0.45, 0.40), rich: 0.4,
        ..BASE
    },
    Recipe {
        name: "fire", base: 0.66, scale: 0.22, glow: 0.45, accent: 0.10,
        map: &[(0.0, 0x5a0618), (0.3, 0xd6240f), (0.55, 0xff7a14), (0.78, 0xffcf3f), (1.0, 0xfffbe0)],
        layers: [lay(Middle, Difference, 0.40, 0.5, 0.10), lay(Wide, Dodge, 0.45, 0.5, 0.15), lay(Cracks, Screen, 0.4, 0.6, 0.15), lay(Narrow, Exclusion, 0.10, 0.55, 0.06)],
        brush: brush(Dabs, 0.25, 0.40), rich: 0.4,
        ..BASE
    },
    Recipe {
        name: "wave", base: 0.62, scale: 0.18, glow: 0.40, accent: 0.12,
        map: &[(0.0, 0x06145e), (0.3, 0x0f55d8), (0.52, 0x18c0f0), (0.7, 0x7dffe0), (1.0, 0xffffff)],
        layers: [lay(Bands, Difference, 0.40, 0.5, 0.10), lay(Cracks, Dodge, 0.50, 0.55, 0.1), lay(Wide, SoftLight, 0.5, 0.5, 0.1), lay(Middle, Exclusion, 0.25, 0.5, 0.06)],
        brush: brush(Maze, 0.40, 0.40), rich: 0.7,
        ..BASE
    },
    Recipe {
        name: "seeker", base: 0.62, scale: 0.18, glow: 0.40, accent: 0.20,
        map: &[(0.0, 0x1c0460), (0.3, 0x6a1be0), (0.52, 0xc45cff), (0.74, 0xffa8ec), (1.0, 0xfffbe8)],
        layers: [lay(Middle, Exclusion, 0.50, 0.55, 0.04), lay(Cracks, Dodge, 0.50, 0.55, 0.1), lay(Rise, SoftLight, 0.5, 0.5, 0.5), lay(Bands, Difference, 0.25, 0.5, 0.06)],
        brush: brush(Maze, 0.40, 0.40), rich: 0.7,
        ..BASE
    },
];
