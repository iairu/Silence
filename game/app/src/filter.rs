//! Colour curves and channel blurs over the whole picture, set in the page's
//! debug panel. All of it happens in one step, to stay quick on phones.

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

#[derive(Component, ExtractComponent, ShaderType, Clone, Copy)]
#[extract_app(RenderApp)]
pub struct Filter {
    /// What each brightness of red, green and blue turns into.
    table: [Vec4; STEPS],
    /// Up and down, then left and right: which channel, and how far it is
    /// blurred, in pixels of a screen 1080 pixels high.
    blur: Vec4,
    /// How much of each blur shows over the sharp picture: up and down, then
    /// left and right.
    opacity: Vec4,
}

impl Default for Filter {
    fn default() -> Self {
        Filter {
            table: std::array::from_fn(|i| Vec4::splat(i as f32 / (STEPS - 1) as f32)),
            blur: Vec4::ZERO,
            opacity: Vec4::ZERO,
        }
    }
}

impl Filter {
    /// The table goes red, green, blue, red, green, blue and so on.
    pub fn read(values: &[f32], blur: &[f32]) -> Option<Filter> {
        let ok = values.len() == STEPS * 3
            && blur.len() == 6
            && values.iter().chain(blur).all(|v| v.is_finite());
        ok.then(|| Filter {
            table: std::array::from_fn(|i| {
                Vec3::from_slice(&values[i * 3..]).clamp(Vec3::ZERO, Vec3::ONE).extend(1.0)
            }),
            opacity: Vec4::new(blur[4], blur[5], 0.0, 0.0).clamp(Vec4::ZERO, Vec4::ONE),
            blur: Vec4::from_slice(blur).clamp(Vec4::ZERO, Vec4::new(2.0, 24.0, 2.0, 24.0)),
        })
    }

    fn changes_nothing(&self) -> bool {
        let straight = Filter::default().table;
        let apart = |(a, b): (&Vec4, &Vec4)| (*a - *b).truncate().abs().max_element();
        self.blur.y * self.opacity.x + self.blur.w * self.opacity.y == 0.0
            && self.table.iter().zip(&straight).map(apart).all(|d| d < 0.001)
    }
}

impl FullscreenMaterial for Filter {
    fn fragment_shader() -> ShaderRef {
        "embedded://rpg_app/filter.wesl".into()
    }
}

/// A filter that changes nothing takes the whole step away again, so it costs nothing.
fn follow_page(mut commands: Commands, camera: Query<Entity, With<Camera3d>>) {
    let Ok(camera) = camera.single() else { return };
    let Some(filter) = with(|b| b.filter.take()) else { return };
    if filter.changes_nothing() {
        commands.entity(camera).remove::<Filter>();
    } else {
        commands.entity(camera).insert(filter);
    }
}

pub struct FilterPlugin;

impl Plugin for FilterPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "filter.wesl");
        app.add_plugins(FullscreenMaterialPlugin::<Filter>::default())
            .add_systems(Update, follow_page);
    }
}
