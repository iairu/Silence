//! Everything that stays put: ground, pond, light and camera. Also the trick
//! that folds the 2.5D world into its own 2D map.
//!
//! For the map the camera rises, looks straight down through a very long lens, and every
//! figure tips onto its back so that its front faces up, like a page of a
//! pop-up book being closed. One set of models serves both.

use crate::Game;
use crate::bridge::with;
use crate::brushwork;
use crate::look::{BlobMaterial, Look, MEADOW_LIGHT, NOONSTEAD_LIGHT, Paint, smooth};
use bevy::asset::RenderAssetUsages;
use bevy::camera::Exposure;
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::light::{
    CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster, NotShadowReceiver,
};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy_water::material::{StandardWaterMaterial, WaterMaterial, WaterMaterialPlugin};
use rpg_core::land::{Home, Land, MEADOW, NOONSTEAD, Prop, hard, top};
use rpg_core::math::{Rng, V2, v2};
use std::f32::consts::{FRAC_PI_2, TAU};

pub fn ground(p: V2) -> Vec3 {
    Vec3::new(p.x, 0.0, p.y)
}

/// Something that stands on the ground and folds flat on the map.
#[derive(Component)]
#[require(Transform, Visibility)]
pub struct Stands(pub V2);

/// Sun shafts, hidden on the map.
#[derive(Component)]
struct Shaft(f32);

#[derive(Component)]
struct Flame;

/// The painted sky, seen only in 3D.
#[derive(Component)]
struct Sky;

/// Trees that only close the view. A map has no use for them.
#[derive(Component)]
struct Border;

pub struct StagePlugin;

impl Plugin for StagePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(WaterMaterialPlugin)
            .insert_resource(DirectionalLightShadowMap { size: 2048 })
            .insert_resource(GlobalAmbientLight {
                color: Color::srgb(0.75, 0.82, 1.0),
                brightness: 650.0,
                ..default()
            })
            .add_systems(PreStartup, mix_paint)
            .add_systems(Startup, build)
            .add_systems(
                PostUpdate,
                (fold, aim_camera, flicker).before(TransformSystems::Propagate),
            );
    }
}

fn mix_paint(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<BlobMaterial>>,
) {
    commands.insert_resource(Paint::mix(&mut images, &mut materials));
}

/// A round sheet. The points inside let it take real waves later on.
fn disc(radius: f32) -> Mesh {
    let (rings, spokes) = (14u32, 48u32);
    let mut points = vec![[0.0, 0.0, 0.0]];
    for r in 1..=rings {
        for s in 0..spokes {
            let (d, a) = (radius * r as f32 / rings as f32, TAU * s as f32 / spokes as f32);
            points.push([d * a.cos(), 0.0, d * a.sin()]);
        }
    }
    let mut faces = vec![];
    for s in 0..spokes {
        let next = (s + 1) % spokes;
        faces.extend([0, 1 + next, 1 + s]);
        for r in 0..rings - 1 {
            let (a, b) = (1 + r * spokes, 1 + (r + 1) * spokes);
            faces.extend([a + s, a + next, b + s, a + next, b + next, b + s]);
        }
    }
    let uvs: Vec<[f32; 2]> =
        points.iter().map(|p| [p[0] / radius * 0.5 + 0.5, p[2] / radius * 0.5 + 0.5]).collect();
    let normals = vec![[0.0, 1.0, 0.0]; points.len()];
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(faces))
}

