//! Something stands at the edge of what one can see, in every place. Nobody explains it,
//! nothing points at it, and it can never be reached: it is always beyond the boundary.
//! When one has walked on and is not looking, it may stand on another hill.

use crate::Game;
use crate::look::{Look, Paint};
use crate::stage::Border;
use bevy::asset::RenderAssetUsages;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use rpg_core::land::{Land, MEADOW};
use rpg_core::math::{V2, v2};
use std::f32::consts::{FRAC_PI_2, TAU};

pub struct FarPlugin;

impl Plugin for FarPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (place, keep_away, stir).chain().after(crate::places::raise));
    }
}

/// What stands there, the hills it may choose from, and where the player was when it chose.
#[derive(Component)]
struct Far {
    /// Where, and how high.
    spots: Vec<(V2, f32)>,
    now: usize,
    chosen: V2,
}

#[derive(Component, Clone, Copy)]
enum Stirs {
    /// Turns like a wheel, now and then.
    Wheel,
    Circles,
    /// Goes slowly from one side to the other, this far.
    Walks(f32),
    Rises(f32),
}

/// Each town: which way it stands from there, and where it can stand.
const TOWNS: [(&str, f32, Where); 25] = [
    ("noonstead", -0.78, Where::Hill),
    ("highbrook", 0.28, Where::Hill),
    ("lowbrook", 1.56, Where::Water),
    ("tenley", 2.63, Where::Hill),
    ("marrowby", -2.79, Where::Hill),
    ("ashmere", -1.76, Where::Hill),
    ("plumb", -0.71, Where::Hill),
    ("honeyfold", -0.01, Where::Hill),
    ("quayle", -2.2, Where::Water),
    ("mirrim", -2.95, Where::Hill),
    ("sift", 2.99, Where::Hill),
    ("ochrelle", -2.49, Where::Hill),
    ("tangle", -1.6, Where::Hill),
    ("merrin", 0.42, Where::Hill),
    ("kingsrest", -0.48, Where::Hill),
    ("twain", -0.08, Where::Hill),
    ("oldthanks", 2.61, Where::Hill),
    ("goldmere", 0.74, Where::Hill),
    ("larkspire", 0.98, Where::Hill),
    ("mendwell", 0.8, Where::Hill),
    ("cupfall", -2.86, Where::Hill),
    ("rootover", 2.56, Where::Hill),
    ("highcrown", -FRAC_PI_2, Where::Hill),
    ("sevenbridge", -1.11, Where::Water),
    ("eavesdeep", 1.91, Where::Hill),
];

/// Roads on which it stands nearer than anywhere else.
fn grim(land: &Land) -> bool {
    land.road && crate::edges::ROADS.iter().any(|r| r.0 == land.id && r.1 == "forbidden")
}

#[derive(Clone, Copy, PartialEq)]
enum Where {
    Hill,
    Water,
}

/// The best three places around for it: high against the sky, or out on the water.
fn spots(land: &Land, toward: f32, on: Where) -> Vec<V2> {
    let (from, to) = if grim(land) { (16.0, 34.0) } else { (34.0, 76.0) };
    let mut all: Vec<(f32, f32, V2)> = (-15..=15)
        .map(|i| {
            let off = i as f32 * 0.14;
            let way = v2((toward + off).cos(), (toward + off).sin());
            // Where this way leaves the map.
            let edge =
                (land.half.x / way.x.abs().max(0.01)).min(land.half.y / way.y.abs().max(0.01));
            let steps = (0..).map(|k| from + 4.0 * k as f32).take_while(|r| *r <= to);
            let best = steps
                .map(|r| {
                    let at = land.mid + way * (edge + r);
                    let high = land.high(at);
                    let good = match on {
                        Where::Hill => high / (edge + r),
                        Where::Water => -high * 0.1 - r * 0.001,
                    };
                    (good, at)
                })
                .max_by(|a, b| a.0.total_cmp(&b.0))
                .expect("there are steps");
            (best.0 - off.abs() * 0.05, off, best.1)
        })
        .collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut chosen: Vec<(f32, V2)> = vec![];
    for (_, off, at) in all {
        if chosen.len() < 3 && chosen.iter().all(|c| (c.0 - off).abs() > 0.4) {
            chosen.push((off, at));
        }
    }
    chosen.into_iter().map(|c| c.1).collect()
}

