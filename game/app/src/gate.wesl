// The view through a gateway: the next place, far off, as if through a window. It shifts
// against the stones when the eye moves, and mist hides it while the way is unknown.
import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::{globals, lights, view},
};

struct Gate {
    // xyz: which way is right, seen from inside the place. w: how much mist.
    right: vec4<f32>,
    // xyz: which way leads out. w: 0 holds the mist still.
    out: vec4<f32>,
    // The colour of the mist.
    mist: vec4<f32>,
    // The light and the shade of this place. w: how thick its air is, and how far one sees sharply.
    sun: vec4<f32>,
    shade: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> gate: Gate;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var picture_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var noise: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var noise_sampler: sampler;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let ray = normalize(in.world_position.xyz - view.world_position);
    let ahead = max(abs(dot(ray, gate.out.xyz)), 0.35);
    let slant = clamp(vec2(dot(ray, gate.right.xyz), -ray.y) / ahead, vec2(-1.2), vec2(1.2));
    // The opening is a tall part of a wide painting, so there is more to see on both sides.
    let uv = vec2(0.5 + (in.uv.x - 0.5) * 0.42, 0.10 + in.uv.y * 0.80) + slant * vec2(0.16, 0.06);
    var seen = textureSampleBias(picture, picture_sampler, clamp(uv, vec2(0.01), vec2(0.99)), -0.5).rgb;
    let t = globals.time * 0.02 * gate.out.w;
    let a = textureSample(noise, noise_sampler, in.uv * vec2(0.35, 0.5) + vec2(t, t * 0.6)).r;
    let b = textureSample(noise, noise_sampler, in.uv * vec2(0.5, 0.4) - vec2(t * 0.7, 0.3)).g;
    let fog = gate.mist.rgb * (0.72 + 0.5 * a * b + 0.16 * (1.0 - in.uv.y));
    // Distance: a little of the air between here and there, more near the ground.
    let air = 0.10 + 0.10 * smoothstep(0.55, 1.0, in.uv.y) * b;
    seen = mix(seen, fog, clamp(max(air, gate.right.w), 0.0, 1.0));
    // The worn inside of the stones lies in shade.
    let edge = min(min(in.uv.x, 1.0 - in.uv.x) * 3.4, 1.0);
    seen *= 0.55 + 0.45 * smoothstep(0.0, 0.35, edge);
    // The same air as before everything else, as blob.wesl has it.
    let away = distance(view.world_position, in.world_position.xyz);
    let to_sun = lights.directional_lights[0].direction_to_light.xyz;
    let towards = max(dot(ray, normalize(vec3(to_sun.x, 0.25, to_sun.z))), 0.0);
    let cool = gate.shade.rgb / max(dot(gate.shade.rgb, vec3(0.2126, 0.7152, 0.0722)), 0.05);
    let haze = mix(cool * 0.40, gate.sun.rgb * vec3(1.0, 0.80, 0.48) * 0.80, towards * towards * 0.85);
    // The opening is bright and flat, so it takes more of the air than a thing with shade on it.
    let thick = (0.72 * smoothstep(12.0, 80.0, away) + 0.10 * towards * smoothstep(4.0, 30.0, away)) * gate.sun.w;
    // Like all that is far, it is left to the filter to blur.
    return vec4(mix(seen, haze, thick), 1.0 - 0.05 * smoothstep(0.0, 22.0, away - gate.shade.w));
}
