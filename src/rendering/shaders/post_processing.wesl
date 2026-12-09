import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import bevy_render::view::View;
import super::exit_light::exit_light_strength;
import super::palette::{nearest_swatch, INK_SWATCH, Palette};

struct PixelStyle {
    depth_range: f32,
    depth_edge_threshold: f32,
    normal_edge_threshold: f32,
    highlight_strength: f32,
    shadow_strength: f32,
    enabled: u32,
    edge_light: vec3<f32>,
    exit_light: vec4<f32>,
    palette: Palette,
}

@group(0) @binding(0) var scene_color: texture_2d<f32>;
@group(0) @binding(1) var scene_depth: texture_depth_2d;
@group(0) @binding(2) var scene_normals: texture_2d<f32>;
@group(0) @binding(3) var<uniform> style: PixelStyle;
@group(0) @binding(4) var<uniform> view: View;

const EXIT_LIGHT_SWATCH: u32 = 10u;
const PLAYER_OUTLINE: u32 = 1u;
const ENEMY_OUTLINE: u32 = 2u;
const ENEMY_OUTER_SWATCH: u32 = 28u;
const SILHOUETTE_OFFSETS = array(
    vec2(-1, 0), vec2(1, 0), vec2(0, -1), vec2(0, 1),
    vec2(-1, -1), vec2(1, -1), vec2(-1, 1), vec2(1, 1),
    vec2(-2, 0), vec2(2, 0), vec2(0, -2), vec2(0, 2),
);
const NEIGHBORS = array(vec2(-1, 0), vec2(0, -1), vec2(1, 0), vec2(0, 1));

fn surface_normal(pixel: vec2<i32>) -> vec3<f32> {
    return normalize(textureLoad(scene_normals, pixel, 0).xyz * 2.0 - 1.0);
}

fn outline_profile(pixel: vec2<i32>) -> u32 {
    return u32(round(textureLoad(scene_normals, pixel, 0).a * 3.0));
}

fn actor_outline(pixel: vec2<i32>, depth: f32, profile: u32) -> u32 {
    let bounds = vec2<i32>(textureDimensions(scene_depth)) - 1;
    var ink = 0u;
    for (var index = 0u; index < 12u; index += 1u) {
        let neighbor = clamp(pixel + SILHOUETTE_OFFSETS[index], vec2(0), bounds);
        let other_profile = outline_profile(neighbor);
        if other_profile == profile || (other_profile != PLAYER_OUTLINE && other_profile != ENEMY_OUTLINE) {
            continue;
        }

        let other_depth = textureLoad(scene_depth, neighbor, 0);
        if other_depth == 0.0 || (other_depth - depth) * style.depth_range <= 0.4 {
            continue;
        }
        if index < 8u {
            return INK_SWATCH;
        }
        if other_profile == ENEMY_OUTLINE {
            ink = ENEMY_OUTER_SWATCH;
        }
    }
    return ink;
}

fn stylize_scene(pixel: vec2<i32>, color: vec3<f32>, depth: f32) -> vec3<f32> {
    let last_pixel = vec2<i32>(textureDimensions(scene_color)) - 1;
    let normal = surface_normal(pixel);
    var highlight = 0.0;
    var shadow = 0.0;

    for (var index = 0u; index < 4u; index += 1u) {
        let offset = NEIGHBORS[index];
        let neighbor = clamp(pixel + offset, vec2(0), last_pixel);
        let neighbor_depth = textureLoad(scene_depth, neighbor, 0);

        // A cleared reverse-Z depth sample is background. Ink only its
        // immediate border, leaving the foreground silhouette intact.
        if depth == 0.0 {
            if neighbor_depth > 0.0 {
                return style.palette[INK_SWATCH].linear_rgb;
            }
            continue;
        }
        if neighbor_depth == 0.0 {
            if index < 2u {
                highlight = style.highlight_strength;
            }
            continue;
        }

        let opposite = clamp(pixel - offset, vec2(0), last_pixel);
        let opposite_depth = textureLoad(scene_depth, opposite, 0);
        // Orthographic reverse-Z is linear. Subtract the slope on the other
        // side to ignore depth change across a flat, tilted surface.
        let depth_step = (neighbor_depth - depth) * style.depth_range;
        let slope_change = (neighbor_depth - 2.0 * depth + opposite_depth) * style.depth_range;
        if depth_step > style.depth_edge_threshold &&
            (opposite_depth == 0.0 || slope_change > style.depth_edge_threshold) {
            shadow = style.shadow_strength;
        }

        let neighbor_normal = surface_normal(neighbor);
        let normal_change = 1.0 - dot(normal, neighbor_normal);
        let light_change = dot(normal - neighbor_normal, style.edge_light);
        if normal_change > style.normal_edge_threshold && abs(depth_step) <= style.depth_edge_threshold {
            if light_change > 0.15 {
                highlight = max(highlight, style.highlight_strength);
            } else if light_change < -0.15 {
                shadow = max(shadow, style.shadow_strength * 0.6);
            }
        }
    }

    if depth == 0.0 {
        return color;
    }
    return nearest_swatch(color, highlight - shadow, style.palette);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let pixel = vec2<i32>(in.position.xy);
    let color = textureLoad(scene_color, pixel, 0);
    if style.enabled == 0u {
        return color;
    }

    let depth = textureLoad(scene_depth, pixel, 0);
    let ink = actor_outline(pixel, depth, outline_profile(pixel));
    if ink != 0u {
        return vec4(style.palette[ink].linear_rgb, color.a);
    }

    let scene = stylize_scene(pixel, color.rgb, depth);
    let shaft = exit_light_strength(in.uv, depth, style.exit_light, view);
    if shaft == 0.0 {
        return vec4(scene, color.a);
    }

    // Warm off-white from the existing palette. Re-quantize the lit result.
    let tint = style.palette[EXIT_LIGHT_SWATCH].linear_rgb;
    let lit = mix(scene, tint, shaft);
    return vec4(nearest_swatch(lit, 0.0, style.palette), color.a);
}