/// How wide the hill is on which it stands.
const HILL: f32 = 38.0;

/// How high it stands: on a hill that looks over the trees around the place.
fn top(land: &Land, on: Where, spot: V2) -> f32 {
    let high = land.high(spot);
    match on {
        Where::Hill => high.max(3.0 + 0.125 * spot.dist(land.mid)),
        Where::Water => high,
    }
}

/// How high that hill is here.
fn slope(land: &Land, spot: V2, top: f32, at: V2) -> f32 {
    let off = at - spot;
    let near = crate::look::smooth((1.0 - off.len() / HILL).max(0.0));
    let rough = 1.0 + 0.10 * (off.x * 0.19).sin() * (off.y * 0.16 + 1.0).sin() * (1.0 - near);
    let low = land.high(at) - 0.6;
    low + (top - low) * near * rough
}

/// The ground here, with the hill or without it.
fn rise(land: &Land, spot: V2, top: f32, at: V2) -> f32 {
    land.high(at).max(slope(land, spot, top, at))
}

/// That hill, painted with the ground of the place like all its other hills.
fn hill(land: &Land, spot: V2, top: f32) -> Mesh {
    const WIDE: i32 = 14;
    let (mut points, mut normals, mut uvs, mut faces) = (vec![], vec![], vec![], vec![]);
    let high = |at: V2| slope(land, spot, top, at);
    for j in -WIDE..=WIDE {
        for i in -WIDE..=WIDE {
            let at = spot + v2(i as f32, j as f32) * (HILL / WIDE as f32);
            let off = at - land.mid;
            points.push([off.x, high(at), off.y]);
            let step = |x: f32, y: f32| high(at + v2(x, y)) - high(at - v2(x, y));
            normals.push(Vec3::new(-step(1.0, 0.0), 2.0, -step(0.0, 1.0)).normalize().to_array());
            uvs.push([off.x / (2.0 * land.half.x) + 0.5, off.y / (2.0 * land.half.y) + 0.5]);
            if i < WIDE && j < WIDE {
                let (a, row) = (points.len() as u32 - 1, 2 * WIDE as u32 + 1);
                faces.extend([a, a + row, a + 1, a + 1, a + row, a + row + 1]);
            }
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(faces))
}

/// Everything is drawn a little larger than it is, or nobody would ever notice it.
const SIZE: f32 = 1.5;

/// A few plain shapes put together. From so far away nobody sees a brush stroke.
#[derive(Default)]
struct Cut(Option<Mesh>);

impl Cut {
    fn add(&mut self, mesh: impl Into<Mesh>, at: [f32; 3], size: [f32; 3], turn: Quat) -> &mut Cut {
        let t = Transform { translation: at.into(), rotation: turn, scale: size.into() };
        let next = mesh.into().transformed_by(t);
        match &mut self.0 {
            Some(all) => all.merge(&next).expect("all shapes are alike"),
            none => *none = Some(next),
        }
        self
    }
    fn block(&mut self, at: [f32; 3], size: [f32; 3], lean: f32) -> &mut Cut {
        self.add(Cuboid::new(1.0, 1.0, 1.0), at, size, Quat::from_rotation_z(lean))
    }
    fn ball(&mut self, at: [f32; 3], size: [f32; 3]) -> &mut Cut {
        self.add(Sphere::new(1.0).mesh().uv(10, 7), at, size, Quat::IDENTITY)
    }
    fn cone(&mut self, at: [f32; 3], r: f32, h: f32) -> &mut Cut {
        self.add(Cone::new(1.0, 1.0).mesh().resolution(9), at, [r, h, r], Quat::IDENTITY)
    }
    /// A thin piece of wood from here to there.
    fn beam(&mut self, a: [f32; 3], b: [f32; 3], r: f32) -> &mut Cut {
        let (a, b): (Vec3, Vec3) = (a.into(), b.into());
        let q = Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or(Vec3::Y));
        let long = a.distance(b) + r;
        self.add(Cuboid::new(1.0, 1.0, 1.0), ((a + b) / 2.0).into(), [r, long, r], q)
    }
    fn person(&mut self, x: f32, y: f32, s: f32) -> &mut Cut {
        self.cone([x, y + 0.95 * s, 0.0], 0.42 * s, 2.0 * s)
            .block([x, y + 1.35 * s, 0.0], [0.62 * s, 0.5 * s, 0.3 * s], 0.0)
            .ball([x, y + 1.98 * s, 0.0], [0.2 * s, 0.27 * s, 0.2 * s])
            .beam([x - 0.34 * s, y + 1.5 * s, 0.0], [x - 0.42 * s, y + 0.55 * s, 0.0], 0.13 * s)
            .beam([x + 0.34 * s, y + 1.5 * s, 0.0], [x + 0.42 * s, y + 0.55 * s, 0.0], 0.13 * s)
    }
}

