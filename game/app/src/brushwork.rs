//! Builds things out of Ondrej's brush strokes, so nothing has a polished edge.
//!
//! What his environment paintings do, and what this does the same way:
//!   - Strokes run along the form and shoot past where it ends, so an edge is
//!     the side of a stroke or the ragged end of its bristles.
//!   - Neighbouring strokes cross over each other, each in one flat tone.
//!   - No outline runs all the way round. The lit side has a few broken pale
//!     strokes, the shaded side a few dry dark ones, and between them the edge
//!     is lost.
//!
//! Each stroke is a card that `blob.wesl` turns to the camera. A slightly
//! smaller solid body stays inside, fills the gaps and casts the shadow.

use crate::detail::decimate;
use bevy::mesh::{Indices, VertexAttributeValues};
use bevy::prelude::*;
use rpg_core::math::Rng;
use std::f32::consts::TAU;

/// Which way the strokes run over a thing, in its own space.
#[derive(Clone, Copy)]
pub enum Flow {
    /// Down from the top, swaying to both sides.
    Down,
    /// Along the up axis.
    Up,
    /// Along the forward axis.
    Forward,
    /// Around the up axis.
    Around,
    /// Across, in broad planes.
    Slant,
    /// Along the first side of each face.
    Side,
}

pub struct Bristles {
    pub flow: Flow,
    /// Strokes that cover the thing.
    pub cover: usize,
    /// Pale and dark strokes that only show along the edge.
    pub edge: usize,
    /// Half the length of a stroke.
    pub length: f32,
    /// Half the width of the card. The paint fills about half of it.
    pub width: f32,
    /// How far the solid body inside lies below the strokes. None: no body.
    pub inset: Option<f32>,
}

fn floats3(mesh: &Mesh, name: bevy::mesh::MeshVertexAttribute) -> Vec<Vec3> {
    match mesh.attribute(name) {
        Some(VertexAttributeValues::Float32x3(v)) => v.iter().map(|&v| v.into()).collect(),
        _ => vec![],
    }
}

