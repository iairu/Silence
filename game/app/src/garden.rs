//! What grows from seeds: beside the safe roads, and where the player planted something.
//! Seeds in the air are drawn here, too.

use crate::Game;
use crate::actors::Kit;
use crate::stage::{Stands, ground};
use bevy::prelude::*;
use rpg_core::math::V2;
use rpg_core::seeds::Seed;

pub struct GardenPlugin;

impl Plugin for GardenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Garden>().add_systems(Update, (tend, fly));
    }
}

/// What stands where: the kind, and whether it is wild, freshly planted or grown.
#[derive(Resource, Default)]
struct Garden(Vec<((Seed, V2, State), Entity)>);

#[derive(Clone, Copy, PartialEq)]
enum State {
    Wild,
    Young,
    Grown,
}

#[derive(Component)]
struct Flying;

type Piece = (&'static str, &'static str, [f32; 3], [f32; 3]);

/// One plant, as tall as it grows beside a road.
fn plant(seed: Seed) -> Vec<Piece> {
    let stem = |tall: f32| ("stick", "green", [0.0, tall / 2.0, 0.0], [0.035, tall / 2.0, 0.035]);
    // Small things all around the middle.
    let around = |n: usize, far: f32, y: f32, mesh, paint, size: [f32; 3]| {
        (0..n).map(move |i| {
            let (s, c) = (i as f32 * std::f32::consts::TAU / n as f32 + 0.4).sin_cos();
            (mesh, paint, [s * far, y + 0.05 * (i as f32 * 2.1).sin(), c * far], size)
        })
    };
    let mut out = vec![];
    match seed {
        Seed::Turnhead => {
            out.extend([stem(1.0), ("ball", "green", [0.1, 0.4, 0.0], [0.16, 0.04, 0.09])]);
            for i in 0..9 {
                let (s, c) = (i as f32 * 0.698).sin_cos();
                out.push(("dot", "gold", [s * 0.17, 1.02 + c * 0.17, 0.05], [0.09, 0.09, 0.03]));
            }
            out.push(("dot", "boot", [0.0, 1.02, 0.08], [0.12, 0.12, 0.04]));
        }
        Seed::Pepperpod => {
            out.push(("ball", "green", [0.0, 0.3, 0.0], [0.34, 0.32, 0.34]));
            out.extend(around(6, 0.32, 0.36, "pot", "crimson", [0.05, 0.13, 0.05]));
        }
        Seed::Burr => {
            out.push(("ball", "green", [0.0, 0.34, 0.0], [0.42, 0.36, 0.42]));
            out.extend(around(8, 0.4, 0.42, "ball", "boot", [0.09, 0.09, 0.09]));
        }
        Seed::BellPea => {
            out.extend([stem(0.9), ("stick", "wood", [0.06, 0.5, 0.0], [0.03, 0.5, 0.03])]);
            out.extend(around(5, 0.14, 0.62, "pot", "straw", [0.05, 0.14, 0.04]));
            out.extend(around(4, 0.16, 0.34, "dot", "green", [0.12, 0.02, 0.08]));
        }
        Seed::WaterNut => {
            out.extend(around(5, 0.3, 0.05, "dot", "green", [0.2, 0.02, 0.17]));
            out.extend(around(3, 0.1, 0.1, "pot", "dark", [0.09, 0.08, 0.09]));
        }
        Seed::DrumBean => {
            out.extend([stem(1.1), ("stick", "wood", [0.06, 0.6, 0.0], [0.03, 0.6, 0.03])]);
            out.extend(around(6, 0.15, 0.7, "pot", "violet", [0.06, 0.12, 0.05]));
            out.extend(around(4, 0.17, 0.35, "dot", "green", [0.13, 0.02, 0.1]));
        }
        Seed::GlassThistle => {
            out.push(stem(0.7));
            out.extend(around(4, 0.16, 0.2, "cone", "teal", [0.06, 0.24, 0.06]));
            out.push(("pot", "wave", [0.0, 0.76, 0.0], [0.13, 0.13, 0.13]));
            out.extend(around(7, 0.12, 0.84, "cone", "wave", [0.03, 0.16, 0.03]));
        }
        Seed::LateCrocus => {
            out.extend(around(4, 0.14, 0.2, "pot", "violet", [0.06, 0.12, 0.06]));
            out.extend(around(4, 0.14, 0.3, "dot", "gold", [0.025, 0.05, 0.025]));
            out.extend(around(7, 0.18, 0.08, "cone", "green", [0.025, 0.16, 0.025]));
        }
    }
    out
}

fn tend(mut commands: Commands, kit: Res<Kit>, game: Res<Game>, mut garden: ResMut<Garden>) {
    let wild = game.rules.ripe().map(|(_, seed, at)| (seed, at, State::Wild));
    let own = game.rules.garden().map(|p| {
        let state = if p.nights > 0 { State::Grown } else { State::Young };
        (p.seed, p.at, state)
    });
    let all: Vec<_> = wild.chain(own).collect();
    garden.0.retain(|(what, e)| {
        let keep = all.contains(what);
        if !keep {
            commands.entity(*e).despawn();
        }
        keep
    });
    for what in all {
        if garden.0.iter().any(|g| g.0 == what) {
            continue;
        }
        let (seed, at, state) = what;
        // Wild ones stand in threes.
        let stands: &[([f32; 3], f32)] = match state {
            State::Wild => &[([0.0; 3], 1.0), ([0.55, 0.0, 0.25], 0.8), ([-0.4, 0.0, 0.45], 0.7)],
            State::Young => &[([0.0; 3], 0.35)],
            State::Grown => &[([0.0; 3], 1.55)],
        };
        let mut root = commands.spawn(Stands(at));
        root.with_children(|p| {
            for &(off, big) in stands {
                let place = Transform::from_translation(off.into()).with_scale(Vec3::splat(big));
                p.spawn((place, Visibility::default())).with_children(|p| {
                    for (mesh, paint, at, size) in plant(seed) {
                        p.spawn(kit.part(mesh, paint, at, size));
                    }
                });
            }
        });
        garden.0.push((what, root.id()));
    }
}

/// Few are ever in the air, so they are simply made anew.
fn fly(mut commands: Commands, kit: Res<Kit>, game: Res<Game>, old: Query<Entity, With<Flying>>) {
    old.iter().for_each(|e| commands.entity(e).despawn());
    for lob in &game.rules.lobs {
        let (at, high) = lob.now();
        let mut part = kit.part("pot", "crust", [0.0; 3], [0.11; 3]);
        part.2.translation = ground(at) + Vec3::Y * high;
        commands.spawn((part, Flying));
    }
}
