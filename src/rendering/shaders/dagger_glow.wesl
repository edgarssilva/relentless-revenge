import super::palette::INK_SWATCH;
import super::scene::{scene_normals, scene_color, style, view};
import super::outlines::dagger;
import super::colors::{RED_AURA_1, BLUE_AURA_1, REVENGE_AURA_1};

// How far the glow reaches in pixels, and the light on the floor in world units.
const HALO = 6;
const FLOOR = 15.0;

fn on_screen(world: vec3<f32>, size: vec2<f32>) -> vec2<f32> {
    let clip = view.clip_from_world * vec4(world, 1.0);
    return (clip.xy / clip.w * vec2(0.5, -0.5) + 0.5) * size;
}

fn stepped(value: f32, steps: f32) -> f32 { return floor(value * steps + 0.5) / steps; }

// The daggers shine on what is around them. The glow follows their real shape and disappears
// with them behind a wall, the light on the stone comes from the whole length of the blade.
// It comes after the palette, which has no stone in these colors.
fn dagger_light(pixel: vec2<i32>, size: vec2<f32>, world: vec3<f32>, normal: vec3<f32>, base: vec3<f32>) -> vec3<f32> {
    let p = vec2<f32>(pixel) + 0.5;
    var color = base;
    // Keep the drawn line around them dark.
    let inked = distance(base, style.palette[INK_SWATCH].linear_rgb) < 0.01;
    for (var side = 0u; side < 2u; side += 1u) {
        let foot = style.daggers[2u * side];
        let point = style.daggers[2u * side + 1u];
        if foot.w <= 0.0 { continue; }
        let tint = select(select(RED_AURA_1, BLUE_AURA_1, point.w > 0.5), REVENGE_AURA_1, point.w > 1.5);

        let blade = point.xyz - foot.xyz;
        let to = foot.xyz + blade * saturate(dot(world - foot.xyz, blade) / max(dot(blade, blade), 0.01)) - world;
        let far = length(to);
        if far < FLOOR {
            let facing = saturate(dot(normal, to) / max(far, 0.1));
            let fall = 1.0 - far / FLOOR;
            color += tint * stepped(foot.w * facing * fall * fall, 12.0) * (0.03 + 0.75 * base);
        }

        // Far from the line between them there is nothing to look for.
        let a = on_screen(foot.xyz, size);
        let d = on_screen(point.xyz, size) - a;
        if distance(p, a + d * saturate(dot(p - a, d) / max(dot(d, d), 0.01))) > f32(HALO) + 6.0 { continue; }
        var nearest = 99.0;
        for (var y = -HALO; y <= HALO; y += 1) {
            for (var x = -HALO; x <= HALO; x += 1) {
                let away = f32(x * x + y * y);
                if away >= nearest || away > f32(HALO * HALO) { continue; }
                let at = clamp(pixel + vec2(x, y), vec2(0), vec2<i32>(size) - 1);
                // The black claw gives no light, only the color does.
                let lit = textureLoad(scene_color, at, 0).rgb;
                if max(lit.r, max(lit.g, lit.b)) > 0.12 && dagger(textureLoad(scene_normals, at, 0)) { nearest = away; }
            }
        }
        if nearest > 90.0 { continue; }
        // A stronger blade glows further, not only brighter.
        let fade = saturate(1.0 - sqrt(nearest) / (4.0 + 3.0 * saturate(foot.w)));
        color = mix(color, tint, select(1.0, 0.4, inked) * min(0.6, stepped(foot.w * fade * fade * 0.8, 16.0)));
    }
    return min(color, vec3(1.0));
}
