//! Colour curves and three layers over the whole picture, set in the page's debug
//! panel. Each layer has one channel blurred, its own saturation and its own
//! gradient map. All of it happens in one step, to stay quick on phones.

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
/// Numbers for one layer.
const LAYER: usize = 14;
/// Blurred up and down, left and right, and up and down once more.
const LAYERS: usize = 3;
/// The widest blur, in pixels of a screen 1080 pixels high.
const WIDEST: f32 = 60.0;

#[derive(Component, ExtractComponent, ShaderType, Clone, Copy)]
#[extract_app(RenderApp)]
pub struct Filter {
    /// What each brightness of red, green and blue turns into.
    table: [Vec4; STEPS],
    /// Each layer: which channel, how far it is blurred, how much of it shows
    /// over the picture below it, and its saturation, 1 being unchanged.
    layers: [Vec4; LAYERS],
    /// The gradient map of each layer: its dark, middle and light colour. The
    /// first of each three also holds how strong the map is.
    map: [Vec4; 3 * LAYERS],
}

impl Default for Filter {
    fn default() -> Self {
        Filter {
            table: std::array::from_fn(|i| Vec4::splat(i as f32 / (STEPS - 1) as f32)),
            layers: [Vec4::W; LAYERS],
            map: [Vec4::ZERO; 3 * LAYERS],
        }
    }
}

impl Filter {
    /// The table goes red, green, blue, red, green, blue and so on. The layers
    /// are listed at `set_filter`.
    pub fn read(values: &[f32], layers: &[f32]) -> Option<Filter> {
        let ok = values.len() == STEPS * 3
            && layers.len() == LAYER * LAYERS
            && values.iter().chain(layers).all(|v| v.is_finite());
        ok.then(|| Filter {
            table: std::array::from_fn(|i| {
                Vec3::from_slice(&values[i * 3..]).clamp(Vec3::ZERO, Vec3::ONE).extend(1.0)
            }),
            layers: std::array::from_fn(|i| {
                Vec4::from_slice(&layers[i * LAYER..])
                    .clamp(Vec4::ZERO, Vec4::new(2.0, WIDEST, 1.0, 2.0))
            }),
            map: std::array::from_fn(|i| {
                let one = &layers[i / 3 * LAYER..];
                Vec3::from_slice(&one[5 + i % 3 * 3..]).extend(one[4]).clamp(Vec4::ZERO, Vec4::ONE)
            }),
        })
    }

    fn changes_nothing(&self) -> bool {
        let straight = Filter::default().table;
        let apart = |(a, b): (&Vec4, &Vec4)| (*a - *b).truncate().abs().max_element();
        let idle = |(i, l): (usize, &Vec4)| {
            l.z == 0.0 || (l.y == 0.0 && l.w == 1.0 && self.map[i * 3].w == 0.0)
        };
        self.layers.iter().enumerate().all(idle)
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
