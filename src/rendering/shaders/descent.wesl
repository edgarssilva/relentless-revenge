import super::scene::{scene_normals, style};
import super::portal::portal_ramp;
import super::entrance_ruins::{arcade, dither_threshold, stone_noise, mist, keep_wall};
import super::liquid::{lava_basin, wave_pattern};
import super::inverted_crown::crown_sky;

// Tangled hanging vines, with drifting spores at two depths.
fn garden_depths(p: vec2<f32>) -> vec3<f32> {
    let time = style.electricity.x;
    let canopy = mist(p / vec2(32.0, 54.0));
    var color = style.palette[17].linear_rgb * (0.22 + 0.64 * canopy);
    let vine = p.x + floor(3.0 * sin(p.y * 0.085 + floor(p.x / 32.0)));
    if fract(vine / 16.0) < 0.11 && canopy > 0.36 { color *= 0.32; }
    for (var i = 0u; i < 2u; i++) {
        let q = p + floor(vec2(sin(time + f32(i)) * 4.0, time * (4.0 + f32(i) * 3.0)));
        if stone_noise(q + vec2(72.0 * f32(i))) > 0.998 {
            return style.palette[select(19u, 22u, i == 1u)].linear_rgb;
        }
    }
    return color;
}

// Tapered ice columns recede into blue mist behind the tombs.
fn crypt_depths(p: vec2<f32>) -> vec3<f32> {
    let dark = style.palette[38].linear_rgb * 0.44;
    let column = floor(p.x / 19.0);
    let offset = stone_noise(vec2(column, 17.0));
    let y = fract(p.y / 143.0 + offset);
    let x = fract(p.x / 19.0);
    let edge = abs(x - 0.5) + 0.48 * y;
    let haze = mist(p / vec2(95.0, 42.0));
    var color = mix(dark, style.palette[32].linear_rgb, 0.42 * haze);
    if edge < 0.41 && offset > 0.28 {
        color = mix(color, style.palette[33].linear_rgb, select(0.18, 0.48, x > 0.52) * (1.0 - y));
    }
    let snow = p + floor(vec2(2.0, -7.0) * style.electricity.x);
    if stone_noise(snow) > 0.998 { return style.palette[7].linear_rgb; }
    return color;
}

// Repeating lancet windows behind the platforms and in the shaft.
fn cathedral_windows(p: vec2<f32>) -> vec3<f32> {
    let q = fract(p / vec2(52.0, 104.0)) * vec2(52.0, 104.0);
    let x = abs(q.x - 26.0);
    let dark = style.palette[0].linear_rgb;
    if x > 15.0 || q.y < 9.0 + x * 1.4 || q.y > 84.0 || x < 1.5 {
        return dark;
    }
    let panes = vec2(q.x + q.y, q.x - q.y) / 14.0;
    if min(fract(panes.x), fract(panes.y)) < 0.12 { return dark; }
    let tint = select(28u, 24u, stone_noise(floor(panes)) > 0.64);
    return mix(dark, style.palette[tint].linear_rgb, 0.48);
}

// Use a camera-independent layer so the map swap cannot reset the pattern.
// Scroll the distant scenery more slowly than the arches and foreground motes.
fn depths(p: vec2<f32>, region: u32) -> vec3<f32> {
    let time = style.shaft.y;
    let px = p * 2.0 + vec2(0.0, floor(time * 64.0));
    let dark = style.palette[0].linear_rgb;
    var background = dark;
    if region == 1u {
        let wave = wave_pattern(px);
        background = style.palette[38].linear_rgb;
        if wave.x > 0.65 {
            background = mix(background, style.palette[39].linear_rgb, 0.24);
        }
        if wave.x > 0.76 && wave.y > 0.65 {
            background = mix(background, style.palette[40].linear_rgb, select(0.05, 0.16, wave.x > 0.82));
        }
    } else if region == 2u {
        background = lava_basin(px, style.electricity.x);
    } else if region == 6u {
        background = garden_depths(px);
    } else if region == 5u {
        background = crypt_depths(px);
    } else if region == 4u {
        background = cathedral_windows(px);
    } else if region == 3u {
        background = crown_sky(p * 2.0, vec2(0.0, time * 1.4));
    } else {
        let skyline = px + vec2(320.0, 155.0);
        let cloud = mist(skyline / vec2(126.0, 39.0));
        let haze = floor(5.0 * cloud) * 0.11;
        background = mix(dark, style.palette[32].linear_rgb, (0.27 + haze) * (1.0 - keep_wall(skyline)));
    }
    let clear = smoothstep(13.0, 58.0, length(p));
    return mix(dark, background, 0.46 + 0.42 * clear);
}

