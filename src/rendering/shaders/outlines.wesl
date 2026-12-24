import super::scene::{scene_depth, scene_normals, style, view};
import super::palette::INK_SWATCH;
import super::ambient_occlusion::occluded;

const STONE = 0u;
const PLAYER = 1u;
const ENEMY = 2u;
const CARDINAL = array(vec2(-1, 0), vec2(0, -1), vec2(1, 0), vec2(0, 1));
const DIAGONAL = array(vec2(-1, -1), vec2(1, -1), vec2(-1, 1), vec2(1, 1));
const PLAYER_RIM = 36u;
const ELITE_RIM = 46u;
const BOSS_RIM = 26u;
const DANGER_RIM = 30u;

fn profile(sample: vec4<f32>) -> u32 {
    return u32(round(sample.a * 3.0));
}

// Matches the low bits reserved by toon_prepass.
fn player_palette(sample: vec4<f32>) -> bool {
    return profile(sample) == PLAYER && (u32(round(sample.x * 1023.0)) & 1u) != 0u;
}

fn dagger(sample: vec4<f32>) -> bool {
    return profile(sample) == PLAYER && (u32(round(sample.y * 1023.0)) & 1u) != 0u;
}

// Ink also goes between him and his cape.
fn cape(sample: vec4<f32>) -> bool {
    return (u32(round(sample.z * 1023.0)) & 1u) != 0u;
}

fn actor_id(sample: vec4<f32>) -> u32 {
    let bits = vec2<u32>(round(sample.yz * 1023.0)) & vec2(7u);
    return bits.x | (bits.y << 3u);
}

fn surface_normal(sample: vec4<f32>) -> vec3<f32> {
    var encoded = sample.xyz;
    if profile(sample) == PLAYER {
        encoded.x = f32(u32(round(encoded.x * 1023.0)) >> 1u) / 511.0;
        encoded.y = f32(u32(round(encoded.y * 1023.0)) >> 1u) / 511.0;
        encoded.z = f32(u32(round(encoded.z * 1023.0)) >> 1u) / 511.0;
    } else if profile(sample) == ENEMY {
        let bits = vec3<u32>(round(encoded * 1023.0)) >> vec3(3u);
        encoded = vec3<f32>(bits) / 127.0;
    }
    return normalize(encoded * 2.0 - 1.0);
}

struct Edges {
    ink: u32,
    shift: f32,
    // Depth of whatever the line belongs to.
    front: f32,
}

fn edges(pixel: vec2<i32>, depth: f32, center: vec4<f32>, normal: vec3<f32>) -> Edges {
    let bounds = vec2<i32>(textureDimensions(scene_depth)) - 1;
    let kind = profile(center);
    let actor = kind == PLAYER || kind == ENEMY;
    let light = (view.view_from_world * vec4(style.edge_light, 0.0)).xy * vec2(1.0, -1.0);
    var depths: array<f32, 4>;
    var surfaces: array<vec4<f32>, 4>;
    var rim = 0u;
    var rim_front = 0.0;
    var nearest = 10;
    // Scan the inner disk first. Only the accent ring needs the radius-2
    // and knight-move taps (squared distances 4 and 5).
    for (var i = 0u; i < 20u; i += 1u) {
        // Accents never overpaint a visible actor.
        if i == 8u && actor {
            break;
        }
        let axis = CARDINAL[i % 4u];
        var offset = axis;
        if i >= 12u {
            offset = 2 * axis + axis.yx * select(-1, 1, i >= 16u);
        } else if i >= 8u {
            offset = 2 * axis;
        } else if i >= 4u {
            offset = DIAGONAL[i - 4u];
        }
        let pos = clamp(pixel + offset, vec2(0), bounds);
        let other = textureLoad(scene_normals, pos, 0);
        let family = profile(other);
        var z = 0.0;
        if i < 4u {
            z = textureLoad(scene_depth, pos, 0);
            depths[i] = z;
            surfaces[i] = other;
        }
        if family != PLAYER && family != ENEMY {
            continue;
        }
        if family == kind && select(actor_id(other) == actor_id(center), cape(other) == cape(center), family == PLAYER) {
            continue;
        }
        let d2 = offset.x * offset.x + offset.y * offset.y;
        let flags = u32(round(other.x * 1023.0)) & 7u;
        if d2 > 2 && (d2 >= nearest || (family == ENEMY && flags == 0u)) {
            continue;
        }
        if i >= 4u {
            z = textureLoad(scene_depth, pos, 0);
        }
        // Reverse Z. Only paint on the farther surface, never over a nearer wall.
        if z == 0.0 || (z - depth) * style.depth_range <= select(0.4, 0.12, actor) {
            continue;
        }
        if d2 <= 2 {
            return Edges(INK_SWATCH, 0.0, z);
        }
        if family == PLAYER {
            if dot(-normalize(vec2<f32>(offset)), light) < 0.38 {
                continue;
            }
            rim = PLAYER_RIM;
        } else {
            let rank = select(ELITE_RIM, BOSS_RIM, (flags & 2u) != 0u);
            rim = select(rank, DANGER_RIM, (flags & 1u) != 0u);
        }
        nearest = d2;
        rim_front = z;
    }
    if rim != 0u {
        return Edges(rim, 0.0, rim_front);
    }

    var highlight = 0.0;
    var shadow = 0.0;
    let threshold = style.normal_edge_threshold * select(1.0, 2.5, actor);
    for (var i = 0u; i < 4u; i += 1u) {
        let z = depths[i];
        if depth == 0.0 {
            if z > 0.0 {
                return Edges(INK_SWATCH, 0.0, z);
            }
            continue;
        }
        let direction = vec2<f32>(CARDINAL[i]);
        if z == 0.0 {
            if dot(direction, light) > 0.15 {
                highlight = style.highlight_strength;
            }
            continue;
        }
        let opposite = depths[(i + 2u) % 4u];
        let step = (z - depth) * style.depth_range;
        let curvature = (z - 2.0 * depth + opposite) * style.depth_range;
        if step > style.depth_edge_threshold && (opposite == 0.0 || curvature > style.depth_edge_threshold) {
            shadow = style.shadow_strength;
        }
        let neighbor = surface_normal(surfaces[i]);
        if 1.0 - dot(normal, neighbor) <= threshold || abs(step) > style.depth_edge_threshold {
            continue;
        }
        let facing = dot(normal - neighbor, style.edge_light);
        let bend = (view.view_from_world * vec4(neighbor - normal, 0.0)).xy;
        let convexity = dot(bend, direction * vec2(1.0, -1.0));
        if !actor && convexity < -0.25 {
            shadow = style.shadow_strength;
        } else if facing > select(0.18, 0.42, actor) && convexity > 0.0 {
            highlight = style.highlight_strength;
        } else if facing < -0.25 && kind != STONE {
            shadow = max(shadow, style.shadow_strength * 0.6);
        }
    }
    if depth > 0.0 && !actor && occluded(pixel, depth, normal, bounds) {
        return Edges(0u, -style.shadow_strength, depth);
    }
    return Edges(0u, highlight - shadow, depth);
}
