//! The blob material and the blurred masks it cuts its shapes from.

use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::render_resource::*;
use bevy::shader::ShaderRef;
use rpg_core::math::Rng;

pub type BlobMaterial = ExtendedMaterial<StandardMaterial, Blob>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Blob {
    #[uniform(100)]
    pub dark: LinearRgba,
    #[uniform(100)]
    pub mid: LinearRgba,
    #[uniform(100)]
    pub light: LinearRgba,
    #[uniform(100)]
    pub look: Vec4,
    #[uniform(100)]
    pub tone: Vec4,
    #[uniform(100)]
    pub more: Vec4,
    #[texture(101)]
    #[sampler(102)]
    pub masks: Handle<Image>,
}

impl MaterialExtension for Blob {
    fn fragment_shader() -> ShaderRef {
        "embedded://rpg_app/blob.wesl".into()
    }
}

/// What the player can change about the picture while playing.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct Look {
    /// Where the view is heading: 1 is 2D, 0 is 2.5D.
    pub flat_goal: f32,
    /// Where it is now.
    pub flat: f32,
    /// 0 plain, 1 difference, 2 exclusion.
    pub blend: u32,
    /// Multiplies every blur radius.
    pub blur: f32,
    pub contrast: bool,
    pub calm: bool,
}

impl Default for Look {
    fn default() -> Self {
        Look { flat_goal: 0.0, flat: 0.0, blend: 1, blur: 1.0, contrast: false, calm: false }
    }
}

/// Every material by name, created once.
#[derive(Resource, Default)]
pub struct Paint {
    pub masks: Handle<Image>,
    by_name: HashMap<&'static str, Handle<BlobMaterial>>,
}

/// One kind of surface: its gradient map, its layers and its PBR numbers.
struct Recipe {
    name: &'static str,
    /// Gradient map from dark over middle to light tones.
    map: [[u8; 3]; 3],
    /// Base tone, wide layer, narrow layer, glow.
    tone: [f32; 4],
    scale: f32,
    rough: f32,
    metal: f32,
    /// Part of the environment: near-monochrome, masks follow the world.
    world: bool,
}

const fn thing(name: &'static str, map: [[u8; 3]; 3], tone: [f32; 4], scale: f32) -> Recipe {
    Recipe { name, map, tone, scale, rough: 0.75, metal: 0.0, world: false }
}

const fn world(name: &'static str, map: [[u8; 3]; 3], tone: [f32; 4], scale: f32) -> Recipe {
    Recipe { name, map, tone, scale, rough: 0.95, metal: 0.0, world: true }
}

/// The environment stays close to grey with a hint of green or violet.
/// Colour belongs to the things you act on, each kind with its own map.
#[rustfmt::skip]
const RECIPES: [Recipe; 19] = [
    world("ground", [[34, 38, 44], [118, 128, 116], [214, 218, 196]], [0.66, 0.16, 0.06, 0.0], 0.03),
    world("far", [[60, 66, 78], [138, 146, 148], [214, 218, 210]], [0.60, 0.14, 0.05, 0.0], 0.018),
    world("sand", [[52, 48, 50], [150, 142, 128], [232, 224, 202]], [0.78, 0.18, 0.12, 0.0], 0.09),
    world("leaf", [[22, 32, 38], [84, 106, 98], [184, 204, 172]], [0.56, 0.24, 0.16, 0.0], 0.12),
    world("bark", [[28, 24, 32], [92, 82, 84], [178, 166, 154]], [0.48, 0.20, 0.14, 0.0], 0.20),
    world("rock", [[34, 34, 46], [120, 120, 130], [220, 220, 222]], [0.62, 0.24, 0.14, 0.0], 0.14),
    thing("cloth", [[16, 18, 66], [46, 92, 200], [150, 214, 255]], [0.58, 0.18, 0.12, 0.0], 0.5),
    thing("skin", [[92, 38, 48], [226, 152, 120], [255, 226, 196]], [0.72, 0.06, 0.04, 0.0], 0.3),
    Recipe { rough: 0.3, metal: 0.6, ..thing("steel", [[30, 34, 62], [138, 152, 186], [250, 252, 255]], [0.85, 0.22, 0.16, 0.0], 0.4) },
    thing("wood", [[46, 20, 26], [156, 92, 52], [244, 196, 128]], [0.55, 0.20, 0.14, 0.0], 0.7),
    thing("boar", [[58, 10, 26], [196, 74, 40], [255, 190, 110]], [0.58, 0.20, 0.14, 0.0], 0.6),
    thing("spitter", [[40, 10, 70], [160, 60, 176], [255, 176, 226]], [0.58, 0.22, 0.16, 0.0], 0.6),
    thing("mauler", [[62, 30, 8], [206, 140, 30], [255, 232, 130]], [0.60, 0.22, 0.14, 0.0], 0.5),
    thing("warden", [[30, 4, 36], [168, 26, 62], [255, 140, 120]], [0.56, 0.24, 0.18, 0.0], 0.4),
    thing("dark", [[12, 10, 22], [48, 42, 66], [130, 122, 156]], [0.36, 0.10, 0.08, 0.0], 0.4),
    thing("bone", [[84, 62, 72], [220, 204, 178], [255, 252, 238]], [0.80, 0.12, 0.08, 0.0], 0.4),
    thing("fire", [[190, 30, 10], [255, 130, 20], [255, 236, 130]], [0.80, 0.30, 0.20, 0.7], 0.6),
    thing("wave", [[20, 60, 190], [60, 190, 255], [220, 255, 255]], [0.80, 0.30, 0.20, 0.6], 0.5),
    thing("seeker", [[90, 20, 190], [180, 110, 255], [246, 226, 255]], [0.80, 0.30, 0.20, 0.6], 0.5),
];

