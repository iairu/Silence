//! What the white tower looks like, and the two who come up the path to it.

use crate::Game;
use crate::actors::{Kit, turned};
use crate::flame::Burns;
use crate::look::Paint;
use crate::places::{BOARD, Shapes};
use crate::stage::{Stands, campfire, ground};
use bevy::prelude::*;
use rpg_core::tower::{WIDE, yard};
use std::f32::consts::{FRAC_PI_2, TAU};

pub struct TowerPlugin;

impl Plugin for TowerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, raise);
    }
}

#[derive(Component)]
struct Raised;

/// Whether its fire burns, and whether the one at the top does.
type Lit = (bool, bool);

/// In the order of `SHAPES` in `scripts/towns.py`.
const ROUND: usize = 5;
const CONE: usize = 6;
const RING: usize = 7;

fn raise(
    mut commands: Commands,
    (kit, paint, shapes): (Res<Kit>, Res<Paint>, Res<Shapes>),
    game: Res<Game>,
    mut stands: Local<Option<Lit>>,
    old: Query<Entity, With<Raised>>,
) {
    let w = &game.rules;
    let here = yard(w.land());
    let lit = here.as_ref().map(|_| (w.tower_fire().is_some(), w.is_night() || w.tower_kept()));
    if *stands == lit {
        return;
    }
    *stands = lit;
    old.iter().for_each(|e| commands.entity(e).despawn());
    let (Some(y), Some((fire, top))) = (here, lit) else { return };

    let spot = Transform::from_translation(ground(y.tower));
    commands.spawn((spot, Visibility::default(), Raised)).with_children(|p| {
        let mut put = |shape: usize, of: &str, at: [f32; 3], size: [f32; 3], q: Quat| {
            p.spawn((
                Mesh3d(shapes.parts[shape].clone()),
                MeshMaterial3d(paint.get(of)),
                Transform::from_translation(at.into()).with_scale(size.into()).with_rotation(q),
            ));
        };
        let flat = Quat::IDENTITY;
        // Three drums, each a little narrower than the one below, and a ledge above each.
        for (i, wide) in [WIDE, WIDE - 0.25, WIDE - 0.5].into_iter().enumerate() {
            let low = 4.1 * i as f32;
            put(ROUND, "white", [0.0, low + 2.05, 0.0], [wide, 4.1, wide], flat);
            let ledge = [wide + 0.16, 2.4, wide + 0.16];
            put(RING, "stone", [0.0, low + 4.0, 0.0], ledge, flat);
        }
        // Around the top: eight places for a window, and one of them is bricked up.
        let (crown, wide) = (12.3, WIDE - 0.5);
        for i in 0..8 {
            let turn = (i as f32 + 0.5) * TAU / 8.0;
            let (s, c) = turn.sin_cos();
            let q = Quat::from_rotation_y(turn);
            let at = |out: f32, up: f32| [s * out, up, c * out];
            put(1, "white", at(wide - 0.1, crown + 0.42), [0.95, 0.85, 0.5], q);
            let pane = if i == 5 { "stone" } else { "dark" };
            put(BOARD, pane, at(wide + 0.02, 10.6), [0.7, 1.35, 0.1], q);
            put(1, "stone", at(wide + 0.08, 9.8), [1.0, 0.16, 0.3], q);
        }
        // A slit on every floor below, one further round than the last.
        for (turn, up) in [(0.9, 5.9), (-0.8, 6.9), (2.4, 3.1), (-2.2, 5.2)] {
            let (s, c) = f32::sin_cos(turn);
            let wide = if up > 4.1 { WIDE - 0.24 } else { WIDE + 0.01 };
            let q = Quat::from_rotation_y(turn);
            put(BOARD, "dark", [s * wide, up, c * wide], [0.42, 1.1, 0.1], q);
        }
        // The way in, with nothing to close it.
        put(BOARD, "dark", [0.0, 1.15, WIDE + 0.02], [1.35, 2.3, 0.12], flat);
        for s in [-1.0, 1.0] {
            put(1, "stone", [0.82 * s, 1.15, WIDE + 0.02], [0.32, 2.3, 0.42], flat);
        }
        put(1, "stone", [0.0, 2.45, WIDE + 0.04], [2.2, 0.36, 0.5], flat);
        put(1, "stone", [0.0, 0.1, WIDE + 0.5], [1.9, 0.2, 0.7], flat);
        // The roof from the painting, on posts, so that the fire under it can be seen.
        for turn in [0.0, 1.0, 2.0, 3.0].map(|q| q * TAU / 4.0) {
            let (s, c) = turn.sin_cos();
            put(1, "wood", [s * 2.2, crown + 1.2, c * 2.2], [0.24, 2.4, 0.24], flat);
        }
        put(CONE, "teal", [0.0, crown + 3.7, 0.0], [WIDE + 0.1, 2.7, WIDE + 0.1], flat);
        if top {
            let wick = Transform::from_xyz(0.0, crown + 0.5, 0.0);
            p.spawn((Burns::new(1.7), wick, Visibility::default()));
        }
    });
    // A very good door, and much too wide.
    let spot = Transform::from_translation(ground(y.door)).with_rotation(Quat::from_euler(
        EulerRot::YXZ,
        -1.1,
        -0.2,
        0.05,
    ));
    commands.spawn((spot, Visibility::default(), Raised)).with_children(|p| {
        p.spawn(kit.part("beam", "wood", [0.0, 1.3, 0.0], [1.9, 2.6, 0.14]));
        for h in [0.5, 2.1] {
            p.spawn(kit.part("beam", "steel", [0.0, h, 0.08], [1.8, 0.14, 0.05]));
        }
        p.spawn(kit.part("ball", "gold", [0.7, 1.25, 0.12], [0.1; 3]));
    });
    let spot =
        Transform::from_translation(ground(y.table)).with_rotation(Quat::from_rotation_y(-0.2));
    commands.spawn((spot, Visibility::default(), Raised)).with_children(|p| {
        p.spawn(kit.part("beam", "wood", [0.0, 0.8, 0.0], [2.2, 0.12, 1.1]));
        for (x, z) in [(-0.9, -0.4), (0.9, -0.4), (-0.9, 0.4), (0.9, 0.4)] {
            p.spawn(kit.part("beam", "wood", [x, 0.38, z], [0.13, 0.76, 0.13]));
        }
        p.spawn(kit.part("beam", "wood", [0.0, 0.45, 1.05], [1.9, 0.1, 0.34]));
        for x in [-0.75, 0.75] {
            p.spawn(kit.part("beam", "wood", [x, 0.2, 1.05], [0.1, 0.4, 0.28]));
        }
        p.spawn(kit.part("pot", "cream", [-0.5, 0.93, 0.1], [0.17, 0.09, 0.17]));
        p.spawn(kit.part("stick", "straw", [0.35, 0.94, -0.15], [0.07, 0.09, 0.07]));
    });
    let mut pit = commands.spawn((Stands(y.fire), Raised));
    if fire {
        campfire(&mut pit, &paint, &shapes);
    } else {
        // Cold, and somebody has laid the wood already.
        pit.with_children(|p| {
            for turn in [0.4, 1.5, 2.6] {
                let log = kit.part("stick", "wood", [0.0, 0.15, 0.0], [0.2, 0.6, 0.2]);
                let q = Quat::from_rotation_y(turn) * Quat::from_rotation_z(FRAC_PI_2);
                p.spawn(turned(log, q));
            }
            for i in 0..7 {
                let (s, c) = (i as f32 * TAU / 7.0).sin_cos();
                p.spawn(kit.part("ball", "stone", [s * 0.72, 0.08, c * 0.72], [0.22, 0.16, 0.2]));
            }
        });
    }
}