// Mortar, masonry, bevel and rim. Keep these darker than the rogue.
fn masonry(region: u32) -> vec4<u32> {
    switch region {
        case 1u: { return vec4(38u, 56u, 39u, 40u); }
        case 2u: { return vec4(11u, 12u, 13u, 44u); }
        case 3u: { return vec4(1u, 24u, 25u, 26u); }
        case 6u: { return vec4(17u, 18u, 19u, 21u); }
        case 5u: { return vec4(38u, 32u, 33u, 36u); }
        case 4u: { return vec4(11u, 28u, 62u, 9u); }
        default: { return vec4(1u, 4u, 5u, 6u); }
    }
}

// A broken pressure ring followed by small expanding, then dispersing
// clumps. Anchor it to the spawn point, independent of the animated rig.
fn impact_dust(world: vec3<f32>, scene: vec3<f32>) -> vec3<f32> {
    let point = world - style.ruins.xyz;
    if abs(point.z) > 3.0 || length(point.xy) > 24.0 { return scene; }
    let p = round(point.xy * 2.0);
    let r = length(p);
    let t = (style.dust_frame - 1.0) / 5.0;
    let sector = (atan2(p.y, p.x + 0.001) / 6.2831853 + 0.5) * 18.0;
    let seed = stone_noise(vec2(floor(sector), 6.0));
    let grit = stone_noise(floor(p * 0.5));
    let front = 9.0 + (1.0 - (1.0 - t) * (1.0 - t)) * 30.0;
    let rim = abs(r - front + 2.0 * grit);
    if t < 0.6 && rim < 1.8 - t && seed + grit > 0.45 + t {
        return style.palette[9].linear_rgb;
    }
    let along = (fract(sector) - 0.5) * front * 0.35;
    let radial = r - front * (0.65 + 0.36 * seed);
    let puff = length(vec2(along, radial * 1.4)) + grit * 2.0;
    let radius = (4.0 + seed * 4.0) * (1.0 - 0.74 * t);
    if puff > radius || grit < t * 0.54 { return scene; }
    let ink = select(6u, 8u, radial > 0.0 && t < 0.6);
    return mix(scene, style.palette[ink].linear_rgb, 0.86 - 0.48 * t);
}

