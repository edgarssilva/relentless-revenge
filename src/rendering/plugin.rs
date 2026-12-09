use bevy::{
    app::{App, First, Plugin, PostUpdate, Startup, Update},
    asset::{embedded_asset, AssetEventSystems, Assets},
    camera::{
        visibility::RenderLayers, Camera, Camera2d, Camera3d, OrthographicProjection, Projection,
        RenderTarget, ScalingMode,
    },
    core_pipeline::{
        prepass::{DepthPrepass, NormalPrepass},
        schedule::Core3d,
        Core3dSystems,
    },
    ecs::{
        component::Component,
        hierarchy::ChildOf,
        query::{Changed, With, Without},
        resource::Resource,
        schedule::IntoScheduleConfigs,
        system::{Commands, Query, Res, ResMut},
    },
    image::{Image, ImageSampler},
    input::{keyboard::KeyCode, ButtonInput},
    math::{Vec2, Vec3},
    mesh::{Mesh, Mesh2d},
    pbr::MaterialPlugin,
    render::{
        extract_component::{ExtractComponentPlugin, UniformComponentPlugin},
        render_resource::TextureFormat,
        view::{DebandDither, Msaa},
        RenderApp, RenderStartup,
    },
    shader::load_shader_library,
    shape::Rectangle,
    sprite_render::{Material2dPlugin, MeshMaterial2d},
    transform::{components::Transform, TransformSystems},
    utils::default,
    window::{PrimaryWindow, Window},
};

use crate::{
    helper::IsometricCameraFollow,
    rendering::pipeline::{
        init_post_process_pipeline, pixel_post_process_system, PixelPostProcessSettings,
    },
};

use super::{
    canvas::{
        grounded_visual_offset, snap_translation, PixelCanvas, PixelSnappedVisual, GUARD_TEXELS,
    },
    palette::prepare_palette,
    toon::{ToonMaterial, KEY_LIGHT_POSITION},
};

const TARGET_WIDTH: u32 = 480;
const TARGET_HEIGHT: u32 = 270;
const CAMERA_NEAR: f32 = -1000.0;
const CAMERA_FAR: f32 = 1000.0;

#[derive(Component, Default)]
struct PixelWorldCamera {
    unsnapped_translation: Option<Vec3>,
}

#[derive(Resource)]
pub struct PixelCamera {
    pub target_width: u32,
    pub target_height: u32,

    pub world_layer: RenderLayers,
    pub camera_layer: RenderLayers,
}

#[derive(Component)]
struct PixelCanvasQuad;

pub struct PixelRenderPlugin;

impl Plugin for PixelRenderPlugin {
    fn build(&self, app: &mut App) {
        load_shader_library!(app, "shaders/palette.wesl");
        embedded_asset!(app, "shaders/post_processing.wesl");
        embedded_asset!(app, "shaders/canvas.wesl");
        embedded_asset!(app, "shaders/toon.wesl");
        app.insert_resource(PixelCamera {
            target_width: TARGET_WIDTH,
            target_height: TARGET_HEIGHT,
            world_layer: RenderLayers::layer(0),
            camera_layer: RenderLayers::layer(1),
        })
        .add_systems(Startup, setup_pixel_camera)
        .add_systems(First, restore_camera_translation)
        .add_systems(
            PostUpdate,
            (
                snap_camera_and_update_canvas.before(AssetEventSystems),
                snap_visual_children,
            )
                .before(TransformSystems::Propagate),
        )
        .add_systems(Update, (on_window_resize, toggle_pixel_style))
        .add_plugins((
            Material2dPlugin::<PixelCanvas>::default(),
            MaterialPlugin::<ToonMaterial>::default(),
            ExtractComponentPlugin::<PixelPostProcessSettings>::default(),
            UniformComponentPlugin::<PixelPostProcessSettings>::default(),
        ));

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };

        render_app.add_systems(RenderStartup, init_post_process_pipeline);
        render_app.add_systems(
            Core3d,
            pixel_post_process_system.in_set(Core3dSystems::PostProcess),
        );
    }
}

