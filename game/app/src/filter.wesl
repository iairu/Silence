// The last step of the picture: blurs one channel up and down and one left and
// right, then sends every pixel through the red, green and blue curves.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Filter {
    table: array<vec4<f32>, 64>,
    // Up and down: which channel (0 red, 1 green, 2 blue) and how far. Then left and right.
    blur: vec4<f32>,
    // How much of each blur shows over the sharp picture.
    opacity: vec4<f32>,
}

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var picture_sampler: sampler;
@group(0) @binding(2) var<uniform> filter_with: Filter;

// Curves are drawn over the brightness people see, not over the light behind it.
fn to_seen(c: vec3<f32>) -> vec3<f32> {
    return select(1.055 * pow(c, vec3(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3(0.0031308));
}

fn to_light(c: vec3<f32>) -> vec3<f32> {
    return select(pow((c + 0.055) / 1.055, vec3(2.4)), c / 12.92, c <= vec3(0.04045));
}

fn look_up(at: vec2<i32>, channel: i32) -> f32 {
    let last = vec2<i32>(textureDimensions(picture)) - 1;
    return textureLoad(picture, clamp(at, vec2(0), last), 0)[channel];
}

// One channel, blurred up and down by `far.x` pixels and left and right by `far.y`.
fn blurred(at: vec2<i32>, channel: i32, far: vec2<f32>) -> f32 {
    // Wide blurs skip pixels instead of taking longer.
    let most = select(12.0, 5.0, min(far.x, far.y) > 0.5);
    let steps = vec2<i32>(ceil(min(far, vec2(most))));
    let stride = max(vec2(1.0), far / most);
    var sum = 0.0;
    var weight = 0.0;
    for (var y = -steps.x; y <= steps.x; y++) {
        for (var x = -steps.y; x <= steps.y; x++) {
            let off = vec2<f32>(vec2(y, x)) * stride;
            let share = off / max(far, vec2(0.001)) * 2.0;
            let w = exp(-0.5 * dot(share, share));
            sum += look_up(at + vec2<i32>(round(off.yx)), channel) * w;
            weight += w;
        }
    }
    return sum / weight;
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    var light = textureSample(picture, picture_sampler, in.uv);
    let at_pixel = vec2<i32>(in.position.xy);
    let size = vec2<f32>(textureDimensions(picture));
    let far = filter_with.blur.yw * min(size.x, size.y) / 1080.0;
    let channel = vec2<i32>(round(filter_with.blur.xz));
    let share = filter_with.opacity.xy * step(vec2(0.001), far);
    // Both on one channel: the second goes over the first, so it blurs that too.
    if channel.x == channel.y && share.x * share.y > 0.0 {
        let c = channel.x;
        let down = mix(light[c], blurred(at_pixel, c, vec2(far.x, 0.0)), share.x);
        let across = mix(blurred(at_pixel, c, vec2(0.0, far.y)), blurred(at_pixel, c, far), share.x);
        light[c] = mix(down, across, share.y);
    } else {
        if share.x > 0.0 { light[channel.x] = mix(light[channel.x], blurred(at_pixel, channel.x, vec2(far.x, 0.0)), share.x); }
        if share.y > 0.0 { light[channel.y] = mix(light[channel.y], blurred(at_pixel, channel.y, vec2(0.0, far.y)), share.y); }
    }
    let at = to_seen(clamp(light.rgb, vec3(0.0), vec3(1.0))) * 63.0;
    let low = vec3<u32>(min(at, vec3(62.0)));
    let below = vec3(filter_with.table[low.r].r, filter_with.table[low.g].g, filter_with.table[low.b].b);
    let above = vec3(filter_with.table[low.r + 1u].r, filter_with.table[low.g + 1u].g, filter_with.table[low.b + 1u].b);
    return vec4(to_light(mix(below, above, at - vec3<f32>(low))), light.a);
}
