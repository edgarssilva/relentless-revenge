import bevy_pbr::render::forward_io::VertexOutput;
import super::ground::over_the_edge;

struct Smear {
    tones: array<vec4<f32>, 3>,
    kind: vec4<f32>,
    meet: array<vec4<f32>, 3>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> smear: Smear;

fn hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2(127.1, 311.7)) + smear.kind.z) * 43758.5453); }

// When this pixel turns to dust, zero to one. It never comes back, so its noise stands still.
fn dust(pixel: vec2<f32>) -> f32 { return fract(sin(dot(floor(pixel), vec2(127.1, 311.7))) * 43758.5453); }

// The flip. Thin strands across the blade. The start turns to dust first.
fn trail(age: f32, across: f32, pixel: vec2<f32>) -> vec4<f32> {
    let strand = floor(across * 24.0);
    let blue = smear.kind.x > 0.5;
    // Its own Rage makes it a little wider.
    let start = 0.76 - 0.14 * smear.kind.w + 0.12 * age;
    if across < start || dust(pixel) < (age - 0.6) / 0.4 { return vec4(0.0); }
    // Gaps like dry ink.
    if across < 0.93 && hash(vec2(strand, floor(age * 9.0))) < 0.25 { return vec4(0.0); }
    var tone = 0u;
    if across > 0.955 { tone = 2u; }
    else if across > select(0.90, 0.80, blue) { tone = 1u; }
    return vec4(smear.tones[tone].rgb, 1.0);
}

// A cut. The same strands, but they run around him and fill all he can hit. It stays whole,
// then turns to dust from where it started around to the blade.
fn disc(age: f32, across: f32, turn: f32, pixel: vec2<f32>) -> vec4<f32> {
    if dust(pixel) < (age - 0.84) / 0.16 { return vec4(0.0); }
    // Red and blue cross in front of him, some of it turns purple there.
    let near = smear.meet[0].w * (1.0 - smoothstep(0.0, 0.5, abs(turn)));
    let strand = floor(across * 55.0);
    var tones = smear.tones;
    if hash(vec2(strand, 31.0)) < 0.55 * near { tones = smear.meet; }
    // The edge is always whole: this far he hits.
    if across > 0.962 {
        return vec4(select(smear.tones[2], smear.meet[2], dust(pixel + 17.0) < near).rgb, 1.0);
    }
    // Dense near the edge, thin near his hand.
    let gap = hash(vec2(strand, floor((turn / 3.14159 + 0.3 * hash(vec2(strand, 9.0))) * 11.0)));
    if gap < (1.0 + 0.1 * smear.kind.w) * smoothstep(0.25, 0.95, across) {
        let bright = across > 0.90 || hash(vec2(strand, 21.0)) > 0.72;
        return vec4(tones[select(0, 1, bright)].rgb, select(0.92, 1.0, across > 0.90));
    }
    // A thin body holds it together.
    return vec4(tones[0].rgb, 0.36 * smoothstep(0.25, 0.8, across));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let kind = in.uv_b.y;
    if kind < 0.5 {
        let color = trail(in.uv.x, in.uv.y, in.position.xy);
        if color.a <= 0.0 { discard; }
        return color;
    }
    let color = disc(in.uv.x, in.uv.y, in.uv_b.x, in.position.xy);
    if kind > 1.5 {
        if over_the_edge(in.position) { discard; }
        return vec4(0.0, 0.0, 0.0, 0.25 * color.a);
    }
    return color;
}
