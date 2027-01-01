//! The edge of every place: what the people there have built around themselves, and the
//! tall stone gateways at the ends of the roads, which are the only way on.
//!
//! In a gateway one sees where it leads, far away. While nobody has told the way,
//! mist lies over it. `LOOKS` at the end of this file says what each boundary is made of.

use crate::Game;
use crate::actors::Kit;
use crate::bridge::with;
use crate::look::{BlobMaterial, Look, Paint, sheet, smooth};
use crate::look::{Plain, Put};
use crate::places::Shapes;
use crate::ripples::Ripples;
use crate::stage::Stands;
use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
use rpg_core::land::{Exit, Land, MEADOW};
use rpg_core::math::{Rng, V2, v2};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub struct EdgesPlugin;

impl Plugin for EdgesPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "gate.wesl");
        app.add_plugins(MaterialPlugin::<GateMaterial>::default())
            .add_systems(Update, (surround.after(crate::places::raise), open_gates));
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct GateMaterial {
    #[uniform(0)]
    gate: [Vec4; 5],
    #[texture(1)]
    #[sampler(2)]
    picture: Option<Handle<Image>>,
    #[texture(3)]
    #[sampler(4)]
    noise: Handle<Image>,
}

impl Material for GateMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://rpg_app/gate.wesl".into()
    }

    fn specialize(
        _: &bevy::pbr::MaterialPipeline,
        pipeline: &mut bevy::render::render_resource::RenderPipelineDescriptor,
        _: &bevy::mesh::MeshVertexBufferLayoutRef,
        _: bevy::pbr::MaterialPipelineKey<Self>,
    ) -> Result<(), bevy::render::render_resource::SpecializedMeshPipelineError> {
        // One also comes through from behind.
        pipeline.primitive.cull_mode = None;
        Ok(())
    }
}

/// Goes with the place it stands around.
#[derive(Component)]
struct Around;

#[derive(Component)]
struct Gate {
    exit: usize,
    /// Which way it faces in 3D, and how far it turns to the camera in 2.5D.
    yaw: f32,
    lean: f32,
    paint: Handle<GateMaterial>,
    mist: f32,
}

/// Half the width of the opening, and where the arch begins.
const HALF: f32 = 1.75;
const SPRING: f32 = 3.3;
/// Half the gap in a boundary.
const GAP: f32 = 3.0;

/// The opening itself: straight sides and a round top.
fn opening() -> Mesh {
    let rim = (0..=16).map(|i| {
        let (s, c) = (i as f32 / 16.0 * PI).sin_cos();
        Vec2::new(c * HALF, SPRING + s * HALF)
    });
    let rim: Vec<Vec2> = rim.chain([Vec2::new(-HALF, -0.3), Vec2::new(HALF, -0.3)]).collect();
    let tall = SPRING + HALF;
    let middle = Vec2::new(0.0, tall * 0.5);
    let all: Vec<Vec2> = std::iter::once(middle).chain(rim).collect();
    let count = all.len() as u32 - 1;
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Z; all.len()])
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_UV_0,
            all.iter()
                .map(|p| [p.x / HALF * 0.5 + 0.5, 1.0 - (p.y + 0.3) / (tall + 0.3)])
                .collect::<Vec<_>>(),
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_POSITION,
            all.iter().map(|p| p.extend(0.0)).collect::<Vec<_>>(),
        )
        .with_inserted_indices(Indices::U32(
            (0..count).flat_map(|i| [0, i + 1, (i + 1) % count + 1]).collect(),
        ))
}

/// Which way leads out at this end: straight over the edge it lies nearest to.
fn outward(land: &Land, e: &Exit) -> V2 {
    let off = e.at - land.mid;
    if off.x.abs() / land.half.x > off.y.abs() / land.half.y {
        v2(off.x.signum(), 0.0)
    } else {
        v2(0.0, off.y.signum())
    }
}

/// Puts shapes of one place together.
struct Mason<'a> {
    kit: &'a Kit,
    shapes: &'a Shapes,
    /// The paint of the nearest trees.
    leaf: Handle<BlobMaterial>,
    glass: &'a Handle<Plain>,
    ripples: &'a Ripples,
}

