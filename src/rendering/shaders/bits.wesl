import bevy_pbr::render::forward_io::VertexOutput;

fn hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }

// Square pixels. A bigger one has its corners cut and more and more holes.
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let hole = in.uv_b.x;
    let size = floor(in.uv_b.y / 100.0);
    let seed = in.uv_b.y - 100.0 * size;
    if size > 1.5 {
        let p = floor(in.uv);
        let q = (p + 0.5) / size * 2.0 - 1.0;
        if dot(q, q) > 1.25 || hash(p + seed * 37.0) < hole { discard; }
    }
    return vec4(in.color.rgb, 1.0);
}
