use bevy::{
    asset::{load_embedded_asset, AssetServer},
    core_pipeline::{
        core_3d::CORE_3D_DEPTH_FORMAT, prepass::ViewPrepassTextures, FullscreenShader,
    },
    ecs::{
        component::Component,
        resource::Resource,
        system::{Commands, Res},
    },
    prelude::*,
    render::{
        extract_component::{ComponentUniforms, DynamicUniformIndex, ExtractComponent},
        render_resource::{
            binding_types::{texture_2d, uniform_buffer},
            BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries,
            CachedRenderPipelineId, ColorTargetState, ColorWrites, CompareFunction,
            DepthStencilState, FragmentState, Operations, PipelineCache,
            RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor,
            ShaderStages, ShaderType, StoreOp, TextureFormat, TextureSampleType,
        },
        renderer::{RenderContext, ViewQuery},
        view::{ViewDepthStencilTexture, ViewTarget, ViewUniform, ViewUniformOffset, ViewUniforms},
        RenderApp,
    },
    utils::default,
};

use super::lights::{LightSample, MAX_LIGHTS};
use super::palette::{PaletteSwatch, PALETTE_SIZE};

const LAYOUT_BIND_GROUP: &str = "pixel_post_process_layout_bind_group";
const BIND_GROUP_LABEL: &str = "pixel_post_process_bind_group";
const SURFACE_LABEL: &str = "pixel_surface_pass";
const OVERLAY_LABEL: &str = "pixel_overlay_pass";

#[derive(Component, Clone, Copy, ExtractComponent, ShaderType)]
#[extract_app(RenderApp)]
pub(crate) struct PixelPostProcessSettings {
    pub depth_range: f32,
    pub depth_edge_threshold: f32,
    pub normal_edge_threshold: f32,
    pub highlight_strength: f32,
    pub shadow_strength: f32,
    pub enabled: u32,
    pub guard_texels: f32,
    pub entrance_floor: u32,
    pub edge_light: Vec3,
    pub abyss: u32,
    // Exit center in xyz, normalized opening progress in w.
    pub exit_light: Vec4,
    // Stepped time, portal design, hold progress, outer radius (zero without an exit).
    pub portal: Vec4,
    pub ruins: Vec4,
    // Ground position in xyz, with lift plus one in w. Zero w disables the shadow.
    pub player_shadow: Vec4,
    // Animation clock and discharge intensity.
    pub electricity: Vec2,
    pub kiln_heat: f32,
    pub tide: f32,
    // Last two footfalls in world XY, age in seconds and active flag.
    pub ripples: [Vec4; 2],
    // World-space contact and age in seconds. Zero age disables the strike.
    pub ground_strike: Vec4,
    // Stepped coverage, continuous shaft clock and short-wipe flag.
    pub shaft: Vec3,
    pub shaft_region: u32,
    pub dust_frame: f32,
    pub discharge: f32,
    pub departure: u32,
    pub channel: f32,
    pub channel_hand: Vec4,
    // World position and scale, then the camera-space stroke and visibility.
    pub eye: Vec4,
    pub eye_axis: Vec4,
    pub right_eye: Vec4,
    pub right_eye_axis: Vec4,
    /// Foot and point of the red dagger, then of the blue one. How bright, then 0 red, 1 blue, 2 Revenge.
    pub daggers: [Vec4; 4],
    /// His feet, and how far the light of a new level ran up. One when there is none.
    pub level_light: Vec4,
    /// His feet, and how much of him is smoke.
    pub smoke_feet: Vec4,
    /// Time in steps, Revenge, if lightning runs through the smoke, and the charge of the flip:
    /// up to one while it builds, then two that falls back to one.
    pub smoke_now: Vec4,
    /// Where Revenge broke out of him, how far out the shockwave is, and how strong it still is.
    pub shock: Vec4,
    pub(super) light_count: u32,
    pub(super) lights: [LightSample; MAX_LIGHTS],
    pub(super) palette: [PaletteSwatch; PALETTE_SIZE],
}

#[derive(Resource)]
pub(crate) struct PostProcessPipeline {
    layout: BindGroupLayoutDescriptor,
    surface: CachedRenderPipelineId,
    overlay: CachedRenderPipelineId,
}

