//! Nadir, and what they bring: every answer can be seen before the fight begins.

use crate::Game;
use crate::actors::{Kit, turned, weapon_parts, yaw};
use crate::dress;
use crate::look::Look;
use crate::stage::ground;
use bevy::prelude::*;
use rpg_core::hunter::{Habit, Visit};
use rpg_core::items::Kind;
use rpg_core::math::{V2, v2};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

pub struct HunterPlugin;

impl Plugin for HunterPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Laid>().add_systems(Update, (live, lay_out));
    }
}

/// Small things on them that are never still.
#[derive(Component)]
pub enum Live {
    /// The sun on a shield.
    Flash,
    /// The edge of a cloak.
    Flutter(f32),
    /// Dust at the feet.
    Dust(f32),
}

/// Somebody thin and very polite, with everything they have thought of. Returns the arm.
pub fn nadir(p: &mut ChildSpawnerCommands, kit: &Kit, brings: &[Habit]) -> Entity {
    dress::figure(p, kit, dress::named("nadir"), Some(&kit.faces["nadir"]), false, true);
    // The brim is as wide as their shoulders, and the notebook is never far.
    p.spawn(kit.part("dot", "straw", [0.0, 1.62, 0.0], [0.43, 0.025, 0.43]));
    p.spawn(turned(
        kit.part("beam", "cream", [-0.25, 0.72, 0.1], [0.05, 0.22, 0.16]),
        Quat::from_rotation_z(0.12),
    ));
    p.spawn(kit.part("beam", "crimson", [-0.28, 0.72, 0.1], [0.02, 0.24, 0.18]));
    if brings.is_empty() {
        // Nothing but the notebook, and it is open.
        for (x, turn) in [(-0.44, 0.35), (-0.3, -0.35)] {
            let page = kit.part("beam", "cream", [x, 0.96, 0.3], [0.15, 0.2, 0.02]);
            p.spawn(turned(page, Quat::from_rotation_x(-0.7) * Quat::from_rotation_y(turn)));
        }
    }
    for habit in brings {
        match habit {
            Habit::Normal => {
                // Larger than the player's, and polished.
                let rim = kit.part("ball", "gold", [-0.44, 0.9, 0.24], [0.5, 0.52, 0.08]);
                p.spawn(turned(rim, Quat::from_rotation_y(-0.3)));
                let face = kit.part("ball", "bone", [-0.45, 0.9, 0.27], [0.43, 0.45, 0.08]);
                p.spawn(turned(face, Quat::from_rotation_y(-0.3)));
                p.spawn(kit.part("dot", "gold", [-0.47, 0.9, 0.34], [0.07; 3]));
                let flash = (Transform::from_xyz(-0.56, 1.06, 0.4), Visibility::default());
                p.spawn((flash, Live::Flash)).with_children(|p| {
                    for turn in [0.0, FRAC_PI_2] {
                        let ray = kit.part("ball", "bone", [0.0; 3], [0.035, 0.42, 0.035]);
                        p.spawn(turned(ray, Quat::from_rotation_z(turn + 0.3)));
                    }
                });
            }
            Habit::Charged => {
                for x in [-0.12, 0.12] {
                    p.spawn(kit.part("ball", "bone", [x, 0.08, 0.07], [0.125, 0.1, 0.2]));
                }
                for i in 0..7 {
                    let a = TAU * i as f32 / 7.0;
                    let at = Transform::from_xyz(0.34 * a.cos(), 0.06, 0.34 * a.sin() - 0.1);
                    p.spawn((at, Visibility::default(), Live::Dust(a))).with_child(kit.part(
                        "ball",
                        "tan",
                        [0.0; 3],
                        [0.16, 0.11, 0.16],
                    ));
                }
            }
            Habit::Running => {
                // What is left of the rope.
                for y in [0.0, 0.05, 0.1] {
                    let coil = kit.part("stick", "straw", [0.2, 0.68 + y, -0.18], [0.3, 0.02, 0.3]);
                    p.spawn(turned(coil, Quat::from_rotation_x(0.5)));
                }
            }
            Habit::Far => {
                p.spawn(kit.part("cone", "tan", [0.0, 0.72, -0.12], [0.98, 1.1, 0.74]));
                for i in 0..6 {
                    let a = 0.5 + i as f32 * 0.43;
                    let at = Transform::from_xyz(0.45 * a.cos(), 0.4, -0.12 - 0.34 * a.sin())
                        .with_rotation(Quat::from_rotation_y(a - FRAC_PI_2));
                    p.spawn((at, Visibility::default(), Live::Flutter(a))).with_child(kit.part(
                        "ball",
                        "straw",
                        [0.0, -0.13, 0.0],
                        [0.14, 0.2, 0.03],
                    ));
                }
            }
            Habit::Dodging => {
                // From the shoulder down to the knee, in front and behind.
                for (z, lean) in [(0.25, -0.12), (-0.27, 0.12)] {
                    let over = Transform::from_xyz(-0.2, 0.78, z)
                        .with_rotation(Quat::from_rotation_x(FRAC_PI_2 + lean))
                        .with_scale(Vec3::new(0.36, 1.0, 0.5));
                    p.spawn((over, Visibility::default())).with_children(|p| net(p, kit));
                }
                p.spawn(kit.part("ball", "bone", [-0.2, 1.17, 0.0], [0.2, 0.07, 0.3]));
            }
            // The other blade, and it is the shorter one.
            Habit::Parrying => {
                let left = Transform::from_xyz(-0.38, 0.85, 0.16).with_scale(Vec3::splat(0.72));
                p.spawn((left, Visibility::default()))
                    .with_children(|p| weapon_parts(p, kit, Kind::Blade, None));
            }
        }
    }
    p.spawn((Transform::from_xyz(0.36, 0.85, 0.1), Visibility::default()))
        .with_children(|p| {
            weapon_parts(p, kit, Kind::Blade, None);
            p.spawn(kit.part("dot", "skin-tan", [0.0, 0.0, 0.1], [0.07; 3]));
        })
        .id()
}

