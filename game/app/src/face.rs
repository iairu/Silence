//! Faces. Each is painted once, as a small see-through picture that lies on the
//! front of a smooth head: eyes, brows, a mouth, and whatever the years have added.

use crate::dress::Person;
use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

const WIDE: usize = 160;
/// How much of the head the picture covers, in head sizes from the middle.
const REACH: f32 = 0.9;

/// A head, one unit in size: round on top, a little narrower at the jaw, and flatter in front.
fn shape(p: Vec3) -> Vec3 {
    let jaw = 1.0 - 0.16 * (-p.y).max(0.0).powf(1.4);
    Vec3::new(p.x * jaw * 0.97, p.y * 1.03, p.z * jaw * if p.z > 0.0 { 0.94 } else { 1.0 })
}

pub fn head() -> Mesh {
    bend(Sphere::new(1.0).mesh().uv(30, 20))
}

fn bend(mesh: Mesh) -> Mesh {
    let Some(points) = mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|p| p.as_float3()) else {
        return mesh;
    };
    let points: Vec<Vec3> = points.iter().map(|p| shape((*p).into())).collect();
    let normals: Vec<Vec3> = points.iter().map(|p| p.normalize()).collect();
    mesh.with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
}

/// The front of the same head, a hair's breadth above it.
pub fn front() -> Mesh {
    const STEPS: usize = 18;
    let at = |i: usize, j: usize| {
        let to = |k: usize| (k as f32 / STEPS as f32 * 2.0 - 1.0) * REACH;
        let flat = Vec2::new(to(i), to(j));
        // Corners would reach around the head, so the square is drawn in to a disc.
        let flat =
            flat * (1.0 - 0.5 * (flat / REACH).powf(2.0).yx()).max(Vec2::ZERO).map(f32::sqrt);
        Vec3::new(flat.x, flat.y, (1.0 - flat.length_squared()).max(0.0).sqrt())
    };
    let (mut points, mut uvs, mut faces) = (vec![], vec![], vec![]);
    for j in 0..=STEPS {
        for i in 0..=STEPS {
            let p = at(i, j);
            points.push(shape(p) * 1.008);
            uvs.push([p.x / REACH * 0.5 + 0.5, 0.5 - p.y / REACH * 0.5]);
            if i < STEPS && j < STEPS {
                let a = (j * (STEPS + 1) + i) as u32;
                let up = a + STEPS as u32 + 1;
                faces.extend([a, a + 1, up, a + 1, up + 1, up]);
            }
        }
    }
    let normals: Vec<Vec3> = points.iter().map(|p| p.normalize()).collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(bevy::mesh::Indices::U32(faces))
}

/// A see-through sheet of paint, measured in head sizes from the middle of the face.
struct Sheet(Vec<Vec4>);

impl Sheet {
    /// Lays paint wherever `off` is below zero. It is the distance to the edge of a shape.
    fn lay(&mut self, colour: Vec3, strength: f32, soft: f32, off: impl Fn(Vec2) -> f32) {
        for (i, under) in self.0.iter_mut().enumerate() {
            let p = Vec2::new((i % WIDE) as f32 + 0.5, (i / WIDE) as f32 + 0.5) / WIDE as f32;
            let p = (p * 2.0 - 1.0) * Vec2::new(REACH, -REACH);
            // No hand draws a perfect line.
            let shaky = p + 0.006 * Vec2::new((p.y * 31.0).sin(), (p.x * 27.0).cos());
            let a = (0.5 - off(shaky) / soft).clamp(0.0, 1.0) * strength;
            if a > 0.0 {
                let all = a + under.w * (1.0 - a);
                let mixed = (colour * a + under.truncate() * under.w * (1.0 - a)) / all;
                *under = mixed.extend(all);
            }
        }
    }
}

fn oval(mid: Vec2, size: Vec2) -> impl Fn(Vec2) -> f32 {
    move |p| (((p - mid) / size).length() - 1.0) * size.min_element()
}

/// A brush stroke through points, thick in the middle and thin at its ends.
fn stroke(points: Vec<Vec2>, thick: f32) -> impl Fn(Vec2) -> f32 {
    move |p| {
        let count = (points.len() - 1) as f32;
        let parts = points.windows(2).enumerate().map(|(i, ab)| {
            let run = ab[1] - ab[0];
            let t = ((p - ab[0]).dot(run) / run.length_squared()).clamp(0.0, 1.0);
            let along = (i as f32 + t) / count;
            let full = thick * (1.0 - (2.0 * along - 1.0).powi(2) * 0.65);
            p.distance(ab[0] + run * t) - full
        });
        parts.fold(f32::MAX, f32::min)
    }
}

