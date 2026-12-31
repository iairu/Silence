// Sends every pixel of the finished picture through the red, green and blue curves.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Curves {
    table: array<vec4<f32>, 64>,
}

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var picture_sampler: sampler;
@group(0) @binding(2) var<uniform> curves: Curves;

// Curves are drawn over the brightness people see, not over the light behind it.
fn to_seen(c: vec3<f32>) -> vec3<f32> {
    return select(1.055 * pow(c, vec3(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3(0.0031308));
}

fn to_light(c: vec3<f32>) -> vec3<f32> {
    return select(pow((c + 0.055) / 1.055, vec3(2.4)), c / 12.92, c <= vec3(0.04045));
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let light = textureSample(picture, picture_sampler, in.uv);
    let at = to_seen(clamp(light.rgb, vec3(0.0), vec3(1.0))) * 63.0;
    let low = vec3<u32>(min(at, vec3(62.0)));
    let below = vec3(curves.table[low.r].r, curves.table[low.g].g, curves.table[low.b].b);
    let above = vec3(curves.table[low.r + 1u].r, curves.table[low.g + 1u].g, curves.table[low.b + 1u].b);
    return vec4(to_light(mix(below, above, at - vec3<f32>(low))), light.a);
}
