// Light in the air of the worlds (`glow.rs`): beams, halos and lit smoke, added to what is behind.
// The shells they are drawn on fade out where they are seen edge on, so no outline ever shows.

#import bevy_pbr::{
    forward_io::VertexOutput,
    mesh_view_bindings::{view, globals},
}

struct Glow {
    // How fast the air takes it with the distance.
    density: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> glow: Glow;

fn hash3(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.zyx + 31.32);
    return fract((q.x + q.y) * q.z);
}

fn noise3(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let e = vec2<f32>(0.0, 1.0);
    return mix(
        mix(mix(hash3(i), hash3(i + e.yxx), u.x), mix(hash3(i + e.xyx), hash3(i + e.yyx), u.x), u.y),
        mix(mix(hash3(i + e.xxy), hash3(i + e.yxy), u.x), mix(hash3(i + e.xyy), hash3(i + e.yyy), u.x), u.y),
        u.z,
    );
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let ray = in.world_position.xyz - view.world_position;
    let far = length(ray);
    var seen = in.color.a;
    // 2 and over: a shell around a light rather than light lying on something.
    if in.uv.x > 1.5 {
        let facing = dot(normalize(in.world_normal), ray / max(far, 0.001));
        seen = seen * seen * (3.0 - 2.0 * seen) * facing * facing;
        // Never a wall of light right in the lens.
        seen *= smoothstep(0.0, 14.0, far);
        if in.uv.y > 0.5 {
            // Smoke, rolling up.
            let at = in.world_position.xyz * 0.11 - vec3<f32>(0.0, globals.time * 0.5, 0.0);
            seen *= smoothstep(0.25, 0.8, 0.65 * noise3(at) + 0.35 * noise3(at * 2.7 + 5.0)) * 1.7;
        }
    }
    let haze = far * glow.density.x;
    return vec4<f32>(in.color.rgb * seen * exp(-haze * haze), 0.0);
}
