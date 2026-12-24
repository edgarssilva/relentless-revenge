import super::entrance_ruins::stone_noise;
import super::scene::{style, view};

// Palette indices from shadow through the hottest pixel.
fn portal_ramp(region: u32) -> vec4<u32> {
    switch region {
        case 1u: { return vec4(38u, 40u, 41u, 42u); }
        case 2u: { return vec4(28u, 29u, 45u, 46u); }
        case 3u: { return vec4(24u, 25u, 26u, 27u); }
        case 6u: { return vec4(17u, 19u, 22u, 47u); }
        case 5u: { return vec4(38u, 33u, 36u, 37u); }
        case 4u: { return vec4(28u, 29u, 31u, 10u); }
        default: { return vec4(4u, 6u, 8u, 10u); }
    }
}

fn portal_tint() -> vec3<f32> {
    return style.palette[portal_ramp(style.shaft_region).z].linear_rgb;
}

// Trace the camera ray down to the inside of a cylindrical brick well.
// The visible courses change with the pitch during the jump.
fn well(p: vec2<f32>, radius: f32, eye: vec3<f32>) -> u32 {
    let dir = normalize(eye.xy);
    let along = dot(p, dir);
    let travel = along + sqrt(max(0.0, radius * radius - dot(p, p) + along * along));
    let z = floor(travel * eye.z / max(length(eye.xy), 0.01));
    if z >= 19.0 { return 0u; }
    let wall = p - dir * travel;
    let row = floor(z / 6.0);
    let block = atan2(wall.y, wall.x + 0.001) * 2.54648 + 0.5 * row;
    let noise = stone_noise(vec2(floor(block), row));
    if z % 6.0 < 1.0 || fract(block) < 0.11 { return 0u; }
    if z > 11.0 { return select(1u, 4u, noise > 0.82); }
    if z > 5.0 { return select(1u, 4u, noise > 0.36); }
    return select(4u, 5u, noise > 0.40);
}

// An uneven split in the original floor with a short branch and a pale lip.
// Keep the damage fixed in world space while the current moves above it.
fn fracture(a: f32, r: f32, base: vec3<f32>, opening: f32) -> vec3<f32> {
    let sector = a * 11.0;
    let seed = stone_noise(vec2(floor(sector), f32(style.entrance_floor)));
    let reach = 38.0 + floor(seed * (9.0 + 10.0 * opening));
    if r > reach { return base; }
    let x = (fract(sector) - 0.32 - 0.36 * seed) * r * 0.5712;
    let kink = round(1.7 * sin(r * 0.54 + seed * 23.0) + 1.5 * sin(r * 0.29));
    let split = x + kink;
    let branch = abs(x - (r - 38.0) * 0.8 - kink * 0.5);
    let width = select(0.7, 1.15, r < 39.0);
    if abs(split) < width || (r >= 37.0 && r < 46.0 && branch < 0.65) {
        return base * (0.73 - 0.20 * opening);
    }
    if split >= width && split < width + 1.0 { return base * (1.09 + 0.12 * opening); }
    return base;
}

// Carve the closed seal into the actual paving. Mortar, moss, pooled
// water and local light still show through the dormant stones.
fn closed_seal(p: vec2<f32>, r: f32, a: f32, base: vec3<f32>, opening: f32) -> vec3<f32> {
    if r > 36.0 { return base; }
    let segment = a * 12.0;
    let x = abs(fract(segment) - 0.5) * 16.0;
    let gem = x + abs(r - 30.0);
    let bevel = min(abs(r - 25.0), abs(r - 35.0));
    let emblem = abs(abs(p.x) + abs(p.y) - 9.0);
    var value = 0.95;
    if r > 25.0 {
        value = 0.85 + stone_noise(vec2(floor(segment), 2.0)) * 0.22;
        if x > 7.3 || gem < 3.2 { value = 0.64; }
        if gem < 1.8 { value = 1.24; }
    } else {
        if min(abs(p.x), abs(p.y)) < 0.6 && r > 10.0 { value = 0.72; }
        if emblem < 2.0 { value = 0.64; }
        if emblem < 0.6 { value = 1.22; }
    }
    if bevel < 1.8 { value = 1.14; }
    if bevel < 0.9 { value = 0.59; }
    if opening > 0.0 && gem < 2.5 && floor(segment) < opening * 24.0 {
        return style.palette[portal_ramp(style.shaft_region).w].linear_rgb;
    }
    return base * value;
}

