import bevy_pbr::{
    prepass::utils::{prepass_depth, prepass_normal},
    render::{forward_io::VertexOutput, view_transformations::depth_ndc_to_view_z},
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> opacity: vec2<f32>;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let point = in.uv * 2.0 - vec2(1.0);
    let radius_squared = dot(point, point);
    if radius_squared > 1.0 {
        discard;
    }

    // Reject empty space beyond platform edges and steep faces below the decal.
    let depth = prepass_depth(in.position, 0u);
    let gap = depth_ndc_to_view_z(in.position.z) - depth_ndc_to_view_z(depth);
    if depth == 0.0 || abs(gap) > 0.08 || prepass_normal(in.position, 0u).z < 0.95 {
        discard;
    }
    return vec4(0.0, 0.0, 0.0, select(opacity.y, opacity.x, radius_squared < 0.36));
}
