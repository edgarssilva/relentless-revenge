import super::scene::{scene_normals, style, view, depth_of};
import super::outlines::{dagger, profile, PLAYER};
import super::colors::{EXPERIENCE_1, EXPERIENCE_2, EXPERIENCE_3};

// His height in pixels, from the picture.
const TALL = 66.0;

fn him(pixel: vec2<i32>) -> bool {
    let last = vec2<i32>(textureDimensions(scene_normals)) - 1;
    let sample = textureLoad(scene_normals, clamp(pixel, vec2(0), last), 0);
    return profile(sample) == PLAYER && !dagger(sample);
}

// When he gains a level, jade light runs up his body and glows around his shape.
fn level_light(pixel: vec2<i32>, base: vec3<f32>, front: ptr<function, f32>) -> vec3<f32> {
    let now = style.level_light.w;
    if now >= 1.0 { return base; }
    let clip = view.clip_from_world * vec4(style.level_light.xyz, 1.0);
    let feet = (clip.xy / clip.w * vec2(0.5, -0.5) + 0.5) * vec2<f32>(textureDimensions(scene_normals));
    let p = (vec2<f32>(pixel) - feet) * vec2(1.0, -1.0);
    if abs(p.x) > 60.0 || p.y < -30.0 || p.y > 110.0 { return base; }

    // The upper edge is bent and never quite still, or it looks like a scanner.
    let along = 0.18 + 0.82 * now;
    let height = (p.y + 6.0 + 0.012 * p.x * p.x + 2.5 * sin(p.x * 0.28 + along * 14.0)) / TALL;
    let below = mix(-0.05, 1.75, along) - height;
    if below <= 0.0 || below >= 0.85 { return base; }
    let left = 1.0 - smoothstep(0.75, 1.0, along);
    if him(pixel) {
        if below < 0.07 { return EXPERIENCE_3; }
        if below < 0.24 { return mix(base, EXPERIENCE_2, 0.85); }
        if below < 0.50 { return mix(base, EXPERIENCE_2, 0.45 * left); }
        return mix(base, EXPERIENCE_1, 0.35 * left);
    }
    var near = 11;
    for (var i = -3; i <= 3; i += 1) {
        for (var j = -3; j <= 3; j += 1) {
            let far = i * i + j * j;
            if far < near && him(pixel + vec2(i, j)) { near = far; }
        }
    }
    if near >= 9 || below >= 0.75 { return base; }
    *front = max(*front, depth_of(style.level_light.xyz));
    if near > 2 { return mix(base, EXPERIENCE_1, 0.35 * left); }
    return mix(base, select(EXPERIENCE_1, EXPERIENCE_2, below < 0.24), 0.9 * left);
}
