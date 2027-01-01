//! What one sees of fishing: the gear on the character, the line, the float, and what is
//! at the end of it.

use crate::Game;
use crate::actors::{Kit, turned, yaw};
use crate::stage::ground;
use bevy::prelude::*;
use rpg_core::Event;
use rpg_core::fish::{Fish, Now, Sign};
use rpg_core::items::Kind;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub struct FishingPlugin;

impl Plugin for FishingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Tackle>().add_systems(Update, draw_line);
    }
}

/// From the hand to the tip of the rod, of the pole, and to the middle of the net.
const LONG: [f32; 3] = [2.0, 2.5, 0.95];

fn long(tool: Kind) -> f32 {
    LONG[[Kind::Rod, Kind::Pole, Kind::Net].iter().position(|k| *k == tool).unwrap_or(0)]
}

/// The tool in the hand, pointing ahead.
pub fn tool(p: &mut ChildSpawnerCommands, kit: &Kit, tool: Kind) {
    let ahead = Quat::from_rotation_x(FRAC_PI_2);
    let mut pole = |from: f32, to: f32, thick: f32, paint| {
        let at = [0.0, 0.0, (from + to) / 2.0];
        p.spawn(turned(kit.part("stick", paint, at, [thick, (to - from) / 4.0, thick]), ahead));
    };
    match tool {
        Kind::Net => {
            pole(-0.15, 0.68, 0.06, "wood");
            for i in 0..12 {
                let a = TAU * i as f32 / 12.0;
                let at = [0.27 * a.cos(), 0.0, 0.95 + 0.27 * a.sin()];
                let bow = kit.part("slab", "wood", at, [0.15, 0.045, 0.045]);
                p.spawn(turned(bow, Quat::from_rotation_y(FRAC_PI_2 - a)));
            }
            p.spawn(kit.part("ball", "cream", [0.0, -0.12, 0.95], [0.23, 0.17, 0.23]));
        }
        Kind::Pole => {
            pole(-0.9, 1.3, 0.085, "wood");
            pole(1.3, long(tool), 0.05, "wood");
            p.spawn(kit.part("slab", "cream", [0.0, 0.0, 1.3], [0.1, 0.1, 0.08]));
        }
        _ => {
            pole(-0.3, 0.9, 0.07, "wood");
            pole(0.9, long(tool), 0.035, "wood");
            p.spawn(kit.part("slab", "crimson", [0.0, 0.0, 0.9], [0.085, 0.085, 0.07]));
            p.spawn(kit.part("slab", "straw", [0.0, 0.0, -0.12], [0.1, 0.1, 0.34]));
        }
    }
}

/// The basket on the back, with what sticks out of it, or the tin on the belt.
pub fn worn(p: &mut ChildSpawnerCommands, kit: &Kit, what: Kind, full: bool) {
    if what == Kind::Bait {
        p.spawn(kit.part("stick", "steel", [0.17, 0.78, 0.25], [0.13, 0.05, 0.13]));
        p.spawn(kit.part("stick", "crimson", [0.17, 0.83, 0.25], [0.14, 0.012, 0.14]));
        return;
    }
    p.spawn(kit.part("stick", "straw", [-0.1, 1.06, -0.37], [0.42, 0.2, 0.3]));
    for y in [0.9, 1.07, 1.24] {
        p.spawn(kit.part("stick", "wood", [-0.1, y, -0.37], [0.44, 0.018, 0.32]));
    }
    let strap = kit.part("slab", "wood", [0.0, 1.14, 0.235], [0.07, 0.62, 0.03]);
    p.spawn(turned(strap, Quat::from_rotation_z(0.7)));
    if full {
        for (x, paint, lean) in
            [(-0.2, "steel", 0.3), (-0.06, "green", -0.15), (0.03, "navy", -0.5)]
        {
            let tail = kit.part("ball", paint, [x, 1.36, -0.37], [0.045, 0.16, 0.03]);
            p.spawn(turned(tail, Quat::from_rotation_z(lean)));
            let fin = kit.part("cone", paint, [x - 0.17 * lean, 1.5, -0.37], [0.14, 0.12, 0.03]);
            p.spawn(turned(fin, Quat::from_rotation_z(PI + lean)));
        }
    }
}

