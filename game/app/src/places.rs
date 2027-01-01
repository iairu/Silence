//! Raises the town or road around the player from the plan of its map.
//!
//! Only one place stands at a time. Its ground is the map's own painting, bent
//! over the map's hills, and everything on it is put together from a few shapes
//! of brush strokes in the map's colours.

use crate::Game;
use crate::brushwork;
use crate::look::{BlobMaterial, Grows, Paint};
use crate::stage::{Border, Hangs, Hilly, Sky, Stands, campfire, sky};
use bevy::asset::RenderAssetUsages;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use rpg_core::land::{Land, MEADOW, Prop, hard};
use rpg_core::math::{Rng, V2, v2};

pub struct PlacesPlugin;

impl Plugin for PlacesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, raise);
    }
}

/// Belongs to the place that stands now, and goes with it.
#[derive(Component)]
pub struct Built;

/// What everything is put together from.
#[derive(Resource)]
pub struct Shapes {
    pub leaves: Handle<Mesh>,
    pub stone: Handle<Mesh>,
    pub trunk: Handle<Mesh>,
    pub slab: Handle<Mesh>,
    /// In the order of `SHAPES` in `scripts/towns.py`.
    pub parts: [Handle<Mesh>; 16],
    pub crowns: [Handle<Mesh>; 4],
    pub bush: Handle<Mesh>,
    /// A hewn stone, one unit wide.
    pub block: Handle<Mesh>,
    sky: Handle<Mesh>,
}

impl Shapes {
    pub fn new(meshes: &mut Assets<Mesh>) -> Shapes {
        let [roof, ends] = brushwork::roof();
        let [hull, rim] = brushwork::boat();
        let round = Cylinder::new(1.0, 1.0).mesh().resolution(20).segments(3).build();
        let stone = meshes.add(brushwork::stone());
        let slab = meshes.add(brushwork::slab());
        let capsule = Capsule3d::new(0.25, 1.4).mesh().longitudes(12).latitudes(6).build();
        let mut add = |mesh: Mesh| meshes.add(mesh);
        Shapes {
            parts: [
                add(brushwork::walls(Cuboid::new(1.0, 1.0, 1.0).into())),
                slab.clone(),
                add(roof),
                add(brushwork::hip()),
                add(ends),
                add(brushwork::walls(round)),
                add(brushwork::walls(Cone::new(1.0, 1.0).mesh().resolution(20).build())),
                add(brushwork::pole(Cylinder::new(1.0, 0.12).mesh().resolution(20).build())),
                // A smooth ring. Strokes would stick out of something this thin.
                add(Cylinder::new(1.0, 0.34).mesh().resolution(24).build()),
                add(brushwork::limb()),
                stone.clone(),
                add(hull),
                add(rim),
                add(brushwork::pennant(1.0)),
                add(brushwork::pennant(0.5)),
                add(brushwork::stick()),
            ],
            crowns: brushwork::crowns().map(&mut add),
            block: add(brushwork::block()),
            bush: add(brushwork::bush()),
            leaves: add(brushwork::leaves()),
            trunk: add(brushwork::pole(capsule)),
            sky: add(sky(230.0, 130.0)),
            stone,
            slab,
        }
    }
}

/// The ground, a point each metre, and beyond the edge of the map as in a mirror.
fn hills(land: &Land) -> Mesh {
    let steps = |half: f32| {
        let inside = (half * 2.0).round() as i32;
        let far = 36;
        let out = |i: i32| half + 4.0 * i as f32;
        (1..=far)
            .rev()
            .map(|i| -out(i))
            .chain((0..=inside).map(move |i| -half + 2.0 * half * i as f32 / inside as f32))
            .chain((1..=far).map(out))
            .collect::<Vec<f32>>()
    };
    let (xs, ys) = (steps(land.half.x), steps(land.half.y));
    let (mut points, mut normals, mut uvs) = (vec![], vec![], vec![]);
    for y in &ys {
        for x in &xs {
            let at = |dx: f32, dy: f32| land.high(land.mid + v2(x + dx, y + dy));
            points.push([*x, at(0.0, 0.0), *y]);
            let slope = Vec3::new(at(-0.6, 0.0) - at(0.6, 0.0), 1.2, at(0.0, -0.6) - at(0.0, 0.6));
            normals.push(slope.normalize().to_array());
            uvs.push([x / (2.0 * land.half.x) + 0.5, y / (2.0 * land.half.y) + 0.5]);
        }
    }
    let wide = xs.len() as u32;
    let faces = (0..ys.len() as u32 - 1)
        .flat_map(|j| (0..wide - 1).map(move |i| j * wide + i))
        .flat_map(|a| [a, a + wide, a + 1, a + 1, a + wide, a + wide + 1])
        .collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(faces))
}

