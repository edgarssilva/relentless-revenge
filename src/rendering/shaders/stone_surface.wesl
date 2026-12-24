import super::toon_ramp::ramp;
import bevy_pbr::render::mesh_view_bindings::{globals, lights};

// Height above the mortar in world units. This only changes fragment shading.
const BRICK_RELIEF: f32 = 0.46;
// Higher thresholds leave longer gaps between bevels.
const RELIEF_THRESHOLD: f32 = 0.62;

fn hash01(key: u32) -> f32 {
    var hash = key;
    hash = (hash ^ (hash >> 16u)) * 0x7feb352du;
    hash = (hash ^ (hash >> 15u)) * 0x846ca68bu;
    hash = hash ^ (hash >> 16u);
    return f32(hash & 0x00ffffffu) / 16777216.0;
}

fn noise_key(cell: vec2<i32>, seed: u32) -> u32 {
    let x = bitcast<u32>(cell.x) * 0x85ebca6bu;
    let y = bitcast<u32>(cell.y) * 0x9e3779b9u;
    return x ^ y ^ seed;
}

fn value_noise(coord: vec2<f32>, seed: u32) -> f32 {
    let cell = vec2<i32>(floor(coord));
    let local = smoothstep(vec2(0.0), vec2(1.0), fract(coord));
    let bottom = mix(
        hash01(noise_key(cell, seed)),
        hash01(noise_key(cell + vec2(1, 0), seed)),
        local.x,
    );
    let top = mix(
        hash01(noise_key(cell + vec2(0, 1), seed)),
        hash01(noise_key(cell + vec2(1, 1), seed)),
        local.x,
    );
    return mix(bottom, top, local.y);
}

fn ramp_color(band: u32) -> vec4<f32> {
    return array(ramp.shadow, ramp.midtone, ramp.highlight)[band];
}

fn stone_surface(world_xy: vec2<f32>, band: u32, seed: u32) -> vec4<f32> {
    if band == 0u && ramp.kiln.w == 0.0 && ramp.stone.x != 3u {
        return ramp.shadow;
    }

    // Mask order matches the map's -X, +X, -Y, +Y neighbors.
    let size = bitcast<f32>(ramp.stone.w);
    let pos = fract(world_xy / size + 0.5) * size;
    let sides = vec4(pos.x, size - pos.x, pos.y, size - pos.y);
    let enabled = (vec4(ramp.stone.z) & vec4(1u, 2u, 4u, 8u)) != vec4(0u);
    let distances = select(vec4(size), sides, enabled);
    let dx = min(distances.x, distances.y);
    let dy = min(distances.z, distances.w);
    let depth = min(dx, dy);

    return masonry(world_xy, world_xy, depth, band, seed, vec3(0.0, 0.0, 1.0));
}

// Unfold the top over each ledge so damp patches and grit wrap around the corner.
// Local height keeps the courses attached when a shockwave lifts a ground patch.
fn stone_side(world: vec2<f32>, z: f32, normal: vec3<f32>, band: u32) -> vec4<f32> {
    let drop = ramp.wall.w - z;
    let unfolded = world + normal.xy * drop;
    // Shorter wall courses keep more than one row visible at gameplay scale.
    let plane = world + normal.xy * (drop * 1.35);
    let course = select(plane, plane.yx, abs(normal.x) > 0.5);
    return masonry(course, unfolded, drop, band, ramp.stone.y, normal);
}

