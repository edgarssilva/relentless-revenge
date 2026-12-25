import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_functions::get_tag;
import bevy_pbr::render::mesh_view_bindings::globals;
import super::colors::{COIN_1, COIN_2, COIN_3, EXPERIENCE_1, EXPERIENCE_2, EXPERIENCE_3};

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

// A solid coin in a soft gold light, without an outline. It spins while it waits.
fn coin(p: vec2<f32>, tail: f32, turn: f32, pixel: f32) -> vec4<f32> {
    let flies = tail > 0.3;
    let phase = 6.2832 * (globals.time * 0.55 + turn);
    let wide = select(max(abs(cos(phase)), 0.4), 1.0, flies);
    let far = (length(vec2(p.x / wide, p.y)) - 1.0) * wide;
    // The same point the way the screen sees it, so its light side stays up while it flies.
    let up = -normalize(dpdy(p));
    let seen = vec2(p.x * up.y - p.y * up.x, dot(p, up));
    // A small star each time its face turns to us.
    let glint = select(smoothstep(0.93, 1.0, cos(2.0 * phase)), 0.0, flies);
    let star = abs(seen - vec2(-0.35, 0.4));
    if glint > 0.3 && min(star.x, star.y) < 0.5 * pixel && max(star.x, star.y) < 1.3 * glint {
        return vec4(COIN_3, 1.0);
    }
    if far < 0.1 {
        let lit = seen.x / wide * -0.5 + seen.y * 0.8;
        return vec4(select(select(COIN_2, COIN_1, lit < -0.50), COIN_3, lit > 0.38), 1.0);
    }
    let left = 1.0 - 0.75 * clamp(-p.x / max(tail, 1.0), 0.0, 1.0);
    let glow = outside(p, tail);
    if glow < 0.45 { return vec4(COIN_2, 0.32 * left); }
    if glow < 0.95 { return vec4(COIN_2, 0.12 * left); }
    discard;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let tag = get_tag(in.instance_index);
    let tail = f32(tag & 255u) / 255.0 * TAIL;
    let turn = f32((tag >> 8u) & 255u) / 255.0;
    var p = vec2(in.uv.x * (2.0 * REACH + TAIL) - REACH - TAIL, REACH - in.uv.y * 2.0 * REACH);
    // One pixel of the picture, in orb sizes.
    let pixel = max(length(vec2(dpdx(p.x), dpdy(p.x))), 0.001);

    if kind.x > 0.5 { return coin(p, tail, turn, pixel); }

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
