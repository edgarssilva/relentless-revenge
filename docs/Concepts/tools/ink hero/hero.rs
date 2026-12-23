//! Prototype: the hero skips the pixel pass. A second camera draws only him at
//! screen resolution, and this quad inks his outline over the pixel world.
use bevy::{
    asset::embedded_asset,
    camera::{visibility::RenderLayers, RenderTarget},
    core_pipeline::tonemapping::DebandDither,
    prelude::*,
    render::render_resource::{AsBindGroup, Extent3d, TextureFormat},
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dPlugin},
};

use super::plugin::VIEW_WIDTH;

/// Only the hero camera sees this layer. The key light must include it.
pub(crate) const HERO_LAYER: usize = 2;

#[derive(Component)]
pub(super) struct HeroCamera;

#[derive(Component)]
pub(super) struct HeroQuad;

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub(super) struct HeroCanvas {
    // Crop of the pixel canvas in xy, guard in z, seconds in w.
    #[uniform(0)]
    pub crop: Vec4,
    // Eye position in hero pixels, head size in pixels, visibility.
    #[uniform(0)]
    pub eye: Vec4,
    // Eye streak direction in head units, storm strength in z.
    #[uniform(0)]
    pub streak: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub hero: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub world: Handle<Image>,
}

impl Material2d for HeroCanvas {
    fn fragment_shader() -> ShaderRef {
        "embedded://isometric/rendering/shaders/hero.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

pub(super) fn register(app: &mut App) {
    embedded_asset!(app, "shaders/hero.wesl");
    app.add_plugins(Material2dPlugin::<HeroCanvas>::default());
}

pub(super) fn target(size: UVec2) -> Image {
    Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None)
}

pub(super) fn camera(image: Handle<Image>, size: UVec2, transform: Transform, near: f32, far: f32) -> impl Bundle {
    (
        HeroCamera,
        Camera {
            order: -2,
            clear_color: ClearColorConfig::Custom(Color::NONE),
            ..default()
        },
        RenderTarget::Image(image.into()),
        RenderLayers::layer(HERO_LAYER),
        Msaa::Sample4,
        DebandDither::Disabled,
        Camera3d::default(),
        Projection::Orthographic(OrthographicProjection {
            scale: VIEW_WIDTH / size.x as f32,
            near,
            far,
            ..OrthographicProjection::default_3d()
        }),
        transform,
    )
}

/// Match the picture to the pixels the canvas really covers on screen.
pub(super) fn fit(
    size: UVec2,
    images: &mut Assets<Image>,
    materials: &Assets<HeroCanvas>,
    quad: &MeshMaterial2d<HeroCanvas>,
    projection: &mut Projection,
) {
    let Some(material) = materials.get(&quad.0) else { return };
    if let Some(mut image) = images.get_mut(&material.hero) {
        if image.size() != size {
            image.resize(Extent3d { width: size.x, height: size.y, depth_or_array_layers: 1 });
        }
    }
    if let Projection::Orthographic(projection) = projection {
        projection.scale = VIEW_WIDTH / size.x as f32;
    }
}