// Small patches of the next biome collect in the existing paving.
// Keep the pattern anchored to the ground as the camera orbits.
fn weathered_paving(p: vec2<f32>, r: f32, base: vec3<f32>, opening: f32) -> vec3<f32> {
    let pocket = floor(p / vec2(17.0, 11.0));
    let grain = stone_noise(floor(p / 3.0));
    let reach = 51.0 + 34.0 * stone_noise(pocket) + 7.0 * grain;
    if r > reach { return base; }
    let strength = (0.50 + 0.50 * opening) * select(1.0, 0.55, r > reach - 9.0);
    let local = p - pocket * vec2(17.0, 11.0);
    let seed = stone_noise(pocket + vec2(13.0, 3.0));
    let region = style.shaft_region;
    var rock = base;
    if region == 1u {
        // Shallow wet patches with interrupted horizontal glints.
        rock = base * vec3(0.44, 0.88, 0.94) + style.palette[39].linear_rgb * 0.25;
        if local.y == floor(seed * 10.0) && grain > 0.63 {
            rock = mix(rock, style.palette[41].linear_rgb, 0.52);
        }
    } else if region == 2u {
        // Charred patches split along broken, ember-red hairlines.
        rock = base * vec3(0.68, 0.36, 0.43) + style.palette[28].linear_rgb * 0.32;
        let slope = fract(seed * 19.0) * 1.8 - 0.9;
        let split = local.x - floor(7.0 + slope * (local.y - 5.0) + 2.0 * sin(p.y * 0.42 + seed * 9.0) + grain * 2.0);
        if abs(split) <= 1.0 && seed > 0.52 {
            rock = style.palette[select(29u, 45u, split == 0.0 && grain > 0.46)].linear_rgb;
        }
    } else if region == 6u {
        rock = mix(base, style.palette[18].linear_rgb, 0.72);
        if grain > 0.76 { rock = style.palette[20].linear_rgb; }
    } else if region == 5u {
        rock = mix(base, style.palette[33].linear_rgb, 0.62);
        if abs(local.x - local.y * 1.5) < 1.0 && grain > 0.55 {
            rock = style.palette[36].linear_rgb;
        }
    } else if region == 4u {
        rock = mix(base, style.palette[12].linear_rgb, 0.55);
        if abs(local.x - 8.0 + 3.0 * sin(p.y * 0.3)) < 1.0 && grain > 0.32 {
            rock = style.palette[28].linear_rgb;
        }
    } else if region == 3u {
        // Violet mineral flecks, with a handful of four-point stars.
        rock = base * vec3(0.63, 0.38, 0.86) + style.palette[25].linear_rgb * 0.45;
        let star = abs(local - floor(vec2(3.0 + seed * 10.0, 3.0 + fract(seed * 7.0) * 5.0)));
        if seed > 0.68 && star.x + star.y <= 1.0 {
            rock = style.palette[select(27u, 37u, star.x + star.y == 0.0)].linear_rgb;
        }
    }
    return mix(base, rock, strength);
}

