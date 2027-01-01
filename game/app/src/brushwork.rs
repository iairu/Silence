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
    Mesh::new(mesh.primitive_topology(), mesh.asset_usage)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, dabs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, runs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, cards)
        .with_inserted_indices(Indices::U32(faces))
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
    paint_over(Sphere::new(1.0).mesh().uv(14, 9), b)
}

/// A rock: few broad strokes, like the planes of a stone.
pub fn stone() -> Mesh {
    let b = Bristles {
        flow: Flow::Slant,
        cover: 64,
        edge: 22,
        length: 0.62,
        width: 0.5,
        inset: Some(0.16),
    };
    paint_over(Sphere::new(1.0).mesh().uv(14, 9), b)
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
    // Lean each blade away from the middle, and turn them all to the sun.
    let leans: Vec<f32> =
        floats3(&fan, Mesh::ATTRIBUTE_POSITION).iter().map(|p| p.x * 2.2).collect();
    let runs: Vec<Vec4> =
        leans.iter().map(|x| Vec3::new(*x, 1.0, 0.0).normalize().extend(1.0)).collect();
    let lit = vec![Vec3::new(-0.3, 0.7, 0.65); leans.len()];
    fan.insert_attribute(Mesh::ATTRIBUTE_TANGENT, runs);
    fan.insert_attribute(Mesh::ATTRIBUTE_NORMAL, lit);
    fan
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

/// A pitched roof over the unit square, its ridge along x. Returns the two
/// slopes, and the two triangles below them that belong to the walls.
pub fn roof() -> [Mesh; 2] {
    let (w, d) = (0.5, 0.5);
    let sheet = |corners: &[[Vec3; 3]]| {
        let mut points = vec![];
        let mut normals = vec![];
        let mut uvs = vec![];
        for c in corners {
            let n = (c[1] - c[0]).cross(c[2] - c[0]).normalize();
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
    };
    let [a, b] = [Vec3::new(-w, 1.0, 0.0), Vec3::new(w, 1.0, 0.0)];
    let [c, e] = [Vec3::new(-w, 0.0, d), Vec3::new(w, 0.0, d)];
    let [f, g] = [Vec3::new(-w, 0.0, -d), Vec3::new(w, 0.0, -d)];
    let slopes = sheet(&[[a, c, e], [a, e, b], [b, g, f], [b, f, a]]);
    let ends = sheet(&[[b, e, g], [a, f, c]]);
    let tiles = Bristles {
        flow: Flow::Down,
        cover: 210,
        edge: 50,
        length: 0.15,
        width: 0.1,
        inset: Some(0.02),
    };
    let plaster = Bristles {
        flow: Flow::Up,
        cover: 44,
        edge: 10,
        length: 0.2,
        width: 0.12,
        inset: Some(0.01),
    };
    [paint_over(slopes, tiles), paint_over(ends, plaster)]
}

/// Many tufts at once, each at its own place.
pub fn tufts(places: &[Vec2]) -> Option<Mesh> {
    let one = tuft();
    places.iter().map(|p| one.clone().translated_by(Vec3::new(p.x, 0.0, p.y))).reduce(
        |mut all, next| {
            all.merge(&next).expect("all tufts are alike");
            all
        },
    )
}
