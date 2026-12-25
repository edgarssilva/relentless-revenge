use bevy::{prelude::*, render::render_resource::AsBindGroup, shader::ShaderRef};

use crate::layers::effect_order;

pub(super) struct FlipRingPlugin;

impl Plugin for FlipRingPlugin {
    fn build(&self, app: &mut App) {
        bevy::asset::embedded_asset!(app, "shaders/ring.wesl");
        app.add_plugins(MaterialPlugin::<BrushRing>::default());
    }
}

/// The ring under a flip landing, with lightning over the floor. Violet in Revenge.
#[derive(Asset, AsBindGroup, Clone, TypePath)]
pub(crate) struct BrushRing {
    // Start time, how long it lives, power, seed.
    #[uniform(0)]
    pub ring: Vec4,
}

impl Material for BrushRing {
    fn fragment_shader() -> ShaderRef {
        "embedded://isometric/rendering/shaders/ring.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn depth_bias(&self) -> f32 {
        effect_order::GROUND_RING
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}
