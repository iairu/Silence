// The look of the game, in four steps:
//   1. Gaussian-blurred noise is bent into patterns and cut by a curve.
//   2. Four such layers go over each other, each with its own blend mode.
//   3. PBR lighting turns the grey layers into light and shadow.
//   4. A gradient map, one per kind of object, turns the result into colour,
//      and colour blends add the accent, brush strokes and the sun.
//      Sunlight brings the colour out; shadow takes it away.
// What each kind of object uses is written in recipes.rs.
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::globals,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct Blob {
    // x: pattern + 8 * blend mode, y: amount, z: where the curve cuts, w: softness
    layers: array<vec4<f32>, 4>,
    // x: which stroke, y: amount, z: scale, w: saturating overlay
    brush: vec4<f32>,
    // x: row in the gradient picture, y: 1 shows only masks, 2 only greys,
    // z: strength of all strokes, w: strength of all overlays
    map: vec4<f32>,
    // x: mask scale, y: blend for all (0 = own), z: flatness (1 = 2D), w: rim strength
    look: vec4<f32>,
    // x: base tone, y: accent, w: glow
    tone: vec4<f32>,
    // x: 0 actor, 1 scenery, 2 ground, y: relief,
    // z: 1 for high contrast, w: 0 to hold the sun shafts still
    more: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> blob: Blob;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var masks: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var masks_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var gradients: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var strokes: texture_2d<f32>;

// Blend modes as in a paint program. They work on greys and on colours.
fn blend(mode: i32, a: vec3<f32>, b: vec3<f32>) -> vec3<f32> {
    switch mode {
        case 1: { return a * b; }                                    // multiply
        case 2: { return a + b - a * b; }                            // screen
        case 3: {                                                    // overlay
            return select(1.0 - 2.0 * (1.0 - a) * (1.0 - b), 2.0 * a * b, a < vec3(0.5));
        }
        case 4: { return (1.0 - 2.0 * b) * a * a + 2.0 * b * a; }    // soft light
        case 5: { return abs(a - b); }                               // difference
        case 6: { return a + b - 2.0 * a * b; }                      // exclusion
        case 7: { return min(a / max(1.0 - b, vec3(0.25)), vec3(1.0)); } // dodge
        default: { return a; }
    }
}

struct Patterns {
    wide: f32,
    middle: f32,
    narrow: f32,
    brushed: f32,
    up: f32,
};

fn pattern(which: i32, p: Patterns) -> f32 {
    switch which {
        case 0: { return p.wide; }
        case 1: { return p.middle; }
        case 2: { return p.narrow; }
        case 3: { return 1.0 - smoothstep(0.0, 0.16, abs(p.wide - p.middle)); }
        case 4: { return 0.5 + 0.5 * sin(p.up * 26.0 + (p.wide - 0.5) * 14.0); }
        case 5: { return p.brushed; }
        default: { return p.up; }
    }
}

// Lays one layer over the tone. The curve turns a soft pattern into an edge.
fn lay(under: f32, layer: vec4<f32>, p: Patterns, near: f32) -> f32 {
    let code = i32(layer.x + 0.5);
    let which = code % 8;
    let m = pattern(which, p);
    let w = max(fwidth(m), 0.004) + layer.w;
    let over = smoothstep(layer.z - w, layer.z + w, m);
    if blob.map.y > 0.5 && blob.map.y < 1.5 {
        return abs(under - over * 0.5);
    }
    var mode = code / 8;
    if blob.look.y > 0.5 {
        mode = 4 + i32(blob.look.y + 0.5);
        if mode > 6 { mode = 0; }
    }
    // Fine marks fade out with distance, so far ground keeps only big shapes.
    let amount = layer.y * select(1.0, near, which == 2);
    return mix(under, blend(mode, vec3(under), vec3(over)).x, amount);
}

// How much ink a brush stroke leaves here, from 0 to 1.
fn ink(uv: vec2<f32>, turn: f32) -> f32 {
    // Two sizes, one lying across, take turns so the strokes never repeat in rows.
    let one = textureSample(strokes, masks_sampler, uv);
    let two = textureSample(strokes, masks_sampler, vec2(uv.x * 0.8 + uv.y * 0.3, uv.y * 0.8 - uv.x * 0.3) + 0.37);
    let four = mix(one, two, turn);
    return 1.0 - smoothstep(0.10, 0.68, four[i32(blob.brush.x + 0.5)]);
}

fn gradient(tone: f32) -> vec3<f32> {
    // Stay half a dot inside the row, or its two ends would mix.
    let u = clamp(tone, 0.0, 1.0) * (255.0 / 256.0) + 0.5 / 256.0;
    return textureSampleLevel(gradients, masks_sampler, vec2(u, blob.map.x), 0.0).rgb;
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
    var up = 1.0 - in.uv.y;
    if blob.more.x > 1.5 {
        uv = in.world_position.xz;
        up = 0.5;
    } else if blob.more.x > 0.5 {
        // Scenery never turns, so the pattern can face the camera's side.
        // Undo the fold first, or it would slide while the view changes.
        let n = normalize(in.world_normal);
        let c = cos(flat * 1.5708);
        let s = sin(flat * 1.5708);
        let stood = vec3(n.x, c * n.y - s * n.z, s * n.y + c * n.z);
        uv = vec2(stood.x, (stood.y - stood.z) * 0.707);
        up = stood.y * 0.5 + 0.5;
    }
    // A sheet of texture runs around a thing twice as far as up it.
    let around = select(vec2(1.0), vec2(2.0, 1.0), blob.more.x < 0.5);
    let painted = uv * around * blob.brush.z;
    uv = uv * blob.look.x;
    var p: Patterns;
    // Red holds the widest blur, green the middle one, blue the narrowest.
    p.wide = textureSample(masks, masks_sampler, uv).r;
    p.middle = textureSample(masks, masks_sampler, uv * 1.9 + vec2(0.31, 0.17)).g;
    p.narrow = textureSample(masks, masks_sampler, uv * 3.1 + vec2(0.73, 0.58)).b;
    p.brushed = textureSample(masks, masks_sampler, uv * vec2(6.0, 0.7) + vec2(0.11, 0.43)).b;
    p.up = up;

    let near = 1.0 - smoothstep(26.0, 44.0, length(in.world_position.xz));
    // Patterns finer than the screen's dots would only flicker, so they fade.
    let dot_size = max(length(dpdx(uv)), length(dpdy(uv)));
    let seen = 1.0 - 0.8 * smoothstep(0.005, 0.016, dot_size);
    // High contrast keeps the scenery quiet.
    let quiet = seen * (1.0 - 0.75 * blob.more.z * step(0.5, blob.more.x));
    let quiet_ink = 1.0 - 0.75 * blob.more.z * step(0.5, blob.more.x);
    let masks_only = blob.map.y > 0.5 && blob.map.y < 1.5;
    var tone = select(blob.tone.x, 0.0, masks_only);
    for (var i = 0; i < 4; i++) {
        var layer = blob.layers[i];
        layer.y *= quiet;
        tone = lay(tone, layer, p, near);
    }
    let first = blob.layers[0];
    let shape = smoothstep(first.z - first.w - 0.02, first.z + first.w + 0.02,
        pattern(i32(first.x + 0.5) % 8, p));

    // Relief: the soft mask, before the cut, is also the height.
    let height = p.wide + p.middle * 0.5;
    let px = dpdx(in.world_position.xyz);
    let py = dpdy(in.world_position.xyz);
    let g = px * dpdx(height) / max(dot(px, px), 1e-6) + py * dpdy(height) / max(dot(py, py), 1e-6);
    pbr.N = normalize(pbr.N - g * blob.more.y * seen * (1.0 - flat));

    pbr.material.base_color = vec4(vec3(tone), 1.0);
    pbr.material.perceptual_roughness = clamp(
        pbr.material.perceptual_roughness - 0.25 * shape, 0.15, 1.0);

    let sun = shafts(in.world_position.xyz);
    let lit = grey(apply_pbr_lighting(pbr).rgb);
    // How much light arrives, apart from how pale the surface is.
    // In 2D the shadows are gone, so a soft light from the top left shapes things.
    let side = dot(normalize(in.world_normal), vec3(-0.45, 0.77, -0.45));
    let light = mix(clamp(lit / max(tone, 0.05), 0.0, 1.4), 0.5 + 0.42 * side, flat);

    var out: FragmentOutput;
    if blob.map.y > 0.5 {
        let plain = select(tone * light, tone, masks_only);
        out.color = main_pass_post_lighting_processing(pbr, vec4(vec3(plain), 1.0));
        return out;
    }

    let shown = clamp(tone * light, 0.0, 1.0);
    var color = gradient(shown);
    // The other end of the same gradient, laid over the first shape.
    color = mix(color, blend(6, color, gradient(1.0 - shown)), blob.tone.y * shape * quiet);
    // Colour comes alive in the sun and drains away in the shade.
    let open = smoothstep(0.3, 0.85, light);
    // Scenery is nearly grey until a sunbeam reaches it.
    let full = select(1.0, 0.6, blob.more.x > 0.5);
    let life = full * mix(0.35, 1.0, open) + 0.45 * sun * open;
    color = max(mix(vec3(grey(color)), color, life), vec3(0.0));
    // Overlay: a purer version of the colour over itself, in soft pools of light.
    let pure = clamp(mix(vec3(grey(color)), color, 1.9), vec3(0.0), vec3(1.0));
    let pool = smoothstep(0.35, 0.65, p.wide) * 0.6 + 0.4;
    color = mix(color, blend(3, color, pure), clamp(blob.brush.w * blob.map.w * pool * open, 0.0, 1.0));
    // Multiply: strokes in the thing's own dark ink, never plain black.
    let stroke_dot = max(length(dpdx(painted)), length(dpdy(painted)));
    let wet = ink(painted, smoothstep(0.47, 0.53, p.wide)) * (1.0 - 0.85 * smoothstep(0.012, 0.04, stroke_dot));
    let dye = mix(vec3(0.25), gradient(0.3), 0.75);
    color = mix(color, blend(1, color, dye), clamp(wet * blob.brush.y * blob.map.z * quiet_ink, 0.0, 1.0));
    // Shade is multiplied with cold blue, sunbeams are dodged in with gold.
    color = mix(blend(1, color, vec3(0.62, 0.72, 1.0)), color, open);
    color = mix(color, blend(7, color, vec3(0.42, 0.30, 0.08)), sun * open);
    color += gradient(0.85) * blob.tone.w * 0.35;

    // A dark rim keeps characters readable against any ground.
    let rim = 1.0 - abs(dot(normalize(pbr.world_normal), pbr.V));
    color *= 1.0 - blob.look.w * smoothstep(0.62, 0.72, rim);

    out.color = main_pass_post_lighting_processing(pbr, vec4(color, 1.0));
    return out;
}
