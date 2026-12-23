import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

struct Canvas {
    crop: vec3<f32>,
    border: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> view: Canvas;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var canvas: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var nearest: sampler;

// Six flat tones each, from the inside to the very edge: color as seen on screen, then how strong.
const REDS = array(vec4(0.300, 0.045, 0.085, 0.14), vec4(0.300, 0.045, 0.085, 0.28), vec4(0.310, 0.045, 0.088, 0.42), vec4(0.330, 0.047, 0.092, 0.54), vec4(0.370, 0.050, 0.100, 0.66), vec4(0.430, 0.056, 0.110, 0.76));
const ICES = array(vec4(0.100, 0.200, 0.420, 0.14), vec4(0.100, 0.200, 0.420, 0.28), vec4(0.110, 0.220, 0.450, 0.41), vec4(0.130, 0.260, 0.500, 0.52), vec4(0.170, 0.320, 0.580, 0.63), vec4(0.220, 0.400, 0.680, 0.73));

fn grain(p: vec2<f32>) -> f32 {
    var q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn cloud(p: vec2<f32>) -> f32 {
    let i = floor(p); let f = fract(p); let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(grain(i), grain(i + vec2(1.0, 0.0)), u.x), mix(grain(i + vec2(0.0, 1.0)), grain(i + vec2(1.0, 1.0)), u.x), u.y);
}
fn rough(p: vec2<f32>) -> f32 { return cloud(p) * 0.64 + cloud(p * 2.03 + vec2(9.0, 4.0)) * 0.36; }
fn smoke(p: vec2<f32>) -> f32 {
    return cloud(p) * 0.50 + cloud(p * 2.03 + vec2(9.0, 4.0)) * 0.28 + cloud(p * 4.1 + vec2(3.0, 8.0)) * 0.14 + cloud(p * 8.3 + vec2(1.0, 5.0)) * 0.08;
}
// How many pixels in from the edge of the 640x360 picture, with rounded corners.
fn rim(p: vec2<f32>) -> f32 {
    let q = abs(p - vec2(320.0, 180.0)) - vec2(250.0, 110.0);
    return 70.0 - length(max(q, vec2(0.0))) - min(max(q.x, q.y), 0.0);
}

// Smoke in game pixels: flat tones broken up into short dashes like the water. Returns the tone, 0 is none.
fn dashes(p: vec2<f32>, reach: f32, seed: f32, time: f32, amount: f32) -> i32 {
    let depth = rim(p);
    if depth > reach * 1.5 { return 0; }
    let t = floor(time * 8.0) / 8.0;
    let warp = rough(p / 90.0 + vec2(t * 0.10 + seed, -t * 0.07));
    let thick = smoothstep(0.22, 0.78, rough(p / 58.0 + warp * 1.8 + vec2(seed, -t * 0.12)));
    let body = clamp(1.0 - depth / (reach * (0.76 + 0.44 * thick)), 0.0, 1.0);
    let short = floor(p.y / 2.0); let long = floor(p.y / 4.0);
    let dash = cloud(vec2(p.x / 15.0 + grain(vec2(short, seed)) * 90.0 + t * 0.5, short * 7.3)) * 0.55
        + cloud(vec2(p.x / 34.0 + grain(vec2(long, seed + 3.0)) * 90.0 - t * 0.3, long * 5.1)) * 0.45;
    // Fading takes away one tone after the other.
    let v = (body * (0.84 + 0.16 * thick) + (dash - 0.5) * 0.26 * smoothstep(0.0, 0.3, body)) * amount;
    return i32(v > 0.10) + i32(v > 0.22) + i32(v > 0.35) + i32(v > 0.50) + i32(v > 0.65) + i32(v > 0.82);
}

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(canvas));
    let guard = vec2(view.crop.z);
    let texel = guard + view.crop.xy + mesh.uv * (size - 2.0 * guard);
    var color = textureSample(canvas, nearest, texel / size).rgb;
    let hurt = view.border.x; let revenge = view.border.y; let time = view.border.z; let reach = view.border.w;
    if hurt + revenge > 0.0 {
        // Mixed as seen on screen, so it is as strong over a dark sea as over pale stone.
        var seen = pow(color, vec3(1.0 / 2.2));
        let p = floor(mesh.uv * vec2(640.0, 360.0)) + 0.5;
        var ices = ICES; var reds = REDS;
        if revenge > 0.0 {
            // Blue steps back while red shows, or the two would mix to pink.
            let ice = min(revenge, 1.25) * (1.0 - 0.8 * min(hurt * 1.5, 1.0));
            let n = dashes(p, reach * (0.45 + 0.50 * revenge), 8.0, time, min(ice * 1.35, 1.0));
            if n > 0 { seen = mix(seen, ices[n - 1].rgb, ices[n - 1].a); }
        }
        if hurt > 0.0 {
            let n = dashes(p, reach * (0.70 + 0.35 * hurt), 41.0, time, min(hurt * 1.5, 1.0));
            if n > 0 { seen = mix(seen, reds[n - 1].rgb, reds[n - 1].a); }
        }
        color = pow(seen, vec3(2.2));
    }
    return vec4(color, 1.0);
}
