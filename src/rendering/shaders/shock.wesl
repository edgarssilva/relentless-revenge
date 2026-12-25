import super::colors::REVENGE_RING_2;
import super::outlines::{profile, PLAYER};
import super::scene::{scene_color, scene_normals, style, view};
import bevy_render::view::position_ndc_to_world;

// How wide the wave is on the floor, and how many pixels it pushes the picture at most.
const WIDTH = 13.0;
const PUSH = 6.0;

fn grain(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }

fn him(pixel: vec2<i32>) -> bool { return profile(textureLoad(scene_normals, pixel, 0)) == PLAYER; }

// Revenge breaks out of him: a ring runs over the floor and pushes the picture outward.
// It only ever moves whole pixels, so everything stays as crisp as it was drawn.
fn shock(pixel: vec2<i32>, uv: vec2<f32>) -> vec4<f32> {
    let still = textureLoad(scene_color, pixel, 0);
    if style.shock.w <= 0.0 { return still; }
    let ray = view.world_from_view[2].xyz;
    let near = position_ndc_to_world(vec3(uv * vec2(2.0, -2.0) + vec2(-1.0, 1.0), 0.5), view.world_from_clip);
    let away = (near - ray * (near.z / ray.z)).xy - style.shock.xy;
    let r = length(away);
    // The edge is torn, and gaps open in it as it travels.
    let turn = atan2(away.y, away.x) / 6.2831853 + 0.5;
    let torn = grain(vec2(floor(turn * 90.0), 3.0));
    let behind = style.shock.z + 1.6 * torn - r;
    let left = style.shock.w;
    // He stands calm in the middle of it.
    if behind < 0.0 || behind > WIDTH || him(pixel) { return still; }
    // The way out as it looks on the screen, up is minus.
    let out = normalize((view.view_from_world * vec4(away, 0.0, 0.0)).xy * vec2(1.0, -1.0));
    let swell = sin(3.14159 * sqrt(behind / WIDTH));
    let source = pixel - vec2<i32>(round(out * PUSH * swell * left));
    if him(source) { return still; }
    var color = textureLoad(scene_color, source, 0).rgb;
    // Two brush strokes: light where the ground is pressed up, dark in the dip behind it.
    // They break into fewer and shorter pieces on the way out.
    let piece = floor(turn * floor(style.shock.z * 1.1 + 4.0));
    let light = grain(vec2(piece, 11.0)); let dark = grain(vec2(piece, 23.0));
    if behind < 1.2 + 2.2 * left * light && light < 0.25 + left { color = mix(color * 1.3, REVENGE_RING_2, 0.14); }
    else if behind > 6.5 && behind < 6.5 + 2.6 * left * dark && dark > 0.9 - left { color *= 0.6; }
    return vec4(color, still.a);
}