/// Covers a mesh with strokes.
pub fn paint_over(mesh: Mesh, b: Bristles) -> Mesh {
    let mut points = floats3(&mesh, Mesh::ATTRIBUTE_POSITION);
    let mut normals = floats3(&mesh, Mesh::ATTRIBUTE_NORMAL);
    let mut uvs: Vec<Vec2> = match mesh.attribute(Mesh::ATTRIBUTE_UV_0) {
        Some(VertexAttributeValues::Float32x2(v)) => v.iter().map(|&v| v.into()).collect(),
        _ => vec![Vec2::ZERO; points.len()],
    };
    let mut faces: Vec<u32> =
        mesh.indices().map_or(vec![], |i| i.iter().map(|i| i as u32).collect());
    // Where to look strokes up, which way they run, and the card's corner.
    let mut dabs = vec![Vec2::ZERO; points.len()];
    let mut runs = vec![Vec4::W; points.len()];
    let mut cards = vec![Vec4::W; points.len()];

    // Larger faces get more strokes.
    let mut reach = 0.0;
    let areas: Vec<f32> = faces
        .chunks(3)
        .map(|f| {
            let [a, b, c] = [0, 1, 2].map(|i| points[f[i] as usize]);
            reach += (b - a).cross(c - a).length();
            reach
        })
        .collect();
    let solid = faces.clone();
    let body = points.len();
    let mut rng = Rng::new(0xB2054);
    for i in 0..b.cover + b.edge {
        // Even steps over the area leave no bald spots.
        let (n, count) = if i < b.cover { (i, b.cover) } else { (i - b.cover, b.edge) };
        let at = (n as f32 + rng.unit()) / count as f32 * reach;
        let face = areas.partition_point(|&a| a < at).min(areas.len() - 1) * 3;
        let corner = [0, 1, 2].map(|k| solid[face + k] as usize);
        let (mut u, mut v) = (rng.unit(), rng.unit());
        if u + v > 1.0 {
            (u, v) = (1.0 - u, 1.0 - v);
        }
        let mix = |a: &[Vec3]| a[corner[0]] * (1.0 - u - v) + a[corner[1]] * u + a[corner[2]] * v;
        let (point, normal) = (mix(&points), mix(&normals).normalize_or(Vec3::Y));
        let uv = uvs[corner[0]] * (1.0 - u - v) + uvs[corner[1]] * u + uvs[corner[2]] * v;

        // Neighbours lean the same way, as strokes of one hand do.
        let sway =
            0.55 * (point.x * 2.1 + point.y * 1.3 + point.z * 1.7).sin() + 0.5 * (rng.unit() - 0.5);
        let along = match b.flow {
            Flow::Down => -Vec3::Y,
            Flow::Up => Vec3::Y,
            Flow::Forward => Vec3::Z,
            Flow::Around => Vec3::Y.cross(normal),
            Flow::Slant => Vec3::new(0.8, -0.55, 0.3),
            Flow::Side => (points[corner[1]] - points[corner[0]]).normalize_or(Vec3::X),
        };
        let sway = if matches!(b.flow, Flow::Down | Flow::Slant) { sway } else { sway * 0.2 };
        let flat = (along - normal * along.dot(normal)).try_normalize();
        let flat = flat.unwrap_or_else(|| {
            Quat::from_rotation_y(rng.unit() * TAU) * normal.any_orthonormal_vector()
        });
        let run = Quat::from_axis_angle(normal, sway) * flat;

        let edge = i >= b.cover;
        let grow = 0.75 + 0.5 * rng.unit();
        let (long, wide) = if edge { (0.9, 0.4) } else { (1.0, 1.0) };
        let (long, wide) = (b.length * grow * long, b.width * grow * wide);
        // Body strokes are numbered from 1 to 2, edge strokes from 3 to 4.
        let kind = if edge { 3.0 } else { 1.0 } + rng.unit() * 0.99;
        let dab = (rng.unit() * 16.0) as u32 % 16;
        let mirror = if rng.unit() < 0.5 { 1.0 } else { 0.0 };
        let first = points.len() as u32;
        for (x, y) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0f32)] {
            points.push(point);
            normals.push(normal);
            uvs.push(uv);
            runs.push(run.extend(1.0));
            let y_in = if mirror > 0.5 { 1.0 - y } else { y };
            let cell = Vec2::new((dab % 2) as f32, (dab / 2) as f32);
            // Stay clear of the neighbouring strokes in the picture.
            let inside = Vec2::new(0.01 + 0.98 * x, 0.02 + 0.96 * y_in);
            dabs.push((cell + inside) * Vec2::new(0.5, 0.125));
            cards.push(Vec4::new((x * 2.0 - 1.0) * long, (y * 2.0 - 1.0) * wide, kind, 1.0));
        }
        faces.extend([0, 1, 2, 0, 2, 3].map(|k| first + k));
    }
    match b.inset {
        Some(d) => (0..body).for_each(|i| points[i] -= normals[i] * d),
        None => drop(faces.drain(..solid.len())),
    }
    #[cfg(feature = "measure")]
    info!(
        "MODEL {:?}",
        (b.cover, b.edge, b.length, b.width, body, &points, &normals, &runs, &cards, &dabs, &faces)
    );
    let full = Mesh::new(mesh.primitive_topology(), mesh.asset_usage)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, dabs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, runs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, cards)
        .with_inserted_indices(Indices::U32(faces));
    let name = format!("{} {} {} {} {body}", b.cover, b.edge, b.length, b.width);
    if cfg!(feature = "measure") { full } else { decimate(full, &name, body as u32) }
}

/// A crown of leaves: many slim strokes.
pub fn leaves() -> Mesh {
    let b = Bristles {
        flow: Flow::Down,
        cover: 100,
        edge: 30,
        length: 0.55,
        width: 0.3,
        inset: Some(0.16),
    };
    grows(paint_over(Sphere::new(1.0).mesh().uv(14, 9), b), LEAF)
}

