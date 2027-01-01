// The light of the game, and nothing it does not use: one sun with one shadow, the sky, and a
// few lamps without shadows. Bevy's own lighting can do far more, and Windows needs seconds
// for each shader that carries all of it.
import bevy_pbr::render::{
    mesh_view_bindings::{lights, view, clustered_lights},
    clustered_forward::{unpack_clusterable_object_index_ranges, view_fragment_cluster_index, get_clusterable_object_id},
    shadows::world_to_directional_light_local,
    shadow_sampling::sample_shadow_map_castano_thirteen,
    pbr_lighting::{EnvBRDFApprox, F_AB, D_GGX, V_SmithGGXCorrelated, getDistanceAttenuation, perceptualRoughnessToRoughness},
};

struct Surface {
    at: vec4<f32>,
    // Where it faces, as painted and as built.
    n: vec3<f32>,
    built: vec3<f32>,
    // Towards the eye.
    v: vec3<f32>,
    color: vec3<f32>,
    metal: f32,
    rough: f32,
    // How much of the light it throws back from straight ahead.
    shine: f32,
    dot: vec2<f32>,
    shaded: bool,
};

// 1 in the sun, 0 in the shadow of something.
fn in_sun(at: vec4<f32>, n: vec3<f32>, z: f32) -> f32 {
    let sun = &lights.directional_lights[0];
    let near = &(*sun).cascades[0];
    if -z >= (*near).far_bound { return 1.0; }
    let off = (*sun).shadow_normal_bias * (*near).texel_size * n + (*sun).shadow_depth_bias * (*sun).direction_to_light.xyz;
    let on_map = world_to_directional_light_local(0u, 0u, vec4(at.xyz + off, at.w));
    if on_map.w == 0.0 { return 1.0; }
    return sample_shadow_map_castano_thirteen(on_map.xy, on_map.z, i32((*sun).depth_texture_base_index));
}

// What comes back from light that falls in from `l`, for white light.
fn thrown(s: Surface, l: vec3<f32>, front: f32) -> vec3<f32> {
    let high = clamp(dot(s.n, l), 0.0, 1.0);
    if high <= 0.0 { return vec3(0.0); }
    let h = normalize(l + s.v);
    let half_way = clamp(dot(l, h), 0.0, 1.0);
    let rough = perceptualRoughnessToRoughness(s.rough);
    let edge = 2.0 * rough * half_way * half_way - 0.5;
    let a = 1.0 - high;
    let b = 1.0 - front;
    let dull = (1.0 + edge * a * a * a * a * a) * (1.0 + edge * b * b * b * b * b) * 0.3183;
    var back = s.color * (1.0 - s.metal) * dull;
    if s.shine > 0.0 {
        let f0 = mix(vec3(s.shine), s.color, s.metal);
        let c = 1.0 - half_way;
        let f = f0 + (clamp(dot(f0, vec3(16.5)), 0.0, 1.0) - f0) * c * c * c * c * c;
        let ab = F_AB(s.rough, front);
        back += D_GGX(rough, clamp(dot(s.n, h), 0.0, 1.0)) * V_SmithGGXCorrelated(rough, front, high) * f
            * (1.0 + f0 * (1.0 / (ab.x + ab.y) - 1.0));
    }
    return back * high;
}

fn lit(s: Surface) -> vec3<f32> {
    let z = dot(vec4(view.view_from_world[0].z, view.view_from_world[1].z, view.view_from_world[2].z, view.view_from_world[3].z), s.at);
    let front = max(dot(s.n, s.v), 0.0001);
    var all = vec3(0.0);
    let to_sun = lights.directional_lights[0].direction_to_light.xyz;
    if lights.n_directional_lights > 0u && dot(s.n, to_sun) > 0.0 {
        var open = 1.0;
        if s.shaded { open = in_sun(s.at, s.built, z); }
        all += thrown(s, to_sun, front) * open * lights.directional_lights[0].color.rgb;
    }
    var around = EnvBRDFApprox(s.color * (1.0 - s.metal), F_AB(1.0, front));
    if s.shine > 0.0 {
        let f0 = mix(vec3(s.shine), s.color, s.metal);
        around += EnvBRDFApprox(f0, F_AB(s.rough, front)) * clamp(dot(f0, vec3(16.5)), 0.0, 1.0);
    }
    all += around * lights.ambient_color.rgb;
    let here = unpack_clusterable_object_index_ranges(view_fragment_cluster_index(s.dot, z, view.clip_from_view[3].w == 1.0));
    for (var i = here.first_point_light_index_offset; i < here.first_spot_light_index_offset; i++) {
        let lamp = &clustered_lights.data[get_clusterable_object_id(i)];
        let to = (*lamp).position_radius.xyz - s.at.xyz;
        let far = dot(to, to);
        all += thrown(s, normalize(to), front) * (*lamp).color_inverse_square_range.rgb
            * getDistanceAttenuation(far, (*lamp).color_inverse_square_range.w);
    }
    return view.exposure * all;
}
