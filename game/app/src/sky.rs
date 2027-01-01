//! What is always above the player: the sun, and birds far away.

use crate::Game;
use crate::filter::Glare;
use crate::look::{Look, smooth};
use crate::look::{Plain, Put};
use crate::stage::ground;
use bevy::asset::RenderAssetUsages;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use rpg_core::math::Rng;
use std::f32::consts::TAU;

pub struct SkyPlugin;

impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, hang).add_systems(Update, (shine, fly));
    }
}

/// The picture of the sun, and the one of the moon.
#[derive(Component)]
struct Sun([Handle<Plain>; 2]);

/// A bird, numbered. The first ones circle far away and show in 3D; the others
/// cross high over the player's head in 2.5D.
#[derive(Component)]
struct Bird(usize);
const CIRCLING: usize = 11;
const CROSSING: usize = 4;

/// The light comes from this side. The sun hangs low enough to be found.
const WEST: Vec3 = Vec3::new(-0.765, 0.3, 0.57);

fn hang(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut plain: ResMut<Assets<Plain>>,
) {
    let [sun, moon] = [false, true].map(|night| {
        plain.put(StandardMaterial {
            base_color_texture: Some(images.add(painted_sun(night))),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            ..default()
        })
    });
    commands.spawn((
        Sun([sun.clone(), moon]),
        Mesh3d(meshes.add(Rectangle::new(1.0, 1.0))),
        MeshMaterial3d(sun),
        NotShadowCaster,
        NotShadowReceiver,
        Visibility::Hidden,
    ));
    let bird = meshes.add(wings());
    let dark = plain.put(StandardMaterial {
        base_color: Color::srgb(0.16, 0.13, 0.22),
        unlit: true,
        cull_mode: None,
        ..default()
    });
    for i in 0..CIRCLING + CROSSING {
        let it = (Bird(i), Mesh3d(bird.clone()), MeshMaterial3d(dark.clone()));
        commands.spawn((it, NotShadowReceiver, Visibility::Hidden));
    }
}

/// A disc of paint with a ragged edge, short strokes around it, and a soft glow. The moon is
/// smaller, pale and without strokes around it.
fn painted_sun(night: bool) -> Image {
    const WIDE: usize = 256;
    let mut rng = Rng::new(0x50_1A);
    let wobble: Vec<f32> = (0..7).map(|_| rng.unit() * TAU).collect();
    let rays: Vec<(f32, f32, f32)> = (0..22)
        .map(|i| {
            let a = (i as f32 + 0.6 * rng.unit()) * TAU / 22.0;
            (a, 0.52 + 0.06 * rng.unit(), 0.66 + 0.16 * rng.unit())
        })
        .collect();
    let mut data = Vec::with_capacity(WIDE * WIDE * 4);
    for y in 0..WIDE {
        for x in 0..WIDE {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / WIDE as f32 * 2.0 - 1.0;
            let (r, a) = (p.length(), p.y.atan2(p.x));
            let rough: f32 =
                wobble.iter().enumerate().map(|(k, w)| (a * (3 + 2 * k) as f32 + w).sin()).sum();
            // Strokes across the disc, all leaning one way.
            let grain = ((p.x * 0.5 + p.y) * 38.0 + (p.x * 9.0).sin() * 1.4).sin() * 0.5 + 0.5;
            let disc = 1.0
                - smooth(
                    ((r - if night { 0.27 } else { 0.42 } - 0.006 * rough) / 0.02).clamp(0.0, 1.0),
                );
            let ray = rays.iter().fold(0.0f32, |all, (at, from, to)| {
                let off = (a - at + TAU * 1.5).rem_euclid(TAU) - TAU / 2.0;
                let along = ((r - from) / (to - from)).clamp(0.0, 1.0);
                let inside = (r > *from && r < *to) as u32 as f32;
                let half = 0.035 * (1.0 - along * 0.7);
                all.max(inside * (1.0 - smooth(((off.abs() * r - half) / 0.012).clamp(0.0, 1.0))))
            });
            let glow = (1.0 - r).clamp(0.0, 1.0).powi(2) * 0.55;
            let solid = disc.max(if night { 0.0 } else { ray * 0.85 });
            let (pale, gold) = if night {
                (Vec3::new(0.93, 0.96, 1.0), Vec3::new(0.66, 0.76, 0.94))
            } else {
                (Vec3::new(1.0, 0.93, 0.62), Vec3::new(1.0, 0.80, 0.34))
            };
            let colour = gold.lerp(pale, (0.35 + 0.5 * grain) * disc + 0.3 * (1.0 - solid));
            data.extend(colour.to_array().map(|c| (c * 255.0) as u8));
            data.push((solid.max(glow) * 255.0) as u8);
        }
    }
    let size = Extent3d { width: WIDE as u32, height: WIDE as u32, depth_or_array_layers: 1 };
    let format = TextureFormat::Rgba8UnormSrgb;
    Image::new(size, TextureDimension::D2, data, format, RenderAssetUsages::RENDER_WORLD)
}

