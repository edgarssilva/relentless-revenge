import bevy_render::view::position_ndc_to_world;
import super::scene::{depth_of, style, view};
import super::colors::{LIGHTNING_1, LIGHTNING_2, LIGHTNING_3};

// All coordinates are relative to the snapped feet, in camera-facing axes
// measured in world units. Positive Z points toward the camera.
fn noise(seed: u32) -> f32 {
    var h = seed * 0x9e3779b9u;
    h = (h ^ (h >> 16u)) * 0x7feb352du;
    return f32((h ^ (h >> 15u)) & 65535u) / 65535.0;
}

fn line_distance(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let v = b - a;
    let t = clamp(dot(p - a, v) / max(dot(v, v), 0.0001), 0.0, 1.0);
    return length(p - a - t * v);
}

// Return the closest visible stroke, diffuse illumination and reflected stroke.
fn segment(p: vec3<f32>, n: vec3<f32>, up: vec3<f32>, mirror: vec2<f32>,
           a: vec3<f32>, b: vec3<f32>, width: f32, floor_pixel: bool) -> vec3<f32> {
    let v = b - a;
    let t = clamp(dot(p.xy - a.xy, v.xy) / max(dot(v.xy, v.xy), 0.0001), 0.0, 1.0);
    let delta = a + t * v - p;
    let stroke = select(100.0, length(delta.xy) / width, delta.z >= -0.05);
    let to_light = a + clamp(dot(p - a, v) / max(dot(v, v), 0.0001), 0.0, 1.0) * v - p;
    let d2 = dot(to_light, to_light);
    let diffuse = max(dot(n, to_light), 0.0) * inverseSqrt(0.5 + d2);
    let light = diffuse * max(0.0, 1.0 - d2 / 225.0) / (1.0 + 0.022 * d2);
    var reflection = 100.0;
    if floor_pixel {
        // Reflect both endpoints across the floor before projection.
        let lift = style.player_shadow.w - 1.0;
        let ma = a.xy - 2.0 * up.xy * (dot(a, up) + lift);
        let mb = b.xy - 2.0 * up.xy * (dot(b, up) + lift);
        reflection = line_distance(mirror, ma, mb) / width;
    }
    return vec3(stroke, light, reflection);
}

fn combine(a: vec3<f32>, b: vec3<f32>) -> vec3<f32> {
    return vec3(min(a.x, b.x), max(a.y, b.y), min(a.z, b.z));
}