impl Mason<'_> {
    fn put(
        &self,
        p: &mut ChildSpawnerCommands,
        mesh: &str,
        paint: &str,
        at: [f32; 3],
        size: [f32; 3],
        q: Quat,
    ) {
        let mesh = match mesh {
            "block" => self.shapes.block.clone(),
            "stone" => self.shapes.stone.clone(),
            "trunk" => self.shapes.trunk.clone(),
            "bush" => self.shapes.bush.clone(),
            "leaves" => self.shapes.leaves.clone(),
            "crown" => self.shapes.crowns[1].clone(),
            "board" => self.shapes.parts[crate::places::BOARD].clone(),
            "roof" => self.shapes.parts[2].clone(),
            "hull" => self.shapes.parts[11].clone(),
            "flag" => self.shapes.parts[13].clone(),
            "wheel" => self.shapes.parts[8].clone(),
            // A hedge keeps its leaves.
            "slab" if paint != "leaf" => self.shapes.slab.clone(),
            other => self.kit.mesh(other),
        };
        let place = Transform { translation: at.into(), rotation: q, scale: size.into() };
        if paint == "glass" {
            p.spawn((Mesh3d(mesh), MeshMaterial3d(self.glass.clone()), place, NotShadowCaster));
            return;
        }
        let paint = if paint == "leaf" { self.leaf.clone() } else { self.kit.paint(paint) };
        p.spawn((Mesh3d(mesh), MeshMaterial3d(paint), place));
    }

    /// A thin stick from one point to another.
    fn line(&self, p: &mut ChildSpawnerCommands, paint: &str, a: [f32; 3], b: [f32; 3], r: f32) {
        let (a, b): (Vec3, Vec3) = (a.into(), b.into());
        let q = Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or(Vec3::Y));
        let size = [r * 2.0, a.distance(b) * 0.5, r * 2.0];
        self.put(p, "stick", paint, ((a + b) / 2.0).into(), size, q);
    }

    fn gateway(&self, p: &mut ChildSpawnerCommands, look: &str, rng: &mut Rng) {
        let none = Quat::IDENTITY;
        for side in [-1.0, 1.0] {
            for i in 0..4 {
                let wide = 1.0 + 0.12 * (rng.unit() - 0.5);
                let at = [side * (HALF + 0.42), 0.42 + 0.84 * i as f32, 0.0];
                let q = Quat::from_rotation_y(0.10 * (rng.unit() - 0.5));
                self.put(p, "block", "stone", at, [wide, 0.86, 1.15 * wide], q);
            }
            self.put(p, "stone", "stone", [side * 2.5, 0.1, 0.5], [0.7, 0.45, 0.6], none);
        }
        for i in 0..9 {
            let a = (i as f32 + 0.5) / 9.0 * PI;
            let r = HALF + 0.42;
            let key = if i == 4 { 1.25 } else { 1.0 };
            let at = [a.cos() * r, SPRING + a.sin() * (r + 0.1 * (key - 1.0)), 0.0];
            let q = Quat::from_rotation_z(a - FRAC_PI_2);
            self.put(p, "block", "stone", at, [0.80, 0.90 * key, 1.05 * key], q);
        }
        match look {
            "overgrown" => {
                for i in 0..13 {
                    let a = PI * (i as f32 / 12.0);
                    let (x, y) = if i < 4 {
                        (HALF + 0.55, 0.4 + 0.9 * i as f32)
                    } else {
                        (a.cos() * (HALF + 0.55), SPRING + a.sin() * (HALF + 0.6))
                    };
                    let size = 0.34 + 0.22 * rng.unit();
                    self.put(p, "bush", "leaf", [x, y - 0.2, 0.45], [size, size * 1.3, 0.5], none);
                }
            }
            "devotable" => {
                for (i, x) in [-2.7, -2.35, 2.3, 2.62, 2.95].into_iter().enumerate() {
                    let tall = 0.16 + 0.07 * (i % 3) as f32;
                    let z = 0.9 + 0.12 * (i % 2) as f32;
                    self.put(
                        p,
                        "stick",
                        "cream",
                        [x, tall * 0.5, z],
                        [0.11, tall * 0.5, 0.11],
                        none,
                    );
                    self.put(p, "dot", "fire", [x, tall + 0.07, z], [0.035, 0.07, 0.035], none);
                }
                for (i, name) in ["crimson", "gold", "navy", "cream"].into_iter().enumerate() {
                    let x = [-2.3, -2.05, 2.1, 2.35][i];
                    let low = 2.1 - 0.25 * (i % 2) as f32;
                    self.line(p, name, [x, 3.3, 0.62], [x * 1.04, low, 0.66], 0.045);
                }
            }
            "forbidden" => {
                // Boards somebody nailed across it. One can push through between them.
                for (y, turn, wide) in [(1.0, 0.16, 4.6), (2.35, -0.22, 4.7), (3.7, 0.08, 4.3)] {
                    let q = Quat::from_rotation_z(turn);
                    self.put(p, "slab", "trunk", [0.0, y, 0.68], [wide, 0.24, 0.07], q);
                }
                self.put(
                    p,
                    "slab",
                    "navy",
                    [0.95, 3.9, 0.60],
                    [1.7, 1.5, 0.05],
                    Quat::from_rotation_z(0.10),
                );
            }
            _ => {}
        }
    }
}

/// What a step of a boundary knows: its number, where it is, how far it reaches, which
/// side it is on, and whether it has to stay low so that one can see over it.
struct Step<'a> {
    i: usize,
    at: V2,
    long: f32,
    south: bool,
    rng: &'a mut Rng,
}

type Build = fn(&Mason, &mut ChildSpawnerCommands, Step);

