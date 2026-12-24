import bevy_pbr::prepass::io::{FragmentOutput, VertexOutput};
@if(NORMAL_PREPASS)
import super::toon_ramp::ramp;
@if(NORMAL_PREPASS)
import bevy_pbr::render::mesh_functions::get_tag;
@if(MOTION_VECTOR_PREPASS)
import bevy_pbr::{prepass::bindings::previous_view_uniforms, render::mesh_view_bindings::view};

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    var out: FragmentOutput;

    @if(NORMAL_PREPASS) {
        // RGB10A2 alpha identifies stone, player, enemy or generic geometry.
        var normal = in.world_normal * 0.5 + vec3(0.5);
        if ramp.outline == 1u {
            // Textured player meshes already use hand-picked toon bands.
            // Signal this in the low red bit, keeping nine bits for X.
            var palette = 0u;
            @if(VERTEX_UVS_A) { palette = 1u; }
            normal.x = (round(saturate(normal.x) * 511.0) * 2.0 + f32(palette)) / 1023.0;
            // The low green bit marks the daggers, which glow.
            normal.y = (round(saturate(normal.y) * 511.0) * 2.0 + step(0.5, ramp.dagger.x)) / 1023.0;
            // The low blue bit marks his cape, see cape.wesl.
            normal.z = round(saturate(normal.z) * 511.0) * 2.0 / 1023.0;
        } else if ramp.outline == 2u {
            // Reserve the bottom three bits for attack, boss and elite flags and a
            // six-bit owner ID. Keep at least seven bits per normal channel.
            let tag = get_tag(in.instance_index);
            let flags = vec3(tag, tag >> 3u, tag >> 6u) & vec3(7u);
            let high = vec3<u32>(round(saturate(normal) * 127.0));
            normal = vec3<f32>((high << vec3(3u)) | flags) / 1023.0;
        }
        out.normal = vec4(normal, f32(ramp.outline) / 3.0);
    }

    @if(UNCLIPPED_DEPTH_ORTHO_EMULATION)
    out.frag_depth = in.unclipped_depth;

    @if(MOTION_VECTOR_PREPASS) {
        let current = view.unjittered_clip_from_world * in.world_position;
        let previous = previous_view_uniforms.unjittered_clip_from_world * in.previous_world_position;
        out.motion_vector = (current.xy / current.w - previous.xy / previous.w) * vec2(0.5, -0.5);
    }
    return out;
}
