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
    #[uniform(100)]
    stone: UVec4,
    #[uniform(100)]
    stone_rim: Vec4,
    #[uniform(100)]
    outline: u32,
}

#[derive(Clone, Copy)]
pub(crate) enum ActorOutline {
    Player = 1,
    Enemy = 2,
}

impl MaterialExtension for ToonLighting {
    fn fragment_shader() -> ShaderRef {
        "embedded://isometric/rendering/shaders/toon.wesl".into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        "embedded://isometric/rendering/shaders/toon_prepass.wesl".into()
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
            stone: UVec4::ZERO,
            stone_rim: Vec4::ZERO,
            outline: 3,
        },
    }
}

pub(crate) fn stone_material(ramp: ToonRamp, seed: u32) -> ToonMaterial {
    let mut material = toon_material(ramp);
    material.extension.stone = UVec4::new(1, seed, 0, 0);
    material.extension.stone_rim = ramp.stone_rim().extend(1.0);
    material
}

pub(crate) fn actor_material(ramp: ToonRamp, outline: ActorOutline) -> ToonMaterial {
    let mut material = toon_material(ramp);
    material.extension.outline = outline as u32;
    material
}
