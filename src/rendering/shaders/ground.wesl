import bevy_pbr::{
    prepass::utils::prepass_depth,
    render::view_transformations::depth_ndc_to_view_z,
};

// True past the edge of the platform, where there is no floor to lie on.
fn over_the_edge(position: vec4<f32>) -> bool {
    let depth = prepass_depth(position, 0u);
    return depth == 0.0 || depth_ndc_to_view_z(position.z) - depth_ndc_to_view_z(depth) > 4.0;
}
