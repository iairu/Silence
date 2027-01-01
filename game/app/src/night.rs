//! What a town looks like at night: the light goes, helmets stand on broomsticks in front
//! of the gate, and there are a bench and a bell.

use crate::Game;
use crate::actors::{Kit, turned};
use crate::look::{Look, Plain};
use crate::stage::{Sky, ground};
use bevy::prelude::*;
use rpg_core::land::keep_out;
use rpg_core::math::v2;
use rpg_core::night::furniture;
use std::f32::consts::FRAC_PI_2;

pub struct NightPlugin;

impl Plugin for NightPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (darken, paint_sky, stand_by, swing_bell));
    }
}

/// The light goes out of the sky, and comes back.
fn darken(
    game: Res<Game>,
    mut was: Local<Option<(Color, f32, Color, f32)>>,
    mut sky: ResMut<ClearColor>,
    mut around: ResMut<GlobalAmbientLight>,
    mut sun: Single<&mut DirectionalLight>,
) {
    match (game.rules.is_night(), *was) {
        (true, None) => {
            *was = Some((sky.0, around.brightness, sun.color, sun.illuminance));
            sky.0 = Color::srgb_u8(38, 44, 84);
            around.brightness *= 0.55;
            sun.color = Color::srgb(0.62, 0.74, 1.0);
            sun.illuminance *= 0.42;
        }
        (false, Some(day)) => {
            (sky.0, around.brightness, sun.color, sun.illuminance) = day;
            *was = None;
        }
        _ => {}
    }
}

/// The painted sky goes dark with the rest.
fn paint_sky(
    game: Res<Game>,
    skies: Query<&MeshMaterial3d<Plain>, With<Sky>>,
    mut plain: ResMut<Assets<Plain>>,
) {
    let dark = Color::srgb(0.24, 0.27, 0.5);
    let want = if game.rules.is_night() { dark } else { Color::WHITE };
    for m in &skies {
        if plain.get(&m.0).is_some_and(|p| p.base.base_color != want)
            && let Some(mut p) = plain.get_mut(&m.0)
        {
            p.base.base_color = want;
        }
    }
}

#[derive(Component)]
struct ByDay;
#[derive(Component)]
struct ByNight;
#[derive(Component)]
struct Bell;

/// The bench and the bell are always there. The garrison comes out after dark.
fn stand_by(
    mut commands: Commands,
    kit: Res<Kit>,
    game: Res<Game>,
    mut at: Local<Option<usize>>,
    things: Query<Entity, Or<(With<ByDay>, With<ByNight>)>>,
    mut guards: Query<&mut Visibility, With<ByNight>>,
) {
    let land = game.rules.land();
    let here = furniture(land);
    if *at != here.map(|_| land.index()) {
        *at = here.map(|_| land.index());
        for e in &things {
            commands.entity(e).despawn();
        }
        let Some([bench, bell]) = here else { return };
        let spot = Transform::from_translation(ground(bench));
        commands.spawn((spot, Visibility::default(), ByDay)).with_children(|p| {
            for (y, z, lean) in [(0.48, -0.14, 0.0), (0.48, 0.16, 0.0), (0.86, 0.36, 1.4)] {
                let plank = kit.part("beam", "wood", [0.0, y, z], [1.7, 0.07, 0.26]);
                p.spawn(turned(plank, Quat::from_rotation_x(lean)));
            }
            for x in [-0.66, 0.66] {
                p.spawn(kit.part("beam", "wood", [x, 0.23, 0.0], [0.11, 0.46, 0.4]));
                p.spawn(kit.part("beam", "wood", [x, 0.68, 0.33], [0.09, 0.56, 0.08]));
            }
        });
        let spot = Transform::from_translation(ground(bell));
        commands.spawn((spot, Visibility::default(), ByDay)).with_children(|p| {
            for x in [-0.55, 0.55] {
                p.spawn(kit.part("beam", "wood", [x, 1.05, 0.0], [0.14, 2.1, 0.14]));
            }
            p.spawn(kit.part("beam", "wood", [0.0, 2.1, 0.0], [1.5, 0.14, 0.18]));
            let hung = Transform::from_xyz(0.0, 2.0, 0.0);
            p.spawn((hung, Visibility::default(), Bell)).with_children(|p| {
                p.spawn(kit.part("cone", "gold", [0.0, -0.42, 0.0], [0.62, 0.68, 0.62]));
                p.spawn(kit.part("ball", "gold", [0.0, -0.2, 0.0], [0.2, 0.18, 0.2]));
                p.spawn(kit.part("dot", "dark", [0.0, -0.8, 0.0], [0.08; 3]));
                p.spawn(kit.part("stick", "straw", [0.0, -0.98, 0.0], [0.03, 0.18, 0.03]));
            });
        });
        let posts = [
            (-58.0, -25.0),
            (-61.0, -18.0),
            (-62.0, -3.0),
            (-57.0, 3.0),
            (-45.0, -22.0),
            (-42.0, -1.0),
        ];
        for (i, (x, y)) in posts.into_iter().enumerate() {
            let (n, land) = (i as f32, land.mid);
            let at = keep_out(land + v2(x, y), 0.4);
            let spot = Transform::from_translation(ground(at))
                .with_rotation(Quat::from_rotation_y((n * 2.3).sin() * 0.4));
            commands.spawn((spot, Visibility::Hidden, ByNight)).with_children(|p| {
                let lean = Quat::from_rotation_z(0.08 * (n * 3.1).sin());
                p.spawn(turned(
                    kit.part("stick", "wood", [0.0, 0.85, 0.0], [0.07, 0.85, 0.07]),
                    lean,
                ));
                p.spawn(kit.part("cone", "straw", [0.0, 0.2, 0.0], [0.34, 0.42, 0.24]));
                p.spawn(kit.part("ball", "steel", [0.0, 1.72, 0.0], [0.25, 0.24, 0.27]));
                p.spawn(kit.part("slab", "steel", [0.0, 1.64, 0.0], [0.62, 0.05, 0.64]));
                p.spawn(kit.part("slab", "dark", [0.0, 1.68, -0.25], [0.34, 0.05, 0.06]));
                let arms = kit.part("stick", "wood", [0.0, 1.22, 0.0], [0.05, 0.42, 0.05]);
                p.spawn(turned(arms, Quat::from_rotation_z(FRAC_PI_2)));
            });
        }
    }
    let up = if game.rules.night.is_some() { Visibility::Inherited } else { Visibility::Hidden };
    for mut v in &mut guards {
        v.set_if_neq(up);
    }
}

fn swing_bell(
    game: Res<Game>,
    look: Res<Look>,
    time: Res<Time>,
    mut bells: Query<&mut Transform, With<Bell>>,
) {
    let rung = game.rules.night.as_ref().map_or(0.0, |n| n.rung);
    for mut t in &mut bells {
        let swing = if look.calm { 0.0 } else { (time.elapsed_secs() * 9.0).sin() * 0.16 * rung };
        t.rotation = Quat::from_rotation_z(swing);
    }
}
