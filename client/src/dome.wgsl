// The sky of the twelve worlds (`dome.rs`), worked out for each pixel of a ball around the camera:
// a gradient that ends in the world's own air at the horizon, so the far ground melts into it, a
// sun or a moon, and as much as the world asks for of stars, clouds, northern lights and a planet.
// No picture is stored and nothing repeats.

#import bevy_pbr::{
    forward_io::VertexOutput,
    mesh_view_bindings::{view, globals},
}

struct Dome {
    // The color overhead; how many stars.
    high: vec4<f32>,
    // The color at the horizon, the air's; how high it climbs.
    low: vec4<f32>,
    // What is under the horizon; 1 where stars and planet go on down there.
    under: vec4<f32>,
    // Where the sun stands; the cosine of half its width.
    sun: vec4<f32>,
    // Its color; how far its glow spreads.
    sun_color: vec4<f32>,
    // The clouds' own color; how much of the sky they cover.
    cloud: vec4<f32>,
    // The northern lights' color; how bright.
    aurora: vec4<f32>,
    // Where the planet stands; the sine of half its width, 0 for none.
    planet: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> dome: Dome;

fn hash2(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn hash3(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.zyx + 31.32);
    return fract((q.x + q.y) * q.z);
}

fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash2(i), hash2(i + vec2<f32>(1.0, 0.0)), u.x),
        mix(hash2(i + vec2<f32>(0.0, 1.0)), hash2(i + vec2<f32>(1.0, 1.0)), u.x),
        u.y,
    );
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

fn clouds(p: vec2<f32>) -> f32 {
    var q = p;
    var sum = 0.0;
    var share = 0.5;
    for (var octave = 0; octave < 5; octave++) {
        sum += share * noise2(q);
        q = mat2x2<f32>(1.6, 1.2, -1.2, 1.6) * q + 7.3;
        share *= 0.5;
    }
    return sum;
}

fn stars(ray: vec3<f32>) -> vec3<f32> {
    var light = vec3<f32>(0.0);
    for (var layer = 0; layer < 2; layer++) {
        let scale = 70.0 + 90.0 * f32(layer);
        let at = ray * scale;
        let cell = floor(at);
        let roll = hash3(cell);
        if roll > 0.86 {
            let middle = vec3<f32>(hash3(cell + 11.0), hash3(cell + 23.0), hash3(cell + 37.0)) * 0.6 + 0.2;
            let off = length(at - cell - middle);
            let bright = pow(fract(roll * 91.7), 5.0) * 1.6 + 0.12;
            let tint = mix(vec3<f32>(0.7, 0.85, 1.0), vec3<f32>(1.0, 0.85, 0.7), fract(roll * 37.1));
            light += tint * bright * smoothstep(0.11, 0.0, off);
        }
    }
    return light;
}

fn planet(ray: vec3<f32>) -> vec4<f32> {
    let toward = dome.planet.xyz;
    let wide = dome.planet.w;
    let along = dot(ray, toward);
    let across = sqrt(max(1.0 - along * along, 0.0));
    if along < 0.0 || across > wide * 1.12 {
        return vec4<f32>(0.0);
    }
    let sunward = dome.sun.xyz;
    let share = across / wide;
    // The air lit around its edge.
    let aside = normalize(ray - toward * along);
    let day_edge = smoothstep(-0.35, 0.5, dot(aside, sunward));
    let halo = exp(-max(share - 1.0, 0.0) * 34.0) * smoothstep(0.93, 1.0, share);
    let rim = vec3<f32>(0.35, 0.72, 1.25) * halo * (0.12 + 1.2 * day_edge);
    if share >= 1.0 {
        return vec4<f32>(rim, halo * 0.6);
    }
    let up = sqrt(1.0 - share * share);
    let normal = normalize(aside * share - toward * up);
    let turn = globals.time * 0.004;
    let spun = vec3<f32>(
        normal.x * cos(turn) + normal.z * sin(turn),
        normal.y,
        normal.z * cos(turn) - normal.x * sin(turn),
    );
    var land = 0.0;
    var veil = 0.0;
    var size = 3.2;
    var part = 0.5;
    for (var octave = 0; octave < 5; octave++) {
        land += part * noise3(spun * size + 4.0);
        veil += part * noise3(spun * vec3<f32>(size, size * 2.2, size) * 1.4 + 17.0);
        size *= 2.1;
        part *= 0.5;
    }
    let ground = smoothstep(0.5, 0.56, land);
    let sea = mix(vec3<f32>(0.01, 0.05, 0.14), vec3<f32>(0.03, 0.16, 0.3), up);
    let soil = mix(vec3<f32>(0.05, 0.12, 0.1), vec3<f32>(0.24, 0.19, 0.12), smoothstep(0.55, 0.72, land));
    let white = smoothstep(0.5, 0.75, veil);
    let sun = dot(normal, sunward);
    let day = smoothstep(-0.12, 0.35, sun);
    var color = mix(mix(sea, soil, ground), vec3<f32>(0.75, 0.82, 0.92), white) * (0.02 + 1.15 * day);
    // The evening line, and the cities past it.
    color += vec3<f32>(0.5, 0.16, 0.05) * smoothstep(0.25, 0.0, abs(sun - 0.02)) * 0.3 * (0.3 + white);
    let city = smoothstep(0.72, 0.9, noise3(spun * 60.0)) * ground * (1.0 - white) * (1.0 - day);
    color += vec3<f32>(1.0, 0.62, 0.25) * city * 0.9;
    color += vec3<f32>(0.16, 0.42, 0.8) * pow(share, 5.0) * (0.06 + 0.8 * day);
    return vec4<f32>(color + rim, 1.0);
}

