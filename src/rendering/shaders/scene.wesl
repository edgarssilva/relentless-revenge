import bevy_render::view::View;
import super::palette::Palette;

struct LightSample {
    position_radius: vec4<f32>,
    color_intensity: vec4<f32>,
    kind: u32,
}

struct PixelStyle {
    depth_range: f32,
    depth_edge_threshold: f32,
    normal_edge_threshold: f32,
    highlight_strength: f32,
    shadow_strength: f32,
    enabled: u32,
    guard_texels: f32,
    entrance_floor: u32,
    edge_light: vec3<f32>,
    abyss: u32,
    exit_light: vec4<f32>,
    portal: vec4<f32>,
    ruins: vec4<f32>,
    player_shadow: vec4<f32>,
    electricity: vec2<f32>,
    kiln_heat: f32,
    tide: f32,
    ripples: array<vec4<f32>, 2>,
    ground_strike: vec4<f32>,
    shaft: vec3<f32>,
    shaft_region: u32,
    dust_frame: f32,
    discharge: f32,
    departure: u32,
    channel: f32,
    channel_hand: vec4<f32>,
    eye: vec4<f32>,
    eye_axis: vec4<f32>,
    right_eye: vec4<f32>,
    right_eye_axis: vec4<f32>,
    daggers: array<vec4<f32>, 4>,
    level_light: vec4<f32>,
    smoke_feet: vec4<f32>,
    smoke_now: vec4<f32>,
    shock: vec4<f32>,
    light_count: u32,
    lights: array<LightSample, 16>,
    palette: Palette,
}

@group(0) @binding(0) var scene_color: texture_2d<f32>;
@group(0) @binding(1) var scene_depth: texture_depth_2d;
@group(0) @binding(2) var scene_normals: texture_2d<f32>;
@group(0) @binding(3) var<uniform> style: PixelStyle;
@group(0) @binding(4) var<uniform> view: View;

// Depth of a point that is painted here instead of being a mesh. Reverse Z, larger is nearer.
fn depth_of(world: vec3<f32>) -> f32 {
    let clip = view.clip_from_world * vec4(world, 1.0);
    return clip.z / clip.w;
}
