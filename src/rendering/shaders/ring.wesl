import bevy_pbr::{
    prepass::utils::prepass_depth,
    render::{forward_io::VertexOutput, view_transformations::depth_ndc_to_view_z},
};
import bevy_pbr::render::mesh_view_bindings::globals;
import super::colors::{RED_RING_1, RED_RING_2, BLUE_RING_1, BLUE_RING_2, REVENGE_RING_1, REVENGE_RING_2};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> ring: vec4<f32>;

fn hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2(127.1, 311.7)) + ring.w) * 43758.5453); }

// True past the edge of the platform, where there is no floor to lie on.
fn over_the_edge(position: vec4<f32>) -> bool {
    let depth = prepass_depth(position, 0u);
    return depth == 0.0 || depth_ndc_to_view_z(position.z) - depth_ndc_to_view_z(depth) > 4.0;
}

// A thin dry brush ring that runs outward and breaks up.
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    if over_the_edge(in.position) { discard; }
    let p = in.uv * 2.0 - 1.0;
    let r = length(p);
    let age = clamp((globals.time - ring.x) / ring.y, 0.0, 1.0);
    let front = mix(0.40, 0.97, 1.0 - (1.0 - age) * (1.0 - age));
    let turn = atan2(p.y, p.x) / 6.2831853 + 0.5;
    // Two strokes chase each other, thick at the head and thin at the tail.
    let half = fract(turn * 2.0 + 0.15);
    let red = fract(turn + 0.075) < 0.5;
    let wide = (0.035 + 0.075 * half) * (1.0 - 0.7 * age);
    let depth = (front - r) / wide;
    let gap = hash(vec2(floor(turn * 44.0), floor(depth * 3.0)));
    if depth < 0.0 || depth > 1.0 || half < 0.08 || gap < 0.15 + 0.6 * age { discard; }
    let accent = depth < 0.34;
    var color = select(BLUE_RING_1, BLUE_RING_2, accent);
    if red { color = select(RED_RING_1, RED_RING_2, accent); }
    if ring.z > 0.5 { color = select(REVENGE_RING_1, REVENGE_RING_2, accent); }
    return vec4(color, select(0.86, 1.0, accent));
}
