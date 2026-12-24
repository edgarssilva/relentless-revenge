// The cape. `cloth` holds three pictures side by side: outside, inside and the black rags.
// They say which color each point has, `paint` says what that color is.
@if(PREPASS_PIPELINE)
import bevy_pbr::prepass::io::{FragmentOutput, VertexOutput};
@if(!PREPASS_PIPELINE)
import bevy_pbr::render::{forward_io::VertexOutput, mesh_view_bindings::lights};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var cloth: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var paint: texture_2d<f32>;
// In Revenge or not, and the column he flashes in when he is hit.
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<uniform> look: vec4<f32>;

// One is the first column of `paint`, zero is a hole.
fn color_at(uv: vec2<f32>, front: bool) -> u32 {
    let size = i32(textureDimensions(cloth).y);
    let rags = uv.x > 1.5;
    let place = select(uv, vec2(uv.x - 2.0, uv.y), rags);
    let texel = clamp(vec2<i32>(place * f32(size)), vec2(0), vec2(size - 1));
    let picture = select(select(0, 1, front), 2, rags);
    return u32(round(textureLoad(cloth, texel + vec2(picture * size, 0), 0).r * 255.0 / 40.0));
}

@if(PREPASS_PIPELINE)
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    if color_at(in.uv, front) == 0u { discard; }
    var out: FragmentOutput;
    @if(NORMAL_PREPASS) {
        // Part of him, with colors of its own, and a layer of its own. See toon_prepass.
        let normal = round(saturate(in.world_normal * 0.5 + vec3(0.5)) * 511.0) * 2.0;
        out.normal = vec4((normal + vec3(1.0, 0.0, 1.0)) / 1023.0, 1.0 / 3.0);
    }
    @if(UNCLIPPED_DEPTH_ORTHO_EMULATION)
    out.frag_depth = in.unclipped_depth;
    return out;
}

@if(!PREPASS_PIPELINE)
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    let color = color_at(in.uv, front);
    if color == 0u { discard; }
    let facing = dot(normalize(in.world_normal), lights.directional_lights[0].direction_to_light);
    let band = select(select(1u, 2u, facing >= 0.78), 0u, facing < 0.15);
    let column = select(color - 1u, u32(look.y), look.y > 0.0);
    return textureLoad(paint, vec2(column, band + select(0u, 3u, look.x > 0.5)), 0);
}