/// A line that bows up in the middle by `bow`.
fn arc(from: Vec2, to: Vec2, bow: f32) -> Vec<Vec2> {
    (0..=8)
        .map(|i| {
            let t = i as f32 / 8.0;
            from.lerp(to, t) + Vec2::Y * bow * (1.0 - (2.0 * t - 1.0).powi(2))
        })
        .collect()
}

pub fn colour(hex: &str) -> Vec3 {
    let n = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0x5a4a3a);
    Vec3::new((n >> 16) as f32, (n >> 8 & 255) as f32, (n & 255) as f32) / 255.0
}

pub fn paint(d: &Person) -> Image {
    let mut s = Sheet(vec![Vec4::new(0.5, 0.3, 0.25, 0.0); WIDE * WIDE]);
    let ink = Vec3::new(0.13, 0.07, 0.14);
    let [dark, mid, light] = d.hair_colours().map(colour);
    let skin = d.skin_colours().map(colour);
    let (toon, old, child) = (d.toon > 0, d.old > 0, d.child > 0.0);
    let v = Vec2::new;
    let gaze = v(d.gaze[0], d.gaze[1]).clamp_length_max(1.0);

    // Warm cheeks, and a soft shadow under the brow and the lower lip.
    let warm = Vec3::new(0.86, 0.34, 0.28).lerp(skin[0], 0.35);
    for x in [-1.0, 1.0] {
        let strength = if toon || child { 0.42 } else { 0.22 };
        s.lay(warm, strength, 0.16, oval(v(0.45 * x, -0.2), v(0.13, 0.09)));
    }
    // Skin under a shaved or short beard is the colour of the hair.
    if d.beard == "short" || d.beard == "long" {
        // No hair grows on the lips.
        let lips = oval(v(0.0, -0.385), v(0.235, 0.12));
        let jaw = |p: Vec2| {
            let edge = -0.24 - 0.10 * (p.x * 2.4).cos() + (p.x.abs() - 0.35).max(0.0) * 1.1;
            // Towards the ears it thins out, well before the picture ends.
            let side = (p.length() - 0.75 - 0.03 * (p.y * 46.0).sin()) * 0.24;
            (p.y - edge).max(-lips(p)).max(side)
        };
        s.lay(mid.lerp(dark, 0.25), 0.92, 0.05, jaw);
        for i in 0..26 {
            let x = (i as f32 * 0.618).fract() * 1.3 - 0.65;
            let y = -0.36 - 0.34 * (i as f32 * 0.414).fract();
            let hair = arc(v(x, y), v(x * 0.92, y - 0.13), 0.0);
            if hair.iter().any(|p| lips(*p) < 0.02) {
                continue;
            }
            s.lay(if i % 2 == 0 { light } else { dark }, 0.5, 0.02, stroke(hair, 0.012));
        }
    }

    let (apart, high) = if toon { (0.25, 0.08) } else { (0.27, 0.03) };
    for x in [-1.0f32, 1.0] {
        let mid_eye = v(apart * x, high);
        if toon {
            // Tall and wide open, with a long pupil, as Ondrej draws them.
            let size = v(0.155, 0.215);
            s.lay(ink, 1.0, 0.018, oval(mid_eye, size + 0.022));
            s.lay(Vec3::new(1.0, 0.985, 0.95), 1.0, 0.018, oval(mid_eye, size));
            let look = mid_eye + gaze * v(0.055, 0.07);
            s.lay(ink, 1.0, 0.018, oval(look, v(0.062, 0.118)));
            s.lay(Vec3::ONE, 1.0, 0.015, oval(look + v(0.022, 0.055), v(0.02, 0.03)));
        } else {
            let size = v(0.15, if old { 0.085 } else { 0.115 });
            s.lay(Vec3::new(0.99, 0.97, 0.94), 1.0, 0.018, oval(mid_eye, size));
            let look = mid_eye + gaze * v(0.05, 0.025);
            let iris = colour(&d.eye);
            let inside = |r: f32| {
                let (round, lid) = (oval(look, v(r * 0.92, r)), oval(mid_eye, size));
                move |p: Vec2| round(p).max(lid(p))
            };
            s.lay(iris * 0.45, 1.0, 0.018, inside(0.096));
            s.lay(iris, 1.0, 0.03, inside(0.074));
            s.lay(ink, 1.0, 0.018, inside(0.04));
            s.lay(Vec3::ONE, 1.0, 0.014, oval(look + v(0.028, 0.035), v(0.02, 0.022)));
            // The upper lid carries the eye; the lower one is only hinted at.
            let (inner, outer) = (mid_eye - v(0.15 * x, 0.035), mid_eye + v(0.17 * x, 0.0));
            let lash = if d.male > 0.5 { 0.020 } else { 0.028 };
            s.lay(ink, 1.0, 0.018, stroke(arc(inner, outer, size.y + 0.045), lash));
            let low =
                arc(mid_eye + v(-0.07 * x, -size.y), mid_eye + v(0.12 * x, -size.y + 0.02), -0.012);
            s.lay(dark.lerp(ink, 0.5), 0.55, 0.02, stroke(low, 0.008));
            if d.male < 0.5 {
                let flick = vec![outer - v(0.02 * x, 0.0), outer + v(0.045 * x, 0.04)];
                s.lay(ink, 1.0, 0.018, stroke(flick, 0.014));
            }
        }
        // Brows say more than anything else: up is open, and down at the nose is stern.
        let mood = d.brow[(x > 0.0) as usize].clamp(-1.0, 1.0);
        let top = high + if toon { 0.325 } else { 0.215 } + 0.05 * mood.max(0.0);
        let (inner, outer) = (v(0.13 * x, top + 0.09 * mood.min(0.0)), v(0.41 * x, top - 0.02));
        let thick = if d.male > 0.5 { 0.030 } else { 0.019 };
        let brow = if old { mid } else { dark.lerp(mid, 0.35) };
        s.lay(brow, 1.0, 0.025, stroke(arc(inner, outer, 0.055), thick));
        if old {
            let crow = mid_eye + v(0.21 * x, -0.02);
            for y in [-0.05, 0.02] {
                let line = vec![crow + v(0.0, y * 0.4), crow + v(0.10 * x, y)];
                s.lay(skin[0], 0.55, 0.02, stroke(line, 0.009));
            }
            let fold = arc(v(0.17 * x, -0.20), v(0.27 * x, -0.42), 0.0);
            s.lay(skin[0], 0.45, 0.03, stroke(fold, 0.011));
        }
    }
    if old {
        for y in [0.50, 0.58] {
            s.lay(skin[0], 0.4, 0.025, stroke(arc(v(-0.24, y), v(0.24, y), 0.03), 0.010));
        }
    }

    // The nose is no more than a short shadow beside it and a touch of light.
    let nose = vec![v(0.035, -0.06), v(0.062, -0.155), v(0.012, -0.185)];
    s.lay(skin[0], 0.62, 0.025, stroke(nose, 0.014));
    s.lay(skin[1], 0.35, 0.05, oval(v(-0.012, -0.10), v(0.022, 0.06)));

    let lip = Vec3::new(0.48, 0.13, 0.16).lerp(skin[0], 0.25);
    let y = -0.37;
    let open = |s: &mut Sheet, size: Vec2, flat_top: bool| {
        let hole = move |p: Vec2| {
            let round = oval(v(0.0, y), size)(p);
            if flat_top { round.max(p.y - y - 0.01) } else { round }
        };
        s.lay(ink, 1.0, 0.02, move |p| hole(p) - 0.016);
        s.lay(Vec3::new(0.52, 0.12, 0.16), 1.0, 0.02, hole);
        if flat_top {
            let teeth = move |p: Vec2| hole(p).max(y - 0.035 - p.y);
            s.lay(Vec3::new(1.0, 0.98, 0.93), 1.0, 0.018, teeth);
        }
        s.lay(Vec3::new(0.9, 0.42, 0.4), 1.0, 0.03, move |p| {
            oval(v(0.0, y - size.y * 0.8), v(size.x * 0.5, size.y * 0.4))(p).max(hole(p))
        });
    };
    match d.mouth.as_str() {
        "grin" => open(&mut s, v(0.20, 0.15), true),
        "shout" => open(&mut s, v(0.13, 0.13), false),
        "oh" => open(&mut s, v(0.055, 0.07), false),
        "calm" | "none" => {
            s.lay(lip, 1.0, 0.02, stroke(arc(v(-0.11, y), v(0.11, y), -0.012), 0.018))
        }
        "worry" => {
            s.lay(lip, 1.0, 0.02, stroke(arc(v(-0.12, y - 0.02), v(0.12, y - 0.02), 0.05), 0.018))
        }
        "wobble" => {
            let wave =
                (0..=12).map(|i| v(-0.13 + i as f32 * 0.0217, y + 0.014 * (i as f32 * 1.5).sin()));
            s.lay(lip, 1.0, 0.02, stroke(wave.collect(), 0.017));
        }
        "smirk" => {
            let line = vec![v(-0.10, y - 0.01), v(0.0, y - 0.025), v(0.09, y), v(0.135, y + 0.04)];
            s.lay(lip, 1.0, 0.02, stroke(line, 0.018));
        }
        // Everybody else has a small smile.
        _ => {
            s.lay(lip, 1.0, 0.02, stroke(arc(v(-0.15, y + 0.03), v(0.15, y + 0.03), -0.075), 0.02));
            for x in [-1.0, 1.0] {
                let corner = vec![v(0.145 * x, y + 0.02), v(0.175 * x, y + 0.05)];
                s.lay(lip, 0.9, 0.02, stroke(corner, 0.012));
            }
        }
    }
    if d.beard == "moustache" || d.beard == "long" {
        for x in [-1.0, 1.0] {
            let half =
                vec![v(0.0, -0.215), v(0.12 * x, -0.22), v(0.22 * x, -0.26), v(0.30 * x, -0.235)];
            s.lay(dark, 1.0, 0.025, stroke(half.clone(), 0.046));
            s.lay(mid, 1.0, 0.03, stroke(half.iter().map(|p| *p + v(0.0, 0.008)).collect(), 0.031));
            s.lay(
                light,
                0.7,
                0.025,
                stroke(half.iter().map(|p| *p + v(0.0, 0.02)).collect(), 0.010),
            );
        }
    }
    if d.glasses > 0 {
        let rim = Vec3::new(0.30, 0.20, 0.14);
        for x in [-1.0, 1.0] {
            let glass = oval(v(apart * x, high - 0.01), v(0.205, if toon { 0.245 } else { 0.18 }));
            s.lay(rim, 1.0, 0.016, |p| glass(p).abs() - 0.017);
            s.lay(
                rim,
                1.0,
                0.016,
                stroke(vec![v(0.45 * x, high), v(0.80 * x, high + 0.06)], 0.016),
            );
        }
        s.lay(rim, 1.0, 0.016, stroke(arc(v(-0.06, high), v(0.06, high), 0.03), 0.017));
    }
    picture(s.0)
}

