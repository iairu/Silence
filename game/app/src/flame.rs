//! Fire that behaves like fire, on torches and in campfires.
//!
//! A flame is a stream of small glowing puffs. Each is born at the wick, drags along a
//! little of the motion of the hand, is carried up by its own heat, slowed by the air
//! and pushed by the wind, and cools from white over orange to red and then to smoke.
//! So a flame leans back when one runs and settles when one stops.

use crate::look::Look;
use bevy::asset::RenderAssetUsages;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use rpg_core::math::Rng;

pub struct FlamePlugin;

impl Plugin for FlamePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Dice(Rng::new(0xF1A)))
            .add_systems(Startup, prepare)
            .add_systems(PostUpdate, burn.after(bevy::transform::TransformSystems::Propagate));
    }
}

#[derive(Resource)]
struct Dice(Rng);

/// Something burns here. Goes onto the entity whose place is the wick.
#[derive(Component)]
pub struct Burns {
    /// Of the flame, in metres from side to side.
    pub size: f32,
    pub was: Option<Vec3>,
}

impl Burns {
    pub fn new(size: f32) -> Burns {
        Burns { size, was: None }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Stuff {
    Fire,
    Spark,
    Smoke,
}

#[derive(Component)]
struct Puff {
    of: Entity,
    stuff: Stuff,
    age: f32,
    life: f32,
    speed: Vec3,
    /// Its own number, which decides how it sways.
    turn: f32,
}

#[derive(Resource)]
struct Hearth {
    sheet: Handle<Mesh>,
    /// From the hottest to the coolest.
    fire: Vec<Handle<StandardMaterial>>,
    smoke: Vec<Handle<StandardMaterial>>,
}

const HEATS: usize = 8;
/// How many puffs each fire has: flame, sparks and smoke.
const FIRE: usize = 30;
const SPARKS: usize = 5;
const SMOKE: usize = 7;

/// A tongue of flame: round below, drawn out above, soft all around.
pub fn tongue() -> Image {
    const N: usize = 48;
    let data = (0..N * N)
        .flat_map(|i| {
            let p = Vec2::new((i % N) as f32 + 0.5, (i / N) as f32 + 0.5) / N as f32 * 2.0 - 1.0;
            let up = -p.y;
            let narrow = 1.0 - 0.45 * (up * 0.5 + 0.5);
            let off = Vec2::new(p.x / narrow, p.y).length();
            let v = (1.0 - off).clamp(0.0, 1.0);
            let v = (v * v * (3.0 - 2.0 * v) * 255.0) as u8;
            [255, 255, 255, v]
        })
        .collect();
    Image::new(
        Extent3d { width: N as u32, height: N as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    )
}

fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut paints: ResMut<Assets<StandardMaterial>>,
) {
    let picture = images.add(tongue());
    let mut soft = |colour: [f32; 4], mode| {
        let [r, g, b, a] = colour;
        paints.add(StandardMaterial {
            base_color: Color::srgba(r, g, b, a),
            base_color_texture: Some(picture.clone()),
            unlit: true,
            alpha_mode: mode,
            cull_mode: None,
            fog_enabled: false,
            ..default()
        })
    };
    const COLOURS: [[f32; 4]; HEATS] = [
        [1.0, 0.95, 0.70, 0.55],
        [1.0, 0.86, 0.45, 0.60],
        [1.0, 0.72, 0.26, 0.60],
        [1.0, 0.56, 0.14, 0.58],
        [0.98, 0.40, 0.08, 0.52],
        [0.86, 0.25, 0.06, 0.42],
        [0.62, 0.13, 0.06, 0.28],
        [0.35, 0.06, 0.06, 0.12],
    ];
    let fire = COLOURS.into_iter().map(|c| soft(c, AlphaMode::Add)).collect();
    let smoke = (0..HEATS)
        .map(|i| {
            let t = i as f32 / (HEATS - 1) as f32;
            soft([0.22, 0.19, 0.22, 0.20 * (1.0 - t) * (t * 6.0).min(1.0)], AlphaMode::Blend)
        })
        .collect();
    commands.insert_resource(Hearth { sheet: meshes.add(Rectangle::new(1.0, 1.0)), fire, smoke });
}

fn burn(
    mut commands: Commands,
    time: Res<Time>,
    look: Res<Look>,
    hearth: Res<Hearth>,
    mut dice: ResMut<Dice>,
    camera: Single<&GlobalTransform, With<Camera3d>>,
    mut wicks: Query<(Entity, &GlobalTransform, &mut Burns, Has<Children>)>,
    mut puffs: Query<
        (
            Entity,
            &mut Puff,
            &mut Transform,
            &mut GlobalTransform,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        (Without<Camera3d>, Without<Burns>),
    >,
    mut lights: Query<&mut PointLight>,
    children: Query<&Children>,
) {
    let (dt, t) = (time.delta_secs().min(0.05), time.elapsed_secs());
    let mut roll = || dice.0.unit();
    for (wick, place, mut b, lit) in &mut wicks {
        let here = place.translation();
        if b.was.is_none() {
            b.was = Some(here);
            for i in 0..FIRE + SPARKS + SMOKE {
                let stuff = match i {
                    _ if i < FIRE => Stuff::Fire,
                    _ if i < FIRE + SPARKS => Stuff::Spark,
                    _ => Stuff::Smoke,
                };
                // Born one after the other, so that the stream never breaks.
                let life = match stuff {
                    Stuff::Fire => 0.55,
                    Stuff::Spark => 1.5,
                    Stuff::Smoke => 2.2,
                };
                let age = life * roll();
                commands.spawn((
                    Puff {
                        of: wick,
                        stuff,
                        age: -age,
                        life,
                        speed: Vec3::ZERO,
                        turn: roll() * 50.0,
                    },
                    Mesh3d(hearth.sheet.clone()),
                    MeshMaterial3d(hearth.fire[HEATS - 1].clone()),
                    Transform::from_scale(Vec3::ZERO),
                    NotShadowCaster,
                    NotShadowReceiver,
                ));
            }
        }
        // The light of a flame is never quite still.
        let shake = if look.calm { 0.0 } else { 0.10 * (t * 11.0).sin() + 0.07 * (t * 27.3).sin() };
        if lit && let Ok(own) = children.get(wick) {
            for c in own {
                if let Ok(mut light) = lights.get_mut(*c) {
                    light.intensity = 260_000.0 * b.size * (1.0 + shake);
                }
            }
        }
    }
    let gust = if look.calm { 0.0 } else { (t * 0.9).sin() + 0.5 * (t * 1.7).sin() };
    let wind = Vec3::new(0.28 * gust, 0.0, 0.12 * gust);
    let eye = camera.rotation();
    for (e, mut p, mut at, mut seen, mut paint) in &mut puffs {
        let Ok((_, place, b, _)) = wicks.get(p.of) else {
            commands.entity(e).despawn();
            continue;
        };
        let (here, size) = (place.translation(), b.size);
        let was_young = p.age <= 0.0;
        p.age += dt;
        if p.age >= p.life || was_young && p.age > 0.0 {
            p.age = if p.age >= p.life { (p.age - p.life).min(dt) + 1e-4 } else { p.age };
            let hand = (here - b.was.unwrap_or(here)) / dt.max(0.004);
            let side = Vec3::new(roll() - 0.5, 0.25 * roll(), roll() - 0.5) * size;
            let up = match p.stuff {
                Stuff::Fire => 0.5 + 0.9 * roll(),
                Stuff::Spark => 1.6 + 1.6 * roll(),
                Stuff::Smoke => 0.9,
            };
            p.life = match p.stuff {
                Stuff::Fire => 0.30 + 0.38 * roll(),
                Stuff::Spark => 0.5 + 1.1 * roll(),
                Stuff::Smoke => 1.5 + 0.9 * roll(),
            } * (size / 0.3).sqrt();
            p.speed = hand.clamp_length_max(8.0) * 0.45
                + Vec3::new(side.x * 1.6, up, side.z * 1.6) * (size / 0.3).sqrt();
            at.translation = here + side * 0.55;
            if p.stuff == Stuff::Smoke {
                at.translation.y += size * 2.0;
            }
        }
        if p.age <= 0.0 {
            continue;
        }
        let k = (p.age / p.life).clamp(0.0, 1.0);
        let sway = Vec3::new((t * 9.0 + p.turn).sin(), 0.0, (t * 7.3 + p.turn * 1.7).cos());
        let (lift, drag, restless) = match p.stuff {
            Stuff::Fire => (7.5, 3.4, 2.2),
            // A spark flies on, and then it falls.
            Stuff::Spark => (1.8 - 5.0 * k, 0.9, 4.5),
            Stuff::Smoke => (1.9, 1.4, 0.7),
        };
        let pull = (wind - p.speed) * Vec3::new(drag, drag * 0.8, drag);
        p.speed += (pull + Vec3::Y * lift + sway * restless * (size / 0.3)) * dt;
        at.translation += p.speed * dt;
        let (wide, tall, heat) = match p.stuff {
            Stuff::Fire => {
                let w = size * (1.15 - 0.95 * k) * (k * 9.0).min(1.0);
                (w, w * (1.5 + 0.5 * k), k)
            }
            Stuff::Spark => (0.022, 0.022 + 0.012 * p.speed.length(), 0.25 + 0.5 * k),
            Stuff::Smoke => {
                let w = size * (0.8 + 2.4 * k);
                (w, w, k)
            }
        };
        at.scale = Vec3::new(wide, tall, 1.0);
        // Each puff faces the eye and points the way it flies.
        let flat = eye.inverse() * p.speed;
        let turn = (-flat.x).atan2(flat.y.max(0.15));
        at.rotation = eye * Quat::from_rotation_z(turn);
        *seen = GlobalTransform::from(*at);
        let step = ((heat * HEATS as f32) as usize).min(HEATS - 1);
        let kind = if p.stuff == Stuff::Smoke { &hearth.smoke } else { &hearth.fire };
        if paint.0 != kind[step] {
            paint.0 = kind[step].clone();
        }
    }
    for (_, place, mut b, _) in &mut wicks {
        b.was = Some(place.translation());
    }
}