fn surround(
    mut commands: Commands,
    game: Res<Game>,
    kit: Option<Res<Kit>>,
    (shapes, ripples): (Res<Shapes>, Res<Ripples>),
    paint: Res<Paint>,
    mut standing: Local<Option<usize>>,
    old: Query<Entity, With<Around>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut plain: ResMut<Assets<Plain>>,
    mut gates: ResMut<Assets<GateMaterial>>,
) {
    let land = game.rules.land();
    let Some(kit) = kit else { return };
    if std::ptr::eq(land, *MEADOW) || *standing == Some(land.index()) {
        return;
    }
    *standing = Some(land.index());
    old.iter().for_each(|e| commands.entity(e).despawn());
    let glass = plain.put(StandardMaterial {
        base_color: Color::srgba(0.72, 0.90, 0.96, 0.28),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.08,
        reflectance: 0.9,
        ..default()
    });
    let leaf = land.drawn.trees.first().map_or(0, |t| t.1);
    let mason = Mason {
        kit: &kit,
        shapes: &shapes,
        leaf: paint.of_place(leaf),
        glass: &glass,
        ripples: &ripples,
    };
    let mut rng = Rng::new(0xED6E + land.index() as u32);

    let view = meshes.add(opening());
    for (exit, e) in land.exits.iter().enumerate() {
        let out = outward(land, e);
        // Both show the inside of the place their good side.
        let yaw = (-out.x).atan2(-out.y);
        let lean = if out.x == 0.0 { 0.0 } else { out.x * 0.95 };
        let material = gates.add(GateMaterial {
            gate: [
                Vec4::new(out.y, 0.0, -out.x, 1.0),
                Vec4::new(out.x, 0.0, out.y, 1.0),
                Vec4::ONE,
                Vec4::ONE,
                Vec4::ONE,
            ],
            picture: None,
            noise: paint.masks.clone(),
        });
        let road = if land.road { land.id.as_str() } else { e.to.as_str() };
        let look = ROADS.iter().find(|r| r.0 == road).map_or("", |r| r.1);
        commands.spawn((Stands(e.at + out * 1.0), Around)).with_children(|p| {
            let gate = Gate { exit, yaw, lean, paint: material.clone(), mist: 1.0 };
            p.spawn((
                gate,
                Transform::from_rotation(Quat::from_rotation_y(yaw)),
                Visibility::default(),
            ))
            .with_children(|p| {
                mason.gateway(p, look, &mut rng);
                p.spawn((
                    Mesh3d(view.clone()),
                    MeshMaterial3d(material),
                    NotShadowCaster,
                    NotShadowReceiver,
                ));
            });
        });
    }

    // Once around, just beyond where anybody can stand, with a gap for every road.
    let (pace, build) = LOOKS.iter().find(|l| l.0 == land.id).map_or((3.2, WILD), |l| (l.1, l.2));
    let half = land.half + v2(1.2, 1.2);
    let mut i = 0;
    for side in 0..4 {
        let along = [v2(1.0, 0.0), v2(0.0, 1.0), v2(-1.0, 0.0), v2(0.0, -1.0)][side];
        let out = v2(along.y, -along.x);
        let reach = if along.x == 0.0 { half.y } else { half.x };
        let edge = if along.x == 0.0 { half.x } else { half.y };
        let count = (2.0 * reach / pace).round().max(1.0);
        let long = 2.0 * reach / count;
        for k in 0..count as usize {
            i += 1;
            let spot = |k: f32| land.mid + out * edge + along * (long * (k + 0.5) - reach);
            let water = |at: V2| land.high(at) < -0.8 || land.wet(at);
            let at = spot(k as f32);
            let gap = land.exits.iter().any(|e| {
                let (gate, width) = (e.at - land.mid, GAP + long * 0.5);
                (gate - (at - land.mid)).dot(along).abs() < width
                    && (gate - (at - land.mid)).dot(out).abs() < 6.0
            });
            // Water and cliffs are a boundary of their own.
            if gap || water(at) {
                continue;
            }
            let step = Step { i, at: at - land.mid, long, south: side == 2, rng: &mut rng };
            let yaw = along.x.atan2(along.y) - FRAC_PI_2;
            commands.spawn((Stands(at), Around)).with_children(|p| {
                // Local x runs along the boundary, and z points into the place.
                let turn = Transform::from_rotation(Quat::from_rotation_y(yaw));
                p.spawn((turn, Visibility::default())).with_children(|p| {
                    build(&mason, p, step);
                    for side in [-1.0, 1.0] {
                        let out = spot(k as f32 + side * 1.6);
                        let deep = land.high(out) - land.high(at);
                        if water(spot(k as f32 + side)) && land.high(out) < -0.5 {
                            finish(&mason, p, long, side, deep, side > 0.0);
                        }
                    }
                });
            });
        }
    }
}

/// Lets the mist go when a way is known, and turns the gateways where one looks from above.
/// How much mist lies over a town to which nobody has told the way.
const VEILED: f32 = 0.4;

