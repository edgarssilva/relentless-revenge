import super::palette::{match_color, PALETTE_SIZE};
import super::scene::{depth_of, style, view, scene_color};
import super::colors::{FLAME_1, FLAME_2, EMBERS_2, STARS_2};

// Measure in reference pixels, independent of the F3 render density.
fn projected(delta: vec3<f32>) -> vec2<f32> {
    let pitch = 2.0 * length(view.world_from_clip[0].xyz) / f32(textureDimensions(scene_color).x);
    let offset = vec2(dot(delta, view.world_from_view[0].xyz), dot(delta, view.world_from_view[1].xyz));
    return round(offset / pitch) * (pitch / 0.3);
}

// Sprite coordinates are measured from the luminous point, positive Y up.
// Match Emitter in lights.rs. A plain light illuminates its existing mesh.
const FLAME = 2u;
const WICK = 3u;
const SPORE = 4u;
const EMBER = 5u;
const STAR = 6u;

fn particle(kind: u32, offset: vec2<f32>, tint: vec3<f32>, power: f32, base: vec3<f32>) -> vec3<f32> {
    let p = round(offset);
    let a = abs(p);
    var color = base;
    if kind == FLAME || kind == WICK {
        let flick = floor(power * 10.0);
        let width = select(1.0, 3.0, kind == FLAME);
        let h = select(2.0, flick - 2.0, kind == FLAME);
        let bend = select(0.0, sign(sin(flick)), p.y > h * 0.45);
        let edge = abs(p.x - bend) + floor(max(p.y, 0.0) * width / h);
        if p.y >= -width && p.y <= h && edge < width {
            color = select(tint, FLAME_1, edge < width - 1.0 && p.y < 3.0);
            if a.x < 1.0 && p.y <= 1.0 { color = FLAME_2; }
        }
        if kind == FLAME {
            let spark = floor(fract(style.electricity.x * 0.9 + flick * 0.02) * 10.0);
            if p.y == 5.0 + spark && p.x == floor(spark * 0.5) - 2.0 {
                color = mix(color, tint, 1.0 - spark * 0.1);
            }
        }
        return color;
    }
    if kind == SPORE {
        let age = floor(fract(style.electricity.x * 0.48 + power) * 9.0);
        if p.y == age && p.x == floor(3.0 * sin(age * 0.7)) {
            return mix(color, tint, 0.65 - age * 0.065);
        }
        if a.x < 2.0 && a.y < 1.0 { return mix(tint, vec3(1.0), 0.56); }
        return color;
    }
    if kind == EMBER {
        if a.x < 1.0 && a.y <= floor(power * 1.5) {
            return mix(color, select(tint, EMBERS_2, p.y == 0.0), power);
        }
        return color;
    }
    if kind == STAR {
        if min(a.x, a.y) == 0.0 && a.x + a.y * 0.70 < power * 3.0 {
            return mix(color, select(tint, STARS_2, a.x+a.y < 1.0), power);
        }
        return color;
    }
    if a.x+a.y < 1.0 || (a.x+a.y <= 1.0 && power > 0.52) {
        color = max(color, tint * min(1.0, 0.34 + 1.4 * power));
        if a.x+a.y < 1.0 && power > 0.4 { color = mix(color, vec3(1.0), 0.54); }
    }
    return color;
}

// Accumulate linear light first. The nonzero bands are spaced in
// perceptual brightness so dim edges survive alongside bright reflections.
const LIGHT_BANDS = 8.0;
const LIGHT_CEILING = 0.72;
const FALLOFF = 2.0;
const REFLECTION_GAIN = 1.0;

fn banded_light(energy: vec3<f32>) -> vec3<f32> {
    let peak = max(energy.r, max(energy.g, energy.b));
    if peak < 0.001 { return vec3(0.0); }

    let brightness = sqrt(saturate(peak / LIGHT_CEILING));
    let step = floor(brightness * LIGHT_BANDS + 0.5);
    let value = step / LIGHT_BANDS;
    return (energy / peak) * (value * value * LIGHT_CEILING);
}

fn illuminate(world: vec3<f32>, depth: f32, normal: vec3<f32>, base: vec3<f32>,
              incident: vec3<f32>, exact: bool, front: ptr<function, f32>) -> vec3<f32> {
    var energy = incident;
    var sprite = base;
    for (var i = 0u; i < style.light_count; i += 1u) {
        let light = style.lights[i];
        let delta = light.position_radius.xyz - world;
        let radius = light.position_radius.w;
        let tint = light.color_intensity.rgb;
        let power = light.color_intensity.w;
        let d2 = dot(delta, delta);
        if depth > 0.0 && d2 < radius * radius {
            let facing = saturate(dot(normal, delta) * inverseSqrt(max(0.01, d2)));
            let falloff = 1.0 - d2 / (radius * radius);
            let strength = power * facing * pow(falloff, FALLOFF);
            energy += tint * strength * (0.14 + base * 0.95);
        }
        // Occlude the emitter against the actual opaque surface, including actors.
        if depth > 0.0 && dot(delta, view.world_from_view[2].xyz) < 0.0 { continue; }
        let offset = -projected(delta);
        let p = abs(offset);
        let r = max(p.x, p.y) + 0.5 * min(p.x, p.y);
        let kind = light.kind;
        let size = select(8.0, 14.0, kind == FLAME);
        if r > size || kind == 0u { continue; }
        let glow = pow(max(0.0, 1.0 - r / size), FALLOFF);
        energy += tint * power * glow * select(0.48, 0.24, kind == WICK || kind == SPORE);
        let drawn = particle(kind, offset, tint, power, sprite);
        if any(drawn != sprite) { *front = max(*front, depth_of(light.position_radius.xyz)); }
        sprite = drawn;
    }
    let light = banded_light(energy);
    if all(light == vec3(0.0)) && all(sprite == base) { return base; }
    // Keep colored cores distinct when several halos overlap.
    let lit = max(sprite, base + light);
    // His own colors are not in the palette. Only add the light.
    if exact { return min(lit, vec3(1.0)); }
    return match_color(min(lit, vec3(1.0)), 0.0, style.palette, PALETTE_SIZE);
}

// Mirror the light itself, since a post-process emitter is absent from scene_color.
// The same displacement as the reflected scenery breaks the image into short dashes.
fn reflected_lights(surface: vec3<f32>, wobble: f32, chop: f32) -> vec3<f32> {
    var shine = vec3(0.0);
    for (var i = 0u; i < style.light_count; i += 1u) {
        let light = style.lights[i];
        let delta = light.position_radius.xyz - surface;
        if delta.z <= 0.0 || delta.z > light.position_radius.w { continue; }
        let p = projected(vec3(delta.xy, -delta.z));
        if abs(p.y) > 10.0 || abs(p.x) > 9.0 { continue; }
        let x = abs(p.x - wobble * 1.5);
        let y = abs(p.y);
        let strength = max(0.0, 1.0 - x * 0.16 - y * 0.085);
        var glint = strength * 0.065;
        if x <= 1.0 + floor(chop * 3.0) && (chop > 0.53 || y < 0.6) {
            glint += select(0.65, 1.15, y < 2.0) * strength;
        }
        shine += light.color_intensity.rgb * light.color_intensity.w * glint;
    }
    return shine * REFLECTION_GAIN;
}
