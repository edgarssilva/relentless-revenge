import bevy_pbr::render::forward_io::VertexOutput;
import super::colors::{EXPERIENCE_1, EXPERIENCE_2};
import super::ground::over_the_edge;

// How far along.
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> now: vec4<f32>;

// Same as in level_up.rs.
const REACH = 26.0;

// One thin line of light runs out over the floor with a faint wash behind it.
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    if over_the_edge(in.position) { discard; }
    let p = in.uv * 2.0 - 1.0;
    let r = length(p) * REACH;
    let angle = atan2(p.y, p.x);
    // Further out it is no longer a perfect circle.
    let bend = smoothstep(8.0, 24.0, r) * (0.4 * sin(5.0 * angle + 2.0) + 0.3 * sin(11.0 * angle - 9.0 * now.x));
    let front = 4.0 + (REACH - 5.0) * (1.0 - (1.0 - now.x) * (1.0 - now.x)) + bend;
    let behind = front - r;
    let left = 1.0 - smoothstep(0.25, 1.0, now.x);
    if behind < 0.0 || behind > 6.0 { discard; }
    if behind < 0.3 + 0.5 * left { return vec4(EXPERIENCE_2, 0.6 * left); }
    return vec4(EXPERIENCE_1, 0.28 * (1.0 - behind / 6.0) * left);
}
