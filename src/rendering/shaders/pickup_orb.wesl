import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::{globals, view},
};
import super::colors::ORB_MIDDLE_1;

struct OrbGlow {
    tint: vec4<f32>,
    // Pulse speed, stripe density, rim strength.
    pattern: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> orb: OrbGlow;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let normal = normalize(in.world_normal);
    let toward_camera = view.world_from_view[2].xyz;
    let facing = clamp(dot(normal, toward_camera), 0.0, 1.0);
    let time = globals.time * orb.pattern.x;
    let swirl = sin(orb.pattern.y * (normal.z + 0.2 * normal.x) - time);
    let core = smoothstep(0.26, 0.90, facing);
    let rim = smoothstep(0.48, 0.94, 1.0 - facing) * orb.pattern.z;
    let color = orb.tint.rgb * (0.56 + 0.30 * swirl + 0.24 * sin(time));
    // Keep the edge in the reward hue even at the brightest part of the pulse.
    let center = mix(color, ORB_MIDDLE_1, core * 0.64);
    let colored_rim = min(orb.tint.rgb * 1.55, vec3(1.0));
    return vec4(mix(center, colored_rim, clamp(2.0 * rim, 0.0, 1.0)), 1.0);
}
