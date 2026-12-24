import bevy_pbr::render::forward_io::VertexOutput;

struct Smear {
    tones: array<vec4<f32>, 3>,
    kind: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> smear: Smear;

fn hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2(127.1, 311.7)) + smear.kind.z) * 43758.5453); }

// What a cut leaves in the air. Thin strands across the blade that end at different ages,
// the one of the point lives longest.
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let age = in.uv.x;
    let across = in.uv.y;
    let strand = floor(across * 24.0);
    let blue = smear.kind.x > 0.5;
    let start = 0.70 + 0.27 * age;
    if across < start { discard; }
    let ends = 0.25 + 0.55 * hash(vec2(strand, 3.0)) + 0.45 * across * across;
    if age > ends { discard; }
    // Gaps like dry ink.
    if across < 0.93 && hash(vec2(strand, floor(age * 9.0))) < 0.18 + 0.5 * age { discard; }
    var tone = 0u;
    if across > 0.955 { tone = 2u; }
    else if across > select(0.90, 0.80, blue) { tone = 1u; }
    return vec4(smear.tones[tone].rgb, 0.5);
}