// Evaluate the height and analytic slope of the same worn brick in one pass.
// A smoothstep profile flattens at both the mortar bed and the top of the stone.
fn brick_relief(
    xy: vec2<f32>, extent: vec2<f32>, edge: vec2<f32>, chip_distance: f32,
    grit: f32, wear: f32, normal: vec3<f32>,
) -> vec2<f32> {
    let joint = min(edge.x, edge.y);
    let distance = min(joint, chip_distance);
    let bevel = 0.72 + 0.36 * grit;
    let t = clamp((distance - 0.09) / bevel, 0.0, 1.0);
    let height = t * t * (3.0 - 2.0 * t);
    let slope = BRICK_RELIEF * (1.15 - 0.42 * wear) * 6.0 * t * (1.0 - t) / bevel;

    // Point outwards from the closest edge, including the diagonal chip.
    let axis = select(vec2(1.0, 0.0), vec2(0.0, 1.0), edge.y < edge.x);
    let outward = sign(xy - extent * 0.5) * select(axis, normalize(vec2(1.0, 1.3)), chip_distance < joint);
    var tangent = vec3(outward, 0.0);
    if normal.z < 0.9 {
        // Wall courses run horizontally. Their second coordinate follows the
        // signed drop from the deck, compressed by the wall course scale.
        tangent = vec3(abs(normal.yx) * outward.x, -(normal.x + normal.y) * 1.35 * outward.y);
    }
    var change = 0.0;
    if lights.n_directional_lights > 0u {
        let light = lights.directional_lights[0].direction_to_light;
        let bumped = normalize(normal + tangent * slope);
        change = dot(bumped - normal, light);
    }
    return vec2(height, change);
}

