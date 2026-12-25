import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::globals;
import super::ground::over_the_edge;
import super::colors::{BLUE_RING_1, BLUE_RING_2, BLUE_ARC_1, BLUE_ARC_2, REVENGE_RING_1, REVENGE_RING_2, REVENGE_ARC_1, REVENGE_ARC_2};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> ring: vec4<f32>;

fn hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2(127.1, 311.7)) + ring.w) * 43758.5453); }

// How far a point is from the nearest of a few bent bolts that run outward.
fn bolts(p: vec2<f32>, r: f32, redraw: f32) -> f32 {
    let angle = atan2(p.y, p.x);
    var near = 1.0;
    for (var n = 0.0; n < 7.0; n += 1.0) {
        let knot = floor(r * 9.0);
        let bend = mix(hash(vec2(n + redraw * 9.0, knot)), hash(vec2(n + redraw * 9.0, knot + 1.0)), fract(r * 9.0)) - 0.5;
        let way = (n + 0.7 * hash(vec2(n, redraw))) * 0.8975979 + bend * 0.55 / (r + 0.25);
        let off = abs(fract((angle - way) / 6.2831853 + 0.5) - 0.5) * 6.2831853 * r;
        near = min(near, off);
    }
    return near;
}

// A thin dry brush ring that runs outward and breaks up, and lightning over the floor inside it.
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    if over_the_edge(in.position) { discard; }
    let p = in.uv * 2.0 - 1.0;
    let r = length(p);
    let age = clamp((globals.time - ring.x) / ring.y, 0.0, 1.0);
    let front = mix(0.40, 0.97, 1.0 - (1.0 - age) * (1.0 - age));
    let turn = atan2(p.y, p.x) / 6.2831853 + 0.5;
    let near = bolts(p, r, floor(age * 3.0));
    let runs = r > 0.12 && r < front - 0.03 && r > 1.3 * age - 0.5;
    if runs && near < 0.030 {
        let core = near < 0.012;
        let thin = select(BLUE_ARC_1, BLUE_ARC_2, core);
        return vec4(select(thin, select(REVENGE_ARC_1, REVENGE_ARC_2, core), ring.z > 0.5), select(0.8, 1.0, core));
    }
    // Two strokes chase each other, thick at the head and thin at the tail.
    let half = fract(turn * 2.0 + 0.15);
    let wide = (0.035 + 0.075 * half) * (1.0 - 0.7 * age);
    let depth = (front - r) / wide;
    let gap = hash(vec2(floor(turn * 44.0), floor(depth * 3.0)));
    if depth < 0.0 || depth > 1.0 || half < 0.08 || gap < 0.15 + 0.6 * age { discard; }
    let accent = depth < 0.34;
    var color = select(BLUE_RING_1, BLUE_RING_2, accent);
    if ring.z > 0.5 { color = select(REVENGE_RING_1, REVENGE_RING_2, accent); }
    return vec4(color, select(0.86, 1.0, accent));
}
