use bevy::{
    asset::{load_embedded_asset, AssetServer},
    core_pipeline::{prepass::ViewPrepassTextures, FullscreenShader},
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
            CachedRenderPipelineId, ColorTargetState, ColorWrites, FragmentState, Operations,
            PipelineCache, RenderPassColorAttachment, RenderPassDescriptor,
            RenderPipelineDescriptor, ShaderStages, ShaderType, TextureFormat, TextureSampleType,
        },
        renderer::{RenderContext, ViewQuery},
        view::{ViewTarget, ViewUniform, ViewUniformOffset, ViewUniforms},
        RenderApp,
    },
    utils::default,
};

use super::lights::{LightSample, MAX_LIGHTS};
use super::palette::{PaletteSwatch, PALETTE_SIZE};

const LAYOUT_BIND_GROUP: &str = "pixel_post_process_layout_bind_group";
const BIND_GROUP_LABEL: &str = "pixel_post_process_bind_group";
const PIPELINE_LABEL: &str = "pixel_post_process_pipeline";
const RENDER_PASS_LABEL: &str = "pixel_post_process_render_pass";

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
    /// Foot and point of the red dagger, then of the blue one. How bright, then 0 red, 1 blue, 2 Revenge.
    pub daggers: [Vec4; 4],
    pub(super) light_count: u32,
    pub(super) lights: [LightSample; MAX_LIGHTS],
    pub(super) palette: [PaletteSwatch; PALETTE_SIZE],
}

#[derive(Resource)]
pub(crate) struct PostProcessPipeline {
    layout: BindGroupLayoutDescriptor,
    pipeline_id: CachedRenderPipelineId,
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

    let shader = load_embedded_asset!(asset_server.as_ref(), "shaders/post_processing.wesl");

    let vertex_state = fullscreen_shader.to_vertex_state();

    let pipeline_id = pipeline_cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some(PIPELINE_LABEL.into()),
        layout: vec![layout.clone()],
        vertex: vertex_state,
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
    });

    commands.insert_resource(PostProcessPipeline {
        layout,
        pipeline_id,
    });
}

pub(crate) fn pixel_post_process_system(
    view: ViewQuery<(
        &ViewTarget,
        &ViewPrepassTextures,
        &DynamicUniformIndex<PixelPostProcessSettings>,
        &PixelPostProcessSettings,
        &ViewUniformOffset,
    )>,
    post_process_pipeline: Option<Res<PostProcessPipeline>>,
    pipeline_cache: Res<PipelineCache>,
    settings_uniforms: Res<ComponentUniforms<PixelPostProcessSettings>>,
    view_uniforms: Res<ViewUniforms>,
    mut ctx: RenderContext,
) {
    let Some(post_process_pipeline) = post_process_pipeline else {
        return;
    };

    let (view_target, prepass, settings_index, settings, view_offset) = view.into_inner();
    if settings.enabled == 0 && settings.ruins.w == 0.0 {
        return;
    }

    let Some(pipeline) = pipeline_cache.get_render_pipeline(post_process_pipeline.pipeline_id)
    else {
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
        &pipeline_cache.get_bind_group_layout(&post_process_pipeline.layout),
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
            label: Some(RENDER_PASS_LABEL.into()),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: post_process.destination,
                depth_slice: None,
                resolve_target: None,
                ops: Operations::default(),
            })],
            depth_stencil_attachment: None,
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
