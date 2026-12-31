// The look of the game, in four steps:
//   1. Gaussian-blurred noise masks, cut sharp by a curve, make blob shapes.
//   2. The shapes are laid over each other as grey layers with a difference
//      or exclusion blend.
//   3. PBR lighting turns the grey layers into light and shadow.
//   4. A gradient map, one per kind of object, turns the result into colour.
//      Sunlight brings the colour out; shadow takes it away.
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::globals,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct Blob {
    // The gradient map: colours for dark, middle and light tones.
    dark: vec4<f32>,
    mid: vec4<f32>,
    light: vec4<f32>,
    // x: mask scale, y: blend mode, z: flatness (1 = 2D), w: rim strength
    look: vec4<f32>,
    // x: base tone, y: wide layer, z: narrow layer, w: glow
    tone: vec4<f32>,
    // x: 1 for the environment (masks follow the world), y: relief,
    // z: 1 for high contrast, w: 0 to hold the sun shafts still
    more: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> blob: Blob;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var masks: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var masks_sampler: sampler;

// The curve: everything soft in a blurred mask becomes a clean edge.
fn cut(m: f32, at: f32) -> f32 {
    let w = max(fwidth(m), 0.004);
    return smoothstep(at - w, at + w, m);
}

fn blend(under: f32, over: f32) -> f32 {
    if blob.look.y < 0.5 {
        return under * (1.0 - over);             // plain
    } else if blob.look.y < 1.5 {
        return abs(under - over);                // difference
    }
    return under + over - 2.0 * under * over;    // exclusion
}

fn gradient(tone: f32) -> vec3<f32> {
    let t = clamp(tone, 0.0, 1.0);
    if t < 0.5 {
        return mix(blob.dark.rgb, blob.mid.rgb, t * 2.0);
    }
    return mix(blob.mid.rgb, blob.light.rgb, t * 2.0 - 1.0);
}

fn grey(c: vec3<f32>) -> f32 {
    return dot(c, vec3(0.2126, 0.7152, 0.0722));
}

// Bands of sunlight lying on the world, drifting slowly.
fn shafts(p: vec3<f32>) -> f32 {
    let across = p.x * 0.83 + p.z * 0.35 + p.y * 0.6;
    let drift = globals.time * 0.004 * blob.more.w;
    let m = textureSample(masks, masks_sampler, vec2(across * 0.012 + drift, 0.37)).r;
    return smoothstep(0.5, 0.62, m);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    let flat = blob.look.z;

    var uv = in.uv;
    if blob.more.x > 0.5 {
        uv = in.world_position.xz;
    }
    uv = uv * blob.look.x;
    // Red holds the widest blur, green the middle one, blue the narrowest.
    let big = textureSample(masks, masks_sampler, uv).r;
    let mid = textureSample(masks, masks_sampler, uv * 1.9 + vec2(0.31, 0.17)).g;
    let fine = textureSample(masks, masks_sampler, uv * 3.1 + vec2(0.73, 0.58)).b;

    // Fine marks fade out with distance, so far ground keeps only big shapes.
    let near = 1.0 - smoothstep(26.0, 44.0, length(in.world_position.xz));
    let m_big = cut(big, 0.55);
    let m_mid = cut(mid, 0.6);
    let m_fine = cut(fine, 0.76) * near;

    let quiet = 1.0 - 0.75 * blob.more.z * blob.more.x;
    var tone = blob.tone.x;
    tone = blend(tone, blob.tone.y * m_big * quiet);
    tone = blend(tone, blob.tone.z * m_mid * quiet);
    tone = blend(tone, blob.tone.z * 0.5 * m_fine * quiet);

    // Relief: the soft mask, before the cut, is also the height.
    let height = big + mid * 0.5;
    let px = dpdx(in.world_position.xyz);
    let py = dpdy(in.world_position.xyz);
    let g = px * dpdx(height) / max(dot(px, px), 1e-6) + py * dpdy(height) / max(dot(py, py), 1e-6);
    pbr.N = normalize(pbr.N - g * blob.more.y * (1.0 - flat));

    pbr.material.base_color = vec4(vec3(tone), 1.0);
    pbr.material.perceptual_roughness = clamp(
        pbr.material.perceptual_roughness - 0.25 * m_mid + 0.1 * m_big, 0.15, 1.0);

    let sun = shafts(in.world_position.xyz);
    let lit = grey(apply_pbr_lighting(pbr).rgb);
    // How much light arrives, apart from how pale the surface is.
    let light = mix(clamp(lit / max(tone, 0.05), 0.0, 1.4), 0.8, flat);
    let shown = tone * light * (1.0 + 0.22 * sun);

    var color = gradient(shown);
    // Colour comes alive in the sun and drains away in the shade.
    let life = mix(0.3, 1.0, smoothstep(0.3, 0.85, light)) + 0.3 * sun * smoothstep(0.4, 0.8, light);
    color = max(mix(vec3(grey(color)), color, life), vec3(0.0));
    color += blob.light.rgb * blob.tone.w * 0.35;

    // A dark rim keeps characters readable against any ground.
    let rim = 1.0 - abs(dot(normalize(pbr.world_normal), pbr.V));
    color *= 1.0 - blob.look.w * smoothstep(0.62, 0.72, rim);

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, vec4(color, 1.0));
    return out;
}
