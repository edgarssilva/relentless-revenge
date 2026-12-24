import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_functions::get_tag;
import bevy_pbr::render::mesh_view_bindings::globals;
import super::colors::{COIN_1, COIN_2, COIN_3, COIN_EDGE_1, EXPERIENCE_1, EXPERIENCE_2, EXPERIENCE_3};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> kind: vec4<f32>;

// Same as in orb.rs, in orb sizes.
const REACH = 2.0;
const TAIL = 5.0;

// The orb has a radius of 1 and flies to the right. Its tail gets thin behind it.
fn outside(p: vec2<f32>, tail: f32) -> f32 {
    let round = length(p) - 1.0;
    if tail < 0.05 || p.x > 0.0 { return round; }
    return min(round, abs(p.y) - (1.0 + p.x / tail));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let tag = get_tag(in.instance_index);
    let tail = f32(tag & 255u) / 255.0 * TAIL;
    let turn = f32((tag >> 8u) & 255u) / 255.0;
    var p = vec2(in.uv.x * (2.0 * REACH + TAIL) - REACH - TAIL, REACH - in.uv.y * 2.0 * REACH);
    // One pixel of the picture, in orb sizes.
    let pixel = max(length(vec2(dpdx(p.x), dpdy(p.x))), 0.001);

    if kind.x > 0.5 {
        // A coin. It spins while it waits.
        let spin = select(abs(cos(6.2832 * (globals.time * 0.55 + turn))), 1.0, tail > 0.3);
        let wide = max(spin, 0.5);
        let far = length(vec2(p.x / wide, p.y)) - 1.0;
        let edge = far * wide;
        if edge > pixel { discard; }
        if edge > 0.0 { return vec4(COIN_EDGE_1, 1.0); }
        let lit = p.x / wide * -0.5 + p.y * 0.8;
        return vec4(select(select(COIN_2, COIN_1, lit < -0.42), COIN_3, lit > 0.42), 1.0);
    }

    // Pure energy: no outline, only light that gets weaker toward the outside.
    // Its edge is never still, and the whole orb breathes.
    let time = 6.2832 * (globals.time + turn);
    let angle = atan2(p.y, p.x);
    let flicker = 0.10 * sin(3.0 * angle + 1.3 * time) + 0.07 * sin(5.0 * angle - 1.9 * time);
    let still = outside(p, tail) - 0.08 * sin(0.8 * time);
    let far = still + flicker;
    // The tail fades out behind it.
    let left = 1.0 - 0.60 * clamp(-p.x / max(tail, 1.0), 0.0, 1.0);
    if still < -0.58 { return vec4(EXPERIENCE_3, left); }
    if far < -0.05 { return vec4(EXPERIENCE_2, 0.95 * left); }
    if far < 0.32 { return vec4(EXPERIENCE_1, 0.60 * left); }
    if far < 0.75 { return vec4(EXPERIENCE_1, 0.20 * left); }
    discard;
}
