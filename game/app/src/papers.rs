//! Laws: slips that lie about, paper on doors and trees, and how far each one counts.

use crate::Game;
use crate::actors::{Kit, yaw};
use crate::stage::{Stands, ground};
use bevy::prelude::*;
use rpg_core::land::hard;
use rpg_core::laws::REACH;
use rpg_core::math::{V2, v2};
use std::f32::consts::TAU;

pub struct PapersPlugin;

impl Plugin for PapersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Papers>().add_systems(Update, (lay, drop_things));
    }
}

/// A slip on the ground, a law on a wall, or the line around it.
#[derive(Clone, Copy, PartialEq)]
enum What {
    Slip(V2),
    Law(V2),
    Line(V2),
}

#[derive(Resource, Default)]
struct Papers(Vec<(What, Entity)>);

/// What somebody had to put down. It lies there for some seconds.
#[derive(Component)]
struct Dropped;

fn lay(mut commands: Commands, kit: Res<Kit>, game: Res<Game>, mut papers: ResMut<Papers>) {
    let w = &game.rules;
    let mut all: Vec<_> = w.slips_here().map(|s| What::Slip(s.1)).collect();
    for law in w.laws() {
        all.push(What::Law(law.at));
        if law.at.dist(w.body.at) < REACH + 14.0 {
            all.push(What::Line(law.at));
        }
    }
    papers.0.retain(|(what, e)| {
        let keep = all.contains(what);
        if !keep {
            commands.entity(*e).despawn();
        }
        keep
    });
    for what in all {
        if papers.0.iter().any(|p| p.0 == what) {
            continue;
        }
        let e = match what {
            What::Slip(at) => slip(&mut commands, &kit, at),
            What::Law(at) => law(&mut commands, &kit, at),
            What::Line(at) => line(&mut commands, &kit, at),
        };
        papers.0.push((what, e));
    }
}

/// A folded slip, with one corner up and a line of writing.
fn slip(commands: &mut Commands, kit: &Kit, at: V2) -> Entity {
    let turn = Quat::from_rotation_y(at.x * 1.7 + at.y);
    let mut root = commands.spawn(Stands(at));
    root.with_children(|p| {
        p.spawn((Transform::from_xyz(0.0, 0.07, 0.0).with_rotation(turn), Visibility::default()))
            .with_children(|p| {
                let mut half = |side: f32| {
                    let mut part =
                        kit.part("beam", "flour", [0.13 * side, 0.03, 0.0], [0.28, 0.015, 0.36]);
                    part.2.rotation = Quat::from_rotation_z(0.3 * side);
                    p.spawn(part);
                    for row in 0..3 {
                        let z = -0.1 + 0.1 * row as f32;
                        let long = 0.19 - 0.05 * (row == 2) as u8 as f32;
                        let mut ink =
                            kit.part("beam", "navy", [0.13 * side, 0.045, z], [long, 0.01, 0.018]);
                        ink.2.rotation = part_turn(side);
                        p.spawn(ink);
                    }
                };
                half(1.0);
                half(-1.0);
            });
    });
    root.id()
}

fn part_turn(side: f32) -> Quat {
    Quat::from_rotation_z(0.3 * side)
}

/// Two slips and a nail, on whatever stands there.
fn law(commands: &mut Commands, kit: &Kit, at: V2) -> Entity {
    // It hangs on the side that is free.
    let free = (0..16).map(|i| {
        let (s, c) = (i as f32 * TAU / 16.0).sin_cos();
        v2(s, c)
    });
    let free = free.filter(|d| !hard(at + *d * 0.4, 0.1));
    let out = free.fold(v2(0.0, 0.001), |a, d| a + d).norm();
    let mut root = commands.spawn(Stands(at));
    root.with_children(|p| {
        let hangs = Transform::from_xyz(0.0, 1.3, 0.0).with_rotation(yaw(out));
        p.spawn((hangs, Visibility::default())).with_children(|p| {
            for (n, y) in [0.14f32, -0.17].into_iter().enumerate() {
                let tilt = Quat::from_rotation_z(0.06 - 0.11 * n as f32);
                let z = 0.02 * n as f32;
                let mut paper = kit.part("beam", "flour", [0.0, y, z], [0.5, 0.3, 0.02]);
                paper.2.rotation = tilt;
                p.spawn(paper);
                for row in 0..2 {
                    let long = if row == 0 { 0.36 } else { 0.24 };
                    let up = y + 0.05 - 0.1 * row as f32;
                    let mut ink =
                        kit.part("beam", "navy", [0.0, up, z + 0.014], [long, 0.025, 0.01]);
                    ink.2.rotation = tilt;
                    p.spawn(ink);
                }
            }
            p.spawn(kit.part("dot", "steel", [0.0, 0.26, 0.05], [0.035, 0.035, 0.04]));
        });
    });
    root.id()
}

/// A line in ink on the ground, drawn in short strokes: up to here it counts.
fn line(commands: &mut Commands, kit: &Kit, at: V2) -> Entity {
    const STROKES: usize = 64;
    let mut root = commands.spawn((Transform::default(), Visibility::default()));
    root.with_children(|p| {
        for i in 0..STROKES {
            let turn = i as f32 * TAU / STROKES as f32;
            let out = v2(turn.sin(), turn.cos());
            let spot = at + out * REACH;
            if hard(spot, 0.1) {
                continue;
            }
            // No two strokes are equally long.
            let long = 1.15 + 0.3 * (i as f32 * 2.3).sin();
            let along = v2(out.y, -out.x) * (long / 2.0);
            let (a, b) = (ground(spot - along), ground(spot + along));
            let mut stroke = kit.part("beam", "navy", [0.0; 3], [0.07, 0.02, long]);
            stroke.2.translation = (a + b) / 2.0 + Vec3::Y * 0.05;
            stroke.2.rotation = Quat::from_rotation_arc(Vec3::Z, (b - a).normalize());
            p.spawn(stroke);
        }
    });
    root.id()
}

/// Only ever a few, so they are simply made anew.
fn drop_things(
    mut commands: Commands,
    kit: Res<Kit>,
    game: Res<Game>,
    old: Query<Entity, With<Dropped>>,
) {
    old.iter().for_each(|e| commands.entity(e).despawn());
    let w = &game.rules;
    let me = (w.body.bound.empty > 0.0).then_some((w.body.at, w.body.facing));
    let foes = w.foes.iter().filter(|f| f.bound.empty > 0.0).map(|f| (f.at, f.facing));
    for (at, facing) in me.into_iter().chain(foes) {
        let lies = ground(at + facing * 0.7) + Vec3::Y * 0.07;
        let turn = yaw(facing) * Quat::from_rotation_y(1.2);
        for (paint, off, size) in
            [("wood", -0.3, [0.07, 0.06, 0.34]), ("steel", 0.2, [0.1, 0.04, 0.7])]
        {
            let mut part = kit.part("beam", paint, [0.0; 3], size);
            part.2.translation = lies + turn * Vec3::Z * off;
            part.2.rotation = turn;
            commands.spawn((part, Dropped));
        }
    }
}