/// Two metres of knotted cord, lying flat, with a weight at every corner.
fn net(p: &mut ChildSpawnerCommands, kit: &Kit) {
    for i in -2..=2 {
        let (x, long) = (0.42 * i as f32, 0.5 - 0.06 * (i as f32).abs());
        let along = Quat::from_rotation_x(FRAC_PI_2);
        p.spawn(turned(kit.part("stick", "bone", [x, 0.0, 0.0], [0.05, long, 0.05]), along));
        let across = Quat::from_rotation_z(FRAC_PI_2);
        p.spawn(turned(kit.part("stick", "bone", [0.0, 0.0, x], [0.05, long, 0.05]), across));
    }
    for (x, z) in [(-0.8, -0.8), (0.8, -0.8), (-0.8, 0.8), (0.8, 0.8)] {
        p.spawn(kit.part("dot", "dark", [x, -0.03, z], [0.06; 3]));
    }
}

fn live(time: Res<Time>, look: Res<Look>, mut all: Query<(&Live, &mut Transform)>) {
    let now = if look.calm { 0.0 } else { time.elapsed_secs() };
    for (what, mut t) in &mut all {
        match what {
            Live::Flash => {
                t.scale =
                    Vec3::splat(if look.calm { 0.6 } else { (now * 1.6).sin().max(0.0).powi(6) });
            }
            Live::Flutter(a) => {
                let lift = 0.35 + 0.3 * (now * 7.0 + a * 3.0).sin();
                t.rotation = Quat::from_rotation_y(a - FRAC_PI_2) * Quat::from_rotation_x(lift);
            }
            Live::Dust(a) => {
                let k = (now * 1.3 + a * 0.7).fract();
                t.scale = Vec3::splat(0.3 + 0.9 * (k * std::f32::consts::PI).sin());
                t.translation.y = 0.03 + 0.2 * k;
            }
        }
    }
}

/// Everything of theirs that lies or flies about.
#[derive(Resource, Default)]
struct Laid {
    /// Two posts and the rope in two halves.
    rope: Option<[Entity; 4]>,
    net: Option<Entity>,
    prints: Vec<Entity>,
    cup: Option<Entity>,
}