/// What stands far away: dark shapes, pale ones, those that glow, and one that moves.
#[derive(Default)]
struct Sight {
    dark: Cut,
    pale: Cut,
    glow: Cut,
    moving: Option<(Stirs, Cut, Vec3)>,
}

/// `hill` tells how high the ground lies so many metres to the side, against the middle.
fn sight(id: &str, hill: &dyn Fn(f32) -> f32) -> Sight {
    let mut s = Sight::default();
    let (dark, pale, glow) = (&mut s.dark, &mut s.pale, &mut s.glow);
    match id {
        "honeyfold" => {
            dark.beam([0.0, -1.0, 0.0], [0.3, 4.2, 0.0], 0.42);
            for (x, y, to, up) in [
                (0.2, 3.0, -2.2, 5.0),
                (0.3, 4.0, 2.0, 6.0),
                (0.2, 3.6, 0.4, 6.9),
                (-1.1, 4.1, -1.3, 5.7),
            ] {
                dark.beam([x, y, 0.0], [to, up, 0.0], 0.2);
            }
            pale.block([1.5, 4.5, 0.1], [0.95, 1.5, 0.05], 0.06);
        }
        "highbrook" => {
            for x in [-1.9, 1.9] {
                dark.beam([x, -1.0, 0.0], [x * 0.3, 8.4, 0.0], 0.34);
            }
            dark.beam([-1.3, 2.6, 0.0], [1.0, 5.0, 0.0], 0.2).beam(
                [1.3, 2.6, 0.0],
                [-1.0, 5.0, 0.0],
                0.2,
            );
            dark.beam([0.0, 8.0, 0.0], [5.0, -0.5, 0.0], 0.3);
            dark.block([5.4, 0.9, 0.0], [3.0, 2.8, 2.0], 0.0);
            let mut wheel = Cut::default();
            wheel.add(
                Torus::new(1.15, 1.35).mesh().major_resolution(20).minor_resolution(5),
                [0.0; 3],
                [1.0; 3],
                Quat::from_rotation_x(FRAC_PI_2),
            );
            for i in 0..3 {
                wheel.block([0.0; 3], [2.5, 0.12, 0.12], i as f32 * TAU / 6.0);
            }
            s.moving = Some((Stirs::Wheel, wheel, Vec3::new(0.0, 8.9, 0.0)));
        }
        "plumb" => {
            for i in 0..41 {
                let x = (i as f32 - 20.0) * 1.15;
                let last = i == 27;
                let (tall, wide) = if last { (3.1, 0.34) } else { (1.7, 0.2) };
                dark.block(
                    [x, hill(x) + tall * 0.5 - 0.3, 0.0],
                    [wide, tall, wide],
                    if last { 0.09 } else { 0.0 },
                );
            }
        }
        "ashmere" => {
            // One lit window, in something too dark to make out.
            dark.block([0.0, 1.4, -0.6], [3.4, 5.6, 1.0], 0.0).cone([0.0, 5.2, -0.6], 2.3, 2.2);
            for (x, y) in [(-0.42, 2.0), (0.42, 2.0), (-0.42, 3.1), (0.42, 3.1)] {
                glow.block([x, y, 0.0], [0.72, 0.95, 0.05], 0.0);
            }
        }
        "marrowby" => {
            dark.block([0.0, 1.5, 0.0], [3.0, 1.1, 1.4], 0.03).block(
                [0.2, 2.4, 0.0],
                [2.3, 0.9, 1.2],
                0.05,
            );
            dark.beam([1.4, 1.2, 0.0], [3.6, 0.9, 0.0], 0.12);
            for x in [-1.0, 1.0] {
                dark.add(
                    Cylinder::new(0.8, 0.14).mesh().resolution(14),
                    [x, 0.7, 0.8],
                    [1.0; 3],
                    Quat::from_rotation_x(FRAC_PI_2),
                );
            }
        }
        "lowbrook" => {
            dark.ball([0.0, 0.5, 0.0], [2.3, 0.55, 0.7]).beam(
                [2.0, 0.6, 0.0],
                [2.5, 1.5, 0.0],
                0.16,
            );
            dark.beam([-3.2, -0.5, 0.0], [-3.2, 1.9, 0.0], 0.24).beam(
                [-3.2, 1.4, 0.0],
                [-1.9, 0.9, 0.0],
                0.06,
            );
        }
        "tenley" => {
            glow.ball([0.0, 4.6, 0.0], [0.42, 0.5, 0.42]);
            dark.beam([0.0, 4.9, 0.0], [0.0, 6.0, 0.0], 0.07)
                .beam([0.2, 6.0, 0.0], [-2.0, 6.1, 0.0], 0.2)
                .beam([-1.9, -2.5, 0.0], [-1.9, 6.6, 0.0], 0.3)
                .beam([-1.9, 4.6, 0.0], [-0.7, 6.0, 0.0], 0.14);
        }
        "mendwell" => {
            dark.block([0.0, 1.1, 0.0], [0.9, 2.8, 0.9], 0.0).block(
                [0.0, 2.6, 0.0],
                [1.15, 0.3, 1.1],
                0.0,
            );
            let mut smoke = Cut::default();
            for i in 0..7 {
                let n = i as f32;
                let r = 0.45 + 0.2 * n;
                smoke.ball([0.5 * n + 0.3 * (n * 1.9).sin(), 1.1 * n, 0.0], [r, r * 0.8, r]);
            }
            s.moving = Some((Stirs::Rises(0.3), smoke, Vec3::new(0.0, 3.3, 0.0)));
        }
        "twain" => {
            dark.person(-9.0, hill(-9.0), 1.5).person(9.0, hill(9.0), 1.5);
        }
        "merrin" => {
            for i in 0..7 {
                let x = (i as f32 - 3.0) * 2.6;
                let y = hill(x);
                dark.beam([x, y - 0.5, 0.0], [x, y + 2.7, 0.0], 0.14).beam(
                    [x - 0.9, y + 2.0, 0.0],
                    [x + 0.9, y + 2.05, 0.0],
                    0.14,
                );
                dark.cone([x, y + 1.35, 0.0], 0.75, 1.7)
                    .ball([x, y + 2.6, 0.0], [0.28, 0.32, 0.28]);
            }
        }
        "kingsrest" => {
            dark.beam([-1.0, 0.0, 0.0], [-1.0, 2.1, 0.0], 0.2).beam(
                [1.0, 0.0, 0.0],
                [1.0, 2.1, 0.0],
                0.2,
            );
            dark.block([0.0, 2.0, 0.0], [2.3, 0.26, 1.6], 0.0).block(
                [0.0, 3.9, -0.7],
                [2.2, 3.6, 0.24],
                0.0,
            );
            dark.cone([-0.9, 6.0, -0.7], 0.22, 0.7).cone([0.9, 6.0, -0.7], 0.22, 0.7);
            dark.beam([-4.2, -0.5, 0.0], [-4.2, 6.6, 0.0], 0.3).beam(
                [-4.3, 6.4, 0.0],
                [-2.2, 6.4, 0.0],
                0.24,
            );
        }
        "quayle" => {
            dark.ball([0.0, 1.0, 0.0], [6.0, 1.5, 1.6]).block(
                [-4.9, 2.6, 0.0],
                [2.0, 1.8, 1.8],
                0.0,
            );
            for (x, h) in [(-2.2, 9.5), (1.8, 10.5)] {
                dark.beam([x, 1.0, 0.0], [x, h, 0.0], 0.2).block(
                    [x + 0.2, h * 0.62, 0.0],
                    [2.9, h * 0.42, 0.1],
                    0.03,
                );
            }
            dark.beam([5.0, 1.8, 0.0], [8.0, 3.6, 0.0], 0.18);
        }
        "tangle" => {
            for x in [-7.0, 6.0] {
                dark.beam([x * 1.06, hill(x) - 2.0, 0.0], [x, 13.0, 0.0], 0.8);
            }
            let mut ropes = Cut::default();
            let sag = |t: f32| 1.9 * ((t - 0.55) * 2.0).powi(2) - 1.9;
            for i in 0..16 {
                let (t, u) = (i as f32 / 16.0, (i + 1) as f32 / 16.0);
                let (a, b) = (t * 13.0, u * 13.0);
                ropes.beam([a, sag(t), 0.0], [b, sag(u), 0.0], 0.22).beam(
                    [a, sag(t) + 1.2, 0.0],
                    [b, sag(u) + 1.2, 0.0],
                    0.07,
                );
                ropes.beam([a, sag(t), 0.0], [a, sag(t) + 1.2, 0.0], 0.05);
            }
            s.moving = Some((Stirs::Rises(0.35), ropes, Vec3::new(-7.0, 12.4, 0.0)));
        }
        "ochrelle" => {
            let mut line = Cut::default();
            for i in 0..11 {
                let x = (i as f32 - 5.0) * 1.9;
                line.ball([x, hill(x) + 1.3 + 0.2 * (x * 2.0).sin(), 0.0], [0.17, 0.3, 0.17]);
            }
            s.moving = Some((Stirs::Walks(9.0), line, Vec3::ZERO));
        }
        "sevenbridge" => {
            dark.ball([0.0, 0.0, 0.0], [7.5, 1.3, 3.0]).block(
                [-1.2, 2.2, 0.0],
                [2.6, 2.0, 1.8],
                0.0,
            );
            dark.add(
                Cone::new(1.0, 1.0).mesh().resolution(4),
                [-1.2, 3.9, 0.0],
                [2.1, 1.6, 1.6],
                Quat::from_rotation_y(0.78),
            );
            dark.beam([3.2, 0.8, 0.0], [3.5, 4.2, 0.0], 0.24)
                .ball([3.6, 4.6, 0.0], [1.5, 0.9, 1.0]);
        }
        "mirrim" => {
            dark.add(
                Cylinder::new(1.0, 1.0).mesh().resolution(12),
                [0.0, 5.0, 0.0],
                [1.3, 13.0, 1.3],
                Quat::IDENTITY,
            );
            dark.block([0.0, 11.7, 0.0], [3.5, 0.5, 3.0], 0.0).person(0.0, 11.9, 1.25);
        }
        "sift" => {
            for (x, size) in [(-7.0, 1.0), (-2.6, 1.5), (1.4, 0.8), (5.0, 1.3), (9.5, 0.7)] {
                let at = [x, hill(x) + 0.45 * size, 0.0];
                dark.add(
                    Cone::new(1.0, 1.0).mesh().resolution(4),
                    at,
                    [1.9 * size, 1.9 * size, 1.9 * size],
                    Quat::from_euler(EulerRot::YXZ, 0.78, 0.0, 0.14 * x.sin()),
                );
            }
        }
        "cupfall" => {
            let mut birds = Cut::default();
            for i in 0..8 {
                let a = i as f32 * TAU / 8.0 + 0.3 * (i as f32 * 2.1).sin();
                let (r, y) = (5.0 + 1.5 * (i as f32 * 1.7).sin(), 1.6 * (i as f32 * 2.9).sin());
                let (x, z) = (a.cos() * r, a.sin() * r);
                birds.beam([x - 0.8, y + 0.3, z], [x, y, z], 0.14).beam(
                    [x, y, z],
                    [x + 0.8, y + 0.3, z],
                    0.14,
                );
            }
            s.moving = Some((Stirs::Circles, birds, Vec3::new(0.0, 11.0, 0.0)));
        }
        "rootover" => {
            dark.beam([0.0, -2.0, 0.0], [5.0, 13.0, 0.0], 1.9);
            for (x, y, r) in
                [(5.4, 14.6, 3.2), (3.0, 14.0, 2.3), (7.8, 13.6, 2.4), (6.0, 17.0, 2.2)]
            {
                dark.ball([x, y, 0.0], [r, r * 0.8, r * 0.7]);
            }
            dark.beam([0.2, 0.8, 0.0], [-3.2, -0.3, 0.0], 0.7).beam(
                [0.2, 0.8, 0.0],
                [2.6, -0.6, 0.0],
                0.6,
            );
        }
        "eavesdeep" => {
            dark.ball([0.0, 3.6, -1.6], [6.2, 4.6, 1.4]).block(
                [0.0, -0.5, -1.6],
                [9.0, 6.0, 1.6],
                0.0,
            );
            glow.ball([-3.4, 5.4, 0.0], [0.5, 0.34, 0.3]).ball([3.4, 5.6, 0.0], [0.5, 0.34, 0.3]);
        }
        "oldthanks" => {
            dark.block([0.0, 0.5, 0.0], [2.0, 2.0, 1.6], 0.0).person(0.0, 1.4, 1.9);
        }
        "goldmere" => {
            dark.block([0.0, 2.0, 0.0], [3.6, 3.6, 0.4], 0.0);
        }
        "larkspire" => {
            dark.block([0.0, 2.2, 0.0], [5.2, 5.4, 2.6], 0.0);
            dark.add(
                Cone::new(1.0, 1.0).mesh().resolution(4),
                [0.0, 6.2, 0.0],
                [4.2, 2.8, 2.7],
                Quat::from_rotation_y(0.78),
            );
            for (x, y) in [(-1.5, 3.6), (0.0, 3.6), (1.5, 3.6), (-1.5, 1.4), (1.5, 1.4)] {
                pale.block([x, y, 1.34], [0.8, 1.1, 0.08], 0.0);
            }
        }
        "highcrown" => {
            for i in 0..44 {
                let x = (i as f32 - 22.0) * 1.05;
                let tall = 4.4 + 1.1 * (i as f32 * 1.9).sin() + 0.7 * (i as f32 * 0.7).cos();
                dark.cone([x, hill(x) + tall * 0.5 - 0.6, 0.0], 0.95, tall);
                dark.beam([x, hill(x) - 4.0, 0.0], [x, hill(x) + 0.5, 0.0], 0.3);
            }
        }
        _ => {
            dark.person(0.0, -0.1, 1.6);
        }
    }
    s
}

