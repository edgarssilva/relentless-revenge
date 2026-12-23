import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

struct Hero {
    crop: vec4<f32>,
    eye: vec4<f32>,
    streak: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> hero: Hero;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var smooth_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var world: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var world_sampler: sampler;

const INK = vec3(0.0070, 0.0, 0.0097);
const RIM = vec3(0.332, 0.468, 0.905);

fn hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p); let f = fract(p); let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}

fn cover(uv: vec2<f32>) -> f32 { return textureSampleLevel(picture, smooth_sampler, uv, 0.0).a; }

fn ring(uv: vec2<f32>, texel: vec2<f32>, radius: f32) -> f32 {
    var most = 0.0;
    for (var i = 0u; i < 16u; i += 1u) {
        let a = f32(i) * 0.3926991;
        most = max(most, cover(uv + vec2(cos(a), sin(a)) * radius * texel));
    }
    return most;
}

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(picture));
    let texel = 1.0 / size;
    let px = mesh.uv * size;
    let unit = size.x / 2560.0;
    let here = textureSampleLevel(picture, smooth_sampler, mesh.uv, 0.0);

    // A brush line swells and thins. Shadow side heavier than the lit side.
    let below = cover(mesh.uv + vec2(-0.55, -0.83) * 5.0 * unit * texel);
    let wobble = noise(px / (13.0 * unit)) * 1.7 + noise(px / (5.0 * unit)) * 0.6;
    let width = unit * (1.5 + wobble + 1.7 * below);
    let line = max(ring(mesh.uv, texel, width), ring(mesh.uv, texel, width * 0.5));

    var color = here.rgb / max(here.a, 0.001);
    var alpha = here.a;
    color = mix(INK, color, here.a);
    alpha = max(alpha, line);

    // Pale line on the lit side keeps black cloth readable on dark floors.
    let lit = max(cover(mesh.uv + vec2(0.62, 0.78) * (width + 2.6 * unit) * texel), cover(mesh.uv + vec2(0.25, 0.97) * (width + 2.6 * unit) * texel));
    let rim = lit * (1.0 - alpha) * smoothstep(0.25, 0.55, noise(px / (22.0 * unit)) + 0.18);
    color = mix(color, RIM, rim);
    alpha = max(alpha, rim);

    // Whatever stands in front of him was marked by the pixel pass.
    let canvas = vec2<f32>(textureDimensions(world));
    let at = (hero.crop.z + hero.crop.xy + mesh.uv * (canvas - 2.0 * hero.crop.z)) / canvas;
    let clear = textureSampleLevel(world, world_sampler, at, 0.0).a;

    // One stroke of light for the eye: white core, ice edge, thinning tail.
    if hero.eye.w > 0.0 {
        let p = (px - hero.eye.xy) / hero.eye.z;
        let reach = max(0.001, length(hero.streak.xy));
        let dir = hero.streak.xy / reach;
        let x = dot(p, dir);
        let y = abs(dot(p, vec2(-dir.y, dir.x)));
        let tail = reach * (0.9 + 0.5 * hero.streak.z);
        let body = 0.20 * smoothstep(-0.62, -0.1, x) * (1.0 - smoothstep(0.0, tail, x));
        let aa = 1.2 / hero.eye.z;
        let glow = (1.0 - smoothstep(body, body + aa, y)) * step(0.01, body);
        let core = (1.0 - smoothstep(body * 0.5, body * 0.5 + aa, y)) * step(0.02, body);
        let halo = 0.45 * exp(-7.0 * max(0.0, y - body)) * smoothstep(-0.9, 0.0, x) * (1.0 - smoothstep(0.0, tail, x));
        color = mix(color, vec3(0.30, 0.72, 1.0), max(glow, halo));
        color = mix(color, vec3(0.86, 0.98, 1.0), core);
        alpha = max(alpha, max(glow, halo));
    }
    return vec4(color, alpha * clear);
}
