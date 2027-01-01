// The look of the game, in four steps:
//   1. Gaussian-blurred noise is bent into patterns and cut by a curve.
//   2. Four such layers go over each other, all with a difference blend.
//   3. PBR lighting turns the grey layers into light and shadow.
//   4. A gradient map, one per kind of object, turns the result into colour,
//      and colour blends add the accent, brush strokes and the sun.
//      Sunlight brings the colour out; shadow takes it away.
// What each kind of object uses is written in recipes.rs.
// Things are built from cards, one brush stroke each, made in brushwork.rs.
// A stroke has one flat tone, and its edge is the edge of the painted stroke.
import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    mesh_functions,
    mesh_view_bindings::{globals, view},
    view_transformations::{direction_view_to_world, position_world_to_clip},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct Blob {
    // x: pattern, y: amount, z: where the curve cuts, w: softness
    layers: array<vec4<f32>, 4>,
    // x: which stroke, y: amount, z: scale, w: saturating overlay
    brush: vec4<f32>,
    // x: row in the gradient picture, y: 1 shows only masks, 2 only greys,
    // z: strength of all strokes, w: strength of all overlays
    map: vec4<f32>,
    // x: mask scale, y: base blend (0 = difference), z: flatness (1 = 2D), w: rim strength
    look: vec4<f32>,
    // x: base tone, y: accent, z: how pale a spirit sees it, w: glow
    tone: vec4<f32>,
    // x: 0 actor, 1 scenery, 2 ground, y: relief,
    // z: 1 for high contrast, w: 0 to hold the sun shafts still
    more: vec4<f32>,
    // y: 1 a flat wall or roof.
    // x: 1 the town's own ground painting, 2 a thing in a town,
    // z: how far the camera is, if this may hide the player
    town: vec4<f32>,
    // What shade multiplies with, and how sunlight tints people.
    shade: vec4<f32>,
    sun: vec4<f32>,
    // xyz: where the player stands, w: how much of a strong red is kept (1 is all).
    walker: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> blob: Blob;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var masks: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var masks_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var gradients: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var strokes: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var dabs: texture_2d<f32>;

// Blend modes as in a paint program. They work on greys and on colours.
fn blend(mode: i32, a: vec3<f32>, b: vec3<f32>) -> vec3<f32> {
    switch mode {
        case 1: { return a * b; }                                    // multiply
        case 3: {                                                    // overlay
            return select(1.0 - 2.0 * (1.0 - a) * (1.0 - b), 2.0 * a * b, a < vec3(0.5));
        }
        case 5: { return abs(a - b); }                               // difference
        case 6: { return a + b - 2.0 * a * b; }                      // exclusion
        case 7: { return min(a / max(1.0 - b, vec3(0.25)), vec3(1.0)); } // dodge
        default: { return a; }
    }
}

struct Patterns {
    wide: f32,
    middle: f32,
    brushed: f32,
    up: f32,
};

fn pattern(which: i32, p: Patterns) -> f32 {
    switch which {
        case 0: { return p.wide; }
        case 1: { return p.middle; }
        case 2: { return 1.0 - smoothstep(0.0, 0.16, abs(p.wide - p.middle)); }
        case 3: { return 0.5 + 0.5 * sin(p.up * 26.0 + (p.wide - 0.5) * 14.0); }
        case 4: { return p.brushed; }
        default: { return p.up; }
    }
}

// Lays one layer over the tone. The curve turns a soft pattern into an edge.
fn lay(under: f32, layer: vec4<f32>, p: Patterns) -> f32 {
    let m = pattern(i32(layer.x + 0.5), p);
    let w = max(fwidth(m), 0.004) + layer.w;
    let over = smoothstep(layer.z - w, layer.z + w, m);
    if blob.map.y > 0.5 && blob.map.y < 1.5 {
        return abs(under - over * 0.5);
    }
    let mode = select(select(5, 6, blob.look.y > 0.5), 0, blob.look.y > 1.5);
    return mix(under, blend(mode, vec3(under), vec3(over)).x, layer.y);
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

// Reds far purer than everything around them are drawn in to a warm brick. Orange,
// gold and skin hold little more red than green, so they stay as they are.
fn calm_reds(c: vec3<f32>) -> vec3<f32> {
    let seen = sqrt(max(c, vec3(0.0)));
    let other = max(seen.g, seen.b);
    let cut = max(seen.r - other - 0.26, 0.0) * (1.0 - blob.walker.w);
    // What is taken away comes back as a little grey, so nothing turns dark.
    let calm = vec3(seen.r - cut, seen.gb) + 0.22 * cut;
    return calm * calm;
}

// The wind here and now: long gusts, and a quick flutter in them.
fn wind(p: vec3<f32>) -> vec3<f32> {
    let t = globals.time * blob.more.w;
    let gust = sin(t * 0.9 - p.x * 0.16 - p.z * 0.09) + 0.5 * sin(t * 1.7 - p.x * 0.31 + p.z * 0.2);
    let flutter = sin(t * 4.3 + p.x * 2.3 + p.y * 3.1 + p.z * 1.7);
    return vec3(0.8 * gust + 0.35 * flutter, 0.25 * flutter, 0.35 * gust) * blob.more.w;
}

// Bands of sunlight lying on the world, drifting slowly.
fn shafts(p: vec3<f32>) -> f32 {
    let across = p.x * 0.83 + p.z * 0.35 + p.y * 0.6;
    let drift = globals.time * 0.004 * blob.more.w;
    let m = textureSample(masks, masks_sampler, vec2(across * 0.012 + drift, 0.37)).r;
    return smoothstep(0.5, 0.62, m);
}

@vertex
fn vertex(given: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let v = decompress_vertex(given, given.instance_index);
    let shape = mesh_functions::get_world_from_local(given.instance_index);
    out.world_normal = mesh_functions::mesh_normal_local_to_world(v.normal, given.instance_index);
    out.world_position = mesh_functions::mesh_position_local_to_world(shape, vec4(v.position, 1.0));
    out.uv = v.uv;
    var corner = out.world_position.xyz;
@if(VERTEX_COLORS) {
    out.uv_b = v.uv_b;
    out.color = v.color;
    if v.color.z > 0.5 {
        if blob.town.y > 0.5 || v.color.w > 3.5 {
            // On a flat wall, roof or stone strokes lie flat, as paint does.
            let run = (shape * vec4(v.tangent.xyz, 0.0)).xyz;
            let side = (shape * vec4(cross(v.normal, v.tangent.xyz), 0.0)).xyz;
            corner += run * v.color.x + side * v.color.y + out.world_normal * (0.02 + 0.02 * fract(v.color.z));
        } else {
        // Turn the card to the camera, along the longer side of the form here.
        let to_eye = direction_view_to_world(vec3(0.0, 0.0, 1.0));
        var run = (shape * vec4(v.tangent.xyz, 0.0)).xyz;
        var side = (shape * vec4(cross(v.normal, v.tangent.xyz), 0.0)).xyz;
        if length(side) > 1.4 * length(run) {
            let was = run;
            run = side;
            side = was;
        }
        let seen_run = run - to_eye * dot(run, to_eye);
        let seen_side = side - to_eye * dot(side, to_eye);
        let long = max(length(seen_run), 0.5 * length(run));
        let wide = max(max(length(seen_side), 0.5 * length(side)), 0.24 * long);
        let along = normalize(seen_run + 0.001 * direction_view_to_world(vec3(0.7, 0.7, 0.0)));
        let across = cross(to_eye, along);
        corner += along * long * v.color.x + across * wide * v.color.y;

        // Strokes on the far side would only cost time. Edge strokes lie on
        // top, and only where the form turns away.
        let facing = dot(out.world_normal, to_eye);
        let is_edge = v.color.z > 2.5;
        // Lie a little deeper than the form, so eyes and the like stay clear.
        // Grass and shore do the opposite: they cut back into what they touch.
        corner += to_eye * select(-0.2 * wide, 0.5, blob.more.x > 1.5);
        // Leaves and grass move with the wind. A leaf far away stays still.
        let grows = v.color.w > 1.5;
        if grows && blob.look.z < 0.5 {
            let blade = v.color.w > 2.5;
            let tip = step(0.0, v.color.x);
            let near = 1.0 - smoothstep(18.0, 45.0, distance(corner.xz, blob.walker.xz));
            corner += wind(out.world_position.xyz) * near * select(0.045 + 0.02 * tip, 0.05 * tip, blade);
            if blade {
                // Grass underfoot lies down, its tips pointing away from the feet.
                let off = out.world_position.xz - blob.walker.xz;
                let far = length(off);
                let press = tip * (1.0 - smoothstep(0.25, 1.3, far));
                let turn = off / max(far, 0.05) * press;
                corner += vec3(turn.x * 0.5, -0.34 * press, turn.y * 0.5);
            } else {
                // A bush makes room for whoever walks through it.
                let off = out.world_position.xyz - blob.walker.xyz;
                let far = length(off.xz);
                let low = 1.0 - smoothstep(1.2, 1.8, off.y);
                corner += vec3(off.x, 0.0, off.z) / max(far, 0.05) * 0.3 * low * (1.0 - smoothstep(0.2, 1.0, far));
            }
        }
        if facing < -0.3 || (is_edge && abs(facing) > 0.5) {
            corner = out.world_position.xyz;
        } else if is_edge {
            corner += to_eye * 0.3 * wide;
        }
        }
    }
}
    out.position = position_world_to_clip(corner);
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = given.instance_index;
    return out;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    // What stands between the camera and the player opens, with a ragged edge.
    if blob.town.z > 0.5 {
        let eye = view.world_position;
        let ahead = -direction_view_to_world(vec3(0.0, 0.0, 1.0));
        let to = in.world_position.xyz - eye;
        let along = dot(to, ahead);
        let ragged = textureSampleLevel(masks, masks_sampler, in.world_position.xy * 0.13 + in.world_position.zz * 0.07, 0.0).g;
        let hole = 1.5 + 2.4 * ragged;
        if along < blob.town.z - 1.4 && length(to - ahead * along) < hole { discard; }
    }
    // The brush stroke this dot belongs to, if any.
    var kind = 0.0;
    var streak = 0.5;
    var cover = 1.0;
@if(VERTEX_COLORS) {
    kind = in.color.z;
    let dab = textureSample(dabs, masks_sampler, in.uv_b);
    if kind > 0.5 {
        if dab.r < 0.2 { discard; }
        cover = smoothstep(0.2, 0.7, dab.r);
        streak = dab.g;
    }
}
    var pbr = pbr_input_from_standard_material(in, is_front);
    let flat = blob.look.z;
    let painted_map = pbr.material.base_color.rgb;
    let is_picture = blob.town.x > 0.5 && blob.town.x < 1.5;

    var uv = in.uv;
    var up = 1.0 - in.uv.y;
    if blob.more.x > 1.5 {
        uv = in.world_position.xz;
        up = 0.5;
    } else if blob.town.y > 0.5 {
        // Walls and roofs are flat, so the pattern lies on the world here too.
        let at = in.world_position.xyz;
        uv = vec2(at.x + at.z, at.y * 1.2 + at.z * 0.4) * 0.6;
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
    p.brushed = textureSample(masks, masks_sampler, uv * vec2(6.0, 0.7) + vec2(0.11, 0.43)).b;
    p.up = up;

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
        tone = lay(tone, layer, p);
    }
    let first = blob.layers[0];
    let shape = smoothstep(first.z - first.w - 0.02, first.z + first.w + 0.02,
        pattern(i32(first.x + 0.5), p));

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
        out.color = main_pass_post_lighting_processing(pbr, vec4(vec3(plain), cover));
        out.color.a = cover;
        return out;
    }

    var shown = tone * light;
    if kind > 2.5 {
        // Broken strokes along the edge: pale to the sun, dark away from it.
        shown = mix(0.16, min(shown + 0.3, 0.95), smoothstep(0.45, 0.75, light));
    } else if kind > 0.5 {
        shown += (fract(kind) - 0.5) * 0.17 * quiet;
    }
    shown = clamp(shown + (streak - 0.5) * 0.35 * step(0.5, kind), 0.0, 1.0);
    var color = gradient(shown);
    // The other end of the same gradient, laid over the first shape.
    color = mix(color, blend(6, color, gradient(1.0 - shown)), blob.tone.y * shape * quiet);
    // Colour comes alive in the sun and drains away in the shade.
    // What glows needs no sun.
    let open = select(smoothstep(0.3, 0.85, light), 1.0, blob.tone.w > 0.1);
    // Scenery is nearly grey until a sunbeam reaches it.
    let full = select(1.0, 0.6, blob.more.x > 0.5);
    var life = full * mix(0.35, 1.0, open) + 0.45 * sun * open;
    // A town shows the colours of its map as they are.
    if blob.town.x > 0.5 { life = 1.0; }
    if is_picture {
        color = painted_map;
        // Where the ground is sunk the map shows water: pale strokes of light run over it.
        let deep = smoothstep(-0.35, -0.6, in.world_position.y) * (1.0 - flat);
        let run = globals.time * 0.012 * blob.more.w;
        let a = textureSample(masks, masks_sampler, uv * vec2(2.2, 5.0) + vec2(run, run * 0.4)).b;
        let b = textureSample(masks, masks_sampler, uv * vec2(2.6, 6.1) - vec2(run * 0.7, 0.3)).b;
        let gleam = 1.0 - smoothstep(0.0, 0.05, abs(a - b));
        color = mix(color, min(color * 1.25 + 0.10, vec3(1.0)), gleam * deep * 0.6);
    }
    color = max(mix(vec3(grey(color)), color, life), vec3(0.0));
    // Overlay: a purer version of the colour over itself, in soft pools of light.
    let pure = clamp(mix(vec3(grey(color)), color, 1.9), vec3(0.0), vec3(1.0));
    let pool = smoothstep(0.35, 0.65, p.wide) * 0.6 + 0.4;
    color = mix(color, blend(3, color, pure), clamp(blob.brush.w * blob.map.w * pool * open * select(1.0, 0.3, blob.town.x > 0.5), 0.0, 1.0));
    // Multiply: strokes in the thing's own dark ink, never plain black.
    let stroke_dot = max(length(dpdx(painted)), length(dpdy(painted)));
    var wet = ink(painted, smoothstep(0.47, 0.53, p.wide)) * (1.0 - 0.85 * smoothstep(0.012, 0.04, stroke_dot));
    // A stroke is flat, so its own bristles take the place of the sheet.
    if kind > 0.5 { wet = smoothstep(0.5, 0.2, streak); }
    let dye = select(mix(vec3(0.25), gradient(0.3), 0.75), painted_map * 0.8 + 0.1, is_picture);
    color = mix(color, blend(1, color, dye), clamp(wet * blob.brush.y * blob.map.z * quiet_ink * select(1.0, 0.5, is_picture), 0.0, 1.0));
    // Shade is multiplied with cold blue, sunbeams are dodged in with gold.
    color = mix(blend(1, color, blob.shade.rgb), color, open);
    let beam = select(1.0, 0.35, blob.town.x > 0.5);
    color = mix(color, blend(7, color, vec3(0.42, 0.30, 0.08)), sun * open * beam);
    if blob.more.x < 0.5 { color *= blob.sun.rgb; }
    color += gradient(0.85) * blob.tone.w * 0.35;

    // Unfolded as a map, the sheet ends where the town ends.
    if is_picture {
        let over = abs(in.uv - 0.5) * 2.0 + (p.middle - 0.5) * 0.06;
        color *= 1.0 - 0.85 * flat * smoothstep(0.98, 1.02, max(over.x, over.y));
    }

    color = calm_reds(color);

    // To a spirit the world is a pencil drawing on cold paper.
    color = mix(color, vec3(0.80, 0.90, 1.0) * (0.10 + 0.95 * grey(color)), 0.88 * blob.tone.z);

    // A dark rim keeps characters readable against any ground.
    let rim = 1.0 - abs(dot(normalize(pbr.world_normal), pbr.V));
    color *= 1.0 - blob.look.w * smoothstep(0.62, 0.72, rim);

    out.color = main_pass_post_lighting_processing(pbr, vec4(color, cover));
    out.color.a = cover;
    return out;
}
