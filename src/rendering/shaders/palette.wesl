import bevy_render::color_operations::linear_rgb_to_oklab;

const PALETTE_SIZE: u32 = 39u;
const INK_SWATCH: u32 = 1u;

struct PaletteSwatch {
    linear_rgb: vec3<f32>,
    oklab: vec3<f32>,
    ramp_bounds: vec2<u32>,
}

alias Palette = array<PaletteSwatch, PALETTE_SIZE>;

fn nearest_swatch(linear_color: vec3<f32>, lightness_shift: f32, palette: Palette) -> vec3<f32> {
    var desired = linear_rgb_to_oklab(max(linear_color, vec3(0.0)));
    desired.x = clamp(desired.x + lightness_shift, 0.0, 1.0);
    var closest = 0u;
    var best_distance = 1e10;

    for (var index = 0u; index < PALETTE_SIZE; index += 1u) {
        let swatch = palette[index];
        // An authored toon color only steps to neighbors in its own ramp.
        let rgb_delta = abs(swatch.linear_rgb - linear_color);
        if all(rgb_delta < vec3(0.001)) {
            let step = i32(lightness_shift > 0.035) - i32(lightness_shift < -0.035);
            let ramp_index = clamp(i32(index) + step, i32(swatch.ramp_bounds.x), i32(swatch.ramp_bounds.y));
            return palette[ramp_index].linear_rgb;
        }
        let delta = swatch.oklab - desired;
        let distance = dot(delta, delta);
        if distance < best_distance {
            closest = index;
            best_distance = distance;
        }
    }
    return palette[closest].linear_rgb;
}
