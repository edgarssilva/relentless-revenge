import bevy_render::color_operations::{linear_rgb_to_oklab, linear_rgb_to_srgb};
import super::scene::style;

const MATERIAL_COLORS: u32 = 48u;
const PALETTE_SIZE: u32 = 68u;
const INK_SWATCH: u32 = 1u;

struct PaletteSwatch {
    linear_rgb: vec3<f32>,
    oklab: vec3<f32>,
    neighbors: vec2<u32>,
    lookup: u32,
}

alias Palette = array<PaletteSwatch, PALETTE_SIZE>;

// These read the table where it lies. Handing the whole table to a function makes a phone copy
// it for every single pixel, and the same goes for `view`.
fn nearest_swatch(linear_color: vec3<f32>, lightness_shift: f32) -> vec3<f32> {
    let rgb = vec3<u32>(round(linear_rgb_to_srgb(clamp(linear_color, vec3(0.0), vec3(1.0))) * 255.0));
    let key = (rgb.r + 4u * rgb.g + 9u * rgb.b) % 128u;
    let index = (style.palette[key / 4u].lookup >> (8u * (key % 4u))) & 255u;
    let authored = style.palette[index];
    if index < MATERIAL_COLORS && all(abs(authored.linear_rgb - linear_color) < vec3(0.001)) {
        if abs(lightness_shift) <= 0.035 {
            return authored.linear_rgb;
        }
        let step = select(authored.neighbors.x, authored.neighbors.y, lightness_shift > 0.0);
        return style.palette[step].linear_rgb;
    }

    return match_color(linear_color, lightness_shift, MATERIAL_COLORS);
}

// Only the final lighting pass can select the extra warm swatches.
fn match_color(linear_color: vec3<f32>, lightness_shift: f32, count: u32) -> vec3<f32> {
    var desired = linear_rgb_to_oklab(max(linear_color, vec3(0.0)));
    desired.x = clamp(desired.x + lightness_shift, 0.0, 1.0);
    var closest = 0u;
    var best_distance = 1e10;

    for (var candidate = 0u; candidate < count; candidate += 1u) {
        let delta = style.palette[candidate].oklab - desired;
        let distance = dot(delta, delta);
        if distance < best_distance {
            closest = candidate;
            best_distance = distance;
        }
    }
    return style.palette[closest].linear_rgb;
}
