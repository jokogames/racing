// What a polished surface mirrors, worked out rather than rendered: the test hall's lamps, laid in
// even rows on its ceiling, are found where the mirrored ray meets that ceiling, so they slide over
// the road and the cars as they move; in the night, a dim sky, a neon horizon and two long lamps
// overhead; in the open of the twelve worlds, their sky and their sun, over still or moving water. A few
// dozen instructions, no texture and no extra pass, WebGL2 included.

#import bevy_pbr::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::{view, globals},
}

struct Polish {
    // The ceiling's height, where the first lamp of a row starts along x, and along z the middle of
    // the first row and the room between two.
    lamps: vec4<f32>,
    // How strong the mirror is; 1 where the texture coordinates hold each vertex's finish; how much
    // the floor is worn in places; 2 in the open, 1 in the hall, 0 in the night.
    surface: vec4<f32>,
    // The hall's air, and how fast it closes in.
    air: vec4<f32>,
    // In the open: the sky overhead, and at the horizon, each with what is left of it under the ray.
    high: vec4<f32>,
    low: vec4<f32>,
    // Where the sun stands, how strong its glint is; and its color, how lit the ground's face is.
    sun: vec4<f32>,
    sun_color: vec4<f32>,
    // Waves: how steep, how many meters long, how fast; and how much of the surface is molten.
    water: vec4<f32>,
    // The light of the deep playing on what faces up; the city's lights drawn out in a wet road; how
    // many windows are lit in what stands; how rough rock, earth and snow are to the eye.
    play: vec4<f32>,
    // What lies on the flat of rock and earth, snow or moss, and how thickly; and how marked the beds
    // of the rock are.
    cover: vec4<f32>,
    beds: vec4<f32>,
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

fn roll(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn grain(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(roll(i), roll(i + vec2<f32>(1.0, 0.0)), u.x),
        mix(roll(i + vec2<f32>(0.0, 1.0)), roll(i + vec2<f32>(1.0, 1.0)), u.x),
        u.y,
    );
}

// The sky of a world, as `dome.wgsl` paints it but for what is too fine to be seen in a mirror.
fn open_sky(ray: vec3<f32>, spread: f32) -> vec3<f32> {
    let up = clamp(ray.y, 0.0, 1.0);
    var sky = mix(polish.low.rgb, polish.high.rgb, pow(up, polish.high.w));
    let ground = polish.low.rgb * polish.low.w;
    let soft = 0.04 + spread * 0.7;
    sky = mix(ground, sky, smoothstep(-soft, soft, ray.y));
    let off = 1.0 - dot(ray, polish.sun.xyz);
    let wide = 0.0012 + spread * spread * 0.9;
    let glint = exp(-off / wide) * min(0.02 / wide, 6.0) + 0.35 * exp(-off * 9.0);
    return sky + polish.sun_color.rgb * glint * polish.sun.w;
}

// The lit windows and signs a wet road draws out toward the eye.
fn city_lights(ray: vec3<f32>) -> vec3<f32> {
    let around = atan2(ray.z, ray.x) * 26.0;
    let cell = floor(around);
    let kind = roll(vec2<f32>(cell, 3.0));
    let middle = 1.0 - abs(fract(around) - 0.5) * 2.0;
    let tint = mix(
        mix(vec3<f32>(0.1, 0.65, 1.1), vec3<f32>(1.1, 0.55, 0.16), step(0.45, kind)),
        vec3<f32>(0.85, 0.25, 0.75),
        step(0.82, kind),
    );
    let tall = 0.1 + 0.4 * roll(vec2<f32>(cell, 9.0));
    return tint * smoothstep(0.1, 0.9, middle) * exp(-max(ray.y, 0.0) / tall) * step(0.2, kind);
}

// How a surface seen `at` slopes: earth and stone, broken at three sizes, the finest gone far off.
fn broken(at: vec2<f32>, away: f32) -> vec3<f32> {
    let e = 0.3;
    var tilt = vec2<f32>(0.0);
    var shade = 0.0;
    var scale = 0.16;
    for (var size = 0; size < 3; size++) {
        let p = at * scale;
        let here = grain(p);
        let seen = 1.0 / (1.0 + away * scale * 0.02);
        tilt += vec2<f32>(here - grain(p + vec2<f32>(e, 0.0)), here - grain(p + vec2<f32>(0.0, e))) * seen;
        shade += (here - 0.5) * seen;
        scale *= 3.7;
    }
    return vec3<f32>(tilt, shade);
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
    let away = distance(in.world_position.xyz, view.world_position);
    var glow = vec3<f32>(0.0);
    if polish.play.w > 0.0 {
        let p = in.world_position.xyz;
        let flat_on = pbr.N.y > 0.72;
        let side = normalize(vec3<f32>(pbr.N.z, 0.0, -pbr.N.x) + vec3<f32>(1e-4, 0.0, 0.0));
        let at = select(vec2<f32>(dot(p, side), p.y * 1.7), p.xz, flat_on);
        let rough_at = broken(at, away) * polish.play.w;
        let bend = select(
            side * rough_at.x + vec3<f32>(0.0, rough_at.y, 0.0),
            vec3<f32>(rough_at.x, 0.0, rough_at.y),
            flat_on,
        );
        pbr.N = normalize(pbr.N + bend * 1.5);
        pbr.world_normal = pbr.N;
        var ground = pbr.material.base_color.rgb * (1.0 + 0.55 * rough_at.z);
        let lying = smoothstep(0.66, 0.84, pbr.N.y + 0.3 * rough_at.z);
        if polish.beds.x > 0.0 {
            // Beds a few meters thick, thinner ones in them, bent a little as they go.
            let level = p.y + 5.0 * grain(p.xz * 0.012) + 1.2 * grain(p.xz * 0.09);
            let bed = grain(vec2<f32>(level * 0.16, 3.0)) * 0.65 + grain(vec2<f32>(level * 0.62, 9.0)) * 0.35;
            ground *= mix(vec3<f32>(1.0), mix(vec3<f32>(0.5, 0.46, 0.5), vec3<f32>(1.42, 1.34, 1.24), bed), polish.beds.x * (1.0 - lying));
        }
        ground = mix(ground, polish.cover.rgb * (1.0 + 0.3 * rough_at.z), polish.cover.w * lying);
        pbr.material.base_color = vec4<f32>(ground, pbr.material.base_color.a);
    }
    if polish.play.z > 0.0 && abs(pbr.N.y) < 0.4 {
        // Rows of windows, some lit; too far to be told apart, only the light they add up to.
        let side = vec3<f32>(pbr.N.z, 0.0, -pbr.N.x);
        let at = vec2<f32>(dot(in.world_position.xyz, side) / 3.4, in.world_position.y / 3.8);
        let cell = floor(at);
        let place = fract(at);
        let face = floor(dot(in.world_position.xyz, pbr.N) * 0.05);
        let kind = roll(cell + face * 17.0);
        let level = roll(vec2<f32>(cell.y, face + 5.0));
        let lit = step(1.0 - polish.play.z * (0.35 + 0.9 * level), kind);
        let near = 1.0 - smoothstep(180.0, 520.0, away);
        let blur = fwidth(at) * 0.7;
        let frame = smoothstep(0.1 - blur.x, 0.1 + blur.x, place.x) * smoothstep(0.1 - blur.x, 0.1 + blur.x, 1.0 - place.x)
            * smoothstep(0.24 - blur.y, 0.24 + blur.y, place.y) * smoothstep(0.1 - blur.y, 0.1 + blur.y, 1.0 - place.y);
        let warm = mix(vec3<f32>(1.0, 0.66, 0.34), vec3<f32>(0.45, 0.78, 1.0), step(0.72, roll(cell + 41.0)));
        glow = warm * lit * (0.35 + 0.75 * fract(kind * 57.0)) * mix(0.55, frame, near);
        pbr.material.base_color = vec4<f32>(
            pbr.material.base_color.rgb * (1.0 - 0.55 * frame * near),
            pbr.material.base_color.a,
        );
        pbr.material.perceptual_roughness = mix(pbr.material.perceptual_roughness, 0.12, frame * near);
    }
    if polish.water.x > 0.0 {
        // Four trains of waves crossing, flattened far off where they are finer than a pixel.
        let at = in.world_position.xz / polish.water.y;
        let time = globals.time * polish.water.z;
        let steep = polish.water.x / (1.0 + away * 0.0045);
        var tilt = vec2<f32>(0.0);
        tilt += vec2<f32>(0.8, 0.6) * cos(dot(at, vec2<f32>(0.8, 0.6)) + time);
        tilt += vec2<f32>(-0.5, 0.86) * cos(dot(at, vec2<f32>(-1.1, 1.9)) + time * 1.4 + 1.0) * 0.8;
        let bump = at * 3.1 + vec2<f32>(time * 0.5, -time * 0.35);
        let e = 0.35;
        let here = grain(bump);
        tilt += vec2<f32>(here - grain(bump + vec2<f32>(e, 0.0)), here - grain(bump + vec2<f32>(0.0, e))) * 3.4;
        let fine = bump * 4.3 + vec2<f32>(-time, time * 0.8);
        let there = grain(fine);
        tilt += vec2<f32>(there - grain(fine + vec2<f32>(e, 0.0)), there - grain(fine + vec2<f32>(0.0, e))) * 2.2
            / (1.0 + away * 0.012);
        pbr.N = normalize(pbr.N + vec3<f32>(tilt.x, 0.0, tilt.y) * steep);
        pbr.world_normal = pbr.N;
        // Foam where the waves are steepest.
        let crest = smoothstep(1.5, 2.6, length(tilt) + grain(at * 9.0) * 0.8) * smoothstep(0.1, 0.35, polish.water.x);
        pbr.material.base_color = vec4<f32>(
            mix(pbr.material.base_color.rgb, vec3<f32>(0.5, 0.6, 0.68), crest * 0.7),
            pbr.material.base_color.a,
        );
    }
    // What faces down sees less of the light bouncing about.
    pbr.diffuse_occlusion *= mix(0.5, 1.0, smoothstep(-0.9, 0.7, pbr.N.y));

    var rough = pbr.material.perceptual_roughness;
    if polish.surface.z > 0.0 {
        // Worn here and polished there, over tens of meters and without an edge anywhere.
        let at = in.world_position.xz;
        let worn = sin(at.x * 0.083 + 1.9 * sin(at.y * 0.047)) * sin(at.y * 0.071 + 1.7 * sin(at.x * 0.039));
        rough += 0.5 * worn * polish.surface.z;
    }
    var color = apply_pbr_lighting(pbr);
    if polish.water.w > 0.0 {
        // A crust floating on the fire, breaking and closing again.
        let time = globals.time;
        let at = in.world_position.xz / 38.0;
        let bend = vec2<f32>(grain(at + time * 0.02), grain(at + 9.0 - time * 0.016)) * 2.2;
        let sheet = grain(at * 1.3 + bend) * 0.6 + grain(at * 3.7 + bend * 1.6) * 0.4;
        let crack = 1.0 - smoothstep(0.0, 0.09, abs(sheet - 0.5));
        let pool = smoothstep(0.6, 0.8, sheet);
        let heat = clamp(crack + pool * 0.75, 0.0, 1.0);
        let fire = mix(vec3<f32>(0.5, 0.05, 0.012), vec3<f32>(2.1, 0.78, 0.16), heat * heat);
        color = vec4<f32>(mix(color.rgb, fire, polish.water.w * smoothstep(0.02, 0.5, heat)), color.a);
    }
    if polish.play.x > 0.0 {
        // The surface far above bends the light into a net that moves over everything.
        let at = in.world_position.xz * 0.07 + in.world_position.y * 0.03;
        let time = globals.time * 0.5;
        let a = abs(sin(at.x * 2.1 + 1.6 * sin(at.y * 1.7 + time)) + sin(at.y * 2.3 + 1.4 * sin(at.x * 1.9 - time * 0.8)));
        let net = pow(1.0 - clamp(a * 0.75, 0.0, 1.0), 3.0);
        color += vec4<f32>(polish.sun_color.rgb * net * polish.play.x * smoothstep(0.1, 0.9, pbr.N.y), 0.0);
    }

    color += vec4<f32>(glow, 0.0);

    let ray = reflect(-pbr.V, pbr.N);
    let spread = rough * rough * 1.1 + length(fwidth(pbr.N)) * 0.5;
    var seen: vec3<f32>;
    if polish.surface.w > 1.5 {
        seen = open_sky(ray, spread);
        if polish.play.y > 0.0 {
            seen += city_lights(ray) * polish.play.y;
        }
    } else if polish.surface.w > 0.5 {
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