/// A coat with nobody in it. One sleeve is up: not now. Both open wide before a blow.
pub fn later(p: &mut ChildSpawnerCommands, kit: &Kit) -> Entity {
    p.spawn(kit.part("cone", "bone", [0.0, 0.72, 0.0], [1.0, 1.75, 0.66]));
    p.spawn(kit.part("pill", "bone", [0.0, 1.22, 0.0], [0.56, 0.4, 0.36]));
    // The collar, and the dark where a neck should be.
    p.spawn(kit.part("pot", "cream", [0.0, 1.6, 0.0], [0.21, 0.09, 0.18]));
    p.spawn(kit.part("dot", "dark", [0.0, 1.69, 0.0], [0.15, 0.03, 0.12]));
    for s in [-1.0, 1.0] {
        let lapel = kit.part("beam", "cream", [0.09 * s, 1.3, 0.2], [0.12, 0.34, 0.03]);
        p.spawn(turned(lapel, Quat::from_euler(EulerRot::XYZ, -0.12, 0.0, -0.22 * s)));
        p.spawn(kit.part("beam", "dark", [0.24 * s, 0.72, 0.27], [0.15, 0.03, 0.03]));
    }
    for up in [1.0, 0.82, 0.64] {
        p.spawn(kit.part("dot", "dark", [0.03, up, 0.29], [0.03; 3]));
    }
    // The one that hangs.
    let hangs = kit.part("pill", "bone", [0.36, 1.12, 0.0], [0.19, 0.34, 0.19]);
    p.spawn(turned(hangs, Quat::from_rotation_z(0.2)));
    p.spawn(kit.part("dot", "dark", [0.43, 0.77, 0.0], [0.08, 0.03, 0.08]));
    p.spawn((Transform::from_xyz(-0.28, 1.4, 0.0), Visibility::default()))
        .with_children(|p| {
            let upper = kit.part("pill", "bone", [-0.14, -0.06, 0.05], [0.19, 0.26, 0.19]);
            p.spawn(turned(upper, Quat::from_rotation_z(-1.0)));
            p.spawn(kit.part("pill", "bone", [-0.3, 0.12, 0.1], [0.19, 0.26, 0.19]));
            p.spawn(kit.part("dot", "dark", [-0.3, 0.33, 0.1], [0.08, 0.03, 0.08]));
        })
        .id()
}

