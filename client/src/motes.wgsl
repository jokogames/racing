// What floats, falls or rises in the air of a world (`motes.rs`): rain, snow, embers, bubbles,
// spray. A box of them goes with the camera, each one coming back in on the far side as it leaves
// by the near one, so they stand in the world and stream past a car. All of it is worked out here:
// the mesh never changes.

#import bevy_pbr::mesh_view_bindings::{view, globals}

struct Motes {
    // The color; how much of it is seen.
    color: vec4<f32>,
    // How they move, in meters a second; how far they sway aside, in meters.
    drift: vec4<f32>,
    // Their size and how long they are drawn out along their way, in meters; the side of the box;
    // how much they twinkle.
    shape: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> motes: Motes;

struct Vertex {
    // Where it is in the box, from 0 to 1.
    @location(0) place: vec3<f32>,
    // Which corner of its square.
    @location(2) corner: vec2<f32>,
    // Three rolls of the dice.
    @location(5) dice: vec4<f32>,
}

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) corner: vec2<f32>,
    @location(1) seen: f32,
}

@vertex
fn vertex(in: Vertex) -> Out {
    let box = motes.shape.z;
    let time = globals.time;
    let pace = 0.7 + 0.6 * in.dice.x;
    let turn = time * (0.6 + 1.4 * in.dice.y) + in.dice.z * 6.283;
    let sway = vec3<f32>(sin(turn), 0.4 * sin(turn * 0.7), cos(turn * 0.83)) * motes.drift.w;
    let still = in.place * box + motes.drift.xyz * time * pace + sway;
    let eye = view.world_position;
    let middle = eye + (fract((still - eye) / box) - 0.5) * box;

    let ahead = middle - eye;
    let far = length(ahead);
    let look = ahead / max(far, 0.001);
    var along = normalize(motes.drift.xyz + vec3<f32>(0.0, 0.0001, 0.0));
    if motes.shape.y <= motes.shape.x {
        along = vec3<f32>(0.0, 1.0, 0.0);
    }
    let across = normalize(cross(along, look) + vec3<f32>(0.00001, 0.0, 0.0));
    let upward = select(cross(look, across), along, motes.shape.y > motes.shape.x);
    let size = motes.shape.x * (0.55 + 0.9 * in.dice.y);
    // Never thinner than a hair on the screen, and fainter instead.
    let least = far * 0.0011;
    let wide = max(size, least);
    let at = middle
        + across * in.corner.x * wide
        + upward * in.corner.y * max(motes.shape.y * (0.7 + 0.6 * in.dice.z), wide);

    var out: Out;
    out.clip = view.clip_from_world * vec4<f32>(at, 1.0);
    out.corner = in.corner;
    let twinkle = mix(1.0, 0.5 + 0.5 * sin(turn * 3.0), motes.shape.w);
    out.seen = twinkle
        * (size / wide)
        * smoothstep(0.5, 0.34, far / box)
        * smoothstep(1.0, 4.0, far);
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let off = length(in.corner);
    let soft = smoothstep(1.0, 0.15, off);
    return vec4<f32>(motes.color.rgb, motes.color.a * in.seen * soft);
}
