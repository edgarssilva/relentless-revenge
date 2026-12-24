use bevy::{
    material::OpaqueRendererMethod,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

use crate::colors::{colors, Pick};

pub(crate) type OrbMaterial = ExtendedMaterial<StandardMaterial, OrbGlow>;

#[derive(Asset, AsBindGroup, Clone, Debug, TypePath)]
pub(crate) struct OrbGlow {
    paint: Pick,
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

impl OrbGlow {
    pub(super) fn repaint(&mut self) {
        self.tint = (self.paint)(colors()).linear().extend(1.);
    }
}

/// Pulse speed, stripe density, and rim strength are independent per reward.
pub(crate) fn orb_material(paint: Pick, pulse: f32, stripes: f32, rim: f32) -> OrbMaterial {
    OrbMaterial {
        base: StandardMaterial {
            unlit: true,
            opaque_render_method: OpaqueRendererMethod::Forward,
            ..default()
        },
        extension: OrbGlow {
            paint,
            tint: paint(colors()).linear().extend(1.),
            pattern: Vec4::new(pulse, stripes, rim, 0.0),
        },
    }
}