/// A stone: flat planes with hard edges, as if struck with a hammer. Many short
/// strokes lie on each plane like paint, and paler chips run along the edges.
pub fn stone() -> Mesh {
    const CORNERS: usize = 20;
    let mut rng = Rng::new(0x570E);
    let corners: Vec<Vec3> = (0..CORNERS)
        .map(|i| {
            let up = 1.0 - 2.0 * (i as f32 + 0.5) / CORNERS as f32;
            let turn = Quat::from_rotation_y(i as f32 * 2.399 + 0.7 * rng.unit());
            let out = turn * Vec3::new((1.0 - up * up).sqrt(), 0.0, 0.0) + Vec3::Y * up;
            out * (0.94 + 0.2 * rng.unit())
        })
        .collect();
    // Every three corners with nothing beyond them are a plane of the stone.
    let (mut planes, mut edges) = (vec![], vec![]);
    for a in 0..CORNERS {
        for b in a + 1..CORNERS {
            for c in b + 1..CORNERS {
                let [p, q, r] = [a, b, c].map(|i| corners[i]);
                let n = (q - p).cross(r - p).normalize_or(Vec3::Y);
                let n = if n.dot(p) < 0.0 { -n } else { n };
                if corners.iter().all(|x| n.dot(*x - p) < 1e-4) {
                    planes.push(if (q - p).cross(r - p).dot(n) > 0.0 {
                        [p, q, r]
                    } else {
                        [p, r, q]
                    });
                    edges.extend([(a, b, n), (b, c, n), (a, c, n)]);
                }
            }
        }
    }
    let b = Bristles {
        flow: Flow::Slant,
        cover: 420,
        edge: 0,
        length: 0.17,
        width: 0.085,
        inset: Some(0.0),
    };
    let mut stone = paint_over(sheet(&planes), b);
    // Each edge belongs to two planes, and faces between them.
    let mut chips = vec![];
    for (i, &(a, b, n)) in edges.iter().enumerate() {
        let Some(other) = edges[i + 1..].iter().find(|e| (e.0, e.1) == (a, b)) else { continue };
        if n.dot(other.2) > 0.93 {
            continue;
        }
        let (p, q, out) = (corners[a], corners[b], (n + other.2).normalize());
        let side = out.cross(q - p).normalize() * 0.012;
        chips.push([p - side, q - side, q + side]);
    }
    let along = Bristles {
        flow: Flow::Side,
        cover: 0,
        edge: chips.len() * 4,
        length: 0.14,
        width: 0.085,
        inset: None,
    };
    let _ = stone.merge(&paint_over(sheet(&chips), along));
    grows(stone, FLAT)
}

/// A hewn stone, one unit wide. Its strokes lie flat on it.
pub fn block() -> Mesh {
    let b = Bristles {
        flow: Flow::Slant,
        cover: 190,
        edge: 0,
        length: 0.13,
        width: 0.075,
        inset: Some(0.0),
    };
    grows(paint_over(Cuboid::new(1.0, 1.0, 1.0).into(), b), FLAT)
}

/// A part of a body. Bodies are small on the screen, so their strokes are
/// large: one can still see each of them.
pub fn limb() -> Mesh {
    let b = Bristles {
        flow: Flow::Down,
        cover: 46,
        edge: 14,
        length: 0.62,
        width: 0.46,
        inset: Some(0.16),
    };
    paint_over(Sphere::new(1.0).mesh().uv(14, 9), b)
}

/// Hair: many fine strokes that run down from the crown.
pub fn locks() -> Mesh {
    let b = Bristles {
        flow: Flow::Down,
        cover: 88,
        edge: 16,
        length: 0.40,
        width: 0.20,
        inset: Some(0.07),
    };
    paint_over(Sphere::new(1.0).mesh().uv(16, 10), b)
}

/// A long thing that stands up, such as a trunk, a leg or a log.
pub fn pole(mesh: Mesh) -> Mesh {
    let b = Bristles {
        flow: Flow::Up,
        cover: 70,
        edge: 24,
        length: 0.45,
        width: 0.2,
        inset: Some(0.05),
    };
    paint_over(mesh, b)
}

/// A box, one unit wide, painted along its forward axis.
pub fn slab() -> Mesh {
    let b = Bristles {
        flow: Flow::Forward,
        cover: 50,
        edge: 16,
        length: 0.38,
        width: 0.3,
        inset: Some(0.05),
    };
    paint_over(Cuboid::new(1.0, 1.0, 1.0).into(), b)
}

/// The shore of the pond.
pub fn shore(minor_radius: f32, major_radius: f32) -> Mesh {
    let b = Bristles {
        flow: Flow::Around,
        cover: 620,
        edge: 160,
        length: 0.8,
        width: 0.3,
        inset: Some(0.05),
    };
    paint_over(Torus { minor_radius, major_radius }.into(), b)
}