/// With smaller copies for when somebody is far away.
fn picture(mut level: Vec<Vec4>) -> Image {
    let (mut wide, mut data, mut levels) = (WIDE, vec![], 0);
    loop {
        data.extend(level.iter().flat_map(|c| {
            let c = c.clamp(Vec4::ZERO, Vec4::ONE) * 255.0;
            [c.x as u8, c.y as u8, c.z as u8, c.w as u8]
        }));
        levels += 1;
        if wide < 4 {
            break;
        }
        let half = wide / 2;
        level = (0..half * half)
            .map(|i| {
                let (x, y) = (i % half * 2, i / half * 2);
                let all = [0, 1, wide, wide + 1].map(|k| level[y * wide + x + k]);
                let cover: f32 = all.iter().map(|c| c.w).sum();
                // Clear dots have no colour of their own to give.
                let colour = all.iter().fold(Vec3::ZERO, |sum, c| sum + c.truncate() * c.w);
                let plain = all.iter().fold(Vec3::ZERO, |sum, c| sum + c.truncate()) / 4.0;
                let mixed = if cover > 0.001 { colour / cover } else { plain };
                mixed.extend(cover / 4.0)
            })
            .collect();
        wide = half;
    }
    let size = Extent3d { width: WIDE as u32, height: WIDE as u32, depth_or_array_layers: 1 };
    let format = TextureFormat::Rgba8UnormSrgb;
    let mut image =
        Image::new_uninit(size, TextureDimension::D2, format, RenderAssetUsages::RENDER_WORLD);
    image.texture_descriptor.mip_level_count = levels;
    image.data = Some(data);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}