/// A fish looking up, with its mouth where the line ends.
fn fish(p: &mut ChildSpawnerCommands, kit: &Kit, f: &Fish) {
    let (back, belly, fin) = match f.id.as_str() {
        "reedback" => ("green", "cream", "green"),
        "mudwhisker" => ("wood", "tan", "dark"),
        "duskperch" => ("navy", "teal", "fire"),
        "leaper" => ("steel", "cream", "crimson"),
        "glasseel" => ("steel", "bone", "bone"),
        "lanternfish" => ("violet", "fire", "gold"),
        "bellcarp" => ("gold", "straw", "gold"),
        "frog" => ("green", "straw", "green"),
        _ => ("steel", "bone", "steel"),
    };
    // A little larger than life, so that one can see what it is.
    let l = (f.long() / 100.0 * 1.5).max(0.18);
    if f.id == "frog" {
        p.spawn(kit.part("ball", back, [0.0, -l * 0.5, 0.0], [l * 0.42, l * 0.5, l * 0.3]));
        p.spawn(kit.part("ball", belly, [0.0, -l * 0.55, l * 0.1], [l * 0.34, l * 0.4, l * 0.24]));
        for s in [-1.0, 1.0] {
            p.spawn(kit.part("dot", back, [s * l * 0.2, -0.02, l * 0.1], [l * 0.13; 3]));
            p.spawn(kit.part("dot", "dark", [s * l * 0.2, 0.0, l * 0.22], [l * 0.06; 3]));
            let leg =
                kit.part("pill", back, [s * l * 0.42, -l, 0.0], [l * 0.16, l * 0.28, l * 0.16]);
            p.spawn(turned(leg, Quat::from_rotation_z(s * 0.3)));
        }
        return;
    }
    let slim = match f.id.as_str() {
        "glasseel" => 0.06,
        "bellcarp" | "mudwhisker" => 0.19,
        _ => 0.14,
    };
    p.spawn(kit.part("ball", back, [0.0, -l * 0.45, 0.0], [l * slim * 0.7, l * 0.46, l * slim]));
    let under = [l * slim * 0.6, l * 0.36, l * slim * 0.75];
    p.spawn(kit.part("ball", belly, [0.0, -l * 0.43, l * slim * 0.4], under));
    let tail = kit.part("cone", fin, [0.0, -l * 0.98, 0.0], [l * 0.05, l * 0.24, l * 0.34]);
    p.spawn(tail);
    let top = kit.part("cone", fin, [0.0, -l * 0.45, -l * slim], [l * 0.04, l * 0.2, l * 0.26]);
    p.spawn(turned(top, Quat::from_rotation_x(-FRAC_PI_2)));
    for s in [-1.0, 1.0] {
        let eye = [s * l * slim * 0.5, -l * 0.14, l * slim * 0.35];
        p.spawn(kit.part("dot", "bone", eye, [l * 0.035; 3]));
        p.spawn(kit.part("dot", "dark", [eye[0] * 1.35, eye[1], eye[2]], [l * 0.02; 3]));
    }
}

/// Something that is no fish.
fn find(p: &mut ChildSpawnerCommands, kit: &Kit) {
    p.spawn(kit.part("slab", "wood", [0.0, -0.2, 0.0], [0.17, 0.36, 0.17]));
    p.spawn(kit.part("ball", "wood", [0.0, -0.4, 0.1], [0.11, 0.09, 0.2]));
    p.spawn(kit.part("ball", "green", [0.05, -0.1, 0.08], [0.06, 0.13, 0.03]));
}

#[derive(Resource, Default)]
struct Tackle {
    /// The line in two halves, the float, and what hangs there, by its number.
    parts: Option<([Entity; 2], Entity)>,
    shown: Option<Entity>,
    /// How far the float still dips, and where it is.
    dip: f32,
    at: Vec3,
    raise: f32,
}

/// How the arm is held while fishing: `turn` and `raise`, as for any blow.
pub fn pose(now: &Now, tool: Kind, facing: rpg_core::math::V2) -> (f32, f32) {
    let net = tool == Kind::Net;
    match *now {
        Now::Swing { t } => (0.15, if net { 0.4 } else { 0.7 + 1.7 * t.min(1.0) }),
        Now::Wait { .. } => (0.0, if net { -0.55 } else { 0.45 }),
        Now::Bite { .. } => (0.0, if net { -0.6 } else { 0.25 }),
        Now::Pull { way, t, .. } => {
            // The tip follows the fish, and the player leans the other way.
            let side = way.x * -facing.y + way.y * facing.x;
            (-0.6 * side, 0.75 + 0.06 * (t * 40.0).sin())
        }
        Now::Show { .. } => (-0.25, if net { 0.5 } else { 1.05 }),
    }
}