/// Bushes stand where the map has grass, clear of everything one walks up to. They are
/// soft: one can walk through them. Each takes the colour of the nearest tree.
fn bushes(commands: &mut Commands, land: &Land, shapes: &Shapes, paint: &Paint) {
    let mut rng = Rng::new(0xB054 + land.index() as u32);
    let mut stood: Vec<V2> = vec![];
    for (colour, size, x, y, spots) in &land.drawn.grow {
        for &[dx, dy] in spots.as_chunks::<2>().0 {
            let here = v2(x + dx * size, y + dy * size);
            let at = land.mid + here;
            let (pick, grow, turn, berry) = (rng.unit(), rng.unit(), rng.unit(), rng.unit());
            let crowded = || {
                let busy = land.people.iter().map(|p| p.at).chain(land.healers.iter().copied());
                let busy = busy.chain(land.exits.iter().map(|e| e.at)).chain([land.camp]);
                busy.chain(rpg_core::quest::things(land).map(|t| t.2)).any(|b| b.dist(at) < 3.0)
                    || stood.iter().any(|b| b.dist(at) < 5.0)
            };
            if pick > 0.12 || hard(at, 0.7) || land.wet(at) || crowded() {
                continue;
            }
            stood.push(at);
            let tree = land.drawn.trees.iter().filter(|t| t.0 < 2);
            let far = |t: &&(u8, usize, f32, f32, f32)| v2(t.2, t.3).dist(here);
            let leaves = tree.min_by(|a, b| far(a).total_cmp(&far(b))).map_or(*colour, |t| t.1);
            let size = 1.1 + 0.9 * grow;
            commands.spawn((Stands(at), Built)).with_children(|p| {
                let leaves = (
                    Mesh3d(shapes.bush.clone()),
                    MeshMaterial3d(paint.of_place(leaves)),
                    Transform::from_rotation(Quat::from_rotation_y(turn * std::f32::consts::TAU))
                        .with_scale(Vec3::new(size, size * (0.8 + 0.3 * berry), size)),
                    Grows,
                );
                p.spawn(leaves);
                // Every third one carries berries or blossom.
                let name = ["crimson", "cream", "gold"][(berry * 9.0) as usize % 3];
                for i in 0..if berry < 0.35 { 7 } else { 0 } {
                    let a = i as f32 * 2.4 + turn;
                    let up = 0.3 + 0.07 * i as f32;
                    let out = 0.42 * (1.0 - (up - 0.3).powi(2));
                    p.spawn((
                        Mesh3d(shapes.parts[9].clone()),
                        MeshMaterial3d(paint.get(name)),
                        Transform::from_xyz(a.cos() * out * size, up * size, a.sin() * out * size)
                            .with_scale(Vec3::splat(0.07)),
                        NotShadowCaster,
                    ));
                }
            });
        }
    }
}

