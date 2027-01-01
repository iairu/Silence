//! What lies on the ground to be taken: the thing itself, in a ring and under a beam
//! of its rarity.

use crate::actors::{Cast, Kit, Secret, turned, weapon_parts};
use crate::stage::Stands;
use crate::{Game, fishing};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use rpg_core::items::{Kind, Rarity, Slot};
use rpg_core::world::Loot;
use std::f32::consts::{FRAC_PI_2, TAU};

pub fn draw(
    mut commands: Commands,
    kit: Res<Kit>,
    game: Res<Game>,
    mut cast: ResMut<Cast>,
    mut stands: Query<&mut Stands>,
) {
    let drops = &game.rules.drops;
    cast.loot.retain(|id, e| {
        let keep = drops.iter().any(|d| d.id == *id);
        if !keep {
            commands.entity(*e).despawn();
        }
        keep
    });
    for d in drops {
        if let Some(&e) = cast.loot.get(&d.id) {
            if let Ok(mut s) = stands.get_mut(e) {
                s.0 = d.at;
            }
            continue;
        }
        let rarity = match &d.loot {
            Loot::Item(i) => i.rarity,
            Loot::Scrap(r) => *r,
            Loot::Coin(_) => Rarity::Rare,
            Loot::Find(_) => Rarity::Common,
        };
        let turn = Quat::from_rotation_y(d.id as f32 * 2.4);
        let e = commands
            .spawn((Stands(d.at), Secret))
            .with_children(|p| {
                p.spawn((Transform::from_rotation(turn), Visibility::default())).with_children(
                    |p| match &d.loot {
                        Loot::Item(i) => item(p, &kit, i.kind, rarity),
                        Loot::Scrap(_) => scrap(p, &kit, rarity),
                        Loot::Coin(_) => coin(p, &kit),
                        Loot::Find(_) => bundle(p, &kit),
                    },
                );
                if rarity >= Rarity::Uncommon {
                    let light = MeshMaterial3d(kit.gleam[rarity as usize].clone());
                    let flat = Transform::from_xyz(0.0, 0.08, 0.0)
                        .with_rotation(Quat::from_rotation_x(-FRAC_PI_2))
                        .with_scale(Vec3::splat(0.85));
                    p.spawn((Mesh3d(kit.ring.clone()), light.clone(), flat, NotShadowCaster));
                    // So that good loot is seen from afar, and its rarity without its colour.
                    let wide = 0.02 + 0.015 * rarity as u32 as f32;
                    let tall = 0.7 + 0.35 * rarity as u32 as f32;
                    let up =
                        Transform::from_xyz(0.0, tall, 0.0).with_scale(Vec3::new(wide, tall, wide));
                    p.spawn((Mesh3d(kit.mesh("dot")), light, up, NotShadowCaster));
                }
            })
            .id();
        cast.loot.insert(d.id, e);
    }
}

fn item(p: &mut ChildSpawnerCommands, kit: &Kit, kind: Kind, rarity: Rarity) {
    let lies = |y: f32, z: f32, big: f32| {
        let at = Transform::from_xyz(0.0, y, z).with_rotation(Quat::from_rotation_x(-0.06));
        (at.with_scale(Vec3::splat(big)), Visibility::default())
    };
    match (kind, kind.slot()) {
        (Kind::Bait | Kind::Basket, _) => {
            let low = if kind == Kind::Bait { [-0.17, -0.72, -0.25] } else { [0.1, -0.84, 0.37] };
            let at = Transform::from_translation(low.into());
            p.spawn((at, Visibility::default()))
                .with_children(|p| fishing::worn(p, kit, kind, false));
        }
        (_, Slot::Weapon) => {
            p.spawn(lies(0.16, -0.6, 0.85)).with_children(|p| weapon_parts(p, kit, kind, None));
        }
        (_, Slot::Tool) => {
            p.spawn(lies(0.14, -0.6, 0.8)).with_children(|p| fishing::tool(p, kit, kind));
        }
        (_, Slot::Armor) => armour(p, kit, rarity),
        (_, Slot::Charm) => charm(p, kit, rarity),
    }
}