fn masonry(
    coord: vec2<f32>, weather: vec2<f32>, depth: f32, band: u32, seed: u32, normal: vec3<f32>,
) -> vec4<f32> {
    let wall = normal.z < 0.9;
    // Stagger the courses and split each pair at a different point.
    let grit = value_noise(weather / 1.15, seed ^ 71u);
    let erosion = value_noise(weather / 7.5, seed ^ 29u);
    let p = coord + vec2(grit - 0.5, erosion - 0.5) * 1.05;
    let row = p.y / 5.2;
    let course = i32(floor(row));
    let span = p.x / 18.0 + 0.25 * f32(course & 1) + hash01(seed ^ bitcast<u32>(course)) * 0.17;
    let pair = i32(floor(span));
    let split = 0.34 + 0.32 * hash01(noise_key(vec2(pair, course), seed));
    let right = fract(span) >= split;
    let key = noise_key(vec2(pair * 2 + i32(right), course), seed ^ 13u);
    let width = select(split, 1.0 - split, right) * 18.0;
    let xy = vec2((fract(span) - select(0.0, split, right)) * 18.0, fract(row) * 5.2);
    let extent = vec2(width, 5.2);
    let edge = min(xy, extent - xy);
    let joint = min(edge.x, edge.y);
    let wear = hash01(key);
    // A broad heat field crosses tile boundaries and wraps down the walls.
    // Vary the threshold by brick so the advancing front follows the masonry.
    var basalt = false;
    if ramp.kiln.w > 0.0 {
        let pocket = value_noise(weather / (bitcast<f32>(ramp.stone.w) * 2.2), seed ^ 157u);
        let heat = pocket * 0.72 + erosion * 0.18 + wear * 0.10;
        basalt = heat >= 1.0 - ramp.kiln.w;
        if !wall && band == 0u {
            return select(ramp.shadow, vec4(ramp.wall.rgb, 1.0), basalt);
        }
        if basalt {
            let lava = fissure(weather, heat, erosion, seed, wall);
            if lava.a > 0.0 {
                return lava;
            }
        }
    }

    var recess = select(ramp.shadow, vec4(ramp.wall.rgb, 1.0), wall || basalt);
    var shade = select(ramp_color(max(band, 1u) - 1u), recess, band == 0u || basalt);
    var face = ramp_color(band);
    var violet = false;

    // Change the underlying stone, preserving chipped corners, bevels and fractures.
    if ramp.stone.x == 3u {
        let field = value_noise(weather / 16.0, seed ^ 331u);
        let rift = field * 0.65 + erosion * 0.23 + wear * 0.12;
        violet = rift >= 1.0 - ramp.patina.w;
        let dark = vec4(ramp.wall.rgb, 1.0);
        if !wall && band == 0u {
            return select(ramp.shadow, dark, violet);
        }
        if violet {
            recess = vec4(dark.rgb * 0.48, 1.0);
            shade = select(dark, recess, wall || band < 2u);
            face = select(dark, vec4(ramp.patina.rgb, 1.0), !wall && band == 2u);
            if rift > 0.54 {
                let sky = star_rift(weather, field, erosion, seed, wall);
                if sky.a > 0.0 {
                    return sky;
                }
            }
        }
    } else if ramp.stone.x == 4u {
        // A broad wine stain spreads across courses and folds over ledges.
        let age = ramp.patina.w;
        let field = value_noise(weather / 19.0, seed ^ 331u);
        let stain = field * 0.68 + erosion * 0.22 + wear * 0.10;
        let dark = vec4(ramp.wall.rgb, 1.0);
        let wine = vec4(ramp.patina.rgb, 1.0);
        if stain > 0.65 - 0.34 * age {
            recess = vec4(dark.rgb * 0.45, 1.0);
            shade = select(recess, dark, !wall && band == 2u);
            face = select(dark, wine, !wall && band == 2u && stain > 0.74 - 0.22 * age);
            if wall {
                face = recess;
            }
        } else if age >= 0.5 && !wall && band == 2u {
            // Cool panes on the marble left between the stains.
            let pane = floor(vec2(weather.x + weather.y, weather.x - weather.y) / 14.0);
            if hash01(noise_key(vec2<i32>(pane), seed ^ 701u)) > 0.74 {
                face = mix(face, ramp.baked, 0.30);
            }
        }

        // Trace a winding contour across brick faces, independent of the mortar.
        let reach = smoothstep(0.61 - 0.21 * age, 0.82 - 0.18 * age, stain);
        if reach > 0.0 {
            let flow = value_noise(weather / 11.0, seed ^ 509u);
            let vein = abs(flow - 0.5 + (erosion - 0.5) * 0.26 + (grit - 0.5) * 0.065);
            let width = reach * (0.025 + 0.035 * age);
            if vein < width + 0.026 * reach {
                if wall || vein >= width { return recess; }
                let phase = fract(globals.time * 0.9);
                let beat = 1.0 - smoothstep(0.0, 0.11, min(abs(phase - 0.18), abs(phase - 0.41)));
                let pulse = select(0.0, beat, age >= 0.75);
                return select(dark, ramp.accent, vein < width * (0.28 + 0.38 * pulse));
            }
        }
        if wall { return face; }
    } else if ramp.stone.x == 6u {
        // Moss spreads across whole courses, broken by raised woody roots.
        let growth = value_noise(weather / 18.0, seed ^ 815u) * 0.65
            + erosion * 0.24 + grit * 0.11 + 0.31 * ramp.patina.w;
        let dark = vec4(ramp.wall.rgb, 1.0);
        if growth > 0.49 {
            recess = dark;
            shade = dark;
            face = vec4(ramp.patina.rgb, 1.0);
            let root = abs(value_noise(weather / 13.0, seed ^ 711u) - 0.5
                + 0.24 * (erosion - 0.5) + 0.04 * (grit - 0.5));
            let width = min(0.055, (growth - 0.49) * 0.22);
            if root < width { return select(ramp.baked, ramp.shadow, root > width * 0.64); }
            if wall { return select(dark, face, wear > 0.62); }
            if growth > 0.60 && grit > 0.62 && joint > 0.42 {
                return select(face, ramp.accent, grit > 0.78);
            }
            if joint < 0.32 { return dark; }
        }
    } else if ramp.stone.x == 5u {
        // A single ice sheet spans several courses, with brick relief visible below.
        let age = ramp.patina.w;
        let cell = stone_pixel(weather);
        let field = value_noise(weather / 21.0, seed ^ 257u);
        let ice = field * 0.72 + erosion * 0.22 + grit * 0.06 - (0.62 - 0.47 * age);
        if ice > 0.0 {
            recess = vec4(ramp.wall.rgb, 1.0);
            shade = vec4(ramp.patina.rgb, 1.0);
            if wall { return select(recess, shade, band > 0u && wear > 0.56); }
            let facet = value_noise(floor(cell / vec2(5.0, 3.0)) / 4.0, seed ^ 467u);
            face = mix(shade, face, 0.14 + 0.38 * wear);
            if ice < 0.032 && facet > 0.46 { return ramp.stone_rim; }
            if age >= 0.25 && frozen_remains(cell, seed) {
                return mix(shade, ramp.accent, 0.19 + 0.15 * facet);
            }
            // Broken, angled reflections sweep over the bones and masonry together.
            let ray = fract((cell.x + 1.7 * cell.y + floor(globals.time * 5.0)) / 137.0);
            if ray < 0.017 && facet > 0.67 { return ramp.accent; }
            if ray < 0.15 && facet > 0.47 { face = mix(face, ramp.accent, 0.13); }
            if joint < 0.32 { return recess; }
        }
    } else if !basalt {
        // Damp joints grow moss first. Wet brick faces catch a narrow teal glint.
        let damp = value_noise(weather / 13.0, seed ^ 53u);
        let moisture = damp + 0.52 * grit - 0.24 * joint;
        let wet = ramp.moss_threshold > 0.0;
        if wet && joint < 1.1 && moisture > ramp.moss_threshold + select(0.0, depth * 0.032, wall) {
            return ramp.accent;
        }
        let stain = erosion * 0.56 + damp * 0.44 + (grit - 0.5) * 0.16;
        if ramp.patina.w > 0.0 && stain > 1.0 - ramp.patina.w {
            if wet && (joint > 0.55 || grit < 0.61) {
                return shade;
            }
            if joint < select(0.52, 0.25, wall) {
                return vec4(ramp.patina.rgb, 1.0);
            }
        }
    }

    // A diagonal chip exposes the recess beneath a damaged corner.
    let chip = edge.x + edge.y * 1.3;
    let damage = wear + erosion * 0.78 + grit * 0.31;
    let chip_distance = (chip - 2.8 * (damage - 0.81)) / length(vec2(1.0, 1.3));
    if chip_distance < 0.0 || (joint < 0.25 && damage > 1.28) {
        return recess;
    }
    // Short fractures taper out. A few continue through the entire block.
    if wear > 0.62 {
        let t = select(xy.y, extent.y - xy.y, hash01(key ^ 17u) > 0.5);
        let turn = 1.3 + hash01(key ^ 31u);
        let direction = select(-1.0, 1.0, hash01(key ^ 59u) > 0.5);
        let bend = (abs(t - turn) - 0.85) * 0.69 * direction + grit - 0.5;
        let crack = width * (0.29 + 0.42 * hash01(key ^ 41u)) + bend;
        if wear > 0.86 && abs(xy.x - crack) < 0.32 {
            return recess;
        }
        if t < 3.7 && abs(xy.x - crack) < 0.42 - 0.06 * t {
            return shade;
        }
    }

    // Keep the gaps in the original mortar. The weather field crosses both
    // sides of a joint, pairing a short lit lip with its recessed neighbour.
    if min(joint, chip_distance) < 1.2 && damage > 0.77 {
        let exposed = value_noise(weather / 2.6, seed ^ 631u) + 0.16 * (grit - 0.5);
        if exposed > RELIEF_THRESHOLD {
            let relief = brick_relief(xy, extent, edge, chip_distance, grit, wear, normal);
            if relief.x < 0.045 || relief.y < -0.46 {
                return recess;
            }
            if relief.y < -0.075 {
                return shade;
            }
            if relief.y > 0.085 && band == 2u {
                return select(ramp.stone_rim, ramp.midtone, basalt);
            }
        }
    }
    let facing = select(xy.x > width * 0.5, xy.y < 2.6, edge.y < edge.x);
    if (!wall && depth < 0.35 + grit * 0.4) || damage > 1.56 || (joint < 0.18 && damage > 0.85) {
        return shade;
    }
    if joint < 0.35 + 0.45 * grit && damage > 0.77 {
        if !facing {
            return shade;
        }
        if !wall && band == 2u && grit > 0.71 && wear < 0.65 {
            return select(ramp.stone_rim, ramp.midtone, basalt);
        }
    }
    if basalt {
        if wall {
            return select(recess, ramp.shadow, band > 0u && erosion > 0.42);
        }
        let ash = wear * 0.48 + grit * 0.20 + erosion * 0.32;
        return select(ramp.shadow, ramp.midtone, band == 2u && ash < 0.48);
    }
    if violet {
        return select(face, recess, wall && wear + erosion < 0.74);
    }
    if wall {
        let light = select(0.54, 0.32, band > 0u);
        let tone = erosion * 0.35 + grit * 0.23 + wear * 0.58;
        return select(ramp.shadow, ramp.midtone, tone > light + depth * 0.022);
    }
    return face;
}

