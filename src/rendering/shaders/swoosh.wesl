import bevy_pbr::{
    prepass::utils::prepass_depth,
    render::{forward_io::VertexOutput, view_transformations::depth_ndc_to_view_z},
};

struct Swoosh {
    ink: vec4<f32>,
    trail: vec4<f32>,
    edge: vec4<f32>,
    bevel: vec4<f32>,
    stroke: vec2<f32>,
    other: array<vec4<f32>, 4>,
    power: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> swing: Swoosh;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var poses: texture_2d<f32>;

fn hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2(127.1, 311.7)) + swing.power.w) * 43758.5453); }

// Keep transparent borders between poses. Integer loads preserve the drawn
// pixel clusters when the collider rotates or a weapon upgrade stretches it.
// X is the stroke of the first blade, Y of the second.
fn shades(p: vec2<i32>, pose: i32) -> vec2<u32> {
    if pose >= 4 || any(p < vec2(0)) || any(p >= vec2(48, 24)) {
        return vec2(0u);
    }
    let row = p.y + pose * 24;
    let left = u32(round(3.0 * textureLoad(poses, vec2(p.x, row), 0).r));
    let right = u32(round(3.0 * textureLoad(poses, vec2(47 - p.x, row), 0).r));
    return vec2(select(left, 0u, swing.stroke.y < 0.0), select(right, 0u, swing.stroke.y > 0.0));
}

// Red and storm fray like dry ink: short strokes go missing, more in the thin parts.
fn frayed(tone: u32, p: vec2<i32>, pose: i32) -> bool {
    let strand = hash(vec2(floor(f32(p.x) / 3.0), f32(p.y)) + 13.0 * f32(pose));
    return tone < 3u && strand < select(0.16, 0.5, tone == 1u) + 0.06 * f32(pose);
}

fn pixel(p: vec2<i32>, pose: i32) -> vec4<f32> {
    let both = shades(p, pose);
    let above = shades(p - vec2(0, 1), pose);
    let red = both.x > 0u && !frayed(both.x, p, pose);
    let storm = swing.power.x > 0.5 && swing.power.y > 0.5 && swing.stroke.y != 0.0;
    if both.y > 0u && !(storm && frayed(both.y, p, pose)) {
        var tones = swing.other;
        return tones[both.y];
    }
    if red {
        if both.x == 3u { return swing.bevel; }
        if both.x == 2u { return swing.edge; }
        return swing.trail;
    }
    if above.y > 0u { return swing.other[0]; }
    if above.x > 0u && !frayed(1u, p, pose) { return swing.ink; }
    // A few sparks that jump off the blue one.
    if swing.power.y > 0.5 {
        let jump = i32(hash(vec2(f32(p.x / 2), f32(pose))) * 5.0) - 2;
        let near = shades(p + vec2(0, jump), pose);
        if near.y == 3u && hash(vec2(f32(p.x), 7.0 + f32(pose))) > 0.72 { return swing.other[1]; }
    }
    return vec4(0.0);
}

// True past the edge of the platform, where there is no floor to lie on.
fn over_the_edge(position: vec4<f32>) -> bool {
    let depth = prepass_depth(position, 0u);
    return depth == 0.0 || depth_ndc_to_view_z(position.z) - depth_ndc_to_view_z(depth) > 4.0;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // The second UV range is the projected shadow of the same drawing.
    let shadow = in.uv.y > 1.5;
    let uv = in.uv - vec2(0.0, select(0.0, 2.0, shadow));
    let p = vec2<i32>(floor(uv * vec2(48.0, 24.0)));
    let pose = i32(swing.stroke.x);
    let current = pixel(p, pose);
    let blend = fract(swing.stroke.x);
    var color = current;
    if blend > 0.0 {
        // Only smooth playback samples a second drawing. The fifth row is empty.
        color = mix(current, pixel(p, pose + 1), blend);
    }
    if shadow {
        if over_the_edge(in.position) { discard; }
        return vec4(0.0, 0.0, 0.0, color.a * 0.32);
    }
    let tone = color.rgb / max(color.a, 0.001);
    // A little of the floor shows through, but red and purple stay as strong as they are.
    let solid = swing.power.x > 0.5 && distance(tone, swing.bevel.rgb) < 0.001;
    return vec4(tone, color.a * select(0.86, 1.0, solid));
}