fn place(
    mut commands: Commands,
    game: Res<Game>,
    mut standing: Local<Option<usize>>,
    old: Query<Entity, Or<(With<Far>, With<Hill>)>>,
    paint: Res<Paint>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let land = game.rules.land();
    if *standing == Some(land.index()) {
        return;
    }
    *standing = Some(land.index());
    old.iter().for_each(|e| commands.entity(e).despawn());
    if std::ptr::eq(land, *MEADOW) {
        return;
    }
    let (toward, on) = TOWNS
        .iter()
        .find(|t| t.0 == land.id)
        .map_or_else(|| ((land.index() as f32 * 2.4) % TAU, Where::Hill), |t| (t.1, t.2));
    let spots = spots(land, toward, on);
    let spots: Vec<(V2, f32)> = spots.into_iter().map(|s| (s, top(land, on, s))).collect();
    for &(spot, top) in spots.iter().filter(|s| s.1 > land.high(s.0) + 0.5) {
        commands.spawn((
            Hill,
            Border,
            Mesh3d(meshes.add(hill(land, spot, top))),
            MeshMaterial3d(paint.ground()),
            Transform::from_xyz(land.mid.x, 0.0, land.mid.y),
            NotShadowCaster,
        ));
    }
    // How far the ground has fallen there, at the lowest of its places and from wherever one
    // looks: all of it stands a little in its hill, and nothing ever hangs in the air.
    let fall = |x: f32| {
        let low = spots.iter().flat_map(|&(spot, top)| {
            let away = (spot - land.mid).norm();
            [-0.35f32, 0.0, 0.35].map(|a| {
                let right = v2(-away.y, away.x);
                let way = right * a.cos() + away * a.sin();
                rise(land, spot, top, spot + way * (x * SIZE)) - top
            })
        });
        low.fold(0.0, f32::min) / SIZE
    };
    let sight = sight(&land.id, &fall);
    // Painted like all the rest, so the haze lies over it and the distance blurs it too.
    let [dark, pale, glow, smoke] = ["dark", "bone", "fire", "stone"].map(|n| paint.get(n));
    let mut parts =
        vec![(sight.dark, dark.clone()), (sight.pale, pale), (sight.glow, glow.clone())];
    commands
        .spawn((
            Far { spots, now: 0, chosen: game.rules.body.at },
            Transform::default(),
            Visibility::default(),
        ))
        .with_children(|p| {
            let quiet = || (NotShadowCaster, NotShadowReceiver);
            for (cut, paint) in parts.drain(..) {
                if let Some(mesh) = cut.0 {
                    p.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(paint), quiet()));
                }
            }
            if let Some((stirs, cut, at)) = sight.moving
                && let Some(mesh) = cut.0
            {
                let paint = match land.id.as_str() {
                    "mendwell" => smoke,
                    "ochrelle" => glow,
                    _ => dark,
                };
                let mesh = (Mesh3d(meshes.add(mesh)), MeshMaterial3d(paint), quiet());
                p.spawn((stirs, Home(at), Transform::from_translation(at), mesh));
            }
        });
}

