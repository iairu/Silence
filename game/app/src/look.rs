//! The blob material and the blurred masks it cuts its shapes from.

use crate::recipes::{Place, RECIPES};
use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::image::{
    CompressedImageFormats, ImageAddressMode, ImageFilterMode, ImageFormat, ImageSampler,
    ImageSamplerDescriptor, ImageType,
};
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
    pub layers: [Vec4; 4],
    #[uniform(100)]
    pub brush: Vec4,
    #[uniform(100)]
    pub map: Vec4,
    #[uniform(100)]
    pub look: Vec4,
    #[uniform(100)]
    pub tone: Vec4,
    #[uniform(100)]
    pub more: Vec4,
    #[texture(101)]
    #[sampler(102)]
    pub masks: Handle<Image>,
    #[texture(103)]
    pub gradients: Handle<Image>,
    #[texture(104)]
    pub strokes: Handle<Image>,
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
    /// 0 each thing's own blends, 1 all difference, 2 all exclusion, 3 none.
    pub blend: u32,
    /// How far the picture is worked out: 0 all of it, 1 only the cut masks,
    /// 2 the blended greys before the gradient map.
    pub step: u32,
    /// How strong the brush strokes and the saturating overlay are: 1 as designed.
    pub strokes: f32,
    pub rich: f32,
    /// Multiplies every blur radius.
    pub blur: f32,
    pub contrast: bool,
    pub calm: bool,
}

impl Default for Look {
    fn default() -> Self {
        Look {
            flat_goal: 0.0,
            flat: 0.0,
            blend: 0,
            step: 0,
            strokes: 1.0,
            rich: 1.0,
            blur: 1.0,
            contrast: false,
            calm: false,
        }
    }
}

/// Every material by name, created once.
#[derive(Resource, Default)]
pub struct Paint {
    pub masks: Handle<Image>,
    by_name: HashMap<&'static str, Handle<BlobMaterial>>,
}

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

/// All gradient maps in one picture, one row each.
fn gradient_image() -> Image {
    const WIDE: usize = 256;
    let color = |c: u32| Color::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8).to_linear();
    let mut data = Vec::with_capacity(WIDE * RECIPES.len() * 4);
    for r in &RECIPES {
        for x in 0..WIDE {
            let t = x as f32 / (WIDE - 1) as f32;
            let next = r.map.iter().position(|s| s.0 >= t).unwrap_or(r.map.len() - 1).max(1);
            let (from, to) = (r.map[next - 1], r.map[next]);
            let share = ((t - from.0) / (to.0 - from.0)).clamp(0.0, 1.0);
            data.extend(Srgba::from(color(from.1).mix(&color(to.1), share)).to_u8_array());
        }
    }
    let size =
        Extent3d { width: WIDE as u32, height: RECIPES.len() as u32, depth_or_array_layers: 1 };
    Image::new(
        size,
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Four kinds of brush strokes, one in each channel.
fn stroke_image() -> Image {
    Image::from_buffer(
        include_bytes!("../assets/strokes.png"),
        ImageType::Format(ImageFormat::Png),
        CompressedImageFormats::NONE,
        false,
        ImageSampler::Default,
        RenderAssetUsages::RENDER_WORLD,
    )
    .expect("strokes.png is part of the game")
}

impl Paint {
    pub fn get(&self, name: &str) -> Handle<BlobMaterial> {
        self.by_name[name].clone()
    }

    pub fn mix(images: &mut Assets<Image>, materials: &mut Assets<BlobMaterial>) -> Paint {
        let masks = images.add(mask_image(1.0));
        let gradients = images.add(gradient_image());
        let strokes = images.add(stroke_image());
        let by_name = RECIPES
            .iter()
            .enumerate()
            .map(|(row, r)| {
                let base = StandardMaterial {
                    perceptual_roughness: r.rough,
                    metallic: r.metal,
                    ..default()
                };
                let place = match r.place {
                    Place::Actor => 0.0,
                    Place::Scenery => 1.0,
                    Place::Ground => 2.0,
                };
                let extension = Blob {
                    layers: r.layers.each_ref().map(|l| {
                        let code = l.pattern as u32 + 8 * l.mode as u32;
                        Vec4::new(code as f32, l.amount, l.cut, l.soft)
                    }),
                    brush: Vec4::new(
                        r.brush.stroke as u32 as f32,
                        r.brush.amount,
                        r.brush.scale,
                        r.rich,
                    ),
                    map: Vec4::new((row as f32 + 0.5) / RECIPES.len() as f32, 0.0, 0.0, 0.0),
                    look: Vec4::new(r.scale, 0.0, 0.0, if place > 0.0 { 0.0 } else { RIM }),
                    tone: Vec4::new(r.base, r.accent, 0.0, r.glow),
                    more: Vec4::new(
                        place,
                        if r.place == Place::Ground { 0.5 } else { 0.1 },
                        0.0,
                        1.0,
                    ),
                    masks: masks.clone(),
                    gradients: gradients.clone(),
                    strokes: strokes.clone(),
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
            (blob.map.y, blob.map.z, blob.map.w) = (look.step as f32, look.strokes, look.rich);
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
