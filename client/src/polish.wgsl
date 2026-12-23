// What a polished surface mirrors, worked out rather than rendered: the test hall's lamps, laid in
// even rows on its ceiling, are found where the mirrored ray meets that ceiling, so they slide over
// the road and the cars as they move; in the night, a dim sky, a neon horizon and two long lamps
// overhead. A few dozen instructions, no texture and no extra pass, WebGL2 included.

#import bevy_pbr::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::view,
}

struct Polish {
    // The ceiling's height, where the first lamp of a row starts along x, and along z the middle of
    // the first row and the room between two.
    lamps: vec4<f32>,
    // How strong the mirror is; 1 where the texture coordinates hold each vertex's finish; how much
    // the slabs of the floor differ from each other; 1 in the hall, 0 in the night.
    surface: vec4<f32>,
    // The hall's air, and how fast it closes in.
    air: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(100) var<uniform> polish: Polish;

const LAMP_EVERY: f32 = 40.0;
const LAMP_LONG: f32 = 24.0;
const LAMP_WIDE: f32 = 4.0;

// The share of a window `blur` wide around `at` that lies in the bands `on` wide, one `every`.
fn bands(at: f32, every: f32, on: f32, blur: f32) -> f32 {
    let wide = max(blur, 0.01);
    let a = (at - wide * 0.5) / every;
    let b = (at + wide * 0.5) / every;
    let share = on / every;
    let up_to_a = floor(a) * share + min(fract(a), share);
    let up_to_b = floor(b) * share + min(fract(b), share);
    return clamp((up_to_b - up_to_a) * every / wide, 0.0, 1.0);
}

fn hall(at: vec3<f32>, ray: vec3<f32>, spread: f32) -> vec3<f32> {
    let air = polish.air.rgb;
    let walls = mix(vec3<f32>(0.10, 0.12, 0.15), air * 0.5, smoothstep(-0.3, 0.12, ray.y));
    if ray.y < 0.01 {
        return walls;
    }
    let far = (polish.lamps.x - at.y) / ray.y;
    let hit = at + ray * far;
    let blur = far * spread;
    let lamp = bands(hit.x - polish.lamps.y, LAMP_EVERY, LAMP_LONG, blur / max(ray.y, 0.15))
        * bands(hit.z - polish.lamps.z + LAMP_WIDE * 0.5, polish.lamps.w, LAMP_WIDE, blur);
    let ceiling = vec3<f32>(0.12, 0.14, 0.18) + vec3<f32>(3.4, 3.6, 3.9) * lamp;
    let thick = far * polish.air.w;
    return mix(walls, ceiling, exp(-thick * thick) * smoothstep(0.01, 0.08, ray.y));
}

fn night(ray: vec3<f32>, spread: f32) -> vec3<f32> {
    let soft = 0.05 + spread;
    let sky = mix(vec3<f32>(0.05, 0.06, 0.16), vec3<f32>(0.10, 0.13, 0.26), max(ray.y, 0.0));
    let low = exp(-pow(ray.y / (0.10 + spread), 2.0));
    let neon = mix(vec3<f32>(0.08, 0.45, 0.95), vec3<f32>(0.75, 0.16, 0.7), ray.x * 0.5 + 0.5);
    let up = max(ray.y, 0.05);
    let across = ray.xz / up;
    let lamp = (1.0 - smoothstep(0.22 - soft, 0.22 + soft, abs(abs(across.x + across.y * 0.3) - 0.75)))
        * (1.0 - smoothstep(1.6, 1.6 + 2.0 * soft, abs(across.y)))
        * smoothstep(0.1, 0.4, ray.y);
    let ground = smoothstep(-0.05, -0.4, ray.y);
    return mix(sky + neon * low * 0.8, vec3<f32>(0.02, 0.02, 0.04), ground)
        + vec3<f32>(1.5, 1.6, 1.8) * lamp;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
#ifdef VERTEX_UVS_A
    if polish.surface.y > 0.5 {
        pbr.material.perceptual_roughness = in.uv.x;
        pbr.material.metallic = in.uv.y;
    }
#endif
    pbr.material.base_color = alpha_discard(pbr.material, pbr.material.base_color);
    // What faces down sees less of the light bouncing about.
    pbr.diffuse_occlusion *= mix(0.5, 1.0, smoothstep(-0.9, 0.7, pbr.N.y));

    var rough = pbr.material.perceptual_roughness;
    if polish.surface.z > 0.0 {
        // Slabs of 8 m, no two polished alike; evened out where they are too small to see.
        let slab = floor(in.world_position.xz / 8.0);
        let dice = fract(sin(dot(slab, vec2<f32>(12.9898, 78.233))) * 43758.547);
        let near = 1.0 - smoothstep(60.0, 260.0, distance(view.world_position, in.world_position.xyz));
        rough += (dice - 0.5) * polish.surface.z * near;
    }
    let color = apply_pbr_lighting(pbr);

    let ray = reflect(-pbr.V, pbr.N);
    let spread = rough * rough * 1.1 + length(fwidth(pbr.N)) * 0.5;
    var seen: vec3<f32>;
    if polish.surface.w > 0.5 {
        seen = hall(in.world_position.xyz, ray, spread);
    } else {
        seen = night(ray, spread);
    }
    let metal = pbr.material.metallic;
    let head_on = mix(vec3<f32>(0.05), pbr.material.base_color.rgb, metal);
    let edge = pow(1.0 - clamp(dot(pbr.N, pbr.V), 0.0, 1.0), 5.0);
    let mirror = head_on + (max(vec3<f32>(1.0 - rough), head_on) - head_on) * edge;
    let gloss = (1.0 - rough) * polish.surface.x;

    var out: FragmentOutput;
    out.color = vec4<f32>(color.rgb + seen * mirror * gloss, color.a);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