fn build(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut plain: ResMut<Assets<StandardMaterial>>,
    mut water: ResMut<Assets<StandardWaterMaterial>>,
    paint: Res<Paint>,
) {
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection::default()),
        Tonemapping::None,
        DebandDither::Disabled,
        Exposure { ev100: 9.7 },
        Msaa::Sample4,
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 3000.0,
            color: Color::srgb(1.0, 0.93, 0.8),
            shadow_maps_enabled: true,
            ..default()
        },
        CascadeShadowConfigBuilder { num_cascades: 1, maximum_distance: 60.0, ..default() }.build(),
        Transform::from_xyz(-6.0, 10.0, 4.5).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    let ball = meshes.add(brushwork::leaves());
    let stone = meshes.add(brushwork::stone());
    let hill = meshes.add(Sphere::new(1.0).mesh().uv(24, 14));
    let part = |mesh: &Handle<Mesh>, name: &str, at: Vec3, scale: Vec3| {
        (
            Mesh3d(mesh.clone()),
            MeshMaterial3d(paint.get(name)),
            Transform::from_translation(at).with_scale(scale),
        )
    };

    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(400.0, 400.0))),
        MeshMaterial3d(paint.get("ground")),
    ));

    // The pond: water from bevy_water with a sandy shore over its edge.
    let (pond, radius) = MEADOW.pond.unwrap();
    commands.spawn((
        Mesh3d(meshes.add(disc(radius))),
        MeshMaterial3d(water.add(StandardWaterMaterial {
            base: StandardMaterial { perceptual_roughness: 0.25, ..default() },
            extension: WaterMaterial {
                amplitude: 0.35,
                deep_color: Color::srgb(0.30, 0.52, 0.62),
                coord_scale: Vec2::splat(radius * 2.0 * 5.0),
                // Waves live in the shading only, so none can dip under the ground.
                quality: 2,
                ..default()
            },
        })),
        Transform::from_translation(ground(pond) + Vec3::Y * 0.62),
        NotShadowCaster,
    ));
    let shore = meshes.add(brushwork::shore(0.42, radius - 0.1));
    commands.spawn(part(&shore, "sand", ground(pond), Vec3::new(1.0, 0.45, 1.0)));

    // Trees and rocks.
    let trunk = meshes
        .add(brushwork::pole(Capsule3d::new(0.25, 1.4).mesh().longitudes(12).latitudes(6).build()));
    let masonry = Masonry::new(&mut meshes);
    let slab = meshes.add(brushwork::slab());
    let things: Vec<_> = MEADOW.things().chain(NOONSTEAD.things()).collect();
    for (n, &(prop, at, size)) in things.iter().enumerate() {
        let town = NOONSTEAD.holds(at);
        commands.spawn(Stands(at)).with_children(|p| match prop {
            Prop::Tree if town => tree(p, &part, &ball, &trunk, "crown", size),
            Prop::GoldTree => tree(p, &part, &ball, &trunk, "crown_gold", size),
            Prop::Tree => tree(p, &part, &ball, &trunk, "leaf", size),
            Prop::Tower => tower(p, &part, &masonry, size),
            Prop::Well => well(p, &part, &masonry, size),
            Prop::Rock => {
                p.spawn(part(
                    &stone,
                    "rock",
                    Vec3::new(0.0, size * 0.45, 0.0),
                    Vec3::new(size, size * 0.85, size),
                ));
                p.spawn(part(
                    &stone,
                    "rock",
                    Vec3::new(size * 0.7, size * 0.25, size * 0.35),
                    Vec3::splat(size * 0.45),
                ));
            }
            Prop::Fence => {
                let tall = 1.0 + 0.12 * (n as f32 * 2.7).sin();
                p.spawn(part(
                    &slab,
                    "wood",
                    Vec3::new(0.0, tall * 0.5, 0.0),
                    Vec3::new(0.17, tall, 0.17),
                ));
                // Two rails to the next post, if it is near enough.
                let next = things.get(n + 1).filter(|p| p.0 == Prop::Fence).map(|p| p.1 - at);
                if let Some(to) = next.filter(|to| to.len() < 1.5) {
                    for y in [0.42, 0.78] {
                        let mut rail = part(
                            &slab,
                            "wood",
                            Vec3::new(to.x * 0.5, y, to.y * 0.5),
                            Vec3::new(0.07, 0.13, to.len() + 0.1),
                        );
                        rail.2.rotation = Quat::from_rotation_y(to.x.atan2(to.y));
                        p.spawn(rail);
                    }
                }
            }
            // Drawn with the enemy that copies it.
            Prop::Scarecrow => {}
        });
    }
    for home in NOONSTEAD.homes {
        commands.spawn(Stands(home.at)).with_children(|p| house(p, &part, &masonry, home));
    }
    // A loose ring of trees shows where the meadow ends.
    for i in 0..52 {
        let a = TAU * i as f32 / 52.0;
        let wobble = 1.0 + 0.05 * (i as f32 * 2.4).sin();
        let at =
            v2(a.cos() * (MEADOW.half.x + 9.0) * wobble, a.sin() * (MEADOW.half.y + 8.0) * wobble);
        commands.spawn(Stands(at)).with_children(|p| {
            tree(p, &part, &ball, &trunk, "leaf", 1.1 + 0.3 * (i as f32 * 1.7).cos())
        });
    }
    // Grass grows in patches, and thickest around the feet of trees and rocks:
    // there the ground's strokes cut back into the thing, as in the paintings.
    let tuft = meshes.add(brushwork::tuft());
    let mut rng = Rng::new(0x6EA55);
    let feet = MEADOW.things().flat_map(|(_, at, size)| [(at, size * 1.1); 5]);
    let patches: Vec<_> = (0..42)
        .map(|_| {
            let (x, y) = (rng.unit() * 2.0 - 1.0, rng.unit() * 2.0 - 1.0);
            (v2(x * MEADOW.half.x, y * MEADOW.half.y), 1.3)
        })
        .collect();
    for (near, spread) in feet.chain(patches.iter().flat_map(|&p| [p; 5])) {
        let a = rng.unit() * TAU;
        let at = v2(near.x + a.cos() * spread, near.y + a.sin() * spread * rng.unit());
        let size = 0.7 + 0.7 * rng.unit();
        if at.dist(pond) < radius + 0.6 || at.dist(MEADOW.camp) < 1.6 {
            continue;
        }
        commands.spawn(Stands(at)).with_children(|p| {
            let mut blades = part(&tuft, "grass", Vec3::ZERO, Vec3::splat(size));
            blades.2.rotation = Quat::from_rotation_y(a.sin() * 0.5);
            p.spawn((blades, NotShadowCaster));
        });
    }
    // The town's ground is its map's own painting, laid on the world where it belongs.
    commands.spawn((
        Mesh3d(
            meshes.add(
                Plane3d::default().mesh().size(NOONSTEAD.half.x * 6.0, NOONSTEAD.half.y * 6.0),
            ),
        ),
        MeshMaterial3d(paint.get("noonstead")),
        Transform::from_translation(ground(NOONSTEAD.mid)),
    ));
    // Straw and crops grow where the painting shows them.
    for (name, size, places) in growth(&mut rng) {
        for (mid, spots) in places {
            if let Some(mesh) = brushwork::tufts(&spots) {
                commands.spawn(Stands(mid)).with_children(|p| {
                    let patch = part(&meshes.add(mesh), name, Vec3::ZERO, Vec3::splat(size));
                    p.spawn((patch, NotShadowCaster));
                });
            }
        }
    }
    // Trees close the view at the edge of the town, but leave its roads open.
    for i in 0..64 {
        let a = TAU * i as f32 / 64.0;
        let (x, y) = (a.cos(), a.sin());
        // Round the sheet, not in a circle.
        let out =
            1.0 / (x.abs() / (NOONSTEAD.half.x + 5.0)).max(y.abs() / (NOONSTEAD.half.y + 5.0));
        let at = NOONSTEAD.mid + v2(x, y) * (out + 3.0 * (i as f32 * 2.4).sin().abs());
        let road = ROADS_OUT.iter().any(|r| r.dist(at) < 7.0);
        if !road {
            let leaves = if i % 3 == 0 { "crown_gold" } else { "crown" };
            let size = 1.3 + 0.3 * (i as f32 * 1.7).cos();
            commands
                .spawn((Stands(at), Border))
                .with_children(|p| tree(p, &part, &ball, &trunk, leaves, size));
        }
    }
    // The sky of the town's painting, twice round the horizon.
    if let Some(sheet) = paint.sheets.get(1) {
        commands.spawn((
            Mesh3d(meshes.add(sky(230.0, 130.0))),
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
        ));
    }

    // Far hills: only the widest blur, so they read as distance.
    for i in 0..18 {
        let a = TAU * i as f32 / 18.0;
        let far = 62.0 + 8.0 * (i as f32 * 2.1).sin();
        commands.spawn((
            part(
                &hill,
                "far",
                Vec3::new(a.cos() * far, -3.0, a.sin() * far),
                Vec3::new(17.0, 9.0, 12.0),
            ),
            NotShadowCaster,
        ));
    }

    // The campfire.
    for camp in [MEADOW.camp, NOONSTEAD.camp] {
        commands.spawn(Stands(camp)).with_children(|p| {
            for turn in [0.4, 1.5, 2.6] {
                p.spawn((
                    Mesh3d(trunk.clone()),
                    MeshMaterial3d(paint.get("wood")),
                    Transform::from_xyz(0.0, 0.15, 0.0)
                        .with_rotation(
                            Quat::from_rotation_y(turn) * Quat::from_rotation_z(FRAC_PI_2),
                        )
                        .with_scale(Vec3::new(0.5, 0.65, 0.5)),
                ));
            }
            p.spawn((
                part(&stone, "fire", Vec3::new(0.0, 0.55, 0.0), Vec3::new(0.3, 0.55, 0.3)),
                Flame,
                NotShadowCaster,
            ));
        });
    }

    // Sun shafts for the browser. Bevy's own volumetric light needs WebGPU,
    // which not every phone has, so these are soft additive sheets.
    let soft = images.add(soft_sheet());
    let shaft = meshes.add(Plane3d::new(Vec3::Z, Vec2::new(1.6, 7.2)));
    for i in 0..7 {
        let x = -20.0 + i as f32 * 7.0;
        let z = -3.0 + 9.0 * (i as f32 * 1.9).sin();
        commands.spawn((
            Mesh3d(shaft.clone()),
            MeshMaterial3d(plain.add(StandardMaterial {
                base_color: Color::linear_rgb(0.26, 0.21, 0.11),
                base_color_texture: Some(soft.clone()),
                unlit: true,
                alpha_mode: AlphaMode::Add,
                cull_mode: None,
                ..default()
            })),
            Transform::from_xyz(x, 6.0, z).with_rotation(Quat::from_rotation_z(0.6)),
            Shaft(i as f32),
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
}

type Part = (Mesh3d, MeshMaterial3d<BlobMaterial>, Transform);

/// The shapes buildings are made of, all painted with strokes.
struct Masonry {
    walls: Handle<Mesh>,
    roof: Handle<Mesh>,
    ends: Handle<Mesh>,
    round: Handle<Mesh>,
    cone: Handle<Mesh>,
    disc: Handle<Mesh>,
    /// A smooth ring. Strokes would stick out of something this thin.
    band: Handle<Mesh>,
    slab: Handle<Mesh>,
}

impl Masonry {
    fn new(meshes: &mut Assets<Mesh>) -> Masonry {
        let [roof, ends] = brushwork::roof();
        let round = |h: f32| Cylinder::new(1.0, h).mesh().resolution(20).segments(3).build();
        Masonry {
            walls: meshes.add(brushwork::walls(Cuboid::new(1.0, 1.0, 1.0).into())),
            roof: meshes.add(roof),
            ends: meshes.add(ends),
            round: meshes.add(brushwork::walls(round(1.0))),
            cone: meshes.add(brushwork::walls(Cone::new(1.0, 1.0).mesh().resolution(20).build())),
            disc: meshes
                .add(brushwork::pole(Cylinder::new(1.0, 0.12).mesh().resolution(20).build())),
            band: meshes.add(Cylinder::new(1.0, 0.34).mesh().resolution(24)),
            slab: meshes.add(brushwork::slab()),
        }
    }
}

/// A house as the map draws it: door and two windows to the south, a chimney.
fn house(
    p: &mut ChildSpawnerCommands,
    part: &impl Fn(&Handle<Mesh>, &str, Vec3, Vec3) -> Part,
    m: &Masonry,
    h: &Home,
) {
    let wall = ["wall_cream", "wall_ochre"][(h.paint[0] == "ochre") as usize];
    let roof = match h.paint[1] {
        "red" => "roof_red",
        "gold" => "roof_gold",
        _ => "roof_brown",
    };
    let (w, d) = (h.half.x * 2.0, h.half.y * 2.0);
    p.spawn(part(&m.walls, wall, Vec3::Y * h.wall * 0.5, Vec3::new(w, h.wall, d)));
    p.spawn(part(&m.ends, wall, Vec3::Y * h.wall, Vec3::new(w, h.roof, d)));
    let over = Vec3::new(w + 0.9, h.roof + 0.3, d + 1.0);
    p.spawn(part(&m.roof, roof, Vec3::Y * (h.wall - 0.22), over));
    let front = h.half.y + 0.02;
    let mut block = |paint: &str, x: f32, y: f32, z: f32, size: [f32; 3]| {
        p.spawn(part(&m.slab, paint, Vec3::new(x, y, z), size.into()));
    };
    block("roof_brown", -0.2, 0.95, front, [1.0, 1.9, 0.14]);
    block("stone", -0.2, 1.97, front, [1.3, 0.16, 0.22]);
    for x in [-w * 0.33, w * 0.3] {
        block("stone", x, 1.55, front, [0.98, 1.0, 0.1]);
        block("navy", x, 1.55, front + 0.05, [0.74, 0.76, 0.1]);
        block("roof_brown", x, 1.55, front + 0.1, [0.07, 0.78, 0.06]);
        // Flowers below each window, as in the town's painting.
        block("crown", x, 1.02, front + 0.16, [0.95, 0.2, 0.22]);
        block("roof_red", x - 0.2, 1.1, front + 0.22, [0.22, 0.16, 0.16]);
        block("crown_gold", x + 0.22, 1.1, front + 0.22, [0.2, 0.15, 0.16]);
    }
    block("stone", w * 0.27, h.wall + h.roof * 0.9, -d * 0.16, [0.55, h.roof * 0.9, 0.55]);
}

/// The red tower in the square, with its clock that always says noon.
fn tower(
    p: &mut ChildSpawnerCommands,
    part: &impl Fn(&Handle<Mesh>, &str, Vec3, Vec3) -> Part,
    m: &Masonry,
    r: f32,
) {
    let tall = 14.0;
    p.spawn(part(&m.round, "tower", Vec3::Y * tall * 0.5, Vec3::new(r, tall, r)));
    for y in [0.2, 5.0, 9.4] {
        p.spawn(part(&m.band, "stone", Vec3::Y * y, Vec3::new(r * 1.06, 1.0, r * 1.06)));
    }
    p.spawn(part(&m.cone, "tower", Vec3::Y * (tall + 2.1), Vec3::new(r * 1.45, 4.8, r * 1.45)));
    for (y, tall) in [(3.1, 1.1), (7.0, 1.0)] {
        p.spawn(part(&m.slab, "navy", Vec3::new(0.0, y, r), Vec3::new(0.6, tall, 0.2)));
    }
    p.spawn(part(&m.slab, "roof_brown", Vec3::new(0.0, 1.1, r), Vec3::new(1.2, 2.2, 0.2)));
    p.spawn(part(&m.slab, "crown", Vec3::new(0.0, 12.9, r), Vec3::new(1.1, 1.7, 0.2)));
    // The clock faces the south of the square.
    for (paint, size, out) in [("stone", 1.35, 0.1), ("crown_gold", 1.1, 0.24)] {
        let mut face = part(&m.disc, paint, Vec3::new(0.0, 11.0, r + out), Vec3::splat(size));
        face.2.rotation = Quat::from_rotation_x(FRAC_PI_2);
        p.spawn(face);
    }
    for (x, long) in [(-0.05, 0.85), (0.05, 0.6)] {
        let at = Vec3::new(x, 11.0 + long * 0.5, r + 0.38);
        p.spawn(part(&m.slab, "navy", at, Vec3::new(0.1, long, 0.08)));
    }
}

fn well(
    p: &mut ChildSpawnerCommands,
    part: &impl Fn(&Handle<Mesh>, &str, Vec3, Vec3) -> Part,
    m: &Masonry,
    r: f32,
) {
    p.spawn(part(&m.round, "stone", Vec3::Y * 0.45, Vec3::new(r, 0.9, r)));
    p.spawn(part(&m.disc, "navy", Vec3::Y * 0.88, Vec3::new(r * 0.75, 0.8, r * 0.75)));
    for x in [-r * 0.9, r * 0.9] {
        p.spawn(part(&m.slab, "roof_brown", Vec3::new(x, 1.2, 0.0), Vec3::new(0.16, 2.2, 0.16)));
    }
    p.spawn(part(&m.roof, "roof_brown", Vec3::Y * 2.1, Vec3::new(r * 2.6, 0.8, r * 2.2)));
}

/// Bright in the middle, fading to nothing at every edge.
fn soft_sheet() -> Image {
    const N: usize = 64;
    let bump = |i: usize| (std::f32::consts::PI * (i as f32 + 0.5) / N as f32).sin();
    let data = (0..N * N)
        .flat_map(|i| {
            let v = (bump(i % N).powi(3) * bump(i / N) * 255.0) as u8;
            [v, v, v, 255]
        })
        .collect();
    Image::new(
        Extent3d { width: N as u32, height: N as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    )
}

fn tree(
    p: &mut ChildSpawnerCommands,
    part: &impl Fn(&Handle<Mesh>, &str, Vec3, Vec3) -> Part,
    ball: &Handle<Mesh>,
    trunk: &Handle<Mesh>,
    leaves: &str,
    size: f32,
) {
    p.spawn(part(trunk, "bark", Vec3::Y * 0.8 * size, Vec3::splat(size)));
    for (x, y, z, r) in [(0.0, 2.3, 0.0, 1.05), (0.7, 1.9, 0.2, 0.7), (-0.65, 2.0, -0.1, 0.75)] {
        p.spawn(part(ball, leaves, Vec3::new(x, y, z) * size, Vec3::splat(r * size)));
    }
}

/// Where roads leave the town.
const ROADS_OUT: [V2; 4] = [
    rpg_core::land::at(720.0, -10.0),
    rpg_core::land::at(1452.0, 619.0),
    rpg_core::land::at(8.0, -12.0),
    rpg_core::land::at(128.0, 912.0),
];

/// Plants of a town, gathered into patches: paint, size, and the patches with
/// the places of their plants.
type Growth = (&'static str, f32, Vec<(V2, Vec<Vec2>)>);

fn growth(rng: &mut Rng) -> [Growth; 2] {
    // The fields of the map with a crop in them, and which way their rows run.
    const CROPS: [([f32; 4], bool); 3] = [
        ([45.0, 292.0, 250.0, 420.0], false),
        ([808.0, 55.0, 1068.0, 182.0], true),
        ([566.0, 726.0, 905.0, 846.0], false),
    ];
    let sheet = rpg_core::land::at;
    let in_crop = |x: f32, y: f32| {
        CROPS.iter().any(|([l, t, r, b], _)| (*l..*r).contains(&x) && (*t..*b).contains(&y))
    };
    let mut crops = vec![];
    for ([l, t, r, b], down) in CROPS {
        let (mut x, size) = (l, 0.62);
        while x < r {
            let mid = sheet(x + 32.0, (t + b) * 0.5);
            let mut spots = vec![];
            let (mut across, step) = (x, if down { 13.0 } else { 9.0 });
            while across < (x + 64.0).min(r) {
                let mut y = t;
                while y < b {
                    let at = sheet(across, y) - mid;
                    let off = (rng.unit() - 0.5) * 0.3;
                    spots.push(Vec2::new(at.x + off, at.y - off) / size);
                    y += if down { 7.0 } else { 13.0 };
                }
                across += step;
            }
            crops.push((mid, spots));
            x += 64.0;
        }
    }
    let mut straw = vec![];
    for i in 0..150 {
        let (x, y) = (rng.unit() * 1440.0, rng.unit() * 900.0);
        let mid = sheet(x, y);
        let paved = (575.0..865.0).contains(&x) && (315.0..575.0).contains(&y);
        if in_crop(x, y) || paved || hard(mid, 1.5) || mid.dist(NOONSTEAD.camp) < 3.0 {
            continue;
        }
        let count = 4 + i % 5;
        let spots = (0..count).map(|_| Vec2::new(rng.unit() - 0.5, rng.unit() - 0.5) * 4.0);
        straw.push((mid, spots.collect()));
    }
    [("crop", 0.62, crops), ("straw", 0.9, straw)]
}

/// A tall drum of sky with a closed top, painted on the inside.
fn sky(radius: f32, height: f32) -> Mesh {
    const ROUND: u32 = 32;
    let (mut points, mut uvs, mut faces) = (vec![], vec![], vec![]);
    for i in 0..=ROUND {
        let a = TAU * i as f32 / ROUND as f32;
        for (r, y, v) in [(1.0, -0.08, 1.0), (1.0, 0.42, 0.45), (0.55, 0.9, 0.08), (0.0, 1.0, 0.0)]
        {
            points.push([a.cos() * radius * r, height * y, a.sin() * radius * r]);
            uvs.push([6.0 * i as f32 / ROUND as f32, v]);
        }
        if i < ROUND {
            for k in 0..3 {
                let (a, b) = (i * 4 + k, (i + 1) * 4 + k);
                faces.extend([a, b, a + 1, b, b + 1, a + 1]);
            }
        }
    }
    let normals = vec![[0.0, 1.0, 0.0]; points.len()];
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(faces))
}

/// Tips everything that stands onto its back as the map opens. Things
/// further south end up higher, so they are drawn in front, as in any 2D game.
fn fold(look: Res<Look>, mut standing: Query<(&Stands, &mut Transform)>) {
    let flat = crate::flatness(&look);
    for (s, mut t) in &mut standing {
        let land = Land::at(s.0);
        let layer = 0.6 + ((s.0.y - land.mid.y) / (land.half.y + 12.0) * 0.5 + 0.5) * 16.0;
        t.translation = ground(s.0) + Vec3::Y * (flat * layer);
        t.rotation = Quat::from_rotation_x(-FRAC_PI_2 * flat);
        t.scale = Vec3::new(1.0, 1.0, 1.0 - 0.65 * flat);
    }
}

fn aim_camera(
    game: Res<Game>,
    mut look: ResMut<Look>,
    time: Res<Time>,
    mut closer: Local<f32>,
    mut higher: Local<f32>,
    mut sky: Query<
        (&mut Transform, &mut Visibility),
        (With<Sky>, Without<Camera3d>, Without<Shaft>, Without<Border>),
    >,
    mut shake: Local<f32>,
    mut spot: Local<Option<Vec3>>,
    mut light: Single<&mut DirectionalLight>,
    camera: Single<(&mut Transform, &mut Projection, &Camera), With<Camera3d>>,
    mut shafts: Query<(&Shaft, &mut Visibility), Without<Border>>,
    mut border: Query<&mut Visibility, With<Border>>,
) {
    let (mut transform, mut projection, camera) = camera.into_inner();
    let flat = crate::flatness(&look);
    let dt = time.delta_secs();

    let goal = ground(game.rules.body.at);
    let spot = spot.get_or_insert(goal);
    *spot = spot.lerp(goal, 1.0 - (-7.0 * dt).exp());
    // From one place to another there is no way to walk.
    if spot.distance(goal) > 60.0 {
        *spot = goal;
    }
    let land = game.rules.land();

    use rpg_core::Event::*;
    for e in &game.events {
        *shake = match *e {
            Hurt { .. } | Released { .. } => 0.35,
            Parried { .. } | Ring { .. } => 0.22,
            // Every milestone of a combo is felt more than the one before.
            Combo { count } => 0.2 + 0.04 * (count as f32).sqrt(),
            Hit { heavy: true, .. } => shake.max(0.17),
            Hit { .. } => shake.max(0.06 + 0.001 * game.rules.body.combo.min(60) as f32),
            _ => *shake,
        };
    }
    *shake *= (-9.0 * dt).exp();
    let t = time.elapsed_secs() * 60.0;
    let jolt =
        if look.calm { Vec3::ZERO } else { Vec3::new(t.sin(), 0.0, (t * 1.3).cos()) * *shake };

    // From a normal lens to one so long that nothing shrinks with distance,
    // stepping back just enough to keep the player the same size.
    let aspect = camera.logical_viewport_size().map_or(1.6, |s| s.x / s.y.max(1.0));
    let close = (12.5f32).max(10.5 / aspect);
    let whole = (land.half.y * 2.0 + 4.0).max((land.half.x * 2.0 + 4.0) / aspect);
    let tall = close + (whole - close) * flat;
    let fov = f32::to_radians(38.0) * (1.0 - flat) + f32::to_radians(2.5) * flat;
    let away = tall * 0.5 / (fov * 0.5).tan();
    let pitch = f32::to_radians(48.0) * (1.0 - flat) + FRAC_PI_2 * flat;

    // 3D: behind the shoulder, and turned by the player. The map always wins.
    let deep = smooth(look.deep) * (1.0 - flat);
    let (around, down) = with(|b| b.turn);
    let mix = |a: f32, b: f32| a + (b - a) * deep;
    let (pitch, turn, fov) = (mix(pitch, down), around * deep, mix(fov, f32::to_radians(56.0)));
    let wanted = mix(away, (6.2f32).max(5.0 / aspect));
    let meadow = ground(land.mid);
    // Lift the aim a little: figures rise up the screen from their feet.
    let lift = Vec3::Y * mix(0.6, 1.5);
    let centre = meadow + (*spot - meadow + jolt + lift) * (1.0 - flat);
    // A wall behind the player pushes the camera closer, never through it.
    // Where that would be too close, it looks over the wall from higher up.
    let back = |pitch: f32| Quat::from_rotation_y(-turn) * Vec3::new(0.0, pitch.sin(), pitch.cos());
    let room = |pitch: f32| {
        let blocked = |step: &f32| {
            let at = centre + back(pitch) * *step;
            top(v2(at.x, at.z)) > at.y - 0.3 || at.y < 0.35
        };
        let steps = (3..).map(|i| i as f32 * 0.25).take_while(|s| *s < wanted);
        steps.into_iter().find(blocked).map_or(wanted, |s| (s - 0.4).max(0.9))
    };
    let (mut free, mut climb) = (wanted, 0.0);
    if deep > 0.5 {
        free = room(pitch);
        while free < 4.0 && pitch + climb < 1.3 {
            climb += 0.1;
            free = room(pitch + climb);
        }
    }
    *higher += (climb - *higher) * (1.0 - (-7.0 * dt).exp());
    let pitch = pitch + *higher * deep;
    if deep > 0.5 {
        free = room(pitch);
    }
    let up = Quat::from_rotation_y(-turn) * Vec3::new(0.0, pitch.cos(), -pitch.sin());
    *closer = if free < *closer || deep < 0.5 {
        free
    } else {
        *closer + (free - *closer) * (1.0 - (-4.0 * dt).exp())
    };
    let away = *closer;
    *transform = Transform::from_translation(centre + back(pitch) * away).looking_at(centre, up);
    if let Projection::Perspective(p) = &mut *projection {
        p.fov = fov;
        p.near = (away - 45.0).max(if deep > 0.5 { 0.12 } else { 0.5 });
        p.far = away + mix(110.0, 420.0);
    }
    for (mut at, mut seen) in &mut sky {
        at.translation = ground(land.mid);
        let show = deep > 0.01 && NOONSTEAD.holds(land.mid);
        seen.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
    }
    let light_now = if NOONSTEAD.holds(land.mid) { NOONSTEAD_LIGHT } else { MEADOW_LIGHT };
    // Changing this repaints every material, so small steps are left out.
    if look.light != light_now || (look.away - away).abs() > 0.05 {
        let now = Look { light: light_now, away, ..*look };
        look.set_if_neq(now);
    }

    // Folded figures would cast odd shadows, so the shadows leave first.
    let shadows = flat < 0.35;
    if light.shadow_maps_enabled != shadows {
        light.shadow_maps_enabled = shadows;
    }
    for mut v in &mut border {
        v.set_if_neq(if flat < 0.5 { Visibility::Inherited } else { Visibility::Hidden });
    }
    for (_, mut v) in &mut shafts {
        v.set_if_neq(if flat < 0.5 && deep < 0.5 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

fn flicker(
    time: Res<Time>,
    look: Res<Look>,
    mut flames: Query<&mut Transform, (With<Flame>, Without<Shaft>)>,
    mut shafts: Query<(&Shaft, &mut Transform), Without<Flame>>,
) {
    if look.calm {
        return;
    }
    let t = time.elapsed_secs();
    for mut f in &mut flames {
        f.scale.y = 0.55 + 0.08 * (t * 9.0).sin() + 0.04 * (t * 23.0).sin();
    }
    for (s, mut shaft) in &mut shafts {
        shaft.scale.x = 1.0 + 0.35 * (t * 0.5 + s.0 * 1.7).sin();
    }
}