/// Two bent wings and a sliver of a body, cut out of one dark sheet. It flies along -z.
fn wings() -> Mesh {
    let side = |s: f32| {
        let p = |x: f32, y: f32, z: f32| [x * s, y, z];
        let (root, back) = (p(0.0, 0.0, -0.16), p(0.0, 0.0, 0.12));
        let (bend, under) = (p(0.5, 0.34, -0.2), p(0.5, 0.3, 0.04));
        let tip = p(1.15, 0.16, 0.14);
        [root, back, under, root, under, bend, bend, under, tip]
    };
    let body = [[0.0, 0.02, -0.34], [-0.07, 0.0, 0.0], [0.07, 0.0, 0.0]];
    let tail = [[-0.1, 0.0, 0.42], [0.1, 0.0, 0.42], [0.0, 0.0, -0.1]];
    let points: Vec<[f32; 3]> =
        side(1.0).into_iter().chain(side(-1.0)).chain(body).chain(tail).collect();
    let count = points.len();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; count])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; count])
}

fn show(seen: &mut Mut<Visibility>, yes: bool) {
    seen.set_if_neq(if yes { Visibility::Inherited } else { Visibility::Hidden });
}

/// As far away as the sun is, it goes wherever the player goes.
fn shine(
    game: Res<Game>,
    look: Res<Look>,
    eye: Single<(&Transform, &Camera, &Projection), (With<Camera3d>, Without<Sun>)>,
    sun: Single<(&Sun, &mut MeshMaterial3d<Plain>, &mut Transform, &mut Visibility)>,
    mut glare: ResMut<Glare>,
) {
    let (eye, camera, lens) = *eye;
    let (Sun(pictures), mut picture, mut at, mut seen) = sun.into_inner();
    let night = game.rules.is_night();
    let wanted = &pictures[night as usize];
    if picture.0 != *wanted {
        picture.0 = wanted.clone();
    }
    show(&mut seen, look.deep > 0.01 && look.flat < 0.5);
    let to = WEST.normalize();
    *at = Transform::from_translation(eye.translation + to * 140.0)
        .looking_to(to, Vec3::Y)
        .with_scale(Vec3::splat(44.0));
    // Its shafts fall across the picture while it is ahead, or a little beside it.
    let own = eye.rotation.inverse() * to;
    let shape = camera.logical_viewport_size().map_or(1.6, |s| s.x / s.y.max(1.0));
    let on = look.glow && !look.contrast && look.deep > 0.5 && look.flat < 0.1 && look.ease < 1.0;
    glare.0 = match lens {
        Projection::Perspective(p) if on && own.z < -0.2 => {
            let half = (p.fov * 0.5).tan();
            let at = Vec2::new(own.x / (half * shape), own.y / half) / -own.z;
            let strength = if night { 0.15 } else { 0.6 }
                * smooth(((1.9 - at.abs().max_element()) / 0.9).clamp(0.0, 1.0));
            Vec4::new(at.x * 0.5 + 0.5, 0.5 - at.y * 0.5, strength, shape)
        }
        _ => Vec4::ZERO,
    };
}

fn fly(
    time: Res<Time>,
    look: Res<Look>,
    game: Res<Game>,
    mut birds: Query<(&Bird, &mut Transform, &mut Visibility)>,
) {
    let t = time.elapsed_secs();
    let here = ground(game.rules.body.at);
    let deep = look.deep > 0.5;
    for (Bird(i), mut at, mut seen) in &mut birds {
        let n = *i as f32;
        let circles = *i < CIRCLING;
        show(&mut seen, look.flat < 0.3 && circles == deep && (circles || !look.calm));
        // A few beats, then a glide. Nobody beats in time with the others.
        let beat = if (t * 0.35 + n * 0.37).fract() < 0.6 && !look.calm {
            (t * (8.0 + n % 3.0) + n * 1.9).sin()
        } else {
            0.55
        };
        let (spot, ahead, size) = if circles {
            // Two loose flocks, one wider and higher than the other.
            let flock = (*i % 2) as f32;
            let speed = if look.calm { 0.0 } else { 0.045 + 0.015 * flock };
            let a = t * speed + flock * 2.6 + n * 0.085 + 0.05 * (t * 0.3 + n).sin();
            let far = 62.0 + 26.0 * flock + 4.0 * (n * 1.7).sin();
            let up = 15.0 + 9.0 * flock + 2.5 * (n * 2.3 + t * 0.2).sin();
            let spot = here + Vec3::new(a.cos() * far, up, a.sin() * far);
            (spot, Vec3::new(-a.sin(), 0.0, a.cos()), 1.5)
        } else {
            // They keep crossing a wide field, so they pass overhead only now and then.
            let way = Vec3::new(4.2, 0.0, -1.5);
            let k = n - CIRCLING as f32;
            let side = Vec3::new(-1.1 * k, 0.0, if k % 2.0 < 1.0 { 0.8 } else { -0.7 } * k);
            let gone = way * t + side - here;
            let wrap = |v: f32, wide: f32| (v + wide).rem_euclid(2.0 * wide) - wide;
            let (x, z) = (wrap(gone.x, 34.0), wrap(gone.z, 26.0));
            // Somebody has walked through the grass, and up they go.
            let up = game.rules.hunter.as_ref().filter(|h| h.seen < 5.0 && h.over.is_none());
            match (up, game.rules.foes.first()) {
                (Some(h), Some(f)) => {
                    let way = Vec3::new((n * 2.4).cos(), 0.9, (n * 2.4).sin());
                    (ground(f.at) + way * (0.5 + 3.4 * h.seen + 0.4 * k), way.normalize(), 0.42)
                }
                _ => (here + Vec3::new(x, 7.0 + 0.3 * k, z), way.normalize(), 0.42),
            }
        };
        *at = Transform::from_translation(spot).looking_to(ahead, Vec3::Y).with_scale(Vec3::new(
            size,
            size * beat,
            size,
        ));
    }
}