fn electricity(uv: vec2<f32>, depth: f32, normal: vec3<f32>, alpha: f32,
               color: vec3<f32>, ink: bool, front: ptr<function, f32>) -> vec3<f32> {
    let energy = style.electricity.y;
    if energy <= 0.0 || style.player_shadow.w == 0.0 {
        return color;
    }
    let feet = style.player_shadow.xyz + vec3(0.0, 0.0, style.player_shadow.w - 1.0);
    let ndc = vec3(uv * vec2(2.0, -2.0) + vec2(-1.0, 1.0), depth);
    let world = position_ndc_to_world(ndc, view.world_from_clip);
    let p = (view.view_from_world * vec4(world - feet, 0.0)).xyz;
    if abs(p.x) > 24.0 || abs(p.y - 3.0) > 24.0 {
        return color;
    }

    let up = view.view_from_world[2].xyz;
    let n = (view.view_from_world * vec4(normal, 0.0)).xyz;
    let floor_pixel = depth > 0.0 && normal.z > 0.95 && abs(world.z - style.player_shadow.z) < 0.08;
    let row = bitcast<u32>(i32(floor(dot(world.xy, view.world_from_view[1].xy) * 3.0)));
    let grain = noise(row);
    let mirror = p.xy + vec2((grain - 0.5) * 1.35, 0.0);
    let seconds = style.electricity.x;
    let hit = style.ground_strike;
    let target_pos = (view.view_from_world * vec4(hit.xyz - feet, 0.0)).xyz;
    let contact = hit.w > 0.0 && depth > 0.0 && normal.z > 0.95 && abs(world.z - hit.z) < 0.08;
    let pulse = 1.0 - smoothstep(0.025, 0.24, hit.w);
    var effect = vec3(100.0, 0.0, 100.0);
    // Stagger the redraws so the two flanks never jump in unison.
    for (var side = 0u; side < 2u; side += 1u) {
        let sign_x = select(-1.0, 1.0, side == 1u);
        let clock = seconds * 7.0 + f32(side) * 0.48;
        let seed = u32(floor(clock)) * 37u + side * 1777u;
        let grounded = hit.w > 0.0 && (target_pos.x < 0.0) == (side == 0u);
        let rising = !grounded;
        let height = select(8.7, 5.2, rising) + noise(seed + 1u) * 2.0;

        let reach = 4.0 + 2.4 * noise(seed + 2u) + energy;
        let width = (0.70 + 0.24 * energy) * (1.0 - 0.28 * fract(clock));
        var prev = up * height + vec3(sign_x * 1.4, 0.0, 0.0);
        for (var i = 1u; i <= 7u; i += 1u) {
            let t = f32(i) / 7.0;
            let bend = select(-1.0, 1.0, ((i + seed) & 1u) == 0u);
            let zig = bend * (0.36 + noise(seed + 2u * i + 3u) * 1.02);
            let x = 1.4 + (reach - 1.4) * (1.0 - abs(t * 1.65 - 1.0)) + zig;
            let jitter = (noise(seed + 2u * i + 4u) - 0.5) * 1.2;
            var next = up * (mix(height, 16.8, t) + jitter) + vec3(sign_x * x, 0.0, 0.8 * zig);
            if grounded {
                // Bend out from the body, then converge on the same spot even
                // as the player moves. Keep the final vertex free of jitter.
                let start = up * height + vec3(sign_x * 1.4, 0.0, 0.0);
                let bow = 6.0 * t * (1.0 - t);
                next = mix(start, target_pos, t) + vec3(sign_x * (bow + zig), 0.0, 0.0) + up * jitter;
                if i == 7u {
                    next = target_pos;
                }
            }
            effect = combine(effect, segment(p, n, up, mirror, prev, next, width, floor_pixel));
            if i == 4u {
                let elbow = next + vec3(sign_x * 1.7, zig, 0.0);
                let tip = elbow + vec3(sign_x * (1.1 + noise(seed + 21u)), -1.7, -0.5);
                effect = combine(effect, segment(p, n, up, mirror, next, elbow, 0.62 * width, floor_pixel));
                effect = combine(effect, segment(p, n, up, mirror, elbow, tip, 0.45 * width, floor_pixel));
            }
            prev = next;
        }
    }

    let blue = LIGHTNING_1;
    let ice = LIGHTNING_2;
    let player = u32(round(alpha * 3.0)) == 1u;
    var lit = color;
    if depth > 0.0 && !ink {
        let strength = energy * effect.y;
        // Preserve the albedo contrast of stone joints and the player's dark armor.
        let spill = LIGHTNING_3;
        lit += spill * strength * (0.22 + color * 2.4) * select(1.0, 0.38, player);
        if contact {
            // World-space distances keep the flash flat on the stone. Short
            // tapered sparks briefly spread out from the point of contact.
            let d = world.xy - hit.xy;
            let r = length(d);
            let glow = 1.0 - smoothstep(0.0, 2.2 + 1.6 * pulse, r);
            lit += spill * energy * glow * (0.32 + 0.68 * pulse);
            if r < 3.2 {
                let ray = max(abs(d.x), abs(d.y));
                let spark = min(abs(d.x + 0.45 * d.y), abs(d.y - 0.32 * d.x));
                let core = r < 0.48 + 0.42 * pulse;
                if core || (spark < 0.24 * pulse && ray < 2.8 * pulse) {
                    lit = mix(lit, ice, min(1.0, energy * 1.5));
                }
            }
        }
        if floor_pixel && grain > 0.32 {
            lit += spill * energy * 0.45 * (1.0 - smoothstep(0.12, 0.78, effect.z));
        }
    }
    let texel = 2.0 * length(view.world_from_clip[0].xyz) / view.viewport.z;
    let distance = effect.x / max(0.28, texel);
    // It runs around his body: in front of the dash smoke, behind a cut that is nearer.
    if distance < 1.65 { *front = max(*front, depth_of(feet + vec3(0.0, 0.0, 8.0))); }
    if distance < 0.78 {
        return mix(lit, ice, min(1.0, energy * 1.6));
    }
    if distance < 1.65 {
        return mix(lit, blue, energy);
    }
    return lit + blue * energy * 0.19 * (1.0 - smoothstep(1.65, 4.0, distance));
}

