import bevy_pbr::render::forward_io::VertexOutput;
import super::ground::over_the_edge;
import super::colors::{RED_RING_1, RED_RING_2, REVENGE_RING_1, REVENGE_RING_2};

// How much of it is there, then Revenge.
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> now: vec4<f32>;

fn hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p); let f = fract(p); let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}

// One brush circle. It burns away from the back on both sides, what is left is his time.
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    if over_the_edge(in.position) { discard; }
    let p = in.uv * 2.0 - 1.0;
    let turn = fract(atan2(p.y, p.x) / 6.2831853 + 0.875);
    // Each half has its own end.
    let ends = now.x - (1.0 - 2.0 * abs(turn - 0.5));
    if ends < 0.0 { discard; }
    let wander = 0.05 * (noise(vec2(turn * 9.0, 3.0)) - 0.5);
    let wide = (0.10 + 0.09 * noise(vec2(turn * 6.0, 8.0))) * smoothstep(0.0, 0.10, ends);
    let across = (length(p) - 0.80 - wander) / max(wide, 0.001);
    if abs(across) > 1.0 { discard; }
    // Dry bristles.
    if noise(vec2(turn * 26.0, across * 5.0 + 20.0)) < 0.22 + 0.30 * abs(across) { discard; }
    let accent = across > 0.35 || ends < 0.03;
    var color = select(RED_RING_1, RED_RING_2, accent);
    if now.y > 0.5 { color = select(REVENGE_RING_1, REVENGE_RING_2, accent); }
    return vec4(color, select(0.86, 1.0, accent));
}