// Draw the open mouth in the plane of the surrounding stones, even when
// the central deck has dropped. Anything above the floor occludes it.
fn portal_surface(world: vec3<f32>, base: vec3<f32>, light: ptr<function, vec3<f32>>) -> vec3<f32> {
    let v = view.world_from_view[2].xyz;
    let delta = world - style.exit_light.xyz;
    let local = (delta.xy - v.xy * delta.z / max(v.z, 0.1)) / style.portal.w;
    let crossing = style.shaft_region != style.abyss;
    if any(abs(local) > vec2(select(1.64, 2.56, crossing))) || delta.z > 3.0 { return base; }
    let p = round(local * 36.0);
    let r = length(p);
    let t = style.portal.x;
    let charge = style.portal.z;
    let c = portal_ramp(style.shaft_region);
    let keep = style.shaft_region == 0u;
    let opening = floor(style.exit_light.w * 12.0) / 12.0;
    // Cast the extra light across the rim and outward onto the cracked
    // floor. Preserve the dark center and the quieter slate inlays.
    let halo = max(0.0, 1.0 - abs(r - 26.0) / 23.0);
    let spill = max(0.0, 1.0 - abs(r - 33.0) / 25.0);
    let power = select(0.075, 0.012, keep) + charge * 0.10;
    *light += opening * portal_tint() * (halo * halo * power + select(0.10 * spill * spill, 0.0, keep));
    if delta.z > 0.08 { return base; }
    var floor_color = base;
    if crossing && abs(delta.z) < 0.08 && r > 35.0 && r < 92.0 {
        floor_color = weathered_paving(p, r, base, opening);
    }
    if r > 58.0 { return floor_color; }

    let a = atan2(p.y, p.x + 0.001) / 6.2831853 + 0.5;
    let phase = a + t * 0.25;
    let depth = f32((style.entrance_floor - 1u) % 5u);
    let sparks = fract(phase * 2.0 + r * 0.066);
    var ink = 0u;
    // The full charge ring breaks into twelve strokes and contracts
    // under the braced player. The rim stays dark during the plunge.
    if style.channel > 0.0 {
        let pull = floor(style.channel * 12.0) / 12.0;
        let ring = 37.0 - 34.0 * pull;
        let spoke = abs(fract(a * 12.0 + pull * 0.5) - 0.5);
        let d = r - ring;
        if abs(d) <= 1.0 && spoke < 0.50 - 0.24 * pull {
            return style.palette[c.w].linear_rgb;
        }
        if d > 1.0 && d < 1.0 + 10.0 * pull && spoke < 0.065 && r < 36.0 {
            return style.palette[c.z].linear_rgb;
        }
    } else if charge > 0.0 && r >= 36.0 && r < 38.0 && a < charge { return style.palette[c.w].linear_rgb; }
    if style.portal.y < 1.5 && r > 27.0 {
        floor_color = fracture(a, r, floor_color, opening);
    }
    if opening < 1.0 {
        // The twelve inlays light up before the lid retracts in sectors.
        let aperture = 45.0 * smoothstep(0.25, 1.0, opening);
        let edge = aperture - 3.0 * abs(fract(a * 12.0) - 0.5);
        if r >= edge { return closed_seal(p, r, a, floor_color, opening); }
        if r > edge - 1.5 && r < 25.0 { return style.palette[c.z].linear_rgb; }
    }
    if r > 48.0 { return floor_color; }
    // Give each realm a different silhouette beyond the rim.
    if r > 37.0 {
        if style.shaft_region == 1u {
            let wave = fract(t * 0.5 - (r - 38.0) / 10.0);
            if wave < 0.13 && sin(a * 31.416 + r * 0.4) > 0.25 { return style.palette[c.z].linear_rgb; }
        } else if style.shaft_region == 2u {
            let fissure = abs(fract(a * 11.0 + floor(r * 0.5) * 0.043 + 0.07 * sin(r)) - 0.5);
            if fissure < 0.065 && r < 43.0 + 4.0 * sin(a * 43.98 + t * 3.14) { return style.palette[c.z].linear_rgb; }
        } else if style.shaft_region == 3u {
            let orbit = abs(fract(phase * 6.0) - 0.5) * 44.0;
            let radial = abs(r - 42.0);
            if min(orbit, radial) < 0.75 && max(orbit, radial) < 3.0 { return style.palette[37].linear_rgb; }
        }
        if r > 40.0 { return floor_color; }
    }
    if style.portal.y < 1.5 {
        let seal = style.portal.y < 0.5;
        let segment = a * 12.0;
        let block = stone_noise(vec2(floor(segment), depth));
        let chip = stone_noise(floor(p / 2.0));
        let gap = abs(fract(segment) - 0.5) * 16.0;
        let radius = select(28.0, 25.0, seal);
        let notch = select(0.0, 1.0, chip < 0.16 || gap > 6.7);
        let lip = r - radius + notch + floor(block * 3.0) - 1.0;
        let width = select(5.0, 10.0, seal) + floor(block * 2.0);
        if lip > width { return floor_color; }
        if lip >= 0.0 {
            // Bevel the worn stones, leaving the original paving visible beyond them.
            if lip > width - 1.0 || gap > 7.4 || lip < 1.0 { return base * 0.48; }
            var stone = mix(base, style.palette[select(5u, 6u, block > 0.45)].linear_rgb, 0.76);
            if lip < 2.7 && chip > 0.12 { stone = style.palette[select(7u, 8u, p.x > p.y)].linear_rgb; }
            if lip > width - 2.0 || gap > 6.2 { stone = style.palette[4].linear_rgb; }
            if seal {
                let gem = gap + abs(r - 30.0);
                if gem < 3.35 { stone = style.palette[1].linear_rgb; }
                if gem < 2.4 && gem > 0.45 {
                    let awake = floor(segment) < charge * 12.0 || fract(phase * 2.0) < 0.13;
                    stone = style.palette[select(select(c.y, c.z, keep), c.w, awake)].linear_rgb;
                }
            }
            return stone;
        }

        ink = well(p, radius, v);
        if seal {
            if lip >= -1.5 { ink = select(c.y, c.z, !keep || charge > 0.0); }
            if lip > -4.0 && sparks < 0.14 { ink = c.z; }
            if lip > -2.0 && sparks < 0.08 { ink = c.w; }
        } else {
            // Taper the currents as they descend into the unlit center.
            let curl = fract(phase * 3.0 + r * 0.055 + 0.03 * sin(a * 31.416));
            let band = (0.27 + 0.06 * sin(a * 31.416 + r)) * (r / radius) + charge * 0.16;
            if curl < band && r > 10.0 { ink = c.y; }
            if curl < band * 0.55 && r > 14.0 { ink = c.z; }
            if curl < band * 0.22 && r > 21.0 { ink = c.w; }
        }
    } else {
        // C. Four separated arrowheads fold into a square pit.
        let q = abs(p);
        let d = max(q.x, q.y) * 1.4142;
        let cut = abs(q.x - q.y);
        let beat = floor(2.0 * sin(t * 3.14159));
        if d > 29.0 {
            let outer = d - beat;
            if cut < 1.5 || outer > 39.0 || outer < 32.0 { return base; }
            ink = select(c.x, c.z, outer >= 34.0 && outer < 37.0);
            if min(q.x, q.y) < 2.0 { ink = c.w; }
        } else {
            let step = fract(d / 11.0 + t);
            if step < 0.24 && d > 4.0 { ink = c.x; }
            if step < 0.11 && d > 6.0 { ink = c.z; }
            if d >= 23.0 { ink = c.z; }
            if d >= 25.0 { ink = c.w; }
            if d >= 28.0 { ink = 1u; }
        }
    }
    // A rotating set of tiny points reveals the depth of the opening.
    if r < 16.0 && r > 4.0 && fract(a * (4.0 + depth) - t * 0.5) < 0.055 && sparks < 0.18 { ink = c.w; }
    return style.palette[ink].linear_rgb;
}