fn draw_line(
    mut commands: Commands,
    kit: Res<Kit>,
    game: Res<Game>,
    time: Res<Time>,
    mut tackle: ResMut<Tackle>,
    mut parts: Query<(&mut Transform, &mut Visibility)>,
) {
    let (w, dt) = (&game.rules, time.delta_secs());
    let t = &mut *tackle;
    let &mut (line, float) = t.parts.get_or_insert_with(|| {
        let mut thread = || {
            commands.spawn((kit.part("stick", "bone", [0.0; 3], [0.0; 3]), Visibility::Hidden)).id()
        };
        let line = [thread(), thread()];
        let float = (Transform::default(), Visibility::Hidden);
        let mut float = commands.spawn(float);
        float.with_children(|p| {
            p.spawn(kit.part("dot", "crimson", [0.0, 0.07, 0.0], [0.09, 0.1, 0.09]));
            p.spawn(kit.part("dot", "cream", [0.0, 0.0, 0.0], [0.085, 0.07, 0.085]));
            p.spawn(kit.part("stick", "dark", [0.0, 0.2, 0.0], [0.02, 0.06, 0.02]));
        });
        (line, float.id())
    });
    for e in &game.events {
        if let Event::Fishing { sign: Sign::Nod | Sign::Tug, .. } = e {
            t.dip = 1.0;
        }
    }
    t.dip = (t.dip - dt * 3.0).max(0.0);
    let tool = w.hero.tool.as_ref().map(|i| i.kind);
    let all = [line[0], line[1], float];
    let (Some(l), Some(tool)) = (&w.line, tool) else {
        for e in all {
            if let Ok((_, mut v)) = parts.get_mut(e) {
                v.set_if_neq(Visibility::Hidden);
            }
        }
        if let Some(e) = t.shown.take() {
            commands.entity(e).despawn();
        }
        t.at = Vec3::ZERO;
        return;
    };
    let b = &w.body;
    let (turn, raise) = pose(&l.now, tool, b.facing);
    t.raise += (raise - t.raise) * (1.0 - (-14.0 * dt).exp());
    let arm = Quat::from_rotation_y(turn) * Quat::from_rotation_x(-t.raise);
    let tip = Vec3::new(0.36, 0.85, 0.1) + arm * (Vec3::Z * long(tool));
    let tip = ground(b.at) + yaw(b.facing) * tip;
    let net = tool == Kind::Net;
    let show = matches!(l.now, Now::Show { .. });
    let water = |p: rpg_core::math::V2| Vec3::new(p.x, w.land().high(p) + 0.02, p.y);
    let clock = time.elapsed_secs();
    let goal = match l.now {
        Now::Swing { .. } | Now::Show { .. } => tip - Vec3::Y * if net { 0.0 } else { 0.7 },
        Now::Wait { .. } => water(l.at) + Vec3::Y * (0.02 * (clock * 2.1).sin() - 0.09 * t.dip),
        Now::Bite { .. } => water(l.at) - Vec3::Y * (0.2 + 0.05 * (clock * 30.0).sin()),
        Now::Pull { way, t, .. } => water(l.at + way * (0.3 + 1.1 * t)) - Vec3::Y * 0.22,
    };
    t.at = if t.at == Vec3::ZERO { goal } else { t.at.lerp(goal, 1.0 - (-9.0 * dt).exp()) };
    if let Ok((mut m, mut v)) = parts.get_mut(float) {
        m.translation = t.at;
        m.rotation = Quat::from_rotation_z(0.5 * t.dip);
        // The long pole has only a cord, and a net has neither.
        let seen = tool == Kind::Rod && !show;
        v.set_if_neq(if seen { Visibility::Inherited } else { Visibility::Hidden });
    }
    // The line hangs a little, unless something pulls at it.
    let tight = !matches!(l.now, Now::Wait { .. });
    let middle = (tip + t.at) / 2.0 - Vec3::Y * if tight { 0.0 } else { 0.25 };
    for (e, (a, z)) in line.into_iter().zip([(tip, middle), (middle, t.at)]) {
        if let Ok((mut m, mut v)) = parts.get_mut(e) {
            v.set_if_neq(if net { Visibility::Hidden } else { Visibility::Inherited });
            m.translation = (a + z) / 2.0;
            m.rotation = Quat::from_rotation_arc(Vec3::Y, (z - a).normalize_or(Vec3::Y));
            m.scale = Vec3::new(0.018, a.distance(z) / 2.0, 0.018);
        }
    }
    if show && t.shown.is_none() {
        let held = commands.spawn((Transform::from_translation(t.at), Visibility::default()));
        let mut held = held;
        held.with_children(|p| match l.prey() {
            Some(f) => fish(p, &kit, f),
            None => find(p, &kit),
        });
        t.shown = Some(held.id());
    }
    if let Some((mut m, _)) = t.shown.and_then(|e| parts.get_mut(e).ok()) {
        m.translation = t.at + if net { Vec3::Y * 0.35 } else { Vec3::ZERO };
        // It is still quite awake.
        m.rotation = yaw(b.facing) * Quat::from_rotation_z(0.35 * (clock * 14.0).sin());
    }
}