/// A breastplate, set down on its lower edge.
fn armour(p: &mut ChildSpawnerCommands, kit: &Kit, rarity: Rarity) {
    p.spawn(kit.part("ball", "steel", [0.0, 0.42, 0.0], [0.36, 0.38, 0.24]));
    p.spawn(kit.part("slab", "wood", [0.0, 0.14, 0.0], [0.62, 0.12, 0.44]));
    p.spawn(kit.part("slab", "dark", [0.0, 0.44, 0.23], [0.06, 0.5, 0.05]));
    for x in [-1.0, 1.0] {
        p.spawn(kit.part("ball", "steel", [0.34 * x, 0.66, 0.0], [0.19, 0.13, 0.2]));
        let strap = kit.part("slab", "wood", [0.16 * x, 0.76, 0.0], [0.1, 0.05, 0.34]);
        p.spawn(strap);
    }
    gem(p, kit, rarity, [0.0, 0.5, 0.27], 0.07);
}

/// A stone in a setting, on a cord.
fn charm(p: &mut ChildSpawnerCommands, kit: &Kit, rarity: Rarity) {
    for i in 0..14 {
        let (s, c) = (TAU * i as f32 / 14.0).sin_cos();
        let bead = kit.part("slab", "wood", [0.24 * c, 0.09, 0.3 * s - 0.2], [0.13, 0.04, 0.04]);
        p.spawn(turned(bead, Quat::from_rotation_y(FRAC_PI_2 - TAU * i as f32 / 14.0)));
    }
    p.spawn(kit.part("ball", "gold", [0.0, 0.13, 0.22], [0.17, 0.08, 0.17]));
    gem(p, kit, rarity, [0.0, 0.2, 0.22], 0.11);
}

fn gem(p: &mut ChildSpawnerCommands, kit: &Kit, rarity: Rarity, at: [f32; 3], big: f32) {
    let paint = ["bone", "green", "teal", "violet", "fire"][rarity as usize];
    p.spawn(kit.part("dot", paint, at, [big, big * 0.8, big]));
}

/// Bent nails, a buckle, a broken plate.
fn scrap(p: &mut ChildSpawnerCommands, kit: &Kit, rarity: Rarity) {
    for (at, size, turn, tilt) in [
        ([0.0, 0.1, 0.0], [0.34, 0.05, 0.22], 0.3, 0.15),
        ([0.16, 0.16, 0.12], [0.07, 0.06, 0.4], 1.1, 0.25),
        ([-0.15, 0.15, -0.08], [0.06, 0.06, 0.34], -0.7, -0.2),
    ] {
        let part = kit.part("slab", "steel", at, size);
        p.spawn(turned(part, Quat::from_rotation_y(turn) * Quat::from_rotation_x(tilt)));
    }
    gem(p, kit, rarity, [0.02, 0.18, -0.02], 0.06);
}

fn coin(p: &mut ChildSpawnerCommands, kit: &Kit) {
    let part = kit.part("stick", "gold", [0.0, 0.2, 0.0], [0.36, 0.025, 0.36]);
    p.spawn(turned(part, Quat::from_rotation_x(1.1)));
}

/// Somebody's things, tied up in a cloth.
fn bundle(p: &mut ChildSpawnerCommands, kit: &Kit) {
    p.spawn(kit.part("ball", "cream", [0.0, 0.17, 0.0], [0.24, 0.19, 0.22]));
    for x in [-1.0, 1.0] {
        let ear = kit.part("cone", "crimson", [0.07 * x, 0.42, 0.0], [0.1, 0.2, 0.07]);
        p.spawn(turned(ear, Quat::from_rotation_z(-0.6 * x)));
    }
    p.spawn(kit.part("slab", "crimson", [0.0, 0.34, 0.0], [0.11, 0.05, 0.11]));
}