/// Folded cloth with its arms open, and a smile painted on a cracked plate.
pub fn there_there(p: &mut ChildSpawnerCommands, kit: &Kit) -> Entity {
    p.spawn(kit.part("cone", "flour", [0.0, 0.66, 0.0], [1.2, 1.7, 0.9]));
    p.spawn(kit.part("pill", "flour", [0.0, 1.16, 0.0], [0.5, 0.36, 0.38]));
    for (up, tilt) in [(0.82, 0.16), (1.02, -0.12), (1.2, 0.1)] {
        let band = kit.part("dot", "bone", [0.0, up, 0.0], [0.31, 0.035, 0.24]);
        p.spawn(turned(band, Quat::from_rotation_z(tilt)));
    }
    p.spawn(kit.part("ball", "flour", [0.0, 1.66, -0.02], [0.27, 0.3, 0.26]));
    let plate = Quat::from_rotation_x(FRAC_PI_2);
    p.spawn(turned(kit.part("dot", "bone", [0.0, 1.66, 0.2], [0.2, 0.05, 0.2]), plate));
    for s in [-1.0, 1.0] {
        let eye = kit.part("beam", "dark", [0.08 * s, 1.73, 0.25], [0.07, 0.022, 0.02]);
        p.spawn(turned(eye, Quat::from_rotation_z(-0.35 * s)));
    }
    for k in -3..=3 {
        let x = k as f32;
        let at = [0.036 * x, 1.565 + 0.006 * x * x, 0.25];
        let bit = kit.part("beam", "crimson", at, [0.045, 0.026, 0.02]);
        p.spawn(turned(bit, Quat::from_rotation_z(0.2 * x)));
    }
    // The crack.
    for (at, tilt) in [([0.02, 1.5, 0.25], 0.3), ([0.0, 1.6, 0.255], -0.35)] {
        p.spawn(turned(
            kit.part("beam", "dark", at, [0.012, 0.11, 0.015]),
            Quat::from_rotation_z(tilt),
        ));
    }
    p.spawn((Transform::from_xyz(0.0, 1.32, 0.05), Visibility::default()))
        .with_children(|p| {
            for s in [-1.0, 1.0] {
                let sleeve = kit.part("cone", "flour", [0.46 * s, 0.0, 0.16], [0.3, 0.72, 0.26]);
                // The wide end is where the hand comes out.
                let q = Quat::from_rotation_y(-0.35 * s) * Quat::from_rotation_z(FRAC_PI_2 * s);
                p.spawn(turned(sleeve, q));
                p.spawn(kit.part("ball", "bone", [0.84 * s, 0.1, 0.32], [0.09, 0.12, 0.07]));
                for k in [-1.0, 0.0, 1.0] {
                    let at = [0.86 * s + 0.05 * k, 0.24, 0.33];
                    p.spawn(turned(
                        kit.part("pill", "bone", at, [0.035, 0.07, 0.035]),
                        Quat::from_rotation_z(-0.25 * k),
                    ));
                }
            }
        })
        .id()
}
