// The last step of the picture: lays three layers over it, each with one channel
// blurred (up and down, left and right, and up and down again), then sends every
// pixel through the red, green and blue curves.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Filter {
    table: array<vec4<f32>, 64>,
    // Each layer: which channel (0 red, 1 green, 2 blue), how far it is blurred,
    // how much of the layer shows, and its saturation.
    layers: array<vec4<f32>, 3>,
    // Dark, middle and light colour of each layer's gradient map, and in the
    // first of each three how strong the map is.
    map: array<vec4<f32>, 9>,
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

// How far layer `n` blurs up and down, and left and right, on this screen.
fn reach(n: i32) -> vec2<f32> {
    let size = vec2<f32>(textureDimensions(picture));
    let far = filter_with.layers[n].y * min(size.x, size.y) / 1080.0;
    return select(vec2(far, 0.0), vec2(0.0, far), n == 1);
}

fn channel_of(n: i32) -> i32 {
    return i32(round(filter_with.layers[n].x));
}

// A channel as the layers under layer `n` leave it, blurred by `more` on top. Two
// blurs after each other are one wider blur, so nothing has to be drawn in between.
fn beneath(at: vec2<i32>, channel: i32, n: i32, more: vec2<f32>) -> f32 {
    var sum = 0.0;
    var whole = 0.0;
    for (var on = 0; on < (1 << u32(n)); on++) {
        var share = 1.0;
        var far = more * more;
        for (var k = 0; k < n; k++) {
            let used = (on & (1 << u32(k))) != 0;
            let shows = select(0.0, filter_with.layers[k].z, channel_of(k) == channel);
            share *= select(1.0 - shows, shows, used);
            if used {
                far += reach(k) * reach(k);
            }
        }
        // What hardly shows is left out, to stay quick on phones.
        if share > 0.06 {
            sum += share * blurred(at, channel, sqrt(far));
            whole += share;
        }
    }
    return sum / whole;
}

// Lays layer `n` over the picture `under`: one channel blurred, then the layer's
// own saturation, then its gradient map.
fn layer(under: vec3<f32>, channel: i32, value: f32, n: i32) -> vec3<f32> {
    var over = under;
    over[channel] = value;
    let saturation = filter_with.layers[n].w;
    let strength = filter_with.map[n * 3].w;
    if saturation != 1.0 || strength > 0.0 {
        let seen = to_seen(clamp(over, vec3(0.0), vec3(1.0)));
        let grey = dot(seen, vec3(0.2126, 0.7152, 0.0722));
        let dark = filter_with.map[n * 3].rgb;
        let middle = filter_with.map[n * 3 + 1].rgb;
        let bright = filter_with.map[n * 3 + 2].rgb;
        let mapped = select(mix(dark, middle, grey * 2.0), mix(middle, bright, grey * 2.0 - 1.0), grey > 0.5);
        let rich = clamp(mix(vec3(grey), seen, saturation), vec3(0.0), vec3(1.0));
        over = to_light(mix(rich, mapped, strength));
    }
    return mix(under, over, filter_with.layers[n].z);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    var light = textureSample(picture, picture_sampler, in.uv);
    let at_pixel = vec2<i32>(in.position.xy);
    // Each channel as the blurs alone leave it.
    var soft = light.rgb;
    for (var n = 0; n < 3; n++) {
        if filter_with.layers[n].z > 0.0 {
            // Only the layer's own channel is blurred, so the change is added.
            let c = channel_of(n);
            let change = beneath(at_pixel, c, n, reach(n)) - soft[c];
            soft[c] += change * filter_with.layers[n].z;
            light = vec4(layer(light.rgb, c, max(light[c] + change, 0.0), n), light.a);
        }
    }
    let at = to_seen(clamp(light.rgb, vec3(0.0), vec3(1.0))) * 63.0;
    let low = vec3<u32>(min(at, vec3(62.0)));
    let below = vec3(filter_with.table[low.r].r, filter_with.table[low.g].g, filter_with.table[low.b].b);
    let above = vec3(filter_with.table[low.r + 1u].r, filter_with.table[low.g + 1u].g, filter_with.table[low.b + 1u].b);
    return vec4(to_light(mix(below, above, at - vec3<f32>(low))), 1.0);
}
