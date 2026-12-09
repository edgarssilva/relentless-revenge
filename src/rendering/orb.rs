use bevy::{
    material::OpaqueRendererMethod,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

pub(crate) type OrbMaterial = ExtendedMaterial<StandardMaterial, OrbGlow>;

#[derive(Asset, AsBindGroup, Clone, Debug, TypePath)]
pub(crate) struct OrbGlow {
    #[uniform(100)]
    tint: Vec4,
    #[uniform(100)]
    pattern: Vec4,
}

impl MaterialExtension for OrbGlow {
    fn fragment_shader() -> ShaderRef {
        "embedded://isometric/rendering/shaders/pickup_orb.wesl".into()
    }
}

/// Pulse speed, stripe density, and rim strength are independent per reward.
pub(crate) fn orb_material(tint: Color, pulse: f32, stripes: f32, rim: f32) -> OrbMaterial {
    OrbMaterial {
        base: StandardMaterial {
            unlit: true,
            opaque_render_method: OpaqueRendererMethod::Forward,
            ..default()
        },
        extension: OrbGlow {
            tint: Vec4::from_array(tint.to_linear().to_f32_array()),
            pattern: Vec4::new(pulse, stripes, rim, 0.0),
        },
    }
}
