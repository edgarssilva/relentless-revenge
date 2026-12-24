import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
import super::colors::SPARK_SHADOW_1;

struct HitSparks {
    tint: vec4<f32>,
    edge: vec4<f32>,
    // Screen-space normal pointing back toward the attacker, seed, spark count.
    spray: vec4<f32>,
    frame: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> hit: HitSparks;

// Rasterize thin strokes on the pixel grid, with a slightly broader root.
fn stroke(p: vec2<f32>, axis: vec2<f32>, reach: f32, width: f32) -> bool {
    let along = dot(p, axis);
    let across = abs(dot(p, vec2(-axis.y, axis.x)));
    return along >= 0.0 && along <= reach && across < 0.72 + width * (1.0 - along / reach);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let p = round((in.uv - 0.5) * vec2(48.0, -48.0));
    let frame = hit.frame;
    let normal = hit.spray.xy;
    let tangent = vec2(-normal.y, normal.x);
    let count = hit.spray.w;
    let scale = select(1.0, 1.22, count > 5.0);
    let seed = hit.spray.z;

    var shadow = false;
    // Two quick, unequal crossing strokes. Only the intersection catches the light.
    if frame < 2.0 {
        let tilt = select(-1.0, 1.0, fract(seed * 0.618) > 0.5);
        let cut = normal * 0.6 + tangent * (0.8 * tilt);
        let cross_axis = normal * 0.8 - tangent * (0.6 * tilt);
        let reach = (10.0 - frame * 2.0) * scale;
        if stroke(p, cut, reach, 0.85) || stroke(-p, cut, reach * 0.60, 0.45)
            || stroke(p, cross_axis, reach * 0.65, 0.4) || stroke(-p, cross_axis, reach * 0.35, 0.0) {
            let ink = select(hit.tint, hit.edge, dot(p, p) < 6.0);
            return vec4(ink.rgb, 1.0 - frame * 0.12);
        }
        shadow = stroke(p, cut, reach + 1.0, 2.6) || stroke(-p, cut, reach * 0.60 + 1.0, 2.0)
            || stroke(p, cross_axis, reach * 0.65 + 1.0, 2.0) || stroke(-p, cross_axis, reach * 0.35 + 1.0, 1.5);
    }

    // A narrow fan of tapered sparks separates into individual fading pixels.
    for (var i = 0u; i < u32(count); i += 1u) {
        let n = f32(i);
        let noise = fract((seed + n * 13.0) * vec3(0.75488, 0.56984, 0.43857));
        let age = frame / (5.0 + floor(noise.y * 3.0));
        if age >= 1.0 { continue; }
        let angle = ((n + noise.x * 0.65) / count - 0.5) * 2.65;
        let ray = normal * cos(angle) + tangent * sin(angle);
        let travel = (8.0 + 8.0 * noise.z) * scale * (1.0 - (1.0 - age) * (1.0 - age));
        let tip = round(ray * (3.0 + travel) - vec2(0.0, 3.0 * age * age));
        if stroke(tip - p, ray, max(0.5, 4.5 - frame), 0.0) {
            return vec4(mix(hit.edge.rgb, hit.tint.rgb, age), 1.0 - age * age);
        }
        let d = abs(tip - p);
        shadow = shadow || (age < 0.75 && max(d.x, d.y) <= 1.0);
    }
    if shadow { return vec4(SPARK_SHADOW_1, 0.85); }
    return vec4(0.0);
}