/// A tuft of grass: a few strokes that fan out from one foot.
pub fn tuft() -> Mesh {
    let mut fan = Mesh::from(Rectangle::new(0.5, 0.1));
    fan.translate_by(Vec3::Y * 0.26);
    let b = Bristles { flow: Flow::Up, cover: 8, edge: 0, length: 0.32, width: 0.12, inset: None };
    let mut fan = paint_over(fan, b);
    // Lean each blade away from the middle, and turn them all up to the light. What
    // looks away from the camera is left out, and grass has to show from every side.
    let leans: Vec<f32> =
        floats3(&fan, Mesh::ATTRIBUTE_POSITION).iter().map(|p| p.x * 2.2).collect();
    let runs: Vec<Vec4> =
        leans.iter().map(|x| Vec3::new(*x, 1.0, 0.0).normalize().extend(1.0)).collect();
    let lit = vec![Vec3::new(-0.14, 0.98, 0.14); leans.len()];
    fan.insert_attribute(Mesh::ATTRIBUTE_TANGENT, runs);
    fan.insert_attribute(Mesh::ATTRIBUTE_NORMAL, lit);
    grows(fan, BLADE)
}

/// What the wind moves, and in which way, and strokes that lie flat. Everything else is 1.
const LEAF: f32 = 2.0;
const BLADE: f32 = 3.0;
const FLAT: f32 = 4.0;

fn grows(mut mesh: Mesh, how: f32) -> Mesh {
    if let Some(VertexAttributeValues::Float32x4(cards)) = mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
    {
        cards.iter_mut().filter(|c| c[2] > 0.5).for_each(|c| c[3] = how);
    }
    mesh
}

/// A mark on the ground, one unit long: a few dry strokes and nothing under them.
pub fn mark() -> Mesh {
    let b = Bristles { flow: Flow::Side, cover: 7, edge: 0, length: 0.42, width: 0.3, inset: None };
    let sheet = Plane3d::new(Vec3::Y, Vec2::new(0.25, 0.25)).mesh().build();
    grows(paint_over(sheet, b), FLAT)
}

/// A sawn board, one unit in size. Its strokes end where the wood ends, so that what is
/// built of boards, such as a bridge, has a straight edge.
pub fn board(cover: usize) -> Mesh {
    let b = Bristles {
        flow: Flow::Forward,
        cover,
        edge: 0,
        length: 0.2,
        width: 0.12,
        inset: Some(0.0),
    };
    let mut mesh = grows(paint_over(Cuboid::new(1.0, 1.0, 1.0).into(), b), FLAT);
    let of = |mesh: &Mesh, name| match mesh.attribute(name) {
        Some(VertexAttributeValues::Float32x4(v)) => v.clone(),
        _ => vec![],
    };
    let normals = floats3(&mesh, Mesh::ATTRIBUTE_NORMAL);
    let (runs, cards) = (of(&mesh, Mesh::ATTRIBUTE_TANGENT), of(&mesh, Mesh::ATTRIBUTE_COLOR));
    if let Some(VertexAttributeValues::Float32x3(points)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for (i, p) in points.iter_mut().enumerate().filter(|(i, _)| cards[*i][2] > 0.5) {
            let run = Vec3::new(runs[i][0], runs[i][1], runs[i][2]);
            let side = normals[i].cross(run);
            let reach = (run * cards[i][0]).abs() + (side * cards[i][1]).abs();
            let room = (Vec3::splat(0.5) - reach).max(Vec3::ZERO);
            let at = Vec3::from(*p);
            *p = at.clamp(-room, room).to_array();
        }
    }
    mesh
}

/// The walls of a house or a tower, one unit in size: planks and plaster.
pub fn walls(mesh: Mesh) -> Mesh {
    let b = Bristles {
        flow: Flow::Up,
        cover: 190,
        edge: 46,
        length: 0.2,
        width: 0.11,
        inset: Some(0.015),
    };
    paint_over(mesh, b)
}

/// Flat faces with an edge between each two.
fn sheet(corners: &[[Vec3; 3]]) -> Mesh {
    let mut points = vec![];
    let mut normals = vec![];
    let mut uvs = vec![];
    for c in corners {
        let n = (c[1] - c[0]).cross(c[2] - c[0]).normalize_or(Vec3::Y);
        for p in c {
            points.push(*p);
            normals.push(n);
            uvs.push(Vec2::new(p.x + p.z, p.y));
        }
    }
    let count = points.len() as u32;
    Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32((0..count).collect()))
}

/// Strokes that lie on something flat, such as tiles or planks.
fn planks(flow: Flow, cover: usize, edge: usize, length: f32, width: f32) -> Bristles {
    Bristles { flow, cover, edge, length, width, inset: Some(0.015) }
}