fn setup_pixel_camera(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    pixel_camera: Res<PixelCamera>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut canvases: ResMut<Assets<PixelCanvas>>,
) {
    let mut image = Image::new_target_texture(
        pixel_camera.target_width + 2 * GUARD_TEXELS,
        pixel_camera.target_height + 2 * GUARD_TEXELS,
        TextureFormat::Rgba8UnormSrgb,
        None,
    );
    image.sampler = ImageSampler::nearest();
    let image_handle = images.add(image);

    commands.spawn((
        IsometricCameraFollow {
            offset: Vec3::new(10.0, -10.0, 10.0),
            smoothness: 9.0,
        },
        Camera {
            order: -1,
            ..default()
        },
        RenderTarget::Image(image_handle.clone().into()),
        pixel_camera.world_layer.clone(),
        PixelWorldCamera::default(),
        DepthPrepass,
        NormalPrepass,
        Msaa::Off,
        DebandDither::Disabled,
        Camera3d::default(),
        Projection::Orthographic(OrthographicProjection {
            scale: 0.4,
            scaling_mode: ScalingMode::WindowSize,
            near: CAMERA_NEAR,
            far: CAMERA_FAR,
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_xyz(100.0, -100.0, 100.0).looking_at(Vec3::new(0.0, 0.0, 0.0), Vec3::Z),
        PixelPostProcessSettings {
            depth_range: CAMERA_FAR - CAMERA_NEAR,
            depth_edge_threshold: 1.25,
            normal_edge_threshold: 0.18,
            highlight_strength: 0.12,
            shadow_strength: 0.10,
            enabled: 1,
            edge_light: KEY_LIGHT_POSITION.normalize(),
            palette: prepare_palette(),
        },
    ));

    commands.spawn((
        PixelCanvasQuad,
        Mesh2d(meshes.add(Rectangle::new(1.0, 1.0))),
        MeshMaterial2d(canvases.add(PixelCanvas {
            crop: Vec3::new(0.0, 0.0, GUARD_TEXELS as f32),
            image: image_handle,
        })),
        Transform::default(),
        pixel_camera.camera_layer.clone(),
    ));

    commands.spawn((Camera2d::default(), pixel_camera.camera_layer.clone()));
}

fn on_window_resize(
    mut canvas: Query<&mut Transform, With<PixelCanvasQuad>>,
    windows: Query<&Window, (With<PrimaryWindow>, Changed<Window>)>,
    pixel_camera: Res<PixelCamera>,
) {
    if let (Ok(window), Ok(mut canvas)) = (windows.single(), canvas.single_mut()) {
        let viewport = Vec2::new(
            window.physical_width() as f32,
            window.physical_height() as f32,
        );
        if viewport.min_element() == 0.0 {
            return;
        }

        let target = Vec2::new(
            pixel_camera.target_width as f32,
            pixel_camera.target_height as f32,
        );
        let fit = (viewport / target).min_element();
        let scale = if fit >= 1.0 { fit.floor() } else { fit };
        let size = target * scale;
        let logical_size = size / window.scale_factor();
        canvas.scale = logical_size.extend(1.0);

        // Align the canvas to physical pixel boundaries on odd-sized windows.
        let margin = (viewport - size) * 0.5;
        let alignment = (margin.round() - margin) / window.scale_factor();
        canvas.translation = Vec3::new(alignment.x, -alignment.y, 0.0);
    }
}

fn toggle_pixel_style(
    keys: Res<ButtonInput<KeyCode>>,
    mut style: Query<&mut PixelPostProcessSettings, With<PixelWorldCamera>>,
) {
    if keys.just_pressed(KeyCode::F1) {
        if let Ok(mut style) = style.single_mut() {
            style.enabled ^= 1;
        }
    }
}

fn restore_camera_translation(mut camera: Query<(&mut Transform, &mut PixelWorldCamera)>) {
    if let Ok((mut transform, mut camera)) = camera.single_mut() {
        if let Some(translation) = camera.unsnapped_translation.take() {
            transform.translation = translation;
        }
    }
}

fn snap_camera_and_update_canvas(
    mut camera: Query<(&mut Transform, &Projection, &mut PixelWorldCamera)>,
    canvas: Query<&MeshMaterial2d<PixelCanvas>, With<PixelCanvasQuad>>,
    mut materials: ResMut<Assets<PixelCanvas>>,
) {
    let (Ok((mut transform, projection, mut camera)), Ok(canvas)) =
        (camera.single_mut(), canvas.single())
    else {
        return;
    };
    let Projection::Orthographic(projection) = projection else {
        return;
    };

    // Camera follow and shake work in continuous space. Snap only the pose sent to rendering.
    let translation = transform.translation;
    let (snapped, offset) = snap_translation(translation, transform.rotation, projection.scale);
    camera.unsnapped_translation = Some(translation);
    transform.translation = snapped;

    let crop = offset.extend(GUARD_TEXELS as f32);
    if let Some(mut material) = materials.get_mut(&canvas.0) {
        if material.crop != crop {
            material.crop = crop;
        }
    }
}

fn snap_visual_children(
    camera: Query<(&Transform, &Projection), (With<PixelWorldCamera>, Without<PixelSnappedVisual>)>,
    parents: Query<&Transform, Without<PixelSnappedVisual>>,
    mut visuals: Query<(&ChildOf, &mut Transform), With<PixelSnappedVisual>>,
) {
    let Ok((camera, Projection::Orthographic(projection))) = camera.single() else {
        return;
    };

    for (child_of, mut visual) in &mut visuals {
        let Ok(parent) = parents.get(child_of.parent()) else {
            continue;
        };
        let offset = grounded_visual_offset(parent.translation, camera.rotation, projection.scale);
        // Only the child mesh moves on the texel grid. The parent still drives gameplay and follow.
        let snapped_local = parent.compute_affine().inverse().transform_vector3(offset);
        if visual.translation != snapped_local {
            visual.translation = snapped_local;
        }
    }
}