/// The hills it can stand on.
#[derive(Component)]
struct Hill;

#[derive(Component)]
struct Home(Vec3);

/// It changes its hill only while nobody looks, and never shows up close.
fn keep_away(
    game: Res<Game>,
    look: Res<Look>,
    eye: Single<&Transform, (With<Camera3d>, Without<Far>)>,
    far: Option<Single<(&mut Far, &mut Transform, &mut Visibility)>>,
) {
    let Some(far) = far else { return };
    let (mut far, mut at, mut seen) = far.into_inner();
    let here = game.rules.body.at;
    let (spot, _) = far.spots[far.now];
    let ahead = eye.forward();
    let to = Vec3::new(spot.x, eye.translation.y, spot.y) - eye.translation;
    let hidden = ahead.dot(to.normalize_or(Vec3::Z)) < 0.45;
    if hidden && far.chosen.dist(here) > 22.0 {
        far.now = (far.now + 1) % far.spots.len();
        far.chosen = here;
    }
    let (spot, high) = far.spots[far.now];
    let back = here - spot;
    *at = Transform::from_xyz(spot.x, high, spot.y)
        .with_scale(Vec3::splat(SIZE))
        .with_rotation(Quat::from_rotation_y(back.x.atan2(back.y)));
    let shown = look.far && look.flat < 0.3 && back.len() > 24.0;
    seen.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
}

fn stir(time: Res<Time>, look: Res<Look>, mut all: Query<(&Stirs, &Home, &mut Transform)>) {
    if look.calm {
        return;
    }
    let t = time.elapsed_secs();
    for (stirs, home, mut at) in &mut all {
        match stirs {
            // Half a turn, and then it stands still for a long while.
            Stirs::Wheel => {
                let (whole, part) = ((t / 24.0).floor(), (t / 24.0).fract());
                let turn = whole + crate::look::smooth((part * 4.0).min(1.0));
                at.rotation = Quat::from_rotation_z(turn * 3.3);
            }
            Stirs::Circles => at.rotation = Quat::from_rotation_y(t * 0.16),
            Stirs::Walks(wide) => at.translation = home.0 + Vec3::X * wide * (t * 0.04).sin(),
            Stirs::Rises(by) => {
                at.translation = home.0 + Vec3::Y * by * (t * 0.7).sin();
                at.rotation = Quat::from_rotation_z(0.04 * (t * 0.5).sin());
            }
        }
    }
}