/// How dark the rim around characters is.
const RIM: f32 = 0.55;

pub const SIZE: usize = 256;

/// Grey noise, blurred three times over by three radii. Blurring noise and
/// then cutting it is what makes the round, organic shapes.
pub fn make_masks(blur: f32) -> Vec<u8> {
    let mut rng = Rng::new(0x5EED);
    let mut out = vec![255u8; SIZE * SIZE * 4];
    for (channel, radius) in [(0, 13.0), (1, 7.0), (2, 3.5)] {
        let mut field: Vec<f32> = (0..SIZE * SIZE).map(|_| rng.unit()).collect();
        let r = ((radius * blur) as usize).clamp(1, SIZE / 6);
        // Three box blurs in a row are as good as a gaussian one.
        for _ in 0..3 {
            box_blur(&mut field, r, 1, SIZE);
            box_blur(&mut field, r, SIZE, 1);
        }
        // Blurring greys the noise out, so stretch it back to full range.
        let n = field.len() as f32;
        let mean = field.iter().sum::<f32>() / n;
        let spread = (field.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / n).sqrt().max(1e-6);
        for (i, v) in field.iter().enumerate() {
            let v = 0.5 + (v - mean) / spread * 0.2;
            out[i * 4 + channel] = (v.clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    out
}

/// Blurs every line of the image along one axis, wrapping at the edges.
fn box_blur(field: &mut [f32], r: usize, along: usize, across: usize) {
    let mut line = vec![0.0; SIZE];
    let share = 1.0 / (2 * r + 1) as f32;
    for l in 0..SIZE {
        for (i, v) in line.iter_mut().enumerate() {
            *v = field[l * across + i * along];
        }
        let mut sum: f32 = (0..2 * r + 1).map(|i| line[(i + SIZE - r) % SIZE]).sum();
        for i in 0..SIZE {
            field[l * across + i * along] = sum * share;
            sum += line[(i + r + 1) % SIZE] - line[(i + SIZE - r) % SIZE];
        }
    }
}

fn mask_image(blur: f32) -> Image {
    let size = Extent3d { width: SIZE as u32, height: SIZE as u32, depth_or_array_layers: 1 };
    let mut image = Image::new(
        size,
        TextureDimension::D2,
        make_masks(blur),
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

impl Paint {
    pub fn get(&self, name: &str) -> Handle<BlobMaterial> {
        self.by_name[name].clone()
    }

    pub fn mix(images: &mut Assets<Image>, materials: &mut Assets<BlobMaterial>) -> Paint {
        let masks = images.add(mask_image(1.0));
        let color = |c: [u8; 3]| Color::srgb_u8(c[0], c[1], c[2]).to_linear();
        let by_name = RECIPES
            .iter()
            .map(|r| {
                let base = StandardMaterial {
                    perceptual_roughness: r.rough,
                    metallic: r.metal,
                    ..default()
                };
                let extension = Blob {
                    dark: color(r.map[0]),
                    mid: color(r.map[1]),
                    light: color(r.map[2]),
                    look: Vec4::new(r.scale, 1.0, 0.0, if r.world { 0.0 } else { RIM }),
                    tone: r.tone.into(),
                    more: if r.world { Vec4::new(1.0, 0.5, 0.0, 1.0) } else { Vec4::W },
                    masks: masks.clone(),
                };
                (r.name, materials.add(BlobMaterial { base, extension }))
            })
            .collect();
        Paint { masks, by_name }
    }
}

/// Moves the view towards its goal and keeps every material in step with it.
fn follow_look(
    time: Res<Time>,
    mut look: ResMut<Look>,
    mut shown: Local<Option<Look>>,
    paint: Res<Paint>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<BlobMaterial>>,
) {
    if look.flat != look.flat_goal {
        let step = if look.calm { 1.0 } else { time.delta_secs() * 1.6 };
        let gap = look.flat_goal - look.flat;
        look.flat =
            if gap.abs() <= step { look.flat_goal } else { look.flat + step * gap.signum() };
    }
    if *shown == Some(*look) {
        return;
    }
    if shown.is_some_and(|s| s.blur != look.blur) {
        // Same handle, new picture: the materials below pick it up.
        let _ = images.insert(&paint.masks, mask_image(look.blur));
    }
    *shown = Some(*look);
    let flat = smooth(look.flat);
    for handle in paint.by_name.values() {
        if let Some(mut m) = materials.get_mut(handle) {
            let blob = &mut m.extension;
            blob.look.y = look.blend as f32;
            blob.look.z = flat;
            if blob.look.w > 0.0 {
                blob.look.w = if look.contrast { 0.95 } else { RIM };
            }
            blob.more.z = look.contrast as u32 as f32;
            blob.more.w = !look.calm as u32 as f32;
        }
    }
}

pub fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

pub struct LookPlugin;

impl Plugin for LookPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "blob.wesl");
        app.init_resource::<Look>()
            .add_plugins(MaterialPlugin::<BlobMaterial>::default())
            .add_systems(PostStartup, follow_look)
            .add_systems(PreUpdate, follow_look);
    }
}
