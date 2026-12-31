//! Everything that stays put: ground, pond, light and camera. Also the trick
//! that folds the 2.5D world into its own 2D map.
//!
//! For the map the camera rises, looks straight down through a very long lens, and every
//! figure tips onto its back so that its front faces up, like a page of a
//! pop-up book being closed. One set of models serves both.

use crate::Game;
use crate::brushwork;
use crate::look::{BlobMaterial, Look, Paint};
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
use rpg_core::math::{Rng, V2, v2};
use rpg_core::world::{CAMP, HALF_H, HALF_W, POND, PROPS, Prop};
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
    let (pond, radius) = POND;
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
    for (prop, at, size) in PROPS {
        commands.spawn(Stands(at)).with_children(|p| match prop {
            Prop::Tree => tree(p, &part, &ball, &trunk, size),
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
        });
    }
    // A loose ring of trees shows where the meadow ends.
    for i in 0..52 {
        let a = TAU * i as f32 / 52.0;
        let wobble = 1.0 + 0.05 * (i as f32 * 2.4).sin();
        let at = v2(a.cos() * (HALF_W + 9.0) * wobble, a.sin() * (HALF_H + 8.0) * wobble);
        commands
            .spawn(Stands(at))
            .with_children(|p| tree(p, &part, &ball, &trunk, 1.1 + 0.3 * (i as f32 * 1.7).cos()));
    }
    // Grass grows in patches, and thickest around the feet of trees and rocks:
    // there the ground's strokes cut back into the thing, as in the paintings.
    let tuft = meshes.add(brushwork::tuft());
    let mut rng = Rng::new(0x6EA55);
    let feet = PROPS.iter().flat_map(|&(_, at, size)| [(at, size * 1.1); 5]);
    let patches: Vec<_> = (0..42)
        .map(|_| {
            let (x, y) = (rng.unit() * 2.0 - 1.0, rng.unit() * 2.0 - 1.0);
            (v2(x * HALF_W, y * HALF_H), 1.3)
        })
        .collect();
    for (near, spread) in feet.chain(patches.iter().flat_map(|&p| [p; 5])) {
        let a = rng.unit() * TAU;
        let at = v2(near.x + a.cos() * spread, near.y + a.sin() * spread * rng.unit());
        let size = 0.7 + 0.7 * rng.unit();
        if at.dist(pond) < radius + 0.6 || at.dist(CAMP) < 1.6 {
            continue;
        }
        commands.spawn(Stands(at)).with_children(|p| {
            let mut blades = part(&tuft, "grass", Vec3::ZERO, Vec3::splat(size));
            blades.2.rotation = Quat::from_rotation_y(a.sin() * 0.5);
            p.spawn((blades, NotShadowCaster));
        });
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
    commands.spawn(Stands(CAMP)).with_children(|p| {
        for turn in [0.4, 1.5, 2.6] {
            p.spawn((
                Mesh3d(trunk.clone()),
                MeshMaterial3d(paint.get("wood")),
                Transform::from_xyz(0.0, 0.15, 0.0)
                    .with_rotation(Quat::from_rotation_y(turn) * Quat::from_rotation_z(FRAC_PI_2))
                    .with_scale(Vec3::new(0.5, 0.65, 0.5)),
            ));
        }
        p.spawn((
            part(&stone, "fire", Vec3::new(0.0, 0.55, 0.0), Vec3::new(0.3, 0.55, 0.3)),
            Flame,
            NotShadowCaster,
        ));
    });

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
    part: &impl Fn(&Handle<Mesh>, &str, Vec3, Vec3) -> (Mesh3d, MeshMaterial3d<BlobMaterial>, Transform),
    ball: &Handle<Mesh>,
    trunk: &Handle<Mesh>,
    size: f32,
) {
    p.spawn(part(trunk, "bark", Vec3::Y * 0.8 * size, Vec3::splat(size)));
    for (x, y, z, r) in [(0.0, 2.3, 0.0, 1.05), (0.7, 1.9, 0.2, 0.7), (-0.65, 2.0, -0.1, 0.75)] {
        p.spawn(part(ball, "leaf", Vec3::new(x, y, z) * size, Vec3::splat(r * size)));
    }
}

/// Tips everything that stands onto its back as the map opens. Things
/// further south end up higher, so they are drawn in front, as in any 2D game.
fn fold(look: Res<Look>, mut standing: Query<(&Stands, &mut Transform)>) {
    let flat = crate::flatness(&look);
    for (s, mut t) in &mut standing {
        let layer = 0.6 + (s.0.y + 30.0) / 60.0 * 16.0;
        t.translation = ground(s.0) + Vec3::Y * (flat * layer);
        t.rotation = Quat::from_rotation_x(-FRAC_PI_2 * flat);
        t.scale = Vec3::new(1.0, 1.0, 1.0 - 0.65 * flat);
    }
}

fn aim_camera(
    game: Res<Game>,
    look: Res<Look>,
    time: Res<Time>,
    mut shake: Local<f32>,
    mut spot: Local<Option<Vec3>>,
    mut light: Single<&mut DirectionalLight>,
    camera: Single<(&mut Transform, &mut Projection, &Camera), With<Camera3d>>,
    mut shafts: Query<(&Shaft, &mut Visibility)>,
) {
    let (mut transform, mut projection, camera) = camera.into_inner();
    let flat = crate::flatness(&look);
    let dt = time.delta_secs();

    let goal = ground(game.rules.body.at);
    let spot = spot.get_or_insert(goal);
    *spot = spot.lerp(goal, 1.0 - (-7.0 * dt).exp());

    use rpg_core::Event::*;
    for e in &game.events {
        *shake = match e {
            Hurt { .. } | Released { .. } => 0.35,
            Parried { .. } | Ring { .. } => 0.22,
            Hit { heavy: true, .. } => 0.15,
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
    let whole = (HALF_H * 2.0 + 4.0).max((HALF_W * 2.0 + 4.0) / aspect);
    let tall = close + (whole - close) * flat;
    let fov = f32::to_radians(38.0) * (1.0 - flat) + f32::to_radians(2.5) * flat;
    let away = tall * 0.5 / (fov * 0.5).tan();
    let pitch = f32::to_radians(48.0) * (1.0 - flat) + FRAC_PI_2 * flat;
    let back = Vec3::new(0.0, pitch.sin(), pitch.cos());
    let up = Vec3::new(0.0, pitch.cos(), -pitch.sin());
    // Lift the aim a little: figures rise up the screen from their feet.
    let centre = (*spot + jolt + Vec3::Y * 0.6) * (1.0 - flat);
    *transform = Transform::from_translation(centre + back * away).looking_at(centre, up);
    if let Projection::Perspective(p) = &mut *projection {
        p.fov = fov;
        p.near = (away - 45.0).max(0.5);
        p.far = away + 110.0;
    }

    // Folded figures would cast odd shadows, so the shadows leave first.
    let shadows = flat < 0.35;
    if light.shadow_maps_enabled != shadows {
        light.shadow_maps_enabled = shadows;
    }
    for (_, mut v) in &mut shafts {
        v.set_if_neq(if flat < 0.5 { Visibility::Inherited } else { Visibility::Hidden });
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