// Scatter little skeletons on the same pixel grid as the ice. Rotate
// each burial independently, keeping the entire figure inside its cell.
fn frozen_remains(pixel: vec2<f32>, seed: u32) -> bool {
    let plot = floor(pixel / 60.0);
    let key = noise_key(vec2<i32>(plot), seed ^ 127u);
    if hash01(key) < 0.87 { return false; }
    let local = pixel - plot * 60.0 - vec2(30.0);
    let angle = hash01(key ^ 37u) * 6.283185;
    let axis = vec2(cos(angle), sin(angle));
    let y = round(dot(local, axis));
    let x = abs(round(dot(local, vec2(-axis.y, axis.x))));
    if y < -9.0 {
        let skull = x * x + (y + 15.0) * (y + 15.0) <= 23.0;
        let socket = abs(x - 2.0) <= 0.5 && abs(y + 15.0) <= 1.0;
        return (skull && !socket) || (y >= -12.0 && x <= 2.0);
    }
    if y <= 5.0 {
        let ribs = y < 1.0 && x <= 5.0 && (i32(y + 9.0 + floor(x * 0.4)) % 3 == 0);
        let arm = y < 4.0 && x == round(8.0 - abs(y + 3.0) * 0.35);
        return x == 0.0 || ribs || arm || (y >= 3.0 && x <= 3.0);
    }
    return y <= 19.0 && x == round(2.0 + 0.24 * (y - 5.0));
}

