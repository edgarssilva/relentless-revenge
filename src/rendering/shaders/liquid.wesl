import super::electricity::portal_energy;
import super::pixel_lights::reflected_lights;
import super::scene::{scene_depth, scene_color, view, style};
import super::entrance_ruins::mist;

// Orthographic depth is affine. Only world height is needed for water tests.
fn height_at(pixel: vec2<i32>, size: vec2<f32>) -> f32 {
    let uv = (vec2<f32>(pixel) + 0.5) / size;
    let ndc = uv * vec2(2.0, -2.0) + vec2(-1.0, 1.0);
    let z = textureLoad(scene_depth, pixel, 0);
    return (view.world_from_clip * vec4(ndc, z, 1.0)).z;
}

// A horizontal mirror sends the ray up the same screen column. An object
// h above the water projects 2*h*camera_up.z pixels of world distance away.
fn reflection(pixel: vec2<i32>, size: vec2<f32>, level: f32, wobble: i32) -> vec4<f32> {
    let pixels = view.world_from_view[1].z * size.y / length(view.world_from_clip[1].xyz);
    let x = pixel.x + wobble;
    if x < 0 || f32(x) >= size.x {
        return vec4(0.0);
    }
    // Project every source texel onto one mirror row. A fixed world-space
    // stride skips rows and a wide height tolerance repeats the same texel.
    let rows = min(pixel.y, i32(ceil(15.5 * pixels)));
    var previous_error = 0.0;
    var previous_valid = false;
    for (var row = 1; row <= rows; row += 1) {
        let q = vec2(x, pixel.y - row);
        let above = height_at(q, size) - level;
        let error = above * pixels - f32(row);
        let valid = above > 0.0;
        // Steep surfaces can straddle the target between texel centers.
        // Bridge small gaps only, so silhouettes don't smear across the water.
        let crosses = previous_valid && error * previous_error < 0.0
            && abs(error - previous_error) <= 3.0;
        if valid && (i32(round(above * pixels)) == row || crosses) {
            let nearer = crosses && abs(previous_error) < abs(error);
            let source = q + vec2(0, select(0, 1, nearer));
            return vec4(textureLoad(scene_color, source, 0).rgb, 1.0 - f32(row) / (18.0 * pixels));
        }
        previous_valid = valid;
        previous_error = error;
    }
    return vec4(0.0);
}

struct Liquid {
    deep: vec3<f32>,
    tint: vec3<f32>,
    crest: vec3<f32>,
    transmission: vec3<f32>,
    absorption: f32,
    reflectivity: f32,
}

fn basin_pixel(point: vec2<f32>) -> vec2<f32> {
    return floor(vec2(point.x + point.y, point.x - point.y) / vec2(0.424264, 0.734847));
}

// Dark plates separated by incandescent channels. Quantize the crust, then
// move short horizontal streaks of light through the exposed liquid.
fn lava_basin(px: vec2<f32>, seconds: f32) -> vec3<f32> {
    let bank = floor(px / vec2(3.0, 2.0));
    let broken = mist(bank / vec2(4.0, 2.0));
    let shelf = mist(px / vec2(54.0, 27.0) + broken * 0.38);
    let channel = abs(shelf - 0.5) + (broken - 0.5) * 0.15;
    let tick = floor(seconds * 6.0);
    let streak = mist((px + vec2(tick, 0.0)) / vec2(17.0, 3.0));
    let basalt = style.palette[0].linear_rgb;
    let red = style.palette[43].linear_rgb;
    let fire = style.palette[44].linear_rgb;
    var rock = mix(basalt, red, select(0.14, 0.25, broken > 0.48));
    if channel < 0.13 {
        rock = mix(basalt, red, 0.45);
    }
    if channel < 0.085 {
        rock = mix(basalt, red, 0.85);
    }
    if channel < 0.034 && streak > 0.56 {
        rock = mix(red, fire, 0.28);
    }
    return rock;
}

fn wave_pattern(px: vec2<f32>) -> vec2<f32> {
    let tick = floor(style.electricity.x * 8.0) / 8.0;
    let swell = mist(px / vec2(32.0, 6.0) + vec2(tick * 0.32, 0.0));
    let chop = mist(px / vec2(9.0, 1.9) - vec2(tick * 0.46, 0.0));
    let wave = 0.58 * swell + 0.42 * chop;
    return vec2(wave, chop);
}

