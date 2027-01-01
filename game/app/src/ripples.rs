//! Rings on the water around whatever stands in it.

use crate::look::{Look, smooth};
use crate::look::{Plain, Put};
use bevy::asset::RenderAssetUsages;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use rpg_core::math::Rng;
use std::f32::consts::TAU;

pub struct RipplesPlugin;

impl Plugin for RipplesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, (paint, wake).chain()).add_systems(Update, spread);
    }
}

/// How many rings there are at once, each a little further out than the one before.
const RINGS: usize = 3;

/// All rings of one age share their paint, so they fade together.
#[derive(Resource)]
pub struct Ripples {
    sheet: Handle<Mesh>,
    paints: [Handle<Plain>; RINGS],
}

/// The rings around whoever wades.
#[derive(Component)]
pub struct Wake;

/// Which age, how wide the thing is, and how far around the strokes are turned.
#[derive(Component)]
struct Ring(usize, f32, f32);

impl Ripples {
    /// Rings around something `wide` metres across, `up` above where it stands.
    pub fn around(&self, p: &mut ChildSpawnerCommands, at: Vec3, wide: f32) {
        for i in 0..RINGS {
            p.spawn((
                Ring(i, wide, at.x * 1.7 + at.z + i as f32 * 2.1),
                Mesh3d(self.sheet.clone()),
                MeshMaterial3d(self.paints[i].clone()),
                Transform::from_translation(at + Vec3::Y * 0.012 * i as f32),
                NotShadowCaster,
                NotShadowReceiver,
            ));
        }
    }
}

fn paint(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut plain: ResMut<Assets<Plain>>,
) {
    let sheet = images.add(ring());
    let mut paint = || {
        plain.put(StandardMaterial {
            base_color_texture: Some(sheet.clone()),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            ..default()
        })
    };
    commands.insert_resource(Ripples {
        paints: [paint(), paint(), paint()],
        sheet: meshes.add(Plane3d::new(Vec3::Y, Vec2::ONE)),
    });
}

fn wake(mut commands: Commands, ripples: Res<Ripples>) {
    commands
        .spawn((Wake, Transform::default(), Visibility::Hidden))
        .with_children(|p| ripples.around(p, Vec3::ZERO, 0.42));
}

/// One ring of a few long strokes that do not quite meet.
fn ring() -> Image {
    const WIDE: usize = 192;
    let mut rng = Rng::new(0x0A7E);
    let strokes: Vec<(f32, f32, f32, f32)> = (0..7)
        .map(|i| {
            let from = (i as f32 + 0.5 * rng.unit()) * TAU / 7.0;
            (from, 0.55 + 0.5 * rng.unit(), 0.80 + 0.08 * rng.unit(), 0.018 + 0.016 * rng.unit())
        })
        .collect();
    let mut data = Vec::with_capacity(WIDE * WIDE * 4);
    for y in 0..WIDE {
        for x in 0..WIDE {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / WIDE as f32 * 2.0 - 1.0;
            let (r, a) = (p.length(), p.y.atan2(p.x));
            let ink = strokes.iter().fold(0.0f32, |all, &(from, long, at, half)| {
                let along = (a - from).rem_euclid(TAU) / long;
                if along > 1.0 {
                    return all;
                }
                // Thick where the brush comes down, thin where it leaves.
                let half = half * (1.0 - 0.75 * along) * (along * 12.0).min(1.0);
                let off = (r - at - 0.02 * (along * 3.0).sin()).abs();
                all.max(1.0 - smooth(((off - half) / 0.014).clamp(0.0, 1.0)))
            });
            data.extend([236, 246, 250, (ink * 255.0) as u8]);
        }
    }
    let size = Extent3d { width: WIDE as u32, height: WIDE as u32, depth_or_array_layers: 1 };
    let format = TextureFormat::Rgba8UnormSrgb;
    Image::new(size, TextureDimension::D2, data, format, RenderAssetUsages::RENDER_WORLD)
}

fn spread(
    time: Res<Time>,
    look: Res<Look>,
    ripples: Res<Ripples>,
    mut plain: ResMut<Assets<Plain>>,
    mut rings: Query<(&Ring, &mut Transform)>,
) {
    // Water never stands still, not even with calm motion. Then it is only slower.
    let t = time.elapsed_secs() * if look.calm { 0.12 } else { 0.22 };
    let age = |i: usize| (t + i as f32 / RINGS as f32).fract();
    for (i, paint) in ripples.paints.iter().enumerate() {
        if let Some(mut m) = plain.get_mut(paint) {
            let a = age(i);
            let seen = (a * 6.0).min(1.0) * (1.0 - a) * (1.0 - look.flat);
            m.base.base_color = Color::srgba(1.0, 1.0, 1.0, 0.75 * seen);
        }
    }
    for (Ring(i, wide, turn), mut at) in &mut rings {
        let size = wide * (0.9 + 1.9 * age(*i));
        at.scale = Vec3::new(size, 1.0, size * 0.92);
        at.rotation = Quat::from_rotation_y(*turn);
    }
}
