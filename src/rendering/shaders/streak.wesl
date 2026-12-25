import bevy_pbr::render::forward_io::VertexOutput;
import super::colors::{RED_DASH_1, RED_DASH_2, REVENGE_DASH_1, REVENGE_DASH_2};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> stroke: vec4<f32>;

fn hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p); let f = fract(p); let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}

// One dry brush stroke from where he stood to where he is.
@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let x = mesh.uv.x;
    let age = clamp(stroke.y, 0.0, 1.0);
    let wander = (noise(vec2(x * 2.2 * stroke.x, stroke.w)) - 0.5) * 0.16;
    let y = (mesh.uv.y - 0.5 + wander) * 2.0;
    // Bristles: long thin strips that run out of ink at different places.
    let strip = noise(vec2(x * 1.6 * stroke.x + stroke.w, y * 17.0 + stroke.w)) * 0.62 + noise(vec2(x * 5.0 * stroke.x, y * 41.0)) * 0.38;
    // Pointed at both ends, fattest just behind him, frayed along both sides.
    let shape = pow(smoothstep(0.0, 0.80, x), 0.75) * (1.0 - smoothstep(0.86, 1.0, x));
    let fray = (noise(vec2(x * 7.0 * stroke.x, floor(y * 9.0) + stroke.w)) - 0.35) * 0.45;
    let edge = shape * (0.72 - 0.45 * age) + fray * smoothstep(0.02, 0.2, shape) - abs(y);
    // Never turn the ends of a smoothstep around, each graphics chip may do what it wants then.
    let dry = 0.20 + 0.80 * age + 0.38 * (1.0 - smoothstep(0.0, 0.5, x)) - 0.45 * clamp(edge, 0.0, 0.5);
    let ink = smoothstep(0.0, 0.03, edge) * smoothstep(dry, dry + 0.06, strip);
    // A few loose lines outside the stroke.
    let lane = floor(mesh.uv.y * 15.0);
    let begin = hash(vec2(lane, stroke.w)); let reach = 0.25 + 0.4 * hash(vec2(lane + 9.0, stroke.w));
    let thin = 1.0 - smoothstep(0.05, 0.13, abs(fract(mesh.uv.y * 15.0) - 0.5));
    let line = thin * step(0.45, hash(vec2(lane, 3.0 + stroke.w))) * smoothstep(begin * 0.7, begin * 0.7 + 0.1, x) * (1.0 - smoothstep(begin * 0.7 + reach, begin * 0.7 + reach + 0.12, x)) * (1.0 - age);
    let accent = mix(RED_DASH_2, REVENGE_DASH_2, stroke.z);
    let dark = mix(RED_DASH_1, REVENGE_DASH_1, stroke.z);
    let pale = smoothstep(0.66, 0.72, strip);
    let color = mix(dark, accent, clamp(max(pale * 0.7, 0.0), 0.0, 1.0));
    let alpha = max(ink, line * 0.85);
    return vec4(mix(accent, color, step(line, ink)), alpha);
}
