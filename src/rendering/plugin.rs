use bevy::{
    app::{App, First, Plugin, PostUpdate, Startup, Update},
    asset::{embedded_asset, AssetEventSystems, Assets},
    camera::{
        visibility::RenderLayers, Camera, Camera2d, Camera3d, OrthographicProjection, Projection,
        RenderTarget, ScalingMode,
    },
    core_pipeline::{
        core_3d::{main_opaque_pass_3d, main_transparent_pass_3d},
        prepass::{DepthPrepass, NormalPrepass},
        schedule::Core3d,
        tonemapping::tonemapping,
        Core3dSystems,
    },
    ecs::{
        change_detection::{DetectChanges, Ref},
        component::Component,
        entity::Entity,
        hierarchy::ChildOf,
        message::MessageReader,
        query::{Has, With, Without},
        resource::Resource,
        schedule::IntoScheduleConfigs,
        system::{Commands, Local, Query, Res, ResMut},
    },
    image::{Image, ImageSampler},
    input::{keyboard::KeyCode, ButtonInput},
    math::{UVec2, Vec2, Vec3, Vec4, Vec4Swizzles},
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
    helper::{IsometricCameraFollow, Shake},
    layers::world_z,
    manifest::floor::{DomainManifest, EnemyPalette},
    map::generation::{GroundPatch, MapResource, MAP_HEIGHT, TILE_SIZE},
    player::{Player, HeroAsset},
    stats::Revenge,
    rendering::pipeline::{
        init_post_process_pipeline, overlay_pass, surface_pass, PixelPostProcessSettings,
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
const PIXEL_RESOLUTIONS: [UVec2; 4] = [
    UVec2::new(640, 360),
    UVec2::new(960, 540),
    UVec2::new(480, 270),
    UVec2::new(1920, 1080),
];
pub(super) const VIEW_WIDTH: f32 = 192.0;
const CAMERA_NEAR: f32 = -1000.0;
const CAMERA_FAR: f32 = 1000.0;

#[derive(Component, Default)]
pub(super) struct PixelWorldCamera {
    unsnapped_translation: Option<Vec3>,
}

#[derive(Resource)]
pub(super) struct PixelCamera {
    resolution_index: usize,
    world_layer: RenderLayers,
    camera_layer: RenderLayers,
}

impl PixelCamera {
    pub(super) fn resolution(&self) -> UVec2 {
        PIXEL_RESOLUTIONS[self.resolution_index]
    }

    #[cfg(test)]
    pub(super) fn for_tests() -> Self {
        Self {
            resolution_index: 0,
            world_layer: RenderLayers::layer(0),
            camera_layer: RenderLayers::layer(1),
        }
    }
}

#[derive(Component)]
pub(super) struct PixelCanvasQuad;

pub struct PixelRenderPlugin;

impl Plugin for PixelRenderPlugin {
    fn build(&self, app: &mut App) {
        super::repaint::register(app);
        load_shader_library!(app, "shaders/palette.wesl");
        load_shader_library!(app, "shaders/exit_light.wesl");
        load_shader_library!(app, "shaders/portal.wesl");
        load_shader_library!(app, "shaders/descent.wesl");
        load_shader_library!(app, "shaders/electricity.wesl");
        load_shader_library!(app, "shaders/eye.wesl");
        load_shader_library!(app, "shaders/entrance_ruins.wesl");
        embedded_asset!(app, "shaders/post_processing.wesl");
        embedded_asset!(app, "shaders/overlay.wesl");
        embedded_asset!(app, "shaders/canvas.wesl");
        load_shader_library!(app, "shaders/toon_ramp.wesl");
        load_shader_library!(app, "shaders/stone_surface.wesl");
        load_shader_library!(app, "shaders/scene.wesl");
        load_shader_library!(app, "shaders/pixel_lights.wesl");
        load_shader_library!(app, "shaders/liquid.wesl");
        load_shader_library!(app, "shaders/inverted_crown.wesl");
        load_shader_library!(app, "shaders/outlines.wesl");
        load_shader_library!(app, "shaders/dagger_glow.wesl");
        load_shader_library!(app, "shaders/level_light.wesl");
        load_shader_library!(app, "shaders/ground.wesl");
        load_shader_library!(app, "shaders/smoke_body.wesl");
        load_shader_library!(app, "shaders/shock.wesl");
        load_shader_library!(app, "shaders/ambient_occlusion.wesl");
        load_shader_library!(app, "shaders/contact_shadows.wesl");
        embedded_asset!(app, "shaders/toon.wesl");
        embedded_asset!(app, "shaders/toon_prepass.wesl");
        super::hud::register(app);
        super::feedback::register(app);
        super::smoke::register(app);
        super::smoke_form::register(app);
        super::orb::register(app);
        super::level_up::register(app);
        super::daggers::register(app);
        super::cape::register(app);
        app.insert_resource(PixelCamera {
            resolution_index: 0,
            world_layer: RenderLayers::layer(0),
            camera_layer: RenderLayers::layer(1),
        })
        .add_systems(Startup, setup_pixel_camera)
        .add_systems(First, restore_camera_translation)
        .add_systems(
            PostUpdate,
            (
                super::cinematic::direct_camera
                    .before(snap_camera_and_update_canvas)
                    .before(snap_visual_children)
                    .run_if(bevy::prelude::in_state(crate::GameState::InGame)),
                snap_camera_and_update_canvas.before(AssetEventSystems),
                snap_visual_children,
                super::blades::face_camera
                    .after(bevy::app::AnimationSystems)
                    .after(snap_visual_children),
                (update_floor_rendering, super::lights::spawn_particles, super::lights::drift).chain(),
                super::shock::break_out,
            )
                .before(TransformSystems::Propagate),
        )
        .add_systems(
            PostUpdate,
            (update_player_effects, super::lights::collect).after(TransformSystems::Propagate),
        )
        .add_systems(Update, (toggle_pixel_density, fit_pixel_canvas).chain())
        .add_systems(Update, toggle_pixel_style)
        .add_systems(
            Update,
            (super::health_bars::spawn_bars, super::health_bars::update_bars)
                .chain()
                .after(fit_pixel_canvas)
                .after(crate::game_states::ingame::InGameSet::Post),
        )
        .add_plugins((
            super::contact_shadows::ContactShadowPlugin,
            super::flip_ring::FlipRingPlugin,
            super::impact::ImpactPlugin,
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
            (
                surface_pass
                    .after(main_opaque_pass_3d)
                    .before(main_transparent_pass_3d)
                    .in_set(Core3dSystems::MainPass),
                overlay_pass
                    .before(tonemapping)
                    .in_set(Core3dSystems::PostProcess),
            ),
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
        Shake::default(),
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
            guard_texels: GUARD_TEXELS as f32,
            entrance_floor: 0,
            edge_light: KEY_LIGHT_POSITION.normalize(),
            abyss: 0,
            kiln_heat: 0.0,
            tide: 0.0,
            ripples: [Vec4::ZERO; 2],
            exit_light: Vec4::ZERO,
            portal: Vec4::ZERO,
            ruins: Vec4::ZERO,
            player_shadow: Vec4::ZERO,
            electricity: Vec2::ZERO,
            ground_strike: Vec4::ZERO,
            shaft: Vec3::ZERO,
            shaft_region: 0,
            dust_frame: 0.,
            discharge: 0.,
            departure: 0,
            channel: 0.,
            channel_hand: Vec4::ZERO,
            eye: Vec4::ZERO,
            eye_axis: Vec4::ZERO,
            right_eye: Vec4::ZERO,
            right_eye_axis: Vec4::ZERO,
            daggers: [Vec4::ZERO; 4],
            level_light: Vec4::W,
            smoke_feet: Vec4::ZERO,
            smoke_now: Vec4::ZERO,
            shock: Vec4::ZERO,
            light_count: 0,
            lights: default(),
            palette: prepare_palette(),
        },
    ));

    commands.spawn((
        PixelCanvasQuad,
        Mesh2d(meshes.add(Rectangle::new(1.0, 1.0))),
        MeshMaterial2d(canvases.add(PixelCanvas {
            crop: Vec3::new(0.0, 0.0, GUARD_TEXELS as f32),
            border: Vec4::ZERO,
            bars: Vec3::Y,
            menu: Vec2::ZERO,
            image: image_handle,
        })),
        Transform::default(),
        pixel_camera.camera_layer.clone(),
    ));

    commands.spawn((
        Camera2d,
        // The canvas is one flat picture, and this costs a phone a lot.
        #[cfg(target_os = "android")]
        Msaa::Off,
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

pub(super) fn world_units_per_texel(resolution: UVec2) -> f32 {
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

pub(super) fn fit_pixel_canvas(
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

pub(super) fn snap_camera_and_update_canvas(
    time: Res<Time>,
    mut camera: Query<(&mut Transform, &Projection, &mut PixelWorldCamera, &mut Shake)>,
    canvas: Query<&MeshMaterial2d<PixelCanvas>, With<PixelCanvasQuad>>,
    mut materials: ResMut<Assets<PixelCanvas>>,
) {
    let (Ok((mut transform, projection, mut camera, mut shake)), Ok(canvas)) =
        (camera.single_mut(), canvas.single())
    else {
        return;
    };
    let Projection::Orthographic(projection) = projection else {
        return;
    };

    // Restore the unshaken follow position next frame so impacts never cause drift.
    let translation = transform.translation;
    let shaken = translation + transform.rotation * shake.offset().extend(0.0);
    shake.advance(time.delta_secs());
    let (snapped, offset) = snap_translation(shaken, transform.rotation, projection.scale);
    camera.unsnapped_translation = Some(translation);
    transform.translation = snapped;

    let crop = offset.extend(GUARD_TEXELS as f32);
    if let Some(mut material) = materials.get_mut(&canvas.0) {
        if material.crop != crop {
            material.crop = crop;
        }
    }
}

pub(super) fn snap_visual_children(
    camera: Query<(&Transform, &Projection), (With<PixelWorldCamera>, Without<PixelSnappedVisual>)>,
    parents: Query<(&Transform, Option<&Knockup>, Has<Player>), Without<PixelSnappedVisual>>,
    mut visuals: Query<(&ChildOf, &mut Transform), With<PixelSnappedVisual>>,
) {
    let Ok((camera, Projection::Orthographic(projection))) = camera.single() else {
        return;
    };

    for (child_of, mut visual) in &mut visuals {
        let Ok((parent, knockup, player)) = parents.get(child_of.parent()) else {
            continue;
        };
        let lift = Vec3::Z * knockup.map_or(0.0, Knockup::height);
        let mut offset = lift
            + grounded_visual_offset(parent.translation + lift, camera.rotation, projection.scale);
        // Keep the rim in front of the diver, but don't let the sinking tiles
        // cross the silhouette again. Orthographic depth leaves screen XY intact.
        let underside = world_z::MAP - MAP_HEIGHT - 4.;
        if player && parent.translation.z < underside {
            let eye = camera.rotation * Vec3::Z;
            offset += eye * ((underside - parent.translation.z) / eye.z.max(0.1));
        }
        // Only the child mesh moves on the texel grid. The parent still drives gameplay and follow.
        let snapped_local = parent.compute_affine().inverse().transform_vector3(offset);
        if visual.translation != snapped_local {
            visual.translation = snapped_local;
        }
    }
}

fn update_floor_rendering(
    director: Res<super::cinematic::Director>,
    settings: Res<super::cinematic::TransitionSettings>,
    portal: Res<crate::map::walkable::PortalProgress>,
    keys: Res<ButtonInput<KeyCode>>,
    mut design: Local<u8>,
    mut floors: MessageReader<SpawnFloorEntitiesMessage>,
    floor: Res<FloorResource>,
    domains: Option<Res<DomainManifest>>,
    time: Res<Time>,
    mut camera: Query<&mut PixelPostProcessSettings, With<PixelWorldCamera>>,
) {
    let Ok(mut style) = camera.single_mut() else {
        return;
    };
    style.dust_frame = director.landing_dust();
    style.discharge = director.discharge();
    style.channel = director.channel();
    style.shaft = director.shaft().extend(if director.quick_wipe() { 1. } else { 0. });
    if let Some(spawn) = floors.read().last() {
        style.exit_light = spawn.portal_pos.extend(world_z::MAP).extend(1.0);
        style.entrance_floor = floor.floor;
        style.kiln_heat = spawn.kiln_heat;
        style.tide = domains
            .as_ref()
            .and_then(|domains| domains.spawn_mix(floor.floor))
            .map_or(0.0, |mix| floor.floor.saturating_sub(mix.current.start).min(4) as f32 * 0.25);
        style.ripples = [spawn.player_pos.extend(0.0).extend(0.0); 2];
        style.abyss = match spawn.palette {
            EnemyPalette::Keep => 0,
            EnemyPalette::Choir => 1,
            EnemyPalette::Kiln => 2,
            EnemyPalette::Crown => 3,
            EnemyPalette::Cathedral => 4,
            EnemyPalette::Crypt => 5,
            EnemyPalette::Garden => 6,
        };
        let entrance = floor
            .domain
            .as_ref()
            .is_some_and(|domain| domain.name == "Entrance");
        style.ruins = spawn
            .player_pos
            .extend(world_z::MAP)
            .extend(if entrance { 1.0 } else { 0.0 });
    }
    // The destination loads halfway through the fall. Keep the entrance
    // palette until the shaft has completely scrolled off the screen.
    if style.shaft.x == 0.0 {
        style.shaft_region = portal.theme as u32;
        style.departure = style.abyss;
    }
    if keys.just_pressed(KeyCode::F8) {
        *design = (*design + 1) % 3;
    }
    style.exit_light.w = portal.opening();
    style.portal = Vec4::new(
        (time.elapsed_secs() * settings.effect_fps).floor() / settings.effect_fps,
        *design as f32,
        portal.fraction(),
        if portal.destination.is_some() { crate::map::walkable::PORTAL_RADIUS } else { 0.0 },
    );
    if style.ruins.w > 0.0 {
        style.ruins.w = time.elapsed_secs() + 1.0;
    }
}

#[derive(Default, Clone, Copy)]
enum AuraMode {
    #[default]
    Reactive,
    Sustained,
    Off,
}

impl AuraMode {
    fn intensity(self, revenge: bool) -> f32 {
        match self {
            Self::Off => 0.0,
            // Lightning belongs to his blue blade. It only runs over his body in Revenge.
            _ if revenge => 0.5,
            Self::Sustained => 0.85,
            Self::Reactive => 0.0,
        }
    }
}

// Keep the contact fixed in world space while the stroke redraws above it.
const STRIKE_DURATION: f32 = 0.30;

fn strike_target(map: &MapResource, origin: Vec2, right: Vec2, beat: u32) -> Option<Vec2> {
    let toward = Vec2::new(right.y, -right.x);
    let side = if beat.is_multiple_of(2) { -1.0 } else { 1.0 };
    let reach = 6.0 + (beat.wrapping_mul(7) % 11) as f32 * 0.24;
    for distance in [reach, 4.0] {
        for sign in [side, -side] {
            for forward in [3.8, -2.0] {
                let point = origin + right * (sign * distance) + toward * forward;
                if map.get_tile_at_world_pos(&point).is_some_and(|tile| tile.walkable)
                    && map.clip_player_move(origin, point) == point
                {
                    return Some(point);
                }
            }
        }
    }
    None
}

fn advance_ripples(ripples: &mut [Vec4; 2], feet: Vec4, delta: f32) {
    for ring in ripples.iter_mut() {
        ring.z = (ring.z + delta).min(0.8);
    }
    if feet.w == 0.0 || feet.w > 1.56 {
        return;
    }
    let distance = feet.xy().distance(ripples[0].xy());
    if distance >= 2.4 && ripples[0].z >= 0.12 {
        ripples[1] = ripples[0];
        ripples[0] = feet.xy().extend(0.0).extend(1.0);
    }
}

/// How far his eyes are apart, in the size of the node on his left one.
const BETWEEN_EYES: f32 = 1.46;
/// They are this much bigger in Revenge.
const BURNING_EYES: f32 = 1.5;

/// `side` is one for his left eye and minus one for the right one.
fn eye_anchor(head: &GlobalTransform, camera: &Transform, side: f32) -> (Vec4, Vec4) {
    // The node sits on his left eye and faces +Z with his head. Keep the
    // streak attached through head turns and flips.
    let origin = head.transform_point(Vec3::X * BETWEEN_EYES * (side - 1.) / 2.);
    let scale = head.affine().transform_vector3(Vec3::X).length();
    if scale < 1e-4 {
        return (Vec4::ZERO, Vec4::ZERO);
    }
    let facing = head.rotation() * Vec3::new(0.33 * side, 0., 0.944);
    let visibility = facing.dot(*camera.back());
    if visibility < 0.12 {
        return (Vec4::ZERO, Vec4::ZERO);
    }
    let tip = origin + head.affine().transform_vector3(Vec3::new(1.93 * side, 0.77, -0.12));
    let axis = camera.rotation.inverse() * (tip - origin) / scale;
    (origin.extend(scale), axis.extend(visibility))
}

fn update_player_effects(
    mut mode: Local<AuraMode>,
    mut contact_patch: Local<Option<Entity>>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    map: Res<MapResource>,
    patches: Query<(Entity, &GlobalTransform), With<GroundPatch>>,
    actions: Query<&Revenge, With<Player>>,
    player: Query<&GlobalTransform, With<HeroAsset>>,
    hand: Query<&GlobalTransform, With<crate::player::ChannelHand>>,
    head: Query<&GlobalTransform, With<crate::player::PlayerHead>>,
    mut camera: Query<(&Transform, &mut PixelPostProcessSettings), With<PixelWorldCamera>>,
) {
    if keys.just_pressed(KeyCode::F4) {
        *mode = match *mode {
            AuraMode::Reactive => AuraMode::Sustained,
            AuraMode::Sustained => AuraMode::Off,
            AuraMode::Off => AuraMode::Reactive,
        };
    }
    if let Ok((camera, mut style)) = camera.single_mut() {
        let revenge = actions.single().is_ok_and(|revenge| revenge.active);
        let seconds = (time.elapsed_secs_f64() % 1024.0) as f32;
        style.channel_hand = hand.single().map_or(Vec4::ZERO, |wrist| {
            wrist.translation().extend(1.)
        });
        let eye = |side| {
            head.single()
                .map_or((Vec4::ZERO, Vec4::ZERO), |head| eye_anchor(head, camera, side))
        };
        (style.eye, style.eye_axis) = eye(1.);
        // The right one only burns in Revenge.
        (style.right_eye, style.right_eye_axis) = if revenge { eye(-1.) } else { default() };
        if revenge {
            style.eye.w *= BURNING_EYES;
            style.right_eye.w *= BURNING_EYES;
        }
        let surface = if style.portal.z > 0. || style.discharge > 0. {
            0.
        } else {
            (1. - style.shaft.x * 4.).max(0.)
        };
        style.electricity = Vec2::new(seconds, surface * mode.intensity(revenge));
        style.player_shadow = player.single().map_or(Vec4::ZERO, |model| {
            let position = model.translation();
            let lift = (position.z - world_z::MAP).max(0.0);
            position.truncate().extend(world_z::MAP).extend(1.0 + lift)
        });
        if style.abyss == 1 {
            let feet = style.player_shadow;
            advance_ripples(&mut style.ripples, feet, time.delta_secs());
        }
        if style.enabled == 0 || style.electricity.y == 0.0 || style.player_shadow.w == 0.0 {
            style.ground_strike = Vec4::ZERO;
            return;
        }

        let origin = style.player_shadow.xy();
        let mut point = style.ground_strike.xy();
        let mut age = style.ground_strike.w + time.delta_secs();
        if style.ground_strike.w == 0.0 || age >= STRIKE_DURATION || map.is_changed()
            || origin.distance_squared(point) > 14.0 * 14.0
        {
            let right = (camera.rotation * Vec3::X).truncate().normalize_or_zero();
            let beat = (seconds / STRIKE_DURATION) as u32;
            let Some(target) = strike_target(&map, origin, right, beat) else {
                style.ground_strike = Vec4::ZERO;
                return;
            };
            point = target;
            age = f32::EPSILON;
            // Find the slab once per strike, then follow its shockwave displacement.
            *contact_patch = patches.iter().find_map(|(entity, patch)| {
                let offset = patch.translation().truncate() - point;
                (offset.abs().max_element() <= TILE_SIZE * 0.25).then_some(entity)
            });
        }
        let z = contact_patch
            .and_then(|entity| patches.get(entity).ok())
            .map_or(world_z::MAP, |(_, patch)| patch.translation().z + MAP_HEIGHT * 0.5);
        style.ground_strike = point.extend(z).extend(age);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eye_follows_the_head_and_disappears_from_behind() {
        let camera = Transform::IDENTITY;
        let head = Transform::from_xyz(2., -4., 7.).with_scale(Vec3::splat(1.25));
        let (origin, stroke) = eye_anchor(&GlobalTransform::from(head), &camera, 1.);
        assert!(origin.truncate().abs_diff_eq(head.translation, 1e-5));
        assert_eq!(origin.w, 1.25);
        assert!(stroke.x > 0. && stroke.y > 0.);

        let back = head.with_rotation(bevy::math::Quat::from_rotation_y(std::f32::consts::PI));
        for hidden in [back, head.with_scale(Vec3::ZERO)] {
            assert_eq!(
                eye_anchor(&GlobalTransform::from(hidden), &camera, 1.),
                (Vec4::ZERO, Vec4::ZERO),
            );
        }
    }

    #[test]
    fn ripples_stay_at_footfalls_and_expire_while_idle() {
        let mut rings = [Vec4::ZERO; 2];
        let feet = Vec4::new(4.0, 0.0, 0.0, 1.0);
        advance_ripples(&mut rings, feet, 0.2);
        assert_eq!(rings[0], feet);
        advance_ripples(&mut rings, feet + Vec4::X * 4.0 + Vec4::W, 0.2);
        assert_eq!(rings[0].xy(), feet.xy());
        advance_ripples(&mut rings, feet + Vec4::X * 4.0, 0.2);
        assert_eq!(rings[1].xy(), feet.xy());
        advance_ripples(&mut rings, feet + Vec4::X * 4.0, 1.0);
        assert!(rings.iter().all(|ring| ring.z == 0.8));
    }

    #[test]
    fn strikes_choose_solid_ground_at_a_ledge_and_skip_empty_space() {
        use crate::map::map::{Map, Room};
        use bevy::math::IVec2;

        let edge = Vec2::new(54.0, 0.0);
        let map = MapResource::new(Map {
            rooms: vec![Room::new(IVec2::ZERO, 5)],
            bridges: Vec::new(),
        });
        let point = strike_target(&map, edge, Vec2::X, 1).unwrap();
        assert!(point.x < edge.x);
        assert!(map.get_tile_at_world_pos(&point).unwrap().walkable);
        assert_eq!(strike_target(&MapResource::default(), edge, Vec2::X, 1), None);
    }

    #[test]
    fn fractional_crop_leaves_room_for_two_texel_outlines_at_every_density() {
        for resolution in PIXEL_RESOLUTIONS {
            let padded = pixel_target(resolution).size();
            let guard = (padded - resolution) / 2;
            assert!(guard.min_element() >= 3);
            let visible = padded - UVec2::splat(2 * GUARD_TEXELS);
            let framing = visible.as_vec2() * world_units_per_texel(resolution);
            assert!(framing.abs_diff_eq(Vec2::new(VIEW_WIDTH, VIEW_WIDTH * 9.0 / 16.0), 1e-4));
        }
    }
}