pub(crate) fn init_post_process_pipeline(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    fullscreen_shader: Res<FullscreenShader>,
    pipeline_cache: Res<PipelineCache>,
) {
    let layout = BindGroupLayoutDescriptor::new(
        LAYOUT_BIND_GROUP,
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                texture_2d(TextureSampleType::Float { filterable: false }),
                texture_2d(TextureSampleType::Depth),
                texture_2d(TextureSampleType::Float { filterable: false }),
                uniform_buffer::<PixelPostProcessSettings>(true),
                uniform_buffer::<ViewUniform>(true),
            ),
        ),
    );

    let describe = |label: &'static str, shader| RenderPipelineDescriptor {
        label: Some(label.into()),
        layout: vec![layout.clone()],
        vertex: fullscreen_shader.to_vertex_state(),
        fragment: Some(FragmentState {
            shader,
            targets: vec![Some(ColorTargetState {
                format: TextureFormat::Rgba8UnormSrgb,
                blend: None,
                write_mask: ColorWrites::ALL,
            })],
            ..default()
        }),
        ..default()
    };
    let mut surface = describe(
        SURFACE_LABEL,
        load_embedded_asset!(asset_server.as_ref(), "shaders/post_processing.wesl"),
    );
    // It hands on the depth of everything it paints, so the effects can go in front or behind.
    surface.depth_stencil = Some(DepthStencilState {
        format: CORE_3D_DEPTH_FORMAT,
        depth_write_enabled: Some(true),
        depth_compare: Some(CompareFunction::Always),
        stencil: default(),
        bias: default(),
    });
    let overlay = describe(
        OVERLAY_LABEL,
        load_embedded_asset!(asset_server.as_ref(), "shaders/overlay.wesl"),
    );
    let (surface, overlay) = (
        pipeline_cache.queue_render_pipeline(surface),
        pipeline_cache.queue_render_pipeline(overlay),
    );

    commands.insert_resource(PostProcessPipeline {
        layout,
        surface,
        overlay,
    });
}

type PostProcessView = (
    &'static ViewTarget,
    &'static ViewPrepassTextures,
    &'static ViewDepthStencilTexture,
    &'static DynamicUniformIndex<PixelPostProcessSettings>,
    &'static PixelPostProcessSettings,
    &'static ViewUniformOffset,
);

/// Palette, outlines, depths, water, portal and light. Runs before any effect is drawn.
pub(crate) fn surface_pass(
    view: ViewQuery<PostProcessView>,
    pipelines: Option<Res<PostProcessPipeline>>,
    pipeline_cache: Res<PipelineCache>,
    settings_uniforms: Res<ComponentUniforms<PixelPostProcessSettings>>,
    view_uniforms: Res<ViewUniforms>,
    ctx: RenderContext,
) {
    let Some(pipelines) = pipelines else { return };
    let view = view.into_inner();
    if view.4.enabled == 0 && view.4.ruins.w == 0.0 {
        return;
    }
    fullscreen_pass(view, &pipelines, true, &pipeline_cache, &settings_uniforms, &view_uniforms, ctx);
}

/// Motes and the fall between floors. Runs after the effects.
pub(crate) fn overlay_pass(
    view: ViewQuery<PostProcessView>,
    pipelines: Option<Res<PostProcessPipeline>>,
    pipeline_cache: Res<PipelineCache>,
    settings_uniforms: Res<ComponentUniforms<PixelPostProcessSettings>>,
    view_uniforms: Res<ViewUniforms>,
    ctx: RenderContext,
) {
    let Some(pipelines) = pipelines else { return };
    let view = view.into_inner();
    let falling = view.4.enabled != 0 && view.4.shaft.x > 0.0;
    if !falling && view.4.ruins.w == 0.0 && view.4.shock.w == 0.0 {
        return;
    }
    fullscreen_pass(view, &pipelines, false, &pipeline_cache, &settings_uniforms, &view_uniforms, ctx);
}

fn fullscreen_pass(
    (view_target, prepass, view_depth, settings_index, _, view_offset): (
        &ViewTarget,
        &ViewPrepassTextures,
        &ViewDepthStencilTexture,
        &DynamicUniformIndex<PixelPostProcessSettings>,
        &PixelPostProcessSettings,
        &ViewUniformOffset,
    ),
    pipelines: &PostProcessPipeline,
    surface: bool,
    pipeline_cache: &PipelineCache,
    settings_uniforms: &ComponentUniforms<PixelPostProcessSettings>,
    view_uniforms: &ViewUniforms,
    mut ctx: RenderContext,
) {
    let (id, label) = if surface {
        (pipelines.surface, SURFACE_LABEL)
    } else {
        (pipelines.overlay, OVERLAY_LABEL)
    };
    let Some(pipeline) = pipeline_cache.get_render_pipeline(id) else {
        return;
    };

    let Some(settings_binding) = settings_uniforms.uniforms().binding() else {
        return;
    };

    let Some(view_binding) = view_uniforms.uniforms.binding() else {
        return;
    };

    let (Some(depth), Some(normals)) = (prepass.depth_only_view(), prepass.normal_view()) else {
        return;
    };

    let post_process = view_target.post_process_write();

    let bind_group = ctx.render_device().create_bind_group(
        BIND_GROUP_LABEL,
        &pipeline_cache.get_bind_group_layout(&pipelines.layout),
        &BindGroupEntries::sequential((
            post_process.source,
            depth,
            normals,
            settings_binding,
            view_binding,
        )),
    );

    let mut render_pass = ctx
        .command_encoder()
        .begin_render_pass(&RenderPassDescriptor {
            label: Some(label),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: post_process.destination,
                depth_slice: None,
                resolve_target: None,
                ops: Operations::default(),
            })],
            depth_stencil_attachment: surface.then(|| view_depth.get_attachment(StoreOp::Store)),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });

    render_pass.set_pipeline(pipeline);
    render_pass.set_bind_group(
        0,
        &bind_group,
        &[settings_index.index(), view_offset.offset],
    );
    render_pass.draw(0..3, 0..1);
}