// Keep surface effects on the same pixel grid.
fn stone_pixel(weather: vec2<f32>) -> vec2<f32> {
    return floor(vec2(weather.x + weather.y, weather.x - weather.y) / vec2(0.424264, 0.734847));
}

// A window through the paving. Only the sky and suspended chips move.
fn star_rift(weather: vec2<f32>, field: f32, erosion: f32, seed: u32, wall: bool) -> vec4<f32> {
    let cell = stone_pixel(weather);
    let chip = value_noise(floor(cell / vec2(4.0, 2.0)) / 2.6, seed ^ 619u);
    let shore = field * 0.60 + erosion * 0.25 + chip * 0.15;
    let depth = shore - (0.795 - 0.12 * ramp.patina.w);
    if depth < -0.035 {
        return vec4(0.0);
    }
    let ink = vec4(ramp.wall.rgb * 0.23, 1.0);
    let stone = vec4(ramp.patina.rgb, 1.0);
    if depth < 0.0 {
        if depth < -0.023 || chip < 0.28 {
            return ink;
        }
        if depth > -0.009 && chip > 0.57 && !wall {
            return ramp.accent;
        }
        return select(ramp.stone_rim, stone, wall);
    }

    let tick = floor(globals.time * 6.0) / 6.0;
    let drift = cell + floor(vec2(tick * 1.5, tick * 0.65));
    let curl = value_noise(drift / 21.0, seed ^ 449u);
    let nebula = vec2(drift.x, drift.y + floor(drift.x * 0.29 + curl * 13.0));
    let cloud = value_noise(nebula / vec2(18.0, 5.0), seed ^ 277u);
    let blue = vec4(ramp.accent.rgb * 0.21, 1.0);
    var sky = select(ink, blue, cloud > 0.48);
    if cloud > 0.77 {
        sky = stone;
    }
    if wall {
        return select(ink, blue, cloud > 0.67);
    }
    // A few cut stones bob independently, with a bright lip and a dark underside.
    let block = vec2<i32>(floor(cell / 19.0));
    let phase = hash01(noise_key(block, seed ^ 481u));
    let local = cell - vec2<f32>(block) * 19.0 - vec2(9.0, 9.0 + floor(1.6 * sin(tick + phase * 39.0)));
    if phase > 0.67 && depth > 0.019 {
        let span = abs(local.x) + 1.8 * abs(local.y);
        if span <= 4.0 {
            return select(stone, ramp.stone_rim, local.y < 0.0);
        }
        if abs(local.x) + 1.8 * abs(local.y - 2.0) <= 4.0 {
            return ink;
        }
    }

    let grid = vec2<i32>(floor(drift / 9.0));
    let key = noise_key(grid, seed ^ 869u);
    let star = hash01(key);
    let offset = floor(vec2(hash01(key ^ 73u), hash01(key ^ 123u)) * 5.0) + 2.0;
    let delta = abs(drift - vec2<f32>(grid) * 9.0 - offset);
    let radius = max(delta.x, delta.y);
    if radius == 0.0 {
        return select(ramp.accent, vec4(ramp.accent.rgb * 2.3, 1.0), star > 0.60);
    }
    if star > 0.60 && min(delta.x, delta.y) == 0.0 {
        let reach = 1.8 + 0.7 * sin(tick * 1.8 + star * 51.0);
        if radius <= min(2.0, reach + delta.y * 0.32) {
            return select(ramp.stone_rim, ramp.accent, radius == 1.0);
        }
    }
    return sky;
}