/// A pitched roof over the unit square, its ridge along x. Returns the two
/// slopes, and the two triangles below them that belong to the walls.
pub fn roof() -> [Mesh; 2] {
    let (w, d) = (0.5, 0.5);
    let [a, b] = [Vec3::new(-w, 1.0, 0.0), Vec3::new(w, 1.0, 0.0)];
    let [c, e] = [Vec3::new(-w, 0.0, d), Vec3::new(w, 0.0, d)];
    let [f, g] = [Vec3::new(-w, 0.0, -d), Vec3::new(w, 0.0, -d)];
    let slopes = sheet(&[[a, c, e], [a, e, b], [b, g, f], [b, f, a]]);
    let ends = sheet(&[[b, e, g], [a, f, c]]);
    [
        paint_over(slopes, planks(Flow::Down, 210, 50, 0.15, 0.1)),
        paint_over(ends, planks(Flow::Up, 44, 10, 0.2, 0.12)),
    ]
}

/// The same with four slopes.
pub fn hip() -> Mesh {
    let (w, d, r) = (0.5, 0.5, 0.18);
    let [a, b] = [Vec3::new(-r, 1.0, 0.0), Vec3::new(r, 1.0, 0.0)];
    let [c, e] = [Vec3::new(-w, 0.0, d), Vec3::new(w, 0.0, d)];
    let [f, g] = [Vec3::new(-w, 0.0, -d), Vec3::new(w, 0.0, -d)];
    let slopes = sheet(&[[a, c, e], [a, e, b], [b, g, f], [b, f, a], [b, e, g], [a, f, c]]);
    paint_over(slopes, planks(Flow::Down, 210, 50, 0.15, 0.1))
}

/// Something long and thin: a few strokes are enough.
pub fn stick() -> Mesh {
    let b = Bristles {
        flow: Flow::Slant,
        cover: 14,
        edge: 4,
        length: 0.3,
        width: 0.3,
        inset: Some(0.03),
    };
    paint_over(Cuboid::new(1.0, 1.0, 1.0).into(), b)
}

/// A flat triangle that points up, `half` to each side, painted on both faces.
pub fn pennant(half: f32) -> Mesh {
    let [a, b, c] = [(-half, -0.5), (half, -0.5), (0.0, 0.5)];
    let at = |(x, y): (f32, f32), z: f32| Vec3::new(x, y, z);
    let faces = [[at(a, 0.5), at(b, 0.5), at(c, 0.5)], [at(b, -0.5), at(a, -0.5), at(c, -0.5)]];
    paint_over(sheet(&faces), planks(Flow::Up, 26, 6, 0.22, 0.16))
}

/// A boat along x, open at the top: the planks, and the rail on top of them.
pub fn boat() -> [Mesh; 2] {
    const STEPS: usize = 8;
    let rib = |i: usize| {
        let x = i as f32 / STEPS as f32 - 0.5;
        let far = (2.0 * x).abs();
        let wide = 0.5 * (1.0 - far.powi(3)).max(0.02);
        let rise = 0.35 * far.powi(3);
        let side = |y: f32, z: f32| Vec3::new(x, y + rise * (1.0 - y), z * wide);
        [side(0.85 + 0.15 * far, -1.0), side(0.3, -0.75), side(0.0, 0.0), side(0.3, 0.75)]
            .into_iter()
            .chain([side(0.85 + 0.15 * far, 1.0)])
            .collect::<Vec<_>>()
    };
    let (mut planks_, mut rail) = (vec![], vec![]);
    for i in 0..STEPS {
        let (a, b) = (rib(i), rib(i + 1));
        for k in 0..4 {
            let quad = [[a[k], b[k], b[k + 1]], [a[k], b[k + 1], a[k + 1]]];
            for [p, q, r] in quad {
                // Seen from outside and from inside.
                planks_.extend([[p, q, r], [p, r, q]]);
            }
        }
        for k in [0, 4] {
            let inner = |p: Vec3| Vec3::new(p.x * 0.94, p.y, p.z * 0.8);
            let up = Vec3::Y * 0.06;
            let (p, q) = (a[k] + up, b[k] + up);
            let (r, t) = (inner(a[k]) + up, inner(b[k]) + up);
            let drop = Vec3::Y * 0.16;
            for [u, v, w] in [[p, q, t], [p, t, r], [p - drop, q - drop, q], [p - drop, q, p]] {
                rail.extend([[u, v, w], [u, w, v]]);
            }
        }
    }
    [
        paint_over(sheet(&planks_), planks(Flow::Slant, 90, 20, 0.2, 0.12)),
        paint_over(sheet(&rail), planks(Flow::Slant, 50, 10, 0.12, 0.05)),
    ]
}