pub fn raise(
    mut commands: Commands,
    game: Res<Game>,
    shapes: Res<Shapes>,
    mut standing: Local<Option<usize>>,
    old: Query<Entity, With<Built>>,
    mut paint: ResMut<Paint>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<BlobMaterial>>,
    mut plain: ResMut<Assets<StandardMaterial>>,
) {
    let land = game.rules.land();
    // The test level always stands, and the place one left for it waits.
    if std::ptr::eq(land, *MEADOW) || *standing == Some(land.index()) {
        return;
    }
    *standing = Some(land.index());
    old.iter().for_each(|e| commands.entity(e).despawn());
    paint.of(land, &mut images, &mut materials);

    let mid = Vec3::new(land.mid.x, 0.0, land.mid.y);
    commands.spawn((
        Mesh3d(meshes.add(hills(land))),
        MeshMaterial3d(paint.ground()),
        Transform::from_translation(mid),
        NotShadowCaster,
        Hilly,
        Built,
    ));
    if let Some(sheet) = paint.sheets.get(1) {
        commands.spawn((
            Mesh3d(shapes.sky.clone()),
            MeshMaterial3d(plain.add(StandardMaterial {
                base_color_texture: Some(sheet.clone()),
                unlit: true,
                cull_mode: None,
                ..default()
            })),
            Visibility::Hidden,
            Sky,
            NotShadowCaster,
            NotShadowReceiver,
            Built,
        ));
    }
    for thing in &land.drawn.things {
        let mut root = commands.spawn((Stands(thing.at), Built));
        if let Some(level) = thing.level.or(thing.flat.then_some(0.0)) {
            root.insert(Hangs { level, lift: thing.lift, flat: thing.flat });
        }
        root.with_children(|p| {
            for part in thing.parts.as_chunks::<11>().0 {
                let [shape, colour, x, y, z, w, h, d, yaw, pitch, roll] = *part;
                let mesh = &shapes.parts[(shape as usize).min(shapes.parts.len() - 1)];
                p.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(paint.of_place(colour as usize)),
                    Transform::from_xyz(x, y, z)
                        .with_rotation(Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll))
                        .with_scale(Vec3::new(w, h, d)),
                ));
            }
        });
    }
    let drawn = &land.drawn;
    let trees = drawn.trees.iter().map(|t| (*t, false));
    // Behind the trees around the place stand more of them, further up the slopes.
    let border = drawn.border.iter().enumerate().flat_map(|(i, t)| {
        (0..3).map(move |row| {
            let turn = 0.05 * row as f32 * if i % 2 == 0 { 1.0 } else { -1.0 };
            let at = v2(t.2, t.3);
            let out = 1.0 + (0.13 + 0.03 * (i % 3) as f32) * row as f32;
            let (s, c) = turn.sin_cos();
            let size = t.4 * (1.0 + 0.16 * row as f32);
            let at = v2(at.x * c - at.y * s, at.x * s + at.y * c) * out;
            ((t.0, t.1, at.x, at.y, size), true)
        })
    });
    for ((kind, colour, x, y, size), border) in trees.chain(border) {
        let mut root = commands.spawn((Stands(land.mid + v2(x, y)), Built));
        if border {
            root.insert(Border);
        }
        // Palms and bare trees show most of their trunk.
        let tall = [1.0, 0.8, 1.15, 1.45][kind as usize % 4];
        let slim = [1.0, 0.9, 0.7, 0.6][kind as usize % 4];
        root.with_children(|p| {
            p.spawn((
                Mesh3d(shapes.trunk.clone()),
                MeshMaterial3d(paint.get("trunk")),
                Transform::from_xyz(0.0, 0.8 * size * tall, 0.0)
                    .with_scale(Vec3::new(slim, tall, slim) * size),
            ));
            p.spawn((
                Grows,
                Mesh3d(shapes.crowns[kind as usize % 4].clone()),
                MeshMaterial3d(paint.of_place(colour)),
                Transform::from_rotation(Quat::from_rotation_y(x * 1.7 + y))
                    .with_scale(Vec3::splat(size)),
            ));
        });
    }
    for (colour, size, x, y, spots) in &drawn.grow {
        let at = land.mid + v2(*x, *y);
        let here = land.high(at);
        let spots: Vec<Vec3> = (spots.as_chunks::<2>().0.iter())
            .map(|&[x, z]| {
                let up = land.high(at + v2(x, z) * *size) - here;
                Vec3::new(x, up / size, z)
            })
            .collect();
        if let Some(mesh) = brushwork::tufts(&spots) {
            commands.spawn((Stands(at), Built)).with_child((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(paint.of_place(*colour)),
                Transform::from_scale(Vec3::splat(*size)),
                NotShadowCaster,
                Grows,
            ));
        }
    }
    bushes(&mut commands, land, &shapes, &paint);
    for &(_, at, size) in land.props.iter().filter(|p| p.0 == Prop::Rock) {
        commands.spawn((Stands(at), Built)).with_children(|p| {
            for (x, y, z, r) in [(0.0, 0.45, 0.0, 1.0), (0.7, 0.25, 0.35, 0.45)] {
                p.spawn((
                    Mesh3d(shapes.stone.clone()),
                    MeshMaterial3d(paint.get("stone")),
                    Transform::from_translation(Vec3::new(x, y, z) * size)
                        .with_scale(Vec3::new(r, r * 0.85, r) * size),
                ));
            }
        });
    }
    if land.fire {
        campfire(&mut commands.spawn((Stands(land.camp), Built)), &paint, &shapes);
    }
}