// Evaluate the same world-space stroke against the visible surface or
// against its moving mirror plane. The reflected copy stays below the water.
fn arc_stroke(point: vec3<f32>, a: vec3<f32>, b: vec3<f32>, reflected: bool) -> f32 {
    let flip = vec3(1.0, 1.0, select(1.0, -1.0, reflected));
    let start = (view.view_from_world * vec4((a - point) * flip, 0.0)).xyz;
    let span = (view.view_from_world * vec4((b - a) * flip, 0.0)).xyz;
    let segment_point = start + span * saturate(-dot(start.xy, span.xy) / max(0.001, dot(span.xy, span.xy)));
    if !reflected && segment_point.z < -0.15 { return 0.0; }
    let d = length(segment_point.xy);
    return select(select(0.0, 0.115, d < 0.36), 0.82, d < 0.14);
}

fn portal_energy(point: vec3<f32>, reflected: bool) -> vec3<f32> {
    let charge = style.channel;
    let land = style.discharge;
    let origin = select(style.exit_light.xyz, style.ruins.xyz, land > 0.0);
    if distance(point.xy, origin.xy) > 40.0 { return vec3(0.0); }
    let blue = style.palette[35].linear_rgb;
    let ice = style.palette[37].linear_rgb;
    var stroke = 0.0;
    var glow = 0.0;
    if land > 0.0 {
        // Six uneven forks race out behind the impact front, then break up.
        let age = floor((1.0 - land) * 18.0) / 18.0;
        for (var ray = 0u; ray < 6u; ray += 1u) {
            let angle = f32(ray) * 1.0472 + noise(ray + 7u) * 0.58;
            let dir = vec2(cos(angle), sin(angle));
            let reach = 20.0 + 9.0 * noise(ray + 48u);
            let front = 1.0 + 7.0 * age;
            let tail = max(0.0, front - 2.8);
            var prev = origin + vec3(dir * 1.2, 1.1);
            for (var i = 1u; i <= 6u; i += 1u) {
                let key = ray * 37u + i;
                let tip = dir * (reach * f32(i) / 6.0) + vec2(dir.y, -dir.x) * (noise(key) - 0.5) * 3.2;
                let next = origin + vec3(tip, 1.0 + 2.0 * noise(key + 3u));
                let start_t = saturate(tail - f32(i - 1u));
                let end_t = saturate(front - f32(i - 1u));
                if end_t > start_t {
                    let a = mix(prev, next, start_t);
                    let b = mix(prev, next, end_t);
                    stroke = max(stroke, arc_stroke(point, a, b, reflected));
                    glow = max(glow, 0.14 * saturate(1.0 - distance(point, b) / 4.5));
                }
                prev = next;
            }
        }
        stroke *= 1.0 - smoothstep(0.66, 1.0, age);
        glow *= land;
        glow += 0.38 * land * land * saturate(1.0 - distance(point, origin) / 15.0);
    } else if style.portal.z > 0.0 && charge < 1.0 && style.channel_hand.w > 0.0 {
        let hand = style.channel_hand.xyz;
        let power = 0.48 + 0.32 * style.portal.z;
        let slam = smoothstep(0.42, 0.86, charge);
        // Brief, independent flashes. Each endpoint stays on a particular
        // inlay in world space even while the camera turns.
        for (var side = 0u; side < 3u; side += 1u) {
            let time = style.electricity.x * (5.0 + f32(side)) + f32(side) * 0.31;
            let seed = u32(floor(time)) * 37u + 79u * side;
            if side > 0u && noise(seed + 7u) > 0.23 + slam * 0.69 { continue; }
            let pulse = 1.0 - smoothstep(0.32, 0.87, fract(time));
            if pulse == 0.0 { continue; }
            let angle = (floor(noise(seed) * 12.0) + 0.5) * 0.523599;
            let dir = vec2(cos(angle), sin(angle));
            let end = origin + vec3(dir * (10.4 - 6.0 * slam), 0.85);
            let source = select(hand, style.player_shadow.xyz + vec3(0.0, 0.0, 8.0), side == 1u);
            var prev = source;
            for (var i = 1u; i <= 8u; i += 1u) {
                let t = f32(i) / 8.0;
                let zig = (noise(seed + i) - 0.5) * 3.8;
                let bend = vec3(dir * 4.8 + vec2(dir.y, -dir.x) * zig, noise(seed + i + 12u) * 2.5);
                let next = mix(source, end, t) + bend * (4.0 * t * (1.0 - t));
                stroke = max(stroke, pulse * arc_stroke(point, prev, next, reflected));
                prev = next;
            }
        }
        stroke *= power + 0.26 * slam;
        glow = power * (0.23 * saturate(1.0 - distance(point, hand) / 6.0)
            + 0.38 * slam * saturate(1.0 - distance(point, origin) / 11.0));
    }
    return blue * (glow + 0.7 * stroke) + ice * stroke * stroke;
}
