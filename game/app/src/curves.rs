//! Colour curves over the whole picture, set in the page's debug panel.

use crate::bridge::with;
use bevy::asset::embedded_asset;
use bevy::core_pipeline::fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin};
use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::extract_component::ExtractComponent;
use bevy::render::render_resource::ShaderType;
use bevy::shader::ShaderRef;

/// Steps from black to white. The shader draws straight lines between them.
pub const STEPS: usize = 64;

/// What each brightness of red, green and blue turns into.
#[derive(Component, ExtractComponent, ShaderType, Clone, Copy)]
#[extract_app(RenderApp)]
pub struct Curves {
    table: [Vec4; STEPS],
}

impl Default for Curves {
    fn default() -> Self {
        Curves { table: std::array::from_fn(|i| Vec4::splat(i as f32 / (STEPS - 1) as f32)) }
    }
}

impl Curves {
    /// From red, green, blue, red, green, blue and so on.
    pub fn read(values: &[f32]) -> Option<Curves> {
        let ok = values.len() == STEPS * 3 && values.iter().all(|v| v.is_finite());
        ok.then(|| Curves {
            table: std::array::from_fn(|i| {
                Vec3::from_slice(&values[i * 3..]).clamp(Vec3::ZERO, Vec3::ONE).extend(1.0)
            }),
        })
    }

    fn changes_nothing(&self) -> bool {
        self.table
            .iter()
            .zip(Curves::default().table)
            .all(|(a, b)| (*a - b).truncate().abs().max_element() < 0.001)
    }
}

impl FullscreenMaterial for Curves {
    fn fragment_shader() -> ShaderRef {
        "embedded://rpg_app/curves.wesl".into()
    }
}

/// Straight curves take the whole step away again, so they cost nothing.
fn follow_page(mut commands: Commands, camera: Query<Entity, With<Camera3d>>) {
    let Ok(camera) = camera.single() else { return };
    let Some(curves) = with(|b| b.curves.take()) else { return };
    if curves.changes_nothing() {
        commands.entity(camera).remove::<Curves>();
    } else {
        commands.entity(camera).insert(curves);
    }
}

pub struct CurvesPlugin;

impl Plugin for CurvesPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "curves.wesl");
        app.add_plugins(FullscreenMaterialPlugin::<Curves>::default())
            .add_systems(Update, follow_page);
    }
}