fn open_gates(
    game: Res<Game>,
    look: Res<Look>,
    time: Res<Time>,
    mut seen: Local<HashMap<usize, Handle<Image>>>,
    mut last: Local<usize>,
    mut asked: Local<f32>,
    mut images: ResMut<Assets<Image>>,
    mut paints: ResMut<Assets<GateMaterial>>,
    mut gates: Query<(&mut Gate, &mut Transform)>,
) {
    let land = game.rules.land();
    for (place, wide, pixels) in with(|b| std::mem::take(&mut b.gates)) {
        seen.insert(place, images.add(sheet(wide, pixels)));
    }
    let needed = |to: &usize| land.exits.iter().any(|e| index(e) == *to);
    // What the next place needs arrives before the player does, so old paintings go only then.
    // The test level has no gateways, and whoever comes back from it still needs theirs.
    if *last != land.index() && !land.exits.is_empty() {
        *last = land.index();
        seen.retain(|to, _| needed(to));
    }
    // Whatever became of a painting: nobody has to look into a white gateway for long.
    *asked -= time.delta_secs();
    if *asked <= 0.0 {
        *asked = 2.0;
        let missing = land.exits.iter().map(index).filter(|to| !seen.contains_key(to));
        let notes: Vec<_> = missing
            .map(|to| format!(r#"{{"k":"gateway","place":{},"to":{to}}}"#, land.index()))
            .collect();
        with(|b| b.notes.extend(notes));
    }
    let above = 1.0 - smooth(look.deep);
    for (mut gate, mut at) in &mut gates {
        let Some(e) = land.exits.get(gate.exit) else { continue };
        let yaw = gate.yaw + gate.lean * above * (1.0 - look.flat);
        at.rotation = Quat::from_rotation_y(yaw);
        let picture = seen.get(&index(e));
        // The town can always be made out. Mist lies over it until somebody has told the way.
        let known = land.road || game.rules.knows(&e.to);
        let goal = match picture {
            Some(_) if known => 0.0,
            Some(_) => VEILED,
            None => 1.0,
        };
        let step = if look.calm { 1.0 } else { time.delta_secs() * 0.5 };
        let mist = gate.mist + (goal - gate.mist).clamp(-step, step);
        let (s, c) = yaw.sin_cos();
        let light = look.light.sun * 0.55 + look.light.shade * 0.35;
        let now = [
            Vec4::new(c, 0.0, -s, smooth(mist)),
            Vec4::new(-s, 0.0, -c, if look.calm { 0.0 } else { 1.0 }),
            light.extend(1.0),
            look.light.sun.extend(look.airy() * (1.0 - smooth(look.flat))),
            look.light.shade.extend(look.blurs_from()),
        ];
        gate.mist = mist;
        let changed =
            paints.get(&gate.paint).is_some_and(|p| p.gate != now || p.picture.as_ref() != picture);
        if changed && let Some(mut p) = paints.get_mut(&gate.paint) {
            (p.gate, p.picture) = (now, picture.cloned());
        }
    }
}

fn index(e: &Exit) -> usize {
    Land::named(&e.to).map_or(0, Land::index)
}

const NONE: Quat = Quat::IDENTITY;

fn hedge(m: &Mason, p: &mut ChildSpawnerCommands, s: &Step, tall: f32) {
    m.put(p, "slab", "leaf", [0.0, tall * 0.5, 0.0], [s.long * 1.06, tall, 0.95], NONE);
}

fn rails(m: &Mason, p: &mut ChildSpawnerCommands, s: &Step, paint: &str, heights: &[f32]) {
    let end = s.long * 0.5;
    let top = heights.iter().copied().fold(0.0, f32::max) + 0.14;
    m.line(p, paint, [-end, 0.0, 0.0], [-end, top, 0.0], 0.07);
    for &y in heights {
        m.line(p, paint, [-end, y, 0.0], [end, y, 0.0], 0.05);
    }
}

/// Where a boundary meets water it does not simply stop. On one bank it runs out into a
/// small pier, on the other its last rails come down to the ground. `side` is where the
/// water lies, and `deep` how far below the ground here.
fn finish(m: &Mason, p: &mut ChildSpawnerCommands, s: f32, side: f32, deep: f32, pier: bool) {
    let end = s * 0.5 * side;
    let x = |d: f32| end + d * side;
    let post = |p: &mut ChildSpawnerCommands, d: f32, z: f32, low: f32, top: f32| {
        m.put(p, "board", "wood", [x(d), (low + top) / 2.0, z], [0.17, top - low, 0.17], NONE);
    };
    let rail = |p: &mut ChildSpawnerCommands, a: [f32; 3], b: [f32; 3]| {
        m.line(p, "wood", [x(a[0]), a[1], a[2]], [x(b[0]), b[1], b[2]], 0.055);
    };
    post(p, 0.0, 0.0, -0.3, 1.25);
    if !pier {
        rail(p, [0.0, 1.05, 0.0], [1.5, -0.1, 0.0]);
        rail(p, [0.0, 0.6, 0.0], [0.9, -0.1, 0.0]);
        return;
    }
    const LONG: f32 = 5.2;
    let deck = (deep + 0.55).clamp(0.1, 0.35);
    for z in [0.62, 2.0] {
        rail(p, [0.0, 1.05, 0.0], [1.3, deck + 0.9, z]);
    }
    for i in 0..13 {
        let d = (i as f32 + 0.5) * LONG / 13.0;
        m.put(p, "board", "trunk", [x(d), deck, 1.3], [LONG / 13.0 * 0.95, 0.1, 1.7], NONE);
    }
    for z in [0.5, 2.1] {
        let q = Quat::from_rotation_y(FRAC_PI_2);
        m.put(p, "board", "wood", [x(LONG * 0.5), deck - 0.1, z], [0.12, 0.18, LONG], q);
        for d in [1.3, 3.1, 4.95] {
            post(p, d, z, deep - 0.7, deck + if d > 4.0 { 0.55 } else { 0.95 });
            if d + 0.4 > LONG || deep < -0.4 {
                m.ripples.around(p, Vec3::new(x(d), deep + 0.1, z), 0.36);
            }
        }
        rail(p, [1.3, deck + 0.9, z], [3.1, deck + 0.9, z]);
    }
}

/// Side by side, with a little air between them.
fn boards(m: &Mason, p: &mut ChildSpawnerCommands, s: &Step, paint: &str, tall: f32, n: usize) {
    let wide = s.long / n as f32;
    for k in 0..n {
        let x = (k as f32 + 0.5) * wide - s.long * 0.5;
        m.put(p, "slab", paint, [x, tall * 0.5, 0.0], [wide * 0.88, tall, 0.10], NONE);
    }
}

/// What closes a road: bushes, boulders and bits of fence, and no gap between them.
const WILD: Build = |m, p, s| {
    let turn = Quat::from_rotation_y(s.rng.unit() * TAU);
    let big = 0.9 + 0.5 * s.rng.unit();
    match (s.i + (s.rng.unit() * 2.0) as usize) % 4 {
        0 => {
            m.put(p, "stone", "stone", [0.0, 0.5, 0.0], [1.5 * big, 1.1 * big, 1.2], turn);
            m.put(p, "stone", "stone", [1.3, 0.25, 0.5], [0.7, 0.5 * big, 0.6], turn);
        }
        1 => rails(m, p, &s, "trunk", &[0.55, 1.0]),
        _ => {
            for (x, z) in [(-0.9, 0.0), (0.8, 0.25)] {
                let size = 1.9 * big;
                m.put(p, "bush", "leaf", [x, 0.0, z], [size, size * 0.9, size], turn);
            }
        }
    }
};

/// How each boundary is built: the town, the length of one step in metres, and the step.
const LOOKS: [(&str, f32, Build); 25] = [
    ("noonstead", 4.0, |m, p, s| {
        hedge(m, p, &s, 1.0);
        m.line(p, "wood", [s.long * 0.5, 0.0, 0.1], [s.long * 0.5, 1.45, 0.1], 0.06);
        m.put(p, "cone", "gold", [s.long * 0.5, 1.50, 0.1], [0.24, 0.26, 0.24], NONE);
    }),
    ("honeyfold", 2.6, |m, p, s| match s.i % 3 {
        0 => {
            m.put(p, "slab", "wood", [-0.6, 0.5, 0.0], [1.1, 1.0, 1.0], NONE);
            m.put(p, "slab", "wood", [0.6, 0.45, 0.0], [1.1, 0.9, 1.0], NONE);
            m.put(p, "slab", "wood", [0.0, 1.35, 0.0], [1.0, 0.8, 0.9], NONE);
            for x in [-0.25, 0.0, 0.25] {
                m.put(p, "dot", "crimson", [x, 1.80, 0.1], [0.14; 3], NONE);
            }
        }
        1 => {
            let q = Quat::from_rotation_z(FRAC_PI_2);
            m.put(p, "pill", "straw", [0.0, 0.55, 0.0], [1.15, 1.25, 1.15], q);
            m.put(p, "pill", "straw", [0.0, 1.45, 0.0], [0.95, 0.95, 0.95], q);
        }
        _ => {
            m.put(p, "trunk", "trunk", [0.0, 0.8, 0.0], [0.8, 0.9, 0.8], NONE);
            m.put(p, "leaves", "leaf", [0.0, 2.2, 0.0], [1.35, 1.1, 1.1], NONE);
            for (x, y) in [(-0.6, 1.9), (0.1, 2.3), (0.7, 2.0), (0.3, 1.6)] {
                m.put(p, "dot", "crimson", [x, y, 1.0], [0.11; 3], NONE);
            }
        }
    }),
    ("highbrook", 4.0, |m, p, s| {
        // One stretch of it is thicker than the rest.
        let deep = if s.at.x < 0.0 && (4.0..14.0).contains(&s.at.y) { 1.9 } else { 0.55 };
        m.put(p, "block", "cream", [0.0, 0.55, 0.0], [s.long * 1.01, 1.1, deep], NONE);
        m.put(p, "slab", "navy", [0.0, 1.14, 0.0], [s.long * 1.01, 0.12, deep + 0.14], NONE);
    }),
    ("plumb", 3.0, |m, p, s| {
        boards(m, p, &s, "tan", 1.3, 4);
        if s.i == 20 {
            m.put(p, "slab", "navy", [0.375, 0.65, 0.05], [0.66, 1.3, 0.05], NONE);
        }
    }),
    ("ashmere", 3.4, |m, p, s| {
        hedge(m, p, &s, if s.south { 1.3 } else { 1.9 });
        if s.i.is_multiple_of(5) {
            m.put(p, "slab", "wood", [0.0, 0.48, 0.75], [1.9, 0.09, 0.5], NONE);
            for x in [-0.75, 0.75] {
                m.put(p, "slab", "wood", [x, 0.24, 0.75], [0.12, 0.48, 0.42], NONE);
            }
        }
    }),
    ("marrowby", 3.0, |m, p, s| {
        if s.i.is_multiple_of(6) {
            // A gate, tied open.
            let (x, z) = (-s.long * 0.5, 1.3);
            m.line(p, "wood", [x, 0.0, 0.0], [x, 1.25, 0.0], 0.09);
            m.line(p, "wood", [-x, 0.0, 0.0], [-x, 1.25, 0.0], 0.09);
            for y in [0.35, 0.95] {
                m.line(p, "wood", [x, y, 0.0], [x + 0.25, y, z * 2.0], 0.05);
            }
            m.line(p, "wood", [x + 0.25, 0.2, z * 2.0], [x + 0.25, 1.1, z * 2.0], 0.05);
            m.line(p, "crimson", [x, 1.0, 0.0], [x + 0.02, 0.6, 0.2], 0.03);
        } else {
            rails(m, p, &s, "wood", &[0.4, 0.8]);
        }
    }),
    ("lowbrook", 3.0, |m, p, s| {
        rails(m, p, &s, "trunk", &[0.55, 1.05]);
        if s.i.is_multiple_of(5) {
            let q = Quat::from_rotation_z(0.25);
            m.put(p, "hull", "wood", [0.0, 0.1, -0.9], [2.6, 0.7, 1.0], q);
        }
    }),
    ("tenley", 27.0, |m, p, s| {
        let end = s.long * 0.5;
        m.line(p, "trunk", [0.0, 0.0, 0.0], [0.0, 2.5, 0.0], 0.10);
        m.line(p, "trunk", [0.0, 2.35, 0.0], [0.0, 2.35, 0.6], 0.05);
        if s.i != 7 {
            m.put(p, "slab", "dark", [0.0, 2.20, 0.6], [0.34, 0.06, 0.34], NONE);
            m.put(p, "dot", "fire", [0.0, 1.98, 0.6], [0.15, 0.20, 0.15], NONE);
            m.put(p, "slab", "dark", [0.0, 1.76, 0.6], [0.38, 0.06, 0.38], NONE);
        }
        for side in [-1.0, 1.0] {
            for k in 0..4 {
                let at = |k: usize| {
                    let t = k as f32 / 4.0;
                    [side * end * t, 1.9 - 1.1 * t * (2.0 - t), 0.0]
                };
                m.line(p, "straw", at(k), at(k + 1), 0.035);
            }
        }
        // The firs begin where the light ends.
        for k in 0..9 {
            let x = (k as f32 - 4.0) * 3.0;
            let big = 1.5 + 0.5 * s.rng.unit();
            m.put(p, "trunk", "trunk", [x, big, -3.0], [big, big, big], NONE);
            m.put(p, "crown", "leaf", [x, 0.0, -3.0], [big, big * 1.2, big], NONE);
        }
    }),
    ("mendwell", 1.9, |m, p, s| {
        let name = ["crimson", "teal", "gold", "navy", "cream", "violet", "green"][s.i * 5 % 7];
        let tilt = Quat::from_rotation_z(0.18 * (s.rng.unit() - 0.5));
        match s.i % 6 {
            0 => {
                m.put(p, "slab", name, [0.0, 0.95, 0.0], [1.2, 1.9, 0.09], tilt);
                m.put(p, "dot", "gold", [0.42, 0.95, 0.09], [0.06; 3], NONE);
            }
            1 => {
                let q = Quat::from_rotation_x(FRAC_PI_2);
                m.put(p, "wheel", "wood", [0.0, 0.85, 0.0], [0.85, 0.35, 0.85], q);
                for turn in [0.0, 1.05, 2.1] {
                    let (a, b) = (0.8 * f32::cos(turn), 0.8 * f32::sin(turn));
                    m.line(p, "wood", [-a, 0.85 - b, 0.0], [a, 0.85 + b, 0.0], 0.05);
                }
            }
            2 => {
                // The head of a bed.
                for x in [-0.7, 0.7] {
                    m.line(p, name, [x, 0.0, 0.0], [x, 1.5, 0.0], 0.08);
                }
                m.put(p, "slab", name, [0.0, 0.9, 0.0], [1.4, 0.8, 0.07], NONE);
            }
            3 if s.i.is_multiple_of(5) => {
                let q = Quat::from_rotation_z(FRAC_PI_2 - 0.15);
                m.put(p, "hull", name, [0.5, 1.2, 0.0], [2.6, 0.8, 1.1], q);
            }
            _ => {
                let tall = 1.1 + 0.5 * s.rng.unit();
                boards(m, p, &s, name, tall, 3);
                m.put(p, "slab", "wood", [0.0, 0.6, 0.08], [2.0, 0.16, 0.06], tilt);
            }
        }
    }),
    ("twain", 2.6, |m, p, s| {
        let name = if s.at.x < 0.0 { "navy" } else { "crimson" };
        // They do not quite meet.
        if s.at.x.abs() > 1.4 {
            boards(m, p, &s, name, if s.at.x < 0.0 { 1.3 } else { 1.5 }, 4);
        }
    }),
    ("merrin", 3.2, |m, p, s| {
        let tall = if s.south { 1.4 } else { 2.0 };
        hedge(m, p, &s, tall);
        for k in 0..9 {
            let x = (k as f32 / 8.0 - 0.5) * s.long;
            let y = tall * (0.25 + 0.7 * ((k * 5 % 9) as f32 / 8.0));
            let name = ["crimson", "cream", "violet", "gold"][(k + s.i) % 4];
            m.put(p, "ball", name, [x, y, 0.50], [0.17; 3], NONE);
        }
        for k in 0..4 {
            let x = (k as f32 + 0.5) / 4.0 * s.long - s.long * 0.5;
            m.put(p, "slab", "cream", [x, 0.42, 0.72], [0.10, 0.84, 0.05], NONE);
        }
    }),
    ("kingsrest", 2.4, |m, p, s| {
        for k in 0..4 {
            let x = (k as f32 + 0.5) * 0.6 - 1.2;
            let (a, b) = (0.45 * (s.rng.unit() - 0.5), 0.35 * (s.rng.unit() - 0.5));
            let tall = 1.7 + 0.5 * s.rng.unit();
            m.line(p, "trunk", [x, 0.0, 0.0], [x + a * tall, tall, b], 0.13);
            if k == 1 && s.i.is_multiple_of(2) {
                let q = Quat::from_rotation_z(-a);
                m.put(p, "slab", "bone", [x + a, 1.15, 0.22], [0.36, 0.46, 0.02], q);
            }
        }
    }),
    ("quayle", 1.9, |m, p, s| {
        let q = Quat::from_rotation_z(FRAC_PI_2 + 0.10 * (s.rng.unit() - 0.5));
        let name = ["wood", "navy", "trunk", "crimson", "teal"][s.i * 3 % 5];
        let tall = if s.south { 2.6 } else { 3.9 };
        m.put(p, "hull", name, [0.6, tall * 0.5, 0.0], [tall, 1.2, 1.8], q);
        // The name on it is painted over.
        m.put(p, "slab", "cream", [0.0, tall * 0.55, 0.62], [0.9, 0.3, 0.04], NONE);
    }),
    ("tangle", 2.8, |m, p, s| {
        let end = s.long * 0.5;
        m.put(p, "trunk", "trunk", [-end, 1.3, 0.0], [1.0, 1.6, 1.0], NONE);
        for k in 0..5 {
            let (a, b) = (0.3 + 1.9 * s.rng.unit(), 0.3 + 1.9 * s.rng.unit());
            let z = 0.10 * (k % 3) as f32;
            m.line(p, "green", [-end, a, z], [end, b, z], 0.06);
        }
        for k in 0..3 {
            let x = (k as f32 - 1.0) * 0.8;
            let y = 0.8 + 0.9 * s.rng.unit();
            m.put(p, "bush", "leaf", [x, y - 0.3, -0.1], [0.9, 0.7, 0.5], NONE);
            m.put(p, "slab", "bone", [x + 0.2, y, 0.34], [0.20, 0.26, 0.02], NONE);
        }
    }),
    ("ochrelle", 2.6, |m, p, s| {
        let end = s.long * 0.5;
        m.line(p, "wood", [-end, 0.0, 0.0], [-end, 2.3, 0.0], 0.07);
        if s.i.is_multiple_of(2) {
            let name = ["crimson", "gold", "teal"][s.i / 2 % 3];
            m.put(p, "pill", name, [0.0, 0.75, 0.0], [1.15, 0.72, 1.15], NONE);
            m.put(p, "dot", "bone", [0.0, 1.42, 0.0], [0.52, 0.09, 0.52], NONE);
        } else {
            let name = ["violet", "gold", "crimson", "green"][s.i / 2 % 4];
            m.put(p, "slab", name, [0.0, 1.35, 0.0], [s.long * 0.96, 1.3, 0.05], NONE);
        }
    }),
    ("sevenbridge", 3.2, |m, p, s| {
        rails(m, p, &s, "cream", &[0.5, 0.95]);
        if s.i.is_multiple_of(4) {
            m.line(p, "wood", [0.3, 0.0, 0.3], [0.3, 1.3, 0.3], 0.05);
            m.put(p, "slab", "bone", [0.3, 1.35, 0.34], [0.8, 0.42, 0.05], NONE);
        }
    }),
    ("mirrim", 4.0, |m, p, s| {
        let name = ["crimson", "teal", "gold", "violet", "navy"][s.i % 5];
        let lean = 0.3 * (s.rng.unit() - 0.5);
        m.line(p, "wood", [0.0, 0.0, 0.0], [lean, 3.0, 0.0], 0.05);
        m.put(p, "cone", "steel", [lean * 1.04, 3.12, 0.0], [0.12, 0.3, 0.12], NONE);
        let q = Quat::from_rotation_z(-FRAC_PI_2);
        m.put(p, "flag", name, [lean + 0.62, 2.55, 0.0], [0.42, 1.2, 0.05], q);
        if s.i.is_multiple_of(3) {
            m.put(p, "stone", "stone", [1.7, 0.1, 0.2], [0.5, 0.35, 0.45], NONE);
        }
    }),
    ("sift", 9.0, |m, p, s| {
        let end = s.long * 0.5;
        m.put(p, "slab", "wood", [0.0, 0.95, -0.6], [3.4, 1.4, 2.0], NONE);
        m.put(p, "roof", "crimson", [0.0, 1.62, -0.6], [4.0, 1.1, 2.6], NONE);
        m.put(p, "slab", "dark", [0.0, 0.85, 0.42], [0.7, 1.1, 0.06], NONE);
        for z in [-1.4, 0.2] {
            m.line(p, "trunk", [-2.2, 0.12, z], [2.1, 0.12, z], 0.10);
            m.line(p, "trunk", [2.1, 0.12, z], [2.6, 0.55, z], 0.09);
        }
        for side in [-1.0, 1.0] {
            m.line(p, "straw", [side * 1.7, 1.0, 0.1], [side * end, 0.55, 0.1], 0.045);
        }
    }),
    ("cupfall", 1.5, |m, p, s| {
        for k in 0..2 {
            let x = (k as f32 - 0.5) * 0.7;
            m.put(p, "bush", "leaf", [x, 0.0, -0.3], [0.9, 0.45, 0.8], NONE);
        }
        let tall = 0.75 + 0.25 * s.rng.unit();
        m.line(p, "wood", [0.0, 0.0, 0.25], [0.0, tall, 0.25], 0.03);
        m.put(p, "cone", "cream", [0.0, tall + 0.05, 0.25], [0.30, 0.34, 0.30], NONE);
    }),
    ("rootover", 9.0, |m, p, s| {
        let r = if s.south { 1.0 } else { 1.7 } * (0.9 + 0.2 * s.rng.unit());
        let q =
            Quat::from_rotation_y(0.07 * (s.rng.unit() - 0.5)) * Quat::from_rotation_z(FRAC_PI_2);
        m.put(p, "pill", "trunk", [0.0, r * 0.85, -r * 0.5], [r * 2.0, s.long * 0.53, r * 2.0], q);
        for _ in 0..3 {
            let x = (s.rng.unit() - 0.5) * s.long * 0.8;
            let up = r * 1.9 + 0.8 * s.rng.unit();
            m.line(p, "trunk", [x, r, -r * 0.5], [x + 0.9, up, 0.2], 0.12);
        }
    }),
    ("eavesdeep", 1.7, |m, p, s| {
        let big = 1.7 + 0.5 * s.rng.unit();
        m.put(p, "trunk", "trunk", [0.0, big * 0.9, 0.0], [big * 1.3, big, big * 1.3], NONE);
        m.put(p, "crown", "leaf", [0.0, 0.5, -0.5], [big, big * 1.3, big], NONE);
        for _ in 0..2 {
            let (x, y) = (0.8 * (s.rng.unit() - 0.5), 0.9 + 1.4 * s.rng.unit());
            for side in [-0.08, 0.08] {
                m.put(p, "dot", "fire", [x + side, y, 0.50], [0.045, 0.06, 0.03], NONE);
            }
        }
    }),
    ("oldthanks", 3.0, |m, p, s| match s.i % 4 {
        0 => {
            m.put(p, "block", "stone", [0.0, 0.5, 0.0], [1.7, 1.0, 1.5], NONE);
            m.put(
                p,
                "block",
                "stone",
                [0.0, 1.2, 0.0],
                [1.2, 0.5, 1.1],
                Quat::from_rotation_y(0.2),
            );
        }
        _ => {
            let rows = 1 + (s.rng.unit() * 2.6) as usize;
            for y in 0..rows {
                for k in 0..2 {
                    let x = (k as f32 - 0.5) * 1.5 + 0.35 * (y % 2) as f32;
                    let at = [x, 0.35 + 0.66 * y as f32, 0.0];
                    m.put(p, "block", "stone", at, [1.46, 0.66, 0.9], NONE);
                }
            }
        }
    }),
    ("goldmere", 3.0, |m, p, s| {
        let tall = if s.south { 2.2 } else { 4.4 };
        let end = s.long * 0.5;
        m.line(p, "gold", [-end, 0.0, 0.0], [-end, tall, 0.0], 0.07);
        for y in [0.1, tall] {
            m.line(p, "gold", [-end, y, 0.0], [end, y, 0.0], 0.05);
        }
        // One of them is frosted.
        let name = if s.i == 81 { "flour" } else { "glass" };
        m.put(p, "slab", name, [0.0, tall * 0.5, 0.0], [s.long * 0.97, tall * 0.96, 0.04], NONE);
    }),
    ("larkspire", 3.0, |m, p, s| {
        let tall = if s.south { 1.8 } else { 3.0 };
        for k in 0..5 {
            let x = (k as f32 / 5.0 - 0.5) * s.long;
            m.line(p, "dark", [x, 0.0, 0.0], [x, tall, 0.0], 0.035);
            m.put(p, "cone", "gold", [x, tall + 0.1, 0.0], [0.13, 0.24, 0.13], NONE);
        }
        for k in 0..4 {
            let x = (k as f32 + 0.5) / 4.0 * s.long - s.long * 0.5;
            let size = [s.long * 0.15, tall * 0.44, 0.11 + 0.05 * (k % 2) as f32];
            m.put(p, "ball", "navy", [x, tall * 0.47, 0.14], size, NONE);
        }
    }),
    ("highcrown", 4.0, |m, p, s| {
        if s.south {
            return hedge(m, p, &s, 1.1);
        }
        let deep = if s.at.y < -40.0 { 2.8 } else { 1.2 };
        for y in 0..3 {
            let at = [0.35 * (y % 2) as f32, 0.6 + 1.2 * y as f32, -deep * 0.4];
            m.put(p, "block", "cream", at, [s.long * 1.01, 1.22, deep], NONE);
        }
        for k in 0..2 {
            let x = (k as f32 - 0.5) * s.long * 0.5;
            m.put(p, "block", "cream", [x, 3.95, -0.1], [1.0, 0.7, 0.7], NONE);
        }
    }),
];

/// What the gateways of a road look like, where they are not simply clean.
pub const ROADS: [(&str, &str); 26] = [
    ("ashmere-marrowby", "devotable"),
    ("ashmere-tangle", "overgrown"),
    ("cupfall-marrowby", "overgrown"),
    ("cupfall-mirrim", "forbidden"),
    ("cupfall-sift", "overgrown"),
    ("eavesdeep-larkspire", "forbidden"),
    ("eavesdeep-rootover", "overgrown"),
    ("eavesdeep-tenley", "forbidden"),
    ("highbrook-lowbrook", "forbidden"),
    ("highbrook-noonstead", "devotable"),
    ("honeyfold-merrin", "devotable"),
    ("honeyfold-noonstead", "overgrown"),
    ("kingsrest-sevenbridge", "devotable"),
    ("kingsrest-twain", "forbidden"),
    ("larkspire-mendwell", "devotable"),
    ("lowbrook-mendwell", "overgrown"),
    ("marrowby-rootover", "overgrown"),
    ("marrowby-tenley", "devotable"),
    ("merrin-twain", "forbidden"),
    ("mirrim-ochrelle", "overgrown"),
    ("mirrim-sift", "overgrown"),
    ("ochrelle-tangle", "forbidden"),
    ("oldthanks-rootover", "devotable"),
    ("oldthanks-sift", "overgrown"),
    ("rootover-sift", "forbidden"),
    ("rootover-tenley", "devotable"),
];
