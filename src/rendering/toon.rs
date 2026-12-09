use bevy::{
    material::OpaqueRendererMethod,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

use super::palette::ToonRamp;

pub(crate) const KEY_LIGHT_POSITION: Vec3 = Vec3::new(2.0, -5.0, 8.0);

pub(crate) type ToonMaterial = ExtendedMaterial<StandardMaterial, ToonLighting>;

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub(crate) struct ToonLighting {
    #[uniform(100)]
    shadow: Vec4,
    #[uniform(100)]
    midtone: Vec4,
    #[uniform(100)]
    highlight: Vec4,
}

impl MaterialExtension for ToonLighting {
    fn fragment_shader() -> ShaderRef {
        "embedded://isometric/rendering/shaders/toon.wesl".into()
    }
}

pub(crate) fn toon_material(ramp: ToonRamp) -> ToonMaterial {
    let [shadow, midtone, highlight] = ramp.colors();
    ToonMaterial {
        base: StandardMaterial {
            opaque_render_method: OpaqueRendererMethod::Forward,
            ..default()
        },
        extension: ToonLighting {
            shadow: shadow.extend(1.0),
            midtone: midtone.extend(1.0),
            highlight: highlight.extend(1.0),
        },
    }
}
