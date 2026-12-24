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

fn dither_threshold(pixel: vec2<i32>) -> f32 {
    let bayer = array(0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5);
    let index = (pixel.y & 3) * 4 + (pixel.x & 3);
    return (f32(bayer[index]) + 0.5) / 16.0;
}

fn banded_stone(amount: f32, shadow: vec3<f32>, light: vec3<f32>) -> vec3<f32> {
    return mix(shadow, light, round(amount * 5.0) / 5.0);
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

fn dust_travel(size: vec2<f32>, width: f32, origin: vec3<f32>, view: View) -> vec2<f32> {
    let camera = view.world_from_view[3].xyz - origin;
    let right = view.world_from_view[0].xyz;
    let up = view.world_from_view[1].xyz;
    let world_width = 2.0 * length(view.world_from_clip[0].xyz) * width / size.x;
    return vec2(dot(camera, right), -dot(camera, up)) / world_width;
}

fn foreground_dust(
    pixel: vec2<i32>, size: vec2<f32>, ruins: vec4<f32>, view: View, guard_texels: f32,
) -> f32 {
    let width = size.x - 2.0 * guard_texels;
    let point = (vec2<f32>(pixel) + 0.5 - size * 0.5) / width;
    let seconds = ruins.w - 1.0;
    let travel = dust_travel(size, width, ruins.xyz, view);
    let mote = dust_texel(
        point + travel * 1.65 + vec2(0.21, 0.17), width,
        vec2(0.43, 0.30), seconds * vec2(0.012, -0.007),
    );
    let radius = length(mote.xy);
    let shape = 1.0 - smoothstep(0.0, 1.49, radius);
    let glow = smoothstep(-0.25, 0.85, sin(seconds * 0.95 + mote.z * 31.0));
    return shape * glow * 0.35;
}

// Coordinates are in a 640-wide reference frame, independent of canvas resolution.
fn chain(p: vec2<f32>) -> bool {
    let y = abs(fract(p.y / 14.0 + 0.5) * 14.0 - 7.0);
    let link = length(vec2(p.x, max(y - 2.0, 0.0)));
    return (link < 4.8 && link > 2.2) || (abs(p.x) < 1.4 && y > 2.0);
}

// A negative tone leaves the scenery behind the ironwork visible.
fn iron_bell(p: vec2<f32>) -> f32 {
    let x = abs(p.x);
    if p.y < -47.0 {
        let cable = x - 10.0 + (p.y + 49.0) * 0.56;
        if chain(vec2(cable, p.y * 1.14)) { return 0.08; }
        let crown = length(vec2(x - 9.0, p.y + 49.0));
        return select(-1.0, 0.24, crown < 11.0 && crown > 6.0);
    }
    if x > 69.0 || p.y > 77.0 { return -1.0; }
    // Rounded shoulder, flared skirt and rolled lip.
    let flare = max(0.0, (p.y + 21.0) / 67.0);
    let shoulder = max(0.0, -p.y - 22.0);
    let radius = 37.0 - 0.042 * shoulder * shoulder + 27.0 * flare * flare * flare;
    let rim = length(vec2(p.x, (p.y - 48.0) * 5.5));
    if rim < 68.0 || p.y > 48.0 {
        if length(p - vec2(-4.0, 66.0)) < 10.0 || (abs(p.x + 4.0) < 4.0 && p.y < 64.0) {
            return select(0.08, 0.53, p.x < -10.0);
        }
        if rim < 61.0 { return 0.015; }
        return select(-1.0, 0.60, rim < 68.0);
    }
    let y = p.y + 9.0 * (1.0 - min(1.0, x * x / (radius * radius)));
    let band = min(abs(y + 21.0), min(abs(y + 15.0), abs(y - 36.0)));
    if x > radius + select(0.0, 3.0, band < 2.0) { return -1.0; }
    let side = p.x / radius;
    var tone = select(0.29, 0.13, side > 0.28);
    if side < -0.5 { tone = 0.51; }
    if side < -0.87 || x > radius - 1.5 { tone = 0.83; }
    if band < 2.0 || y > 43.0 { tone += 0.29; }
    if band < 0.9 || (y > 39.0 && y < 43.0) { tone *= 0.26; }
    // Raised diamond cast into the iron.
    let crest = abs(p.x + 12.0) + abs(y - 10.0) * 0.58;
    if abs(crest - 10.0) < 1.3 || crest < 3.0 { tone += 0.24; }
    // Split runs through the bands, widening toward the mouth.
    let split = 10.0 + 0.23 * y + abs(y - 7.0) * 0.19
        - 0.78 * clamp(y - 6.0, 0.0, 12.0) + 0.9 * clamp(y - 24.0, 0.0, 9.0);
    if y > 6.0 && y < 23.0 && abs(p.x - 6.0 - y - abs(y - 14.0) * 0.44) < 1.0 {
        return 0.035;
    }
    if y > -25.0 && abs(p.x - split) < 1.0 + 0.032 * (y + 25.0) {
        return select(0.0, 0.93, p.x - split < -0.9);
    }
    return tone;
}

fn belfry(point: vec2<f32>, depth: u32, on_right: bool) -> f32 {
    let descent = clamp(f32(depth) - 1.0, 0.0, 4.0);
    let scale = 1.04 + 0.12 * descent * descent;
    let inset = 114.0 + 17.0 * descent;
    let center = vec2(select(inset, 640.0 - inset, on_right), 105.0 - 12.5 * descent * descent);
    let local = (point - center) / scale;
    return iron_bell(vec2(local.x + 0.16 * local.y, local.y - 0.16 * local.x));
}

fn keep_wall(p: vec2<f32>) -> f32 {
    let bay = floor(p.x / 174.0);
    let x = abs(fract(p.x / 174.0) - 0.5) * 174.0;
    let seed = stone_noise(vec2(bay, 7.0));
    let y = p.y - 108.0;
    let width = 19.0 + floor(seed * 13.0);
    if x < width {
        let roof = -98.0 + 44.0 * seed + 9.0 * floor(stone_noise(vec2(bay, floor(p.x / 7.0))) * 3.0);
        let slit = length(vec2(x - 9.0, min(y + 29.0, 0.0)));
        if y < roof || (slit < 4.0 && y < -8.0) { return 0.0; }
        let edge = x > width - 5.0 || abs(y) < 3.0 || abs(y + 6.0) < 1.0;
        return select(0.39 + 0.22 * seed, 0.75, edge);
    }
    let arch = length(vec2(87.0 - x, min(p.y - 190.0, 0.0)));
    let broken = bay == 1.0 && x > 51.0 + floor(p.y / 9.0) % 3.0 * 5.0;
    let ledge = 112.0 + floor(stone_noise(floor(p / vec2(11.0, 360.0))) * 3.0) * 2.0;
    return select(0.0, select(0.54, 0.74, arch < 62.0), !broken && arch > 57.0 && p.y > ledge);
}

fn mist(p: vec2<f32>) -> f32 {
    let cell = floor(p);
    let t = smoothstep(vec2(0.0), vec2(1.0), fract(p));
    let a = mix(stone_noise(cell), stone_noise(cell + vec2(1.0, 0.0)), t.x);
    let b = mix(stone_noise(cell + vec2(0.0, 1.0)), stone_noise(cell + vec2(1.0)), t.x);
    return mix(a, b, t.y);
}

fn entrance_ruins(
    pixel: vec2<i32>, size: vec2<f32>, ruins: vec4<f32>, view: View, palette: Palette, guard_texels: f32,
    entrance_floor: u32, exit_position: vec3<f32>,
) -> vec3<f32> {
    let direction = -view.world_from_view[2].xyz;
    let backdrop = palette[0].linear_rgb;
    let faces_wall = direction.x < -0.01 && direction.y > 0.01 && direction.z < -0.01;

    let point = vec2<f32>(pixel) + 0.5;
    let ndc = point / size * vec2(2.0, -2.0) + vec2(-1.0, 1.0);
    let world = position_ndc_to_world(vec3(ndc, 1.0), view.world_from_clip) - ruins.xyz;
    let camera = view.world_from_view[3].xyz - ruins.xyz;
    let floor_point = world - direction * (world.z / direction.z);
    let floor_center = camera - direction * (camera.z / direction.z);
    // Lower the apparent horizon while retaining the camera's isometric axes.
    let up = view.world_from_view[1].xyz;
    let visible = size - vec2(2.0 * guard_texels);
    let view_height = 2.0 * length(view.world_from_clip[1].xyz) * visible.y / size.y;
    let screen_y = (point.y - guard_texels) / visible.y;
    let far_origin = floor_point - floor_center * 0.90 + up * (0.18 * view_height);
    let near_origin = floor_point - floor_center * 0.67 + up * (0.27 * view_height);
    var distant = 0.0;
    var near = 0.0;
    if faces_wall {
        distant = arcade_wall(far_origin, direction) * smoothstep(0.24, 0.54, screen_y);
        near = pillar(near_origin, direction) * smoothstep(0.31, 0.58, screen_y);
    }

    let width = visible.x;
    let travel = dust_travel(size, width, ruins.xyz, view);
    let seconds = ruins.w - 1.0;
    let frame = (point - size * 0.5) * (640.0 / width) + vec2(320.0, 180.0);
    let skyline = frame + travel * 32.0 + vec2(0.0, 9.0 * (f32(entrance_floor) - 1.0));
    let slate = palette[4].linear_rgb;
    let dusk = palette[32].linear_rgb;
    let haze = exp(-4.5 * abs(screen_y - 0.40));
    let cloud = mist(skyline / vec2(126.0, 39.0) - vec2(seconds * 0.024, 0.0));
    let sky = mix(backdrop, dusk, 0.13 + haze * (0.32 + 0.42 * cloud));
    let wall = keep_wall(skyline) * (1.0 - smoothstep(128.0, 285.0, skyline.y));
    var scene = mix(sky, backdrop, wall);
    // Keep the bell opposite the route out of spawn. The boss arena has a fixed composition.
    let route = dot(exit_position - ruins.xyz, view.world_from_view[0].xyz);
    let iron = belfry(frame + travel * 95.0, entrance_floor, entrance_floor < 5u && route < 0.0);
    if iron >= 0.0 {
        scene = mix(backdrop, palette[5].linear_rgb, 0.035 + 0.80 * iron);
    }
    let veil = mist((frame + travel * 135.0) / vec2(98.0, 21.0) + vec2(seconds * 0.037, 0.0));
    scene = mix(scene, dusk, smoothstep(0.32, 0.92, veil) * haze * 0.33);
    let far_stone = banded_stone(distant, scene, mix(scene, palette[5].linear_rgb, 0.36));
    var stone = banded_stone(near, far_stone, mix(slate, palette[5].linear_rgb, 0.42));

    // Sparse chips falling behind the platform, on a separate plane from the rising dust.
    let chip = dust_texel(frame + travel * 178.0, 1.0, vec2(157.0, 212.0), seconds * vec2(-1.5, 23.0));
    if chip.z > 0.52 && abs(chip.x) + abs(chip.y + 0.5 * chip.x) < 1.8 {
        stone = mix(stone, slate, 0.75);
    }
    let mote = dust_texel(
        (point - size * 0.5) / width + travel * 0.48, width,
        vec2(0.245, 0.205), seconds * vec2(0.0038, -0.0026),
    );
    let glow = max(0.0, 0.45 + 0.55 * sin(seconds * 0.75 + mote.z * 31.0));
    return mix(stone, palette[7].linear_rgb, select(0.0, glow * 0.62, all(mote.xy == vec2(0.0))));
}
