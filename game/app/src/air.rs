//! Motes that drift in the sunlight around the player.

use crate::Game;
use crate::look::Look;
use crate::look::{Plain, Put};
use crate::stage::ground;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use rpg_core::math::Rng;

/// Where it starts, and how it drifts.
#[derive(Component)]
struct Mote {
    from: Vec3,
    pace: f32,
}

const MOTES: usize = 36;
/// They stay within this far of the player, and come back in on the other side.
const ROOM: Vec3 = Vec3::new(9.0, 2.6, 9.0);

fn scatter(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut plain: ResMut<Assets<Plain>>,
) {
    let sheet = meshes.add(Rectangle::new(1.0, 1.0));
    let paint = plain.put(StandardMaterial {
        base_color: Color::srgba(1.0, 0.86, 0.52, 0.5),
        base_color_texture: Some(images.add(crate::flame::tongue())),
        unlit: true,
        alpha_mode: AlphaMode::Add,
        cull_mode: None,
        ..default()
    });
    let mut rng = Rng::new(0xA1A);
    for _ in 0..MOTES {
        let mut side = |wide: f32| (rng.unit() * 2.0 - 1.0) * wide;
        let from = Vec3::new(side(ROOM.x), side(ROOM.y), side(ROOM.z));
        commands.spawn((
            Mote { from, pace: 0.6 + 0.4 * side(1.0) },
            (Mesh3d(sheet.clone()), MeshMaterial3d(paint.clone())),
            (NotShadowCaster, NotShadowReceiver, Visibility::Hidden),
        ));
    }
}

fn drift(
    time: Res<Time>,
    look: Res<Look>,
    game: Res<Game>,
    eye: Single<&Transform, (With<Camera3d>, Without<Mote>)>,
    mut motes: Query<(&Mote, &mut Transform, &mut Visibility)>,
) {
    let on = look.glow && !look.calm && !look.contrast && look.flat < 0.3 && look.ease < 1.0;
    let here = ground(game.rules.body.at) + Vec3::Y * (ROOM.y + 0.2);
    let t = time.elapsed_secs();
    for (mote, mut at, mut seen) in &mut motes {
        seen.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
        if !on {
            continue;
        }
        let (p, s) = (mote.from, mote.pace);
        let sway = Vec3::new((t * 0.5 * s + p.z).sin(), (t * 0.8 * s + p.x).sin() * 0.6, 0.0);
        let gone = p + Vec3::new(0.35, 0.12, -0.15) * t * s + sway * 0.5 - here;
        let wrapped = (gone + ROOM).rem_euclid(ROOM * 2.0) - ROOM;
        // It fades in and out at the rim of the room, and glints now and then.
        let rim = (wrapped.abs() / ROOM).max_element();
        let glint = 0.55 + 0.45 * (t * 1.7 * s + p.y * 9.0).sin();
        let size = 0.085 * glint * ((1.0 - rim) * 5.0).clamp(0.0, 1.0);
        *at = Transform {
            translation: here + wrapped,
            rotation: eye.rotation,
            scale: Vec3::splat(size),
        };
    }
}

pub struct AirPlugin;

impl Plugin for AirPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, scatter).add_systems(Update, drift);
    }
}
