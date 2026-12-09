import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> crop: vec3<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var canvas: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var nearest: sampler;

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(canvas));
    let guard = vec2(crop.z);
    let texel = guard + crop.xy + mesh.uv * (size - 2.0 * guard);
    return textureSample(canvas, nearest, texel / size);
}
