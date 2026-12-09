import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_types::MESH_FLAGS_SHADOW_RECEIVER_BIT,
    mesh_view_bindings::{lights, view},
    mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT,
    pbr_fragment::pbr_input_from_vertex_output,
    shadows::fetch_directional_shadow,
};

struct ToonRamp {
    shadow: vec4<f32>,
    midtone: vec4<f32>,
    highlight: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> ramp: ToonRamp;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front_facing: bool) -> @location(0) vec4<f32> {
    if lights.n_directional_lights == 0u {
        return ramp.midtone;
    }

    let surface = pbr_input_from_vertex_output(in, front_facing, false);
    let light = lights.directional_lights[0];
    let facing = dot(surface.N, light.direction_to_light);
    if facing < 0.30 {
        return ramp.shadow;
    }

    if (surface.flags & MESH_FLAGS_SHADOW_RECEIVER_BIT) != 0u &&
        (light.flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
        let view_z = (view.view_from_world * surface.world_position).z;
        let visibility = fetch_directional_shadow(
            0u, surface.world_position, surface.world_normal, view_z, in.position.xy,
        );
        // A filtered shadow sample still chooses a whole palette swatch.
        if visibility < 0.5 {
            return ramp.shadow;
        }
    }

    if facing < 0.72 {
        return ramp.midtone;
    }
    return ramp.highlight;
}
