import bevy_pbr::prepass::io::{FragmentOutput, VertexOutput};
@if(NORMAL_PREPASS)
import super::toon_ramp::ramp;
@if(MOTION_VECTOR_PREPASS)
import bevy_pbr::{prepass::bindings::previous_view_uniforms, render::mesh_view_bindings::view};

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    var out: FragmentOutput;

    @if(NORMAL_PREPASS)
    // RGB10A2 leaves two bits for the outline profile. Bevy's default alpha of 1 is terrain.
    out.normal = vec4(in.world_normal * 0.5 + vec3(0.5), f32(ramp.outline) / 3.0);

    @if(UNCLIPPED_DEPTH_ORTHO_EMULATION)
    out.frag_depth = in.unclipped_depth;

    @if(MOTION_VECTOR_PREPASS) {
        let current = view.unjittered_clip_from_world * in.world_position;
        let previous = previous_view_uniforms.unjittered_clip_from_world * in.previous_world_position;
        out.motion_vector = (current.xy / current.w - previous.xy / previous.w) * vec2(0.5, -0.5);
    }
    return out;
}