fn liquid_surface(pixel: vec2<i32>, size: vec2<f32>, point: vec2<f32>, level: f32,
                  thickness: f32, bed: vec3<f32>, fluid: Liquid, reflection_light: ptr<function, vec3<f32>>) -> vec3<f32> {
    let pattern = wave_pattern(basin_pixel(point));
    let wave = pattern.x;
    let chop = pattern.y;
    let scale = (size.x - 2.0 * style.guard_texels) / 640.0;
    let shift = i32(round(round((wave - 0.5) * 7.0) * scale));
    let haze = saturate(thickness * fluid.absorption);
    var bottom = bed;
    // Reject offsets that would pull dry silhouettes under the surface.
    if haze < 1.0 && shift != 0 {
        let q = pixel + vec2(shift, 0);
        if q.x >= 0 && f32(q.x) < size.x {
            let below = level - height_at(q, size);
            if below > 0.0 && below < 1.0 / fluid.absorption {
                bottom = textureLoad(scene_color, q, 0).rgb;
            }
        }
    }
    let lit = mix(bottom * fluid.transmission, fluid.tint, 0.30);
    var color = mix(lit, fluid.deep, haze);
    // Keep the shallow mirror coherent while the bed still ripples.
    let mirror_shift = i32(round((wave - 0.5) * 2.0 * scale));
    let mirror = reflection(pixel, size, level, mirror_shift);
    color = mix(color, mirror.rgb * 0.72, mirror.a * fluid.reflectivity);
    if wave > 0.65 {
        color = mix(color, fluid.tint, 0.24);
    }
    if wave > 0.76 && chop > 0.65 {
        color = mix(color, fluid.crest, select(0.15, 0.46, wave > 0.82));
    }
    let lights = reflected_lights(vec3(point, level), f32(mirror_shift) / scale, chop);
    *reflection_light = lights * fluid.reflectivity;
    if style.discharge > 0.0 || (style.portal.z > 0.0 && style.channel < 1.0) {
        let mirror_point = vec3(point, level) + view.world_from_view[0].xyz * (f32(mirror_shift) * 0.36 / scale);
        *reflection_light += portal_energy(mirror_point, true) * fluid.reflectivity * select(0.18, 0.78, chop > 0.38);
    }
    return color;
}

fn pool_depth(point: vec2<f32>) -> f32 {
    let pool = mist(point / 17.0) * 0.72 + mist(point / 5.2) * 0.23 + mist(floor(point) / 2.0) * 0.05;
    return pool - (0.64 - style.tide * 0.35);
}

fn choir_water(pixel: vec2<i32>, size: vec2<f32>, world: vec3<f32>, depth: f32,
               bed: vec3<f32>, basin: bool, reflection_light: ptr<function, vec3<f32>>) -> vec3<f32> {
    let tide = select(1.0, style.tide, style.abyss == 1u);
    let level = select(0.56, -14.0 + tide * 5.0, basin);
    if depth > 0.0 && world.z > level { return bed; }
    let ray = view.world_from_view[2].xyz;
    let point = world.xy + ray.xy * ((level - world.z) / ray.z);
    var thickness = select(level - world.z, 50.0, depth == 0.0);
    var bank = 1.0;
    if !basin {
        if world.z < -0.10 || (style.kiln_heat > 0.0 && bed.r > bed.b * 8.0) { return bed; }
        bank = pool_depth(point);
        if bank < 0.0 { return bed; }
        thickness += bank * 5.0;
    }
    let deep = style.palette[38].linear_rgb;
    let tint = style.palette[40].linear_rgb;
    let foam = style.palette[42].linear_rgb;
    let water = Liquid(deep, select(tint, style.palette[39].linear_rgb, basin),
        select(foam, tint * 0.35, basin), vec3(0.38, 0.75, 0.79),
        select(0.21, 0.085, basin), select(0.88, 0.46, basin));
    var color = liquid_surface(pixel, size, point, level, thickness, bed, water, reflection_light);
    if !basin {
        for (var i = 0u; i < 2u; i += 1u) {
            let ring = style.ripples[i];
            if ring.w > 0.0 && ring.z < 0.8 {
                let radius = 0.75 + floor(ring.z * 16.0) * 0.42;
                let rim = abs(distance(point, ring.xy) - radius);
                if rim < 0.28 && pool_depth(ring.xy) > 0.0 {
                    color = mix(color, foam, (1.0 - ring.z / 0.8) * 0.42);
                }
            }
        }
    }
    // Short contact highlights where the surface meets a pillar or an ankle.
    if !basin && pixel.y > 0 && height_at(pixel - vec2(0, 1), size) > level {
        color = mix(color, foam, 0.32);
    }
    if bank < 0.022 {
        color = mix(color, foam, select(0.10, 0.34, bank < 0.008));
    }
    return color;
}
