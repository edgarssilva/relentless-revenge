import super::entrance_ruins::{stone_noise, mist, dust_travel};
import super::scene::{style, view};

// Stars are pinned to a distant pixel layer. Only the longer rays twinkle.
fn stars(p: vec2<f32>, time: f32) -> f32 {
    let grid = floor(p / 18.0);
    let star = stone_noise(grid);
    let offset = vec2(stone_noise(grid + 9.0), stone_noise(grid + 31.0));
    let delta = abs(p - grid * 18.0 - floor(3.0 + offset * 12.0));
    let radius = max(delta.x, delta.y);
    if radius == 0.0 && star > 0.39 {
        return select(0.18, 0.75, star > 0.89);
    }
    if min(delta.x, delta.y) == 0.0 && star > 0.94 {
        let reach = 1.5 + 0.85 * sin(time * 1.7 + 151.0 * star);
        return select(0.0, 0.32 / radius, radius <= reach);
    }
    return 0.0;
}

// Broken bell towers hang from the ceiling. Leave the pointed windows open.
fn belfry(p: vec2<f32>, sky: vec3<f32>, ink: vec3<f32>, violet: vec3<f32>) -> vec3<f32> {
    let bay = floor(p.x / 89.0);
    // The missing span frames the eclipse at the entrance.
    if bay == -3.0 || stone_noise(vec2(bay, 51.0)) < 0.19 {
        return sky;
    }
    let shape = stone_noise(vec2(bay, 17.0));
    let x = p.x - bay * 89.0 - floor(29.0 + shape * 30.0);
    let w = floor(8.0 + shape * 7.0);
    let y = p.y - floor(17.0 + stone_noise(vec2(bay, 7.0)) * 55.0);
    let cornice = abs(y) <= 2.0 || abs(y + 21.0) <= 1.0;
    let width = select(w, w + 3.0, cornice);
    let roof = floor(w * (1.0 - (y - 3.0) / (19.0 + shape * 24.0)));
    if shape < 0.35 && y > 3.0 + floor(stone_noise(vec2(floor(x / 4.0), bay)) * 9.0) {
        return sky;
    }
    if abs(x) > select(width, roof, y > 2.0) {
        return sky;
    }
    let arch = abs(abs(x) - floor(w * 0.46));
    if y > -18.0 && y + arch < -5.0 && arch < 3.0 {
        return sky;
    }
    let lit = (x > 0.0 && y > 2.0) || x >= w - 2.0 || y == 2.0;
    return mix(sky, mix(ink, violet, select(0.015, 0.13, lit)), 0.74);
}

fn inverted_crown(pixel: vec2<i32>, size: vec2<f32>) -> vec3<f32> {
    let visible = size.x - 2.0 * style.guard_texels;
    let frame = (vec2<f32>(pixel) + 0.5 - size * 0.5) * (640.0 / visible);
    let travel = dust_travel(size, visible, style.ruins.xyz, view);
    return crown_sky(frame, travel);
}

fn crown_sky(frame: vec2<f32>, travel: vec2<f32>) -> vec3<f32> {
    let time = floor(style.electricity.x * 6.0) / 6.0;
    let sky = floor(frame + travel * 39.0);
    let ink = style.palette[0].linear_rgb;
    let blue = style.palette[32].linear_rgb;
    let violet = style.palette[25].linear_rgb;
    let orchid = style.palette[27].linear_rgb;
    let ice = style.palette[36].linear_rgb;
    let dust = mist(floor(sky / 3.0) / vec2(16.0, 6.0));
    let clouds = mist(sky / vec2(118.0, 54.0) + dust * 0.55);
    let belt = abs(sky.y + 0.32 * sky.x - 18.0 + 74.0 * (clouds - 0.5));
    let light = floor(6.0 * max(0.0, 1.0 - belt / 105.0) * (0.25 + 0.75 * dust)) / 6.0;
    var color = mix(ink, blue, 0.25 + 0.12 * floor(clouds * 4.0));
    color = mix(color, violet, light * 0.64);
    color = mix(color, ice, stars(sky, time) * 0.6);

    // Tilt the orbit. Its back half passes behind the eclipsed disk.
    let p = floor(frame + travel * 23.0 + vec2(211.0, 101.0));
    let r = length(p);
    let halo = max(0.0, 1.0 - abs(r - 39.0) / 24.0);
    color = mix(color, violet, floor(halo * halo * 6.0) * 0.13);
    if r < 39.0 {
        color = mix(ink, blue, 0.16 + 0.09 * floor(dust * 3.0));
        if length(p + vec2(3.0, 2.0)) > 39.5 {
            color = mix(violet, orchid, select(0.18, 0.62, r > 37.6));
        }
    }
    let orbit = vec2(p.x * 0.95 - p.y * 0.31, p.x * 0.31 + p.y * 0.95);
    let ring = length(orbit * vec2(1.0, 4.7));
    if orbit.y > 0.0 || r >= 39.0 {
        if abs(ring - 66.0) < 3.5 || abs(ring - 76.0) < 1.4 {
            color = mix(color, orchid, select(0.12, 0.34, orbit.y >= 0.0));
        }
    }
    let castle = floor(frame + travel * 72.0 + vec2(0.0, 180.0));
    if castle.y < 115.0 {
        color = belfry(castle, color, ink, violet);
    }

    // Stagger the rising drops so they never form a moving horizontal row.
    let rain = floor(frame + travel * 105.0 + vec2(0.0, time * 12.0));
    let cell = floor(rain / 43.0);
    let drop = floor(vec2(stone_noise(cell), stone_noise(cell + 17.0)) * 39.0);
    let d = rain - cell * 43.0 - drop;
    if d.x == 0.0 && d.y >= 0.0 && d.y < 3.0 {
        color = mix(color, ice, 0.07 - d.y * 0.027);
    }
    return color;
}
