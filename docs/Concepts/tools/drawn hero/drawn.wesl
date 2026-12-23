import bevy_pbr::render::forward_io::VertexOutput;

struct Drawing {
    cell: vec4<f32>,
    motion: vec4<f32>,
    body: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> drawing: Drawing;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var sheet: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var smooth_sampler: sampler;

fn hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p); let f = fract(p); let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}

// Red is the ink tone, green how much this spot is loose cloth, blue is skin.
fn look(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let inside = clamp(p, vec2(1.5), vec2(510.5));
    return textureSampleLevel(sheet, smooth_sampler, (drawing.cell.xy * 512.0 + inside) / size, 0.0);
}

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(sheet));
    var p = mesh.uv * 512.0;
    if drawing.cell.z > 0.5 { p.x = 512.0 - p.x; }
    let seconds = drawing.cell.w;

    // Knees: everything above the hips sinks whole, the legs fold to make room.
    let hip = drawing.body.x; let bend = drawing.body.y; let ground = 440.0;
    let folded = ground - (ground - p.y) * (ground - hip) / (ground - hip - bend);
    p.y = select(p.y, select(p.y - bend, folded, p.y > hip + bend), p.y < ground);
    // Lungs: the shoulders ride up, the chest gets wider. Lean pushes the head forward.
    let high = smoothstep(hip, hip - 130.0, p.y);
    let chest = high * (1.0 - smoothstep(hip - 120.0, hip - 215.0, p.y));
    p.y += drawing.body.z * high;
    p.x = mix(p.x, 182.0 + (p.x - 182.0) / (1.0 + 0.010 * drawing.body.z), chest) + drawing.body.w * high;

    // Cloth: a wave that travels outwards. Drawn on twelves, like the enemies.
    let beat = floor(seconds * 12.0) / 12.0;
    let loose = look(p, size).g;
    let flap = drawing.motion.y;
    let wave = sin(beat * flap - p.x * 0.022 - p.y * 0.012) + 0.5 * sin(beat * flap * 1.6 - p.x * 0.035);
    p += vec2(0.35, 1.0) * wave * loose * drawing.motion.x;

    // The hand never draws the same line twice.
    let redraw = floor(seconds * 8.0);
    p += (vec2(noise(p * 0.045 + redraw * 7.1), noise(p * 0.045 + 40.0 + redraw * 3.7)) - 0.5) * 1.8;

    let ink = look(p, size);
    let tone = pow(ink.r, 2.2);
    var color = mix(vec3(0.006, 0.004, 0.010), vec3(0.93, 0.94, 0.98), tone);
    var alpha = ink.a;
    if drawing.motion.z > 0.0 {
        color = mix(vec3(0.10, 0.42, 1.0), vec3(0.62, 0.90, 1.0), tone);
        alpha *= 0.55 * drawing.motion.z;
    }
    return vec4(color, alpha);
}