fn lay_out(
    mut commands: Commands,
    kit: Res<Kit>,
    game: Res<Game>,
    mut laid: ResMut<Laid>,
    mut parts: Query<(&mut Transform, &mut Visibility)>,
) {
    let w = &game.rules;
    let Some(h) = &w.hunter else {
        if laid.net.is_some() {
            let all = std::mem::take(&mut *laid);
            for e in all.rope.into_iter().flatten().chain(all.net).chain(all.prints).chain(all.cup)
            {
                commands.entity(e).despawn();
            }
        }
        return;
    };
    let mut put = |e: Entity, to: Option<Transform>| {
        if let Ok((mut t, mut v)) = parts.get_mut(e) {
            v.set_if_neq(if to.is_some() { Visibility::Inherited } else { Visibility::Hidden });
            if let Some(to) = to {
                *t = to;
            }
        }
    };

    let Some(rope) = laid.rope else {
        let mut stick = |paint| {
            commands.spawn((kit.part("stick", paint, [0.0; 3], [0.0; 3]), Visibility::Hidden)).id()
        };
        laid.rope = Some([stick("wood"), stick("wood"), stick("straw"), stick("straw")]);
        laid.net = Some(
            commands
                .spawn((Transform::default(), Visibility::Hidden))
                .with_children(|p| net(p, &kit))
                .id(),
        );
        let cup = (Transform::default(), Visibility::Hidden);
        let mut cup = commands.spawn(cup);
        cup.with_children(|p| {
            p.spawn(kit.part("pot", "tan", [0.0, 0.05, 0.0], [0.4, 0.1, 0.4]));
            p.spawn(kit.part("stick", "bone", [0.0, 0.16, 0.0], [0.17, 0.07, 0.17]));
            p.spawn(kit.part("dot", "belt", [0.0, 0.225, 0.0], [0.07, 0.01, 0.07]));
            p.spawn(kit.part("dot", "bone", [0.1, 0.16, 0.0], [0.035, 0.04, 0.02]));
        });
        laid.cup = Some(cup.id());
        for _ in 0..26 {
            let foot = kit.part("dot", "belt", [0.0; 3], [0.0; 3]);
            laid.prints.push(commands.spawn((foot, Visibility::Hidden)).id());
        }
        return;
    };
    let ends = h.rope.map(|ends| ends.map(ground));
    for (i, e) in rope.into_iter().enumerate() {
        put(
            e,
            ends.map(|[a, b]| {
                let up = Vec3::Y * 0.42;
                let mid = (a + b) / 2.0 + Vec3::Y * 0.3;
                match i {
                    0 | 1 => Transform::from_translation([a, b][i] + Vec3::Y * 0.45)
                        .with_scale(Vec3::new(0.12, 0.34, 0.12)),
                    2 => between(a + up, mid, 0.045),
                    _ => between(mid, b + up, 0.045),
                }
            }),
        );
    }

    // On its way it opens, and it lies over whoever it has caught.
    let spin = Quat::from_rotation_y(w.body.netted * 0.4 + FRAC_PI_4);
    let over = if let Some(n) = h.net {
        let high = 1.0 + 1.6 * (n.t * std::f32::consts::PI).sin();
        let wide = 0.35 + 0.75 * n.t;
        Some(
            Transform::from_translation(ground(n.at) + Vec3::Y * high)
                .with_rotation(Quat::from_rotation_y(n.t * 5.0) * Quat::from_rotation_x(0.25))
                .with_scale(Vec3::new(wide, 1.0, wide)),
        )
    } else {
        (w.body.netted > 0.0).then(|| {
            Transform::from_translation(ground(w.body.at) + Vec3::Y * 1.25)
                .with_rotation(spin)
                .with_scale(Vec3::new(0.8, 1.0, 0.8))
        })
    };
    if let Some(e) = laid.net {
        put(e, over);
    }

    if let Some(e) = laid.cup {
        put(e, h.cup.map(|at| Transform::from_translation(ground(at))));
    }

    // Only whoever hides leaves them where they can be found.
    let shown = if h.has(Habit::Far) || h.visit == Visit::Tracks { &h.prints[..] } else { &[] };
    for (i, e) in laid.prints.iter().enumerate() {
        put(
            *e,
            shown.get(i).map(|at| {
                let next = shown.get(i + 1).copied();
                let way = next.map_or(v2(0.0, 1.0), |n: V2| (n - *at).norm());
                let side = v2(-way.y, way.x) * if i % 2 == 0 { 0.13 } else { -0.13 };
                Transform::from_translation(ground(*at + side) + Vec3::Y * 0.02)
                    .with_rotation(yaw(way))
                    .with_scale(Vec3::new(0.1, 0.018, 0.19))
            }),
        );
    }
}

/// A stick from one place to another.
fn between(a: Vec3, b: Vec3, thick: f32) -> Transform {
    Transform::from_translation((a + b) / 2.0)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or_zero()))
        .with_scale(Vec3::new(thick, a.distance(b) / 2.0, thick))
}
