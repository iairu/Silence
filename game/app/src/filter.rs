//! Colour curves and two layers over the whole picture, set in the page's debug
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

#[derive(Component, ExtractComponent, ShaderType, Clone, Copy)]
#[extract_app(RenderApp)]
pub struct Filter {
    /// What each brightness of red, green and blue turns into.
    table: [Vec4; STEPS],
    /// Up and down, then left and right: which channel, and how far it is
    /// blurred, in pixels of a screen 1080 pixels high.
    blur: Vec4,
    /// How much of each layer shows over the picture below it, then the
    /// saturation of each, 1 being unchanged.
    tone: Vec4,
    /// The gradient map of each layer: its dark, middle and light colour. The
    /// first of each three also holds how strong the map is.
    map: [Vec4; 6],
}

impl Default for Filter {
    fn default() -> Self {
        Filter {
            table: std::array::from_fn(|i| Vec4::splat(i as f32 / (STEPS - 1) as f32)),
            blur: Vec4::ZERO,
            tone: Vec4::new(0.0, 0.0, 1.0, 1.0),
            map: [Vec4::ZERO; 6],
        }
    }
}

impl Filter {
    /// The table goes red, green, blue, red, green, blue and so on. The layers
    /// are listed at `set_filter`.
    pub fn read(values: &[f32], layers: &[f32]) -> Option<Filter> {
        let ok = values.len() == STEPS * 3
            && layers.len() == LAYER * 2
            && values.iter().chain(layers).all(|v| v.is_finite());
        let (a, b) = (layers.get(..LAYER)?, layers.get(LAYER..)?);
        ok.then(|| Filter {
            table: std::array::from_fn(|i| {
                Vec3::from_slice(&values[i * 3..]).clamp(Vec3::ZERO, Vec3::ONE).extend(1.0)
            }),
            tone: Vec4::new(a[2], b[2], a[3], b[3])
                .clamp(Vec4::ZERO, Vec4::new(1.0, 1.0, 2.0, 2.0)),
            map: std::array::from_fn(|i| {
                let one = if i < 3 { a } else { b };
                Vec3::from_slice(&one[5 + i % 3 * 3..]).extend(one[4]).clamp(Vec4::ZERO, Vec4::ONE)
            }),
            blur: Vec4::new(a[0], a[1], b[0], b[1])
                .clamp(Vec4::ZERO, Vec4::new(2.0, 24.0, 2.0, 24.0)),
        })
    }

    fn changes_nothing(&self) -> bool {
        let straight = Filter::default().table;
        let apart = |(a, b): (&Vec4, &Vec4)| (*a - *b).truncate().abs().max_element();
        let idle = |opacity: f32, size: f32, saturation: f32, map: f32| {
            opacity == 0.0 || (size == 0.0 && saturation == 1.0 && map == 0.0)
        };
        idle(self.tone.x, self.blur.y, self.tone.z, self.map[0].w)
            && idle(self.tone.y, self.blur.w, self.tone.w, self.map[3].w)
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