// A flash behind the clouds and its bolt, now and then (`look.rs`, `lightning`).
fn lightning(ray: vec3<f32>, up: f32) -> vec3<f32> {
    let every = 5.0;
    let turn = floor(globals.time / every);
    let roll = fract(turn * 0.6180339);
    let since = globals.time - turn * every - roll * 0.6 * every;
    if since < 0.0 {
        return vec3<f32>(0.0);
    }
    let bright = exp(-since * 6.0) * (0.65 + 0.35 * cos(since * 60.0));
    let way = fract(turn * 0.7548776) * 6.283;
    let toward = vec2<f32>(cos(way), sin(way));
    let flat = normalize(ray.xz + vec2<f32>(0.00001, 0.0));
    let near = dot(flat, toward);
    var light = vec3<f32>(0.5, 0.62, 0.85) * pow(max(near, 0.0), 5.0) * smoothstep(-0.02, 0.2, up) * 0.55;
    if near > 0.5 && up > 0.0 && up < 0.34 {
        let aside = flat.x * toward.y - flat.y * toward.x;
        let bend = 0.09 * (noise2(vec2<f32>(up * 16.0, turn * 7.0)) - 0.5)
            + 0.03 * (noise2(vec2<f32>(up * 70.0, turn * 3.0)) - 0.5);
        let off = abs(aside - bend);
        light += vec3<f32>(0.85, 0.93, 1.2) * (exp(-off * 900.0) * 3.0 + exp(-off * 60.0) * 0.4);
    }
    return light * bright;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let ray = normalize(in.world_position.xyz - view.world_position);
    let up = ray.y;
    let climb = pow(clamp(up, 0.0, 1.0), dome.low.w);
    var color = mix(dome.low.rgb, dome.high.rgb, climb);
    let toward_sun = max(dot(ray, dome.sun.xyz), 0.0);
    let open = max(dome.under.w, smoothstep(0.0, 0.25, up));

    if dome.high.w > 0.0 {
        color += stars(ray) * dome.high.w * open;
    }
    if dome.aurora.w > 0.0 && up > 0.02 {
        // Curtains: folds drawn out upward, their feet sharp and their tops fading.
        let flat = ray.xz / (up + 0.28);
        let slow = globals.time * 0.03;
        var glow = vec3<f32>(0.0);
        for (var fold = 0; fold < 3; fold++) {
            let shift = f32(fold) * 1.7;
            let wave = flat.x * 0.9 + 0.55 * sin(flat.y * 1.3 + shift + slow * 3.0)
                + 0.3 * sin(flat.y * 3.1 - slow * 5.0 + shift);
            let off = wave - (f32(fold) - 1.0) * 1.05;
            let foot = smoothstep(0.0, 0.05, off) * exp(-max(off, 0.0) * 3.2);
            let streaks = 0.55 + 0.45 * noise2(vec2<f32>(flat.y * 9.0 + shift * 5.0, slow * 6.0));
            let tint = mix(dome.aurora.rgb, vec3<f32>(0.5, 0.3, 1.0), clamp(off * 1.5, 0.0, 0.8));
            glow += tint * foot * streaks * exp(-abs(flat.y) * 0.22);
        }
        color += glow * dome.aurora.w * smoothstep(0.02, 0.22, up);
    }
    let disc = smoothstep(dome.sun.w - 0.00012, dome.sun.w + 0.00012, dot(ray, dome.sun.xyz));
    let halo = pow(toward_sun, 6.0) * 0.16 * (1.0 - dome.under.w) + pow(toward_sun, 40.0) * 0.3 * (1.0 - 0.6 * dome.under.w) + pow(toward_sun, 400.0) * 0.6;
    color += dome.sun_color.rgb * (halo * dome.sun_color.w + disc * 2.6);

    if dome.planet.w > 0.0 {
        let body = planet(ray);
        color = mix(color, body.rgb, body.a) + body.rgb * (1.0 - body.a) * 0.6;
    }
    if dome.cloud.w > 0.0 && up > 0.0 {
        let flat = ray.xz / (up + 0.1);
        let drift = globals.time * vec2<f32>(0.012, 0.005);
        let thick = clouds(flat * 1.1 + drift);
        let edge = 0.78 - 0.5 * dome.cloud.w;
        let cover = smoothstep(edge, edge + 0.26, thick) * smoothstep(0.0, 0.16, up);
        // Lit through toward the sun, dark where they are thick.
        let deep = smoothstep(edge + 0.1, edge + 0.5, thick);
        let lit = dome.cloud.rgb * (1.15 - 0.5 * deep)
            + dome.sun_color.rgb * (0.1 + 0.75 * pow(toward_sun, 5.0)) * (1.0 - 0.7 * deep);
        color = mix(color, lit, cover * 0.92);
    }
    if dome.cloud.w > 0.9 {
        color += lightning(ray, up);
    }
    let below = smoothstep(0.0, -0.06, up) * (1.0 - dome.under.w);
    color = mix(color, dome.under.rgb, below);
    // Broken up by less than a shade, so no band shows in the gradient.
    color += (hash2(in.position.xy) - 0.5) / 255.0;
    return vec4<f32>(color, 1.0);
}
