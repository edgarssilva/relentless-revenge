import bevy_pbr::render::forward_io::VertexOutput;
import super::colors::{EXPERIENCE_1, EXPERIENCE_2, EXPERIENCE_3};

// How far along, then 1 for the half in front of him and -1 for the half behind.
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> now: vec4<f32>;

// Same as in level_up.rs.
const FRAME = vec2(14.0, 22.0);
const BELOW = 6.0;
// A circle on the floor looks this much flatter from the camera.
const FLAT = 0.577;
// How much of the way a ribbon covers, and in how many straight pieces it is drawn.
const LONG = 0.48;
const PIECES = 48.0;

// Around him, closer and closer, and into his chest. The last number is how far in front it is.
fn path(k: f32, turn: f32) -> vec3<f32> {
    let angle = turn + 8.5 * k;
    let far = 12.5 * (1.0 - k * k);
    let depth = -sin(angle) * far;
    return vec3(cos(angle) * far, 11.0 * smoothstep(0.0, 1.0, k) - depth * FLAT, depth);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let uv = vec2(in.uv.x * 2.0 - 1.0, 2.0 - in.uv.y * 2.0);
    let p = uv * FRAME - vec2(0.0, BELOW);
    let head = 1.5 * now.x * (0.55 + 0.45 * now.x);
    var best = vec4(0.0);
    for (var ribbon = 0.0; ribbon < 2.0; ribbon += 1.0) {
        let turn = 3.14159 * ribbon - 0.6;
        for (var i = 0.0; i < PIECES; i += 1.0) {
            let k = i / PIECES;
            let tail = (head - k) / LONG;
            if tail < 0.0 || tail > 1.0 { continue; }
            let a = path(k, turn);
            if (a.z + 0.001) * now.y < 0.0 { continue; }
            let v = path(min(k + 1.0 / PIECES, head), turn).xy - a.xy;
            let along = clamp(dot(p - a.xy, v) / max(dot(v, v), 0.0001), 0.0, 1.0);
            let r = length(p - a.xy - v * along);
            let wide = 0.95 * (1.0 - tail);
            if r > wide + 0.45 { continue; }
            var color = vec4(EXPERIENCE_1, 0.40 * (1.0 - tail));
            if r < wide { color = vec4(EXPERIENCE_2, 1.0 - 0.45 * tail); }
            if r < wide * 0.55 && tail < 0.45 { color = vec4(EXPERIENCE_3, 1.0); }
            if color.a > best.a { best = color; }
        }
    }
    if best.a <= 0.01 { discard; }
    return best;
}
