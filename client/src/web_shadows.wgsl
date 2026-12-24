// Bevy's `render/shadows.wgsl` cut down to what the web shows: the one sun, its one cascade, four
// reads. See `web_shadows.rs`.
#define_import_path bevy_pbr::shadows

#import bevy_pbr::mesh_view_bindings as view_bindings

// No lamp of the game casts a shadow.
fn fetch_point_shadow(
    light_id: u32,
    frag_position: vec4<f32>,
    surface_normal: vec3<f32>,
    frag_coord_xy: vec2<f32>,
) -> f32 {
    return 1.0;
}

fn fetch_spot_shadow(
    light_id: u32,
    frag_position: vec4<f32>,
    surface_normal: vec3<f32>,
    near_z: f32,
    frag_coord_xy: vec2<f32>,
) -> f32 {
    return 1.0;
}

fn read(at: vec2<f32>, depth: f32) -> f32 {
    return textureSampleCompareLevel(
        view_bindings::directional_shadow_textures,
        view_bindings::directional_shadow_textures_comparison_sampler,
        at,
        depth,
    );
}

fn fetch_directional_shadow(
    light_id: u32,
    frag_position: vec4<f32>,
    surface_normal: vec3<f32>,
    view_z: f32,
    frag_coord_xy: vec2<f32>,
) -> f32 {
    let light = &view_bindings::lights.directional_lights[light_id];
    let cascade = &(*light).cascades[0];
    if (-view_z >= (*cascade).far_bound) {
        return 1.0;
    }
    let normal_offset = (*light).shadow_normal_bias * (*cascade).texel_size * surface_normal;
    let depth_offset = (*light).shadow_depth_bias * (*light).direction_to_light;
    let position = vec4<f32>(frag_position.xyz + normal_offset + depth_offset, 1.0);
    let clip = (*cascade).clip_from_world * position;
    let ndc = clip.xyz / clip.w;
    // No shadow outside what the sun's view holds.
    if (any(abs(ndc.xy) > vec2<f32>(1.0)) || ndc.z < 0.0 || ndc.z > 1.0) {
        return 1.0;
    }
    let at = ndc.xy * vec2<f32>(0.5, -0.5) + vec2<f32>(0.5);
    let texel = 1.0 / vec2<f32>(textureDimensions(view_bindings::directional_shadow_textures));
    let sum = read(at + texel * vec2<f32>(-1.0, -1.0), ndc.z)
        + read(at + texel * vec2<f32>(1.0, -1.0), ndc.z)
        + read(at + texel * vec2<f32>(-1.0, 1.0), ndc.z)
        + read(at + texel * vec2<f32>(1.0, 1.0), ndc.z);
    return sum * 0.25;
}