/// The crowns of the four kinds of trees, one metre in size: round, fir, bare, palm.
pub fn crowns() -> [Mesh; 4] {
    let ball = |at: [f32; 3], size: [f32; 3], turn: Quat| {
        let t = Transform::from_translation(at.into()).with_rotation(turn);
        Sphere::new(1.0).mesh().uv(12, 8).transformed_by(t.with_scale(size.into()))
    };
    let all = |parts: Vec<Mesh>| {
        let join = |mut all: Mesh, next: Mesh| {
            all.merge(&next).expect("all parts are alike");
            all
        };
        parts.into_iter().reduce(join).expect("a tree has parts")
    };
    let leaves = |cover: usize, length: f32, width: f32, inset: f32| Bristles {
        flow: Flow::Down,
        cover,
        edge: cover / 4,
        length,
        width,
        inset: Some(inset),
    };
    let none = Quat::IDENTITY;
    let round = all(vec![
        ball([0.0, 2.3, 0.0], [1.05; 3], none),
        ball([0.7, 1.9, 0.2], [0.7; 3], none),
        ball([-0.65, 2.0, -0.1], [0.75; 3], none),
    ]);
    let tiers = [(1.0, 0.95, 1.3), (1.75, 0.75, 1.2), (2.45, 0.5, 1.1)];
    let fir = all(tiers
        .map(|(y, r, h)| {
            Cone::new(r, h).mesh().resolution(12).build().translated_by(Vec3::Y * (y + 0.1))
        })
        .into());
    let bare = (0..7).map(|i| {
        let (a, up) = (i as f32 * 2.4, 1.3 + 0.16 * i as f32);
        let lean = Quat::from_rotation_y(a) * Quat::from_rotation_z(-0.85 + 0.07 * i as f32);
        let long = 0.95 - 0.08 * i as f32;
        ball((Vec3::Y * up + lean * Vec3::Y * long * 0.8).into(), [0.07, long, 0.07], lean)
    });
    let palm = (0..8).map(|i| {
        let turn = Quat::from_rotation_y(i as f32 * TAU / 8.0 + 0.2);
        let lean = turn * Quat::from_rotation_z(-0.35 - 0.2 * (i % 2) as f32);
        ball((Vec3::Y * 2.5 + lean * Vec3::X * 0.75).into(), [0.85, 0.06, 0.24], lean)
    });
    [
        paint_over(round, leaves(230, 0.42, 0.24, 0.13)),
        paint_over(fir, leaves(150, 0.36, 0.2, 0.06)),
        paint_over(all(bare.collect()), leaves(90, 0.3, 0.1, 0.01)),
        paint_over(all(palm.collect()), leaves(130, 0.34, 0.12, 0.01)),
    ]
    .map(|m| grows(m, LEAF))
}

/// A bush, one metre wide: a few low heaps of leaves that reach the ground.
pub fn bush() -> Mesh {
    let heaps = [
        ([0.0, 0.34, 0.0], 0.42),
        ([0.34, 0.24, 0.1], 0.3),
        ([-0.32, 0.26, 0.06], 0.32),
        ([0.05, 0.22, -0.28], 0.3),
    ];
    let heaps = heaps
        .map(|(at, r): ([f32; 3], f32)| Sphere::new(r).mesh().uv(12, 8).translated_by(at.into()));
    let all = heaps.into_iter().reduce(|mut all, next| {
        all.merge(&next).expect("all heaps are alike");
        all
    });
    let b = Bristles {
        flow: Flow::Down,
        cover: 120,
        edge: 34,
        length: 0.17,
        width: 0.1,
        inset: Some(0.05),
    };
    grows(paint_over(all.expect("a bush has heaps"), b), LEAF)
}

/// Many tufts at once, each at its own place.
pub fn tufts(places: &[Vec3]) -> Option<Mesh> {
    let one = tuft();
    places.iter().map(|p| one.clone().translated_by(*p)).reduce(|mut all, next| {
        all.merge(&next).expect("all tufts are alike");
        all
    })
}
