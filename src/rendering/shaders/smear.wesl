import bevy_pbr::render::forward_io::VertexOutput;
import super::ground::over_the_edge;

struct Smear {
    tones: array<vec4<f32>, 3>,
    kind: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> smear: Smear;

fn hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2(127.1, 311.7)) + smear.kind.z) * 43758.5453); }

// The flip. Thin strands across the blade that end at different ages, the one of the
// point lives longest.
fn trail(age: f32, across: f32) -> vec4<f32> {
    let strand = floor(across * 24.0);
    let blue = smear.kind.x > 0.5;
    // Its own Rage makes it a little wider.
    let start = 0.76 - 0.14 * smear.kind.w + 0.21 * age;
    if across < start { return vec4(0.0); }
    let ends = 0.25 + 0.55 * hash(vec2(strand, 3.0)) + 0.45 * across * across;
    if age > ends { return vec4(0.0); }
    // Gaps like dry ink.
    if across < 0.93 && hash(vec2(strand, floor(age * 9.0))) < 0.18 + 0.5 * age { return vec4(0.0); }
    var tone = 0u;
    if across > 0.955 { tone = 2u; }
    else if across > select(0.90, 0.80, blue) { tone = 1u; }
    return vec4(smear.tones[tone].rgb, 1.0);
}

// A cut. The same strands, but they run around him and fill all he can hit.
fn disc(age: f32, across: f32, turn: f32) -> vec4<f32> {
    let strand = floor(across * 55.0);
    let ends = 0.22 + 0.5 * hash(vec2(strand, 3.0)) + 0.5 * across * across;
    if age < ends {
        // The edge is always whole: this far he hits.
        if across > 0.962 { return vec4(smear.tones[2].rgb, 1.0); }
        // Dense near the edge, thin near his hand.
        let gap = hash(vec2(strand, floor((turn / 3.14159 + 0.3 * hash(vec2(strand, 9.0))) * 11.0)));
        if gap < (1.0 + 0.1 * smear.kind.w) * smoothstep(0.25, 0.95, across) * (1.0 - 0.75 * age) {
            let bright = across > 0.90 || hash(vec2(strand, 21.0)) > 0.72;
            return vec4(smear.tones[select(0, 1, bright)].rgb, select(0.92, 1.0, across > 0.90));
        }
    }
    // A thin body holds it together for a moment.
    let fade = 1.0 - floor(age / 0.55 * 3.0) / 3.0;
    return vec4(smear.tones[0].rgb, 0.36 * max(fade, 0.0) * smoothstep(0.25, 0.8, across));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let kind = in.uv_b.y;
    if kind < 0.5 {
        let color = trail(in.uv.x, in.uv.y);
        if color.a <= 0.0 { discard; }
        return color;
    }
    let color = disc(in.uv.x, in.uv.y, in.uv_b.x);
    if kind > 1.5 {
        if over_the_edge(in.position) { discard; }
        return vec4(0.0, 0.0, 0.0, 0.25 * color.a);
    }
    return color;
}
