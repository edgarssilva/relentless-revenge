import super::scene::{scene_normals, style, view, depth_of};
import super::level_light::him;
import super::colors::{RED_DASH_1, RED_RING_2, BLUE_RING_1, BLUE_RING_2, BLUE_ARC_1, BLUE_ARC_2, REVENGE_DASH_1, REVENGE_RING_2, REVENGE_ARC_1, REVENGE_ARC_2, LIGHTNING_1, LIGHTNING_2};

// How high the smoke rises, in pixels.
const RISE = 28;

fn hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p); let f = fract(p); let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}

// While nothing can touch him he is only a shadow with a torn edge, and smoke rises from it.
// His eyes and blades keep their color. With lightning in the smoke it runs along his edge.
fn smoke_body(pixel: vec2<i32>, base: vec3<f32>, front: ptr<function, f32>) -> vec3<f32> {
    let strong = style.smoke_feet.w;
    let charge = style.smoke_now.w;
    if strong <= 0.0 && charge <= 0.0 { return base; }
    let clip = view.clip_from_world * vec4(style.smoke_feet.xyz, 1.0);
    let feet = (clip.xy / clip.w * vec2(0.5, -0.5) + 0.5) * vec2<f32>(textureDimensions(scene_normals));
    let p = (vec2<f32>(pixel) - feet) * vec2(1.0, -1.0);
    if abs(p.x) > 70.0 || p.y < -30.0 || p.y > 130.0 { return base; }
    let t = style.smoke_now.x;
    let rage = style.smoke_now.y > 0.5;
    let dark = select(RED_DASH_1, REVENGE_DASH_1, rage);
    let accent = select(RED_RING_2, REVENGE_RING_2, rage);
    let inside = him(pixel);

    // How close his edge is, up to two pixels.
    var near = 9;
    for (var i = -2; i <= 2; i += 1) {
        for (var j = -2; j <= 2; j += 1) {
            let far = i * i + j * j;
            if far < near && him(pixel + vec2(i, j)) != inside { near = far; }
        }
    }
    // The flip charges: more and more lightning around him, one flash, then it stays.
    if charge > 0.0 && !inside && near <= 3 {
        let flash = max(charge - 1.0, 0.0);
        let gaps = mix(0.78, 0.44, min(charge, 1.0)) - flash * 0.2;
        if noise(p * 0.17 + vec2(-t * 6.0, t * 8.0)) > gaps {
            *front = max(*front, depth_of(style.smoke_feet.xyz));
            let soft = select(BLUE_ARC_1, REVENGE_ARC_1, rage);
            let bright = select(BLUE_ARC_2, REVENGE_ARC_2, rage);
            return mix(base, select(soft, bright, near <= 1 || flash > 0.4), select(0.5, 1.0, near <= 2));
        }
    }
    if strong <= 0.0 { return base; }
    let live = style.smoke_now.z > 0.5 && noise(p * 0.16 + vec2(t * 5.0, -t * 7.0)) > 0.52;
    if live && !inside && near <= 5 {
        *front = max(*front, depth_of(style.smoke_feet.xyz));
        let soft = select(BLUE_RING_1, LIGHTNING_1, rage);
        let bright = select(BLUE_RING_2, LIGHTNING_2, rage);
        return mix(base, select(soft, bright, near <= 2), strong * select(0.45, 0.95, near <= 2));
    }
    if inside {
        if near <= 2 && noise(p * 0.13 + vec2(0.0, -t * 5.0)) > 0.42 { return mix(base, accent, 0.95 * strong); }
        // A little of his shape stays, or he is a hole in the picture.
        return mix(base, dark * (1.0 + 3.2 * dot(base, vec3(0.3, 0.5, 0.2))), 0.94 * strong);
    }

    // The first of him straight below decides how high the smoke stands here.
    for (var k = 1; k <= RISE; k += 1) {
        let far = f32(k);
        let sway = i32(round(far * 0.22 * sin(t * 4.0 + p.y * 0.10)));
        if !him(pixel + vec2(sway, k)) { continue; }
        let tongue = noise(vec2(p.x * 0.17 + 0.3 * t, (p.y - far) * 0.02 + t * 1.7));
        let tall = 38.0 * (tongue - 0.25) * strong;
        if far > tall { return base; }
        // Torn, more and more toward the tips.
        if noise(vec2(p.x * 0.42, p.y * 0.16 - t * 7.0)) < 0.62 * far / tall { return base; }
        *front = max(*front, depth_of(style.smoke_feet.xyz));
        if tall - far < 1.6 && tongue > 0.55 { return mix(base, accent, 0.8); }
        return mix(base, dark, 0.92 - 0.5 * far / f32(RISE));
    }
    return base;
}
