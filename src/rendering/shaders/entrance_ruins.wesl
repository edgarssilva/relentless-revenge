import bevy_render::view::{position_ndc_to_world, View};
import super::palette::Palette;

fn stone_noise(point: vec2<f32>) -> f32 {
    let seed = fract(vec3(point.x, point.y, point.x) * vec3(0.1031, 0.1030, 0.0973));
    let mixed = seed + vec3(dot(seed, seed.yzx + vec3(33.33)));
    return fract((mixed.x + mixed.y) * mixed.z);
}

// Sample the masonry in its vertical X/Z plane. A second plane gives the
// openings a visible inner edge when the orthographic view cuts across them.
fn arcade(point: vec2<f32>) -> f32 {
    let span = 67.0;
    let bay = floor(point.x / span + 0.5);
    let x = point.x - bay * span;
    let z = point.y + 91.0;
    let arch = length(vec2(x, max(z, 0.0) * 0.92));
    if abs(x) > 31.0 || arch < 22.0 || z > 29.0 {
        return 0.0;
    }
    let course = floor(z / 7.0);
    let block = floor((x + course * 6.0) / 12.0);
    let roof = 26.0 + floor(stone_noise(vec2(bay, block)) * 4.0);
    let mortar = fract(z / 7.0) < 0.10 || fract((x + course * 6.0) / 12.0) < 0.055;
    let trim = arch < 26.0;
    let tone = select(0.63 + stone_noise(vec2(block + 13.0 * bay, course)) * 0.14, 0.87, trim);
    return select(0.0, tone * select(1.0, 0.64, mortar), z < roof);
}

fn arcade_wall(origin: vec3<f32>, direction: vec3<f32>) -> f32 {
    let front = origin + direction * ((76.0 - origin.y) / direction.y);
    let back = front + direction * (5.0 / direction.y);
    let face = arcade(front.xz + vec2(23.0, 0.0));
    let inner = arcade(back.xz + vec2(23.0, 0.0)) * 0.45;
    return max(face, inner) * smoothstep(-129.0, -103.0, front.z);
}

fn pillar(origin: vec3<f32>, direction: vec3<f32>) -> f32 {
    let front_x = origin.x + direction.x * ((27.0 - origin.y) / direction.y);
    let span = 83.0;
    let column = floor((front_x + 19.0) / span + 0.5);
    let center = column * span - 19.0;
    let height = -32.0 + floor(stone_noise(vec2(column, 4.0)) * 12.0);
    let bounds_min = vec3(center - 5.0, 27.0, -77.0);
    let bounds_max = vec3(center + 5.0, 38.0, height);
    let t0 = (bounds_min - origin) / direction;
    let t1 = (bounds_max - origin) / direction;
    let near = min(t0, t1);
    let far = max(t0, t1);
    let hit = max(near.x, max(near.y, near.z));
    if hit > min(far.x, min(far.y, far.z)) {
        return 0.0;
    }
    let point = origin + direction * hit;
    let broken_edge = height - select(4.0, 0.0, point.x > center - 1.0)
        - select(2.0, 0.0, point.y > 32.0);
    let fade = smoothstep(-77.0, -45.0, point.z);
    let seam = fract(point.z / 8.0) < 0.08;
    let tone = select(0.67, 0.40, near.x > near.y) * select(1.0, 0.56, seam);
    // Intersect the lowered top on the broken side rather than leaving a hole.
    let top = near.z >= max(near.x, near.y);
    let chipped_top_hit = hit + (broken_edge - height) / direction.z;
    if top && chipped_top_hit <= min(far.x, far.y) {
        return 0.94 * fade;
    }
    return select(0.0, tone * fade, point.z <= broken_edge);
}

fn dither_stone(pixel: vec2<i32>, amount: f32, shadow: vec3<f32>, light: vec3<f32>) -> vec3<f32> {
    let bayer = array(0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5);
    let index = (pixel.y & 3) * 4 + (pixel.x & 3);
    let threshold = (f32(bayer[index]) + 0.5) / 16.0;
    return select(shadow, light, amount > threshold);
}