// A low-resolution shaft scrolls behind the actual rogue mesh. Both rooms
// use the same coordinates at the cut, independent of the world-space seed.
fn descent(pixel: vec2<i32>, size: vec2<f32>, scene: vec3<f32>, on_deck: bool) -> vec3<f32> {
    // Let the actual underside of the platform mask the outgoing wipe.
    if on_deck && style.shaft.y < 0.0 { return scene; }
    if u32(round(textureLoad(scene_normals, pixel, 0).a * 3.0)) == 1u { return scene; }
    let p = floor((vec2<f32>(pixel) - size * 0.5) * 320.0 / (size.x - 2.0 * style.guard_texels));
    // The lip rises from below on entry. The destination rises the same
    // way on exit, keeping the direction of travel across the hidden cut.
    let column = floor(p.x / 12.0);
    let lip = p.y + floor(stone_noise(vec2(column, 12.0)) * 4.0) * 3.0 - 5.0;
    let distance = select(-lip, lip, style.shaft.y < 0.0);
    // Keep the 4x4 pattern fixed to the virtual pixel grid. Leave room
    // beyond both edges for the full band to clear before the room swap.
    let extent = ceil(size.y * 160.0 / (size.x - 2.0 * style.guard_texels)) + 6.0;
    // Four Bayer cells straddle the join. Outside it, show either backdrop
    // intact, without a dark intermediate layer or a second wipe.
    let width = 16.0;
    let edge = extent - style.shaft.x * (2.0 * extent + width);
    let band = distance - edge;
    if band <= 0.0 { return scene; }
    // Carry the departing floor's motes across the swap. Narrow lanes
    // have independent upward speeds and stay locked to whole pixels.
    let lane_id = floor(p.x / 6.0);
    let drift = stone_noise(vec2(lane_id, 41.0));
    let dy = p.y + floor(style.shaft.y * (112.0 + 186.0 * drift));
    let period = 115.0 + floor(92.0 * drift);
    let offset_y = fract((dy + 171.0 * stone_noise(vec2(lane_id, 88.0))) / period) * period;
    let offset_x = p.x - lane_id * 6.0 - floor(1.0 + drift * 4.0);
    let tint = portal_ramp(style.departure);
    if drift > 0.16 {
        let y = floor(offset_y);
        let speed = floor(2.0 + drift * 10.0);
        if style.departure == 1u && drift > 0.65 {
            let bubble = vec2(offset_x, y - 3.0);
            if abs(length(bubble) - 1.65) < 0.55 {
                return style.palette[select(tint.y, tint.w, bubble.x + bubble.y < -1.0)].linear_rgb;
            }
        } else if style.departure == 3u && abs(offset_x) + abs(y - 4.0) * 0.5 < 1.6 {
            return style.palette[tint.z].linear_rgb;
        } else if offset_x == 0.0 && y < speed {
            var hue = select(tint.y, tint.z, y < 2.0);
            if y == 0.0 && drift > 0.55 { hue = tint.w; }
            return style.palette[hue].linear_rgb;
        }
    }
    if band < width && band / width <= dither_threshold(vec2<i32>(p)) {
        return scene;
    }
    if style.shaft.z > 0.0 {
        return depths(p, style.departure);
    }
    let clock = floor(style.shaft.y * 30.0) / 30.0;
    let region = style.shaft_region;
    let stone = masonry(region);
    let rune = portal_ramp(region);
    let side = sign(p.x);
    let far_y = p.y + floor(clock * 82.0);
    let arch = arcade(vec2(p.x + 33.0, -far_y - 88.0));
    var ink = select(0u, stone.x, arch > 0.0);
    if arch > 0.8 { ink = stone.y; }
    // A slow rear layer shows through the arches and behind the chains.
    let lane = floor(p.x / 7.0);
    let seed = stone_noise(vec2(lane, 9.0));
    let dx = p.x - lane * 7.0 - floor(seed * 6.0);
    if region == 1u {
        // Thin cascades pour from the archways in broken ribbons.
        let fall = fract((p.y + floor(clock * 41.0)) / 54.0 + seed);
        if abs(p.x) > 24.0 && seed > 0.48 && dx >= 0.0 && dx < 3.0 && fall < 0.88 {
            ink = select(38u, 39u, dx == 0.0 && fall < 0.55);
        }
    } else if region == 3u {
        let sky = vec2(p.x, far_y);
        let id = floor(sky / 21.0);
        let point = abs(floor(fract(sky / 21.0) * 21.0) - floor(20.0 * vec2(stone_noise(id), stone_noise(id.yx))));
        if point.x + point.y < 1.0 { ink = rune.z; }
        if min(point.x, point.y) == 0.0 && max(point.x, point.y) < 3.0 && stone_noise(id) > 0.84 { ink = 36u; }
    }
    // Iron links alternate face and edge views in front of the arcade.
    let link = vec2(abs(abs(p.x) - 53.0), fract((p.y + floor(clock * 157.0) + side * 4.0) / 16.0) * 16.0);
    if link.x < 1.0 && link.y < 9.0 { ink = stone.z; }
    let ring = link.x + max(abs(link.y - 12.0) - 2.0, 0.0);
    if ring >= 2.0 && ring < 3.0 { ink = select(stone.y, stone.z, link.y < 10.0); }

    // Broken courses are darker at the back. A three-pixel return catches
    // the light on the inner face of each chipped block.
    for (var layer = 0; layer < 2; layer += 1) {
        let near = layer == 1;
        let y = p.y + floor(clock * select(205.0, 436.0, near)) + side * 33.0;
        let row = floor(y / 13.0);
        let shift = stone_noise(vec2(row, side));
        let x = abs(p.x) - select(74.0, 121.0, near) - floor(shift * 13.0);
        if x < 0.0 { continue; }
        let tile = vec2((x + floor(shift * 22.0)) / 25.0, y / 13.0);
        let uv = floor(fract(tile) * vec2(25.0, 13.0));
        let shade = stone_noise(floor(tile));
        let chip = stone_noise(floor(vec2(x,y) * 0.5));
        let bevel = min(uv.x, 25.0 - uv.x) + min(uv.y, 13.0 - uv.y);
        let corner = min(uv.y, 13.0 - uv.y) + x;
        if corner < 2.0 + floor(shift * 3.0) { continue; }
        ink = select(stone.x, stone.y, near);
        if uv.x < 1.0 || uv.y < 1.0 || bevel < 2.0 + floor(3.0 * shade) {
            ink = 0u;
        } else if x < 3.0 || (uv.y < 2.0 && chip > 0.22) {
            ink = select(stone.y, stone.z, near);
            if x < 1.0 && chip > 0.6 { ink = stone.w; }
        } else if uv.y > 10.0 + floor(2.0 * chip) || chip < 0.075 {
            ink = select(0u, stone.x, near);
        } else if shade < 0.32 {
            ink = select(stone.y, stone.x, near);
        }
        if region == 2u {
            // Break the hotter inner seams into forks and let the outer
            // wall cool to scattered pockets in the mortar.
            let h = y + side * 47.0;
            let vein = x - floor(21.0 + 8.0 * sin(h * 0.073) + 2.0 * sin(h * 0.49));
            let fork = fract((h + 20.0) / 47.0) * 47.0;
            let branch = abs(vein - floor(fork * 0.75) + 2.0 * sin(h * 0.27));
            let seam = min(abs(vein), select(30.0, branch, fork < 22.0));
            if !near && seam < 4.0 {
                ink = select(28u, 29u, seam < 2.5);
                if seam < 1.5 && chip > 0.23 { ink = rune.z; }
                if seam < 0.8 && chip > 0.57 { ink = rune.w; }
            } else if near && uv.y < 1.0 && shift > 0.42 && x < 20.0 {
                ink = select(29u, rune.z, chip > 0.58);
            }
        }
        // Repeat the seal's hollow diamond cut into the inner wall.
        if !near {
            let mount = abs(vec2(x - 9.0, uv.y - 6.0));
            let gem = mount.x + mount.y;
            if row % 4.0 == 0.0 && gem < 6.0 {
                ink = select(stone.x, rune.z, gem >= 2.0 && gem < 5.0);
                if gem == 3.0 { ink = rune.w; }
            }
        }
    }
    let trail = fract((p.y + floor(clock * (240.0 + seed * 340.0))) / 211.0 + stone_noise(vec2(lane, 71.0))) * 211.0;
    if region == 1u {
        let bubble = vec2(dx, floor(trail) - 3.0);
        let size_b = select(1.0, 2.0, seed > 0.58);
        if abs(length(bubble) - size_b) < 0.55 {
            ink = select(rune.y, rune.w, bubble.x + bubble.y < -0.5);
        }
    } else if region == 3u {
        let star = abs(dx) + abs(floor(trail) - 5.0) * 0.5;
        if star < 2.5 { ink = select(rune.z, 37u, star < 1.0); }
    } else if dx == 0.0 && trail < 4.0 + seed * 19.0 {
        ink = select(stone.y, stone.z, seed > 0.6);
        if seed > 0.48 && trail < 6.0 { ink = select(rune.z, rune.w, trail < 2.0); }
    }
    var color = style.palette[ink].linear_rgb;
    if ink == 0u && abs(p.x) < 74.0 {
        color = depths(p, region);
    }
    return color;
}
