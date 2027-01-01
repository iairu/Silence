// Everything that is no painted thing: faces, glass, fire, smoke, rings and birds. They only
// have a colour, a picture and, unless they shine by themselves, the light of the place.
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_bindings::mesh,
    mesh_types::MESH_FLAGS_SHADOW_RECEIVER_BIT,
    mesh_view_bindings::view,
    pbr_bindings,
    pbr_types,
    pbr_functions::{alpha_discard, calculate_view, main_pass_post_lighting_processing},
};
import package::sun::{Surface, lit};

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    let flags = pbr_bindings::material.flags;
    var color = pbr_bindings::material.base_color;
@if(VERTEX_COLORS) {
    color *= in.color;
}
@if(VERTEX_UVS) {
    if (flags & pbr_types::STANDARD_MATERIAL_FLAGS_BASE_COLOR_TEXTURE_BIT) != 0u {
        color *= textureSampleBias(pbr_bindings::base_color_texture, pbr_bindings::base_color_sampler, in.uv, view.mip_bias);
    }
}
    color = alpha_discard(flags, pbr_bindings::material.alpha_cutoff, color);
    if (flags & pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        var s: Surface;
        s.at = in.world_position;
        s.n = normalize(in.world_normal);
        s.built = in.world_normal;
        s.v = calculate_view(in.world_position, view.clip_from_view[3].w == 1.0);
        s.color = color.rgb;
        s.metal = pbr_bindings::material.metallic;
        s.rough = pbr_bindings::material.perceptual_roughness;
        s.shine = 0.16 * pbr_bindings::material.reflectance.x * pbr_bindings::material.reflectance.x;
        s.dot = in.position.xy;
        s.shaded = (mesh[in.instance_index].flags & MESH_FLAGS_SHADOW_RECEIVER_BIT) != 0u;
        color = vec4(lit(s), color.a);
    }
    var pbr = pbr_types::pbr_input_new();
    pbr.material.flags = flags;
    pbr.frag_coord = in.position;
    pbr.world_position = in.world_position;
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, color);
    return out;
}
