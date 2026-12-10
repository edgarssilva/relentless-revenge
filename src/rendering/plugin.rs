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
        change_detection::{DetectChanges, Ref},
        component::Component,
        hierarchy::ChildOf,
        message::MessageReader,
        query::{With, Without},
        resource::Resource,
        schedule::IntoScheduleConfigs,
        system::{Commands, Query, Res, ResMut},
    },
    image::{Image, ImageSampler},
    input::{keyboard::KeyCode, ButtonInput},
    math::{UVec2, Vec2, Vec3, Vec4},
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
    time::Time,
    transform::{components::{GlobalTransform, Transform}, TransformSystems},
    ui::IsDefaultUiCamera,
    utils::default,
    window::{PrimaryWindow, Window},
};

use crate::{
    enemy::Knockup,
    floor::{FloorResource, SpawnFloorEntitiesMessage},
    pickup::setup_pickups,
    helper::IsometricCameraFollow,
    layers::world_z,
    player::RogueAsset,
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

// The first preset is used at startup. F3 cycles in this order.
const PIXEL_RESOLUTIONS: [UVec2; 3] = [
    UVec2::new(854, 480),
    UVec2::new(480, 270),
    UVec2::new(576, 324),
];
const VIEW_WIDTH: f32 = 192.0;
const CAMERA_NEAR: f32 = -1000.0;
const CAMERA_FAR: f32 = 1000.0;

#[derive(Component, Default)]
struct PixelWorldCamera {
    unsnapped_translation: Option<Vec3>,
}

#[derive(Resource)]
struct PixelCamera {
    resolution_index: usize,
    world_layer: RenderLayers,
    camera_layer: RenderLayers,
}

impl PixelCamera {
    fn resolution(&self) -> UVec2 {
        PIXEL_RESOLUTIONS[self.resolution_index]
    }
}

#[derive(Component)]
struct PixelCanvasQuad;

pub struct PixelRenderPlugin;

impl Plugin for PixelRenderPlugin {
    fn build(&self, app: &mut App) {
        load_shader_library!(app, "shaders/palette.wesl");
        load_shader_library!(app, "shaders/exit_light.wesl");
        load_shader_library!(app, "shaders/entrance_ruins.wesl");
        embedded_asset!(app, "shaders/post_processing.wesl");
        embedded_asset!(app, "shaders/canvas.wesl");
        load_shader_library!(app, "shaders/toon_ramp.wesl");
        embedded_asset!(app, "shaders/toon.wesl");
        embedded_asset!(app, "shaders/pickup_orb.wesl");
        embedded_asset!(app, "shaders/toon_prepass.wesl");
        app.insert_resource(PixelCamera {
            resolution_index: 0,
            world_layer: RenderLayers::layer(0),
            camera_layer: RenderLayers::layer(1),
        })
        .add_systems(Startup, (setup_pixel_camera, setup_pickups))
        .add_systems(First, restore_camera_translation)
        .add_systems(
            PostUpdate,
            (
                snap_camera_and_update_canvas.before(AssetEventSystems),
                snap_visual_children,
                update_floor_rendering,
            )
                .before(TransformSystems::Propagate),
        )
        .add_systems(
            PostUpdate,
            update_player_shadow.after(TransformSystems::Propagate),
        )
        .add_systems(Update, (toggle_pixel_density, fit_pixel_canvas).chain())
        .add_systems(Update, toggle_pixel_style)
        .add_plugins((
            Material2dPlugin::<PixelCanvas>::default(),
            MaterialPlugin::<ToonMaterial>::default(),
            MaterialPlugin::<super::OrbMaterial>::default(),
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
    let image_handle = images.add(pixel_target(pixel_camera.resolution()));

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
            scale: world_units_per_texel(pixel_camera.resolution()),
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
            exit_light: Vec4::ZERO,
            ruins: Vec4::ZERO,
            player_shadow: Vec4::ZERO,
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

    commands.spawn((
        Camera2d::default(),
        IsDefaultUiCamera,
        pixel_camera.camera_layer.clone(),
    ));
}

fn pixel_target(resolution: UVec2) -> Image {
    let mut image = Image::new_target_texture(
        resolution.x + 2 * GUARD_TEXELS,
        resolution.y + 2 * GUARD_TEXELS,
        TextureFormat::Rgba8UnormSrgb,
        None,
    );
    image.sampler = ImageSampler::nearest();
    image
}

fn world_units_per_texel(resolution: UVec2) -> f32 {
    // Scale from the visible crop so changing density keeps the same world framing.
    VIEW_WIDTH / resolution.x as f32
}

fn toggle_pixel_density(
    keys: Res<ButtonInput<KeyCode>>,
    mut pixel_camera: ResMut<PixelCamera>,
    mut camera: Query<(&mut RenderTarget, &mut Projection), With<PixelWorldCamera>>,
    canvas: Query<&MeshMaterial2d<PixelCanvas>, With<PixelCanvasQuad>>,
    mut canvases: ResMut<Assets<PixelCanvas>>,
    mut images: ResMut<Assets<Image>>,
) {
    if !keys.just_pressed(KeyCode::F3) {
        return;
    }
    let (Ok((mut target, mut projection)), Ok(canvas)) = (camera.single_mut(), canvas.single())
    else {
        return;
    };
    let Projection::Orthographic(projection) = projection.as_mut() else {
        return;
    };
    let Some(mut canvas) = canvases.get_mut(&canvas.0) else {
        return;
    };

    let next_index = (pixel_camera.resolution_index + 1) % PIXEL_RESOLUTIONS.len();
    let resolution = PIXEL_RESOLUTIONS[next_index];
    let image = images.add(pixel_target(resolution));
    *target = RenderTarget::Image(image.clone().into());
    canvas.image = image;
    projection.scale = world_units_per_texel(resolution);
    pixel_camera.resolution_index = next_index;
}

fn fit_pixel_canvas(
    mut canvas: Query<&mut Transform, With<PixelCanvasQuad>>,
    windows: Query<Ref<Window>, With<PrimaryWindow>>,
    pixel_camera: Res<PixelCamera>,
) {
    if let (Ok(window), Ok(mut canvas)) = (windows.single(), canvas.single_mut()) {
        if !window.is_changed() && !pixel_camera.is_changed() {
            return;
        }
        let viewport = Vec2::new(
            window.physical_width() as f32,
            window.physical_height() as f32,
        );
        if viewport.min_element() == 0.0 {
            return;
        }

        let target = pixel_camera.resolution().as_vec2();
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
    parents: Query<(&Transform, Option<&Knockup>), Without<PixelSnappedVisual>>,
    mut visuals: Query<(&ChildOf, &mut Transform), With<PixelSnappedVisual>>,
) {
    let Ok((camera, Projection::Orthographic(projection))) = camera.single() else {
        return;
    };

    for (child_of, mut visual) in &mut visuals {
        let Ok((parent, knockup)) = parents.get(child_of.parent()) else {
            continue;
        };
        let lift = Vec3::Z * knockup.map_or(0.0, Knockup::height);
        let offset = lift
            + grounded_visual_offset(parent.translation + lift, camera.rotation, projection.scale);
        // Only the child mesh moves on the texel grid. The parent still drives gameplay and follow.
        let snapped_local = parent.compute_affine().inverse().transform_vector3(offset);
        if visual.translation != snapped_local {
            visual.translation = snapped_local;
        }
    }
}

fn update_floor_rendering(
    mut floors: MessageReader<SpawnFloorEntitiesMessage>,
    floor: Res<FloorResource>,
    time: Res<Time>,
    mut camera: Query<&mut PixelPostProcessSettings, With<PixelWorldCamera>>,
) {
    let Ok(mut style) = camera.single_mut() else {
        return;
    };
    if let Some(spawn) = floors.read().last() {
        style.exit_light = spawn.portal_pos.extend(world_z::MAP).extend(1.0);
        style.ruins = floor
            .domain
            .as_ref()
            .filter(|domain| domain.name == "Entrance")
            .map_or(Vec4::ZERO, |_| spawn.player_pos.extend(world_z::MAP).extend(1.0));
    }
    if style.ruins.w > 0.0 {
        style.ruins.w = time.elapsed_secs() + 1.0;
    }
}

fn update_player_shadow(
    player: Query<&GlobalTransform, With<RogueAsset>>,
    mut camera: Query<&mut PixelPostProcessSettings, With<PixelWorldCamera>>,
) {
    if let Ok(mut style) = camera.single_mut() {
        style.player_shadow = player.single().map_or(Vec4::ZERO, |model| {
            let position = model.translation();
            let lift = (position.z - world_z::MAP).max(0.0);
            position.truncate().extend(world_z::MAP).extend(1.0 + lift)
        });
    }
}