fn dust_texel(
    point: vec2<f32>,
    width: f32,
    spacing: vec2<f32>,
    drift: vec2<f32>,
) -> vec3<f32> {
    let cell = floor((point - drift) / spacing);
    let seed = stone_noise(cell);
    let height = stone_noise(cell.yx + vec2(13.0, 7.0));
    let center = (cell + vec2(0.15) + 0.7 * vec2(seed, height)) * spacing + drift;
    let offset = floor(point * width) - floor(center * width);
    return vec3(offset, seed);
}

fn dust_travel(size: vec2<f32>, origin: vec3<f32>, view: View) -> vec2<f32> {
    let width = size.x - 2.0;
    let camera = view.world_from_view[3].xyz - origin;
    let right = view.world_from_view[0].xyz;
    let up = view.world_from_view[1].xyz;
    let world_width = 2.0 * length(view.world_from_clip[0].xyz) * width / size.x;
    return vec2(dot(camera, right), -dot(camera, up)) / world_width;
}

fn foreground_dust(pixel: vec2<i32>, size: vec2<f32>, ruins: vec4<f32>, view: View) -> f32 {
    let width = size.x - 2.0;
    let point = (vec2<f32>(pixel) + 0.5 - size * 0.5) / width;
    let seconds = ruins.w - 1.0;
    let travel = dust_travel(size, ruins.xyz, view);
    let mote = dust_texel(
        point + travel * 1.65 + vec2(0.21, 0.17), width,
        vec2(0.43, 0.30), seconds * vec2(0.012, -0.007),
    );
    let radius = length(mote.xy);
    let shape = 1.0 - smoothstep(0.0, 1.49, radius);
    let glow = smoothstep(-0.25, 0.85, sin(seconds * 0.95 + mote.z * 31.0));
    return shape * glow * 0.35;
}

fn entrance_ruins(pixel: vec2<i32>, size: vec2<f32>, ruins: vec4<f32>, view: View, palette: Palette) -> vec3<f32> {
    let direction = -view.world_from_view[2].xyz;
    let backdrop = palette[0].linear_rgb;
    if direction.x >= -0.01 || direction.y <= 0.01 || direction.z >= -0.01 {
        return backdrop;
    }

    let point = vec2<f32>(pixel) + 0.5;
    let ndc = point / size * vec2(2.0, -2.0) + vec2(-1.0, 1.0);
    let world = position_ndc_to_world(vec3(ndc, 1.0), view.world_from_clip) - ruins.xyz;
    let camera = view.world_from_view[3].xyz - ruins.xyz;
    let floor_point = world - direction * (world.z / direction.z);
    let floor_center = camera - direction * (camera.z / direction.z);
    // Lower the apparent horizon while retaining the camera's isometric axes.
    let up = view.world_from_view[1].xyz;
    let view_height = 2.0 * length(view.world_from_clip[1].xyz);
    let screen_y = point.y / size.y;
    let far_origin = floor_point - floor_center * 0.90 + up * (0.18 * view_height);
    let near_origin = floor_point - floor_center * 0.67 + up * (0.27 * view_height);
    let distant = arcade_wall(far_origin, direction) * smoothstep(0.35, 0.64, screen_y);
    let near = pillar(near_origin, direction) * smoothstep(0.43, 0.70, screen_y);

    let slate = palette[4].linear_rgb;
    let haze = exp(-4.5 * abs(screen_y - 0.68));
    let abyss = mix(backdrop, slate, 0.08 + 0.17 * haze);
    let far_stone = dither_stone(pixel, distant, abyss, mix(abyss, slate, 0.43));
    let stone = dither_stone(pixel, near, far_stone, slate);

    // Keep motes on the same texel grid as the scene, with faster parallax than the stone.
    let width = size.x - 2.0;
    let travel = dust_travel(size, ruins.xyz, view);
    let seconds = ruins.w - 1.0;
    let mote = dust_texel(
        (point - size * 0.5) / width + travel * 0.48, width,
        vec2(0.245, 0.205), seconds * vec2(0.0038, -0.0026),
    );
    let glow = max(0.0, 0.45 + 0.55 * sin(seconds * 0.75 + mote.z * 31.0));
    return mix(stone, palette[7].linear_rgb, select(0.0, glow * 0.62, all(mote.xy == vec2(0.0))));
}