fn fissure(weather: vec2<f32>, heat: f32, erosion: f32, seed: u32, wall: bool) -> vec4<f32> {
    // Snap to the isometric pixel lattice in world space, including during camera pans.
    let cell = stone_pixel(weather);
    let p = (cell + 0.5) * vec2(0.212132, 0.367424);
    let point = vec2(p.x + p.y, p.x - p.y);
    let fracture = value_noise(point / 9.0, seed ^ 197u);
    let flake = value_noise(floor(cell / vec2(3.0, 2.0)) / 2.4, seed ^ 19u);
    let fault = fracture - 0.5 + (flake - 0.5) * 0.18 + (erosion - 0.5) * 0.22;
    let hot = smoothstep(0.48, 0.85, heat + 0.12 * ramp.kiln.w);
    let width = hot * (0.035 + 0.051 * ramp.kiln.w) * (0.74 + flake * 0.54);
    let lip = abs(fault) - width;
    let crust = vec4(ramp.wall.rgb, 1.0);
    if hot < 0.13 || lip > 0.097 {
        return vec4(0.0);
    }
    let ember = vec4(ramp.kiln.rgb, 1.0);
    if lip >= 0.0 {
        if lip < 0.030 {
            return crust;
        }
        if hot > 0.42 && flake > 0.30 && lip < 0.048 + 0.046 * flake {
            return ramp.baked;
        }
        return vec4(0.0);
    }

    // A one-pixel step under the upper bank recesses the liquid below the blocks.
    let ledge = value_noise((point + vec2(-0.49, 0.49)) / 9.0, seed ^ 197u);
    let above = abs(fault + ledge - fracture);
    if above > width + 0.022 {
        return crust;
    }
    if above > width {
        return ramp.baked;
    }

    // The fissure stays fixed. Only the little islands of hot material change.
    let tick = floor(globals.time * 6.0) / 6.0;
    let flow = value_noise((cell + vec2(tick * 2.5, 0.0)) / vec2(8.0, 3.0), seed ^ 83u);
    let glow = -lip / width + (flow - 0.5) * 0.84 + (ramp.kiln.w - 0.85) * 0.87;
    if glow > 1.04 && !wall && flake > 0.34 {
        return ramp.core;
    }
    if glow > select(0.55, 0.85, wall) {
        return ramp.magma;
    }
    return select(ramp.baked, ember, glow > 0.02);
}
